//! Pages Markdown calculées, pour les IA sans terminal.

use crate::couche::*;
use crate::memoire::*;
use crate::note::{Note, ecrire, lire_texte};
use crate::texte::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::Path;

const ENTETE: &str = "<!-- Page calculée par memoire : ne pas modifier à la main. -->\n";
const ENTETE_EN: &str = "<!-- Page computed by memoire: do not edit by hand. -->\n";
const MARQUES: [&str; 2] = ["<!-- Page calculée", "<!-- Page computed by memoire"];

fn entete() -> &'static str {
    t!(ENTETE, ENTETE_EN)
}

/// Vrai pour une page écrite par cet outil, dans l'une ou l'autre langue.
fn calculee(texte: &str) -> bool {
    MARQUES.iter().any(|m| texte.starts_with(m))
}
const SANS_TERMINAL: &str = "index/sans-terminal.md";
type Pages = BTreeMap<String, String>;

fn lien(depuis: &str, vers: &str) -> String {
    let mut de: Vec<&str> = parent(depuis).split('/').filter(|x| !x.is_empty()).collect();
    let mut a: Vec<&str> = vers.split('/').collect();
    while !de.is_empty() && a.len() > 1 && de[0] == a[0] {
        de.remove(0);
        a.remove(0);
    }
    let chemin = format!("{}{}", "../".repeat(de.len()), a.join("/"));
    chemin.replace(' ', "%20").replace('(', "%28").replace(')', "%29")
}

fn paginer(entrees: Vec<String>, budget: usize) -> Vec<Vec<String>> {
    let (mut pages, mut courante, mut cout) = (vec![], vec![], 0);
    for e in entrees {
        let c = tokens_de(e.chars().count() + 1);
        if !courante.is_empty() && cout + c > budget {
            pages.push(std::mem::take(&mut courante));
            cout = 0;
        }
        courante.push(e);
        cout += c;
    }
    if !courante.is_empty() || pages.is_empty() {
        pages.push(courante);
    }
    pages
}

/// Un thème vient de l'en-tête d'une note : il ne doit jamais désigner un fichier hors de `index/themes`, ni un nom refusé par Windows.
fn nom_page(theme: &str) -> String {
    let sur = |partie: &str| -> String { partie.trim_matches(['.', ' ']).chars().map(|c| if c.is_control() || "\\:*?\"<>|".contains(c) { '-' } else { c }).collect() };
    let parties: Vec<String> = theme.split('/').map(sur).filter(|p| !p.is_empty()).collect();
    match parties.is_empty() {
        true if theme.is_empty() => "index/accueil.md".into(),
        true => "index/themes/-.md".into(),
        false => format!("index/themes/{}.md", parties.join("/")),
    }
}

pub fn pages_index(mem: &Memoire) -> Result<Pages, String> {
    // L'index est partagé par Git : le résumé d'un brouillon que Git ignore n'a rien à y faire.
    match mem.sans_ignores()? {
        Some(partagee) => calculer_index(&partagee),
        None => calculer_index(mem),
    }
}

fn calculer_index(mem: &Memoire) -> Result<Pages, String> {
    let utile = mem.config.budget("page").saturating_sub(150); // place pour le titre et la navigation
    let actives = mem.actives();
    let couche = !mem.config.projets(&mem.racine).is_empty();
    let mut directes: BTreeMap<&str, Vec<&Note>> = BTreeMap::new();
    let mut enfants: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut vedettes: BTreeMap<&str, Vec<(i64, &str)>> = BTreeMap::from([("", vec![])]);
    let mut resumes: HashMap<&str, String> = HashMap::new();
    for n in &actives {
        directes.entry(&n.theme).or_default().push(n);
        let rang = -(mem.entrants(n).len() as i64);
        let mut t = n.theme.as_str();
        loop {
            vedettes.entry(t).or_default().push((rang, &n.titre));
            if t.is_empty() {
                break;
            }
            enfants.entry(parent(t)).or_default().insert(t);
            t = parent(t);
        }
        let fichier = n.chemin.rsplit('/').next().unwrap().to_lowercase();
        if ["index.md", "readme.md", "_theme.md"].contains(&fichier.as_str()) && n.champs.lire("resume").is_some() {
            resumes.insert(&n.theme, n.champs.texte("resume"));
        }
    }
    let mut pages = Pages::new();
    for (theme, vues) in &vedettes {
        let page = nom_page(theme);
        debug_assert!(!vues.is_empty() || theme.is_empty());
        let mut entrees = vec![];
        let mut sous: Vec<&str> = enfants.get(theme).into_iter().flatten().copied().collect();
        sous.sort_by_key(|e| sans_accents(e));
        for e in sous {
            let mut v = vedettes[e].clone();
            v.sort();
            let desc = resumes.get(e).cloned().unwrap_or_else(|| {
                f!("dont {}", "including {}", v.iter().take(3).map(|x| court(x.1, 40)).collect::<Vec<_>>().join(", "))
            });
            let nom = e.rsplit('/').next().unwrap();
            entrees.push(f!("- **[{nom}/]({})** ({}) : {}", "- **[{nom}/]({})** ({}): {}", lien(&page, &nom_page(e)), v.len(), court(&desc, 140)));
        }
        let mut siennes = directes.get(theme).cloned().unwrap_or_default();
        siennes.sort_by_key(|n| sans_accents(&n.titre));
        for n in siennes {
            let etiquette = n.etiquette() + &mem.precision(n);
            let suite = if etiquette.is_empty() { etiquette } else { format!(" · *{etiquette}*") };
            let resume = if n.resume == n.titre { String::new() } else { f!(" : {}", ": {}", court(&n.resume, 160)) };
            let doute = if mem.en_doute(n) { a_verifier() } else { "" };
            entrees.push(format!("- [{}]({}){suite}{doute}{resume}", n.titre, lien(&page, &n.chemin)));
        }
        let lots = paginer(entrees, utile);
        let base = page.strip_suffix(".md").unwrap();
        let nom = |i: usize| if i == 0 { page.clone() } else { format!("{base}.p{}.md", i + 1) };
        for (i, lot) in lots.iter().enumerate() {
            let titre = if theme.is_empty() { &mem.config.nom } else { *theme };
            let part = if lots.len() > 1 { format!(" ({}/{})", i + 1, lots.len()) } else { String::new() };
            let mut lignes = vec![format!("{}# {titre}{part}", entete())];
            if !theme.is_empty() {
                lignes.push(format!("[Remonter]({})", lien(&page, &nom_page(parent(theme)))));
            } else {
                if !mem.config.resume.is_empty() {
                    lignes.push(mem.config.resume.clone());
                }
                lignes.push(f!("{} notes. Tu connais le nom d'une notion : [lexique]({}). À trancher ou à vérifier : [contrôles]({}). Pour écrire sans le programme : [marche à suivre]({}).", "{} notes. You know the name of a concept: [glossary]({}). To settle or to check: [checks]({}). To write without the program: [how to]({}).",
                    actives.len(), lien(&page, "index/lexique.md"), lien(&page, "index/controles.md"), lien(&page, SANS_TERMINAL)));
                if couche {
                    lignes.push(f!("Autres projets : [catalogue]({}), [thèmes communs]({}).", "Other projects: [catalogue]({}), [shared themes]({}).",
                                        lien(&page, "index/projets.md"), lien(&page, "index/communs.md")));
                }
            }
            if let Some(suivant) = lots.get(i + 1) {
                let mot = suivant[0].split_once('[').and_then(|x| x.1.split_once(']')).map_or("", |x| x.0);
                lignes.push(f!("[Suite, à partir de « {mot} »]({})", "[Next, starting from “{mot}”]({})", lien(&page, &nom(i + 1))));
            }
            pages.insert(nom(i), format!("{}\n\n{}\n", lignes.join("\n\n"), lot.join("\n")));
        }
    }
    lexique(&actives, utile, &mut pages);
    pages.insert("index/controles.md".into(), controles(mem, &actives)?);
    pages.insert(SANS_TERMINAL.into(), sans_terminal(mem));
    if couche {
        pages.insert("index/projets.md".into(), catalogue(mem));
    }
    Ok(pages)
}

/// Comment écrire une note sans le programme. Hors d'AGENTS.md, pour ne rien coûter à ceux qui l'ont.
fn sans_terminal(mem: &Memoire) -> String {
    let types: Vec<String> = mem.config.types.iter().map(|g| {
        let statut = if g.humain { f!(", avec `statut: {}` : un humain valide", ", with `status: {}`: a human approves", mem.config.mots.mot_statut(&g.nom, "propose")) } else { String::new() };
        f!("- `{}` dans `{}/`{statut}", "- `{}` in `{}/`{statut}", g.nom, g.dossier.trim_matches('/'))
    }).collect();
    f!("{ENTETE}# Écrire sans le programme

1. Cherche d'abord la note qui existe : [accueil](accueil.md), [lexique](lexique.md). Un `⚠` signale une note douteuse.
2. Relis le fichier juste avant de le modifier : une autre IA a pu y toucher. Ne change que ton passage.
3. Mets `maj` à la date du jour. Ne marque jamais une note validée, et ne touche ni à `relu_avec`, ni à `texte_valide`, ni à `index/`.
4. Ouvre les notes qui citent celle que tu as changée, et corrige-les ou dis à l'humain qu'elles sont à revoir.
5. Dans un compte rendu du dossier `journal`, dis quelles règles il touche, dans leur texte ou dans leur raison : « Touche [[nom]] : ce qui change », ou « Ne touche aucune règle. »
6. Dis à l'humain que les contrôles n'ont pas tourné : « memoire verifier » les fera.

Une nouvelle note s'appelle `<dossier>/<nom-court>.md` et commence ainsi :

```
---
type: note
resume: \"Une phrase.\"
maj: AAAA-MM-JJ
sujets: [un, deux]
---
# Titre
```

Types de ce projet :

{}
", "{ENTETE_EN}# Writing without the program

1. First look for the note that already exists: [home](accueil.md), [glossary](lexique.md). A `⚠` marks a doubtful note.
2. Read the file again just before changing it: another AI may have touched it. Change only your passage.
3. Set `updated` to today's date. Never mark a note as approved, and do not touch `relu_avec`, `texte_valide` or `index/`.
4. Open the notes that cite the one you changed, and fix them or tell the human they need a review.
5. In a report in the `journal` folder, say which rules it affects, in their text or in their reason: “Affects [[name]]: what changes”, or “Affects no rule.”
6. Tell the human that the checks did not run: “memoire check” will do it.

A new note is called `<folder>/<short-name>.md` and starts like this:

```
---
type: note
summary: \"One sentence.\"
updated: YYYY-MM-DD
topics: [one, two]
---
# Title
```

Types of this project:

{}
", types.join("\n"))
}

fn catalogue(mem: &Memoire) -> String {
    let lignes: Vec<String> = mem.config.projets(&mem.racine).iter().map(|p| {
        let themes = if p.themes.is_empty() { String::new() } else { format!(" ({})", p.themes.join(", ")) };
        let depot = if p.depot.is_empty() { String::new() } else { format!(" · {}", p.depot) };
        f!("- **{}**{themes} : {}{depot}", "- **{}**{themes}: {}{depot}", p.nom, p.resume)
    }).collect();
    f!("{ENTETE}# Projets reliés\n\nPour citer une note d'un autre projet : `projet:nom-de-la-note`.\n\n{}\n", "{ENTETE_EN}# Linked projects\n\nTo cite a note of another project: `project:note-name`.\n\n{}\n", lignes.join("\n"))
}

fn a_verifier() -> &'static str {
    t!(" · ⚠ à vérifier", " · ⚠ to check")
}

/// Une page par thème présent dans plusieurs projets. Rien s'il manque la copie d'un projet.
fn pages_communes(mem: &Memoire) -> Result<Option<Pages>, String> {
    let (noeuds, absents) = themes_communs(mem, true)?;
    if !absents.is_empty() {
        return Ok(None); // mieux vaut garder les pages précédentes que les remplacer par des pages incomplètes
    }
    let mut depots: HashMap<&str, &str> = HashMap::new();
    let mut chez: HashMap<&str, &Memoire> = HashMap::new();
    for p in mem.projets()? {
        depots.insert(&p.nom, p.depot.strip_suffix(".git").unwrap_or(&p.depot).trim_end_matches('/'));
        chez.extend(p.local()?.map(|m| (p.nom.as_str(), m)));
    }
    let (mut pages, mut sommaire) = (Pages::new(), vec![]);
    for (theme, projets) in noeuds.iter().filter(|x| x.1.len() > 1) {
        let page = format!("index/communs/{}.md", slug(theme));
        let mut lignes = vec![format!("{}# {theme}", entete())];
        let definition = mem.config.section("themes").find(|t| t.0 == theme).and_then(|t| t.1.get("definition")).and_then(|d| d.as_str());
        lignes.extend(definition.filter(|d| !d.is_empty()).map(str::to_string));
        for (projet, notes) in projets {
            let mut l: Vec<String> = notes.iter().take(8).map(|n| {
                let nom = format!("{projet}:{}", n.id);
                let nom = match depots[projet.as_str()] {
                    "" => nom,
                    depot => format!("[{nom}]({depot}/blob/HEAD/{})", n.chemin.replace(' ', "%20")),
                };
                // Hors de son projet aussi, une proposition ou une note douteuse doit se voir.
                let statut = if n.mot_statut().is_empty() { String::new() } else { format!(" · *{}{}*", n.mot_statut(), chez.get(projet.as_str()).map_or(String::new(), |m| m.precision(n))) };
                let doute = if chez.get(projet.as_str()).is_some_and(|m| m.en_doute(n)) { a_verifier() } else { "" };
                f!("- {nom}{statut}{doute} : {}", "- {nom}{statut}{doute}: {}", court(&n.resume, 120))
            }).collect();
            if notes.len() > 8 {
                l.push(f!("- … {} de plus", "- … {} more", notes.len() - 8));
            }
            if l.is_empty() {
                l.push(t!("Tout le projet porte sur ce thème.", "The whole project is about this theme.").into());
            }
            lignes.push(format!("## {projet}\n\n{}", l.join("\n")));
        }
        let noms: Vec<&str> = projets.keys().map(String::as_str).collect();
        sommaire.push(f!("- [{theme}]({}) : {}", "- [{theme}]({}): {}", lien("index/communs.md", &page), noms.join(", ")));
        pages.insert(page, lignes.join("\n\n") + "\n");
    }
    let lots = paginer(sommaire, mem.config.budget("page").saturating_sub(150));
    for (i, lot) in lots.iter().enumerate() {
        let suite = if i + 1 < lots.len() { format!("\n\n[Suite](communs.p{}.md)", i + 2) } else { String::new() };
        let nom = if i == 0 { "index/communs.md".into() } else { format!("index/communs.p{}.md", i + 1) };
        pages.insert(nom, f!("{ENTETE}# Thèmes communs à plusieurs projets\n\n{}{suite}\n", "{ENTETE_EN}# Themes shared by several projects\n\n{}{suite}\n", lot.join("\n")));
    }
    Ok(Some(pages))
}

/// Noms, alias et sujets par ordre alphabétique, découpés par préfixe pour des pages stables.
struct Lexique<'a> {
    mots: BTreeMap<String, BTreeMap<&'a str, &'a Note>>,
    cles: BTreeMap<String, BTreeSet<String>>,
    budget: usize,
    sommaire: Vec<String>,
}

impl Lexique<'_> {
    fn lignes(&self, groupe: &[String], page: &str) -> String {
        let mut sortie = vec![];
        for mot in groupe.iter().flat_map(|c| &self.cles[c]) {
            let notes: Vec<&&Note> = self.mots[mot].values().collect();
            let liens: Vec<String> = notes.iter().take(5).map(|n| format!("[{}]({})", n.id, lien(page, &n.chemin))).collect();
            let reste = if notes.len() > 5 { f!(" et {} autres", " and {} others", notes.len() - 5) } else { String::new() };
            sortie.push(format!("- {mot} → {}{reste}", liens.join(", ")));
        }
        sortie.join("\n")
    }

    fn couper(&mut self, prefixe: &str, groupe: &[String], pages: &mut Pages) {
        let page = format!("index/lexique/{prefixe}.md");
        let lignes = self.lignes(groupe, &page);
        if tokens(&lignes) > self.budget && groupe.len() > 1 {
            let (a, b) = (&groupe[0], &groupe[groupe.len() - 1]); // triés : le préfixe commun est celui des extrêmes
            let commun = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
            let mut sous: BTreeMap<&str, Vec<String>> = BTreeMap::new();
            for c in groupe {
                sous.entry(&c[..c.len().min(commun + 1)]).or_default().push(c.clone());
            }
            if sous.len() > 1 {
                let courts = sous.remove(&a[..commun]).unwrap_or_default();
                for (p, g) in sous {
                    self.couper(p, &g, pages);
                }
                if !courts.is_empty() {
                    let nom = format!("{}_", &a[..commun]);
                    let page = format!("index/lexique/{nom}.md");
                    pages.insert(page.clone(), format!("{}{}\n", entete(), self.lignes(&courts, &page)));
                    self.sommaire.push(nom);
                }
                return;
            }
        }
        pages.insert(page, format!("{}{lignes}\n", entete()));
        self.sommaire.push(prefixe.into());
    }
}

fn lexique(actives: &[&Note], budget: usize, pages: &mut Pages) {
    let mut l = Lexique { mots: BTreeMap::new(), cles: BTreeMap::new(), budget, sommaire: vec![] };
    for n in actives {
        for nom in [vec![n.titre.clone()], n.aliases(), n.sujets()].concat().iter().filter(|x| !x.trim().is_empty()) {
            l.mots.entry(court(nom, 80)).or_default().insert(&n.chemin, n);
        }
    }
    for mot in l.mots.keys() {
        let mut cle: String = sans_accents(mot).chars().filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect();
        if cle.is_empty() {
            cle = "0".into();
        }
        l.cles.entry(cle).or_default().insert(mot.clone());
    }
    let mut initiales: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for c in l.cles.keys() {
        initiales.entry(c[..1].into()).or_default().push(c.clone());
    }
    for (lettre, groupe) in &initiales {
        l.couper(lettre, groupe, pages);
    }
    l.sommaire.sort();
    let mut parts: Vec<String> = l.sommaire.iter().map(|p| format!("[{p}](lexique/{p}.md)")).collect();
    if tokens(&parts.join(" ")) > budget {
        parts = l.sommaire; // les noms suffisent pour ouvrir la page
    }
    pages.insert("index/lexique.md".into(), f!("{ENTETE}# Lexique\n\nOuvre `index/lexique/<début>.md` avec le plus long début qui correspond, sans accent.\n\n{}\n", "{ENTETE_EN}# Glossary\n\nOpen `index/lexique/<beginning>.md` with the longest beginning that matches, without accents.\n\n{}\n", parts.join(" ")));
}

fn milliers(n: usize) -> String {
    let s = n.to_string();
    let mut sortie = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            sortie.push(' ');
        }
        sortie.push(c);
    }
    sortie
}

/// Rien ici ne dépend de la date du jour : la page ne change que si la mémoire change.
fn controles(mem: &Memoire, actives: &[&Note]) -> Result<String, String> {
    let page = "index/controles.md";
    let mut par_type: BTreeMap<String, usize> = BTreeMap::new();
    for n in actives {
        *par_type.entry(n.genre()).or_default() += 1;
    }
    let types: Vec<String> = par_type.iter().map(|(t, c)| f!("{t} : {c}", "{t}: {c}")).collect();
    let mut lignes = vec![
        f!("{ENTETE}# Contrôles", "{ENTETE_EN}# Checks"),
        f!("{} notes actives, environ {} tokens au total. {}.", "{} active notes, about {} tokens in total. {}.", actives.len(),
                milliers(actives.iter().map(|n| n.taille).sum()), types.join(", ")),
    ];
    let mut comptes: BTreeMap<String, (usize, BTreeMap<String, usize>)> = BTreeMap::new();
    for o in mem.objets() {
        let c = comptes.entry(o.genre()).or_default();
        c.0 += 1;
        *c.1.entry(if o.statut().is_empty() { t!("sans statut", "no status").into() } else { crate::vocabulaire::dire_sens(o.statut()).to_string() }).or_default() += 1;
    }
    if !comptes.is_empty() {
        let l: Vec<String> = comptes.iter().map(|(genre, (total, statuts))| {
            let detail: Vec<String> = statuts.iter().map(|(s, c)| format!("{s} {c}")).collect();
            f!("- {genre} : {total} ({})", "- {genre}: {total} ({})", detail.join(", "))
        }).collect();
        lignes.push(f!("## Objets des tableaux et des journaux ({})\n\n{}", "## Items from tables and journals ({})\n\n{}", mem.objets().len(), l.join("\n")));
    }
    let tous: Vec<&Note> = actives.iter().copied().chain(mem.objets()).collect();
    for (titre, statut) in [(t!("Propositions à valider", "Proposals to approve"), "propose"), (t!("Questions ouvertes", "Open questions"), "ouvert")] {
        let notes: Vec<&&Note> = tous.iter().filter(|n| n.statut() == statut).collect();
        if !notes.is_empty() {
            let mut l: Vec<String> = notes.iter().take(15)
                .map(|n| f!("- [{}]({}) : {}", "- [{}]({}): {}", if n.est_objet() { &n.id } else { &n.titre }, lien(page, n.fichier()), court(&n.resume, 120))).collect();
            if notes.len() > 15 {
                l.push(f!("- … {} de plus", "- … {} more", notes.len() - 15));
            }
            lignes.push(format!("## {titre} ({})\n\n{}", notes.len(), l.join("\n")));
        }
    }
    let constats = mem.verifier(None, None)?;
    if !constats.is_empty() {
        let mut l: Vec<String> = constats.iter().take(20).map(|c| f!("- {} · {} : {}", "- {} · {}: {}", c.niveau_dit(), c.ou, c.message)).collect();
        if constats.len() > 20 {
            l.push(f!("- … {} de plus : `verifier`", "- … {} more: `check`", constats.len() - 20));
        }
        lignes.push(format!("## Anomalies ({})\n\n{}", constats.len(), l.join("\n")));
    }
    let mut dates: Vec<(String, &&Note)> = actives.iter().filter(|n| n.champs.date("revoir_le").is_some())
        .map(|n| (n.champs.texte("revoir_le"), n)).collect();
    dates.sort_by(|a, b| (&a.0, &a.1.chemin).cmp(&(&b.0, &b.1.chemin)));
    if !dates.is_empty() {
        let l: Vec<String> = dates.iter().take(15).map(|(d, n)| f!("- {d} : [{}]({})", "- {d}: [{}]({})", n.titre, lien(page, &n.chemin))).collect();
        lignes.push(f!("## Dates de péremption\n\n{}", "## Expiry dates\n\n{}", l.join("\n")));
    }
    Ok(lignes.join("\n\n") + "\n")
}

fn pages_presentes(dossier: &Path, prefixe: &str, sortie: &mut Vec<String>) {
    for e in fs::read_dir(dossier).into_iter().flatten().flatten() {
        let nom = format!("{prefixe}/{}", e.file_name().to_string_lossy());
        if e.path().is_dir() {
            pages_presentes(&e.path(), &nom, sortie);
        } else if nom.ends_with(".md") {
            sortie.push(nom);
        }
    }
}

/// Nombre de pages qui ne suivent plus les notes. Rien si l'index n'a jamais été construit.
pub fn en_retard(mem: &Memoire) -> Result<usize, String> {
    let dossier = mem.racine.join("index");
    if !dossier.join("accueil.md").is_file() {
        return Ok(0);
    }
    let mut pages = pages_index(mem)?;
    // Sans la copie d'un projet, les pages communes ne peuvent pas être jugées d'ici.
    let mut communes = false;
    if dossier.join("communs.md").is_file()
        && let Some(p) = pages_communes(mem)?
    {
        communes = true;
        pages.extend(p);
    }
    let mut presentes = vec![];
    pages_presentes(&dossier, "index", &mut presentes);
    let perimees = presentes.iter().filter(|p| (communes || !p.starts_with("index/communs")) && !pages.contains_key(*p)).count();
    Ok(perimees + pages.iter().filter(|(nom, texte)| lire_texte(&mem.racine.join(nom)).ok().as_ref() != Some(texte)).count())
}

pub fn construire(mem: &Memoire) -> Result<(usize, usize), String> {
    let mut pages = pages_index(mem)?;
    let mut incomplet = false;
    if !mem.config.projets(&mem.racine).is_empty() {
        match pages_communes(mem)? {
            Some(p) => pages.extend(p),
            None => {
                eprintln!("{}", t!("Thèmes communs non recalculés : il manque la copie locale d'un projet.", "Shared themes not recomputed: the local copy of a project is missing."));
                incomplet = true;
            }
        }
    }
    let lire = |nom: &str| fs::read(mem.racine.join(nom)).map(|o| String::from_utf8_lossy(&o).into_owned()).ok();
    let mut presentes = vec![];
    pages_presentes(&mem.racine.join("index"), "index", &mut presentes);
    for nom in presentes.iter().filter(|n| !pages.contains_key(*n) && !(incomplet && n.starts_with("index/communs"))) {
        if !calculee(&lire(nom).unwrap_or_default()) {
            return Err(f!("{nom} n'a pas été créé par cet outil. Déplace-le : le dossier index/ est réservé aux pages calculées.", "{nom} was not created by this tool. Move it: the index/ folder is reserved for computed pages."));
        }
        fs::remove_file(mem.racine.join(nom)).map_err(|e| f!("{nom} : {e}", "{nom}: {e}"))?;
    }
    let mut changees = 0;
    for (nom, texte) in &pages {
        if let Some(ancien) = lire(nom) {
            if ancien == *texte {
                continue;
            }
            if !calculee(&ancien) {
                return Err(f!("{nom} n'a pas été créé par cet outil. Déplace-le avant de construire l'index.", "{nom} was not created by this tool. Move it before building the index."));
            }
        }
        ecrire(&mem.racine.join(nom), texte)?;
        changees += 1;
    }
    Ok((pages.len(), changees))
}
