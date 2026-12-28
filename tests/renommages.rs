//! Un fichier cité change de nom : la note suit, sans toucher au passé.

mod outils;
use outils::Essai;

fn boutique(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("p", &["moi"], &[]);
    e.ecrire("p/src/prix.py", "def total(x):\n    return x * 2\n");
    e.ecrire("p/src/stock.py", "RESTE = 12\n");
    e.note("p/notes/calcul", "", "Le total est dans `src/prix.py`, ligne `src/prix.py:1`. Voir [le code](../src/prix.py) et src/prix.py.bak.\n\n\
        Première version : https://example.com/blob/main/src/prix.py et `HEAD:src/prix.py`.\n\n## Historique\n\n- Le calcul était dans `src/prix.py`.");
    e.note("p/notes/marge", "depend_de: [\"[[calcul]]\"]\npreuves: [\"src/prix.py#total\", \"src/stock.py\"]\n", "Double du prix.");
    e.ecrire("p/ETAT.md", "# État\n\nReste à relire `src/prix.py`.\n");
    e.ecrire("p/AGENTS.md", "# Règles\n\nPour trouver : `memoire chercher`. Lance `src/prix.py`.\n");
    e.commit("p");
    e.fin("p");
    e.commit("p");
    e
}

fn renommer(e: &Essai, avant: &str, apres: &str) {
    std::fs::create_dir_all(e.chemin(apres).parent().unwrap()).unwrap();
    std::fs::rename(e.chemin(avant), e.chemin(apres)).unwrap();
}

#[test]
fn un_renommage_certain_se_corrige_dans_la_note() {
    let e = boutique("renomme");
    renommer(&e, "p/src/prix.py", "p/code/tarif.py");
    let (_, dit) = e.lancer("p", &["verifier"]);
    assert!(dit.contains("cite src/prix.py, sans doute devenu code/tarif.py. « memoire fin » le corrige"), "{dit}");
    let dit = e.fin("p");
    assert!(dit.contains("calcul.md") && dit.contains("src/prix.py devient code/tarif.py") && dit.contains("AGENTS.md:3 cite"), "{dit}");
    let calcul = e.lire("p/notes/calcul.md");
    for attendu in ["`code/tarif.py`", "`code/tarif.py:1`", "(../code/tarif.py)", "src/prix.py.bak", "main/src/prix.py", "`HEAD:src/prix.py`", "était dans `src/prix.py`"] {
        assert!(calcul.contains(attendu), "{attendu} absent de : {calcul}");
    }
    let marge = e.lire("p/notes/marge.md");
    assert!(marge.contains("\"code/tarif.py#total\"") && marge.contains("code/tarif.py#total = "), "{marge}");
    assert!(e.lire("p/ETAT.md").contains("`code/tarif.py`") && e.lire("p/AGENTS.md").contains("`src/prix.py`"));
    // La correction ne met en doute ni la note, ni celle qui en dépend, et ne se répète pas.
    assert_eq!(e.fin("p"), "");
    let (_, dit) = e.lancer("p", &["a-revoir"]);
    assert!(!dit.contains("marge") && !dit.contains("calcul"), "{dit}");
}

#[test]
fn un_doute_se_signale_sans_rien_ecrire() {
    let e = boutique("doute");
    // Même nom ailleurs, mais contenu différent ; et un fichier supprimé.
    renommer(&e, "p/src/prix.py", "p/code/prix.py");
    e.ecrire("p/code/prix.py", "def total(x):\n    return x * 3\n");
    let avant = e.lire("p/notes/calcul.md");
    let dit = e.fin("p");
    assert!(dit.contains("cite src/prix.py, sans doute devenu code/prix.py") && !dit.contains("devient"), "{dit}");
    assert_eq!(e.lire("p/notes/calcul.md"), avant);

    let e = boutique("copies");
    std::fs::copy(e.chemin("p/src/prix.py"), e.chemin("p/src/a.py")).unwrap();
    renommer(&e, "p/src/prix.py", "p/src/b.py");
    let dit = e.fin("p");
    assert!(dit.contains("cite src/prix.py, qui n'existe plus") && !dit.contains("devient"), "{dit}");
}

#[test]
fn une_note_validee_reste_validee() {
    let e = boutique("validee");
    e.note("p/notes/choix", "type: decision\nstatut: propose\n", "On garde `src/prix.py`.");
    let (code, dit) = e.lancer("p", &["valider", "choix", "--par", "ana"]);
    assert_eq!(code, 0, "{dit}");
    e.fin("p");
    e.commit("p");
    renommer(&e, "p/src/prix.py", "p/src/tarif.py");
    let dit = e.fin("p");
    assert!(dit.contains("devient src/tarif.py") && !dit.contains("sans passer par"), "{dit}");
    assert!(e.lire("p/notes/choix.md").contains("`src/tarif.py`"));
    let (code, dit) = e.lancer("p", &["verifier", "--depuis", "HEAD"]);
    // La note porte déjà la date du jour de l'essai, plus ancienne que celle de cette commande.
    assert!(!dit.contains("sans passer par"), "{code} : {dit}");
}

#[test]
fn une_note_renommee_garde_ses_liens() {
    let e = boutique("note");
    renommer(&e, "p/notes/calcul.md", "p/notes/total.md");
    let dit = e.fin("p");
    assert!(dit.contains("devient notes/total.md") && !dit.contains("lien cassé"), "{dit}");
    assert!(e.lire("p/notes/marge.md").contains("[[total]]"));
    let (_, dit) = e.lancer("p", &["a-revoir"]);
    assert!(!dit.contains("marge"), "{dit}");
}

#[test]
fn une_preuve_entiere_modifiee_et_un_titre_disparu_se_signalent() {
    let e = boutique("preuve");
    e.ecrire("p/src/stock.py", "RESTE = 13\n");
    let dit = e.fin("p");
    assert!(dit.contains("marge.md s'appuie sur src/stock.py"), "{dit}");
    assert!(!e.fin("p").contains("s'appuie sur"));
    e.note("p/notes/liens", "", "[[calcul#Historique]], [[calcul#Ancien titre]], [[calcul#repere]].\n\n<a id=\"ici\"></a>\n\n[[liens#ici]]");
    e.ecrire("p/notes/calcul.md", &(e.lire("p/notes/calcul.md") + "\n<a id=\"repere\"></a>\n"));
    let (_, dit) = e.lancer("p", &["verifier"]);
    assert!(dit.contains("[[calcul#Ancien titre]]") && !dit.contains("#Historique") && !dit.contains("#repere") && !dit.contains("#ici"), "{dit}");
}

#[test]
fn les_liens_suivent_une_note_qui_change_de_dossier() {
    let e = Essai::nouveau("deplacee");
    e.projet("p", &["moi"], &[]);
    e.note("p/docs/base", "", "Le socle.");
    e.note("p/docs/page", "", "Voir [base](base.md), [image](img/plan.png) et [site](https://example.com/base.md).\n\n## Historique\n\nAvant : [socle](base.md) et [dossier](img/).");
    e.ecrire("p/docs/img/plan.png", "plan");
    e.note("p/notes/passe", "", "## Historique\n\nVu dans [la page](../docs/page.md).");
    e.note("p/notes/x/lien", "", "Voir [docs/page.md](../../docs/page.md) et [page](../../notes/../docs/page.md).");
    e.commit("p");
    e.fin("p");
    e.commit("p");
    renommer(&e, "p/docs/page.md", "p/docs/produit/page.md");
    let (_, dit) = e.lancer("p", &["verifier"]);
    assert!(dit.contains("docs/produit/page.md") && dit.contains("a changé de dossier : son lien vers docs/base.md"), "{dit}");
    assert!(dit.contains("notes/passe.md:9") && dit.contains("Passage d'historique, laissé tel quel"), "{dit}");
    let dit = e.fin("p");
    assert!(dit.contains("lien refait depuis son nouveau dossier") && !dit.contains("passe.md"), "{dit}");
    let page = e.lire("p/docs/produit/page.md");
    assert!(page.contains("[base](../base.md), [image](../img/plan.png) et [site](https://example.com/base.md)"), "{page}");
    assert!(page.contains("[socle](../base.md) et [dossier](../img/)"), "{page}");
    let lien = e.lire("p/notes/x/lien.md");
    assert!(lien.contains("[docs/produit/page.md](../../docs/produit/page.md) et [page](../../docs/produit/page.md)"), "{lien}");
    // Seul un chemin a changé : la note n'est pas datée du jour, et le contrôle de fusion l'accepte.
    assert!(lien.contains("maj: 2026-06-01"), "{lien}");
    let (code, dit) = e.lancer("p", &["verifier", "--depuis", "HEAD"]);
    assert!(code == 0 && !dit.contains("champ maj"), "{dit}");
    // Une vraie retouche, elle, se date.
    e.ecrire("p/notes/x/lien.md", &lien.replace("Voir", "Relis"));
    e.fin("p");
    assert!(e.lire("p/notes/x/lien.md").contains("maj: 2026-06-15"));
}

#[test]
fn un_plan_de_rangement_et_un_fichier_genere_ne_se_recrivent_pas() {
    let e = Essai::nouveau("plan");
    e.projet("p", &["moi"], &[]);
    e.note("p/docs/guide", "", "Le guide.");
    e.note("p/notes/plan", "", "| Avant | Après |\n|---|---|\n| docs/guide.md | docs/produit/ |\n\n`docs/guide.md` → rangé.\n\nLe mode d'emploi : `docs/guide.md`.");
    e.note("p/notes/liste", "", "<!-- Généré automatiquement, ne pas modifier à la main -->\n\n- docs/guide.md, [guide](../docs/guide.md) et [[jamais]]");
    e.note("p/notes/gel", "statut: fige\n", "Selon docs/guide.md.");
    e.commit("p");
    let (liste, gel) = (e.lire("p/notes/liste.md"), e.lire("p/notes/gel.md"));
    renommer(&e, "p/docs/guide.md", "p/docs/produit/guide.md");
    let dit = e.fin("p");
    let plan = e.lire("p/notes/plan.md");
    assert!(plan.contains("| docs/guide.md | docs/produit/ |") && plan.contains("`docs/guide.md` → rangé") && plan.contains("`docs/produit/guide.md`."), "{plan}");
    assert!(dit.contains("notes/plan.md:9 cite docs/guide.md") && dit.contains("notes/gel.md:8 cite docs/guide.md") && !dit.contains("liste.md"), "{dit}");
    let (code, dit) = e.lancer("p", &["verifier"]);
    assert!(dit.contains("lien cassé [[jamais]]. Fichier généré : relance") && dit.contains("statut « fige » inconnu") && code == 1, "{dit}");
    assert_eq!((e.lire("p/notes/liste.md"), e.lire("p/notes/gel.md")), (liste, gel));
}
