//! Un projet existant : ce que disent ses notes sans qu'on y touche, et son passage à une version plus récente.

mod outils;
use outils::Essai;
use std::path::Path;

fn copier(de: &Path, vers: &Path) {
    std::fs::create_dir_all(vers).unwrap();
    for e in std::fs::read_dir(de).unwrap().flatten() {
        let cible = vers.join(e.file_name());
        if e.path().is_dir() { copier(&e.path(), &cible) } else { std::fs::copy(e.path(), cible).map(|_| ()).unwrap() }
    }
}

/// `tests/projet-0.5.0` est la mémoire d'exemple de la 0.5.0, avec ses décisions validées. Ne la mets pas à jour : c'est sa raison d'être.
#[test]
fn un_projet_de_la_0_5_0_reste_valide() {
    let e = Essai::nouveau("passage");
    copier(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/projet-0.5.0"), &e.chemin("p"));
    let notes = ["decisions/2026-12-27-fete-au-parc.md", "notes/affluence.md", "notes/budget.md", "memoire.toml"].map(|f| (f, e.lire(&format!("p/{f}"))));
    let (code, dit) = e.lancer("p", &["verifier"]);
    assert!(code == 0 && dit.contains(" 0 erreur(s)"), "{dit}");
    let ici = env!("CARGO_PKG_VERSION");
    assert!(dit.contains(&format!("GitHub contrôle ce projet avec la version 0.5.0, et ce programme est la {ici}")), "{dit}");
    // Une version peut rédiger l'index autrement : le reconstruire suffit, et rien d'autre ne change.
    assert_eq!(e.lancer("p", &["construire"]).0, 0);
    assert!(!e.lancer("p", &["verifier"]).1.contains("en retard"), "{}", e.lancer("p", &["verifier"]).1);
    for (f, avant) in &notes {
        assert_eq!(&e.lire(&format!("p/{f}")), avant, "{f}");
    }
    let suivi = e.lire("p/.github/workflows/memoire.yml").replace("v0.5.0", &format!("v{ici}"));
    e.ecrire("p/.github/workflows/memoire.yml", &suivi);
    assert!(!e.lancer("p", &["verifier"]).1.contains("GitHub contrôle"));
    e.ecrire("p/.github/workflows/memoire.yml", &suivi.replace(&format!("v{ici}"), "v99.0.0"));
    assert!(e.lancer("p", &["verifier"]).1.contains("plus ancienne : réinstalle-le"));
}

#[test]
fn mettre_a_jour_passe_un_projet_a_cette_version_sans_toucher_au_reste() {
    let e = Essai::nouveau("maj");
    copier(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/projet-0.5.0"), &e.chemin("p"));
    let anciennes = e.lire("p/AGENTS.md");
    e.ecrire("p/AGENTS.md", &format!("# Mon projet\n\nUne règle à moi.\n\n{}\n\n## Style\n\nPhrases courtes.\n", anciennes[anciennes.find("## Mémoire").unwrap()..].trim_end()));
    let notes = ["decisions/2026-12-27-fete-au-parc.md", "notes/budget.md", "memoire.toml", "ETAT.md"].map(|f| (f, e.lire(&format!("p/{f}"))));
    let (code, dit) = e.lancer("p", &["mettre-a-jour"]);
    assert!(code == 0 && dit.contains("version 0.5.0 remplacée") && dit.contains("« ## Mémoire » remplacé"), "{dit}");
    let regles = e.lire("p/AGENTS.md");
    assert!(regles.starts_with("# Mon projet\n\nUne règle à moi.\n\n## Mémoire") && regles.ends_with("\n\n## Style\n\nPhrases courtes.\n") && regles.contains("memoire code"), "{regles}");
    for (f, avant) in &notes {
        assert_eq!(&e.lire(&format!("p/{f}")), avant, "{f}");
    }
    let controle = e.lancer("p", &["verifier"]).1;
    assert!(controle.contains(" 0 erreur(s)") && !controle.contains("GitHub contrôle") && !controle.contains("en retard"), "{controle}");
    // Une seconde fois ne change rien. Des règles adaptées sont gardées, et les nouvelles montrées.
    assert!(!e.lancer("p", &["mettre-a-jour"]).1.contains("remplacé"));
    let adaptees = regles.replace("## Mémoire\n", "## Mémoire\n\nIci, demande avant d'écrire.\n");
    e.ecrire("p/AGENTS.md", &adaptees);
    let dit = e.lancer("p", &["mettre-a-jour"]).1;
    assert!(dit.contains("a été adapté à ce projet, il est gardé") && dit.contains("memoire chercher"), "{dit}");
    assert_eq!(e.lire("p/AGENTS.md"), adaptees);
    // Un programme plus ancien que le projet ne le fait pas reculer.
    let suivi = e.lire("p/.github/workflows/memoire.yml").replace(&format!("v{}", env!("CARGO_PKG_VERSION")), "v99.0.0");
    e.ecrire("p/.github/workflows/memoire.yml", &suivi);
    assert_ne!(e.lancer("p", &["mettre-a-jour"]).0, 0);
    assert_eq!(e.lire("p/.github/workflows/memoire.yml"), suivi);
}

/// Des règles adaptées sont gardées par `mettre-a-jour` : `verifier` le rappelle tant que personne n'a repris les nouvelles.
#[test]
fn des_regles_adaptees_puis_oubliees_sont_signalees() {
    let e = Essai::nouveau("regles-adaptees");
    std::fs::create_dir_all(e.chemin("p")).unwrap();
    assert_eq!(e.lancer("p", &["installer", &format!("{}/p", e.racine())]).0, 0);
    let marque = format!("<!-- règles de memoire {} -->", env!("CARGO_PKG_VERSION"));
    let neuves = e.lire("p/AGENTS.md");
    assert!(neuves.contains(&format!("## Mémoire\n{marque}\n")), "{neuves}");
    let dit = |texte: &str| {
        e.ecrire("p/AGENTS.md", texte);
        e.lancer("p", &["verifier"]).1
    };
    assert!(!dit(&neuves).contains("version plus ancienne"));
    // Adaptées depuis cette version : rien à reprendre.
    let adaptees = neuves.replace(&marque, &format!("{marque}\n\nIci, demande avant d'écrire."));
    assert!(!dit(&adaptees).contains("version plus ancienne"));
    // Adaptées depuis une autre version, ou depuis une version inconnue.
    for ancienne in [adaptees.replace(&marque, "<!-- règles de memoire 0.12.0 -->"), adaptees.replace(&marque, "")] {
        let r = dit(&ancienne);
        assert!(r.contains("a été adapté et peut dater d'une version plus ancienne") && r.contains(&marque) && r.contains(" 0 erreur(s)"), "{r}");
    }
    // Un titre « Mémoire » sans rapport avec l'outil.
    assert!(!dit("# Projet\n\n## Mémoire\n\nLa mémoire vive du serveur : 8 Go.\n").contains("version plus ancienne"));
    // Posées telles quelles par une version plus ancienne.
    let r = dit(&std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/projet-0.5.0/AGENTS.md")).unwrap());
    assert!(r.contains("« memoire mettre-a-jour » la remplace"), "{r}");
}

/// Une décision dictée s'applique tout de suite : celle qu'elle remplace ne bloque plus quand le code suit la nouvelle.
#[test]
fn une_decision_remplacee_par_une_decision_dictee_ne_suit_plus_le_code() {
    let e = Essai::nouveau("dictee-code");
    e.projet("p", &[], &[]);
    e.ecrire("p/src/envoi.py", "MAX_ENVOI = 40\n");
    e.ecrire("p/decisions/vieille.md", "---\ntype: decision\ntitre: Envoi par 25\nresume: On envoie 25 lettres à la fois.\nstatut: valide\nvalide_par: ana\nmaj: 2026-01-05\npreuves: [\"src/envoi.py :: MAX_ENVOI = 25\"]\n---\n\nOn envoie 25 lettres.\n");
    let neuve = |par: &str| format!("---\ntype: decision\ntitre: Envoi par 40\nresume: On envoie 40 lettres à la fois.\nstatut: propose\n{par}maj: 2026-02-05\nremplace: [\"[[vieille]]\"]\n---\n\nOn envoie 40 lettres.\n");
    e.ecrire("p/decisions/neuve.md", &neuve(""));
    assert!(e.lancer("p", &["verifier"]).1.contains("preuve périmée"));
    e.ecrire("p/decisions/neuve.md", &neuve("decide_par: ana\npreuves: [\"dit par ana le 2026-02-05\"]\n"));
    let r = e.lancer("p", &["verifier"]).1;
    assert!(!r.contains("preuve périmée") && !r.contains("applique encore") && r.contains(" 0 erreur(s)"), "{r}");
    // L'index le dit aussi : sans terminal, c'est lui qu'on lit.
    assert_eq!(e.lancer("p", &["construire"]).0, 0);
    let page = e.lire("p/index/themes/decisions.md");
    assert!(page.contains("*decision · valide, remplacée par neuve, selon ana*") && page.contains("*decision · propose, décidée par ana*"), "{page}");
    // Le code n'a pas suivi : c'est à dire, sans bloquer.
    e.ecrire("p/src/envoi.py", "MAX_ENVOI = 25\n");
    let r = e.lancer("p", &["verifier"]).1;
    assert!(r.contains("src/envoi.py applique encore cette règle, remplacée par neuve") && r.contains(" 0 erreur(s)"), "{r}");
}

/// Un dossier de décisions au format ADR, sans en-tête.
fn adr(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("p", &[], &[]);
    let note = |f: &str, titre: &str, statut: &str, texte: &str| e.ecrire(&format!("p/docs/adr/{f}.md"), &format!("# {titre}\n\n## Status\n\n{statut}\n\n## Decision\n\n{texte}\n"));
    note("0001-use-postgres", "1. Use Postgres", "Superseded by [4. Use SQLite](0004-use-sqlite.md)", "The database is Postgres.");
    note("0002-use-email", "2. Use email", "Accepted", "Alerts are sent by email.");
    note("0003-use-chat", "3. Use chat", "Accepted\n\nSupersedes [2. Use email](0002-use-email.md)", "Alerts are sent by chat.");
    note("0004-use-sqlite", "4. Use SQLite", "Accepted", "The database is SQLite.");
    note("0005-use-sms", "5. Use SMS", "Proposed\n\nSupersedes [3. Use chat](0003-use-chat.md)", "Alerts are sent by SMS.");
    note("0006-use-cron", "6. Use cron", "Superseded by ADR-0007", "Jobs run with cron.");
    note("0007-use-queue", "7. Use a queue", "Accepted", "Jobs run in a queue.");
    note("0008-use-ftp", "8. Use FTP", "Superseded by ADR-0042", "Files are sent by FTP.");
    e
}

#[test]
fn un_remplacement_ecrit_dans_une_note_est_lu() {
    let e = adr("adr");
    let dit = |mots: &[&str]| e.lancer("p", mots).1;
    let base = dit(&["chercher", "database"]);
    assert!(base.starts_with("0004-use-sqlite") && !base.contains("\n0001-"), "{base}");
    assert!(dit(&["fiche", "0001-use-postgres"]).contains("⚠ remplacée par 0004-use-sqlite"));
    assert!(dit(&["fiche", "0002-use-email"]).contains("⚠ remplacée par 0003-use-chat"));
    // Une simple proposition ne remplace encore rien.
    assert!(!dit(&["fiche", "0003-use-chat"]).contains("⚠"), "{}", dit(&["fiche", "0003-use-chat"]));
    assert!(dit(&["fiche", "0006-use-cron"]).contains("⚠ remplacée par 0007-use-queue"));
    assert!(dit(&["fiche", "0008-use-ftp"]).contains("⚠ se dit remplacée : « Superseded by ADR-0042 »"));
    let controle = dit(&["verifier"]);
    assert!(controle.contains(" 0 erreur(s)") && controle.matches("se dit remplacée").count() == 1, "{controle}");
}

#[test]
fn en_francais_l_en_tete_garde_le_dernier_mot() {
    let e = Essai::nouveau("remplace-texte");
    e.projet("p", &[], &[]);
    e.note("p/notes/hebergement", "", "Le site est chez Ana.");
    e.note("p/notes/serveur", "", "Remplace [[hebergement]].\n\nLe site est sur un serveur loué.");
    e.note("p/notes/tarif", "statut: actif\n", "Entrée à 3 euros.");
    e.note("p/notes/tarif-ete", "", "Cette décision remplace [[tarif]] depuis le 3 mars.");
    e.note("p/notes/horaires", "", "Ouvert le matin et le soir.\n\nRemplacée en partie par [[horaires-ete]].");
    e.note("p/notes/horaires-ete", "", "Fermé le soir en été.");
    e.note("p/notes/pompe", "", "Une pompe et un filtre.");
    e.note("p/notes/filtre", "", "Un filtre en papier.");
    e.note("p/notes/entretien", "depend_de: [\"[[hebergement]]\"]\n", "- Remplace [[filtre]] tous les ans.\n- Remplace [[pompe]].\n* Replaces [[pompe]]\n\n> Remplace [[pompe]].\n\n- Remplace [[pompe]] par [[filtre]].\n- `Remplace [[pompe]].`\n\n```\nRemplace [[pompe]].\n```\n\nIl faut savoir ce qui remplace [[pompe]].");
    let fiche = |id: &str| e.lancer("p", &["fiche", id]).1;
    assert!(fiche("hebergement").contains("⚠ remplacée par serveur"), "{}", fiche("hebergement"));
    assert!(fiche("tarif").contains("⚠ un texte la dit remplacée par tarif-ete, mais son statut est « actif »"), "{}", fiche("tarif"));
    assert!(fiche("horaires").contains("⚠ en partie remplacée par horaires-ete : lis les deux"), "{}", fiche("horaires"));
    for id in ["pompe", "filtre"] {
        assert!(!fiche(id).contains("⚠"), "{}", fiche(id));
    }
    // Le lien d'un modèle de note ne mène nulle part.
    e.ecrire("p/memoire.toml", &(e.lire("p/memoire.toml") + "[controles]\nliens_casses = \"avertissement\"\n"));
    e.note("p/modeles/decision", "", "Remplace [[ancienne-note]].");
    e.note("p/notes/adresse", "", "Au 2 rue du Parc.\n\n- Superseded by [[adresse-2]]");
    e.note("p/notes/adresse-2", "", "Au 9 rue du Lac.");
    assert!(fiche("adresse").contains("⚠ remplacée par adresse-2"), "{}", fiche("adresse"));
    // Un projet sans erreur n'en gagne pas : ce qui n'est dit que par un texte avertit.
    let controle = e.lancer("p", &["verifier"]).1;
    assert!(controle.contains(" 0 erreur(s)") && controle.contains("s'appuie sur hebergement, qui est remplacée"), "{controle}");
}

#[test]
fn une_ligne_donne_son_type_a_un_dossier() {
    let e = adr("dossier");
    let dit = |mots: &[&str]| e.lancer("p", mots).1;
    let propose = dit(&["examiner"]);
    assert!(propose.contains("[dossiers.types]\n\"docs/adr\" = \"decision\"  # 8 note(s) sans type") && !propose.contains("Rien à déclarer") && !propose.contains("remplacee_par"), "{propose}");
    let reglage = e.lire("p/memoire.toml");
    e.ecrire("p/memoire.toml", &format!("{reglage}\n[dossiers]\nignores = []\n\n[dossiers.types]\n\"docs/adr\" = \"decision\"\n"));
    e.ecrire("p/docs/adr/lisez.md", "---\ntype: note\n---\n# Lisez\n\nMode d'emploi.\n");
    assert!(dit(&["fiche", "0004-use-sqlite"]).contains("decision · valide"), "{}", dit(&["fiche", "0004-use-sqlite"]));
    assert!(dit(&["fiche", "lisez"]).contains("note · sans statut"));
    // 0002 est « Accepted », mais 0003 la remplace : le texte d'une fiche ne se corrige pas toujours.
    assert_eq!(dit(&["liste", "--type", "decision"]).matches(" [decision · valide]").count(), 3, "{}", dit(&["liste", "--type", "decision"]));
    assert!(dit(&["verifier"]).contains(" 0 erreur(s)"), "{}", dit(&["verifier"]));
    assert!(dit(&["examiner"]).contains("Rien à déclarer"), "{}", dit(&["examiner"]));
    // Une validation humaine tient, et une décision marquée à la main se voit.
    e.commit("p");
    assert_eq!(e.lancer("p", &["valider", "0004-use-sqlite", "--par", "Ana"]).0, 0);
    assert!(dit(&["verifier"]).contains(" 0 erreur(s)"), "{}", dit(&["verifier"]));
    e.ecrire("p/docs/adr/0009-use-fax.md", "---\nstatut: valide\nmaj: 2026-06-15\n---\n# 9. Use fax\n\nFax.\n");
    assert!(e.fin("p").contains("sans passer par « memoire valider »"));
    e.ecrire("p/memoire.toml", &format!("{reglage}\n[dossiers.types]\n\"docs/adr\" = \"choix\"\n"));
    assert!(dit(&["verifier"]).contains("le type « choix », inconnu. Choisis"), "{}", dit(&["verifier"]));
}

/// Un dépôt qui n'a jamais vu l'outil, sans aucun réglage.
#[test]
fn une_fiche_dit_son_statut_dans_sa_propre_section() {
    let e = Essai::nouveau("section");
    e.projet("p", &[], &[]);
    let note = |f: &str, titre: &str, statut: &str, texte: &str| e.ecrire(&format!("p/adr/{f}.md"), &format!("# {titre}\n\nDate : 2023-02-08\n\n## État\n\n{statut}\n\n## Contexte\n\n{texte}\n"));
    note("0001-effacer-donnees", "1. Effacer les données", "Obsolète - remplacé par 0002-archiver-données.md", "Une ligne effacée est marquée.");
    note("0002-archiver-données", "2. Effacer les données, avec archive", "Accepté", "Une ligne effacée part dans une archive.");
    note("0003-cache", "3. Garder un cache", "Superseded", "Le cache est en mémoire.");
    note("0004-robot", "4. Employer un robot", "Obsolète : le robot est éteint.", "Un robot trie.");
    note("0005-salle", "5. Louer la salle", "Accepté par le client, il reste à signer le devis avant mars.", "La salle est grande.");
    e.ecrire("p/adr/template.md", "---\nstatut: \"{propose | valide}\"\ntype: \"{sorte de décision}\"\n---\n# Titre\n\nVoir [une autre](aaaa-mm-jj-autre.md).\n");
    e.ecrire("p/docs/template-courrier.md", "# Courrier\n\nVoir [la liste](liste.md).\n");
    let dit = |mots: &[&str]| e.lancer("p", mots).1;
    let r = dit(&["chercher", "effacer", "données"]);
    assert!(r.starts_with("0002-archiver-données [valide]") && !r.contains("\n0001-"), "{r}");
    let f = dit(&["fiche", "0001-effacer-donnees"]);
    assert!(f.contains("⚠ remplacée par 0002-archiver-données") && f.contains("2023-02-08") && f.contains("\nUne ligne effacée est marquée."), "{f}");
    assert!(dit(&["fiche", "0003-cache"]).contains("⚠ remplacée"));
    assert!(dit(&["fiche", "0004-robot"]).contains("note · clos"));
    assert!(dit(&["fiche", "0005-salle"]).contains("note · sans statut"), "une phrase n'est pas un statut");
    // Les exemples d'un modèle à remplir ne sont pas des erreurs, un vrai lien cassé si.
    let (_, r) = e.lancer("p", &["verifier"]);
    assert!(r.contains("template-courrier.md:3 : lien cassé") && !r.contains("adr/template.md") && r.contains(" 1 erreur(s)"), "{r}");
    assert!(!dit(&["examiner"]).contains("sorte de décision"));
}

/// Une fiche numérotée peut finir par son statut. « Amendé par » n'est pas son résumé, et un lien par référence s'affiche sans crochets.
#[test]
fn une_fiche_numerotee_finit_par_son_statut() {
    let e = Essai::nouveau("statut-a-la-fin");
    e.projet("p", &[], &[]);
    e.ecrire("p/docs/adr/0006-etiquettes.md", "# 6. Étiquettes\n\nDate: 2018-12-12\nSuperseded: 2019-12-19 by [ADR 14](0014-labels.md)\n\n## Context\n\nChaque page porte une étiquette.\n\n### Option 1\n\nRien.\n\n### Option 2\n\nTout.\n\n## Decision\n\nOption 2.\n\n## Status\n\nSuperseded\n");
    e.ecrire("p/docs/adr/0014-labels.md", "# 14. Labels\n\n## État\n\nAmendé par [0020-couleurs.md][0020]\n\n[0020]: ./0020-couleurs.md\n\n## Contexte\n\nUn [label][0020] remplace l'étiquette.\n");
    e.ecrire("p/notes/suivi.md", "# Suivi\n\n## Un\n\nA.\n\n## Deux\n\nB.\n\n## Trois\n\nC.\n\n## Status\n\nRejected\n");
    let r = e.lancer("p", &["fiche", "0006-etiquettes"]).1;
    assert!(r.contains("· remplace ·") && r.contains("⚠ remplacée par 0014-labels"), "{r}");
    let r = e.lancer("p", &["fiche", "0014-labels"]).1;
    assert!(r.contains("Un label remplace l'étiquette") && !r.contains("Amendé"), "{r}");
    assert!(!e.lancer("p", &["fiche", "suivi"]).1.contains("refuse"), "une note ordinaire n'est pas une fiche");
}
