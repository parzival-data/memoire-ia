mod outils;
use outils::{Essai, git};

/// Éteint par défaut. Allumé, il note ce qui est demandé, sans changer une réponse ni laisser une trace dans Git.
#[test]
fn le_journal_d_usage_reste_local() {
    let e = Essai::nouveau("usage");
    e.projet("p", &[], &[]);
    e.note("p/notes/serre", "", "La serre ferme à 17 heures.");
    let avant = e.lancer("p", &["chercher", "serre"]).1;
    assert!(!e.chemin("p/.memoire").exists());
    let (code, dit) = e.lancer("p", &["usage"]);
    assert!(code == 2 && dit.contains("éteint"), "{dit}");
    let reglages = e.lire("p/memoire.toml");
    e.ecrire("p/memoire.toml", &format!("{reglages}\n[usage]\njournal = true\n"));
    git(&e, "p", &["init", "-q"]);
    git(&e, "p", &["add", "-A"]);
    assert_eq!(e.lancer("p", &["chercher", "serre"]).1, avant);
    e.lancer("p", &["chercher", "girafe"]);
    e.lancer("p", &["lire", "serre"]);
    assert!(e.lancer("p", &["usage", "la serre ferme à 20 heures, pas à 17"]).1.contains("notée"));
    let r = e.lancer("p", &["usage"]).1;
    for attendu in ["3 commandes", "- chercher : 2 ×", "- lire : 1 ×", "Recherches sans résultat : 1", " : girafe", "Corrections de l'humain : 1", "à 20 heures, pas à 17", "ajoute à AGENTS.md"] {
        assert!(r.contains(attendu), "{attendu}\n{r}");
    }
    let vu = std::process::Command::new("git").args(["status", "--porcelain", "-uall"]).current_dir(e.chemin("p")).output().unwrap();
    assert!(!String::from_utf8_lossy(&vu.stdout).contains(".memoire"), "Git ne doit rien voir");
    let json = e.lancer("p", &["usage", "--json"]).1;
    assert!(json.contains("\"sans_resultat\":[{") && json.contains("\"chercher\":{\"fois\":2"), "{json}");
    assert!(!e.lancer("p", &["verifier"]).1.contains("usage"), "le réglage est connu");
}

/// Un projet lu depuis un autre n'y reçoit rien : le journal reste là où la commande est lancée.
#[test]
fn un_projet_relie_ne_recoit_pas_de_journal() {
    let e = Essai::nouveau("usage-relie");
    e.projet("m", &[], &["p"]);
    e.projet("p", &[], &[]);
    e.note("p/notes/serre", "", "La serre ferme à 17 heures.");
    for x in ["m", "p"] {
        let reglages = e.lire(&format!("{x}/memoire.toml"));
        e.ecrire(&format!("{x}/memoire.toml"), &format!("{reglages}\n[usage]\njournal = true\n"));
    }
    e.lancer("m", &["chercher", "serre", "--projets"]);
    e.lancer("m", &["lire", "p:serre"]);
    assert!(e.lancer("m", &["usage"]).1.contains("2 commandes") && !e.chemin("p/.memoire").exists());
}
