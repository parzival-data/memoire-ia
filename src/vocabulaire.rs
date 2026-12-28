//! Les mots propres à un projet, rattachés à un petit noyau de sens commun.
//!
//! Chaque projet garde ses mots, à l'écriture comme à l'affichage. Les contrôles, la recherche et les projets
//! reliés ne lisent que le sens commun : c'est ce qui permet de relier deux projets qui ne parlent pas pareil.

use crate::note::Champs;
use crate::texte::sans_accents;

/// `actif` : aucun effet particulier. `clos` et `refuse` : plus rien à revérifier.
pub const STATUTS: [&str; 7] = ["propose", "valide", "remplace", "ouvert", "clos", "refuse", "actif"];
/// `depend_de` propage le doute, `cite` relie sans conséquence.
pub const RELATIONS: [&str; 4] = ["depend_de", "remplace", "contredit", "cite"];
pub const CHAMPS: [&str; 16] = ["type", "titre", "resume", "statut", "maj", "verifie", "revoir_le", "doute", "sujets", "aliases", "id", "theme", "preuves", "valide_par", "decide_par", "origine"];

/// Les mots d'un projet en anglais, compris et écrits sans réglage. Le premier de chaque sens est celui que l'outil écrit.
const STATUTS_EN: [(&str, &str); 14] = [
    ("proposed", "propose"), ("draft", "propose"), ("approved", "valide"), ("accepted", "valide"), ("valid", "valide"), ("implemented", "valide"), ("superseded", "remplace"), ("replaced", "remplace"),
    ("open", "ouvert"), ("closed", "clos"), ("done", "clos"), ("rejected", "refuse"), ("refused", "refuse"), ("active", "actif"),
];
const RELATIONS_EN: [(&str, &str); 5] = [("depends_on", "depend_de"), ("replaces", "remplace"), ("supersedes", "remplace"), ("contradicts", "contredit"), ("cites", "cite")];
const CHAMPS_EN: [(&str, &str); 13] = [
    ("title", "titre"), ("summary", "resume"), ("status", "statut"), ("updated", "maj"), ("checked", "verifie"), ("review_on", "revoir_le"), ("doubt", "doute"), ("topics", "sujets"),
    ("evidence", "preuves"), ("approved_by", "valide_par"), ("decided_by", "decide_par"), ("alias", "aliases"), ("origin", "origine"),
];

/// Le sens commun d'un statut, tel qu'il s'affiche.
pub fn dire_sens(sens: &str) -> &str {
    if crate::langue::anglais() { STATUTS_EN.iter().find(|x| x.1 == sens).map_or(sens, |x| x.0) } else { sens }
}

/// Un mot du projet et son sens. `genre` est vide si le mot vaut pour tous les types.
struct Mot {
    genre: String,
    mot: String,
    sens: String,
}

#[derive(Default)]
pub struct Mots {
    statuts: Vec<Mot>,
    champs: Vec<Mot>,
    relations: Vec<Mot>,
    anglais: bool,
}

/// Lit `mot = "sens"`, ou une simple liste de mots, qui prennent alors le sens `defaut`.
fn lire(v: Option<&toml::Value>, genre: &str, ou: &str, noyau: &[&str], defaut: &str) -> Result<Vec<Mot>, String> {
    let mot = |mot: &str, sens: &str| Mot { genre: genre.into(), mot: mot.into(), sens: sens.into() };
    match v {
        None => Ok(vec![]),
        Some(toml::Value::Array(l)) if !defaut.is_empty() => Ok(l.iter().filter_map(|x| x.as_str()).map(|x| {
            let connu = noyau.iter().find(|n| **n == sans_accents(x));
            mot(x, connu.unwrap_or(&defaut))
        }).collect()),
        Some(toml::Value::Table(t)) => t.iter().map(|(m, s)| {
            let sens = s.as_str().unwrap_or("");
            if !defaut.is_empty() && sens != m && noyau.contains(&m.as_str()) {
                return Err(f!("{ou} : « {m} » est un mot commun, son sens ne change pas. Prends un autre mot", "{ou}: “{m}” is a common word, its meaning does not change. Choose another word"));
            }
            if noyau.contains(&sens) { Ok(mot(m, sens)) } else { Err(f!("{ou} : « {m} » a pour sens {s}, attendu {}", "{ou}: “{m}” has the meaning {s}, expected {}", noyau.join(", "))) }
        }).collect(),
        Some(_) => Err(f!("{ou} : écris mot = \"sens\"", "{ou}: write word = \"meaning\"")),
    }
}

impl Mots {
    pub fn charger(table: &toml::Table) -> Result<Mots, String> {
        let mut v = Mots {
            statuts: lire(table.get("statuts"), "", "[statuts]", &STATUTS, "actif")?,
            champs: lire(table.get("champs"), "", "[champs]", &CHAMPS, "")?,
            relations: lire(table.get("relations"), "", "[relations]", &RELATIONS, "cite")?,
            anglais: false,
        };
        for (genre, t) in table.get("types").and_then(|t| t.as_table()).into_iter().flatten() {
            v.statuts.extend(lire(t.get("statuts"), genre, &format!("[types.{genre}] statuts"), &STATUTS, "actif")?);
            v.champs.extend(lire(t.get("champs"), genre, &format!("[types.{genre}] champs"), &CHAMPS, "")?);
        }
        Ok(v)
    }

    /// Ajoute les mots anglais, après ceux que le projet a déclarés : les siens l'emportent.
    pub fn en_anglais(mut self) -> Mots {
        let ajouter = |mots: &mut Vec<Mot>, noyau: &[(&str, &str)]| {
            for (mot, sens) in noyau {
                if !mots.iter().any(|m| m.genre.is_empty() && sans_accents(&m.mot) == *mot) {
                    mots.push(Mot { genre: String::new(), mot: mot.to_string(), sens: sens.to_string() });
                }
            }
        };
        ajouter(&mut self.statuts, &STATUTS_EN);
        ajouter(&mut self.champs, &CHAMPS_EN);
        ajouter(&mut self.relations, &RELATIONS_EN);
        self.anglais = true;
        self
    }

    fn chercher<'a>(mots: &'a [Mot], genre: &str, mot: &str) -> Option<&'a str> {
        let mot = sans_accents(mot);
        let pour = |g: &str| mots.iter().find(|m| m.genre == g && sans_accents(&m.mot) == mot).map(|m| m.sens.as_str());
        pour(genre).or_else(|| pour(""))
    }

    /// Le sens commun d'un statut, ou rien si le projet ne l'a pas déclaré.
    pub fn statut(&self, genre: &str, mot: &str) -> Option<&str> {
        Self::chercher(&self.statuts, genre, mot).or_else(|| STATUTS.iter().find(|s| **s == mot).copied())
    }

    /// Vrai si ce mot vient du projet, et non de l'outil : la note date alors sans doute d'avant lui.
    pub fn est_maison(&self, mot: &str) -> bool {
        let plat = sans_accents(mot);
        plat != "approved" && !STATUTS.contains(&plat.as_str()) && self.statuts.iter().any(|m| sans_accents(&m.mot) == plat)
    }

    /// Le mot qu'emploie ce projet pour un sens commun.
    pub fn mot_statut<'a>(&'a self, genre: &str, sens: &'a str) -> &'a str {
        let pour = |g: &str| self.statuts.iter().find(|m| m.genre == g && m.sens == sens).map(|m| m.mot.as_str());
        pour(genre).or_else(|| pour("")).unwrap_or(sens)
    }

    pub fn statuts_possibles(&self, genre: &str) -> String {
        let siens = self.statuts.iter().filter(|m| m.genre.is_empty() || m.genre == genre).map(|m| m.mot.as_str());
        siens.chain(STATUTS.iter().copied().filter(|s| !self.statuts.iter().any(|m| m.mot == *s))).collect::<Vec<_>>().join(", ")
    }

    pub fn relation(&self, mot: &str) -> Option<&str> {
        Self::chercher(&self.relations, "", mot).or_else(|| RELATIONS.iter().find(|r| **r == mot).copied())
    }

    /// Ajoute sous leur nom commun les champs que le projet écrit autrement.
    pub fn traduire(&self, champs: &mut Champs) {
        for tous in [true, false] {
            let genre = champs.texte("type"); // peut venir lui-même d'être traduit
            for m in self.champs.iter().filter(|m| if tous { m.genre.is_empty() } else { !m.genre.is_empty() && m.genre == genre }) {
                if champs.lire(&m.sens).is_none()
                    && let Some(v) = champs.0.iter().find(|x| sans_accents(&x.0) == sans_accents(&m.mot)).map(|x| x.1.clone())
                {
                    champs.poser(&m.sens, v);
                }
            }
        }
    }

    pub fn champ(&self, genre: &str, mot: &str) -> Option<&str> {
        Self::chercher(&self.champs, genre, mot).or_else(|| CHAMPS.iter().find(|c| **c == mot).copied())
    }

    /// Le nom sous lequel cet en-tête écrit déjà un champ commun.
    pub fn nom_ecrit<'a>(&'a self, champ: &'a str, present: impl Fn(&str) -> bool) -> &'a str {
        if present(champ) {
            return champ;
        }
        let siens = || self.champs.iter().filter(|m| m.sens == champ);
        siens().find(|m| present(&m.mot)).or_else(|| siens().find(|m| self.anglais && m.genre.is_empty())).map_or(champ, |m| m.mot.as_str())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn le_guide_liste_les_noms_reserves() {
        let guide = include_str!("../docs/guide.md");
        let ligne = guide.lines().find(|l| l.starts_with("**Noms réservés dans un en-tête")).unwrap();
        for nom in super::CHAMPS.iter().chain(&super::RELATIONS) {
            assert!(ligne.contains(&format!("`{nom}`")), "à ajouter dans docs/guide.md : {nom}");
        }
    }
}
