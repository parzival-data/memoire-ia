//! Là où l'outil disait « rien à signaler » alors qu'il ne savait pas, ou perdait une information.

mod outils;
use outils::Essai;

/// Un projet `a` et une couche `m`, dont une note s'appuie sur une note de `a`.
fn relies(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("a", &[], &[]);
    e.projet("b", &[], &[]);
    e.projet("m", &[], &["a", "b"]);
    e.ecrire("a/prix.csv", "bois,12\nfer,7\n");
    e.note("a/notes/bois", "resume: Le bois coûte 12 euros.\nsujets: [prix]\npreuves: [\"prix.csv :: bois,12\"]\n", "Bois.");
    e.note("b/notes/tarif", "resume: Le tarif de b.\nsujets: [prix]\n", "Tarif.");
    e.note("m/notes/devis", "resume: Un devis.\ndepend_de: [\"[[a:bois]]\", \"[[b:tarif]]\"]\n", "Devis.");
    dit(&e, "m", &["revu", "devis"]);
    e
}

fn dit(e: &Essai, ou: &str, mots: &[&str]) -> String {
    e.lancer(ou, mots).1
}

fn deplacer(e: &Essai, de: &str, vers: &str) {
    std::fs::rename(e.chemin(de), e.chemin(vers)).unwrap();
}

#[test]
fn un_nombre_plus_long_ne_prouve_rien() {
    let e = relies("nombre-entier");
    let perimee = |texte: &str| {
        e.ecrire("a/prix.csv", texte);
        let (ici, ailleurs) = (dit(&e, "a", &["verifier"]).contains("preuve périmée"), dit(&e, "m", &["fiche", "devis"]).contains("dont la preuve a changé"));
        assert_eq!(ici, ailleurs, "les deux projets disent la même chose : {texte}");
        ici
    };
    for faux in ["bois,120\n", "bois,12.5\n", "bois,1\n"] {
        assert!(perimee(faux), "{faux}");
    }
    for juste in ["bois,12\n", "bois, 12\n7,fer\n", "bois,12,stock\n", "bois,12,30\n", "bois,12.\n", "bois,120\nbois,12\n"] {
        assert!(!perimee(juste), "{juste}");
    }
}

#[test]
fn une_virgule_reste_dans_le_passage() {
    let e = relies("virgule");
    e.ecrire("a/src/prix.py", "def total():\n    return 1\n");
    let ecrites = |titre: &str, preuves: &str| {
        let (code, texte) = e.lancer("a", &["nouveau", "note", titre, "--resume", "x", "--preuves", preuves]);
        assert_eq!(code, 0, "{texte}");
        e.lire(&format!("a/notes/{titre}.md")).lines().find(|l| l.starts_with("preuves")).unwrap().to_string()
    };
    assert_eq!(ecrites("bois-brut", "prix.csv :: bois,12"), "preuves: [\"prix.csv :: bois,12\"]");
    assert_eq!(ecrites("fer-forge", "prix.csv :: bois,12, prix.csv :: fer,7"), "preuves: [\"prix.csv :: bois,12\", \"prix.csv :: fer,7\"]");
    let l = ecrites("total-du-devis", "prix.csv :: bois,12,src/prix.py#total, prix.csv");
    assert!(l.contains("\"prix.csv :: bois,12\"") && l.contains("src/prix.py#total") && l.matches("prix.csv").count() == 2, "{l}");
}

#[test]
fn une_source_illisible_se_dit() {
    let e = relies("illisible");
    assert!(!dit(&e, "m", &["fiche", "devis"]).contains('⚠'));
    deplacer(&e, "a/prix.csv", "a/autre.csv");
    let texte = dit(&e, "m", &["fiche", "devis"]);
    assert!(texte.contains("dont la preuve a changé : prix.csv, introuvable"), "{texte}");
    deplacer(&e, "b", "ailleurs");
    let texte = dit(&e, "m", &["fiche", "devis"]);
    assert!(texte.contains("s'appuie sur b:tarif, illisible d'ici"), "{texte}");
}

#[test]
fn une_relecture_partielle_garde_ce_qu_elle_savait() {
    let e = relies("partielle");
    let avant = e.lire("m/notes/devis.md");
    deplacer(&e, "b", "ailleurs");
    let texte = dit(&e, "m", &["revu", "devis"]);
    assert!(texte.contains("relue en partie") && texte.contains("b:tarif"), "{texte}");
    assert_eq!(e.lire("m/notes/devis.md"), avant);
    deplacer(&e, "ailleurs", "b");
    e.note("b/notes/tarif", "resume: Le tarif de b.\nsujets: [prix]\n", "Tarif doublé.");
    let texte = dit(&e, "m", &["fiche", "devis"]);
    assert!(texte.contains("à revérifier : b:tarif a changé"), "{texte}");
    // Jamais lue d'ici : rien ne permettrait de voir un changement, donc la date ne bouge pas.
    e.note("m/notes/essai", "resume: Un essai.\ndepend_de: [\"[[b:tarif]]\"]\n", "Essai.");
    deplacer(&e, "b", "ailleurs");
    let texte = dit(&e, "m", &["revu", "essai"]);
    assert!(texte.contains("date de relecture ne change pas"), "{texte}");
    assert!(!e.lire("m/notes/essai.md").contains("verifie"));
}

#[test]
fn deux_notes_du_meme_nom_ailleurs_ne_se_devinent_pas() {
    let e = relies("ambigue");
    e.note("a/un/protocole", "resume: Un.\n", "Un.");
    e.note("a/deux/protocole", "resume: Deux.\n", "Deux.");
    e.note("m/notes/essai", "resume: Un essai.\ndepend_de: [\"[[a:protocole]]\"]\n", "Essai.");
    let (code, texte) = e.lancer("m", &["verifier"]);
    assert!(code == 0 && texte.contains("plusieurs notes de a portent ce nom"), "{texte}");
    dit(&e, "m", &["revu", "essai"]);
    assert!(!e.lire("m/notes/essai.md").contains("relu_avec"));
    e.note("m/notes/essai", "resume: Un essai.\ndepend_de: [\"[[a:deux/protocole]]\"]\n", "Essai.");
    assert!(!dit(&e, "m", &["verifier"]).contains("plusieurs notes"));
}

#[test]
fn une_proposition_se_voit_aussi_ailleurs() {
    let e = relies("proposition");
    e.note("a/decisions/livraison", "type: decision\nstatut: propose\nresume: La livraison est offerte.\nsujets: [prix]\n", "Offerte.");
    e.note("a/notes/remise", "resume: La remise de fin de saison.\nsujets: [prix]\ndoute: oui\n", "Dix pour cent.");
    dit(&e, "m", &["construire"]);
    let page = e.lire("m/index/communs/prix.md");
    assert!(page.contains("a:livraison · *proposé* : ") || page.contains("a:livraison · *propose* : "), "{page}");
    assert!(page.contains("a:remise · ⚠ à vérifier : "), "{page}");
    let texte = dit(&e, "m", &["chercher", "livraison", "offerte"]);
    assert!(texte.contains("⚠ proposition, pas une décision"), "{texte}");
    // La page suit l'autre projet : si celui-ci change, elle est en retard.
    assert!(!dit(&e, "m", &["verifier"]).contains("en retard"));
    e.note("a/notes/remise", "resume: La remise est supprimée.\nsujets: [prix]\n", "Zéro.");
    let texte = dit(&e, "m", &["verifier"]);
    assert!(texte.contains("en retard"), "{texte}");
}

#[test]
fn une_note_relue_sans_date_ne_se_redemande_pas() {
    let e = Essai::nouveau("sans-date");
    e.projet("p", &[], &[]);
    e.note("p/notes/un", "resume: Un.\n", "Un.");
    e.ecrire("p/notes/deux.md", "---\nresume: Deux.\n---\n# Deux\n\nDeux.\n");
    assert!(dit(&e, "p", &["a-revoir"]).contains("sans date"));
    dit(&e, "p", &["revu", "deux"]);
    let texte = dit(&e, "p", &["a-revoir"]);
    assert!(!texte.contains("sans date"), "{texte}");
}

#[test]
fn la_fin_dit_qu_une_memoire_ne_s_ouvre_pas() {
    let e = Essai::nouveau("illisible-fin");
    e.projet("p", &[], &[]);
    e.commit("p");
    assert_eq!(e.fin("p"), "");
    let bon = e.lire("p/memoire.toml");
    e.ecrire("p/memoire.toml", &format!("{bon}\n[[[\n"));
    let texte = e.fin("p");
    assert!(texte.contains("block") && texte.contains("aucun contrôle n'a eu lieu"), "{texte}");
}

#[test]
fn un_seul_validateur_sans_crochets_compte() {
    let e = Essai::nouveau("validateur-seul");
    e.projet("p", &[], &[]);
    let base = e.lire("p/memoire.toml");
    e.ecrire("p/memoire.toml", &format!("{base}\n[verification]\nvalidateurs = \"ana\"\n"));
    e.note("p/decisions/choix", "type: decision\nstatut: propose\nresume: Un choix.\n", "Choix.");
    let (code, texte) = e.lancer("p", &["valider", "choix", "--par", "zoe"]);
    assert!(code != 0 && texte.contains("validateurs"), "{texte}");
    assert_eq!(e.lancer("p", &["valider", "choix", "--par", "ana"]).0, 0);
}

#[test]
fn un_brouillon_ignore_par_git_ne_se_publie_pas() {
    let e = relies("brouillon");
    e.ecrire("a/.gitignore", "brouillons/\n");
    e.note("a/brouillons/marge", "resume: La marge secrète est de 40.\nsujets: [prix]\n", "Secret.");
    e.note("a/notes/ouverte", "resume: Une note pas encore enregistrée.\nsujets: [prix]\n", "Ouverte.");
    let pages = |ou: &str| {
        dit(&e, ou, &["construire"]);
        let mut texte = String::new();
        let mut dossiers = vec![e.chemin(&format!("{ou}/index"))];
        while let Some(d) = dossiers.pop() {
            for f in std::fs::read_dir(d).unwrap().map(|f| f.unwrap().path()) {
                if f.is_dir() { dossiers.push(f) } else { texte += &std::fs::read_to_string(f).unwrap() }
            }
        }
        texte
    };
    e.commit("a");
    for ou in ["a", "m"] {
        let texte = pages(ou);
        assert!(!texte.contains("secrète") && texte.contains("pas encore enregistrée"), "{ou}");
        assert!(!dit(&e, ou, &["verifier"]).contains("en retard"));
    }
    assert!(dit(&e, "a", &["chercher", "marge", "secrète"]).contains("secrète"), "la recherche locale la trouve toujours");
    // Un index que Git ignore aussi reste sur la machine : il peut tout contenir.
    e.ecrire("a/.gitignore", "brouillons/\nindex/\n");
    assert!(pages("a").contains("secrète"));
}

#[test]
fn un_lien_markdown_vers_un_titre_disparu_se_voit() {
    let e = Essai::nouveau("ancres");
    e.projet("p", &[], &[]);
    e.note("p/notes/tarifs", "resume: Les tarifs.\n", "## L'été, à 12 € (TTC)\n\nCher.\n\n## Hiver\n\nMoins.\n\n## Hiver\n\nEncore.");
    let bons = "[a](tarifs.md#lété-à-12--ttc) [b](tarifs.md#hiver-1) [c](tarifs.md#l%C3%A9t%C3%A9-%C3%A0-12--ttc) [d](tarifs.md#L3) [e](tarifs.md) [f](tarifs.md#tarifs)";
    e.note("p/notes/devis", "resume: Un devis.\n", bons);
    let texte = dit(&e, "p", &["verifier"]);
    assert!(!texte.contains("titre"), "{texte}");
    e.note("p/notes/devis", "resume: Un devis.\n", &format!("{bons} [g](tarifs.md#automne)"));
    let (code, texte) = e.lancer("p", &["verifier"]);
    assert!(code == 0 && texte.contains("tarifs.md#automne : ce titre n'est pas dans notes/tarifs.md"), "{texte}");
}

#[test]
fn la_fiche_dit_ce_qui_n_est_plus_en_vigueur() {
    let e = Essai::nouveau("cite-remplacee");
    e.projet("p", &[], &[]);
    e.note("p/decisions/un", "type: decision\nstatut: remplace\nresume: Un.\n", "Un.");
    e.note("p/decisions/deux", "type: decision\nstatut: propose\nresume: Deux.\nremplace: [\"[[un]]\"]\n", "Deux.");
    e.note("p/notes/guide", "resume: Un guide.\n", "On suit [[un]].");
    let texte = dit(&e, "p", &["fiche", "guide"]);
    assert!(texte.contains("⚠ cite ce qui n'est plus en vigueur : un (remplacée par deux)"), "{texte}");
    assert!(!dit(&e, "p", &["fiche", "deux"]).contains("plus en vigueur"), "celle qui remplace la cite forcément");
}
