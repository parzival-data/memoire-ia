//! Pose le modèle dans un projet. Les fichiers sont dans le programme : rien à télécharger.

use crate::note::{ecrire, lire_texte};
use crate::texte::empreinte;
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

/// La ligne qui dit de quelle version viennent des règles. Elle reste quand un projet les adapte.
fn marque(version: &str) -> String {
    f!("<!-- règles de memoire {version} -->", "<!-- rules of memoire {version} -->")
}

/// La version écrite par `marque`, et le texte sans cette ligne.
fn sans_marque(regles: &str) -> (Option<String>, String) {
    let lue = |l: &str| ["<!-- règles de memoire ", "<!-- rules of memoire "].iter().find_map(|d| l.trim().strip_prefix(d)?.strip_suffix(" -->").map(str::to_string));
    let version = regles.lines().find_map(lue);
    (version, regles.split_inclusive('\n').filter(|l| lue(l).is_none()).collect())
}

/// Ajoute la marque de cette version sous le titre des règles.
fn marquer(texte: &str, titre: &str) -> String {
    let Some((debut, _)) = partie(texte, titre) else { return texte.into() };
    let fin = debut + titre.len();
    format!("{}\n{}{}", &texte[..fin], marque(env!("CARGO_PKG_VERSION")), &texte[fin..])
}

/// Les règles posées dans un `AGENTS.md`, si l'outil les a écrites : leur titre, leur langue, leur place, et celles de cette version.
fn regles_posees(texte: &str) -> Vec<(&'static str, (usize, usize), &'static str)> {
    let mut l = vec![];
    for (titres, neuves) in [(["## Mémoire", "## Memory"], [MODELE[1].1, MODELE_ANGLAIS[0].1]), (TITRES_COUCHE, [REGLES_COUCHE, REGLES_COUCHE_ANGLAISES])] {
        if let Some((i, place)) = titres.iter().enumerate().find_map(|(i, t)| Some((i, partie(texte, t)?))) {
            let (a, b) = partie(neuves[i], titres[i]).unwrap_or((0, 0));
            l.push((titres[i], place, neuves[i][a..b].trim_end()));
        }
    }
    l
}

/// Vrai si une version de l'outil a posé ces règles telles quelles.
fn deja_posees(regles: &str) -> bool {
    REGLES_POSEES.lines().any(|l| l.ends_with(&empreinte(regles)))
}

/// Dit quand les règles que lisent les IA viennent d'une version plus ancienne : sans cela, rien ne le rappelle.
pub fn regles_en_retard(racine: &Path) -> Vec<String> {
    let texte = lire_texte(&racine.join("AGENTS.md")).unwrap_or_default();
    let mut l = vec![];
    for (titre, (debut, fin), neuve) in regles_posees(&texte) {
        let (version, regles) = sans_marque(&texte[debut..fin]);
        // Un titre « Mémoire » écrit par le projet pour autre chose n'est pas à nous.
        if empreinte(&regles) == empreinte(neuve) || !regles.contains("memoire ") {
            continue;
        }
        if deja_posees(&regles) {
            l.push(f!("« {titre} » vient d'une version plus ancienne : « memoire mettre-a-jour » la remplace", "“{titre}” comes from an older version: “memoire upgrade” replaces it"));
            continue;
        }
        // Les règles n'ont pas forcément changé depuis la version marquée.
        let memes = version.is_some_and(|v| REGLES_POSEES.lines().any(|x| x.starts_with(&format!("{v} ")) && x.ends_with(&empreinte(neuve))));
        if !memes {
            let marque = marque(env!("CARGO_PKG_VERSION"));
            l.push(f!("« {titre} » a été adapté et peut dater d'une version plus ancienne. Lance « memoire mettre-a-jour » pour voir les règles à jour, reprends ce qui manque, puis écris sous le titre : {marque}", "“{titre}” was adapted and may date from an older version. Run “memoire upgrade” to see the current rules, take what is missing, then write under the title: {marque}"));
        }
    }
    l
}

pub fn installer(cible: &Path, couche: bool) -> Result<String, String> {
    let mut sortie = String::new();
    for (nom, _) in MODELE {
        let f = cible.join(nom);
        if f.exists() {
            sortie += &f!("{nom} : gardé, déjà présent\n", "{nom}: kept, already there\n");
            continue;
        }
        ecrire(&f, &if couche && nom == "memoire.toml" { t!(CONFIG_COUCHE, CONFIG_COUCHE_ANGLAISE).to_string() } else if nom == "AGENTS.md" { marquer(&modele(nom), t!("## Mémoire", "## Memory")) } else { modele(nom) })?;
        sortie += &f!("{nom} : créé\n", "{nom}: created\n");
    }
    if couche {
        let f = cible.join("AGENTS.md");
        let actuel = lire_texte(&f)?;
        if !TITRES_COUCHE.iter().any(|t| actuel.contains(t)) {
            let regles = t!(REGLES_COUCHE, REGLES_COUCHE_ANGLAISES);
            let debut = regles.find(t!(TITRES_COUCHE[0], TITRES_COUCHE[1])).unwrap_or(0);
            ecrire(&f, &format!("{}\n\n{}", actuel.trim_end(), marquer(&regles[debut..], t!(TITRES_COUCHE[0], TITRES_COUCHE[1]))))?;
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

/// Les règles telles que les versions passées les ont posées. Reconnues mot pour mot, elles se remplacent sans rien perdre.
/// Un test exige les empreintes de la version en cours : garde celles des versions publiées.
const REGLES_POSEES: &str = include_str!("regles-posees.txt");

/// Passe un projet à la version de ce programme : le numéro contrôlé par GitHub, et les règles posées par l'outil si
/// personne ne les a modifiées. Les notes, `memoire.toml` et les autres réglages ne changent pas.
pub fn mettre_a_jour(racine: &Path) -> Result<Vec<String>, String> {
    let ici = env!("CARGO_PKG_VERSION");
    let mut dit = vec![];
    let controle = racine.join(CONTROLE_GITHUB);
    if let Some(autre) = autre_version(racine) {
        if nombres_de(&autre) > nombres_de(ici) {
            return Err(f!("Ce projet suit la version {autre}, plus récente que ce programme ({ici}). Réinstalle d'abord le programme.", "This project follows version {autre}, newer than this program ({ici}). Install the program again first."));
        }
        ecrire(&controle, &lire_texte(&controle)?.replace(&format!("/memoire-ia/v{autre}/"), &format!("/memoire-ia/v{ici}/")))?;
        dit.push(f!("{CONTROLE_GITHUB} : version {autre} remplacée par {ici}", "{CONTROLE_GITHUB}: version {autre} replaced by {ici}"));
    }
    let f = racine.join("AGENTS.md");
    let Ok(mut texte) = lire_texte(&f) else { return Ok(dit) };
    let mut change = false;
    // De la fin vers le début : remplacer l'une ne déplace pas l'autre.
    let mut posees = regles_posees(&texte);
    posees.sort_by_key(|p| std::cmp::Reverse(p.1));
    for (titre, (debut, fin), neuve) in posees {
        let ancienne = texte[debut..fin].to_string();
        let (_, regles) = sans_marque(&ancienne);
        if empreinte(&regles) == empreinte(neuve) {
            continue;
        }
        let neuve = marquer(neuve, titre);
        if deja_posees(&regles) {
            let suite = &ancienne[ancienne.trim_end().len()..];
            texte = format!("{}{neuve}{suite}{}", &texte[..debut], &texte[fin..]);
            change = true;
            dit.push(f!("AGENTS.md : « {titre} » remplacé par les règles de cette version", "AGENTS.md: “{titre}” replaced with the rules of this version"));
        } else {
            dit.push(f!("AGENTS.md : « {titre} » a été adapté à ce projet, il est gardé. Reprends à la main ce qui lui manque dans les règles de cette version :\n\n{neuve}\n", "AGENTS.md: “{titre}” was adapted to this project, it is kept. Take by hand what it lacks from the rules of this version:\n\n{neuve}\n"));
        }
    }
    if change {
        ecrire(&f, &texte)?;
    }
    Ok(dit)
}

/// D'un titre de niveau 2 au suivant.
fn partie(texte: &str, titre: &str) -> Option<(usize, usize)> {
    let debut = texte.match_indices(titre).map(|x| x.0).find(|i| (*i == 0 || texte[..*i].ends_with('\n')) && texte[i + titre.len()..].starts_with(['\n', '\r']))?;
    Some((debut, texte[debut..].find("\n## ").map_or(texte.len(), |k| debut + k)))
}

fn nombres_de(v: &str) -> Vec<u32> {
    v.split('.').map(|x| x.parse().unwrap_or(0)).collect()
}

/// La version, autre que celle de ce programme, avec laquelle GitHub contrôle ce projet.
fn autre_version(racine: &Path) -> Option<String> {
    let texte = lire_texte(&racine.join(CONTROLE_GITHUB)).ok()?;
    let mut fixees = texte.split("/memoire-ia/v").skip(1).filter_map(|x| x.split('/').next()).filter(|v| v.split('.').count() == 3 && v.chars().all(|c| c.is_ascii_digit() || c == '.'));
    fixees.find(|v| nombres_de(v) != nombres_de(env!("CARGO_PKG_VERSION"))).map(str::to_string)
}

/// Vrai si GitHub recalcule `index/` sur `main` et que le travail se fait ailleurs : y toucher ici créerait des conflits de fusion.
pub fn index_laisse_a_github(racine: &Path) -> bool {
    lire_texte(&racine.join(CONTROLE_GITHUB)).is_ok_and(|t| t.contains("memoire construire") || t.contains("memoire build"))
        && crate::git(racine, &["symbolic-ref", "--short", "-q", "HEAD"]).map_or_else(|_| crate::git(racine, &["rev-parse", "HEAD"]).is_ok(), |b| b.trim() != "main")
}

pub const CONTROLE_GITHUB: &str = ".github/workflows/memoire.yml";

/// Dit quand GitHub contrôle ce projet avec une autre version que ce programme.
pub fn version_fixee(racine: &Path) -> Option<String> {
    let ici = env!("CARGO_PKG_VERSION");
    let autre = autre_version(racine)?;
    Some(if nombres_de(&autre) < nombres_de(ici) {
        f!("GitHub contrôle ce projet avec la version {autre}, et ce programme est la {ici}. Lance « memoire mettre-a-jour »", "GitHub checks this project with version {autre}, and this program is {ici}. Run “memoire upgrade”")
    } else {
        f!("ce projet suit la version {autre}, et ce programme est la {ici}, plus ancienne : réinstalle-le", "this project follows version {autre}, and this program is {ici}, older: install it again")
    })
}

/// Vrai si l'outil a été installé ici, et pas seulement réglé par un `memoire.toml`.
pub fn installee(racine: &Path) -> bool {
    let dit = |nom: &str, mot: &str| lire_texte(&racine.join(nom)).is_ok_and(|t| t.contains(mot));
    racine.join("index/accueil.md").exists() || ["chercher", "search", "fiche", "card"].iter().any(|m| dit("AGENTS.md", &format!("memoire {m}")))
        || [".claude/settings.json", ".claude/settings.local.json", ".codex/hooks.json"].iter().any(|f| dit(f, "memoire fin"))
}

/// Ce qui empêche la mémoire de servir dans un projet qui avait déjà ses fichiers.
pub fn manques(racine: &Path) -> Vec<(&'static str, &'static str)> {
    let sans = |nom: &str, mot: &str| lire_texte(&racine.join(nom)).is_ok_and(|t| !t.contains(mot));
    let mut sortie = vec![];
    if ["chercher", "search", "fiche", "card"].iter().all(|m| sans("AGENTS.md", &format!("memoire {m}"))) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_regles_de_cette_version_seront_reconnues_par_les_suivantes() {
        let regles = [("fr", MODELE[1].1, "## Mémoire"), ("en", MODELE_ANGLAIS[0].1, "## Memory"), ("fr-couche", REGLES_COUCHE, TITRES_COUCHE[0]), ("en-couche", REGLES_COUCHE_ANGLAISES, TITRES_COUCHE[1])];
        for (nom, texte, titre) in regles {
            let (a, b) = partie(texte, titre).unwrap();
            let ligne = format!("{} {nom} {}", env!("CARGO_PKG_VERSION"), empreinte(&texte[a..b]));
            assert!(REGLES_POSEES.lines().any(|l| l == ligne), "à mettre dans src/regles-posees.txt, à la place de la ligne de la même version : {ligne}");
        }
    }
}
