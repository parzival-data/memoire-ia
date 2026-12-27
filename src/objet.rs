//! Un objet : une ligne de tableau qui commence par un identifiant déclaré dans `memoire.toml`.
//!
//! Il se cherche, se lit et se cite comme une note, mais reste dans son tableau : rien n'est recopié.

use crate::vocabulaire::STATUTS;
use crate::note::{Champs, Note, Valeur};
use crate::texte::*;
use regex::Regex;

pub struct Regle {
    genre: String,
    motif: Regex,
    fichiers: Vec<String>,
    titre: String,
    statut: String,
    statuts: Vec<(String, String)>,
}

const CLES: [&str; 6] = ["type", "motif", "fichiers", "titre", "statut", "statuts"];

impl Regle {
    pub fn lire(t: &toml::Value) -> Result<Regle, String> {
        let table = t.as_table().ok_or("chaque [[objets]] est un bloc avec « type » et « motif »")?;
        if let Some(cle) = table.keys().find(|c| !CLES.contains(&c.as_str())) {
            return Err(format!("[[objets]] : « {cle} » inconnu ({})", CLES.join(", ")));
        }
        let texte = |cle: &str| table.get(cle).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let (genre, motif) = (texte("type"), texte("motif"));
        if genre.is_empty() || motif.is_empty() {
            return Err("chaque [[objets]] doit avoir un « type » et un « motif »".into());
        }
        let statuts: Vec<(String, String)> = table.get("statuts").and_then(|v| v.as_table()).into_iter().flatten()
            .map(|(signe, v)| (signe.clone(), v.as_str().unwrap_or("").to_string())).collect();
        if let Some((signe, s)) = statuts.iter().find(|x| !STATUTS.contains(&x.1.as_str())) {
            return Err(format!("[[objets]] {genre} : « {signe} » mène à « {s} », attendu {}", STATUTS.join(", ")));
        }
        Ok(Regle {
            motif: Regex::new(&motif).map_err(|_| format!("[[objets]] {genre} : motif « {motif} » illisible"))?,
            fichiers: crate::memoire::textes(table.get("fichiers")),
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
        self.motif.find_iter(ligne).filter(move |m| {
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
        if self.statuts.is_empty() {
            let mot = sans_accents(cellule);
            return STATUTS.iter().find(|s| **s == mot).map_or(String::new(), |s| s.to_string());
        }
        self.statuts.iter().find(|x| cellule.contains(&x.0)).map_or(String::new(), |x| x.1.clone())
    }
}

/// Cellules d'une ligne de tableau. Un `|` échappé, dans un lien `[[a|b]]`, une formule `$|x|$` ou du code ne sépare rien.
fn cellules(ligne: &str) -> Vec<String> {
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
pub fn extraire(note: &mut Note, regles: &[Regle]) -> Vec<Note> {
    let regles: Vec<&Regle> = regles.iter().filter(|r| r.concerne(&note.chemin)).collect();
    if regles.is_empty() || !note.texte.contains('|') {
        return vec![];
    }
    let lignes: Vec<&str> = note.texte.split('\n').collect();
    let mut sortie = vec![];
    let mut entetes: Option<Vec<String>> = None;
    let mut dans_code = false;
    let mut masquees = vec![];
    for (i, ligne) in lignes.iter().enumerate().skip(note.corps) {
        let nue = ligne.trim_start();
        dans_code ^= nue.starts_with("```") || nue.starts_with("~~~");
        if dans_code || !nue.starts_with('|') {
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
        // Sans colonne déclarée pour le titre, la cellule la plus longue est la plus parlante.
        let titre = noms.iter().position(|n| *n == regle.titre).and_then(|k| siennes.get(k))
            .or_else(|| siennes.iter().skip(1).max_by_key(|c| c.chars().count())).cloned().unwrap_or_default();
        let mut champs = vec![("type".to_string(), Valeur::Texte(regle.genre.clone())),
                              ("statut".to_string(), Valeur::Texte(regle.lire_statut(noms, &siennes)))];
        for (nom, c) in noms.iter().zip(&siennes).skip(1) {
            if !champs.iter().any(|x| x.0 == *nom) {
                champs.push((nom.clone(), Valeur::Texte(c.clone())));
            }
        }
        sortie.push(Note::objet(id, &note.chemin, i + 1, ligne, titre, Champs(champs)));
        masquees.push(i);
    }
    if !masquees.is_empty() {
        let mut restantes = lignes;
        for i in masquees {
            restantes[i] = "";
        }
        note.sans_objets = Some(restantes.join("\n"));
    }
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
