//! Couches, insertion d'une brique et confidentialité.

mod outils;
use outils::{Essai, programme};
use std::io::Write;
use std::process::Stdio;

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
    for secret in ["direction", "graphisme", "Montants", "methode", "notes/salaires"] {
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

fn fin(e: &Essai, nom: &str) -> String {
    let mut p = programme().arg("--racine").arg(e.chemin(nom)).arg("fin")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    p.stdin.take().unwrap().write_all(br#"{"session_id": "s"}"#).unwrap();
    String::from_utf8(p.wait_with_output().unwrap().stdout).unwrap()
}

#[test]
fn ecrire_plus_bas_demande_un_accord() {
    let e = foret("accord");
    for nom in ["mere", "direction", "entreprise", "graphisme"] {
        e.commit(nom);
    }
    assert_eq!(fin(&e, "mere"), "");
    e.note("graphisme/notes/a", "", "Aussi privé que la mère.");
    assert_eq!(fin(&e, "mere"), "");
    e.note("entreprise/notes/b", "", "Partagé.");
    let rappel = fin(&e, "mere");
    assert!(rappel.contains("entreprise") && rappel.contains("accord") && !rappel.contains("graphisme"), "{rappel}");
    assert_eq!(fin(&e, "mere"), "", "un seul rappel par conversation");
    assert!(!fin(&e, "entreprise").contains("privé"));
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
