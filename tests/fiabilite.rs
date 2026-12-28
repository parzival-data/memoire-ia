//! Ce que des essais sur de vrais projets ont montré : écritures simultanées, oublis en fin de réponse, projets déjà commencés.

mod outils;
use outils::{Essai, programme};

fn projet(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("p", &[], &[]);
    e.note("p/notes/sol", "", "Argile.");
    e.note("p/notes/semis", "depend_de: [\"[[sol]]\"]\n", "Carottes.");
    e.commit("p");
    e
}

#[test]
fn deux_ecritures_simultanees_ne_perdent_rien() {
    let e = projet("ecritures");
    for _ in 0..15 {
        let lances: Vec<_> = (0..6).map(|_| programme().arg("--racine").arg(e.chemin("p")).args(["revu", "semis"])
            .stdout(std::process::Stdio::null()).spawn().unwrap()).collect();
        for mut p in lances {
            assert!(p.wait().unwrap().success());
        }
        let texte = e.lire("p/notes/semis.md");
        assert!(texte.contains("Carottes.") && texte.contains("resume: ") && texte.matches("verifie:").count() == 1, "{texte}");
    }
    assert_eq!(std::fs::read_dir(e.chemin("p/notes")).unwrap().count(), 2, "aucun fichier provisoire ne reste");
}

#[test]
fn une_note_supprimee_se_voit() {
    let e = projet("suppression");
    assert_eq!(e.fin("p"), "");
    e.commit("p");
    std::fs::remove_file(e.chemin("p/notes/sol.md")).unwrap();
    let dit = e.fin("p");
    assert!(dit.contains("notes/semis.md cite « sol », supprimée ou renommée") && !dit.contains("pas la mémoire"), "{dit}");
}

#[test]
fn la_date_oubliee_est_tenue() {
    let e = projet("date");
    assert_eq!(e.fin("p"), "");
    e.commit("p");
    e.ecrire("p/notes/semis.md", &e.lire("p/notes/semis.md").replace("Carottes", "Navets"));
    assert_eq!(e.fin("p"), "");
    assert!(e.lire("p/notes/semis.md").contains("maj: 2026-06-15"));
    assert!(e.lire("p/notes/sol.md").contains("maj: 2026-06-01"));
}

#[test]
fn sans_git_le_controle_reste_actif() {
    let e = Essai::nouveau("sans-git");
    e.projet("p", &[], &[]);
    e.note("p/notes/sol", "", "Argile.");
    e.note("p/notes/semis", "depend_de: [\"[[sol]]\"]\n", "Carottes.");
    assert_eq!(e.fin("p"), "");
    e.note("p/notes/sol", "", "Sable. [[absente]]");
    let dit = e.fin("p");
    assert!(dit.contains("lien cassé [[absente]]") && dit.contains("semis dépend de sol"), "{dit}");
    assert_eq!(e.fin("p"), "", "une seule fois par conversation");
}

#[test]
fn un_resume_se_relit_a_l_identique() {
    let e = projet("resume");
    for (i, r) in ["Voir la facture #12", "Prix : 12 euros # hors taxe", "[à trier] « oui »", "\"cité\" et \\lambda \\\\ fin", "- tiret", "l'été"].iter().enumerate() {
        let titre = format!("Essai{i}");
        assert_eq!(e.lancer("p", &["nouveau", "note", &titre, "--resume", r]).0, 0);
        let fiche: serde_json::Value = serde_json::from_str(&e.lancer("p", &["fiche", &titre.to_lowercase(), "--json"]).1).unwrap();
        assert_eq!(fiche["resume"], *r);
    }
    e.lancer("p", &["nouveau", "decision", "Achat", "--resume", "Achat.\nstatut: valide"]);
    assert!(e.lancer("p", &["fiche", "2026-06-15-achat"]).1.contains("propose"));
}

#[test]
fn valider_controle_avant_d_ecrire_et_ne_fait_pas_douter() {
    let e = projet("validateur");
    e.ecrire("p/memoire.toml", "[verification]\nvalidateurs = [\"ana\"]\n");
    e.note("p/decisions/serre", "type: decision\nstatut: propose\n", "Oui.");
    e.note("p/notes/plan", "depend_de: [\"[[serre]]\"]\n", "Ici.");
    let avant = e.lire("p/decisions/serre.md");
    assert_eq!(e.lancer("p", &["valider", "serre", "--par", "robot"]).0, 2);
    assert_eq!(e.lire("p/decisions/serre.md"), avant);
    assert_eq!(e.lancer("p", &["valider", "serre", "--par", "ana"]).0, 0);
    assert!(!e.lancer("p", &["fiche", "plan"]).1.contains('⚠'));
}

#[test]
fn la_bonne_ligne_est_montree_et_se_lit_seule() {
    let e = projet("lignes");
    let lignes: String = (0..900).map(|i| format!("| {i} | vente ordinaire au comptoir | caisse |\n")).collect();
    e.note("p/notes/ventes", "", &format!("## Tableau\n\n| N | Quoi | Correction |\n|---|---|---|\n{lignes}| 900 | tandem violet | caisse |\n\n## Prix de vente\n\nA\n\n## Prix\n\nB"));
    let dit = e.lancer("p", &["chercher", "tandem", "correction"]).1;
    assert!(dit.contains("notes/ventes.md:911") && dit.contains("tandem violet"), "{dit}");
    let lu = e.lancer("p", &["lire", "ventes:911"]).1;
    assert!(lu.contains("| N | Quoi | Correction |") && lu.contains("tandem violet") && lu.len() < 400, "{lu}");
    assert!(e.lancer("p", &["lire", "ventes#Tableau"]).1.contains("ventes:<ligne>"));
    assert!(e.lancer("p", &["lire", "ventes#Prix"]).1.contains("## Prix\n\nB"));
}

#[test]
fn deux_passages_contraires_se_voient() {
    let e = projet("contraires");
    e.note("p/notes/bord", "", "- La serre est démontée.\n- Depuis mardi, la serre est remontée.");
    let dit = e.lancer("p", &["chercher", "serre"]).1;
    assert!(dit.contains("aussi ligne 8"), "{dit}");
    e.note("p/notes/matin", "contredit: [\"[[sol]]\"]\n", "Sable.");
    assert!(e.lancer("p", &["fiche", "sol"]).1.contains("⚠ contradiction ouverte avec matin"));
}

#[test]
fn une_installation_incomplete_se_voit() {
    let e = Essai::nouveau("incomplete");
    e.ecrire("p/AGENTS.md", "# Mes règles\n");
    e.ecrire("p/.claude/settings.json", "{}\n");
    let dit = e.lancer("p", &["installer", e.chemin("p").to_str().unwrap()]).1;
    assert!(dit.contains("--- à ajouter dans AGENTS.md ---") && dit.contains("--- à ajouter dans .claude/settings.json ---"), "{dit}");
    let dit = e.lancer("p", &["verifier"]).1;
    assert!(dit.contains("contrôle de fin de réponse n'est pas branché") && dit.contains("les règles de la mémoire n'y sont pas"), "{dit}");
}

#[test]
fn un_index_en_retard_se_voit() {
    let e = projet("retard");
    let dit = |e: &Essai| e.lancer("p", &["verifier"]).1.contains("en retard");
    assert!(!dit(&e));
    e.lancer("p", &["construire"]);
    assert!(!dit(&e));
    e.note("p/notes/tard", "", "Tard.");
    assert!(dit(&e));
}

#[test]
fn les_liens_hors_memoire_ne_sont_pas_casses() {
    let e = projet("hors");
    e.ecrire("p/memoire.toml", "[dossiers]\nignores = [\"index\", \"archives\"]\njournal = [\"docs/journal\"]\n");
    e.ecrire("p/archives/vieux.md", "# Vieux\n");
    e.ecrire("p/web/node_modules/lib/guide.md", "# Limaces\n");
    e.note("p/docs/journal/jour", "", "Limaces.");
    e.note("p/notes/liens", "", "[[vieux]], [[AGENTS]], et $[[1,m]]$ dans `src/tarif_atelier.py`.");
    let dit = e.lancer("p", &["verifier"]).1;
    assert!(dit.contains("0 erreur(s)"), "{dit}");
    assert!(e.lancer("p", &["chercher", "limaces"]).1.contains("Ajoute --tout"));
    e.ecrire("p/src/tarif_atelier.py", "x\n");
    assert!(e.lancer("p", &["impact", "src/tarif_atelier.py"]).1.contains("liens (notes/liens.md) mentionne"));
}

/// Une note écrite à la main reçoit sa date. Un lot importé, un fichier déplacé ou un texte sans `type` n'est pas d'aujourd'hui.
#[test]
fn seule_une_note_neuve_recoit_sa_date() {
    let e = projet("date-neuve");
    e.commit("p");
    e.fin("p");
    let neuve = "---\ntype: note\nresume: \"Arroser le soir.\"\n---\n# Arrosage\n\nArroser le soir.\n";
    let datee = |f: &str| e.lire(f).contains("maj: 2026-06-15");
    e.ecrire("p/notes/arrosage.md", neuve);
    e.ecrire("p/notes/brut.md", "# Brut\n\nUn texte sans en-tête.\n");
    e.fin("p");
    assert!(datee("p/notes/arrosage.md") && !datee("p/notes/brut.md"));

    let e = projet("date-deplacee");
    e.ecrire("p/notes/arrosage.md", neuve);
    e.commit("p");
    e.fin("p");
    let texte = e.lire("p/notes/arrosage.md").lines().filter(|l| !l.starts_with("maj:")).map(|l| format!("{l}\n")).collect::<String>();
    e.ecrire("p/notes/arrosage.md", &texte);
    e.commit("p");
    e.ecrire("p/archives/arrosage.md", &texte);
    std::fs::remove_file(e.chemin("p/notes/arrosage.md")).unwrap();
    e.fin("p");
    assert!(!e.lire("p/archives/arrosage.md").contains("maj:"));

    let e = projet("date-lot");
    e.commit("p");
    e.fin("p");
    (0..35).for_each(|i| e.ecrire(&format!("p/notes/lot-{i}.md"), neuve));
    e.fin("p");
    assert!((0..35).all(|i| !e.lire(&format!("p/notes/lot-{i}.md")).contains("maj:")));
}
