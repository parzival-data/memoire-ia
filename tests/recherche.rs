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
    e.projet("m", &[], &["p"]);
    e.projet("p", &[], &[]);
    e.ecrire("p/decisions/poids.md", "---\ntype: decision\nstatut: propose\nresume: Un dépôt pèse au plus 80 kg.\nmaj: 2026-05-01\n---\n# Poids d'un dépôt\n\nUn chariot a été acheté.\n");
    e.ecrire("p/journal/juin.md", "---\nresume: L'essieu du chariot est cassé.\nmaj: 2026-06-10\n---\n# Compte rendu de juin\n");
    e.ecrire("p/journal/mai.md", "---\nresume: Des tables neuves.\nmaj: 2026-06-12\n---\n# Compte rendu de mai\n");
    e.ecrire("p/journal/avril.md", "---\nresume: Le chariot arrive bientôt.\nmaj: 2026-04-10\n---\n# Compte rendu d'avril\n");
    for demande in [&["chercher", "chariot", "dépôt", "poids"][..], &["chercher", "poids", "dépôt"]] {
        let r = e.lancer("p", demande).1;
        assert!(r.contains("- juin:") && r.contains("L'essieu du chariot est cassé") && !r.contains("- mai:") && !r.contains("- avril:") && !r.contains("tous les mots demandés"), "{r}");
    }
    let r = e.lancer("m", &["chercher", "poids", "dépôt", "--projets"]).1;
    assert!(r.contains("  - p:juin:") && r.contains("Plus récent dans le journal"), "{r}");
    assert!(!e.lancer("p", &["chercher", "chariot", "dépôt", "--tout"]).1.contains("lus récent"), "déjà montré");
}

/// Le mot qui rapproche est partout, ou change de forme : le compte rendu passe quand même, le plus proche d'abord.
#[test]
fn un_mot_courant_ne_cache_pas_un_compte_rendu() {
    let e = Essai::nouveau("journal-courant");
    e.projet("p", &[], &[]);
    e.ecrire("p/decisions/serre.md", "---\ntype: decision\nstatut: propose\nresume: La serre ferme à 17 heures.\nmaj: 2026-05-01\n---\n# Serre\n\nPersonne ne peut surveiller le jardin après.\n");
    for i in 0..40 {
        e.note(&format!("p/notes/n{i}"), "", "Le jardin et la serre accueillent les adhérents.");
        e.ecrire(&format!("p/journal/cr{i}.md"), &format!("---\nresume: Réunion {i}.\nmaj: 2026-06-0{}\n---\n# Réunion {i}\n\n- Le jardin est propre.\n- {}\n", 1 + i % 9, if i == 23 { "Nadia surveille la serre jusqu'à 20 heures." } else { "La serre est balayée." }));
    }
    let r = e.lancer("p", &["chercher", "serre", "heures"]).1;
    assert!(r.contains("- cr23:") && r.contains("Nadia surveille la serre jusqu'à 20 heures") && (2..=5).contains(&r.matches("- cr").count()) && r.contains(" autres"), "{r}");
}

/// Des comptes rendus redisent la règle mot pour mot : celui qui touche sa raison passe devant, même plus ancien que les bavards.
#[test]
fn une_regle_redite_ne_cache_pas_ce_qui_la_change() {
    let e = Essai::nouveau("journal-redites");
    e.projet("p", &[], &[]);
    e.ecrire("p/decisions/serre.md", "---\ntype: decision\nstatut: propose\nresume: La serre ferme à 17 heures.\nmaj: 2026-05-01\n---\n# Serre\n\nLa serre ferme à 17 heures, car personne ne peut surveiller après.\n");
    let jour = |nom: &str, date: &str, texte: &str| e.ecrire(&format!("p/journal/{nom}.md"), &format!("---\nresume: Réunion du {date}.\nmaj: {date}\n---\n# Réunion du {date}\n\n- {texte}\n"));
    for i in 1..6 {
        jour(&format!("redit{i}"), &format!("2026-06-0{i}"), "La serre ferme à 17 heures. Le café était bon.");
        jour(&format!("bavard{i}"), &format!("2026-07-0{i}"), "Le café était bon.");
    }
    jour("nadia", "2026-05-20", "Nadia surveille désormais jusqu'à 20 heures.");
    let r = e.lancer("p", &["chercher", "fermeture", "serre", "heures"]).1;
    assert!(r.contains("- nadia:") && r.contains("Nadia surveille désormais"), "{r}");
}

/// Vingt comptes rendus partagent un mot avec la question. Celui qui touche la raison de la règle se montre sous elle, et quand on l'ouvre.
#[test]
fn le_journal_se_montre_sous_la_regle_qu_il_touche() {
    let e = Essai::nouveau("journal-regle");
    e.projet("p", &[], &[]);
    let regle = |nom: &str, dit: &str, raison: &str| e.ecrire(&format!("p/decisions/{nom}.md"), &format!("---\ntype: decision\nstatut: propose\nresume: {dit}\nmaj: 2026-05-01\n---\n# {nom}\n\n{dit}\n\nRaison : {raison}\n"));
    regle("machines", "Les machines s'arrêtent à midi.", "la voisine travaille de nuit.");
    regle("livraisons", "Les livraisons partent le mardi.", "le transporteur Morel ne passe que ce jour-là.");
    for i in 1..21 {
        let vrai = match i { 7 => "La voisine a pris un poste de jour.", 9 => "Morel a ajouté une tournée le vendredi.", _ => "Les comptes de juin sont justes." };
        e.ecrire(&format!("p/journal/cr{i}.md"), &format!("---\nresume: Réunion du {i} juin.\nmaj: 2026-06-{i:02}\n---\n# Réunion du {i} juin\n\n- Les machines du mois de juin ont été comptées, numéro {i}.\n- {vrai}\n- Il a fallu livrer {i} chaises.\n"));
    }
    let r = e.lancer("p", &["chercher", "arrêt", "machines"]).1;
    let place = |t: &str| r.find(t).unwrap_or_else(|| panic!("{t}\n{r}"));
    assert!(place("machines [decision") < place("- cr7:8 (2026-06-07) : La voisine a pris un poste de jour."), "{r}");
    assert!(!r.contains("Morel"), "parle d'une autre règle\n{r}");
    assert!(e.lancer("p", &["chercher", "livrer", "mardi"]).1.contains("- cr9:8 (2026-06-09) : Morel a ajouté"), "même famille de mots");
    for commande in ["lire", "fiche"] {
        let r = e.lancer("p", &[commande, "livraisons"]).1;
        assert!(r.contains("Plus récent dans le journal. Si cela touche cette règle") && r.contains("Morel a ajouté"), "{r}");
    }
}

/// La note dit 40, le code dit 60 : la recherche montre les deux. Jamais une clé, un test ni une phrase.
#[test]
fn le_code_qui_donne_une_valeur_se_montre() {
    let e = Essai::nouveau("valeur-du-code");
    e.projet("m", &[], &["p"]);
    e.projet("p", &[], &[]);
    e.ecrire("p/decisions/session.md", "---\ntype: decision\nstatut: propose\nresume: Une session expire après 40 minutes.\nmaj: 2026-05-01\n---\n# Durée de session\n");
    e.ecrire("p/src/compte.py", "# Durée de vie de la session, en minutes\nMAXIMUM = 60\nSESSION_TOKEN = \"abc\"\nsession_password = 1234\nprint(\"La durée de la session est de 3 heures\")\n");
    e.ecrire("p/tests/test_compte.py", "duree_session = 5\n");
    e.ecrire("p/src/envoi.yaml", "envoiMaxMo: 25\n");
    let r = e.lancer("p", &["chercher", "durée", "session"]).1;
    assert!(r.contains("- src/compte.py:2 : MAXIMUM = 60 # Durée de vie") && r.contains("40 minutes") && !r.contains("réunit tous les mots"), "{r}");
    assert!(!r.contains("abc") && !r.contains("1234") && !r.contains("3 heures") && !r.contains("test_compte"), "{r}");
    assert!(e.lancer("p", &["chercher", "envoi", "maximal"]).1.contains("- src/envoi.yaml:1 : envoiMaxMo: 25"));
    assert!(!e.lancer("p", &["chercher", "couleur", "session", "logo", "affiche"]).1.contains("Dans le code"), "trop loin de la demande");
    e.ecrire("p/src/livraison.js", "export function fraisDeLivraison(panier) {\n  if (panier.total >= 45) return 0;\n}\n");
    assert!(e.lancer("p", &["chercher", "livraison", "offerte"]).1.contains("- src/livraison.js:2 : if (panier.total >= 45) return 0; (dans « export function fraisDeLivraison(panier) »)"));
    let r = e.lancer("m", &["chercher", "durée", "session", "--projets"]).1;
    assert!(r.contains("- p:src/compte.py:2 : MAXIMUM = 60"), "{r}");
    assert!(e.lancer("p", &["chercher", "durée", "session", "--json"]).1.contains("\"code\":[{"));
}

#[test]
fn une_famille_de_mots_n_est_pas_le_mot() {
    let e = Essai::nouveau("famille-exacte");
    e.projet("p", &[], &[]);
    e.note("p/notes/colis", "", "Le règlement du lundi pour le transporteur.");
    let r = e.lancer("p", &["chercher", "règle", "lundi", "transporteur"]).1;
    assert!(r.contains("Il manque à la plus complète : règle"), "{r}");
}
