//! Changements détectés par le contenu, validation humaine, identifiants et fichiers cités.

mod outils;
use outils::Essai;

const ETUDE: &str = "---\nresume: Les prix.\nmaj: 2026-06-15\n---\n# Étude\n\nPrix : 10.\n";
const FACTURE: &str = "---\nresume: Une facture.\nmaj: 2026-06-15\ndepend_de: [\"[[etude]]\"]\n---\n# Facture\n\nOn facture 10.\n";

fn projet(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("p", &[], &[]);
    e.ecrire("p/notes/etude.md", ETUDE);
    e.ecrire("p/notes/facture.md", FACTURE);
    e.ecrire("p/notes/budget.md", &FACTURE.replace("acture", "udget").replace("[[etude]]", "[[facture]]").replace("Fudget", "Budget"));
    e.commit("p");
    e
}

fn verifier(e: &Essai) -> String {
    e.lancer("p", &["verifier"]).1
}

#[test]
fn un_changement_le_meme_jour_se_voit() {
    let e = projet("jour");
    assert_eq!(e.fin("p"), "");
    assert!(e.lire("p/notes/facture.md").contains("relu_avec: [\"etude = "));
    e.commit("p");
    // Même date, ou date oubliée : c'est le même cas pour l'outil.
    e.ecrire("p/notes/etude.md", &ETUDE.replace("10", "20"));
    let dit = e.fin("p");
    assert!(dit.contains("- facture dépend de etude") && !dit.contains("budget"), "{dit}");
    assert_eq!(e.fin("p"), "", "un rappel ne se répète pas");
    let texte = verifier(&e);
    assert!(texte.contains("facture.md : à revérifier : etude a changé depuis sa dernière relecture"), "{texte}");
    assert!(texte.contains("budget.md : à revérifier après facture"), "{texte}");
    e.lancer("p", &["revu", "facture"]);
    assert!(!verifier(&e).contains("à revérifier"), "{}", verifier(&e));
    // Une date ou un retour à la ligne ne change rien au contenu.
    e.ecrire("p/notes/etude.md", &ETUDE.replace("10", "20").replace("06-15", "06-16").replace("Prix :", "Prix\n:"));
    assert!(!verifier(&e).contains("à revérifier"), "{}", verifier(&e));
}

#[test]
fn la_premiere_fois_compare_a_git() {
    let e = projet("premiere");
    e.ecrire("p/notes/etude.md", &ETUDE.replace("10", "20"));
    assert!(e.fin("p").contains("- facture dépend de etude"));
    assert!(verifier(&e).contains("facture.md : à revérifier"));
}

#[test]
fn un_changement_deja_enregistre_dans_git_se_voit() {
    let e = projet("commit");
    e.fin("p");
    e.commit("p");
    e.ecrire("p/notes/etude.md", &ETUDE.replace("10", "20"));
    e.commit("p");
    assert!(e.fin("p").contains("- facture dépend de etude"));
}

#[test]
fn une_liste_reecrite_par_obsidian_reste_lisible() {
    let e = projet("obsidian");
    e.lancer("p", &["revu", "facture"]);
    let texte = e.lire("p/notes/facture.md");
    let valeur = texte.split("relu_avec: [\"").nth(1).unwrap().split('"').next().unwrap().to_string();
    e.ecrire("p/notes/facture.md", &texte.replace(&format!("[\"{valeur}\"]"), &format!("\n  - {valeur}")));
    e.ecrire("p/notes/etude.md", &ETUDE.replace("10", "20"));
    assert!(verifier(&e).contains("facture.md : à revérifier"));
    e.lancer("p", &["revu", "facture"]);
    assert!(!verifier(&e).contains("à revérifier"));
    assert_eq!(e.lire("p/notes/facture.md").matches("etude = ").count(), 1);
}

#[test]
fn des_dependances_tres_croisees_restent_rapides() {
    let e = Essai::nouveau("croisees");
    e.projet("p", &[], &[]);
    for etage in 0..40 {
        for i in 0..3 {
            let amont: Vec<String> = (0..3).filter(|_| etage > 0).map(|k| format!("n{}-{k}", etage - 1)).collect();
            e.note(&format!("p/notes/n{etage}-{i}"), &format!("depend_de: [{}]\n", amont.join(", ")), "x");
        }
    }
    let debut = std::time::Instant::now();
    verifier(&e);
    assert!(debut.elapsed().as_secs() < 5);
}

#[test]
fn une_decision_validee_ne_change_pas_en_silence() {
    let e = projet("valider");
    let choix = "---\ntype: decision\nstatut: propose\nresume: Dix euros.\nmaj: 2026-06-15\n---\n# Prix\n\nDix.\n";
    e.ecrire("p/decisions/prix.md", choix);
    e.fin("p");
    e.commit("p");
    assert_eq!(e.lancer("p", &["valider", "prix", "--par", "ana"]).0, 0);
    let dit = e.fin("p");
    assert!(dit.contains("vient d'être validé") && dit.contains("- prix, par ana"), "{dit}");
    assert_eq!(e.fin("p"), "");
    assert!(verifier(&e).contains("0 erreur(s)"));
    e.commit("p");
    e.fin("p");
    let valide = e.lire("p/decisions/prix.md");
    // Une contradiction peut s'ajouter, le texte non.
    e.ecrire("p/decisions/prix.md", &valide.replace("maj:", "contredit: [etude]\nmaj:"));
    assert_eq!(e.fin("p"), "");
    e.ecrire("p/decisions/prix.md", &valide.replace("\nDix.", "\nVingt."));
    assert!(e.fin("p").contains("modifiée après sa validation"));
    assert!(verifier(&e).contains("modifiée après sa validation"));
    assert!(e.lancer("p", &["lire", "prix"]).1.starts_with("⚠ modifiée après"));
}

#[test]
fn ecrire_valide_a_la_main_est_une_erreur() {
    let e = projet("main");
    e.fin("p");
    e.commit("p");
    e.ecrire("p/decisions/prix.md", "---\ntype: decision\nstatut: valide\nvalide_par: ana\nresume: Dix.\nmaj: 2026-06-15\n---\n# Prix\n\nDix.\n");
    assert!(e.fin("p").contains("sans passer par « memoire valider »"));
    let (code, texte) = e.lancer("p", &["verifier", "--depuis", "HEAD"]);
    assert!(code == 1 && texte.contains("sans passer par « memoire valider »"), "{texte}");
}

#[test]
fn une_validation_mal_ecrite_ne_desactive_rien() {
    let e = projet("config");
    e.ecrire("p/memoire.toml", "[types.decision]\nvalidation = \"humian\"\n");
    let (code, texte) = e.lancer("p", &["verifier"]);
    assert!(code == 2 && texte.contains("humian"), "{texte}");
}

#[test]
fn un_identifiant_se_cherche_en_entier() {
    let e = projet("identifiant");
    e.note("p/notes/registre", "", &format!("| N° | Choix |\n|---|---|\n| D-011 | Un. |\n| D-012 ✅ | Deux. |\n\n{}", "Du texte. ".repeat(400)));
    e.note("p/notes/bilan", "", "On a parlé de D-012 et de la 012e adhésion.");
    e.note("p/notes/commandes", "", "Commande 012, commande 012, ID-012, D-0123.");
    let texte = e.lancer("p", &["chercher", "D-012"]).1;
    assert!(texte.starts_with("registre notes/registre.md:10") && texte.contains("bilan") && !texte.contains("commandes"), "{texte}");
    // Inconnu en entier : on revient aux mots.
    assert!(e.lancer("p", &["chercher", "X-012"]).1.contains("commandes"));
}

#[test]
fn un_fichier_de_code_mene_a_ses_notes() {
    let e = projet("code");
    e.ecrire("p/src/prix.py", "PRIX = 10\n");
    e.ecrire("p/notes/etude.md", &ETUDE.replace("maj:", "preuves: [\"src/prix.py :: PRIX = 10\"]\nmaj:"));
    e.fin("p");
    e.commit("p");
    let complet = e.chemin("p/src/prix.py").to_string_lossy().into_owned();
    for chemin in ["src/prix.py", "./src/prix.py", "src\\prix.py", &complet] {
        let texte = e.lancer("p", &["impact", chemin]).1;
        assert!(texte.starts_with("etude (notes/etude.md) cite src/prix.py") && texte.contains("facture") && texte.contains("budget"), "{texte}");
    }
    assert!(e.lancer("p", &["impact", "ETAT.md"]).1.contains("Aucune note ne cite ETAT.md"));
    e.ecrire("p/src/prix.py", "PRIX = 20\n");
    assert!(e.fin("p").contains("etude.md : preuve périmée"));
}

#[test]
fn une_note_sans_date_peut_changer() {
    let e = Essai::nouveau("sans-date");
    e.projet("p", &[], &[]);
    e.ecrire("p/notes/plan.md", "# Plan\n\nUn étang.\n");
    e.ecrire("p/notes/abri.md", "---\nmaj: 2026-01-05\n---\n# Abri\n\nEn bois.\n");
    e.commit("p");
    e.ecrire("p/notes/plan.md", "# Plan\n\nDeux étangs.\n");
    let (code, dit) = e.lancer("p", &["verifier", "--depuis", "HEAD"]);
    assert!(code == 0 && !dit.contains("champ maj"), "{dit}");
    // Une date écrite, elle, se tient à jour.
    e.ecrire("p/notes/abri.md", &e.lire("p/notes/abri.md").replace("bois", "pierre"));
    let (code, dit) = e.lancer("p", &["verifier", "--depuis", "HEAD"]);
    assert!(code == 1 && dit.contains("abri.md : modifiée sans changer le champ maj") && !dit.contains("plan.md : modifiée"), "{dit}");
}

/// L'ancienne règle reste en vigueur, mais celui qui la lit doit savoir qu'une autre attend.
#[test]
fn un_remplacement_propose_se_voit_sur_l_ancienne() {
    let e = Essai::nouveau("remplacement-propose");
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"p\"\n[statuts]\nadopte = \"valide\"\n");
    e.ecrire("p/decisions/prix.md", "---\ntype: decision\nstatut: adopte\nresume: Dix euros.\n---\n# Prix du pain\n\nDix.\n");
    e.ecrire("p/decisions/prix-2.md", "---\ntype: decision\nstatut: propose\nresume: Douze euros.\nremplace: [\"[[prix]]\"]\n---\n# Nouveau tarif\n\nDouze.\n");
    for args in [&["chercher", "prix du pain"][..], &["fiche", "prix"]] {
        let (_, r) = e.lancer("p", args);
        assert!(r.contains("remplacement proposé par prix-2, pas encore validé"), "{r}");
    }
    // Ce qui s'appuyait sur l'ancienne remonte aussi, une seule fois dans le contrôle de fin.
    e.ecrire("p/notes/recette.md", "---\nresume: Recette.\ndepend_de: [\"[[prix]]\"]\n---\n# Recette\n\nCent pains à dix euros.\n");
    let (_, r) = e.lancer("p", &["fiche", "recette"]);
    assert!(r.contains("s'appuie sur prix, que prix-2 propose de remplacer"), "{r}");
    let (_, r) = e.lancer("p", &["fin"]);
    assert!(r.contains("- recette s'appuie sur prix, que prix-2 propose"), "{r}");
    let (_, r) = e.lancer("p", &["fin"]);
    assert!(!r.contains("prix-2 propose"), "{r}");
    e.ecrire("p/notes/recette.md", "# Recette\n");
    // Une décision d'avant la mémoire n'est pas une faute, mais elle se compte.
    let (code, r) = e.lancer("p", &["verifier"]);
    assert!(code == 0 && r.contains("1 note(s) avec un statut d'avant cette mémoire") && r.contains(": prix."), "{r}");
    e.ecrire("p/decisions/triche.md", "---\ntype: decision\nstatut: valide\nresume: Vingt.\n---\n# Triche\n");
    let (code, r) = e.lancer("p", &["verifier"]);
    assert!(code != 0 && r.contains("marquée valide sans valide_par"), "{r}");
}

#[test]
fn l_aide_d_une_commande_et_un_champ_de_code() {
    let e = Essai::nouveau("aide-et-code");
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"p\"\n");
    e.ecrire("p/src/prix.ts", "export const TAUX = {\n  pain: 1,\n}\nexport interface Lot { a: 1 }\n");
    e.ecrire("p/notes/a.md", "---\ncode: [\"src/prix.ts#TAUX\"]\n---\n# A\n\nLe taux.\n");
    e.ecrire("p/notes/b.md", "---\ncode: [\"src/prix.ts#Lot\"]\n---\n# B\n\nLe lot.\n");
    let (code, r) = e.lancer("p", &["nouveau", "--help"]);
    assert!(code == 0 && r.starts_with("memoire nouveau <type> <titre>") && r.contains("decision") && !r.contains("chercher"), "{r}");
    let (code, r) = e.lancer("p", &["new", "--help"]);
    assert!(code == 0 && r.contains("nouveau") | r.contains("new <type>"), "{r}");
    let (_, r) = e.lancer("p", &["examiner"]);
    assert!(r.contains("code = \"preuves\""), "{r}");
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"p\"\n[champs]\ncode = \"preuves\"\n");
    let (code, r) = e.lancer("p", &["verifier"]);
    assert!(code == 0 && !r.contains("preuve"), "{r}");
}
