//! Ce que des projets de formes différentes demandent : cours, travail à plusieurs, arbre mère, journal.

mod outils;
use outils::Essai;
use std::process::Command;

const SUITES: &str = "---\nresume: Les suites.\nmaj: 2026-06-15\n---\n# Suites\n\n## Convergence\n\n\
    **Théorème 2.3 (Bolzano-Weierstrass).** Toute suite bornée a une valeur d'adhérence.\n\n\
    **Théorème 2.4 (Cesàro).** La moyenne converge aussi.\n\nPreuve avec $\\lambda$.\n\n\
    **Théorème 2.40.** Autre.\n\n> [!definition] Valeur d'adhérence\n> Limite d'une suite extraite.\n\nSuite du texte.\n";

fn cours(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("p", &[], &[]);
    e.ecrire("p/notes/suites.md", SUITES);
    e.ecrire("p/notes/series.md", "---\nresume: Les séries.\nmaj: 2026-06-15\ndepend_de: [\"[[suites#Théorème 2.4]]\"]\n---\n# Séries\n\nAvec λ.\n");
    e.commit("p");
    e
}

#[test]
fn une_note_peut_dependre_d_un_seul_theoreme() {
    let e = cours("theoreme");
    assert_eq!(e.fin("p"), "");
    assert!(e.lire("p/notes/series.md").contains("relu_avec: [\"suites#Théorème 2.4 = "));
    e.commit("p");
    e.ecrire("p/notes/suites.md", &SUITES.replace("bornée", "réelle bornée"));
    assert_eq!(e.fin("p"), "");
    assert!(e.lancer("p", &["verifier"]).1.contains("0 erreur(s), 0 avertissement(s)"));
    e.ecrire("p/notes/suites.md", &SUITES.replace("$\\lambda$", "$\\mu$"));
    assert!(e.fin("p").contains("- series dépend de suites#Théorème 2.4"));
    e.lancer("p", &["revu", "series"]);
    assert!(!e.lancer("p", &["verifier"]).1.contains("à revérifier"));
    e.ecrire("p/notes/suites.md", &SUITES.replace("2.4 ", "2.5 "));
    let (code, texte) = e.lancer("p", &["verifier"]);
    assert!(code == 0 && texte.contains("à revérifier") && texte.contains("pas de passage « Théorème 2.4 » dans suites"), "{texte}");
}

#[test]
fn un_theoreme_se_lit_seul() {
    let e = cours("lire");
    let lire = |nom: &str| e.lancer("p", &["lire", nom]).1;
    let cesaro = lire("suites#cesaro");
    assert!(cesaro.contains("La moyenne") && cesaro.contains("Preuve avec") && !cesaro.contains("bornée") && !cesaro.contains("Autre"), "{cesaro}");
    assert_eq!(lire("suites#Théorème 2.4"), cesaro);
    let definition = lire("suites#valeur d'adhérence");
    assert!(definition.contains("extraite") && !definition.contains("Suite du texte"), "{definition}");
}

#[test]
fn une_lettre_grecque_se_cherche_sous_ses_deux_formes() {
    let e = cours("grec");
    for mot in ["λ", "lambda"] {
        let texte = e.lancer("p", &["chercher", mot]).1;
        assert!(texte.contains("suites ") && texte.contains("series "), "{texte}");
    }
    e.note("p/notes/russe", "", "Производная функции.");
    assert!(e.lancer("p", &["chercher", "производная"]).1.contains("russe"));
}

#[test]
fn un_mot_du_journal_est_signale() {
    let e = cours("journal");
    e.ecrire("p/journal/juin.md", "# Juin\n\nEssai du moteur.\n");
    let texte = e.lancer("p", &["chercher", "moteur"]).1;
    assert!(texte.contains("Ajoute --tout pour moteur") && !texte.contains("n'existe nulle part"), "{texte}");
    assert!(e.lancer("p", &["chercher", "moteur", "--tout"]).1.contains("journal/juin.md"));
    e.projet("mere", &[], &["p"]);
    let texte = e.lancer("mere", &["chercher", "moteur", "--projets"]).1;
    assert!(texte.contains("[p] Ajoute --tout pour moteur") && !texte.contains("n'existe nulle part"), "{texte}");
}

#[test]
fn un_projet_illisible_ne_bloque_pas_les_autres() {
    let e = cours("illisible");
    e.projet("casse", &[], &[]);
    e.projet("mere", &[], &["casse", "p", "parti"]);
    e.commit("mere");
    e.ecrire("casse/memoire.toml", "[projet\n");
    let texte = e.lancer("mere", &["chercher", "moyenne", "--projets"]).1;
    assert!(texte.contains("p:suites") && texte.contains("réglages illisibles : casse") && texte.contains("copie locale : parti"), "{texte}");
    for commande in [&["themes"][..], &["ou", "moyenne"], &["projets"], &["construire"]] {
        assert_eq!(e.lancer("mere", commande).0, 0, "{commande:?}");
    }
    assert!(!e.fin("mere").contains("illisible"));
    let (code, texte) = e.lancer("mere", &["verifier"]);
    assert!(code == 1 && texte.contains("« casse » est ignoré") && texte.contains("« parti » introuvable"), "{texte}");
    assert!(!e.lire("mere/index/controles.md").contains("parti"), "l'index ne dépend pas de la machine");
}

#[test]
fn deux_branches_qui_recalculent_l_index_fusionnent() {
    let e = Essai::nouveau("fusion");
    let d = e.chemin("p");
    let git = |mots: &[&str]| Command::new("git").args(["-c", "user.name=t", "-c", "core.autocrlf=false"]).args(mots).current_dir(&d).output().unwrap().status.success();
    assert!(outils::programme().arg("installer").arg(&d).output().unwrap().status.success());
    e.note("p/notes/base", "", "Base.");
    e.lancer("p", &["construire"]);
    e.commit("p");
    for (branche, note) in [("luc", "un"), ("ana", "deux")] {
        assert!(git(&["switch", "-q", "-c", branche, "main"]));
        e.note(&format!("p/notes/{note}"), "", "Texte.");
        e.lancer("p", &["construire"]);
        assert!(git(&["add", "-A"]) && git(&["commit", "-q", "-m", "x"]));
    }
    assert!(git(&["merge", "-q", "--no-edit", "luc"]), "conflit");
    assert_eq!(e.lancer("p", &["construire"]).0, 0);
    assert!(e.lire("p/index/accueil.md").contains("3 notes"));
    e.note("p/notes/un", "", "a\n<<<<<<< HEAD\nx\n=======\ny\n>>>>>>> luc");
    assert!(e.lancer("p", &["verifier"]).1.contains("fusion Git inachevée"));
}
