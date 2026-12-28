//! Un objet : une ligne de tableau qui commence par un identifiant, ou une entrée datée de journal, déclarée dans `memoire.toml`.
//!
//! Il se cherche, se lit et se cite comme une note, mais reste dans son fichier : rien n'est recopié.

use crate::note::{Champs, Note, Relation, Valeur, sans_mise_en_forme};
use crate::texte::*;
use crate::vocabulaire::{Mots, STATUTS};
use regex::Regex;
use std::sync::LazyLock;

/// « **Remplace** : [[...]] »
static LIGNE_CHAMP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\s>*_-]*([\p{L}][\p{L}_ ]{2,25}?)[\s*_]*:[\s*_]*(\S.*)$").unwrap());
static CROCHETS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[([^\]]+)\]\]").unwrap());
/// Sans accents : « règle remplacée le 3 mars », où que ce soit. « Sera remplacée par » ou « ni remplacés » ne disent rien de l'entrée.
static ANCIENNE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(remplace|annule|abroge)e?s?\s+(depuis )?les?\s+\d|\b(superseded|replaced) (on|since) \d").unwrap());
/// « Remplace la règle du 3 mars », « Cette décision remplace celle du 3 mars », mais pas « cet objet remplace le haut ».
static NOUVELLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\W*((elle|cette (decision|regle|entree|version)|ce choix) )?(remplace|annule|abroge) (l['’]|la |les? |celles? |celui |ceux )|^\W*((it|this (decision|rule|entry|version)) )?(supersedes|replaces) (the |that |those |\d{4}-)").unwrap());
/// Une première phrase en gras qui dit l'entrée dépassée : « **Règle initiale.** », « **Étape intermédiaire.** ».
static DEPASSEE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\W*\*\*[^*]*\b(initiale?s?|intermediaires?|ancienn?e?s?|provisoires?|obsoletes?|perimee?s?|remplacee?s?|abandonnee?s?|superseded|deprecated|former)\b[^*]*\*\*").unwrap());
/// Un lien vers une autre entrée du même fichier.
static ANCRE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[([^\]]+)\]\(#([^)\s]+)\)").unwrap());
/// Les noms de champs anglais, à côté de ceux du projet.
const CHAMPS_ANGLAIS: [(&str, &str); 5] = [("status", "statut"), ("supersedes", "remplace"), ("replaces", "remplace"), ("superseded_by", "remplacee_par"), ("replaced_by", "remplacee_par")];
pub const STATUTS_ANGLAIS: [(&str, &str); 9] = [("final", "valide"), ("implemented", "valide"), ("superseded", "remplace"), ("accepted", "valide"), ("approved", "valide"), ("proposed", "propose"), ("draft", "propose"), ("rejected", "refuse"), ("deprecated", "clos")];
/// Ajouté à la cible d'un remplacement partiel qui ne nomme pas de section.
pub const EN_PARTIE: &str = "en partie";

pub struct Regle {
    genre: String,
    /// Vide pour des entrées de journal reconnues à leur date.
    motif: Option<Regex>,
    entrees: bool,
    defaut: String,
    pub fichiers: Vec<String>,
    titre: String,
    statut: String,
    statuts: Vec<(String, String)>,
}

const CLES: [&str; 8] = ["type", "forme", "motif", "fichiers", "titre", "statut", "statuts", "defaut"];

impl Regle {
    pub fn lire(t: &toml::Value) -> Result<Regle, String> {
        let table = t.as_table().ok_or(t!("chaque [[objets]] est un bloc avec « type » et « motif »", "each [[objets]] is a block with “type” and “motif”"))?;
        if let Some(cle) = table.keys().find(|c| !CLES.contains(&c.as_str())) {
            return Err(format!("[[objets]] : « {cle} » inconnu ({})", CLES.join(", ")));
        }
        let texte = |cle: &str| table.get(cle).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let (genre, motif) = (texte("type"), texte("motif"));
        let entrees = match texte("forme").as_str() {
            "" | "tableau" => false,
            "journal" => true,
            autre => return Err(f!("[[objets]] : forme « {autre} » inconnue, choisis tableau ou journal", "[[objets]]: unknown forme “{autre}”, choose tableau or journal")),
        };
        if genre.is_empty() || (motif.is_empty() && !entrees) {
            return Err(t!("chaque [[objets]] doit avoir un « type » et un « motif »", "each [[objets]] must have a “type” and a “motif”").into());
        }
        let (defaut, fichiers) = (texte("defaut"), crate::memoire::textes(table.get("fichiers")));
        if !defaut.is_empty() && !STATUTS.contains(&defaut.as_str()) {
            return Err(f!("[[objets]] {genre} : defaut = « {defaut} », attendu {}", "[[objets]] {genre}: defaut = “{defaut}”, expected {}", STATUTS.join(", ")));
        }
        if entrees && fichiers.is_empty() {
            return Err(f!("[[objets]] {genre} : un journal doit dire son fichier dans « fichiers »", "[[objets]] {genre}: a journal must give its file in “fichiers”"));
        }
        let statuts: Vec<(String, String)> = table.get("statuts").and_then(|v| v.as_table()).into_iter().flatten()
            .map(|(signe, v)| (signe.clone(), v.as_str().unwrap_or("").to_string())).collect();
        if let Some((signe, s)) = statuts.iter().find(|x| !STATUTS.contains(&x.1.as_str())) {
            return Err(f!("[[objets]] {genre} : « {signe} » mène à « {s} », attendu {}", "[[objets]] {genre}: “{signe}” leads to “{s}”, expected {}", STATUTS.join(", ")));
        }
        Ok(Regle {
            motif: if motif.is_empty() { None } else { Some(Regex::new(&motif).map_err(|_| f!("[[objets]] {genre} : motif « {motif} » illisible", "[[objets]] {genre}: unreadable motif “{motif}”"))?) },
            entrees,
            defaut,
            fichiers,
            titre: sans_accents(&texte("titre")),
            statut: sans_accents(&texte("statut")),
            genre,
            statuts,
        })
    }

    pub fn genre(&self) -> &str {
        &self.genre
    }

    /// Les identifiants entiers présents dans une ligne : `D-012` n'est pas dans `ID-012` ni dans `D-0123`.
    pub fn cites<'a>(&'a self, ligne: &'a str) -> impl Iterator<Item = &'a str> {
        let colle = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric());
        self.motif.iter().flat_map(|m| m.find_iter(ligne)).filter(move |m| {
            let avant = ligne[..m.start()].chars().next_back();
            !m.is_empty() && !colle(avant) && avant != Some('-') && !colle(ligne[m.end()..].chars().next())
        }).map(|m| m.as_str())
    }

    fn concerne(&self, chemin: &str) -> bool {
        self.fichiers.is_empty() || self.fichiers.iter().any(|f| {
            let f = f.trim_end_matches('/');
            chemin == f || chemin.strip_prefix(f).is_some_and(|r| r.starts_with('/'))
        })
    }

    /// Le sens d'un statut écrit dans une entrée : un signe déclaré, un mot du projet ou un mot commun.
    fn sens(&self, texte: &str, mots: &Mots) -> Option<String> {
        self.statuts.iter().find(|x| texte.contains(&x.0)).map(|x| x.1.clone()).or_else(|| {
            let texte = sans_accents(texte.trim_matches(|c: char| !c.is_alphanumeric()));
            let premier = texte.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("");
            [texte.as_str(), premier, premier.trim_end_matches('e')].iter().find_map(|m| mots.statut(&self.genre, m).map(str::to_string))
        })
    }

    /// Une entrée de journal, si ce titre en ouvre une. Ses lignes « Statut : », « Remplace : » deviennent ses champs.
    fn entree(&self, fichier: &str, titre: &str, ligne: usize, texte: &str, mots: &Mots) -> Option<Note> {
        let date = date_en_tete(titre);
        let id = match (&self.motif, &date) {
            (Some(_), _) => self.defini(titre)?.to_string(),
            (None, Some((jour, reste))) => slug(&format!("{jour} {reste}")),
            _ => return None,
        };
        let mut champs = Champs(vec![("type".into(), Valeur::Texte(self.genre.clone()))]);
        let mut autres_noms = vec![titre.to_string()];
        if let Some((jour, _)) = date {
            champs.poser("maj", Valeur::Texte(jour.to_string()));
            autres_noms.push(jour.to_string());
        }
        champs.poser("aliases", Valeur::Liste(autres_noms));
        let mut statut = self.statuts.iter().find(|x| titre.contains(&x.0)).map(|x| x.1.clone());
        let mut relations: Vec<Relation> = vec![];
        let mut dans_code = false;
        let (mut ancienne, mut nouvelle) = (String::new(), String::new());
        let (mut premiere, mut depassee, mut actuelles, mut ancres) = (true, false, vec![], vec![]);
        for l in texte.split('\n').skip(1) {
            dans_code ^= l.trim_start().starts_with("```");
            if dans_code {
                continue;
            }
            let (nom, valeur) = LIGNE_CHAMP.captures(l).map_or((String::new(), String::new()), |c| (sans_accents(c[1].trim()).replace(' ', "_"), c[2].trim().to_string()));
            let nom = CHAMPS_ANGLAIS.iter().find(|x| x.0 == nom && mots.relation(&nom).is_none()).map_or(nom.clone(), |x| x.1.into());
            if nom.is_empty() || !["statut", "remplace_par", "remplacee_par"].contains(&nom.as_str()) && mots.relation(&nom).is_none() && !nom.starts_with("remplace_") {
                let plate = sans_accents(l);
                if premiere && !l.trim().is_empty() {
                    premiere = false;
                    depassee = DEPASSEE.is_match(&plate);
                    if depassee {
                        ancienne = court(&sans_mise_en_forme(l), 120);
                    }
                }
                for c in ANCRE.captures_iter(l) {
                    let nom = sans_accents(&c[1]);
                    let vigueur = ["actuel", "en vigueur", "nouvelle regle"].iter().any(|x| nom.contains(x));
                    if vigueur { &mut actuelles } else { &mut ancres }.push(c[2].to_string());
                }
                for phrase in l.split_inclusive(['.', ';', '!']).map(str::trim) {
                    if ancienne.is_empty() && ANCIENNE.is_match(&sans_accents(phrase)) {
                        ancienne = sans_mise_en_forme(phrase);
                    } else if nouvelle.is_empty() && NOUVELLE.is_match(&sans_accents(phrase)) {
                        nouvelle = sans_mise_en_forme(phrase);
                    }
                }
                continue;
            }
            if nom == "statut" {
                let plate = sans_accents(&valeur);
                if plate.starts_with("superseded") || plate.starts_with("replaced") {
                    statut = Some("remplace".into());
                    if let Some(par) = ANCRE.captures(&valeur) {
                        champs.poser("remplacee_par", Valeur::Texte(sans_mise_en_forme(&par[1])));
                    }
                } else {
                    let anglais = STATUTS_ANGLAIS.iter().find(|x| plate.starts_with(x.0)).map(|x| x.1.to_string());
                    statut = self.sens(&valeur, mots).or(anglais).or(statut);
                }
            } else if ["remplace_par", "remplacee_par"].contains(&nom.as_str()) {
                statut = Some("remplace".into());
                champs.poser("remplacee_par", Valeur::Texte(sans_mise_en_forme(&valeur)));
            } else {
                let plate = sans_accents(&valeur);
                let partiel = nom.starts_with("remplace_") || nom == "remplace" && ["en partie", "partiellement"].iter().any(|x| plate.starts_with(x));
                let nom = if partiel { "remplace".into() } else { nom };
                let Some(sens) = mots.relation(&nom).filter(|s| *s != "cite") else { continue };
                let mut cibles: Vec<String> = CROCHETS.captures_iter(&valeur).map(|c| c[1].to_string()).collect();
                if cibles.is_empty() {
                    cibles.push(valeur.trim_end_matches('.').to_string());
                }
                if partiel {
                    cibles.iter_mut().for_each(|c| *c = format!("{c}#{EN_PARTIE}"));
                }
                relations.push(Relation { nom: nom.clone(), sens: sens.into(), cibles });
            }
        }
        // Une entrée qui se dit remplacée n'est pas « valide » par défaut.
        let depart = if !depassee { self.defaut.clone() } else { String::new() };
        let sans_statut = statut.is_none();
        champs.poser("statut", Valeur::Texte(statut.unwrap_or(depart)));
        let mut n = Note::objet(&id, fichier, ligne, texte, titre.to_string(), champs);
        let suite = texte.split('\n').skip(1).find(|l| l.trim_start().starts_with(|c: char| c.is_alphanumeric() || c == '*') && !LIGNE_CHAMP.is_match(l));
        if let Some(l) = suite {
            n.resume = court(&format!("{titre} : {}", sans_mise_en_forme(l)), 200);
        }
        n.relations = relations;
        n.entree = true;
        if actuelles.is_empty() && depassee && ancres.len() == 1 {
            actuelles = ancres;
        }
        if sans_statut {
            n.actuelles = (actuelles, !depassee);
        }
        if !ancienne.is_empty() && sans_statut {
            n.remplacement_dit = ancienne;
        } else if !nouvelle.is_empty() && !n.relations.iter().any(|r| r.sens == "remplace") {
            // Une date seule peut mener à la bonne entrée ; le remplacement est alors dit partiel, car on ne sait pas ce qui tient encore.
            n.relations.push(Relation { nom: "remplace".into(), sens: "remplace".into(), cibles: vec![format!("{nouvelle}#{EN_PARTIE}")] });
            n.remplacement_dit = nouvelle;
            n.remplace_autre = true;
        }
        Some(n)
    }

    /// L'identifiant que cette première cellule définit.
    fn defini<'a>(&'a self, cellule: &'a str) -> Option<&'a str> {
        let debut = cellule.find(|c: char| c.is_alphanumeric())?;
        self.cites(cellule).next().filter(|id| cellule[debut..].starts_with(id))
    }

    fn lire_statut(&self, entetes: &[String], cellules: &[String]) -> String {
        let colonne = if self.statut.is_empty() { Some(0) } else { entetes.iter().position(|e| *e == self.statut) };
        let Some(cellule) = colonne.and_then(|i| cellules.get(i)) else {
            return String::new();
        };
        let mot = sans_accents(cellule);
        let declare = if self.statuts.is_empty() { STATUTS.iter().find(|s| **s == mot).map(|s| s.to_string()) } else { self.statuts.iter().find(|x| cellule.contains(&x.0)).map(|x| x.1.clone()) };
        declare.or_else(|| remplacante(cellule).map(|_| "remplace".into())).unwrap_or_default()
    }
}

/// Ce que nomme « Superseded by DEC-5 » ou « Remplacée par D-012 » dans une colonne de statut.
pub fn remplacante(cellule: &str) -> Option<String> {
    static PAR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\W*(?:superseded|replaced|remplac[ée]e?) (?:by|par) +(.+)$").unwrap());
    PAR.captures(cellule).map(|c| sans_mise_en_forme(c[1].trim()))
}

/// Cellules d'une ligne de tableau. Un `|` échappé, dans un lien `[[a|b]]`, une formule `$|x|$` ou du code ne sépare rien.
pub fn cellules(ligne: &str) -> Vec<String> {
    let interieur = ligne.trim().trim_start_matches('|');
    let (mut sortie, mut courante) = (vec![], String::new());
    let (mut lien, mut code, mut formule, mut echappe) = (false, false, false, false);
    for (i, c) in interieur.char_indices() {
        let suite = &interieur[i..];
        match c {
            _ if echappe => {}
            '`' => code = !code && interieur[i + 1..].contains('`'),
            '$' if !code => formule = !formule && interieur[i + 1..].contains('$'),
            '[' if suite.starts_with("[[") && suite.contains("]]") => lien = true,
            ']' if suite.starts_with("]]") => lien = false,
            '|' if !lien && !code && !formule => {
                sortie.push(std::mem::take(&mut courante).trim().to_string());
                continue;
            }
            _ => {}
        }
        echappe = c == '\\' && !echappe;
        courante.push(c);
    }
    if !courante.trim().is_empty() {
        sortie.push(courante.trim().to_string());
    }
    sortie
}

/// La ligne de tirets sous les noms de colonnes d'un tableau.
pub fn separateur(ligne: &str) -> bool {
    let l = ligne.trim();
    l.starts_with('|') && l.contains('-') && l.chars().all(|c| "|-: ".contains(c))
}

/// Les objets définis dans une note. Leur ligne sort du texte cherché de la note, pour ne compter qu'une fois.
pub fn extraire(note: &mut Note, regles: &[Regle], mots: &Mots) -> Vec<Note> {
    let siennes: Vec<&Regle> = regles.iter().filter(|r| r.concerne(&note.chemin)).collect();
    let (journaux, regles): (Vec<&Regle>, Vec<&Regle>) = siennes.into_iter().partition(|r| r.entrees);
    let mut entrees = vec![];
    let mut fin = 0;
    for s in note.sections.iter().filter(|_| !journaux.is_empty()) {
        if s.ligne > fin
            && let Some(n) = journaux.iter().find_map(|r| r.entree(&note.chemin, &s.titre, s.ligne, &note.lignes(s.ligne, s.fin), mots))
        {
            fin = s.fin;
            note.objets.push((n.id.clone(), s.ligne, s.fin));
            entrees.push(n);
        }
    }
    if !regles.is_empty() && note.texte.contains('|') {
        entrees.extend(lignes_de_tableau(note, &regles));
    }
    masquer(note);
    entrees
}

/// Retire du texte cherché de la note les lignes de ses objets.
pub fn masquer(note: &mut Note) {
    note.sans_objets = None;
    if !note.objets.is_empty() {
        let mut lignes: Vec<&str> = note.texte.split('\n').collect();
        for (_, debut, fin) in &note.objets {
            lignes[debut - 1..*fin].fill("");
        }
        note.sans_objets = Some(lignes.join("\n"));
    }
}

/// Les colonnes qui disent de quoi parle une ligne, de la plus sûre à la moins sûre.
const COLONNES_TITRE: [&str; 12] = ["titre", "title", "intitule", "libelle", "decision", "question", "regle", "rule", "exigence", "requirement", "sujet", "topic"];

const COLONNES_SUITE: [&str; 8] = ["proposition", "proposal", "reponse", "answer", "action", "choix", "choice", "resultat"];

/// Une cellule sans ses liens, pour juger de ce qu'elle dit elle-même.
fn sans_liens(cellule: &str) -> String {
    static LIENS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[[^\]]*\]\]|\[[^\]]*\]\([^)]*\)").unwrap());
    LIENS.replace_all(cellule, "").trim().to_string()
}

fn lignes_de_tableau(note: &mut Note, regles: &[&Regle]) -> Vec<Note> {
    let lignes: Vec<&str> = note.texte.split('\n').collect();
    let mut sortie = vec![];
    let mut entetes: Option<Vec<String>> = None;
    let mut dans_code = false;
    for (i, ligne) in lignes.iter().enumerate().skip(note.corps) {
        let nue = ligne.trim_start();
        dans_code ^= nue.starts_with("```") || nue.starts_with("~~~");
        if note.objets.iter().any(|o| (o.1..=o.2).contains(&(i + 1))) || dans_code || !nue.starts_with('|') {
            entetes = None;
            continue;
        }
        if separateur(ligne) {
            entetes = Some(cellules(lignes[i - 1]).iter().map(|c| espaces_simples(&sans_accents(c))).collect());
            continue;
        }
        let Some(noms) = &entetes else { continue };
        let siennes = cellules(ligne);
        let Some((regle, id)) = siennes.first().and_then(|c| regles.iter().find_map(|r| r.defini(c).map(|id| (r, id)))) else {
            continue;
        };
        // Sans colonne déclarée pour le titre, celle dont le nom l'annonce, puis la cellule la plus longue, liens mis à part.
        let parlante = |k: usize| siennes.get(k).filter(|c| k > 0 && sans_liens(c).chars().count() >= 8);
        let declare = noms.iter().position(|n| *n == regle.titre).and_then(|k| siennes.get(k));
        let titre = declare
            .or_else(|| COLONNES_TITRE.iter().find_map(|t| parlante(noms.iter().position(|n| n == t)?)))
            .or_else(|| siennes.iter().skip(1).filter(|c| remplacante(c).is_none()).max_by_key(|c| sans_liens(c).chars().count())).cloned().unwrap_or_default();
        let mut statut = regle.lire_statut(noms, &siennes);
        // Une question cochée dans sa réponse est réglée, même si aucune colonne ne porte son statut.
        let cochee = siennes.iter().skip(1).find(|c| c.starts_with('✅')).filter(|_| regle.genre == "question" && regle.statuts.is_empty() && statut.is_empty());
        if cochee.is_some() {
            statut = "clos".into();
        }
        // Le titre dit de quoi il s'agit, cette colonne dit ce qu'on en fait.
        let suite = cochee.or_else(|| COLONNES_SUITE.iter().find_map(|t| siennes.get(noms.iter().position(|n| n == t)?))).filter(|c| declare.is_none() && **c != titre && !sans_liens(c).is_empty());
        let resume = suite.map(|c| court(&format!("{} : {}", sans_mise_en_forme(&titre).trim(), sans_mise_en_forme(c).trim()), 200));
        let mut champs = vec![("type".to_string(), Valeur::Texte(regle.genre.clone())), ("statut".to_string(), Valeur::Texte(statut))];
        for (nom, c) in noms.iter().zip(&siennes).skip(1) {
            if !champs.iter().any(|x| x.0 == *nom) {
                champs.push((nom.clone(), Valeur::Texte(c.clone())));
            }
        }
        if let Some(par) = siennes.iter().skip(1).find_map(|c| remplacante(c)).filter(|_| !champs.iter().any(|x| x.0 == "remplacee_par") && matches!(&champs[1].1, Valeur::Texte(s) if s == "remplace")) {
            champs.push(("remplacee_par".into(), Valeur::Texte(par)));
        }
        let mut objet = Note::objet(id, &note.chemin, i + 1, ligne, titre, Champs(champs));
        if let Some(r) = resume {
            objet.resume = r;
        }
        sortie.push(objet);
    }
    note.objets.extend(sortie.iter().map(|o| (o.id.clone(), o.ligne, o.ligne)));
    sortie
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_trait_dans_un_lien_ou_une_formule_ne_coupe_pas() {
        let c = |l| cellules(l);
        assert_eq!(c("| D-1 | a |"), ["D-1", "a"]);
        assert_eq!(c("| D-1 | [[note|texte]] | b |"), ["D-1", "[[note|texte]]", "b"]);
        assert_eq!(c("| D-1 | $|x| < 1$ | b |"), ["D-1", "$|x| < 1$", "b"]);
        assert_eq!(c(r"| D-1 | a \| b | c |"), ["D-1", r"a \| b", "c"]);
        assert_eq!(c("| D-1 | 5 $ | c |"), ["D-1", "5 $", "c"]);
        assert_eq!(c("| D-1 || c |"), ["D-1", "", "c"]);
    }
}
