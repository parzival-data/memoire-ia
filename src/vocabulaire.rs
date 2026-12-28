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
pub const CHAMPS: [&str; 15] = ["type", "titre", "resume", "statut", "maj", "verifie", "revoir_le", "doute", "sujets", "aliases", "id", "theme", "preuves", "valide_par", "decide_par"];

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
                return Err(format!("{ou} : « {m} » est un mot commun, son sens ne change pas. Prends un autre mot"));
            }
            if noyau.contains(&sens) { Ok(mot(m, sens)) } else { Err(format!("{ou} : « {m} » a pour sens {s}, attendu {}", noyau.join(", "))) }
        }).collect(),
        Some(_) => Err(format!("{ou} : écris mot = \"sens\"")),
    }
}

impl Mots {
    pub fn charger(table: &toml::Table) -> Result<Mots, String> {
        let mut v = Mots {
            statuts: lire(table.get("statuts"), "", "[statuts]", &STATUTS, "actif")?,
            champs: lire(table.get("champs"), "", "[champs]", &CHAMPS, "")?,
            relations: lire(table.get("relations"), "", "[relations]", &RELATIONS, "cite")?,
        };
        for (genre, t) in table.get("types").and_then(|t| t.as_table()).into_iter().flatten() {
            v.statuts.extend(lire(t.get("statuts"), genre, &format!("[types.{genre}] statuts"), &STATUTS, "actif")?);
            v.champs.extend(lire(t.get("champs"), genre, &format!("[types.{genre}] champs"), &CHAMPS, "")?);
        }
        Ok(v)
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
        self.champs.iter().find(|m| m.sens == champ && present(&m.mot)).map_or(champ, |m| m.mot.as_str())
    }
}
