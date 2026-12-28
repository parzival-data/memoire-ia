//! Ce que la recherche rapproche, et ce qu'elle ne doit pas confondre.

mod outils;
use outils::Essai;

fn cafe(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("p", &[], &[]);
    e.note("p/notes/taxes", "resume: Les taxes du site.\n", "Vingt pour cent sur chaque vente.");
    e.note("p/notes/livraison", "resume: La livraison du site.\n", "Deux jours.");
    e.note("p/notes/accueil", "resume: La page du site.\n", "Une photo.");
    e
}

/// Le nom de la première note trouvée, et toute la réponse.
fn premiere(e: &Essai, ou: &str, mots: &[&str]) -> (String, String) {
    let (code, texte) = e.lancer(ou, &[&["chercher"], mots].concat());
    assert_eq!(code, 0, "{texte}");
    (texte.split_whitespace().next().unwrap().into(), texte)
}

#[test]
fn l_un_ou_l_autre_mot_suffit() {
    let e = cafe("l-un-ou-l-autre");
    let (note, texte) = premiere(&e, "p", &["TVA", "ou", "taxes", "site"]);
    assert_eq!(note, "taxes", "{texte}");
    assert!(!texte.contains("TVA") && !texte.contains("faible"), "un des deux noms répond : {texte}");
    let (_, texte) = premiere(&e, "p", &["TVA", "site"]);
    assert!(texte.contains("« TVA » n'existe nulle part"), "{texte}");
    let (_, texte) = premiere(&e, "p", &["TVA", "ou", "impôt", "site"]);
    assert!(texte.contains("« TVA » n'existe nulle part"), "aucun des deux : {texte}");
}

#[test]
fn les_mots_d_une_famille_se_rapprochent() {
    let e = cafe("famille");
    let (note, texte) = premiere(&e, "p", &["livrer", "site"]);
    assert_eq!(note, "livraison", "{texte}");
    // Le mot exact passe devant celui de sa famille.
    e.note("p/notes/livrer", "resume: Livrer un client.\n", "Appeler avant.");
    assert_eq!(premiere(&e, "p", &["livrer"]).0, "livrer");
    assert_eq!(premiere(&e, "p", &["livraison"]).0, "livraison");
}

#[test]
fn une_famille_ne_leve_pas_l_alerte() {
    let e = Essai::nouveau("fausse-famille");
    e.projet("p", &[], &[]);
    e.note("p/notes/regle-de-calcul", "resume: La règle de calcul de la marge.\n", "Une règle simple, la même règle partout.");
    e.note("p/notes/encaisser", "resume: Le client reçoit un reçu.\n", "Le paiement passe par la banque, puis un mail part au client.");
    e.note("p/notes/etude", "resume: Analyse du marché.\n", "Le marché grandit.");
    let (note, texte) = premiere(&e, "p", &["paiement", "ou", "règlement"]);
    assert_eq!(note, "encaisser", "{texte}");
    let (_, texte) = premiere(&e, "p", &["marcher"]);
    assert!(texte.contains("Résultat faible"), "{texte}");
}

#[test]
fn un_theme_de_la_couche_amene_ses_synonymes() {
    let e = cafe("theme-synonymes");
    e.projet("mere", &[], &["p"]);
    let (_, texte) = premiere(&e, "mere", &["fiscalité", "--projets"]);
    assert!(!texte.contains("p:taxes"), "{texte}");
    let reglages = std::fs::read_to_string(e.chemin("mere/memoire.toml")).unwrap();
    std::fs::write(e.chemin("mere/memoire.toml"), reglages + "\n[themes.fiscalite]\nsynonymes = [\"taxes\"]\n").unwrap();
    let (_, texte) = premiere(&e, "mere", &["fiscalité", "--projets"]);
    assert!(texte.contains("p:taxes") && !texte.contains("nulle part"), "{texte}");
    let (_, texte) = premiere(&e, "mere", &["fiscalité"]);
    assert!(texte.contains("p:taxes"), "sans --projets aussi : {texte}");
}

#[test]
fn plusieurs_projets_un_seul_classement() {
    let e = Essai::nouveau("classement");
    for p in ["a", "b", "c"] {
        e.projet(p, &[], &[]);
    }
    e.projet("mere", &[], &["a", "b", "c"]);
    for i in 0..6 {
        e.note(&format!("a/notes/facture-{i}"), &format!("resume: La facture numéro {i}.\n"), "Un caractère mal affiché, sans importance.");
    }
    e.note("b/notes/accents", "resume: Les caractères accentués mal affichés.\n", "Un caractère accentué mal affiché vient de l'encodage : passer en UTF-8.");
    e.note("c/notes/accents", "resume: Un caractère affiché en carré.\n", "Police manquante.");
    let (_, texte) = premiere(&e, "mere", &["caractère", "accentué", "mal", "affiché", "--projets"]);
    assert!(texte.starts_with("b:accents:"), "la meilleure note d'abord, d'où qu'elle vienne : {texte}");
    assert!(!texte.contains("c:accents:") && texte.contains("c 1"), "une réponse faible se compte sans se montrer : {texte}");
    // L'adresse donnée s'ouvre telle quelle.
    let adresse = texte.split_whitespace().next().unwrap();
    assert!(e.lancer("mere", &["lire", adresse]).1.contains("UTF-8"), "{adresse}");
    let json: serde_json::Value = serde_json::from_str(&e.lancer("mere", &["chercher", "caractère", "accentué", "mal", "affiché", "--projets", "--json"]).1).unwrap();
    assert_eq!(json["b"]["resultats"][0]["place"], 1);
}

#[test]
fn ce_qui_manque_se_dit() {
    let e = cafe("manque");
    e.note("p/notes/colis", "resume: Le colis part le lundi.\n", "Le transporteur passe à midi.\n\nLe carton pèse deux kilos.");
    let (_, texte) = premiere(&e, "p", &["colis", "lundi", "transporteur", "jours"]);
    assert!(texte.contains("Il manque à la plus complète : jours"), "{texte}");
    let (_, texte) = premiere(&e, "p", &["colis", "lundi"]);
    assert!(!texte.contains("Il manque"), "{texte}");
    // Autour de la phrase trouvée, celles qui l'entourent.
    let (_, texte) = premiere(&e, "p", &["transporteur"]);
    assert!(texte.contains("> Le transporteur passe à midi. Le carton pèse deux kilos."), "{texte}");
}

#[test]
fn le_readme_repond_parfois_mieux_que_les_notes() {
    let e = cafe("readme");
    e.ecrire("p/README.md", "# Projet\n\nPour lancer le site en local : ouvrir le port 8080.\n");
    let (_, texte) = e.lancer("p", &["chercher", "site", "port", "local"]);
    assert!(texte.contains("Lis README.md"), "{texte}");
    let (_, texte) = e.lancer("p", &["chercher", "livraison", "site"]);
    assert!(!texte.contains("README.md"), "{texte}");
}

#[test]
fn un_journal_plus_recent_s_annonce() {
    let e = Essai::nouveau("journal-recent");
    e.projet("p", &[], &[]);
    e.ecrire("p/decisions/poids.md", "---\ntype: decision\nstatut: propose\nresume: Un dépôt pèse au plus 80 kg.\nmaj: 2026-05-01\n---\n# Poids d'un dépôt\n\nUn chariot a été acheté.\n");
    e.ecrire("p/journal/juin.md", "---\nresume: L'essieu du chariot est cassé.\nmaj: 2026-06-10\n---\n# Compte rendu de juin\n");
    e.ecrire("p/journal/mai.md", "---\nresume: Une réunion sur le repas.\nmaj: 2026-06-12\n---\n# Compte rendu de mai\n");
    e.ecrire("p/journal/avril.md", "---\nresume: Le chariot arrive bientôt.\nmaj: 2026-04-10\n---\n# Compte rendu d'avril\n");
    for demande in [&["chercher", "chariot", "dépôt", "poids"][..], &["chercher", "poids", "dépôt"]] {
        let r = e.lancer("p", demande).1;
        assert!(r.contains("dans le journal : juin (2026-06-10)") && !r.contains("mai (") && !r.contains("avril (") && !r.contains("tous les mots demandés"), "{r}");
    }
    assert!(!e.lancer("p", &["chercher", "chariot", "dépôt", "--tout"]).1.contains("Plus récent"), "déjà montré");
}
