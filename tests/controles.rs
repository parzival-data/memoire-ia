//! Ce que voit le contrôle de fin une fois le travail enregistré, et les contrôles qu'un projet choisit.

mod outils;
use outils::{git, session, Essai};

fn projet(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("p", &[], &[]);
    e.note("p/notes/tarif", "", "Prix : 10.");
    e.note("p/notes/budget", "depend_de: [\"[[tarif]]\"]\n", "On vend à 10.");
    e.commit("p");
    e
}

#[test]
fn le_travail_deja_envoye_est_controle() {
    let e = projet("envoye");
    git(&e, ".", &["clone", "-q", "--bare", "p", "serveur"]);
    // Une copie neuve, sans aucun contrôle précédent : le cas d'une IA dans le cloud.
    git(&e, ".", &["clone", "-q", "serveur", "ia"]);
    git(&e, "ia", &["switch", "-qc", "travail"]);
    e.note("ia/notes/tarif", "type: inconnu\n", "Prix : 20.");
    e.commit("ia");
    git(&e, "ia", &["push", "-q", "-u", "origin", "travail"]);
    let dit = session(&e, "ia", "a");
    assert!(dit.contains("type « inconnu »") && dit.contains("budget dépend de tarif"), "{dit}");
}

#[test]
fn un_commit_corrige_apres_coup_est_controle() {
    let e = projet("amend");
    assert_eq!(session(&e, "p", "a"), "");
    git(&e, "p", &["add", "-A"]);
    git(&e, "p", &["commit", "-qm", "relu_avec"]);
    assert_eq!(session(&e, "p", "a"), "");
    e.note("p/notes/tarif", "type: inconnu\n", "Prix : 10.");
    git(&e, "p", &["add", "-A"]);
    git(&e, "p", &["commit", "-q", "--amend", "-m", "prix"]);
    assert!(session(&e, "p", "a").contains("type « inconnu »"));
    e.note("p/notes/tarif", "", "Prix : 10.");
    e.commit("p");
    session(&e, "p", "a");
    e.ecrire("p/prix.py", "PRIX = 20\n");
    e.commit("p");
    assert!(session(&e, "p", "a").contains("Des fichiers ont changé, pas la mémoire"));
    assert_eq!(session(&e, "p", "a"), "", "un rappel ne se répète pas");
}

#[test]
fn le_travail_des_autres_n_est_pas_reproche() {
    let e = projet("autres");
    git(&e, ".", &["clone", "-q", "--bare", "p", "serveur"]);
    for x in ["ia1", "ia2"] {
        git(&e, ".", &["clone", "-q", "serveur", x]);
        session(&e, x, "0");
        git(&e, x, &["checkout", "-q", "."]);
    }
    // Même nom, même adresse : une seule personne avec deux IA.
    e.note("ia1/notes/tarif", "type: inconnu\n", "Prix : 20.");
    e.commit("ia1");
    git(&e, "ia1", &["push", "-q"]);
    git(&e, "ia2", &["fetch", "-q"]);
    assert_eq!(session(&e, "ia2", "a"), "", "reçu, pas encore fusionné");
    git(&e, "ia2", &["merge", "-q", "--ff-only", "origin/main"]);
    assert!(!session(&e, "ia2", "a").contains("inconnu"));
}

#[test]
fn un_reglage_du_sens_se_montre() {
    let e = projet("reglage");
    session(&e, "p", "a");
    let t = e.lire("p/memoire.toml");
    e.ecrire("p/memoire.toml", &format!("{t}[statuts]\nrelu = \"valide\"\n[types.decision]\nvalidation = \"ia\"\n"));
    let dit = session(&e, "p", "a");
    assert!(dit.contains("statuts : relu = \\\"valide\\\", avant : rien") && dit.contains("type decision, validation = \\\"ia\\\""), "{dit}");
    assert_eq!(session(&e, "p", "a"), "");
    e.ecrire("p/memoire.toml", &format!("{t}[statuts]\nvalide = \"propose\"\n"));
    assert!(e.lancer("p", &["verifier"]).1.contains("son sens ne change pas"));
}

#[test]
fn les_chiffres_se_controlent_si_le_type_le_demande() {
    let e = projet("chiffres");
    e.ecrire("p/releve.txt", "marge 0,3096 ; ventes 1 487 ; vente du 3 mars 2026\n");
    let note = |resume: &str, suite: &str| e.ecrire("p/resultats/r.md", &format!("---\ntype: resultat\nresume: {resume}\nmaj: 2026-06-15\n{suite}---\n# Résultat\n"));
    let verifier = || e.lancer("p", &["verifier"]).1;
    let t = e.lire("p/memoire.toml");
    let regler = |chiffres: &str| e.ecrire("p/memoire.toml", &format!("{t}[types.resultat]\ndossier = \"resultats\"\nvalidation = \"ia\"\n{chiffres}"));
    regler("");
    note("La marge est de 45 %.", "preuves: [\"releve.txt\"]\n");
    assert!(!verifier().contains("chiffre"), "muet tant que le projet ne l'a pas demandé");
    regler("chiffres = true\n");
    assert!(verifier().contains("chiffre absent de ses preuves : 45"), "{}", verifier());
    assert!(e.lancer("p", &["chercher", "marge"]).1.contains("⚠ chiffre absent"));
    // Arrondi, pourcentage, milliers et dates.
    note("Marge de 31 % en 2026, soit 30,96 %, pour 1487 ventes au 2026-06-12.", "preuves: [\"releve.txt\"]\n");
    assert!(!verifier().contains("chiffre"), "{}", verifier());
    note("Il manque 13 ventes.", "preuves: [\"releve.txt\"]\ncalcules: [13]\n");
    assert!(!verifier().contains("chiffre"), "{}", verifier());
    // Seul le passage cité compte, et sans preuve lisible l'outil ne laisse rien croire.
    note("Il y a 1487 ventes.", "preuves: [\"releve.txt :: marge 0,3096\"]\n");
    assert!(verifier().contains("preuves : 1487"), "{}", verifier());
    note("La marge est de 45 %.", "preuves: [\"https://example.com\"]\n");
    assert!(verifier().contains("chiffres non contrôlés"), "{}", verifier());
}

#[test]
fn des_espaces_ne_perdent_pas_une_preuve() {
    let e = projet("espaces");
    e.ecrire("p/page.html", "<h1 class = \"titre\">Bonjour\n  à tous</h1>\n");
    e.note("p/notes/page", "preuves: [\"page.html :: <h1 class=\\\"titre\\\">Bonjour à tous\"]\n", "Le titre.");
    assert!(!e.lancer("p", &["verifier"]).1.contains("preuve périmée"), "{}", e.lancer("p", &["verifier"]).1);
    e.ecrire("p/page.html", "<h1 class=\"titre\">Au revoir</h1>\n");
    assert!(e.lancer("p", &["verifier"]).1.contains("preuve périmée"));
}

#[test]
fn une_recherche_faible_se_dit() {
    let e = projet("faible");
    e.note("p/notes/taxes", "sujets: [fiscalité]\n", "Taxes à 20 %.");
    let faible = |mots: &[&str]| { let r = e.lancer("p", &[&["chercher"], mots].concat()).1; (r.contains("Reformule"), r.contains("fiscalité")) };
    assert_eq!(faible(&["taxes"]), (false, false));
    assert_eq!(faible(&["TVA"]), (true, true), "rien de trouvé");
    assert_eq!(faible(&["prix", "TVA", "réduite"]), (true, true), "un mot sur trois");
}

#[test]
fn une_cle_d_acces_se_voit() {
    let e = projet("cle");
    let cle = format!("{}-fictif-0123456789abcdef", "sk");
    e.note("p/notes/acces", "", &format!("Clé {cle}, commit 6dc156c0f1e2d3c4b5a69788, tâche risk-management-of-something-long."));
    let dit = e.fin("p");
    assert!(dit.contains("notes/acces.md:7 : ressemble à une clé") && !dit.contains(&cle), "{dit}");
}

#[test]
fn un_nombre_se_cherche_en_entier() {
    let e = projet("nombres");
    e.note("p/notes/tournoi", "", "Il y a 13 tables de 4 joueurs.");
    e.note("p/notes/stock", "", "Un seuil de 4,13 jeux pour 1 500 prêts, dit la section 2.4.");
    for mots in ["4,13", "4.13", "1500", "2.4"] {
        let r = e.lancer("p", &["chercher", mots]).1;
        assert!(r.contains("stock notes/stock.md") && !r.contains("tournoi"), "{mots} : {r}");
    }
}

#[test]
fn deux_sections_du_meme_nom_se_distinguent() {
    let e = projet("sections");
    e.note("p/notes/frais", "", "## Adhésion\n\n### Montant\n\nOn paie 30 euros par an.\n\n## Caution\n\n### Montant\n\nOn bloque 50 euros.");
    let r = e.lancer("p", &["chercher", "caution", "montant"]).1;
    assert!(r.contains("§ Caution#Montant") && r.contains("frais.md:15"), "{r}");
    let r = e.lancer("p", &["lire", "frais#Montant"]);
    assert!(r.0 == 2 && r.1.contains("désigne 2 sections") && r.1.contains("frais:15  frais#Caution#Montant"), "{r:?}");
    let r = e.lancer("p", &["lire", "frais#Caution#Montant"]).1;
    assert!(r.contains("50 euros") && !r.contains("30 euros"), "{r}");
    e.note("p/notes/recu", "depend_de: [\"[[frais#Montant]]\"]\n", "Reçu.");
    assert!(e.lancer("p", &["verifier"]).1.contains("plusieurs passages « Montant »"));
}

#[test]
fn l_outil_dit_ou_est_ce_qu_il_ne_montre_pas() {
    let e = projet("ailleurs");
    e.ecrire("p/AGENTS.md", "# Règles\n\n`memoire chercher`. Four interdit après 22 h (règle Vésuve).\n");
    e.note("p/notes/vieux", "statut: remplace\n", "Propriétaire Zanzibar.");
    e.note("p/notes/faute", "sujet: [four]\n", "Texte.");
    assert!(e.lancer("p", &["chercher", "Vésuve"]).1.contains("Lis AGENTS.md pour Vésuve"));
    assert!(e.lancer("p", &["chercher", "Zanzibar"]).1.contains("(vieux)"));
    assert!(e.lancer("p", &["verifier"]).1.contains("sujet (1, pour sujets ?)"));
}

#[test]
fn une_preuve_peut_viser_une_fonction() {
    let e = projet("fonction");
    let code = "def total(a, b):\n    return a+b\n\ndef autre():\n    return 1\n";
    e.ecrire("p/src/prix.py", code);
    e.note("p/notes/calcul", "preuves: [\"src/prix.py#total\"]\n", "Le total additionne.");
    e.note("p/notes/suite", "depend_de: [\"[[calcul]]\"]\n", "Suite.");
    assert_eq!(session(&e, "p", "a"), "");
    assert!(e.lire("p/notes/calcul.md").contains("src/prix.py#total = "));
    // Des espaces, ou une autre fonction : rien à relire.
    e.ecrire("p/src/prix.py", &code.replace("a+b", "a  +  b").replace("return 1", "return 2"));
    assert!(!session(&e, "p", "a").contains("calcul"));
    e.commit("p");
    // Changée puis enregistrée dans Git : la note et ce qui en dépend sont à relire.
    e.ecrire("p/src/prix.py", &code.replace("a+b", "a-b"));
    e.commit("p");
    assert!(session(&e, "p", "b").contains("calcul s'appuie sur le code de src/prix.py#total"));
    let r = e.lancer("p", &["verifier"]).1;
    assert!(r.contains("calcul.md : à revérifier : le code de total a changé dans src/prix.py") && r.contains("suite.md : à revérifier après calcul"), "{r}");
    assert!(e.lancer("p", &["impact", "src/prix.py"]).1.contains("calcul (notes/calcul.md) cite"));
    e.lancer("p", &["revu", "calcul"]);
    assert!(!e.lancer("p", &["verifier"]).1.contains("à revérifier"));
    // Renommée : la preuve n'existe plus.
    e.ecrire("p/src/prix.py", &code.replace("total", "somme"));
    assert!(session(&e, "p", "c").contains("fonction introuvable : total n'est pas dans src/prix.py"));
}

#[test]
fn la_premiere_relecture_compare_la_fonction_a_git() {
    let e = projet("fonction-git");
    e.ecrire("p/src/prix.py", "def total():\n    return 1\n");
    e.note("p/notes/calcul", "preuves: [\"src/prix.py#total\"]\n", "Le total vaut un.");
    e.commit("p");
    e.ecrire("p/src/prix.py", "def total():\n    return 2\n");
    assert!(session(&e, "p", "a").contains("calcul s'appuie sur le code"));
}

#[test]
fn la_meme_version_partout() {
    let ici = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for (f, forme) in [("installer.sh", "MEMOIRE_VERSION:-{}}"), ("installer.ps1", "else { \"{}\" }"), ("README.md", "/v{}/installer.sh"),
                       ("README.md", "/v{}/installer.ps1"), ("README.fr.md", "/v{}/installer.sh"), ("README.fr.md", "/v{}/installer.ps1"), ("modele/.github/workflows/memoire.yml", "/v{}/installer.sh")] {
        let texte = std::fs::read_to_string(ici.join(f)).unwrap();
        assert!(texte.contains(&forme.replace("{}", env!("CARGO_PKG_VERSION"))), "{f}");
    }
}

/// Les exemples du README anglais et leur équivalent dans le français.
const EXEMPLES: [(&str, &str); 14] = [
    ("example-projects/mother-tree", "exemple-projets/arbre-mere"), ("example-projects", "exemple-projets"),
    ("memoire which \"delivery of a website order\"", "memoire ou \"livraison d'une commande du site\""),
    ("memoire search bag price --projects", "memoire chercher prix paquet --projets"), ("memoire projects --state", "memoire projets --etat"),
    ("memoire overview", "memoire vue"), ("memoire install my-project", "memoire installer mon-projet"), ("cd my-project", "cd mon-projet"),
    ("memoire build", "memoire construire"), ("memoire check", "memoire verifier"),
    ("memoire search", "memoire chercher"), ("memoire card", "memoire fiche"), ("memoire read", "memoire lire"), ("memoire done", "memoire fin"),
];

/// Ce qui doit être pareil dans les deux langues : la suite des titres, listes, tableaux et blocs, les commandes et les liens.
fn structure(readme: &str) -> Vec<String> {
    let mut sortie = vec![];
    let mut bloc: Option<bool> = None;
    for ligne in readme.lines() {
        if let Some(langue) = ligne.strip_prefix("```") {
            bloc = if bloc.is_some() { None } else { Some(["sh", "powershell"].contains(&langue)) };
            sortie.push(format!("bloc {langue}"));
        } else if let Some(commandes) = bloc {
            if commandes {
                sortie.push(ligne.split(" #").next().unwrap().trim_end().into());
            }
        } else {
            if let Some(debut) = ["## ", "- ", "| "].iter().find(|d| ligne.starts_with(**d)) {
                sortie.push(debut.to_string());
            }
            // Une ancre #titre change avec la langue, et une phrase traduite peut ranger ses liens autrement.
            let mut liens: Vec<String> = ligne.split("](").skip(1).filter_map(|l| l.split(')').next())
                .chain(ligne.split("href=\"").skip(1).filter_map(|l| l.split('"').next()))
                .filter(|l| !l.starts_with('#') && !l.starts_with("README"))
                .map(|l| l.replace("feedback.md", "retour.md").replace("CONTRIBUTING.fr.md", "CONTRIBUTING.md").replace("mesures/README.fr.md", "mesures/README.md").replace("deed.en", "deed.fr")).collect();
            liens.sort();
            sortie.extend(liens);
        }
    }
    sortie
}

#[test]
fn les_deux_readme_se_suivent() {
    let lire = |f: &str| std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(f)).unwrap();
    let anglais = EXEMPLES.iter().fold(lire("README.md"), |t, (en, fr)| t.replace(en, fr));
    let (anglais, francais) = (structure(&anglais), structure(&lire("README.fr.md")));
    for (i, (en, fr)) in anglais.iter().zip(&francais).enumerate() {
        assert_eq!(en, fr, "README.md et README.fr.md ne disent plus la même chose (élément {i})");
    }
    assert_eq!(anglais.len(), francais.len(), "un des deux README est plus long que l'autre");
}

/// Quarante vieilles alertes ne doivent pas cacher la panne d'aujourd'hui.
#[test]
fn ce_qui_vient_d_apparaitre_ou_de_casser_se_montre_d_abord() {
    let e = Essai::nouveau("ordre");
    e.projet("p", &[], &[]);
    (0..60).for_each(|i| e.ecrire(&format!("p/notes/a{i}.md"), &format!("---\nrevoir_le: 2026-0{}-{:02}\nresume: Note {i}.\nmaj: 2026-01-01\n---\n# Note {i}\n\nTexte {i}.\n", 1 + i / 28, 1 + i % 28)));
    e.ecrire("p/notes/z-cassee.md", "---\nresume: Cassée.\nmaj: 2026-01-01\nresume: Deux fois.\n---\n# Cassée\n\nTexte.\n");
    e.commit("p");
    e.ecrire("p/notes/z-neuve.md", "---\nrevoir_le: 2026-02-28\nresume: Neuve.\nmaj: 2026-06-01\n---\n# Neuve\n\nTexte.\n");
    let r = e.lancer("p", &["verifier"]).1;
    let place = |t: &str| r.find(t).unwrap_or_else(|| panic!("{t}\n{r}"));
    assert!(place("z-neuve.md") < place("z-cassee.md") && place("z-cassee.md") < place("notes/a"), "{r}");
    assert!(r.contains("autres : ajoute --max"), "{r}");
}

/// Toucher une note déjà trop longue ne fait pas passer cette vieille alerte devant les autres.
#[test]
fn une_ancienne_alerte_ne_passe_pas_pour_nouvelle() {
    let e = Essai::nouveau("ancienne-alerte");
    e.projet("p", &[], &[]);
    let long = "Un mot de plus. ".repeat(900);
    for n in ["a", "b", "c", "d", "e"] {
        e.note(&format!("p/notes/{n}"), "", &long);
    }
    e.commit("p");
    let alerte = || e.lancer("p", &["verifier"]).1.lines().find(|l| l.contains("à découper")).unwrap().to_string();
    let avant = alerte();
    assert!(avant.contains("(notes/a.md, notes/b.md, notes/c.md, …)"), "{avant}");
    e.ecrire("p/notes/e.md", &(e.lire("p/notes/e.md") + "\nEncore un.\n"));
    assert_eq!(alerte(), avant);
    e.note("p/notes/f", "", &long);
    assert!(alerte().contains("(notes/f.md, "), "{}", alerte());
}
