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
const TITRES_COUCHE: [&str; 2] = ["## Projets reliés", "## Linked projects"];

/// Les textes propres à l'anglais. Les autres fichiers du modèle sont les mêmes, à quelques phrases près.
const MODELE_ANGLAIS: [(&str, &str); 3] =
    [("AGENTS.md", include_str!("../modele/en/AGENTS.md")), ("ETAT.md", include_str!("../modele/en/ETAT.md")), ("memoire.toml", include_str!("../modele/en/memoire.toml"))];
const REGLES_COUCHE_ANGLAISES: &str = include_str!("../modele/en/COUCHE.md");
const CONFIG_COUCHE_ANGLAISE: &str = include_str!("../modele/en/couche.toml");
const PHRASES_ANGLAISES: [(&str, &str); 11] = [
    ("Le programme memoire n'est pas installé : aucun contrôle automatique. Passe par index/accueil.md, et dis à l'humain de lancer l'installation décrite sur",
     "The memoire program is not installed: no automatic check. Use index/accueil.md, and tell the human to run the installation described on"),
    ("Une validation se fait au nom d'un humain : c'est à lui de l'accepter.", "An approval is made in the name of a human: it is theirs to accept."),
    ("pattern = [\"memoire\", \"valider\"]", "pattern = [\"memoire\", [\"approve\", \"valider\"]]"),
    ("match = [\"memoire valider choix --par ana\"]", "match = [\"memoire approve choice --by ana\", \"memoire valider choice --par ana\"]"),
    ("      \"Bash(memoire valider *)\",", "      \"Bash(memoire approve *)\",\n      \"Bash(memoire --root * approve *)\",\n      \"PowerShell(memoire approve *)\",\n      \"PowerShell(memoire --root * approve *)\",\n      \"Bash(memoire valider *)\","),
    ("La version de l'outil est fixée : change son numéro aux deux endroits pour en adopter une autre.", "The version of the tool is fixed: change its number in both places to adopt another one."),
    ("Installer l'outil", "Install the tool"),
    ("Vérifier la mémoire", "Check the memory"),
    ("Recalculer l'index", "Compute the index"),
    ("Index recalculé", "Index recomputed"),
    ("  verifier:\n", "  check:\n"),
];

/// Le texte de départ d'un fichier, vide s'il n'est pas dans le modèle.
pub fn modele(nom: &str) -> String {
    let texte = MODELE.iter().find(|m| m.0 == nom).map_or("", |m| m.1);
    if !crate::langue::anglais() {
        return texte.into();
    }
    match MODELE_ANGLAIS.iter().find(|m| m.0 == nom) {
        Some(m) => m.1.into(),
        None => PHRASES_ANGLAISES.iter().fold(texte.to_string(), |t, (fr, en)| t.replace(fr, en)),
    }
}

pub fn installer(cible: &Path, couche: bool) -> Result<String, String> {
    let mut sortie = String::new();
    for (nom, _) in MODELE {
        let f = cible.join(nom);
        if f.exists() {
            sortie += &f!("{nom} : gardé, déjà présent\n", "{nom}: kept, already there\n");
            continue;
        }
        ecrire(&f, &if couche && nom == "memoire.toml" { t!(CONFIG_COUCHE, CONFIG_COUCHE_ANGLAISE).to_string() } else { modele(nom) })?;
        sortie += &f!("{nom} : créé\n", "{nom}: created\n");
    }
    if couche {
        let f = cible.join("AGENTS.md");
        let actuel = lire_texte(&f)?;
        if !TITRES_COUCHE.iter().any(|t| actuel.contains(t)) {
            let regles = t!(REGLES_COUCHE, REGLES_COUCHE_ANGLAISES);
            let debut = regles.find(t!(TITRES_COUCHE[0], TITRES_COUCHE[1])).unwrap_or(0);
            ecrire(&f, &format!("{}\n\n{}", actuel.trim_end(), &regles[debut..]))?;
            sortie += t!("AGENTS.md : règles d'une couche ajoutées\n", "AGENTS.md: rules of a layer added\n");
        }
    }
    sortie += t!("\nEnsuite : remplis memoire.toml et ETAT.md, puis lance « memoire construire » et « memoire verifier ».\n", "\nNext: fill in memoire.toml and ETAT.md, then run “memoire build” and “memoire check”.\n");
    let manques = manques(cible);
    if !manques.is_empty() {
        sortie += t!("\nIl reste à compléter à la main les fichiers gardés :\n", "\nThe files that were kept still need to be completed by hand:\n");
        for (nom, manque) in &manques {
            sortie += &format!("- {nom} : {manque}\n");
        }
        for (nom, _) in manques {
            let texte = modele(nom);
            sortie += &f!("\n--- à ajouter dans {nom} ---\n{}\n", "\n--- to add to {nom} ---\n{}\n", texte.trim_end());
        }
    }
    Ok(sortie)
}

pub const CONTROLE_GITHUB: &str = ".github/workflows/memoire.yml";

/// Dit quand GitHub contrôle ce projet avec une autre version que ce programme.
pub fn version_fixee(racine: &Path) -> Option<String> {
    let ici = env!("CARGO_PKG_VERSION");
    let nombres = |v: &str| v.split('.').map(|x| x.parse().unwrap_or(0)).collect::<Vec<u32>>();
    let texte = lire_texte(&racine.join(CONTROLE_GITHUB)).ok()?;
    let fixees = texte.split("/memoire-ia/v").skip(1).filter_map(|x| x.split('/').next()).filter(|v| v.split('.').count() == 3 && v.chars().all(|c| c.is_ascii_digit() || c == '.'));
    let autre = fixees.into_iter().find(|v| nombres(v) != nombres(ici))?;
    Some(if nombres(autre) < nombres(ici) {
        f!("GitHub contrôle ce projet avec la version {autre}, et ce programme est la {ici}. Remplace v{autre} par v{ici} partout dans ce fichier", "GitHub checks this project with version {autre}, and this program is {ici}. Replace v{autre} with v{ici} everywhere in this file")
    } else {
        f!("ce projet suit la version {autre}, et ce programme est la {ici}, plus ancienne : réinstalle-le", "this project follows version {autre}, and this program is {ici}, older: install it again")
    })
}

/// Vrai si l'outil a été installé ici, et pas seulement réglé par un `memoire.toml`.
pub fn installee(racine: &Path) -> bool {
    let dit = |nom: &str, mot: &str| lire_texte(&racine.join(nom)).is_ok_and(|t| t.contains(mot));
    racine.join("index/accueil.md").exists() || dit("AGENTS.md", "memoire chercher") || dit("AGENTS.md", "memoire search")
        || [".claude/settings.json", ".claude/settings.local.json", ".codex/hooks.json"].iter().any(|f| dit(f, "memoire fin"))
}

/// Ce qui empêche la mémoire de servir dans un projet qui avait déjà ses fichiers.
pub fn manques(racine: &Path) -> Vec<(&'static str, &'static str)> {
    let sans = |nom: &str, mot: &str| lire_texte(&racine.join(nom)).is_ok_and(|t| !t.contains(mot));
    let mut sortie = vec![];
    if sans("AGENTS.md", "memoire chercher") && sans("AGENTS.md", "memoire search") {
        sortie.push(("AGENTS.md", t!("les règles de la mémoire n'y sont pas, donc l'IA ne sait pas s'en servir", "the rules of the memory are missing, so the AI does not know how to use it")));
    }
    if sans("CLAUDE.md", "ETAT.md") {
        sortie.push(("CLAUDE.md", t!("il ne charge pas ETAT.md au démarrage", "it does not load ETAT.md at startup")));
    }
    let local = lire_texte(&racine.join(".claude/settings.local.json")).is_ok_and(|t| t.contains("memoire fin"));
    if !local && sans(".claude/settings.json", "memoire fin") {
        sortie.push((".claude/settings.json", t!("le contrôle de fin de réponse n'est pas branché", "the end-of-answer check is not connected")));
    }
    if sans(".codex/hooks.json", "memoire fin") {
        sortie.push((".codex/hooks.json", t!("le contrôle de fin de réponse n'est pas branché", "the end-of-answer check is not connected")));
    }
    sortie
}
