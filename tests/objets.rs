//! Des lignes de tableau qui se cherchent et se citent comme des notes.

mod outils;
use outils::Essai;

const CONFIG: &str = r#"
[[objets]]
type = "decision"
motif = "D-[0-9]{3}"
fichiers = ["pilotage/registre.md"]
titre = "Décision"
statuts = { "✅" = "valide", "🟡" = "propose", "↩️" = "remplace" }

[[objets]]
type = "question"
motif = "Q[0-9]+"
statut = "État"
statuts = { "✅" = "clos", "⏳" = "ouvert" }
"#;

fn ludotheque(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("p", &[], &[]);
    e.ecrire("p/memoire.toml", CONFIG);
    e.note("p/pilotage/registre", "", "| N° | Décision | Par |\n|---|---|---|\n| D-007 ✅ | Le logo est rouge. | Ana |\n\
        | D-012 ✅ | Un prêt dure trois semaines. | Équipe |\n| D-020 ↩️ | Caution de 50 euros. Remplacée par D-041. | Ana |\n\
        | D-041 ✅ | Aucune caution : une amende de 10 euros. | Ana |\n| D-045 🟡 | Ouvrir le dimanche. | Luc |");
    e.note("p/pilotage/questions", "", "| N° | Question | Qui | État |\n|---|---|---|---|\n| Q1 | Quelle caisse ? | Ana | ⏳ |\n\
        | Q2 | Qui ouvre ? | Luc | ✅ Réglée |\n| Q3 | Quel local ? | Luc, Ana | ⏳ |");
    e.note("p/notes/guide", "depend_de: [\"[[registre|D-012]]\"]\n", "La durée vient de [[registre|D-012]].");
    e.note("p/notes/affiche", "depend_de: [\"[[registre#D-007]]\"]\n", "Le logo vient de D-007.");
    e.note("p/notes/bilan", "", "On a parlé de D-012 et de la 012e adhésion.");
    e.commit("p");
    e
}

#[test]
fn chaque_ligne_a_son_statut() {
    let e = ludotheque("statuts");
    let chercher = |mots: &[&str]| e.lancer("p", &[&["chercher"], mots].concat()).1;
    assert!(chercher(&["D-012"]).starts_with("D-012 [decision · valide] pilotage/registre.md:10"), "{}", chercher(&["D-012"]));
    assert!(chercher(&["dimanche"]).contains("⚠ proposition, pas une décision"));
    let caution = chercher(&["caution", "euros"]);
    assert!(caution.starts_with("D-041") && !caution.contains("D-020"), "{caution}");
    assert!(chercher(&["D-020"]).contains("⚠ remplacée, voir D-041"), "{}", chercher(&["D-020"]));
    assert_eq!(e.lancer("p", &["lire", "registre#D-007"]).1, "pilotage/registre.md:9\n| D-007 ✅ | Le logo est rouge. | Ana |\n");
    let ouvertes = e.lancer("p", &["liste", "--type", "question", "--statut", "ouvert", "--champ", "qui=luc"]).1;
    assert!(ouvertes.starts_with("Q3") && ouvertes.contains("1 au total"), "{ouvertes}");
    assert!(e.lancer("p", &["verifier"]).1.contains("5 notes, 8 objets, 0 erreur(s), 0 avertissement(s)"));
}

#[test]
fn seule_la_ligne_modifiee_compte() {
    let e = ludotheque("ligne");
    assert_eq!(e.fin("p"), "");
    e.commit("p");
    assert!(e.lancer("p", &["impact", "D-007"]).1.starts_with("affiche (notes/affiche.md) via D-007\n"));
    let registre = e.lire("p/pilotage/registre.md");
    // Une ligne ajoutée au-dessus déplace les autres sans les changer.
    e.ecrire("p/pilotage/registre.md", &registre.replace("| D-007", "| D-001 🟡 | Avant. | Luc |\n| D-007").replace("rouge", "bleu").replace("D-045 🟡", "D-045 ✅"));
    let dit = e.fin("p");
    assert!(dit.contains("- affiche dépend de D-007") && !dit.contains("- guide dépend"), "{dit}");
    assert!(dit.contains("- D-007 : déjà validée, texte modifié") && dit.contains("- D-045 : marquée valide") && !dit.contains("- D-012"), "{dit}");
    let texte = e.lancer("p", &["verifier"]).1;
    assert!(texte.contains("affiche.md : à revérifier : D-007") && !texte.contains("guide.md"), "{texte}");
}

#[test]
fn un_objet_mal_defini_se_voit() {
    let e = ludotheque("defauts");
    e.note("p/notes/copie", "", "D-099 existe-t-elle ?\n\n| N° | Question | Qui | État |\n|---|---|---|---|\n| Q1 | Copie | Ana | ⏳ |");
    let (code, texte) = e.lancer("p", &["verifier"]);
    assert!(code == 1 && texte.contains("Q1 est aussi défini dans") && texte.contains("D-099 n'est défini nulle part"), "{texte}");
    for (faux, attendu) in [("motif", "« motifs » inconnu"), ("\"valide\"", "mène à"), ("[0-9]{3}", "illisible"), ("\"decision\"", "n'est pas déclaré")] {
        let vers = match faux { "motif" => "motifs", "\"valide\"" => "\"ok\"", "[0-9]{3}" => "[0-9", _ => "\"choix\"" };
        e.ecrire("p/memoire.toml", &CONFIG.replacen(faux, vers, 1));
        let texte = e.lancer("p", &["verifier"]).1;
        assert!(texte.contains(attendu), "{texte}");
    }
}

#[test]
fn sans_declaration_un_tableau_reste_du_texte() {
    let e = ludotheque("sans");
    e.ecrire("p/memoire.toml", "");
    assert!(e.lancer("p", &["chercher", "D-012"]).1.starts_with("registre pilotage/registre.md:10"));
    assert!(e.lancer("p", &["verifier"]).1.contains("5 notes, 0 erreur(s)"));
}

/// Des lignes vraies mais inutiles cachent les autres : un tableau sans statut tient en une ligne, un titre définit aussi un identifiant.
#[test]
fn un_registre_sans_statut_ne_remplit_pas_les_controles() {
    let e = Essai::nouveau("registre-muet");
    e.projet("p", &[], &[]);
    let base = e.lire("p/memoire.toml");
    e.ecrire("p/memoire.toml", &format!("{base}\n[[objets]]\ntype = \"decision\"\nmotif = \"D-[0-9]{{3}}\"\n"));
    let lignes: String = (1..9).map(|i| format!("| D-00{i} | Choix {i} |\n")).collect();
    e.note("p/notes/registre", "", &format!("| N° | Décision |\n| --- | --- |\n{lignes}"));
    e.note("p/notes/suite", "", "## D-020 : un choix en titre\n\n- **D-021** : un choix en gras.");
    e.note("p/notes/usage", "", "Voir D-020, D-021 et D-099.");
    let r = e.lancer("p", &["verifier"]).1;
    assert_eq!(r.matches("notes/registre.md").count(), 1, "{r}");
    assert!(r.contains("notes/registre.md : aucune ligne de ce tableau n'a de statut"), "{r}");
    assert!(!r.contains("D-020") && !r.contains("D-021") && r.contains("D-099 n'est défini nulle part"), "{r}");
}
