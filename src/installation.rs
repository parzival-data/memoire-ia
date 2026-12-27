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

/// Le texte de départ d'un fichier, vide s'il n'est pas dans le modèle.
pub fn modele(nom: &str) -> &'static str {
    MODELE.iter().find(|m| m.0 == nom).map_or("", |m| m.1)
}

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
    sortie += "\nEnsuite : remplis memoire.toml et ETAT.md, puis lance « memoire construire » et « memoire verifier ».\n";
    let manques = manques(cible);
    if !manques.is_empty() {
        sortie += "\nIl reste à compléter à la main les fichiers gardés :\n";
        for (nom, manque) in &manques {
            sortie += &format!("- {nom} : {manque}\n");
        }
        for (nom, _) in manques {
            let texte = MODELE.iter().find(|m| m.0 == nom).unwrap().1;
            sortie += &format!("\n--- à ajouter dans {nom} ---\n{}\n", texte.trim_end());
        }
    }
    Ok(sortie)
}

/// Ce qui empêche la mémoire de servir dans un projet qui avait déjà ses fichiers.
pub fn manques(racine: &Path) -> Vec<(&'static str, &'static str)> {
    let sans = |nom: &str, mot: &str| lire_texte(&racine.join(nom)).is_ok_and(|t| !t.contains(mot));
    let mut sortie = vec![];
    if sans("AGENTS.md", "memoire chercher") {
        sortie.push(("AGENTS.md", "les règles de la mémoire n'y sont pas, donc l'IA ne sait pas s'en servir"));
    }
    if sans("CLAUDE.md", "ETAT.md") {
        sortie.push(("CLAUDE.md", "il ne charge pas ETAT.md au démarrage"));
    }
    let local = lire_texte(&racine.join(".claude/settings.local.json")).is_ok_and(|t| t.contains("memoire fin"));
    if !local && sans(".claude/settings.json", "memoire fin") {
        sortie.push((".claude/settings.json", "le contrôle de fin de réponse n'est pas branché"));
    }
    if sans(".codex/hooks.json", "memoire fin") {
        sortie.push((".codex/hooks.json", "le contrôle de fin de réponse n'est pas branché"));
    }
    sortie
}
