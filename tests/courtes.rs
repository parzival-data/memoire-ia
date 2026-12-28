//! Réponses courtes, et décisions écrites dans d'autres formes.

mod outils;
use outils::Essai;

#[test]
fn la_reponse_courte_est_un_choix_et_garde_les_alertes() {
    let e = Essai::nouveau("courte");
    e.projet("p", &["moi"], &[]);
    for k in 1..8 {
        e.note(&format!("p/notes/four-{k}"), "", &format!("Le four numéro {k} chauffe la pâte à pain.\n\n## Réglage\n\nOn règle le four {k} sur 230 degrés pour cuire la pâte à pain pendant quarante minutes."));
    }
    e.note("p/notes/four-neuf", "remplace: [\"[[four-1]]\"]\n", "Le four neuf cuit la pâte.");
    let (_, longue) = e.lancer("p", &["chercher", "four", "pain"]);
    let reglages = e.lire("p/memoire.toml");
    e.ecrire("p/memoire.toml", &format!("{reglages}[budgets]\nreponse = 80\n"));
    let (_, courte) = e.lancer("p", &["chercher", "four", "pain"]);
    let premiere = |t: &str| t.lines().next().unwrap().to_string();
    assert!(courte.len() * 2 < longue.len() && courte.contains("--max 6"), "{courte}");
    assert_eq!(premiere(&courte), premiere(&longue));
    assert_eq!(e.lancer("p", &["chercher", "four", "pain", "--max", "6"]).1, longue);
    e.ecrire("p/notes/four-1.md", &e.lire("p/notes/four-1.md").replace("resume:", "statut: remplace\nresume:"));
    let (_, dit) = e.lancer("p", &["chercher", "--tout", "four-1"]);
    assert!(dit.contains("⚠") && dit.contains("four-neuf"), "{dit}");
}

#[test]
fn les_fiches_de_decision_en_anglais_gardent_leur_statut() {
    let e = Essai::nouveau("fiches");
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"p\"\n[dossiers.types]\n\"docs/adr\" = \"decision\"\n[[objets]]\ntype = \"decision\"\nmotif = \"DEC-[0-9]+\"\nfichiers = [\"log.md\"]\nstatut = \"Status\"\nstatuts = { \"Accepted\" = \"valide\" }\n");
    e.ecrire("p/docs/adr/0001-use-files.md", "# 1. Use files\n\nDate: 2024-02-03\n\n## Status\n\nAccepted\n\n## Context\n\nStatus: rejected ideas are listed here.\n");
    e.ecrire("p/docs/adr/0002-use-git.md", "# 2. Use git\n\n- Status: proposed\n- Date: March 5, 2024\n\nKeep history.\n");
    e.ecrire("p/notes/libre.md", "# Libre\n\nStatus: Accepted\n\nUne note sans type.\n");
    e.ecrire("p/log.md", "# Log\n\n| ID | Decision | Status |\n|---|---|---|\n| DEC-4 | Use ink | Superseded by DEC-5 |\n| DEC-5 | Use pencils | Accepted |\n");
    let fiche = |n: &str| e.lancer("p", &["fiche", n]).1;
    assert!(fiche("0001-use-files").contains("decision · valide · maj 2024-02-03"), "{}", fiche("0001-use-files"));
    assert!(fiche("0002-use-git").contains("decision · propose · maj 2024-03-05"), "{}", fiche("0002-use-git"));
    assert!(fiche("libre").contains("sans statut · maj ?"), "{}", fiche("libre"));
    assert!(fiche("DEC-4").starts_with("Use ink") && fiche("DEC-4").contains("remplacée par DEC-5"), "{}", fiche("DEC-4"));
    let (code, dit) = e.lancer("p", &["verifier"]);
    assert!(!dit.contains("docs/adr") && !dit.contains("illisible") && code == 0, "{dit}");
}

#[test]
fn examiner_pese_le_demarrage() {
    let e = Essai::nouveau("poids");
    e.projet("p", &["moi"], &[]);
    e.ecrire("p/AGENTS.md", "# Règles\n\nPour trouver : `memoire chercher`. Commencer par [`suivi.md`](suivi.md). Détail dans `autre.md`.\n");
    e.ecrire("p/suivi.md", &format!("# Suivi\n\n{}\n", "Un long suivi tenu jour après jour. ".repeat(900)));
    e.ecrire("p/CLAUDE.md", "@AGENTS.md\n@ETAT.md\n");
    let (_, dit) = e.lancer("p", &["examiner"]);
    assert!(dit.contains("CLAUDE.md ~") && dit.matches("AGENTS.md ~").count() == 1 && dit.contains("ETAT.md ~") && dit.contains("peut-être à lire en entier : suivi.md ~"), "{dit}");
    assert!(dit.contains("Au démarrage") && dit.contains("suivi.md ~") && !dit.contains("autre.md ~"), "{dit}");
}
