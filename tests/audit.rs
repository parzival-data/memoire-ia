//! L'audit : ce que l'outil donne à relire, ce qu'il retient, et quand il le propose.

mod outils;
use outils::Essai;

fn projet(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("p", &[], &[]);
    e.ecrire("p/decisions/fermeture.md", "---\ntype: decision\nstatut: valide\nvalide_par: ana\nresume: Fermé à 20 h.\nmaj: 2026-03-01\n---\n# Fermeture\n\nOn ferme à 20 h.\n");
    e.ecrire("p/notes/ronde.md", "---\nresume: Le gardien passe à 22 h.\nmaj: 2026-02-01\n---\n# Ronde\n\nLe gardien passe après le dernier cours.\n\n## Alarme\n\nIl la met.\n");
    e.ecrire("p/notes/vieille.md", "---\nstatut: clos\nresume: Vieille.\nmaj: 2026-02-01\n---\n# Vieille\n\nVieille.\n");
    e.ecrire("p/journal/mai.md", "---\nresume: Mai.\nmaj: 2026-05-01\n---\n# Mai\n\nRéunion.\n");
    e
}

#[test]
fn relire_donne_les_regles_puis_chaque_note_entiere() {
    let e = projet("relire");
    let (code, r) = e.lancer("p", &["relire"]);
    assert_eq!(code, 0, "{r}");
    let place = |t: &str| r.find(t).unwrap_or_else(|| panic!("{t}\n{r}"));
    assert!(place("- fermeture [decision · valide] : On ferme à 20 h.\n") < place("# Notes (1)\n"), "{r}");
    // Une ancienne valeur restée dans le seul résumé se voit aussi.
    place("- ronde : Le gardien passe après le dernier cours. § Alarme : Il la met. (résumé : Le gardien passe à 22 h.)\n");
    assert!(r.contains("(page 1 sur 1, la dernière.") && !r.contains("- vieille") && !r.contains("- mai"), "{r}");
    assert_eq!(e.lancer("p", &["relire", "2"]).0, 2);
}

#[test]
fn les_pages_ne_coupent_rien() {
    let e = projet("pages");
    let phrases = |nom: &str, n: usize| (0..n).map(|i| format!("{nom}{i} été")).collect::<Vec<_>>().join(" ");
    e.note("p/notes/longue", "", &phrases("a", 6000));
    e.note("p/notes/moyenne", "", &phrases("b", 1500));
    let mut tout = String::new();
    for k in 1.. {
        let (code, r) = e.lancer("p", &["relire", &k.to_string()]);
        assert_eq!(code, 0, "{r}");
        assert!(r.chars().count() < 25_300, "page {k} : {}", r.chars().count());
        tout += &r;
        if r.contains("la dernière") {
            assert!(k > 2);
            break;
        }
        assert!(r.contains(&format!("« memoire relire {} »", k + 1)), "{r}");
    }
    let sans = tout.replace(['\n', ' '], "").replace("(suite)", "");
    assert!((0..1500).all(|i| sans.contains(&format!("b{i}été"))));
    // Une note plus longue qu'une page se coupe entre deux pages, jamais dans le vide.
    assert!((0..6000).filter(|i| !sans.contains(&format!("a{i}été"))).count() <= 3);
}

#[test]
fn un_audit_se_note_et_le_court_ne_relit_que_la_suite() {
    let e = projet("noter");
    let avant = e.lire("p/memoire.toml");
    assert!(e.lancer("p", &["relire", "--changees"]).1.contains("commence par un audit complet"));
    assert_eq!(e.lancer("p", &["audit", "--fait", "court"]).0, 2, "le premier est complet");
    assert_eq!(e.lancer("p", &["audit", "--fait", "peut-être"]).0, 2);
    assert_eq!(e.lire("p/memoire.toml"), avant);
    assert_eq!(e.lancer("p", &["audit", "--fait", "complet"]).0, 0);
    let apres = e.lire("p/memoire.toml");
    assert!(apres.starts_with(avant.trim_end()) && apres.contains("[audit]\n") && apres.contains("dernier = \"2026-06-15\""), "{apres}");
    assert_eq!(e.lancer("p", &["audit", "--fait", "complet"]).0, 0);
    assert_eq!(e.lire("p/memoire.toml"), apres, "la même date ne s'ajoute pas deux fois");
    assert!(!e.lancer("p", &["verifier"]).1.contains("réglages inconnus"));
    e.ecrire("p/notes/neuve.md", "---\nresume: Neuve.\nmaj: 2026-06-16\n---\n# Neuve\n\nNeuve.\n");
    let r = e.lancer("p", &["relire", "--changees"]).1;
    assert!(r.contains("- fermeture") && r.contains("- neuve") && !r.contains("- ronde") && r.contains("(1 sur 2)"), "{r}");
    let r = e.lancer("p", &["audit"]).1;
    assert!(r.starts_with("Dernier audit : 2026-06-15.") && r.contains("0 décisions ou règles nouvelles, 1 notes") && r.contains("# Audit de la mémoire"), "{r}");
}

#[test]
fn un_audit_se_propose_sans_jamais_bloquer() {
    let e = projet("proposer");
    let verifier = || e.lancer("p", &["verifier"]).1;
    assert!(!verifier().contains("Audit :"), "trop peu de choses");
    let base = e.lire("p/memoire.toml");
    e.ecrire("p/memoire.toml", &format!("{base}\n[audit]\ndecisions = 1\n"));
    assert!(verifier().contains("Audit : Aucun audit encore, et 1 décisions ou règles, 1 notes que rien ne surveille. Propose-le à l'humain"));
    e.lancer("p", &["audit", "--fait", "complet"]);
    assert!(!verifier().contains("Audit :"));
    e.ecrire("p/decisions/ouverture.md", "---\ntype: decision\nstatut: propose\nresume: Ouvert à 8 h.\nmaj: 2026-06-20\n---\n# Ouverture\n\nTexte.\n");
    assert!(!verifier().contains("Audit :"), "une proposition ne s'applique pas encore");
    e.ecrire("p/decisions/ouverture.md", "---\ntype: decision\nstatut: propose\ndecide_par: ana\npreuves: [\"dit par ana\"]\nresume: Ouvert à 8 h.\nmaj: 2026-06-20\n---\n# Ouverture\n\nTexte.\n");
    assert!(verifier().contains("Audit : 1 décisions ou règles nouvelles depuis le dernier audit complet"));
    assert!(!e.fin("p").contains("Audit"));
    e.ecrire("p/memoire.toml", &e.lire("p/memoire.toml").replace("decisions = 1", "decisions = 0"));
    assert!(!verifier().contains("Audit :"), "0 éteint la proposition");
}

/// La date d'une note ne suit que si le contrôle de fin est passé. Git, lui, sait qu'elle a changé.
#[test]
fn une_note_changee_sans_sa_date_se_relit_aussi() {
    let e = projet("sans-date");
    e.commit("p");
    assert_eq!(e.lancer("p", &["audit", "--fait", "complet"]).0, 0);
    e.commit("p");
    let changees = || e.lancer("p", &["relire", "--changees"]).1;
    // Le commit de l'essai porte la date réelle, plus récente que celle de l'audit : il compte tout ce qu'il contient.
    let base = e.lire("p/memoire.toml").replace("2026-06-15", "2090-01-01");
    e.ecrire("p/memoire.toml", &base);
    assert!(!changees().contains("- ronde"), "{}", changees());
    e.ecrire("p/notes/ronde.md", &(e.lire("p/notes/ronde.md") + "\nIl a changé d'heure.\n"));
    assert!(changees().contains("- ronde") && changees().contains("(1 sur 1)"), "{}", changees());
    let r = e.lancer("p", &["audit"]).1;
    assert!(r.contains("1 notes changées que rien ne surveille. Un audit court relirait 1 notes."), "{r}");
    e.commit("p");
    e.ecrire("p/memoire.toml", &base.replace("2090-01-01", "2026-06-15"));
    assert!(changees().contains("- ronde"), "enregistrée dans Git depuis, sans sa date");
}
