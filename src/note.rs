//! Lecture d'une note : en-tête, sections, liens.

use crate::texte::*;
use chrono::NaiveDate;
use regex::Regex;
use std::fs;
use std::path::Path;
use std::sync::LazyLock;

type Resultat<T> = Result<T, String>;

macro_rules! regle {
    ($nom:ident, $motif:expr) => {
        static $nom: LazyLock<Regex> = LazyLock::new(|| Regex::new($motif).unwrap());
    };
}
regle!(CLE, r"^([\w-]+)\s*:(?:\s+(.*)|\s*)$");
// Un théorème ou une définition au début d'un paragraphe : `**Théorème 2.4 (Cesàro).**` ou `> [!theorem] Cesàro`.
regle!(ENCADRE, r"^(?:\*\*([^*]+)\*\*|>\s*\[![\w-]+\][+-]?\s+(.+))");
regle!(PUCE, r"^\s*-\s+");
regle!(COMMENTAIRE, r"\s+#.*$");
regle!(TITRE, r"^(#{1,6})\s+(.+?)\s*#*$");
regle!(LIEN, r"!?\[\[([^\]\n]+)\]\]");
regle!(LIEN_MD, r"\]\(<?([^)\s>#]+\.md)(?:#[^)>]*)?>?\)");
regle!(CODE, r"`[^`]*`");
regle!(MISE_EN_FORME, r"[*_`]|\[\[|\]\]|\]\([^)]*\)|\[");

#[derive(Clone, Debug, PartialEq)]
pub enum Valeur {
    Texte(String),
    Liste(Vec<String>),
}

impl Valeur {
    pub fn vide(&self) -> bool {
        match self {
            Valeur::Texte(t) => t.is_empty(),
            Valeur::Liste(l) => l.is_empty(),
        }
    }
    pub fn liste(&self) -> Vec<String> {
        match self {
            Valeur::Texte(t) if t.is_empty() => vec![],
            Valeur::Texte(t) => vec![t.clone()],
            Valeur::Liste(l) => l.clone(),
        }
    }
    pub fn texte(&self) -> String {
        match self {
            Valeur::Texte(t) => t.clone(),
            Valeur::Liste(l) => l.join(", "),
        }
    }
}

/// Champs de l'en-tête, dans l'ordre du fichier.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Champs(pub Vec<(String, Valeur)>);

impl Champs {
    pub fn lire(&self, cle: &str) -> Option<&Valeur> {
        self.0.iter().find(|x| x.0 == cle).map(|x| &x.1).filter(|v| !v.vide())
    }
    pub fn texte(&self, cle: &str) -> String {
        self.lire(cle).map(Valeur::texte).unwrap_or_default()
    }
    pub fn liste(&self, cle: &str) -> Vec<String> {
        self.lire(cle).map(Valeur::liste).unwrap_or_default()
    }
    pub fn date(&self, cle: &str) -> Option<NaiveDate> {
        lire_date(&self.texte(cle))
    }
    fn poser(&mut self, cle: &str, v: Valeur) {
        match self.0.iter_mut().find(|x| x.0 == cle) {
            Some(x) => x.1 = v,
            None => self.0.push((cle.into(), v)),
        }
    }
}

fn scalaire(brut: &str) -> String {
    let brut = brut.trim();
    let mut c = brut.chars();
    if let (Some(a), Some(b)) = (c.next(), c.next_back())
        && a == b
        && (a == '"' || a == '\'')
    {
        return brut[1..brut.len() - 1].into();
    }
    COMMENTAIRE.replace(brut, "").into_owned()
}

fn liste(brut: &str) -> Vec<String> {
    let brut = brut.trim();
    let (mut morceaux, mut courant, mut guillemet, mut niveau) = (vec![], String::new(), None, 0);
    for c in brut[1..brut.len() - 1].chars() {
        if let Some(g) = guillemet {
            if c == g {
                guillemet = None;
            }
        } else if (c == '"' || c == '\'') && courant.trim().is_empty() {
            guillemet = Some(c);
        } else if c == '[' {
            niveau += 1;
        } else if c == ']' {
            niveau -= 1;
        } else if c == ',' && niveau == 0 {
            morceaux.push(std::mem::take(&mut courant));
            continue;
        }
        courant.push(c);
    }
    morceaux.push(courant);
    morceaux.iter().filter(|m| !m.trim().is_empty()).map(|m| scalaire(m)).collect()
}

/// Le sous-ensemble de YAML utile (texte, listes). Rend les champs et la première ligne du corps.
pub fn lire_entete(lignes: &[&str]) -> (Champs, usize) {
    let mut champs = Champs::default();
    if lignes[0].trim() != "---" {
        return (champs, 0);
    }
    let Some(fin) = lignes.iter().skip(1).position(|l| l.trim() == "---").map(|i| i + 1) else {
        return (champs, 0);
    };
    let mut cle = String::new();
    for ligne in &lignes[1..fin] {
        if let Some(t) = CLE.captures(ligne) {
            cle = t[1].to_string();
            let brut = t.get(2).map_or("", |m| m.as_str()).trim();
            let v = if [">", "|", ">-", "|-"].contains(&brut) {
                Valeur::Texte(String::new())
            } else if brut.len() >= 2 && brut.starts_with('[') && brut.ends_with(']') {
                Valeur::Liste(liste(brut))
            } else {
                Valeur::Texte(scalaire(brut))
            };
            champs.poser(&cle, v);
        } else if !cle.is_empty() {
            let v = &mut champs.0.iter_mut().find(|x| x.0 == cle).unwrap().1;
            if let Some(p) = PUCE.find(ligne) {
                let mut l = v.liste();
                l.push(scalaire(&ligne[p.end()..]));
                *v = Valeur::Liste(l);
            } else if ligne.starts_with([' ', '\t'])
                && let Valeur::Texte(t) = v
            {
                *t = format!("{t} {}", ligne.trim()).trim().to_string();
            }
        }
    }
    (champs, fin + 1)
}

/// Noms de notes cités dans un champ de relation, avec ou sans [[ ]].
pub fn cibles(valeurs: &[String]) -> Vec<String> {
    let coins: &[char] = &['[', ']', '"', '\'', ' '];
    valeurs.iter().map(|v| v.trim().trim_matches(coins).split('|').next().unwrap().trim().trim_end_matches('#').to_string()).filter(|v| !v.is_empty()).collect()
}

pub fn modifier_entete(chemin: &Path, nouveaux: &[(&str, &str)]) -> Resultat<()> {
    let brut = fs::read_to_string(chemin).map_err(|e| format!("{} : {e}", chemin.display()))?;
    let texte = brut.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let mut lignes: Vec<&str> = texte.split('\n').collect();
    let mut debut = lire_entete(&lignes).1;
    if debut == 0 {
        lignes.splice(0..0, ["---", "---"]);
        debut = 2;
    }
    let mut entete: Vec<String> = lignes[1..debut - 1].iter().map(|l| l.to_string()).collect();
    for (cle, valeur) in nouveaux {
        let ligne = format!("{cle}: {valeur}");
        let a_ce_nom = |l: &String| l.strip_prefix(cle).is_some_and(|r| r.trim_start().starts_with(':'));
        match entete.iter().position(a_ce_nom) {
            Some(i) => {
                entete[i] = ligne;
                // La valeur précédente pouvait tenir sur plusieurs lignes.
                while entete.get(i + 1).is_some_and(|l| l.starts_with([' ', '\t']) || PUCE.is_match(l)) {
                    entete.remove(i + 1);
                }
            }
            None => entete.push(ligne),
        }
    }
    let sortie = format!("---\n{}\n---\n{}", entete.join("\n"), lignes[debut..].join("\n"));
    ecrire(chemin, &sortie)
}

pub fn ecrire(chemin: &Path, texte: &str) -> Resultat<()> {
    let faire = || {
        fs::create_dir_all(chemin.parent().unwrap())?;
        fs::write(chemin, texte)
    };
    faire().map_err(|e: std::io::Error| format!("{} : {e}", chemin.display()))
}

pub fn lire_texte(chemin: &Path) -> Resultat<String> {
    let octets = fs::read(chemin).map_err(|e| format!("{} : {e}", chemin.display()))?;
    let texte = String::from_utf8_lossy(&octets);
    Ok(texte.strip_prefix('\u{feff}').unwrap_or(&texte).replace("\r\n", "\n"))
}

pub struct Section {
    pub titre: String,
    pub ligne: usize, // à partir de 1
    pub fin: usize,
    pub niveau: usize,
}

pub struct Note {
    pub id: String,
    pub chemin: String,
    pub champs: Champs,
    pub titre: String,
    pub resume: String,
    pub corps: usize,
    pub theme: String,
    pub sections: Vec<Section>,
    pub liens: Vec<(String, usize)>,
    pub relations: Vec<(String, Vec<String>)>,
    pub texte: String,
    pub taille: usize,
    /// Pour un objet, le numéro de sa ligne dans le fichier ; 0 pour une note.
    pub ligne: usize,
    /// Pour une note qui contient des objets, son texte sans leurs lignes.
    pub sans_objets: Option<String>,
}

impl Note {
    pub fn genre(&self) -> String {
        let t = self.champs.texte("type");
        if t.is_empty() { "note".into() } else { t }
    }
    pub fn statut(&self) -> String {
        self.champs.texte("statut")
    }
    pub fn aliases(&self) -> Vec<String> {
        self.champs.liste("aliases")
    }
    pub fn sujets(&self) -> Vec<String> {
        let s = self.champs.liste("sujets");
        if s.is_empty() { self.champs.liste("tags") } else { s }
    }
    pub fn maj(&self) -> Option<NaiveDate> {
        self.champs.date("maj")
    }
    pub fn vue(&self) -> Option<NaiveDate> {
        self.maj().max(self.champs.date("verifie"))
    }
    pub fn etiquette(&self) -> String {
        let genre = self.genre();
        let mut x = vec![if genre == "note" { String::new() } else { genre }, self.statut()];
        x.retain(|t| !t.is_empty());
        x.join(" · ")
    }
    pub fn relation(&self, nom: &str) -> &[String] {
        self.relations.iter().find(|r| r.0 == nom).map_or(&[], |r| &r.1)
    }
    /// Une ligne de tableau. Son chemin finit par son numéro de ligne, donc il reste unique.
    pub fn objet(id: &str, fichier: &str, ligne: usize, texte: &str, titre: String, champs: Champs) -> Note {
        let titre = court(MISE_EN_FORME.replace_all(&titre, "").trim(), 200);
        Note {
            id: id.into(),
            chemin: format!("{fichier}:{ligne}"),
            champs,
            resume: titre.clone(),
            titre,
            corps: 0,
            theme: String::new(),
            sections: vec![],
            liens: vec![],
            relations: vec![],
            taille: tokens(texte),
            texte: texte.trim().into(),
            ligne,
            sans_objets: None,
        }
    }

    pub fn est_objet(&self) -> bool {
        self.ligne > 0
    }

    /// Le fichier où se trouve cette note ou cet objet.
    pub fn fichier(&self) -> &str {
        if self.est_objet() { self.chemin.rsplit_once(':').unwrap().0 } else { &self.chemin }
    }

    pub fn cherchable(&self) -> &str {
        self.sans_objets.as_deref().unwrap_or(&self.texte)
    }

    pub fn tete(&self) -> Vec<String> {
        if self.est_objet() {
            return [termes(&self.titre), vec![sans_accents(&self.id)]].concat();
        }
        termes(&format!("{} {} {}", self.titre, self.id, self.aliases().join(" ")))
    }
    pub fn milieu(&self) -> Vec<String> {
        let sections: Vec<&str> = self.sections.iter().map(|s| s.titre.as_str()).collect();
        if self.est_objet() {
            return vec![]; // le titre dit déjà tout
        }
        termes(&format!("{} {} {}", self.resume, self.sujets().join(" "), sections.join(" ")))
    }

    /// Ce que dit la note, sans ses dates ni son statut : ce que lit une note qui en dépend.
    pub fn empreinte(&self) -> String {
        empreinte(&format!("{} {} {}", self.titre, self.resume, self.contenu(&self.texte)))
    }

    /// Ce qu'un humain valide : le texte, plus ce sur quoi il s'appuie et ce qu'il remplace.
    /// Les objets d'un registre n'en font pas partie : chacun a son propre statut.
    pub fn empreinte_validee(&self) -> String {
        let liens = [self.relation("depend_de"), self.relation("remplace")].map(|x| x.join(", ")).join(" ; ");
        empreinte(&format!("{} {} {liens} {} {}", self.genre(), self.titre, self.resume, self.contenu(self.cherchable())))
    }

    pub fn lignes(&self, debut: usize, fin: usize) -> String {
        self.texte.split('\n').skip(debut - 1).take(fin + 1 - debut).collect::<Vec<_>>().join("\n")
    }

    /// Une section, ou à défaut un théorème, une définition ou un encadré, d'après un bout de son titre.
    pub fn passage(&self, nom: &str) -> Option<Section> {
        let cherche = espaces_simples(&sans_accents(nom));
        // « 2.1 » ne désigne pas « 2.10 ».
        let convient = |titre: &str| {
            let titre = espaces_simples(&sans_accents(titre));
            titre.match_indices(&cherche).any(|(i, m)| {
                !(m.ends_with(|c: char| c.is_ascii_digit()) && titre[i + m.len()..].starts_with(|c: char| c.is_ascii_digit()))
            })
        };
        if cherche.is_empty() {
            return None;
        }
        let copie = |s: &Section| Section { titre: s.titre.clone(), ligne: s.ligne, fin: s.fin, niveau: s.niveau };
        if let Some(s) = self.sections.iter().find(|s| convient(&s.titre)) {
            return Some(copie(s));
        }
        let lignes: Vec<&str> = self.texte.split('\n').collect();
        let titre = |l: &str| ENCADRE.captures(l).map(|c| c.get(1).or(c.get(2)).unwrap().as_str().to_string());
        let debut = (self.corps..lignes.len()).find(|i| titre(lignes[*i]).is_some_and(|t| convient(&t)))?;
        let encadre = lignes[debut].starts_with('>');
        let fin = (debut + 1..lignes.len()).find(|i| {
            let l = lignes[*i];
            if encadre { !l.starts_with('>') } else { TITRE.is_match(l) || ENCADRE.is_match(l) }
        }).unwrap_or(lignes.len());
        Some(Section { titre: titre(lignes[debut])?, ligne: debut + 1, fin, niveau: 7 })
    }

    fn contenu(&self, texte: &str) -> String {
        texte.split('\n').skip(self.corps).collect::<Vec<_>>().join("\n")
    }

    /// Pour chaque note dont celle-ci dépend, l'empreinte du texte connu à la dernière relecture.
    pub fn relu_avec(&self) -> Vec<(String, String)> {
        self.champs.liste("relu_avec").iter().filter_map(|x| x.rsplit_once(" = ")).map(|(n, e)| (n.into(), e.into())).collect()
    }

    pub fn analyser(racine: &Path, rel: String, relations: &[String]) -> Resultat<Note> {
        let texte = lire_texte(&racine.join(&rel))?;
        Ok(Note::depuis(texte, rel, relations))
    }

    pub fn depuis(texte: String, rel: String, relations: &[String]) -> Note {
        let lignes: Vec<&str> = texte.split('\n').collect();
        let (champs, corps) = lire_entete(&lignes);
        let (mut sections, mut liens): (Vec<Section>, Vec<(String, usize)>) = (vec![], vec![]);
        let (mut h1, mut premier, mut dans_code) = (String::new(), "", "");
        for (i, ligne) in lignes.iter().enumerate().skip(corps) {
            let nue = ligne.trim_start();
            if nue.starts_with("```") || nue.starts_with("~~~") {
                let marque = &nue[..3];
                if dans_code == marque {
                    dans_code = "";
                } else if dans_code.is_empty() {
                    dans_code = marque;
                }
                continue;
            }
            if !dans_code.is_empty() {
                continue;
            }
            if ligne.starts_with('#') {
                if let Some(t) = TITRE.captures(ligne) {
                    if t[1].len() == 1 && h1.is_empty() {
                        h1 = t[2].to_string();
                    } else {
                        sections.push(Section { titre: t[2].into(), ligne: i + 1, fin: lignes.len(), niveau: t[1].len() });
                    }
                    continue;
                }
            } else if premier.is_empty() && !nue.is_empty() && (!nue.starts_with(['|', '-', '*', '!', '<', '{', '$', '>']) || nue.starts_with("**")) {
                premier = nue;
            }
            if ligne.contains("[[") {
                for m in LIEN.captures_iter(&CODE.replace_all(ligne, "")) {
                    let avant = m[1].split('|').next().unwrap().split('#').next().unwrap();
                    let cible = avant.trim_end_matches('\\').trim();
                    if !cible.is_empty() {
                        liens.push((cible.into(), i + 1));
                    }
                }
            }
            if ligne.contains(".md") {
                for m in LIEN_MD.captures_iter(&CODE.replace_all(ligne, "")) {
                    if !m[1].contains("://") {
                        liens.push((m[1].replace("%20", " "), i + 1));
                    }
                }
            }
        }
        for k in 0..sections.len() {
            if let Some(x) = sections[k + 1..].iter().find(|x| x.niveau <= sections[k].niveau) {
                sections[k].fin = x.ligne - 1;
            }
        }
        let (parent, nom) = rel.rsplit_once('/').unwrap_or(("", &rel));
        let declare = champs.texte("theme");
        let theme = if declare.is_empty() { parent.to_string() } else { declare.trim_matches('/').to_string() };
        let mut id = nom.strip_suffix(".md").unwrap().to_string();
        if ["index", "readme"].contains(&id.to_lowercase().as_str()) && !parent.is_empty() {
            id = parent.rsplit('/').next().unwrap().into();
        }
        let ou = |a: &str, b: &str| {
            let t = champs.texte(a);
            if t.is_empty() { champs.texte(b) } else { t }
        };
        let mut titre = ou("titre", "title");
        if titre.is_empty() {
            titre = if h1.is_empty() { id.clone() } else { h1 };
        }
        let mut resume = ou("resume", "description");
        if resume.is_empty() && !premier.is_empty() {
            resume = court(&MISE_EN_FORME.replace_all(premier, ""), 160);
        }
        let relations = relations.iter().filter(|r| champs.lire(r).is_some()).map(|r| (r.clone(), cibles(&champs.liste(r)))).collect();
        let taille = tokens(&texte);
        Note { id, chemin: rel, champs, titre, resume, corps, theme, sections, liens, relations, taille, texte, ligne: 0, sans_objets: None }
    }
}
