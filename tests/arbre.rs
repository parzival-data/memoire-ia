//! Un arbre mère dont un projet tient dans plusieurs dépôts, et ce qu'une IA y lance.

mod outils;
use outils::{Essai, programme};

fn arbre(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("mere", &[], &["club", "blog"]);
    e.projet("club", &[], &["club-site", "atlas-github"]);
    for p in ["club-site", "atlas-github", "blog"] {
        e.projet(p, &[], &[]);
    }
    e.note("club-site/notes/accueil", "", "Page d'accueil.");
    e.ecrire("club/memoire.toml", &(e.lire("club/memoire.toml").replace("nom = \"club-site\"", "nom = \"club-site\"\nresume = \"Le site du club, hébergé sur GitHub.\"\nmots = [\"adhérents\", \"github\"]")));
    e
}

fn dit(e: &Essai, mots: &[&str]) -> String {
    e.lancer("mere", mots).1
}

#[test]
fn les_depots_d_un_projet_se_lisent_ensemble() {
    let e = arbre("depots");
    let r = dit(&e, &["projets"]);
    let place = |x: &str| r.find(x).unwrap_or_else(|| panic!("{x} : {r}"));
    assert!(place("club-site (dans club)") > place("club [") && place("atlas-github (dans club)") < place("blog ["), "{r}");
    assert!(dit(&e, &["ou", "les adhérents du club sur github"]).contains("Le site du club"), "{}", dit(&e, &["ou", "les adhérents du club sur github"]));
    let r = dit(&e, &["ou", "le site du club sur github"]);
    assert!(r.starts_with("club-site (dans club)"), "un mot courant ne passe pas devant : {r}");
}

#[test]
fn un_projet_seul_ne_se_prend_pas_pour_l_arbre() {
    let e = arbre("seul");
    let r = dit(&e, &["--projet", "blog", "chercher", "accueil", "--projets"]);
    assert!(r.contains("« blog » n'en relie aucun autre") && r.contains("sans --projet"), "{r}");
    assert!(dit(&e, &["lire", "club-site:accueil"]).contains("Page d'accueil."));
}

#[test]
fn un_tableau_sous_le_titre_se_voit_et_se_lit() {
    let e = arbre("tableau");
    e.note("mere/notes/tarifs", "", "| Lieu | Prix |\n| --- | --- |\n| Salle | 12 |\n| Cour | 7 |\n\n## Suite\n\nRien.");
    let r = dit(&e, &["fiche", "tarifs"]);
    assert!(r.contains("tableau de 2 lignes, « lire tarifs:"), "{r}");
    let ligne: String = r.split("« lire tarifs:").nth(1).unwrap().chars().take_while(char::is_ascii_digit).collect();
    let r = dit(&e, &["lire", &format!("tarifs:{ligne}")]);
    assert!(r.contains("Salle") && r.contains("Cour"), "{r}");
    let ligne: usize = ligne.parse().unwrap();
    let r = dit(&e, &["lire", &format!("tarifs:{}", ligne + 2)]);
    assert!(r.contains("Salle") && r.contains("Lieu") && !r.contains("Cour"), "une ligne précise reste seule : {r}");
}

#[test]
fn la_fin_n_attend_pas_une_entree_qui_ne_vient_pas() {
    let e = arbre("attente");
    e.commit("mere");
    let mut p = programme().arg("--racine").arg(e.chemin("mere")).arg("fin").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).spawn().unwrap();
    let debut = std::time::Instant::now();
    while p.try_wait().unwrap().is_none() {
        assert!(debut.elapsed().as_secs() < 60, "la commande attend encore");
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}
