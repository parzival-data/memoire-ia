//! Couches, insertion d'une brique et confidentialité.

mod outils;
use outils::{Essai, programme};

/// mère (Ana) → direction (Ana, Luc) → entreprise (toute l'équipe), et un domaine privé.
fn foret(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("mere", &["ana"], &["direction", "graphisme"]);
    e.projet("direction", &["ana", "luc"], &["entreprise"]);
    e.projet("entreprise", &["ana", "luc", "zoe"], &[]);
    e.projet("graphisme", &["ana"], &[]);
    e.note("direction/notes/salaires", "sujets: [paie]\n", "Montants, voir [[entreprise:charte]].");
    e.note("graphisme/notes/couleurs", "sujets: [identite]\n", "Peu de couleurs.");
    e.note("entreprise/notes/charte", "sujets: [identite]\n", "Bleu nuit.");
    e.note("mere/methodes/charte-entreprise", "type: methode\nstatut: propose\ndepend_de: [\"[[graphisme:couleurs]]\"]\n", "Résultat : [[entreprise:charte]].");
    e
}

fn sans_erreur(e: &Essai, nom: &str) -> String {
    let (code, texte) = e.lancer(nom, &["verifier"]);
    assert_eq!(code, 0, "{nom} : {texte}");
    texte
}

fn tout(e: &Essai, dossier: &str) -> String {
    let mut sortie = String::new();
    let mut file = vec![e.chemin(dossier)];
    while let Some(d) = file.pop() {
        for f in std::fs::read_dir(d).unwrap().flatten().map(|x| x.path()) {
            if f.is_dir() { file.push(f) } else { sortie += &std::fs::read_to_string(f).unwrap() }
        }
    }
    sortie
}

#[test]
fn inserer_une_brique_ne_casse_aucun_lien() {
    let e = foret("inserer");
    sans_erreur(&e, "mere");
    let avant = tout(&e, "entreprise") + &tout(&e, "direction") + &e.lire("mere/methodes/charte-entreprise.md");
    // Une brique « pole » prend place entre la mère et la direction.
    e.projet("pole", &["ana"], &["direction"]);
    e.projet("mere", &["ana"], &["pole", "graphisme"]);
    sans_erreur(&e, "mere");
    sans_erreur(&e, "pole");
    assert!(e.lancer("mere", &["projets"]).1.starts_with("4 projet(s)"));
    assert!(e.lancer("mere", &["chercher", "bleu", "--projets"]).1.contains("entreprise:charte"));
    // La mère peut aussi garder son lien direct : le projet n'est compté qu'une fois.
    e.projet("mere", &["ana"], &["direction", "pole", "graphisme"]);
    sans_erreur(&e, "mere");
    assert!(e.lancer("mere", &["projets"]).1.starts_with("4 projet(s)"));
    assert_eq!(avant, tout(&e, "entreprise") + &tout(&e, "direction") + &e.lire("mere/methodes/charte-entreprise.md"));
}

#[test]
fn brique_absente_de_la_machine() {
    let e = foret("absente");
    e.projet("mere", &["ana"], &["pole", "graphisme"]); // pole n'est pas encore cloné
    assert!(sans_erreur(&e, "mere").contains("peut-être sous un projet sans copie locale"));
}

#[test]
fn deux_dossiers_ne_partagent_pas_un_nom() {
    let e = foret("noms");
    e.projet("autre/entreprise", &[], &[]);
    e.ecrire("mere/memoire.toml", "[projet]\nnom = \"mere\"\n[[projets]]\nnom = \"direction\"\nchemin = \"../direction\"\n\
              [[projets]]\nnom = \"graphisme\"\nchemin = \"../graphisme\"\n[[projets]]\nnom = \"entreprise\"\nchemin = \"../autre/entreprise\"\n");
    let (code, texte) = e.lancer("mere", &["verifier"]);
    assert!(code == 1 && texte.contains("désigne deux dossiers"), "{texte}");
}

#[test]
fn un_domaine_qui_change_ne_touche_pas_le_projet() {
    let e = foret("domaine");
    let avant = tout(&e, "entreprise");
    e.ecrire("graphisme/notes/couleurs.md", "---\nresume: Deux couleurs.\nmaj: 2026-06-10\n---\n# couleurs\n\nDeux.\n");
    assert!(sans_erreur(&e, "mere").contains("à revérifier : graphisme:couleurs a changé"));
    assert_eq!(avant, tout(&e, "entreprise"));
}

#[test]
fn le_bas_ignore_le_haut() {
    let e = foret("secret");
    let avant = tout(&e, "entreprise");
    for (nom, mots) in [("mere", vec!["construire"]), ("direction", vec!["construire"]), ("mere", vec!["verifier"]),
                        ("mere", vec!["chercher", "montants", "--projets"]), ("mere", vec!["themes"])] {
        e.lancer(nom, &mots);
    }
    assert_eq!(avant, tout(&e, "entreprise"), "une couche a écrit plus bas");
    e.lancer("entreprise", &["construire"]);
    let vu = [tout(&e, "entreprise"), e.lancer("entreprise", &["chercher", "montants", "salaires", "couleurs"]).1,
              e.lancer("entreprise", &["fiche", "charte"]).1, e.lancer("entreprise", &["impact", "charte"]).1].join("\n");
    for secret in ["direction", "graphisme", "Montants", "charte-entreprise", "notes/salaires"] {
        assert!(!vu.contains(secret), "« {secret} » visible depuis l'entreprise");
    }
}

#[test]
fn un_lien_vers_le_haut_est_une_erreur() {
    let e = foret("montant");
    for champs in ["", "depend_de: [\"[[direction:salaires]]\"]\n"] {
        e.note("entreprise/notes/fuite", champs, "Voir [[direction:salaires]].");
        let (code, texte) = e.lancer("entreprise", &["verifier"]);
        assert!(code == 1 && texte.contains("non déclaré ici"), "{texte}");
    }
}

#[test]
fn un_lecteur_doit_avoir_acces_a_tout_le_dessous() {
    let e = foret("acces");
    e.projet("pole", &[], &["direction"]); // une brique sans liste d'accès ne cache pas le problème
    e.projet("mere", &["ana", "zoe"], &["pole"]);
    assert!(e.lancer("mere", &["verifier"]).1.contains("zoe lit cette couche sans avoir accès à direction"));
}

#[test]
fn la_recherche_dit_qui_peut_lire() {
    let e = foret("lecteurs");
    assert!(e.lancer("mere", &["chercher", "montants", "--projets"]).1.contains("[direction] réservé à ana, luc"));
}

#[test]
fn ecrire_plus_bas_demande_un_accord() {
    let e = foret("accord");
    for nom in ["mere", "direction", "entreprise", "graphisme"] {
        e.commit(nom);
    }
    assert_eq!(e.fin("mere"), "");
    e.note("graphisme/notes/a", "", "Aussi privé que la mère.");
    assert_eq!(e.fin("mere"), "");
    e.note("entreprise/notes/b", "", "Partagé.");
    let rappel = e.fin("mere");
    assert!(rappel.contains("entreprise") && rappel.contains("accord") && !rappel.contains("graphisme"), "{rappel}");
    assert_eq!(e.fin("mere"), "", "un seul rappel par conversation");
    assert!(!e.fin("entreprise").contains("privé"));
}

#[test]
fn installer_ne_remplace_rien_et_donne_un_projet_sain() {
    let e = Essai::nouveau("installer");
    e.ecrire("p/AGENTS.md", "# À moi\n");
    let d = e.chemin("p");
    for _ in 0..2 {
        assert!(e.lancer(".", &["installer"]).0 == 2);
        let r = programme().arg("installer").arg(&d).arg("--couche").output().unwrap();
        assert!(r.status.success());
    }
    assert!(e.lire("p/AGENTS.md").starts_with("# À moi\n") && e.lire("p/AGENTS.md").matches("## Projets reliés").count() == 1);
    for (nom, option) in [("seul", None), ("couche", Some("--couche"))] {
        let r = programme().arg("installer").arg(e.chemin(nom)).args(option).output().unwrap();
        assert!(r.status.success());
        assert!(sans_erreur(&e, nom).contains("0 erreur(s), 0 avertissement(s)"), "{nom}");
        assert_eq!(e.lancer(nom, &["construire"]).0, 0);
    }
}

#[test]
fn une_preuve_qui_change_previent_un_etage_au_dessus() {
    let e = Essai::nouveau("preuve-ailleurs");
    let relie = |noms: &[&str]| noms.iter().map(|n| format!("[[projets]]\nnom = \"{n}\"\nchemin = \"../{n}\"\n")).collect::<String>();
    e.ecrire("bas/memoire.toml", "[projet]\nnom = \"bas\"\n");
    e.ecrire("bas/prix.csv", "bois,12\n");
    e.ecrire("bas/prix.py", "def total(x):\n    return x * 2\n");
    e.ecrire("bas/notes/bois.md", "---\nresume: \"Le bois coûte 12 euros.\"\nmaj: 2026-01-01\npreuves: [\"prix.csv :: bois,12\"]\n---\n# Bois\n");
    e.ecrire("bas/notes/total.md", "---\nresume: \"Le total double.\"\nmaj: 2026-01-01\npreuves: [\"prix.py#total\"]\n---\n# Total\n");
    e.ecrire("bas/notes/entier.md", "---\nresume: \"La liste des prix.\"\nmaj: 2026-01-01\npreuves: [\"prix.csv\"]\n---\n# Entier\n");
    e.ecrire("haut/memoire.toml", &format!("[projet]\nnom = \"haut\"\n{}", relie(&["bas"])));
    for n in ["bois", "total", "entier"] {
        e.ecrire(&format!("haut/notes/sur-{n}.md"), &format!("---\nresume: \"Suit {n}.\"\nmaj: 2026-01-02\ndepend_de: [\"[[bas:{n}]]\"]\n---\n# Sur {n}\n"));
        assert_eq!(e.lancer("bas", &["revu", n]).0, 0);
        assert_eq!(e.lancer("haut", &["revu", &format!("sur-{n}")]).0, 0);
    }
    e.ecrire("sommet/memoire.toml", &format!("[projet]\nnom = \"sommet\"\n{}", relie(&["haut"])));
    e.ecrire("sommet/notes/loin.md", "---\nresume: \"Suit de loin.\"\nmaj: 2026-01-02\ndepend_de: [\"[[haut:sur-bois]]\"]\n---\n# Loin\n");
    let fiche = |projet: &str, n: &str| e.lancer(projet, &["fiche", n]).1;
    assert!(!fiche("haut", "sur-bois").contains('⚠') && !fiche("haut", "sur-total").contains('⚠'));

    e.ecrire("bas/prix.csv", "bois,15\n");
    e.ecrire("bas/prix.py", "def total(x):\n    return x * 3\n");
    assert!(fiche("haut", "sur-bois").contains("s'appuie sur bas:bois, dont la preuve a changé : prix.csv"), "{}", fiche("haut", "sur-bois"));
    assert!(fiche("haut", "sur-total").contains("dont la preuve a changé : total (prix.py)"), "{}", fiche("haut", "sur-total"));
    assert!(!fiche("haut", "sur-entier").contains('⚠'), "un fichier entier change trop souvent");
    assert!(!fiche("sommet", "loin").contains('⚠'), "un seul étage");
    let (code, dit) = e.lancer("haut", &["verifier"]);
    assert!(code == 0 && dit.contains(" 0 erreur(s)"), "une information, pas une erreur : {dit}");
    assert!(!e.lancer("haut", &["a-revoir"]).1.contains("sur-bois"));
    assert!(!e.lancer("bas", &["verifier"]).1.contains("haut"), "le bas ignore le haut");

    // Relue dans son projet, la note tient toujours : plus rien à dire au-dessus.
    assert_eq!(e.lancer("bas", &["revu", "total"]).0, 0);
    assert!(!fiche("haut", "sur-total").contains('⚠'), "{}", fiche("haut", "sur-total"));
    // Corrigée, elle laisse la place à l'alerte habituelle.
    let texte = e.lire("bas/notes/bois.md").replace("bois,12", "bois,15").replace("12 euros", "15 euros");
    e.ecrire("bas/notes/bois.md", &texte);
    assert!(fiche("haut", "sur-bois").contains("à revérifier : bas:bois a changé"), "{}", fiche("haut", "sur-bois"));
}

#[test]
fn une_recherche_dans_la_couche_dit_ce_qui_est_deja_regle_ailleurs() {
    let e = foret("deja");
    e.note("graphisme/notes/relance", "resume: Une relance de secours part si la première échoue.\n", "Relance de secours après dix minutes.");
    e.note("mere/notes/relance-mail", "resume: Le mail du matin manque parfois.\n", "Il faudrait une relance.");
    let dit = e.lancer("mere", &["chercher", "relance", "secours"]).1;
    assert!(dit.contains("Dans d'autres projets") && dit.contains("- graphisme:relance (réservé à ana) : Une relance de secours"), "{dit}");
    // Un seul projet choisi : les autres ne sont montrés que s'il ne répond pas, et sans annoncer un échec.
    let dit = e.lancer("mere", &["--projet", "entreprise", "chercher", "relance", "secours"]).1;
    assert!(dit.contains("Rien dans ce projet.") && dit.contains("- graphisme:relance") && !dit.contains("nulle part") && !dit.contains("Rien trouvé"), "{dit}");
    assert!(!e.lancer("mere", &["--projet", "graphisme", "chercher", "relance", "secours"]).1.contains("autres projets"));
    // Rien d'inutile : ni un mot sur deux, ni un projet seul, ni ce qui se trouve au-dessus.
    assert!(!e.lancer("mere", &["chercher", "secours", "inondation"]).1.contains("Dans d'autres projets"));
    assert!(!e.lancer("entreprise", &["chercher", "relance", "secours"]).1.contains("graphisme"));
    // La réponse pour un programme ne change pas.
    assert!(!e.lancer("mere", &["chercher", "relance", "secours", "--json"]).1.contains("graphisme"));
}

/// Un projet relié dont l'outil ne lit rien n'est pas un projet sans défaut.
#[test]
fn un_projet_sans_note_lisible_se_dit() {
    let e = Essai::nouveau("sans-note");
    e.projet("mere", &[], &["velos"]);
    e.ecrire("velos/README.md", "# Vélos\n\nUn atelier de vélos.\n");
    (1..4).for_each(|i| e.ecrire(&format!("velos/fiches/V-00{i}.toml"), "cadre = 'bleu'\n"));
    e.note("mere/notes/serre", "", "La serre.");
    for (commande, attendu) in [(&["verifier"][..], "velos : aucune note Markdown, hors README.md, donc rien à contrôler, et 3 fichiers .toml non lus"),
                                (&["--projet", "velos", "verifier"], "aucune note Markdown"), (&["--projet", "velos", "examiner"], "aucune note Markdown"),
                                (&["chercher", "guidon", "--projets"], "Sans note Markdown, hors README.md, donc presque rien n'est lu : velos")] {
        let r = e.lancer("mere", commande).1;
        assert!(r.contains(attendu), "{commande:?}\n{r}");
    }
    e.note("velos/fiches/guide", "", "Un vélo.");
    assert!(!e.lancer("mere", &["verifier"]).1.contains("Markdown"));
}
