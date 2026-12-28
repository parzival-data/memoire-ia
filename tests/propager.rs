//! Une règle ou une décision nouvelle : les textes à revoir sont proposés, une seule fois, et l'IA écrit en moins d'actions.

mod outils;
use outils::Essai;

fn club(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("p", &[], &[]);
    e.ecrire("p/README.md", "# Club\n\nL'inscription au club est ouverte à partir de 18 ans.\n");
    e.note("p/notes/accueil", "type: note\nsujets: [accueil]\n", "On vérifie que l'inscription au club se fait bien à 18 ans.");
    e.note("p/notes/materiel", "type: note\nsujets: [materiel]\n", "Le club prête des raquettes.");
    e.note("p/regles/age", "type: regle\nstatut: propose\n", "L'inscription au club demande 18 ans.");
    e.note("p/notes/budget", "type: note\ndepend_de: [\"[[age]]\"]\n", "Les cotisations.");
    e.commit("p");
    e.fin("p");
    e.commit("p");
    e
}

const NOUVELLE: [&str; 10] = ["nouveau", "regle", "Inscription au club dès 16 ans", "--resume", "L'inscription au club est ouverte dès 16 ans", "--sujets", "accueil, jeunes", "--texte", "Décidé en réunion.", "--remplace=age"];

#[test]
fn une_note_complete_en_une_commande() {
    let e = club("nouveau");
    let (code, dit) = e.lancer("p", &[&NOUVELLE[..], &["--depend-de", "accueil", "--decide-par", "Ana"]].concat());
    assert_eq!(code, 0, "{dit}");
    let note = e.lire("p/regles/inscription-au-club-des-16-ans.md");
    for x in ["type: regle\nstatut: propose\n", "sujets: [accueil, jeunes]\n", "remplace: [\"[[age]]\"]\n", "depend_de: [\"[[accueil]]\"]\n", "decide_par: Ana\n", "relu_avec: [\"accueil = ", "# Inscription au club dès 16 ans\n\nDécidé en réunion.\n"] {
        assert!(note.contains(x), "« {x} » absent de :\n{note}");
    }
    assert!(!e.lancer("p", &["verifier"]).1.contains("erreur   "), "{}", e.lancer("p", &["verifier"]).1);
    // Un lien vers une note absente est refusé avant d'écrire.
    let (code, dit) = e.lancer("p", &["nouveau", "note", "Autre", "--depend-de", "inconnue"]);
    assert!(code == 2 && !e.chemin("p/notes/autre.md").exists(), "{dit}");
}

#[test]
fn les_textes_du_meme_sujet_sont_proposes_une_fois() {
    let e = club("documents");
    let (_, dit) = e.lancer("p", &NOUVELLE);
    assert!(dit.contains("- README.md:3 (attend l'accord) : L'inscription au club est ouverte à partir de 18 ans."), "{dit}");
    assert!(dit.contains("- notes/accueil.md:") && !dit.contains("materiel") && !dit.contains("regles/age"), "{dit}");
    let fin = e.fin("p");
    assert!(!fin.contains("README.md") && fin.contains("budget s'appuie sur age"), "déjà dit à la création : {fin}");
    // Écrite à la main, la règle est vue à la fin de la réponse.
    let e = club("documents-main");
    e.note("p/regles/seize", "type: regle\nstatut: propose\n", "Rien.");
    e.ecrire("p/regles/seize.md", &e.lire("p/regles/seize.md").replace("Résumé de seize", "L'inscription au club est ouverte dès 16 ans"));
    let fin = e.fin("p");
    assert!(fin.contains("README.md:3") && fin.contains("tous en une fois"), "{fin}");
    assert!(!e.fin("p").contains("README.md"), "un rappel ne se répète pas");
    // Une note de travail ne déclenche rien, et le réglage éteint tout.
    let e = club("documents-non");
    e.ecrire("p/memoire.toml", &(e.lire("p/memoire.toml") + "[controles]\ndocuments = false\n"));
    assert!(!e.lancer("p", &NOUVELLE).1.contains("README.md"));
}

#[test]
fn une_decision_en_cours_de_remplacement_ne_reclame_rien() {
    let e = club("remplacement");
    e.note("p/regles/tarif", "type: regle\nstatut: propose\ndepend_de: [\"[[materiel]]\"]\n", "Vingt euros.");
    e.fin("p");
    e.commit("p");
    e.note("p/regles/tarif-neuf", "type: regle\nstatut: propose\nremplace: [\"[[tarif]]\"]\n", "Trente euros.");
    e.note("p/notes/materiel", "type: note\nsujets: [materiel]\n", "Le club ne prête plus rien.");
    let fin = e.fin("p");
    assert!(!fin.contains("- tarif dépend"), "{fin}");
    assert!(!e.lancer("p", &["verifier"]).1.contains("tarif.md : à revérifier"));
}

#[test]
fn un_appui_ecrit_dans_le_texte_est_propose() {
    let e = club("appui");
    e.note("p/notes/tournoi", "type: note\n", "Le tournoi a lieu tant que [[materiel]] tient. Voir aussi [[accueil]].");
    let fin = e.fin("p");
    assert!(fin.contains("- tournoi s'appuie sur [[materiel]]") && !fin.contains("[[accueil]]"), "{fin}");
    assert!(!e.fin("p").contains("[[materiel]]"));
    // Dit dès la création, et dans les deux langues pour le type.
    let (code, dit) = e.lancer("p", &["new", "rule", "Prêt du soir", "--texte", "Possible grâce à [[materiel]]."]);
    assert!(code == 0 && dit.contains("regles/pret-du-soir.md") && dit.contains("- pret-du-soir s'appuie sur [[materiel]]"), "{dit}");
    // La note citée va être remplacée : la règle qui la cite est nommée, pas une simple note.
    e.note("p/regles/salle", "type: regle\nstatut: propose\n", "La salle ferme tard.");
    e.note("p/regles/soiree", "type: regle\nstatut: propose\n", "Une soirée par mois, voir [[salle]].");
    e.note("p/notes/plan", "type: note\n", "Voir [[salle]].");
    e.fin("p");
    e.commit("p");
    e.lancer("p", &["nouveau", "regle", "Fermeture avancée", "--remplace", "salle"]);
    let fin = e.fin("p");
    assert!(fin.contains("- soiree cite salle, que fermeture-avancee propose de remplacer") && !fin.contains("- plan "), "{fin}");
}

#[test]
fn plusieurs_notes_en_une_commande() {
    let e = club("plusieurs");
    let (code, dit) = e.lancer("p", &["revu", "accueil", "materiel"]);
    assert!(code == 0 && dit.lines().count() == 2, "{dit}");
    let (_, dit) = e.lancer("p", &["impact", "age", "materiel"]);
    assert!(dit.contains("== age") && dit.contains("budget (notes/budget.md) via age") && dit.contains("== materiel"), "{dit}");
    // Une erreur sur la seconde n'écrit pas la première.
    let avant = e.lire("p/notes/accueil.md");
    e.ecrire("p/notes/accueil.md", &avant.replace("verifie: 2026-06-15\n", ""));
    assert_eq!(e.lancer("p", &["revu", "accueil", "inconnue"]).0, 2);
    assert!(!e.lire("p/notes/accueil.md").contains("verifie"));
}

#[test]
fn un_projet_lu_du_dehors_sans_note_montre_sa_presentation() {
    let e = Essai::nouveau("presentation");
    e.ecrire("page/README.md", "# Page\n\nJe construis un outil de jardinage.\n");
    e.projet("mere", &["prive"], &["page"]);
    let (_, dit) = e.lancer("mere", &["chercher", "jardinage", "--projets"]);
    assert!(dit.contains("README"), "{dit}");
    assert_eq!(e.lancer("mere", &["lire", "page:README"]).0, 0);
}

#[test]
fn les_tableaux_et_les_regles_des_ia_comptent_aussi() {
    let e = club("tableaux");
    e.note("p/notes/exigences", "type: note\n", "| N | Exigence |\n| --- | --- |\n| 1 | L'inscription au club est ouverte à 18 ans |");
    e.ecrire("p/AGENTS.md", "# Règles\n\nL'inscription au club est ouverte à 18 ans, vérifie-le.\n");
    let dit = e.lancer("p", &NOUVELLE).1;
    assert!(dit.contains("- AGENTS.md:3 (attend l'accord)") && dit.contains("- notes/exigences.md:") && dit.contains("La liste est incomplète"), "{dit}");
    // Rien de proche : l'outil le dit, au lieu de laisser croire que tout est à jour.
    let dit = e.lancer("p", &["nouveau", "decision", "Peindre le portail en vert"]).1;
    assert!(dit.contains("Aucun texte du même sujet n'a été trouvé"), "{dit}");
}
