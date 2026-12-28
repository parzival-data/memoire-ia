//! Chaque projet garde ses mots ; les projets reliés se comprennent par le sens commun.

mod outils;
use outils::Essai;

const VERGER: &str = r#"
[projet]
nom = "verger"
[statuts]
relu = "propose"
"acté" = "valide"
"périmé" = "remplace"
[relations]
demontre = "depend_de"
illustre = "cite"
[champs]
modifie = "maj"
[types.choix]
sens = "decision"
dossier = "choix"
[types.fiche]
dossier = "fiches"
validation = "ia"
"#;

const CUISINE: &str = r#"
[projet]
nom = "cuisine"
[types.recette]
dossier = "recettes"
validation = "ia"
afficher = ["echeance", "qui"]
statuts = { a-tester = "ouvert", servie = "clos" }
champs = { echeance = "revoir_le", a_verifier = "doute" }
[types.note]
statuts = ["vivant"]
"#;

fn foret(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    // La cuisine et le verger ne parlent pas pareil ; une couche les relie, l'arbre mère est au-dessus.
    e.projet("verger", &[], &[]);
    e.projet("cuisine", &[], &[]);
    e.projet("maison", &["ana"], &["verger", "cuisine"]);
    e.projet("mere", &["ana"], &["maison"]);
    e.ecrire("verger/memoire.toml", VERGER);
    e.ecrire("cuisine/memoire.toml", CUISINE);
    e.ecrire("verger/fiches/sol.md", "---\ntype: fiche\nid: SOL-1\nresume: Sol argileux.\nmodifie: 2026-06-01\n---\n# Sol\n\nArgile.\n");
    e.ecrire("verger/fiches/semis.md", "---\ntype: fiche\nresume: Semer des pois.\nmodifie: 2026-06-01\nrelations:\n  - type: demontre\n    cible: SOL-1\nillustre: libre\n---\n# Semis\n\nPois.\n");
    e.ecrire("verger/choix/pois.md", "---\ntype: choix\nstatut: relu\nresume: Planter des pois nains.\nmodifie: 2026-06-01\n---\n# Pois nains\n\nNains.\n");
    e.ecrire("cuisine/recettes/soupe.md", "---\ntype: recette\nstatut: a-tester\nresume: Soupe de pois.\nmaj: 2026-06-01\necheance: 2026-06-10\nqui: ana\na_verifier: oui\n---\n# Soupe\n\nPois.\n");
    e.ecrire("cuisine/recettes/tarte.md", "---\ntype: recette\nstatut: servie\nresume: Tarte aux pommes.\nmaj: 2026-06-01\necheance: 2026-06-10\n---\n# Tarte\n\nPommes.\n");
    e.ecrire("maison/notes/menu.md", "---\nresume: Menu de juin.\nmaj: 2026-06-01\ndepend_de: [\"[[verger:pois]]\", \"[[cuisine:soupe]]\"]\n---\n# Menu\n\nPois.\n");
    for p in ["verger", "cuisine", "maison", "mere"] {
        e.commit(p);
    }
    e
}

#[test]
fn un_projet_garde_ses_mots() {
    let e = foret("mots");
    let (code, dit) = e.lancer("verger", &["verifier"]);
    assert!(code == 0 && dit.contains("0 erreur(s), 0 avertissement(s)"), "{dit}");
    assert!(e.lancer("verger", &["impact", "sol"]).1.contains("semis"));
    let fiche = e.lancer("verger", &["fiche", "semis"]).1;
    assert!(fiche.contains("demontre → SOL-1") && !fiche.contains("illustre"), "{fiche}");
    // Le doute se propage par la relation du projet.
    assert_eq!(e.fin("verger"), "");
    e.ecrire("verger/fiches/sol.md", &e.lire("verger/fiches/sol.md").replace("Argile", "Sable"));
    let dit = e.fin("verger");
    assert!(dit.contains("semis dépend de SOL-1"), "{dit}");
    let sol = e.lire("verger/fiches/sol.md");
    assert!(sol.contains("modifie: 2026-06-15") && !sol.contains("maj:"), "la date garde le nom du projet : {sol}");
}

#[test]
fn valider_ecrit_le_mot_du_projet() {
    let e = foret("acte");
    assert!(e.lancer("verger", &["chercher", "nains"]).1.contains("proposition, pas une décision"));
    e.ecrire("verger/choix/geants.md", "---\ntype: choix\nstatut: relu\nresume: Planter des pois géants.\nmodifie: 2026-06-02\nremplace: [\"[[pois]]\"]\n---\n# Pois géants\n\nGéants.\n");
    assert_eq!(e.lancer("verger", &["valider", "geants", "--par", "ana"]).0, 0);
    assert!(e.lire("verger/choix/geants.md").contains("statut: acté"));
    assert!(e.lire("verger/choix/pois.md").contains("statut: périmé"));
    assert!(e.lancer("verger", &["verifier"]).1.contains("0 erreur(s)"));
    let cree = e.lancer("verger", &["nouveau", "choix", "Clôture"]).1;
    assert!(cree.contains("choix/2026-06-15-cloture.md"), "{cree}");
    assert!(e.lire("verger/choix/2026-06-15-cloture.md").contains("statut: relu"));
}

#[test]
fn les_statuts_et_les_champs_se_declarent_par_type() {
    let e = foret("types");
    let liste = e.lancer("cuisine", &["liste", "--type", "recette"]).1;
    assert!(liste.contains("echeance : 2026-06-10 · qui : ana"), "{liste}");
    let revoir = e.lancer("cuisine", &["a-revoir"]).1;
    assert!(revoir.contains("soupe") && !revoir.contains("tarte"), "une recette servie n'a plus d'échéance : {revoir}");
    assert!(e.lancer("cuisine", &["chercher", "soupe"]).1.contains("⚠ marquée incertaine"));
    e.note("cuisine/notes/frigo", "statut: vivant\n", "Froid.");
    assert_eq!(e.lancer("cuisine", &["verifier"]).0, 0);
    // Un statut ne vaut que pour le type qui le déclare.
    e.note("cuisine/notes/four", "statut: a-tester\n", "Chaud.");
    let dit = e.lancer("cuisine", &["verifier"]).1;
    assert!(dit.contains("four.md : statut « a-tester » inconnu (vivant, propose"), "{dit}");
}

#[test]
fn des_projets_aux_mots_differents_restent_relies() {
    let e = foret("foret");
    for depuis in ["maison", "mere"] {
        let dit = e.lancer(depuis, &["chercher", "pois", "--projets"]).1;
        assert!(dit.contains("verger:pois:7 [choix (decision) · relu (propose)]") && dit.contains("⚠ proposition, pas une décision"), "{depuis} : {dit}");
        assert!(dit.contains("cuisine:soupe:12 [recette · a-tester (ouvert)]"), "{depuis} : {dit}");
        // Le type commun trouve les décisions, quel que soit leur nom dans le projet.
        let dit = e.lancer(depuis, &["chercher", "pois", "--projets", "--type", "decision"]).1;
        assert!(dit.contains("verger:pois") && !dit.contains("cuisine:soupe"), "{depuis} : {dit}");
    }
    // Un changement en bas se voit dans la couche, et le remplacement aussi, avec les mots du verger.
    assert_eq!(e.fin("maison"), "");
    e.ecrire("verger/choix/pois.md", &e.lire("verger/choix/pois.md").replace("Nains.", "Grimpants."));
    let dit = e.lancer("maison", &["verifier"]).1;
    assert!(dit.contains("à revérifier : verger:pois a changé"), "{dit}");
    e.ecrire("verger/choix/pois.md", &e.lire("verger/choix/pois.md").replace("relu", "périmé"));
    let dit = e.lancer("maison", &["verifier"]).1;
    assert!(dit.contains("s'appuie sur verger:pois, qui est remplacée"), "{dit}");
    // Rien n'a été déclaré au-dessus : la couche et la mère gardent leur configuration d'origine.
    assert!(!e.lire("mere/memoire.toml").contains("statuts") && !e.lire("maison/memoire.toml").contains("statuts"));
}

#[test]
fn un_sens_inconnu_se_dit() {
    let e = foret("sens");
    e.ecrire("verger/memoire.toml", "[statuts]\nrelu = \"presque\"\n");
    let (code, dit) = e.lancer("verger", &["verifier"]);
    assert!(code == 2 && dit.contains("« relu » a pour sens \"presque\", attendu propose, valide"), "{dit}");
}

#[test]
fn examiner_propose_sans_rien_ecrire() {
    let e = foret("examiner");
    let brute = "[projet]\nnom = \"verger\"\n";
    e.ecrire("verger/memoire.toml", brute);
    let dit = e.lancer("verger", &["examiner"]).1;
    for attendu in ["relu = \"actif\"  # 1 note(s)", "demontre = \"depend_de\"", "modifie = \"maj\"  # 3 note(s)", "[types.fiche]  # 2 note(s)", "dossier = \"choix\""] {
        assert!(dit.contains(attendu), "{attendu} absent de : {dit}");
    }
    assert_eq!(e.lire("verger/memoire.toml"), brute);
    // La proposition se colle telle quelle.
    let propose = dit.split_once("d'après les mots :\n").unwrap().1;
    e.ecrire("verger/memoire.toml", &format!("{brute}{propose}"));
    let dit = e.lancer("verger", &["verifier"]).1;
    assert!(dit.contains("0 erreur(s)"), "{dit}");
}

#[test]
fn examiner_ne_propose_pas_une_alerte_partout() {
    let e = Essai::nouveau("doutes");
    e.projet("p", &[], &[]);
    for i in 0..6 {
        e.note(&format!("p/notes/fiche-{i}"), "statut: relu\na_verifier: la source\n", "Un prunier.");
    }
    let dit = e.lancer("p", &["examiner"]).1;
    assert!(dit.contains("relu = \"actif\"") && dit.contains("« a_verifier » est dans 6 notes sur") && !dit.contains("a_verifier = \"doute\""), "{dit}");
    for i in 6..20 {
        e.note(&format!("p/notes/fiche-{i}"), "", "Un poirier.");
    }
    assert!(e.lancer("p", &["examiner"]).1.contains("a_verifier = \"doute\""));
}
