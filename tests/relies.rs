//! Se poser par-dessus des projets existants : rien n'est écrit chez eux.

mod outils;
use outils::Essai;

/// Un atelier sans `memoire.toml`, et la couche qui le lit.
fn atelier(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.ecrire("atelier/AGENTS.md", "# Règles\n\nPorter un tablier.\n");
    let lignes: String = (1..=12).map(|i| format!("| **D-{i:02}** {} | Choix du bois numéro {i} | essai |\n", if i == 4 { "↩️" } else if i % 5 == 0 { "🟡" } else { "✅" })).collect();
    e.ecrire("atelier/registre.md", &format!("# Registre\n\n✅ décidée · 🟡 à valider\n\n| N° | Décision | Suite |\n|---|---|---|\n{lignes}"));
    e.ecrire("atelier/bilan.md", "# Bilan\n\n| N° | Rappel |\n|---|---|\n| D-01 | Bois |\n| D-02 | Bois |\n| D-03 | Bois |\n");
    let besoins: String = ["BA", "VI"].iter().flat_map(|p| (1..=4).map(move |i| format!("| {p}-{i} | Besoin {p} numéro {i} |\n"))).collect();
    e.ecrire("atelier/besoins.md", &format!("# Besoins\n\n| N° | Texte |\n|---|---|\n{besoins}"));
    e.ecrire("atelier/plan.md", "# Plan\n\nSuit BA-2, VI-3 et D-02.\n");
    e.projet("mere", &["ana"], &[]);
    let t = e.lire("mere/memoire.toml");
    e.ecrire("mere/memoire.toml", &format!("{t}[[projets]]\nnom = \"menuiserie\"\nchemin = \"../atelier\"\n"));
    e
}

fn fichiers(e: &Essai) -> usize {
    std::fs::read_dir(e.chemin("atelier")).unwrap().count()
}

#[test]
fn un_projet_se_lit_sans_rien_y_ecrire() {
    let e = atelier("par-dessus");
    let avant = fichiers(&e);
    let (code, dit) = e.lancer("mere", &["verifier"]);
    assert!(code == 0 && dit.contains("« menuiserie » : lecteurs inconnus, donc tenu pour privé"), "{dit}");
    let dit = e.lancer("mere", &["chercher", "besoin", "numéro", "--projets"]).1;
    assert!(dit.contains("[menuiserie] privé, lecteurs non déclarés") && dit.contains("menuiserie:besoins"), "{dit}");
    // Les réglages proposés se collent tels quels dans la couche.
    let propose = e.lancer("mere", &["--projet", "menuiserie", "examiner"]).1;
    for attendu in ["\"✅\" = \"valide\"", "\"🟡\" = \"propose\"", "\"↩\" = \"remplace\"", "motif = \"(BA-|VI-)[0-9]+\"", "dans la couche"] {
        assert!(propose.contains(attendu), "{attendu} absent de : {propose}");
    }
    e.ecrire("mere/reglages/menuiserie.toml", propose.split_once("d'après les mots :\n").unwrap().1);
    let t = e.lire("mere/memoire.toml");
    e.ecrire("mere/memoire.toml", &format!("{t}reglages = \"reglages/menuiserie.toml\"\nacces = [\"ana\"]\n"));
    let (code, dit) = e.lancer("mere", &["verifier"]);
    assert!(code == 0 && !dit.contains("menuiserie"), "{dit}");
    let dit = e.lancer("mere", &["--projet", "menuiserie", "verifier"]);
    assert!(dit.0 == 0 && dit.1.contains("20 objets, 0 erreur(s)"), "{}", dit.1);
    let dit = e.lancer("mere", &["fiche", "menuiserie:D-05"]).1;
    assert!(dit.contains("propose") && dit.contains("registre.md"), "{dit}");
    assert!(e.lancer("mere", &["lire", "menuiserie:D-04"]).1.contains("numéro 4"));
    assert!(e.lancer("mere", &["impact", "menuiserie:D-02"]).1.contains("plan"));
    let (code, dit) = e.lancer("mere", &["--projet", "menuiserie", "revu", "plan"]);
    assert!(code == 2 && dit.contains("peut écrire"), "{dit}");
    for commande in [&["--projet", "menuiserie", "fin"][..], &["revu", "menuiserie:plan"], &["fin", "menuiserie:plan"]] {
        let (code, dit) = e.lancer("mere", commande);
        assert!(code == 2 && dit.contains("Rien n'a été fait"), "{commande:?} : {dit}");
    }
    assert_eq!(fichiers(&e), avant, "rien n'est écrit dans le projet relié");
}

#[test]
fn les_reglages_du_projet_passent_avant_ceux_de_la_couche() {
    let e = atelier("siens");
    let t = e.lire("mere/memoire.toml");
    e.ecrire("mere/memoire.toml", &format!("{t}reglages = \"absent.toml\"\n"));
    let (code, dit) = e.lancer("mere", &["verifier"]);
    assert!(code == 1 && dit.contains("« menuiserie » est ignoré") && dit.contains("absent.toml"), "{dit}");
    // Un memoire.toml de deux lignes suffit dans un projet : ni AGENTS.md ni ETAT.md ne sont exigés.
    e.ecrire("atelier/memoire.toml", "[projet]\nnom = \"menuiserie\"\n");
    std::fs::remove_file(e.chemin("atelier/AGENTS.md")).unwrap();
    let (code, dit) = e.lancer("atelier", &["verifier"]);
    assert!(code == 0 && !dit.contains("fichier absent"), "{dit}");
    let (code, dit) = e.lancer("mere", &["verifier"]);
    assert!(code == 0 && dit.contains("« reglages » est sans effet"), "{dit}");
}

#[test]
fn examiner_propose_un_journal_pret_a_servir() {
    let e = Essai::nouveau("journal-pret");
    let entrees: String = (1..=6).map(|i| format!("## {i} mars 2026 · Choix {i}\n\nOn garde le bois {i}.\n\n")).collect();
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"p\"\n");
    e.ecrire("p/decisions.md", &format!("# Décisions\n\n{entrees}"));
    let dit = e.lancer("p", &["examiner"]).1;
    assert!(dit.contains("\ndefaut = \"valide\""), "{dit}");
    let bloc = dit.split_once("d'après les mots :\n").unwrap().1.to_string();
    e.ecrire("p/memoire.toml", &format!("[projet]\nnom = \"p\"\n{bloc}"));
    assert!(e.lancer("p", &["chercher", "bois", "3"]).1.contains("[decision · valide]"));
}

#[test]
fn des_notes_gardees_ailleurs_ne_sont_pas_des_liens_casses() {
    let e = Essai::nouveau("absentes");
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"p\"\n");
    e.note("p/notes/scie", "depend_de: [\"[[contrat]]\"]\n", "Voir [[prive/paie]] et [[perdue]].");
    assert!(e.lancer("p", &["verifier"]).1.contains("3 erreur(s)"));
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"p\"\n[controles]\nabsentes = [\"contrat\", \"prive/\"]\n");
    let dit = e.lancer("p", &["verifier"]).1;
    assert!(dit.contains("lien cassé [[perdue]]") && dit.contains("1 erreur(s)"), "{dit}");
}

#[test]
fn un_recapitulatif_ne_double_pas_un_registre_sans_statut() {
    let e = Essai::nouveau("recapitulatif");
    let lignes: String = (1..=5).map(|i| format!("| D-{i} | Un choix expliqué en détail, numéro {i} |\n")).collect();
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"p\"\n");
    e.ecrire("p/decisions.md", &format!("# Décisions\n\n| N° | Rappel |\n|---|---|\n| D-1 | Court |\n\n## Toutes\n\n| N° | Texte |\n|---|---|\n{lignes}"));
    let dit = e.lancer("p", &["examiner"]).1;
    assert!(dit.contains("motif = \"D-[0-9]+\"") && !dit.contains("écartés"), "{dit}");
    e.ecrire("p/memoire.toml", &format!("[projet]\nnom = \"p\"\n{}", dit.split_once("d'après les mots :\n").unwrap().1));
    assert!(e.lancer("p", &["lire", "D-1"]).1.contains("en détail, numéro 1"));
}

#[test]
fn examiner_garde_toute_la_famille_et_ecarte_les_reponses_numerotees() {
    let e = Essai::nouveau("famille");
    let tableau = |lignes: String| format!("| N° | Texte |\n|---|---|\n{lignes}\n");
    let suite = |p: &str, k: usize| (1..=k).map(|i| format!("| {p}{i} | Texte {p}{i} |\n")).collect::<String>();
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"p\"\n");
    e.ecrire("p/besoins.md", &format!("# Besoins\n\n{}", tableau([suite("BA-", 5), suite("VI-", 4), suite("PO-", 3), suite("RA-", 1)].concat())));
    e.ecrire("p/archives/vieux.md", &format!("# Vieux\n\n{}", tableau(suite("RA-", 6))));
    e.ecrire("p/choix.md", &format!("# Choix\n\n{}", tableau(suite("D-", 30))));
    // Une analyse qui recopie quelques lignes de chaque registre n'en devient pas un.
    e.ecrire("p/analyse.md", &format!("# Analyse\n\n{}", tableau([suite("BA-", 2), suite("VI-", 2), suite("PO-", 2), suite("D-", 6)].concat())));
    e.ecrire("p/liaisons.md", &format!("# Liaisons\n\n{}", tableau([suite("INT-AB-", 1), suite("INT-CD-", 2), suite("INT-EF-", 4)].concat())));
    e.ecrire("p/decisions-equipe.md", &format!("# Équipe\n\n{}", tableau(suite("D", 5))));
    e.ecrire("p/livre.md", "---\nstatut: à jour\n---\n# Livre\n\nVoir INT-EF-2.\n");
    e.ecrire("p/questionnaire.md", &format!("# Questionnaire\n\n{}", tableau(suite("D", 7))));
    e.ecrire("p/plan.md", "---\nstatut: a-poser\n---\n# Plan\n\nSuit VI-2.\n");
    e.ecrire("p/doute.md", "---\nstatut: question-ouverte\n---\n# Doute\n\nQuel bois ?\n");
    let dit = e.lancer("p", &["examiner"]).1;
    for attendu in ["(BA-|PO-|RA-|VI-)[0-9]+", "fichiers = [\"besoins.md\"]", "motif = \"D-[0-9]+\"", "a-poser = \"ouvert\"", "question-ouverte = \"ouvert\"", "D1, D2", "fichiers = [\"choix.md\"]", "(INT-AB-|INT-CD-|INT-EF-)[0-9]+"] {
        assert!(dit.contains(attendu), "{attendu} absent de : {dit}");
    }
    assert!(!dit.contains("motif = \"D[0-9]+\"") && !dit.contains("analyse.md\"]") && !dit.contains("jour\" = \"ouvert\""), "{dit}");
}

#[test]
fn les_regles_de_validation_ne_jugent_pas_un_projet_lu_du_dehors() {
    let e = atelier("validation");
    e.ecrire("atelier/colle.md", "---\ntype: decision\nstatut: valide\n---\n# Colle\n\nColle blanche.\n");
    e.ecrire("atelier/vis.md", "---\ntype: decision\n---\n# Vis\n\nLaiton.\n");
    let (code, dit) = e.lancer("mere", &["--projet", "menuiserie", "verifier"]);
    assert!(code == 0 && !dit.contains("valide_par") && !dit.contains("statut obligatoire"), "{dit}");
}

/// Un nom dicté arrive souvent mal écrit : l'outil propose le bon, sans le remplacer en silence.
#[test]
fn un_nom_dicte_est_reconnu_a_l_oreille() {
    let e = Essai::nouveau("oreille");
    e.ecrire("mere/memoire.toml", "[projet]\nnom = \"mere\"\n[[projets]]\nnom = \"torrefaction\"\nchemin = \"../t\"\n");
    e.ecrire("t/moulin7.md", "# Moulin7\n\nLa machine qui moud le café.\n");
    e.ecrire("t/cafe-vert.md", "---\nsujets: [grains]\n---\n# Le café vert\n\nOn le garde au sec.\n");
    let dit = |ou: &str, mots: &[&str]| e.lancer(ou, mots).1;
    for args in [&["ou", "la torréfaxion"][..], &["--projet", "torrefacsion", "vue"], &["vue", "torréfaxion"], &["fiche", "torefaction:cafe-vert"], &["chercher", "torréfaxion"]] {
        let r = dit("mere", args);
        assert!(r.contains("roche") && r.contains("torrefaction"), "{args:?} : {r}");
    }
    // Le dossier et le nom relié ne disent pas toujours comment on appelle le projet.
    e.ecrire("t/README.md", "# BrûlerieDuPort, le café du quartier\n");
    let r = dit("mere", &["ou", "où", "en", "est", "bruleriezuport"]);
    assert!(r.contains("torrefaction"), "{r}");
    let r = dit("t", &["chercher", "moulin", "sept"]);
    assert!(r.contains("« moulin sept » s'entend comme moulin7") || r.starts_with("moulin7"), "{r}");
    let r = dit("t", &["chercher", "mou", "lin", "sept"]);
    assert!(r.contains("« mou lin sept » s'entend comme moulin7") && !r.contains("Rien trouvé"), "{r}");
    let r = dit("mere", &["chercher", "mou", "lin", "sept", "--projets"]);
    assert!(r.contains("s'entend comme torrefaction:moulin7"), "{r}");
    let r = dit("t", &["chercher", "café", "vert"]);
    assert!(!r.contains("s'entend"), "{r}");
}

/// Le compte rendu d'une couche peut citer la règle d'un projet relié, parfois rangée sous le même chemin que l'une des siennes.
#[test]
fn un_compte_rendu_d_une_couche_ne_se_trompe_pas_de_regle() {
    let e = Essai::nouveau("rendu-couche");
    e.projet("a", &[], &[]);
    e.projet("m", &[], &["a"]);
    let regle = |ou: &str| e.ecrire(&format!("{ou}.md"), "---\ntype: regle\nstatut: valide\nvalide_par: ana\nresume: Les tarifs sont fixes.\nmaj: 2026-01-01\n---\n# Tarifs\n\nFixes.\n");
    regle("a/regles/tarifs");
    e.ecrire("m/journal/mars.md", "---\nresume: Mars.\nmaj: 2026-03-01\n---\n# Mars\n\nTouche [[a:tarifs]] : ils changent.\n");
    e.commit("m");
    let essayer = || {
        for c in [&["verifier"][..], &["chercher", "tarifs"], &["a-revoir"], &["a-revoir", "journal"], &["construire"], &["lire", "mars"], &["fiche", "mars"], &["fin"]] {
            let (code, r) = e.lancer("m", c);
            assert!(code < 101 && !r.contains("dit la toucher") && !r.contains("vise cette règle"), "{c:?} : {code} {r}");
        }
    };
    essayer();
    regle("m/regles/tarifs");
    essayer();
}
