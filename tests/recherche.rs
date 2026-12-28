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
