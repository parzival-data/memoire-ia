//! Ce que l'outil ne doit jamais abîmer : un fichier hors du projet, des accents, une page écrite à la main, un accord donné.

mod outils;
use outils::{Essai, git};
use std::fs;

/// Un thème vient d'un en-tête, donc parfois d'un tiers.
#[test]
fn un_theme_n_ecrit_jamais_hors_de_l_index() {
    let e = Essai::nouveau("theme-dehors");
    e.projet("a/p", &[], &[]);
    e.note("a/p/notes/essai", "theme: ../../../evade/x\n", "Essai.");
    e.note("a/p/notes/autre", "theme: \"mesures: C\\\\D\"\n", "Essai.");
    let (code, r) = e.lancer("a/p", &["construire"]);
    assert_eq!(code, 0, "{r}");
    assert_eq!(fs::read_dir(e.chemin("a")).unwrap().count(), 1, "rien à côté du projet");
    assert!(e.chemin("a/p/index/themes/evade/x.md").exists() && !e.chemin("a/p/...md").exists());
    assert!(fs::read_dir(e.chemin("a/p/index/themes")).unwrap().flatten().all(|f| !f.file_name().to_string_lossy().contains([':', '\\'])));
    assert!(!e.lancer("a/p", &["verifier"]).1.contains("en retard"));
}

/// Une page écrite à la main dans `index/` n'est pas effacée.
#[test]
fn construire_n_efface_pas_une_page_ecrite_a_la_main() {
    let e = Essai::nouveau("index-main");
    e.projet("p", &[], &[]);
    e.note("p/notes/essai", "", "Essai.");
    e.ecrire("p/index/a-moi.md", "# À moi\n");
    let (code, r) = e.lancer("p", &["construire"]);
    assert!(code != 0 && r.contains("index/a-moi.md n'a pas été créé par cet outil"), "{r}");
    assert_eq!(e.lire("p/index/a-moi.md"), "# À moi\n");
}

/// Récrire une note en Latin-1 perdrait ses accents pour de bon.
#[test]
fn une_note_qui_n_est_pas_en_utf8_n_est_jamais_recrite() {
    let e = Essai::nouveau("latin1");
    e.projet("p", &[], &[]);
    e.ecrire("p/src/a.py", "def total():\n    return 12\n");
    let octets = b"---\ntype: note\nresume: essai\nmaj: 2026-06-01\n---\n# Caf\xe9\n\nLe programme `src/a.py` sert le caf\xe9.\n";
    fs::create_dir_all(e.chemin("p/notes")).unwrap();
    fs::write(e.chemin("p/notes/cafe.md"), octets).unwrap();
    e.commit("p");
    git(&e, "p", &["mv", "src/a.py", "src/b.py"]);
    let r = e.fin("p");
    assert!(r.contains("notes/cafe.md:8 cite src/a.py") && !r.contains("L'outil a corrigé"), "{r}");
    let (code, r) = e.lancer("p", &["revu", "cafe"]);
    assert!(code != 0 && r.contains("n'est pas en UTF-8"), "{r}");
    assert!(e.lancer("p", &["verifier"]).1.contains("notes/cafe.md : ce fichier n'est pas en UTF-8"));
    assert_eq!(fs::read(e.chemin("p/notes/cafe.md")).unwrap(), octets);
}

/// Deux fichiers vides se ressemblent sans être le même.
#[test]
fn un_fichier_vide_n_est_pas_un_renommage() {
    let e = Essai::nouveau("vide");
    e.projet("p", &[], &[]);
    e.ecrire("p/src/ancien/__init__.py", "");
    e.note("p/notes/paquet", "", "Le paquet commence dans `src/ancien/__init__.py`.");
    e.commit("p");
    git(&e, "p", &["rm", "-q", "src/ancien/__init__.py"]);
    e.ecrire("p/outils/vide.txt", "\n");
    let r = e.fin("p");
    assert!(!r.contains("devient") && r.contains("cite src/ancien/__init__.py, qui n'existe plus"), "{r}");
    assert!(e.lire("p/notes/paquet.md").contains("`src/ancien/__init__.py`"));
}

/// Un CHANGELOG ou une page de site n'est pas une note : le contrôle de fin n'y met pas de date.
#[test]
fn fin_n_ecrit_que_dans_les_notes() {
    let e = Essai::nouveau("pas-des-notes");
    e.projet("p", &[], &[]);
    let fichiers = [("CHANGELOG.md", "# Changelog\n"), ("tests/cas.md", "cas\n"), ("site/accueil.md", "---\ntitle: Accueil\nlayout: page\n---\nBonjour\n")];
    fichiers.iter().for_each(|(f, t)| e.ecrire(&format!("p/{f}"), t));
    e.note("p/notes/vraie", "", "Une note.");
    e.commit("p");
    for f in ["CHANGELOG.md", "tests/cas.md", "site/accueil.md", "notes/vraie.md"] {
        e.ecrire(&format!("p/{f}"), &format!("{}Une ligne de plus.\n", e.lire(&format!("p/{f}"))));
    }
    e.fin("p");
    for (f, t) in fichiers {
        assert_eq!(e.lire(&format!("p/{f}")), format!("{t}Une ligne de plus.\n"));
    }
    assert!(e.lire("p/notes/vraie.md").contains("maj: 2026-06-15"));
}

/// Lire la dernière et changer la première ferait annoncer un accord qui n'a pas eu lieu.
#[test]
fn un_champ_ecrit_deux_fois_ne_se_valide_pas() {
    let e = Essai::nouveau("double");
    e.projet("p", &[], &[]);
    e.ecrire("p/decisions/choix.md", "---\ntype: decision\nstatut: propose\nresume: Un choix.\nstatut: propose\nmaj: 2026-06-01\n---\n# Choix\n\nTexte.\n");
    let avant = e.lire("p/decisions/choix.md");
    let (code, r) = e.lancer("p", &["valider", "choix", "--par", "ana"]);
    assert!(code != 0 && r.contains("champ écrit deux fois dans l'en-tête : statut"), "{r}");
    assert_eq!(e.lire("p/decisions/choix.md"), avant);
    assert!(e.lancer("p", &["verifier"]).1.contains("champ écrit deux fois dans l'en-tête : statut"));
}

/// Une décision validée puis modifiée attend un nouvel accord : l'outil n'y touche pas, même pour un chemin.
#[test]
fn un_renommage_ne_corrige_pas_une_note_validee_puis_modifiee() {
    let e = Essai::nouveau("validee-modifiee");
    e.projet("p", &[], &[]);
    e.ecrire("p/src/a.py", "def total():\n    return 12\n");
    e.note("p/decisions/choix", "type: decision\nstatut: propose\n", "Le calcul est dans `src/a.py`.");
    assert_eq!(e.lancer("p", &["valider", "choix", "--par", "ana"]).0, 0);
    e.ecrire("p/decisions/choix.md", &format!("{}Ajout sans accord.\n", e.lire("p/decisions/choix.md")));
    e.commit("p");
    git(&e, "p", &["mv", "src/a.py", "src/b.py"]);
    let r = e.fin("p");
    assert!(r.contains("decisions/choix.md") && e.lire("p/decisions/choix.md").contains("`src/a.py`"), "{r}");
}
