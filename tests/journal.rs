//! Un journal de décisions en un seul fichier, et ce que les premiers essais de la 0.5.0 ont montré.

mod outils;
use outils::Essai;

const CONFIG: &str = "[[objets]]\ntype = \"decision\"\nforme = \"journal\"\nfichiers = [\"docs/CHOIX.md\"]\ndefaut = \"valide\"\n";

fn club(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("p", &[], &[]);
    e.ecrire("p/memoire.toml", CONFIG);
    e.note("p/docs/CHOIX", "", "## 12 mars 2026 · Adhésion dès 16 ans\n\nRemplace : [[2 janvier 2026 · Adhésion libre]]\n\nIl faut 16 ans pour une adhésion.\n\n\
        ## 1er mars 2026 · Prêt des vélos\n\n**Remplace en partie :** l'entrée du 5 janvier 2026\n\nUn vélo se prête deux jours.\n\n\
        ## 2026-02-10 · Nocturne du jeudi\n\nStatut : refusé\n\nOuvrir le jeudi soir.\n\n\
        ## 5 janvier 2026 · Prêt du matériel\n\nTout se prête une semaine, vélo compris. Caution de 20 euros.\n\n\
        ## 2 janvier 2026 · Adhésion libre\n\nAdhésion ouverte à tous, sans âge minimum.");
    e.commit("p");
    e
}

#[test]
fn chaque_entree_a_son_statut_et_son_rang() {
    let e = club("journal");
    let dit = |mots: &[&str]| e.lancer("p", mots).1;
    let adhesion = dit(&["chercher", "adhésion", "ans"]);
    assert!(adhesion.starts_with("2026-03-12-adhesion-des-16-ans [decision · valide] docs/CHOIX.md:") && !adhesion.contains("adhesion-libre"), "{adhesion}");
    let velo = dit(&["chercher", "vélo", "prête", "semaine"]);
    assert!(velo.starts_with("2026-03-01-pret-des-velos") && velo.contains("⚠ en partie remplacée par 2026-03-01-pret-des-velos : lis les deux"), "{velo}");
    assert!(dit(&["chercher", "nocturne"]).contains("⚠ idée refusée"));
    let ancienne = dit(&["fiche", "2026-01-02"]);
    assert!(ancienne.contains("⚠ remplacée par 2026-03-12-adhesion-des-16-ans"), "{ancienne}");
    assert!(dit(&["lire", "CHOIX#5 janvier 2026 · Prêt du matériel"]).contains("Caution de 20 euros"));
    let controle = dit(&["verifier"]);
    assert!(controle.contains("1 notes, 5 objets, 0 erreur(s), 0 avertissement(s)"), "{controle}");
}

#[test]
fn seule_l_entree_citee_fait_douter() {
    let e = club("journal-doute");
    e.note("p/notes/tarif", "depend_de: [\"[[CHOIX#5 janvier 2026 · Prêt du matériel]]\"]\n", "20 euros.");
    e.note("p/notes/affiche", "depend_de: [\"[[2026-03-12-adhesion-des-16-ans]]\"]\n", "16 ans.");
    e.commit("p");
    e.ecrire("p/docs/CHOIX.md", &e.lire("p/docs/CHOIX.md").replace("20 euros", "30 euros"));
    // La même réponse avant le commit, sans passer par « fin ».
    for mots in [&["verifier"][..], &["a-revoir"], &["verifier", "--depuis", "HEAD"]] {
        let dit = e.lancer("p", mots).1;
        assert!(dit.contains("tarif") && !dit.contains("affiche"), "{dit}");
    }
    let fin = e.fin("p");
    assert!(fin.contains("- tarif dépend de") && !fin.contains("- affiche dépend") && fin.contains("texte modifié"), "{fin}");
}

#[test]
fn un_remplacement_non_reconnu_et_un_chemin_faux_se_voient() {
    let e = club("journal-faux");
    e.ecrire("p/docs/CHOIX.md", &e.lire("p/docs/CHOIX.md").replace("Adhésion libre]]", "Autre titre]]").replace("2 janvier 2026 · Autre", "Autre"));
    assert!(e.lancer("p", &["verifier"]).1.contains("remplace : « Autre titre » non reconnu"));
    e.ecrire("p/memoire.toml", &CONFIG.replace("docs/CHOIX.md", "CHOIX.md"));
    let (code, dit) = e.lancer("p", &["verifier"]);
    assert!(code == 1 && dit.contains("« CHOIX.md » introuvable depuis la racine du projet. Écris docs/CHOIX.md ?"), "{dit}");
}

#[test]
fn une_note_peut_n_etre_remplacee_qu_en_partie() {
    let e = Essai::nouveau("partiel");
    e.projet("p", &[], &[]);
    e.note("p/decisions/horaires", "type: decision\nstatut: propose\n", "## Semaine\n\nOuvert à 9 h.\n\n## Dimanche\n\nFermé.");
    e.lancer("p", &["valider", "horaires", "--par", "ana"]);
    e.note("p/decisions/dimanche", "type: decision\nstatut: propose\nremplace: [\"[[horaires#Dimanche]]\"]\n", "Ouvert le dimanche.");
    e.note("p/decisions/logo", "type: decision\nstatut: propose\ndecide_par: ana\npreuves: [\"ETAT.md\"]\n", "Logo rouge.");
    let logo = e.lancer("p", &["chercher", "logo"]).1;
    assert!(logo.contains("⚠ décidée par ana") && !logo.contains("pas une décision"), "{logo}");
    let dit = e.lancer("p", &["valider", "dimanche", "logo", "--par", "ana"]).1;
    assert!(dit.contains("horaires : reste en vigueur, sauf « Dimanche »") && dit.contains("logo : valide"), "{dit}");
    let fiche = e.lancer("p", &["fiche", "horaires"]).1;
    assert!(fiche.contains("⚠ en partie remplacée par dimanche (Dimanche)"), "{fiche}");
    let controle = e.lancer("p", &["verifier"]);
    assert!(controle.0 == 0 && controle.1.contains("0 avertissement(s)"), "{}", controle.1);
}

#[test]
fn un_rappel_sans_statut_ne_double_pas_la_ligne() {
    let e = Essai::nouveau("rappel");
    e.projet("p", &[], &[]);
    e.ecrire("p/memoire.toml", "[[objets]]\ntype = \"decision\"\nmotif = \"D-[0-9]+\"\nstatut = \"État\"\nstatuts = { \"✅\" = \"valide\" }\n");
    e.note("p/notes/bilan", "", "| N° | Sujet |\n|---|---|\n| D-1 | Vélos, vélos, vélos |");
    e.note("p/notes/registre", "", "| N° | Décision | État |\n|---|---|---|\n| D-1 | Prêter les vélos. | ✅ |\n| D-2 | Ouvrir tôt. | ✅ |");
    e.note("p/notes/guide", "depend_de: [\"[[registre]]\"]\n", "Suit D-2.");
    e.commit("p");
    let dit = e.lancer("p", &["chercher", "D-1"]).1;
    assert!(dit.starts_with("D-1 [decision · valide] notes/registre.md:9"), "{dit}");
    assert!(e.lancer("p", &["verifier"]).1.contains("2 objets, 0 erreur(s)"));
    // La note dépend du registre, mais n'en cite que D-2.
    let registre = e.lire("p/notes/registre.md");
    e.ecrire("p/notes/registre.md", &registre.replace("Prêter", "Louer"));
    assert!(!e.lancer("p", &["verifier", "--depuis", "HEAD"]).1.contains("guide.md"));
    e.ecrire("p/notes/registre.md", &registre.replace("tôt", "tard"));
    assert!(e.lancer("p", &["verifier", "--depuis", "HEAD"]).1.contains("guide.md"));
}

#[test]
fn rien_a_revoir_ne_rassure_pas_a_tort() {
    let e = Essai::nouveau("rassure");
    e.projet("p", &[], &[]);
    e.ecrire("p/notes/a.md", "# A\n\nTexte.\n");
    e.ecrire("p/notes/b.md", "# B\n\nTexte.\n");
    let dit = e.lancer("p", &["a-revoir"]).1;
    assert!(dit.contains("Aucune note n'a pu être jugée.") && dit.contains("2 note(s) sur 2 sans date"), "{dit}");
    assert!(e.lancer("p", &["verifier"]).1.contains("2 note(s) sans date, donc d'âge inconnu"));
    e.ecrire("p/notes/b.md", "---\nmaj: 2062-01-01\n---\n# B\n\nTexte.\n");
    assert!(e.lancer("p", &["a-revoir"]).1.contains("date maj dans le futur"));
}

#[test]
fn le_plus_grave_et_le_titre_exact_passent_devant() {
    let e = Essai::nouveau("rang");
    e.projet("p", &[], &[]);
    e.ecrire("p/AGENTS.md", "# Autres règles\n");
    for i in 0..9 {
        e.note(&format!("p/notes/n{i}"), "", &format!("{}Le local ferme.", "Clé du local. ".repeat(20)));
    }
    e.ecrire("p/notes/prete.md", &format!("---\nmaj: 2026-06-01\n---\n# Qui garde la clé du local pendant les vacances d'été\n\n{}", "Ana s'en occupe avec Luc. ".repeat(80)));
    let dit = e.lancer("p", &["chercher", "clé", "local"]).1;
    assert!(dit.starts_with("prete "), "{dit}");
    let controle = e.lancer("p", &["verifier", "--max", "1"]).1;
    assert!(controle.contains("AGENTS.md : les règles de la mémoire"), "{controle}");
}

#[test]
fn examiner_reconnait_un_journal_et_se_mefie_des_numeros() {
    let e = club("examiner-journal");
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"p\"\n");
    std::fs::rename(e.chemin("p/docs/CHOIX.md"), e.chemin("p/docs/DECISIONS.md")).unwrap();
    e.note("p/notes/essais", "", "| Modèle | Score |\n|---|---|\n| A1 | 3 |\n| A2 | 4 |\n| A3 | 5 |\n\n| Marque | Pays |\n|---|---|\n| FR4012345 | x |\n| FR4098111 | y |\n| FR4111111 | z |");
    for i in 1..4 {
        e.note(&format!("p/notes/r{i}"), "preuves: [\"ETAT.md\"]\ntitre: x\n", "Texte.");
        e.ecrire(&format!("p/notes/r{i}.md"), &e.lire(&format!("p/notes/r{i}.md")).replace("Résumé de", "Gain de 12 %, essai"));
    }
    let dit = e.lancer("p", &["examiner"]).1;
    assert!(dit.contains("# 5 entrées datées\ntype = \"decision\"  # à vérifier\nforme = \"journal\"\nfichiers = [\"docs/DECISIONS.md\"]"), "{dit}");
    assert!(dit.contains("sens inconnu : A1, A2… (3 lignes") && !dit.contains("FR") && dit.contains("Sous [types.note] (3 notes)"), "{dit}");
}

#[test]
fn un_ecart_de_chiffre_peut_bloquer() {
    let e = Essai::nouveau("chiffre-bloque");
    e.projet("p", &[], &[]);
    e.ecrire("p/memoire.toml", "[types.note]\nchiffres = \"erreur\"\n");
    e.ecrire("p/mesure.csv", "gain,12\n");
    e.ecrire("p/notes/gain.md", "---\nresume: Gain de 99 en 7 jours.\nmaj: 2026-06-01\npreuves: [\"mesure.csv\"]\n---\n# Gain\n");
    let (code, dit) = e.lancer("p", &["verifier"]);
    assert!(code == 0 && dit.contains("chiffre absent de ses preuves : 7, 99"), "{dit}");
    e.ecrire("p/notes/gain.md", &e.lire("p/notes/gain.md").replace("maj:", "chiffres: [99]\nmaj:"));
    let (code, dit) = e.lancer("p", &["verifier"]);
    assert!(code == 1 && dit.contains("chiffre absent de ses preuves : 99"), "{dit}");
}

#[test]
fn une_phrase_de_remplacement_n_est_pas_ignoree() {
    let e = club("journal-phrases");
    e.ecrire("p/docs/CHOIX.md", "# Choix\n\n## 4 mars 2026 · Cadeau de bienvenue\n\nUn badge est offert. Remplace le cadeau décidé le 28 novembre, trop cher.\n\n\
        ## 3 mars 2026 · Montant du parrainage\n\nLe parrain reçoit 5 euros.\n\n## 3 mars 2026 · Horaires : été\n\nOuvert à 8 h.\n\n\
        ## 28 novembre 2025 · Cadeau de bienvenue en nature\n\nCadeau : un casque offert.\n\n\
        ## 2 novembre 2025 · Montant parrainage\n\nLe parrain reçoit 10 euros. Règle initiale, remplacée le 3 mars.\n");
    e.note("p/notes/affiche", "depend_de: [\"[[3 mars 2026 · Horaires : été]]\"]\n", "8 h.");
    let dit = |mots: &[&str]| e.lancer("p", mots).1;
    let cadeau = dit(&["chercher", "cadeau", "bienvenue"]);
    assert!(cadeau.starts_with("2026-03-04-") && cadeau.contains("⚠ en partie remplacée par 2026-03-04-cadeau-de-bienvenue"), "{cadeau}");
    let montant = dit(&["chercher", "montant", "parrainage"]);
    assert!(montant.starts_with("2026-03-03-") && montant.contains("2025-11-02-montant-parrainage [decision · valide]") && montant.contains("⚠ se dit remplacée"), "{montant}");
    let controle = dit(&["verifier"]);
    assert!(controle.contains("se dit remplacée, sans lien vers l'entrée en vigueur") && controle.contains("0 erreur(s)"), "{controle}");
}

#[test]
fn une_archive_laisse_passer_la_note_vivante() {
    let e = Essai::nouveau("archive");
    e.projet("p", &[], &[]);
    e.note("p/archives/prestataire-paiement", "titre: Prestataire paiement\n", "Prestataire de paiement : l'ancien. Paiement, prestataire.");
    e.note("p/notes/caisse", "", "Le prestataire de paiement est choisi.");
    assert!(e.lancer("p", &["chercher", "prestataire", "paiement"]).1.starts_with("caisse "));
}

#[test]
fn examiner_n_ajoute_jamais_d_erreur() {
    let e = Essai::nouveau("examiner-erreurs");
    e.projet("p", &[], &[]);
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"p\"\n");
    for i in 0..4 {
        let cible = if i == 0 { "absente" } else { "n0" };
        e.note(&format!("p/notes/n{i}"), &format!("source: [\"[[{cible}]]\"]\nlieu: [\"[[commune:Paris]]\"]\netat: fini\n"), "Voir [[résumé]][1] et [[1]](https://example.org).\n\n[1]: https://example.org");
    }
    let erreurs = |e: &Essai| e.lancer("p", &["verifier"]).1.lines().filter(|l| l.starts_with("erreur")).count();
    assert_eq!(erreurs(&e), 0, "{}", e.lancer("p", &["verifier"]).1);
    let dit = e.lancer("p", &["examiner"]).1;
    assert!(dit.contains("lieu (4 cibles sur 4 introuvables)") && dit.contains("Réglages écartés, car ils ajouteraient des erreurs : source (+1)"), "{dit}");
}

#[test]
fn un_lien_vers_la_regle_actuelle_suffit() {
    let e = club("journal-ancres");
    let ancre = "4-mars-2026--tarif-daccès--été";
    e.ecrire("p/docs/CHOIX.md", &format!("# Choix\n\n## 4 mars 2026 · Tarif d’accès : été\n\nL’accès au parc coûte 4 euros. Cet objet remplace le haut de page. Elle remplace les tarifs du 3 mars.\n\n\
        ## 3 mars 2026 · Tarif du parc\n\n**Règle initiale, revue le 4 mars.** L’accès au parc coûte 3 euros. [Tarif](#{ancre})\n\n\
        ## 3 mars 2026 · Seuil du parc\n\n**Seuil initial.** Le parc accueille 30 personnes.\n\n\
        ## 3 mars 2026 · Clés du parc\n\nAna garde les clés du parc. La caution a été révisée. [Règle actuelle](#{ancre})\n\n\
        ## 3 mars 2026 · Badges du parc\n\nLes badges ne peuvent être ni révoqués ni remplacés. Un badge perdu sera remplacé par un neuf.\n"));
    let dit = |mots: &[&str]| e.lancer("p", mots).1;
    let tarif = dit(&["chercher", "accès", "parc", "euros"]);
    assert!(tarif.starts_with("2026-03-04-tarif") && !tarif.contains("2026-03-03-tarif"), "{tarif}");
    assert!(dit(&["fiche", "2026-03-03-tarif-du-parc"]).contains("⚠ remplacée par 2026-03-04-tarif"));
    let seuil = dit(&["chercher", "seuil", "parc"]);
    assert!(seuil.contains("2026-03-03-seuil-du-parc [decision]") && seuil.contains("⚠ se dit remplacée : « Seuil initial."), "{seuil}");
    let cles = dit(&["fiche", "2026-03-03-cles-du-parc"]);
    assert!(cles.contains("decision · valide") && cles.contains("⚠ en partie remplacée par 2026-03-04-tarif"), "{cles}");
    assert!(!dit(&["fiche", "2026-03-03-badges-du-parc"]).contains("⚠"));
    let controle = dit(&["verifier"]);
    assert!(controle.matches("se dit remplacée").count() == 1 && controle.matches("non reliée").count() == 1, "{controle}");
    // La nouvelle entrée est en vigueur : rien ne pousse à en chercher une autre.
    let neuve = dit(&["fiche", "2026-03-04-tarif-d-acces-ete"]);
    assert!(neuve.contains("⚠ remplace une entrée plus ancienne, non reliée") && !neuve.contains("Cherche l'entrée"), "{neuve}");
    // Le titre exact d'une entrée remplacée ne mène pas à un silence.
    let titre = dit(&["chercher", "tarif", "du", "parc", "3", "mars", "2026"]);
    assert!(titre.contains("« 3 mars 2026 · Tarif du parc » (2026-03-03-tarif-du-parc) : remplacée par 2026-03-04-tarif"), "{titre}");
}

#[test]
fn deux_regles_actuelles_sont_toutes_deux_montrees() {
    let e = club("journal-deux-ancres");
    e.ecrire("p/docs/CHOIX.md", "# Choix\n\n## 5 mars 2026 · Prix du stand\n\nLe stand coûte 9 euros.\n\n## 4 mars 2026 · Taille du stand\n\nLe stand mesure 3 mètres.\n\n\
        ## 2 mars 2026 · Le stand\n\n**Règle initiale.** Un stand de 2 mètres à 5 euros. [Prix actuel](#5-mars-2026--prix-du-stand) · [Taille actuelle](#4-mars-2026--taille-du-stand)\n\n\
        ## 1 mars 2026 · Horaires du stand\n\nLe stand ouvre à 9 h, au prix et à la taille annoncés. [Prix actuel](#5-mars-2026--prix-du-stand)\n[Taille actuelle](#4-mars-2026--taille-du-stand)\n");
    let fiche = |id: &str| e.lancer("p", &["fiche", id]).1;
    let ancienne = fiche("2026-03-02-le-stand");
    assert!(ancienne.contains("⚠ remplacée par 2026-03-05-prix-du-stand, 2026-03-04-taille-du-stand"), "{ancienne}");
    let horaires = fiche("2026-03-01-horaires-du-stand");
    assert!(horaires.contains("en partie remplacée par 2026-03-05-prix-du-stand") && horaires.contains("en partie remplacée par 2026-03-04-taille-du-stand"), "{horaires}");
}

#[test]
fn des_fichiers_homonymes_et_des_sujets_numerotes_sont_normaux() {
    let e = Essai::nouveau("homonymes");
    e.projet("p", &[], &[]);
    for d in ["nord", "sud"] {
        for i in 1..5 {
            e.note(&format!("p/{d}/theme-0{i}"), &format!("sujets: [theme-0{i}]\n"), "Voir [[theme-01]].");
            e.ecrire(&format!("p/{d}/theme-0{i}.md"), &e.lire(&format!("p/{d}/theme-0{i}.md")).replace("Résumé", &format!("Côté {d}, résumé")));
        }
    }
    let dit = e.lancer("p", &["verifier"]).1;
    assert!(dit.contains("8 notes, 0 erreur(s), 0 avertissement(s)"), "{dit}");
    assert!(e.lancer("p", &["fiche", "sud/theme-01"]).1.contains("sud/theme-04.md"));
}

#[test]
fn un_journal_en_anglais_se_lit_aussi() {
    let e = club("journal-anglais");
    e.ecrire("p/docs/CHOIX.md", "# Decisions\n\n## 2026-01-09 Boat price\n\nSupersedes the decision of 2026-01-02. The boat costs 9 euros.\n\n## 2026-01-08 Boat colour\n\nStatus: Proposed\n\nThe boat is red.\n\n\
        ## 2026-01-07 Boat name\n\nSupersedes: [[2026-01-03 First name]]\n\nThe boat is called Zoe.\n\n## 2026-01-03 First name\n\nThe boat is called Max.\n\n## 2026-01-02 Boat fee\n\nThe boat costs 5 euros.\n");
    let fiche = |id: &str| e.lancer("p", &["fiche", id]).1;
    assert!(fiche("2026-01-02-boat-fee").contains("⚠ en partie remplacée par 2026-01-09-boat-price"), "{}", fiche("2026-01-02-boat-fee"));
    assert!(fiche("2026-01-03-first-name").contains("⚠ remplacée par 2026-01-07-boat-name"), "{}", fiche("2026-01-03-first-name"));
    assert!(fiche("2026-01-08-boat-colour").contains("⚠ proposition, pas une décision"), "{}", fiche("2026-01-08-boat-colour"));
}

/// Des comptes rendus rangés ailleurs que dans `journal/` : le réglage est proposé, et il suffit à les annoncer.
#[test]
fn examiner_propose_le_dossier_des_reunions() {
    let e = Essai::nouveau("dossier-reunions");
    e.projet("p", &[], &[]);
    e.ecrire("p/decisions/tarif.md", "---\ntype: decision\nstatut: valide\nresume: L'entrée coûte 12 euros.\nmaj: 2026-05-01\n---\n# Tarif\n\nL'entrée coûte 12 euros.\n");
    for j in 1..4 {
        e.ecrire(&format!("p/pilotage/reunions/2026-06-0{j}.md"), &format!("---\ntype: note\n---\n# Réunion {j}\n\nLe tarif de l'entrée est remis en cause.\n"));
        e.ecrire(&format!("p/pilotage/points/p{j}.md"), &format!("---\ntype: compte-rendu\ntenue_le: 2026-06-0{j}\n---\n# Point\n\nRien.\n"));
        e.ecrire(&format!("p/pilotage/minutes/{j}.md"), "---\ntype: decision\nmaj: 2026-06-01\n---\n# Choix\n\nUn choix.\n");
    }
    let ligne = r#"journal = ["journal", "pilotage/points", "pilotage/reunions"]"#;
    assert!(e.lancer("p", &["examiner"]).1.contains(&format!("annoncés s'ils sont plus récents qu'une décision\n{ligne}")));
    // Le tableau existe déjà, comme dans le modèle : le répéter rendrait le fichier illisible.
    e.ecrire("p/memoire.toml", &(e.lire("p/memoire.toml") + "[dossiers]\njournal = [\"journal\"]\n"));
    let dit = e.lancer("p", &["examiner"]).1;
    assert!(dit.contains(&format!("remplace la ligne « journal » par : {ligne}.")) && dit.contains("6 notes"), "{dit}");
    let reglages = e.lire("p/memoire.toml");
    let avant = reglages.lines().find(|l| l.starts_with("journal")).unwrap();
    e.ecrire("p/memoire.toml", &reglages.replace(avant, ligne));
    assert!(!e.lancer("p", &["examiner"]).1.contains("Comptes rendus"));
    let r = e.lancer("p", &["chercher", "tarif", "entrée"]).1;
    assert!(r.contains("Journal plus récent que la réponse") && r.contains("2026-06-03:6 (2026-06-03)"), "{r}");
}
