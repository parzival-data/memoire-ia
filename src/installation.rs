//! Pose le modèle dans un projet. Les fichiers sont dans le programme : rien à télécharger.

use crate::note::{ecrire, lire_texte};
use std::path::Path;

macro_rules! modele {
    ($($nom:literal),* $(,)?) => { [$(($nom, include_str!(concat!("../modele/", $nom)))),*] };
}

const MODELE: [(&str, &str); 9] = modele![
    ".gitattributes", "AGENTS.md", "CLAUDE.md", "ETAT.md", "memoire.toml", ".claude/settings.json", ".codex/hooks.json", ".codex/rules/memoire.rules",
    ".github/workflows/memoire.yml",
];
const REGLES_COUCHE: &str = include_str!("../arbre-mere/AGENTS.md");
const CONFIG_COUCHE: &str = include_str!("../arbre-mere/memoire.toml");
const TITRE_COUCHE: &str = "## Projets reliés";

pub fn installer(cible: &Path, couche: bool) -> Result<String, String> {
    let mut sortie = String::new();
    for (nom, texte) in MODELE {
        let f = cible.join(nom);
        if f.exists() {
            sortie += &format!("{nom} : gardé, déjà présent\n");
            continue;
        }
        ecrire(&f, if couche && nom == "memoire.toml" { CONFIG_COUCHE } else { texte })?;
        sortie += &format!("{nom} : créé\n");
    }
    if couche {
        let f = cible.join("AGENTS.md");
        let actuel = lire_texte(&f)?;
        if !actuel.contains(TITRE_COUCHE) {
            let debut = REGLES_COUCHE.find(TITRE_COUCHE).unwrap_or(0);
            ecrire(&f, &format!("{}\n\n{}", actuel.trim_end(), &REGLES_COUCHE[debut..]))?;
            sortie += "AGENTS.md : règles d'une couche ajoutées\n";
        }
    }
    sortie += "\nEnsuite : remplis memoire.toml et ETAT.md, puis lance « memoire construire » et « memoire verifier ».\n\
               Si AGENTS.md existait déjà, recopie dedans la partie « Mémoire » du modèle.\n";
    Ok(sortie)
}
