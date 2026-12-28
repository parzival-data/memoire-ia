//! Un projet en anglais : l'outil parle, écrit et installe en anglais, et comprend des fiches de décision venues d'ailleurs.

mod outils;
use outils::Essai;

const REGLAGES: &str = "[projet]\nlangue = \"en\"\n[dossiers.types]\n\"adr\" = \"decision\"\n";

trait Dire {
    fn dit(&self, nom: &str, mots: &[&str]) -> String;
    fn echec(&self, nom: &str, mots: &[&str]) -> String;
}

impl Dire for Essai {
    fn dit(&self, nom: &str, mots: &[&str]) -> String {
        let (code, texte) = self.lancer(nom, mots);
        assert!(code < 2, "{mots:?} : {texte}");
        texte
    }
    fn echec(&self, nom: &str, mots: &[&str]) -> String {
        let (code, texte) = self.lancer(nom, mots);
        assert_eq!(code, 2, "{texte}");
        texte
    }
}

/// Des mots qui ne se trouvent que dans un texte français de l'outil.
fn sans_francais(texte: &str) {
    for mot in [" est ", " une ", " les ", " dans ", " pas ", " aucun", " avec ", "é", "è", "« "] {
        assert!(!texte.contains(mot), "« {mot} » dans : {texte}");
    }
}

#[test]
fn installer_ecrire_et_controler_en_anglais() {
    let e = Essai::nouveau("anglais");
    std::fs::create_dir_all(e.chemin("p")).unwrap();
    let dossier = e.chemin("p").to_string_lossy().into_owned();
    sans_francais(&e.dit("p", &["install", &dossier]));
    for f in ["AGENTS.md", "ETAT.md", "memoire.toml", ".claude/settings.json", ".codex/hooks.json", ".codex/rules/memoire.rules", ".github/workflows/memoire.yml"] {
        sans_francais(&e.lire(&format!("p/{f}")));
    }
    // L'humain garde la main sur la validation, sous ses deux noms.
    for f in [".claude/settings.json", ".codex/rules/memoire.rules"] {
        let texte = e.lire(&format!("p/{f}"));
        assert!(texte.contains("approve") && texte.contains("valider"), "{texte}");
    }
    e.commit("p");
    e.dit("p", &["new", "note", "Door size", "--summary", "The door is 2 m high."]);
    let regle = e.dit("p", &["new", "rule", "Two coats", "--summary", "Always two coats of paint."]);
    assert!(regle.starts_with("rules/two-coats.md\nNo text about the same topic was found."), "{regle}");
    let texte = e.lire("p/rules/two-coats.md");
    assert!(texte.contains("status: proposed\nsummary: ") && texte.contains("\nupdated: "), "{texte}");
    e.ecrire("p/rules/two-coats.md", &texte.replace("type: rule\n", "type: rule\ndepends_on: [\"[[door-size]]\"]\n"));
    e.dit("p", &["reviewed", "two-coats"]);
    assert_eq!(e.dit("p", &["approve", "two-coats", "--by", "ana"]), "two-coats: approved, by ana\n");
    let texte = e.lire("p/rules/two-coats.md");
    assert!(texte.contains("status: approved") && texte.contains("approved_by: ana") && !texte.contains("statut:"), "{texte}");
    e.commit("p");
    e.ecrire("p/notes/door-size.md", &e.lire("p/notes/door-size.md").replace("2 m", "3 m"));
    let fin = e.fin("p");
    assert!(fin.contains("two-coats depends on door-size") && fin.contains("memoire reviewed"), "{fin}");
    sans_francais(&fin);
    for mots in [&["check"][..], &["search", "paint", "coats"], &["search", "zebra"], &["card", "two-coats"], &["stale"], &["list"], &["overview"], &["impact", "door-size"], &["examine"], &["build"], &["help"]] {
        sans_francais(&e.dit("p", mots));
    }
    for page in ["accueil", "controles", "lexique", "sans-terminal"] {
        sans_francais(&e.lire(&format!("p/index/{page}.md")));
    }
    // Les noms français restent compris.
    assert!(e.dit("p", &["fiche", "two-coats"]).contains("rule · approved"));
}

#[test]
fn un_projet_en_francais_ne_change_pas() {
    let e = Essai::nouveau("reste-francais");
    e.projet("p", &[], &[]);
    e.ecrire("p/regles/a.md", "---\ntype: regle\nstatut: propose\nresume: \"Deux couches.\"\n---\n# A\n");
    assert!(e.dit("p", &["check"]).contains("avertissement(s)"), "le projet choisit la langue, pas le mot tapé");
    let refus = e.echec("p", &["approve", "a", "--by", "ana"]);
    assert!(refus.contains("memoire valider"), "{refus}");
    assert!(e.lire("p/regles/a.md").contains("statut: propose"));
}

#[test]
fn des_fiches_venues_d_ailleurs() {
    let e = Essai::nouveau("fiches-anglaises");
    e.ecrire("p/memoire.toml", REGLAGES);
    e.ecrire("p/adr/0001-doors.md", "# Doors\n\n- **Status**: Final\n- **Created**: 2025-07-22\n\nBlue doors.\n");
    e.ecrire("p/adr/0002-windows.md", "- Start Date: 2024-03-11\n\n# Windows\n\n2025.09.18 -- This RFC was partially superceded by RFC 3 which removed the frames.\n");
    e.ecrire("p/adr/0003-frames.md", "# Frames\n\nNo frames.\n");
    e.ecrire("p/adr/old-roof.md", "---\nstatus: rejected\n---\n# Old roof\n\n_This proposal was superseded by the [new roof](0004-new-roof.md)_\n");
    e.ecrire("p/adr/0004-new-roof.md", "---\nstatus: implemented\n---\n# New roof\n\nThis SEP supersedes (in part) [SEP-13](https://example.org/issues/13)\n");
    let fiche = |n: &str| e.dit("p", &["card", n]);
    assert!(fiche("0001-doors").contains("decision · approved · updated 2025-07-22"));
    let f = fiche("0002-windows");
    assert!(f.contains("updated 2024-03-11") && f.contains("partly replaced by 0003-frames"), "{f}");
    let f = fiche("old-roof");
    assert!(f.contains("a text says it is replaced by 0004-new-roof") && f.contains("rejected idea"), "{f}");
    let f = fiche("0004-new-roof");
    assert!(f.contains("decision · implemented") && !f.contains('⚠'), "{f}");
    assert!(e.dit("p", &["check"]).contains(" 0 error(s)"));
    for i in 0..6 {
        e.ecrire(&format!("p/doc/{i}.rst"), "Text\n");
    }
    assert!(e.dit("p", &["examine"]).contains("mostly in .rst: 6 files"));
}

#[test]
fn examiner_met_un_projet_anglais_en_route() {
    let e = Essai::nouveau("examen-anglais");
    let bois = "The frame of the door is made of oak and this is the reason for the price. ".repeat(4);
    e.ecrire("p/memoire.toml", "[projet]\nnom = \"doors\"\n");
    for i in 1..8 {
        e.ecrire(&format!("p/design-proposals/{i}-door/README.md"), &format!("# Door {i}\n\n- **Status:** Accepted\n\n{bois}\n"));
        e.ecrire(&format!("p/rules/r{i}.md"), &format!("---\nstatus: approved\n---\n# Rule {i}\n\n{bois}\n"));
    }
    e.ecrire("p/blog/lock/_index.md", &format!("# Lock\n\nSupersedes the previous [handle](../../blog/handle/).\n\n{bois}\n"));
    e.ecrire("p/blog/handle/_index.md", &format!("# Handle\n\n{bois}\n"));
    let dit = e.dit("p", &["examine"]);
    for x in ["langue = \"en\"", "\"design-proposals\" = \"decision\"", "\"rules\" = \"rule\""] {
        assert!(dit.contains(x), "« {x} » absent : {dit}");
    }
    // Sans réglages, la langue est dans le bloc à coller.
    let reglages = e.lire("p/memoire.toml");
    e.ecrire("p/memoire.toml", "");
    let nu = e.dit("p", &["examine"]);
    assert!(nu.contains("\n\n[projet]\nlangue = \"en\"\n"), "{nu}");
    e.ecrire("p/memoire.toml", &reglages);
    // Ce qu'il propose se colle tel quel.
    let types = dit[dit.find("[dossiers.types]").unwrap()..].to_string();
    e.ecrire("p/memoire.toml", &format!("[projet]\nnom = \"doors\"\nlangue = \"en\"\n{types}"));
    assert!(e.dit("p", &["check"]).contains(" 0 error(s)"));
    assert!(e.dit("p", &["card", "design-proposals/1-door/README"]).contains("decision · approved"));
    assert!(!e.dit("p", &["examine"]).contains("langue ="), "déjà réglé");
    assert!(e.dit("p", &["card", "blog/handle/_index"]).contains("replaced by"), "{}", e.dit("p", &["card", "blog/handle/_index"]));
    // L'ancien nom commun reste compris.
    e.ecrire("p/memoire.toml", "[projet]\nlangue = \"en\"\n[dossiers.types]\n\"rules\" = \"regle\"\n");
    assert!(e.dit("p", &["check"]).contains(" 0 error(s)"));
}
