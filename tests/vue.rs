//! La vue d'ensemble : elle couvre chaque sujet, sans grandir avec le nombre de notes.

mod outils;
use outils::Essai;

fn note(genre: &str, statut: &str, sujet: &str, resume: &str) -> String {
    format!("---\ntype: {genre}\nresume: \"{resume}\"\nstatut: {statut}\nsujets: [{sujet}]\n---\n# {resume}\n")
}

fn projet(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"jardin\"\n");
    e.ecrire("p/ETAT.md", "# État\n\n## But\n\nCultiver un jardin partagé.\n\n## En cours\n\n- Semer.\n");
    e.ecrire("p/decisions/puits.md", &note("decision", "valide", "eau", "On arrose avec le puits"));
    e.ecrire("p/decisions/tuyau.md", &note("decision", "refuse", "eau", "Un tuyau enterré coûte trop cher"));
    e.ecrire("p/decisions/ancien.md", &note("decision", "remplace", "eau", "On arrose au robinet"));
    e.ecrire("p/questions/citerne.md", &note("question", "ouvert", "eau", "Faut-il une citerne"));
    e.ecrire("p/questions/close.md", &note("question", "clos", "eau", "Le puits est-il potable"));
    e.ecrire("p/regles/outils.md", &note("regle", "propose", "outils", "Ranger les outils le soir"));
    e
}

#[test]
fn chaque_sujet_avec_ses_decisions_et_ce_qui_est_tu() {
    let e = projet("vue-sujets");
    let (code, vue) = e.lancer("p", &["vue"]);
    assert_eq!(code, 0, "{vue}");
    for dit in ["tokens", "But : Cultiver un jardin partagé.", "## eau", "## outils", "- puits : On arrose", "Écarté, à ne pas refaire", "- tuyau", "- citerne", "Proposé, pas encore décidé :\n- outils : Ranger", "Reste à trancher :\n- citerne", "1 remplacée(s)", "1 question(s) réglée(s)"] {
        assert!(vue.contains(dit), "« {dit} » absent :\n{vue}");
    }
    assert!(!vue.contains("robinet") && !vue.contains("potable") && !vue.contains("Semer"), "{vue}");
    let (_, eau) = e.lancer("p", &["vue", "Eau"]);
    assert!(eau.contains("- puits") && !eau.contains("outils"), "{eau}");
    let (code, rien) = e.lancer("p", &["vue", "volcan"]);
    assert!(code == 2 && rien.contains("eau") && rien.contains("outils"), "{rien}");
}

/// Un projet de longs rapports n'a presque pas de décisions : ce sont leurs noms et leurs titres qui disent ses sujets.
#[test]
fn chaque_rapport_d_un_petit_projet_est_nomme_avec_ses_titres() {
    let e = projet("vue-rapports");
    for i in 0..30 {
        e.ecrire(&format!("p/rapports/essai-{i}.md"), &format!("# Bilan de la planche {i}\n\n{}\n\n## Verdict numéro {i}\n\nFin.\n", "La terre reste humide longtemps. ".repeat(100)));
    }
    let (_, vue) = e.lancer("p", &["vue"]);
    for i in 0..30 {
        assert!(vue.contains(&format!("- essai-{i} : ")) && vue.contains(&format!("Verdict numéro {i}")), "essai-{i} absent :\n{vue}");
    }
}

#[test]
fn elle_grandit_avec_les_sujets_et_non_avec_les_notes() {
    let e = projet("vue-taille");
    let remplir = |de: usize, a: usize| for i in de..a {
        e.ecrire(&format!("p/notes/n{i}.md"), &note("note", "", if i % 2 == 0 { "semis" } else { "sol" }, &format!("Observation numéro {i} du jardin")));
    };
    remplir(0, 40);
    let petite = e.lancer("p", &["vue"]).1.len();
    remplir(40, 400);
    let (_, vue) = e.lancer("p", &["vue"]);
    assert!(vue.len() < petite * 2, "{petite} puis {} :\n{vue}", vue.len());
    assert!(vue.contains("- puits") && vue.contains("- citerne") && vue.contains("autres : --max 200)"), "{vue}");
}

#[test]
fn depuis_l_arbre_mere_sans_rien_ecrire_chez_les_autres() {
    let e = projet("vue-couche");
    e.ecrire("nu/notes/pompe.md", "---\nsujets: [eau]\n---\n# Pompe\n\nLa pompe se loue.\n");
    e.ecrire("mere/memoire.toml", "[projet]\nnom = \"mere\"\n\n[[projets]]\nnom = \"jardin\"\nchemin = \"../p\"\n\n[[projets]]\nnom = \"nu\"\nchemin = \"../nu\"\n\n[[projets]]\nnom = \"loin\"\nchemin = \"../absent\"\n");
    let (code, vue) = e.lancer("mere", &["vue"]);
    assert_eq!(code, 0, "{vue}");
    for dit in ["## jardin", "- jardin:puits", "## nu (1 note(s)) · privé", "## loin : pas de copie locale", "Thèmes communs : eau (jardin, nu)"] {
        assert!(vue.contains(dit), "« {dit} » absent :\n{vue}");
    }
    let (_, eau) = e.lancer("mere", &["vue", "eau"]);
    assert!(eau.contains("- jardin:puits") && eau.contains("- nu:pompe"), "{eau}");
    let (_, un) = e.lancer("mere", &["--projet", "nu", "vue"]);
    assert!(un.contains("pompe"), "{un}");
    assert!(!e.chemin("nu/memoire.toml").exists());
}

#[test]
fn un_grand_registre_ne_tait_aucune_decision() {
    let e = Essai::nouveau("vue-registre");
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"r\"\n[[objets]]\ntype = \"decision\"\nmotif = \"D-[0-9]+\"\nfichiers = [\"registre.md\"]\nstatut = \"etat\"\nstatuts = { \"✅\" = \"valide\", \"🟡\" = \"propose\", \"❓\" = \"ouvert\" }\n[[objets]]\ntype = \"question\"\nmotif = \"Q-[0-9]+\"\nfichiers = [\"questions.md\"]\n");
    let ligne = |i: usize| format!("| D-{i} | Choix du bois {i} | {} | {} |\n", ["✅", "✅", "🟡", "❓", "?"][i % 5], "parce que c'est la raison la plus longue de toutes".repeat(2));
    e.ecrire("p/registre.md", &format!("# Registre\n\n| ID | Décision | État | Raison |\n|---|---|---|---|\n{}", (1..=100).map(ligne).collect::<String>()));
    e.ecrire("p/questions.md", "# Questions\n\n| ID | Question | Réponse |\n|---|---|---|\n| Q-1 | Quelle colle prendre ? | ✅ Sans objet |\n| Q-2 | Quel vernis prendre ? | [[registre]], [[registre]], [[registre]], [[registre]] |\n");
    for mots in [&["vue"][..], &["vue", "registre"]] {
        let (_, vue) = e.lancer("p", mots);
        for i in 1..=100 {
            assert!([":", " "].iter().any(|s| vue.contains(&format!("D-{i} {}Choix du bois {i}", if *s == ":" { ": " } else { "" }))), "D-{i} absente de {mots:?} :\n{vue}");
        }
        for dit in ["Décisions :", "Proposé, pas encore décidé :", "Reste à trancher :", "Décisions sans statut lisible :"] {
            assert!(vue.contains(dit), "« {dit} » absent :\n{vue}");
        }
        assert!(!vue.contains("raison la plus longue"), "{vue}");
    }
    let (_, vue) = e.lancer("p", &["vue"]);
    assert!(vue.contains("Q-2 : Quel vernis") && !vue.contains("Quelle colle"), "{vue}");
    let (_, q) = e.lancer("p", &["fiche", "Q-1"]);
    assert!(q.contains("question · clos") && q.contains("Quelle colle prendre ? : ✅ Sans objet"), "{q}");
    e.ecrire("mere/memoire.toml", "[projet]\nnom = \"mere\"\n[[projets]]\nnom = \"r\"\nchemin = \"../p\"\n");
    let (_, haut) = e.lancer("mere", &["vue"]);
    assert!(haut.contains("autres : memoire --projet r vue)") && haut.len() < vue.len(), "{haut}");
}

#[test]
fn deux_notes_du_meme_nom_se_distinguent() {
    let e = projet("vue-homonymes");
    e.ecrire("p/semis/PROTOCOLE.md", "# Protocole\n\nSemer en mars.\n");
    e.ecrire("p/taille/PROTOCOLE.md", "# Protocole\n\nTailler en hiver.\n");
    let (_, vue) = e.lancer("p", &["vue"]);
    assert!(vue.contains("semis/PROTOCOLE") && vue.contains("taille/PROTOCOLE"), "{vue}");
}
