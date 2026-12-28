//! La vue d'ensemble d'un projet, ou d'un de ses sujets : ce qui est décidé, les règles, les questions ouvertes et les liens.
//!
//! Elle est calculée à la demande et ne s'écrit nulle part. Sa taille suit le nombre de sujets et de décisions en
//! vigueur, pas le nombre de notes : passé quelques lignes par sujet, elle dit combien il en reste et comment les lire.

use crate::couche::{projets_voisins, themes_communs, trouver_theme};
use crate::oreille::voisins;
use crate::memoire::Memoire;
use crate::note::Note;
use crate::texte::{court, sans_accents, termes, tokens, tokens_de};
use crate::{Demande, Resultat, montrer, presentation, prive, proche};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Ce qu'une vue montre toujours, dans cet ordre. Le reste des notes est seulement nommé.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Sorte {
    Decision,
    Regle,
    Methode,
    Question,
    Proposee,
    SansStatut,
    Ecartee,
    Note,
}

impl Sorte {
    fn nom(self) -> &'static str {
        match self {
            Sorte::Decision => t!("Décisions", "Decisions"),
            Sorte::Regle => t!("Règles", "Rules"),
            Sorte::Methode => t!("Méthodes", "Methods"),
            Sorte::Question => t!("Reste à trancher", "Still open"),
            Sorte::Proposee => t!("Proposé, pas encore décidé", "Proposed, not decided yet"),
            Sorte::SansStatut => t!("Décisions sans statut lisible", "Decisions without a readable status"),
            Sorte::Ecartee => t!("Écarté, à ne pas refaire", "Rejected, not to be tried again"),
            Sorte::Note => "Notes",
        }
    }
    fn cle(self) -> &'static str {
        ["decisions", "regles", "methodes", "ouvertes", "proposees", "sans_statut", "ecartees", "notes"][self as usize]
    }
}

/// `None` : une question réglée, qui n'a plus sa place dans une vue.
fn sorte(mem: &Memoire, n: &Note) -> Option<Sorte> {
    let genre = mem.config.sens_genre(n);
    Some(match (genre.as_str(), n.statut()) {
        ("question", "clos" | "valide" | "refuse") => return None,
        (_, "refuse") => Sorte::Ecartee,
        ("note", "ouvert") | ("decision", "ouvert") => Sorte::Question,
        ("decision" | "regle" | "methode", "propose") => Sorte::Proposee,
        ("decision", "") => Sorte::SansStatut,
        ("decision", _) => Sorte::Decision,
        ("regle", _) => Sorte::Regle,
        ("methode", _) => Sorte::Methode,
        ("question", _) => Sorte::Question,
        _ => Sorte::Note,
    })
}

/// Combien de lignes montrer sur `total` : toutes tant qu'il y en a peu, puis de moins en moins vite.
pub fn part(total: usize, franc: usize) -> usize {
    if total <= franc + 1 { total } else { franc + ((total - franc) as f64).sqrt() as usize }
}

struct Groupe<'a> {
    nom: String,
    notes: Vec<(Sorte, &'a Note)>,
}

impl Groupe<'_> {
    fn essentielles(&self) -> usize {
        self.notes.iter().filter(|x| x.0 != Sorte::Note).count()
    }
}

fn sans_sujet() -> &'static str {
    t!("Sans sujet", "No topic")
}

/// Deux écritures d'un même sujet, au singulier ou au pluriel, n'en font qu'un.
fn cle(sujet: &str) -> String {
    let t = termes(sujet);
    if t.is_empty() { sans_accents(sujet) } else { t.join(" ") }
}

/// Les sujets d'une note : les siens, puis ses dossiers, puis le registre qui contient l'objet.
/// Un dossier qui ne dit que le type de ses notes, comme `decisions/`, n'est pas un sujet.
fn sujets_de(mem: &Memoire, n: &Note) -> Vec<String> {
    let mut sortie = n.sujets();
    let source = if n.est_objet() { mem.numero(n.fichier()).map(|i| &mem.notes[i]) } else { None };
    if let Some(f) = source {
        sortie.extend(f.sujets());
    }
    let de_type = |d: &str| mem.config.dossiers_de_type().any(|t| sans_accents(t.rsplit('/').next().unwrap_or(t)) == sans_accents(d));
    sortie.extend(n.theme.split('/').filter(|d| !d.is_empty() && !de_type(d)).map(str::to_string));
    if let Some(f) = source {
        sortie.push(f.titre.clone());
    }
    sortie
}

/// Range chaque note sous un seul sujet : le plus partagé des siens, sauf s'il couvre presque tout.
fn grouper<'a>(mem: &'a Memoire, notes: &[(Sorte, &'a Note)], sans: &str) -> Vec<Groupe<'a>> {
    let mut noms: HashMap<String, String> = HashMap::new();
    let mut porteurs: HashMap<String, usize> = HashMap::new();
    let siens: Vec<Vec<String>> = notes.iter().map(|(_, n)| {
        let mut cles = vec![];
        for s in sujets_de(mem, n) {
            let c = cle(&s);
            if c != sans && !cles.contains(&c) {
                noms.entry(c.clone()).or_insert(s);
                *porteurs.entry(c.clone()).or_default() += 1;
                cles.push(c);
            }
        }
        cles
    }).collect();
    let trop = |c: &String| notes.len() > 10 && porteurs[c] * 2 > notes.len();
    let mut groupes: BTreeMap<String, Groupe> = BTreeMap::new();
    for (note, cles) in notes.iter().zip(&siens) {
        let choisi = cles.iter().rev().max_by_key(|c| (!trop(c), porteurs[*c])).cloned().unwrap_or_default();
        let nom = noms.get(&choisi).cloned().unwrap_or_else(|| sans_sujet().into());
        groupes.entry(choisi).or_insert_with(|| Groupe { nom, notes: vec![] }).notes.push(*note);
    }
    let mut sortie: Vec<Groupe> = groupes.into_values().collect();
    for g in &mut sortie {
        ordonner(mem, &mut g.notes);
    }
    sortie.sort_by_key(|g| (g.essentielles() == 0, g.nom == sans_sujet(), std::cmp::Reverse((g.essentielles(), g.notes.len()))));
    sortie
}

/// Par sorte, puis les plus citées, puis les plus récentes. Dans un registre, les dernières lignes d'abord.
fn ordonner(mem: &Memoire, notes: &mut [(Sorte, &Note)]) {
    notes.sort_by(|(s, a), (t, b)| (s, mem.entrants(b).len(), b.maj(), a.fichier(), b.ligne).cmp(&(t, mem.entrants(a).len(), a.maj(), b.fichier(), a.ligne)));
}

fn ligne(mem: &Memoire, projet: &str, n: &Note, taille: usize) -> String {
    let doute = if mem.en_doute(n) { "⚠ " } else { "" };
    // Le titre du paquet dit déjà le statut.
    let statut = if ["", "valide", "actif", "ouvert", "refuse", "propose"].contains(&n.statut()) { String::new() } else { format!("[{}] ", n.mot_statut()) };
    // Une longue note traite plusieurs points : ses titres les nomment.
    let titres: Vec<String> = if n.est_objet() || n.taille < 600 { vec![] } else {
        let haut = n.sections.iter().map(|s| s.niveau).filter(|k| *k > 1).min().unwrap_or(2);
        n.sections.iter().filter(|s| s.niveau == haut).map(|s| court(&s.titre, 40)).collect()
    };
    let montres = part(titres.len(), 6);
    let reste = if titres.len() > montres { format!(" (+{})", titres.len() - montres) } else { String::new() };
    let plan = if titres.is_empty() { String::new() } else { format!(" § {}{reste}", titres[..montres].join(" ; ")) };
    f!("- {doute}{projet}{} : {statut}{}{plan}", "- {doute}{projet}{}: {statut}{}{plan}", nom(mem, n), presentation(n, taille))
}

/// L'identifiant d'une note, avec son dossier si une autre porte le même.
fn nom(mem: &Memoire, n: &Note) -> String {
    if mem.resoudre(&n.id, None).len() > 1 { n.chemin.trim_end_matches(".md").to_string() } else { n.id.clone() }
}

/// Une note abrégée : son nom, et son titre s'il en dit plus.
fn bref(mem: &Memoire, projet: &str, n: &Note) -> String {
    let doute = if mem.en_doute(n) { "⚠ " } else { "" };
    let nom = nom(mem, n);
    let dit = cle(&nom.replace(['-', '_', '/'], " "));
    let titre = if cle(&n.titre).split(' ').all(|m| dit.split(' ').any(|x| x == m)) { String::new() } else { format!(" {}", court(&n.titre, 50)) };
    format!("{doute}{projet}{nom}{titre}")
}

/// Les lignes d'un paquet de notes déjà ordonnées. `franc` : combien par sorte sont résumées avant d'être seulement nommées.
/// Une décision, une règle ou une question n'est jamais tue sans être au moins nommée, sauf dans un registre immense.
fn detail(mem: &Memoire, projet: &str, notes: &[(Sorte, &Note)], franc: usize, taille: usize, notes_decrites: bool, l: &mut Vec<String>) {
    // Vu de la couche, un projet se résume : sa propre vue nomme le reste.
    let resume_projet = !projet.is_empty() && !notes_decrites;
    let sortes: BTreeSet<Sorte> = notes.iter().map(|x| x.0).collect();
    for s in sortes {
        let siennes: Vec<&Note> = notes.iter().filter(|x| x.0 == s).map(|x| x.1).collect();
        let resumees = if s == Sorte::Note && !notes_decrites { 0 } else { part(siennes.len(), franc) };
        let nommees = resumees + part(siennes.len() - resumees, if resume_projet { 8 } else if s != Sorte::Note { 150 } else if mem.notes.len() <= 150 { 40 } else { 8 });
        let reste = siennes.len() - nommees;
        let autres = if reste > 0 && resume_projet {
            f!(" (et {reste} autres : memoire --projet {} vue)", " (and {reste} more: memoire --project {} overview)", projet.trim_end_matches(':'))
        } else if reste > 0 { f!(" (et {reste} autres : --max {})", " (and {reste} more: --max {})", siennes.len()) } else { String::new() };
        let noms = siennes[resumees..nommees].iter().map(|n| bref(mem, projet, n)).collect::<Vec<_>>().join(" ; ");
        if resumees == 0 {
            l.push(f!("{} : {noms}{autres}", "{}: {noms}{autres}", s.nom()));
            continue;
        }
        l.push(f!("{} :", "{}:", s.nom()));
        l.extend(siennes[..resumees].iter().map(|n| ligne(mem, projet, n, taille)));
        if !noms.is_empty() {
            l.push(f!("- Aussi : {noms}{autres}", "- Also: {noms}{autres}"));
        }
    }
}

/// Le but écrit dans `ETAT.md`, sinon le résumé du projet.
fn but(mem: &Memoire) -> String {
    let texte = crate::note::lire_texte(&mem.racine.join("ETAT.md")).unwrap_or_default();
    let mut lignes = texte.lines().skip_while(|l| {
        !l.starts_with('#') || !["but", "objectif", "goal", "purpose"].contains(&sans_accents(l.trim_start_matches('#').trim()).as_str())
    });
    lignes.next();
    let dit = lignes.take_while(|l| !l.starts_with('#')).map(str::trim).collect::<Vec<_>>().join(" ");
    court(if dit.trim().is_empty() { &mem.config.resume } else { dit.trim() }, 300)
}

/// Les notes que montre une vue, et ce qu'elle laisse de côté.
fn en_vigueur(mem: &Memoire) -> (Vec<(Sorte, &Note)>, Vec<String>) {
    let utiles = mem.utiles();
    // Un fichier qui n'est qu'un registre se lit par ses lignes.
    let toutes: Vec<_> = utiles.iter().filter(|n| n.objets.is_empty()).map(|n| (sorte(mem, n), *n)).collect();
    let reglees = toutes.iter().filter(|x| x.0.is_none()).count();
    let remplacees = mem.notes.iter().filter(|n| n.statut() == "remplace").count();
    let journal = mem.notes.iter().filter(|n| n.statut() != "remplace" && mem.est_journal(n)).count();
    let tues = [(remplacees, t!("remplacée(s)", "replaced")), (reglees, t!("question(s) réglée(s)", "settled question(s)")), (journal, t!("dans le journal", "in the journal"))];
    let tues = tues.iter().filter(|x| x.0 > 0).map(|(n, quoi)| format!("{n} {quoi}")).collect();
    (toutes.into_iter().filter_map(|(s, n)| Some((s?, n))).collect(), tues)
}

fn donnees(notes: &[(Sorte, &Note)]) -> Value {
    let mut x: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
    for (s, n) in notes {
        x.entry(s.cle()).or_default().push(json!({"id": n.id, "statut": n.mot_statut(), "resume": n.resume}));
    }
    json!(x)
}

/// Les sujets d'un paquet de notes, du plus chargé en décisions au plus petit.
fn par_sujet(mem: &Memoire, notes: &[(Sorte, &Note)], sans: &str, max: Option<usize>, l: &mut Vec<String>) -> Value {
    let groupes = grouper(mem, notes, sans);
    let place: HashMap<&str, usize> = groupes.iter().enumerate().flat_map(|(i, g)| g.notes.iter().map(move |x| (x.1.chemin.as_str(), i))).collect();
    // Passé douze sujets, celui d'une seule note sans décision est nommé, pas ouvert.
    let ouverts = if groupes.len() <= 12 { groupes.len() } else { part(groupes.iter().filter(|g| g.essentielles() > 0 || g.notes.len() > 1).count(), 12) };
    // Tant qu'il y a peu de décisions, de règles et de questions, toutes sont résumées.
    let franc = max.unwrap_or(if groupes.iter().map(Groupe::essentielles).sum::<usize>() <= 60 { 60 } else { (60 / groupes.len()).max(5) });
    // De même pour les notes : dans un petit projet, ce sont les titres des rapports qui portent les sujets.
    let peu = max.is_none() && notes.len() <= 60;
    let mut json = vec![];
    for (i, g) in groupes.iter().enumerate().take(ouverts) {
        let plein: usize = g.notes.iter().map(|x| ligne(mem, "", x.1, 160).chars().count() + 1).sum();
        l.push(String::new());
        l.push(f!("## {} ({} note(s), environ {} tokens en entier)", "## {} ({} note(s), about {} tokens in full)", g.nom, g.notes.len(), tokens_de(plein)));
        let mut lies: BTreeMap<usize, usize> = BTreeMap::new();
        for e in g.notes.iter().flat_map(|x| mem.entrants(x.1)) {
            if let Some(j) = place.get(mem.notes[e.1].chemin.as_str()).filter(|j| **j != i) {
                *lies.entry(*j).or_default() += 1;
            }
        }
        let mut lies: Vec<(usize, usize)> = lies.into_iter().map(|(j, n)| (n, j)).collect();
        lies.sort_by_key(|(n, j)| (std::cmp::Reverse(*n), *j));
        let lies: Vec<&str> = lies.iter().map(|x| groupes[x.1].nom.as_str()).filter(|n| *n != sans_sujet()).take(3).collect();
        if !lies.is_empty() {
            l.push(f!("Sert à : {}", "Used by: {}", lies.join(", ")));
        }
        // Un sujet sans décision ne parle que par ses notes : les premières sont alors résumées.
        let muet = g.essentielles() == 0;
        detail(mem, "", &g.notes, if muet && !peu { max.unwrap_or((60 / groupes.len()).clamp(2, 8)) } else { franc }, 110, muet || peu || max.is_some(), l);
        json.push(json!({"sujet": g.nom, "sert_a": lies, "notes": donnees(&g.notes)}));
    }
    let petits = &groupes[ouverts..];
    if !petits.is_empty() {
        let montres = part(petits.len(), 40);
        let reste = if petits.len() > montres { f!(" et {} autres", " and {} more", petits.len() - montres) } else { String::new() };
        l.push(String::new());
        let noms: Vec<String> = petits[..montres].iter().map(|g| if let [(_, n)] = g.notes[..] { format!("{} ({})", g.nom, bref(mem, "", n)) } else { format!("{} ({})", g.nom, g.notes.len()) }).collect();
        l.push(f!("Autres sujets : {}{reste}", "Other topics: {}{reste}", noms.join(" ; ")));
        json.extend(petits.iter().map(|g| json!({"sujet": g.nom, "notes": donnees(&g.notes)})));
    }
    json!(json)
}

/// Les projets reliés : pour chacun, ses sujets et ses décisions les plus citées.
fn projets(mem: &Memoire, max: Option<usize>, l: &mut Vec<String>) -> Resultat<Value> {
    let mut json = vec![];
    for p in mem.projets()? {
        l.push(String::new());
        let autre = match p.local() {
            Ok(Some(a)) => a,
            Ok(None) => { l.push(f!("## {} : pas de copie locale. {}", "## {}: no local copy. {}", p.nom, p.resume)); continue }
            Err(_) => { l.push(f!("## {} : ⚠ réglages illisibles", "## {}: ⚠ unreadable settings", p.nom)); continue }
        };
        let (mut notes, _) = en_vigueur(autre);
        let groupes = grouper(autre, &notes, "");
        ordonner(autre, &mut notes);
        l.push(f!("## {} ({} note(s)){}", "## {} ({} note(s)){}", p.nom, notes.len(), acces(autre)));
        let resume = if p.resume.is_empty() { but(autre) } else { p.resume.clone() };
        if !resume.is_empty() {
            l.push(resume);
        }
        let groupes: Vec<_> = groupes.iter().filter(|g| g.nom != sans_sujet()).collect();
        let montres = part(groupes.len(), 6);
        let reste = if groupes.len() > montres { f!(" et {} autres", " and {} more", groupes.len() - montres) } else { String::new() };
        l.push(f!("Sujets : {}{reste}", "Topics: {}{reste}", groupes[..montres].iter().map(|g| format!("{} ({})", g.nom, g.notes.len())).collect::<Vec<_>>().join(", ")));
        notes.retain(|x| x.0 != Sorte::Note);
        detail(autre, &format!("{}:", p.nom), &notes, max.unwrap_or(3), 110, false, l);
        json.push(json!({"projet": p.nom, "resume": p.resume, "sujets": groupes.iter().map(|g| &g.nom).collect::<Vec<_>>(), "notes": donnees(&notes)}));
    }
    let (noeuds, _) = themes_communs(mem, false)?;
    let mut communs: Vec<_> = noeuds.iter().filter(|x| x.1.len() > 1).collect();
    communs.sort_by_key(|x| std::cmp::Reverse(x.1.len()));
    if !communs.is_empty() {
        let montres = part(communs.len(), 12);
        let noms: Vec<String> = communs[..montres].iter().map(|(t, ps)| format!("{t} ({})", ps.keys().cloned().collect::<Vec<_>>().join(", "))).collect();
        l.push(String::new());
        l.push(f!("Thèmes communs : {}", "Shared themes: {}", noms.join(" ; ")));
    }
    Ok(json!(json))
}

fn acces(mem: &Memoire) -> String {
    match (mem.config.acces.is_empty(), mem.config.dehors) {
        (false, _) => f!(" · réservé à {}", " · reserved for {}", mem.config.acces.join(", ")),
        (true, true) => format!(" · {}", prive()),
        _ => String::new(),
    }
}

/// Un seul sujet, avec le résumé de chaque note. Depuis une couche, dans tous les projets qui le portent.
fn un_sujet(mem: &Memoire, demande: &str, max: Option<usize>, l: &mut Vec<String>) -> Resultat<Value> {
    let voulu = cle(demande.trim_matches('/'));
    let chemin = sans_accents(demande.trim_matches('/'));
    let (toutes, _) = en_vigueur(mem);
    let seules: BTreeSet<&str> = if voulu == cle(sans_sujet()) {
        grouper(mem, &toutes, "").iter().filter(|g| g.nom == sans_sujet()).flat_map(|g| g.notes.iter().map(|x| x.1.chemin.as_str())).collect()
    } else {
        BTreeSet::new()
    };
    let mut notes: Vec<_> = toutes.iter().filter(|(_, n)| {
        let theme = sans_accents(&n.theme);
        seules.contains(n.chemin.as_str()) || theme == chemin || theme.starts_with(&format!("{chemin}/")) || sujets_de(mem, n).iter().any(|s| cle(s) == voulu)
    }).copied().collect();
    let mut sortie = serde_json::Map::new();
    // Un sujet qui se partage bien en sujets voisins se lit par eux ; un registre d'un seul tenant se lit en entier.
    let partage = notes.len() > 60 && max.is_none() && grouper(mem, &notes, &voulu).first().is_some_and(|g| g.nom != sans_sujet() && g.notes.len() * 2 < notes.len());
    if partage {
        l.push(f!("{} : {} notes, rangées par sujet voisin", "{}: {} notes, grouped by neighbouring topic", demande, notes.len()));
        sortie.insert(mem.config.nom.clone(), par_sujet(mem, &notes, &voulu, max, l));
    } else if !notes.is_empty() {
        ordonner(mem, &mut notes);
        l.push(f!("{} : {} note(s)", "{}: {} note(s)", demande, notes.len()));
        detail(mem, "", &notes, max.unwrap_or(150), 160, true, l);
        sortie.insert(mem.config.nom.clone(), donnees(&notes));
    }
    if !mem.projets()?.is_empty() {
        let (noeuds, _) = themes_communs(mem, false)?;
        match trouver_theme(mem, &noeuds, demande) {
            Ok(theme) => for (nom, siennes) in &noeuds[&theme] {
                let Some(Ok(Some(autre))) = mem.projets()?.iter().find(|p| p.nom == *nom).map(|p| p.local()) else { continue };
                let vues: BTreeSet<&str> = siennes.iter().map(|n| n.chemin.as_str()).collect();
                let mut notes: Vec<_> = en_vigueur(autre).0.into_iter().filter(|(_, n)| vues.contains(n.chemin.as_str()) || (n.est_objet() && vues.contains(n.fichier()))).collect();
                ordonner(autre, &mut notes);
                l.push(String::new());
                l.push(f!("## {nom} ({} note(s)){}", "## {nom} ({} note(s)){}", notes.len(), acces(autre)));
                detail(autre, &format!("{nom}:"), &notes, max.unwrap_or(8), 160, true, l);
                sortie.insert(nom.clone(), donnees(&notes));
            },
            Err(e) if notes.is_empty() => return Err(match &projets_voisins(mem, demande)[..] {
                [] => e,
                noms => f!("{e}. Projet proche : {0}, à lire avec --projet {0}", "{e}. Close project: {0}, read it with --project {0}", noms[0]),
            }),
            Err(_) => {}
        }
    } else if notes.is_empty() {
        let groupes = grouper(mem, &toutes, "");
        let noms: Vec<String> = groupes.iter().map(|g| g.nom.clone()).collect();
        return Err(f!("Aucun sujet « {demande} ».{} Sujets : {}", "No topic “{demande}”.{} Topics: {}", proche(&voisins(demande, &noms, 3, 0.7)), noms[..part(noms.len(), 20)].join(", ")));
    }
    Ok(Value::Object(sortie))
}

pub fn vue(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    let max = d.a("max").then(|| d.max(1));
    let mut l = vec![];
    let json = if d.mots.is_empty() {
        let (notes, tues) = en_vigueur(mem);
        let but = but(mem);
        if !but.is_empty() {
            l.push(f!("But : {but}", "Goal: {but}"));
        }
        let sujets = par_sujet(mem, &notes, "", max, &mut l);
        let relies = projets(mem, max, &mut l)?;
        let douteuses: Vec<&str> = notes.iter().filter(|x| mem.en_doute(x.1)).map(|x| x.1.id.as_str()).collect();
        l.push(String::new());
        if !douteuses.is_empty() {
            let montrees = part(douteuses.len(), 8);
            let reste = if douteuses.len() > montrees { f!(" et {} autres", " and {} more", douteuses.len() - montrees) } else { String::new() };
            l.push(f!("⚠ À revérifier avant de s'y fier : {}{reste}", "⚠ To check again before relying on it: {}{reste}", douteuses[..montrees].join(", ")));
        }
        let attente = mem.notes.iter().filter(|n| n.statut() == "propose" && mem.config.genre(&n.genre()).is_some_and(|g| g.humain)).count();
        if attente > 0 {
            l.push(f!("À valider par un humain : {attente} note(s), « memoire liste --statut propose ».", "Waiting for a human's approval: {attente} note(s), “memoire list --status proposed”."));
        }
        if !tues.is_empty() {
            l.push(f!("Laissé de côté : {}.", "Left out: {}.", tues.join(", ")));
        }
        l.extend(crate::carte::en_une_ligne(mem));
        l.push(if mem.projets()?.is_empty() {
            t!("Un sujet en entier : memoire vue <sujet>. Une note : memoire fiche <note>.", "One topic in full: memoire overview <topic>. One note: memoire card <note>.").into()
        } else {
            t!("Un projet : memoire --projet <nom> vue. Un thème dans tous les projets : memoire vue <thème>.", "One project: memoire --project <name> overview. One theme across projects: memoire overview <theme>.").into()
        });
        json!({"but": but, "sujets": sujets, "projets": relies, "a_revoir": douteuses, "a_valider": attente})
    } else {
        un_sujet(mem, &d.mots.join(" "), max, &mut l)?
    };
    let texte = l.join("\n");
    let tete = f!("Vue de {}, environ {} tokens", "Overview of {}, about {} tokens", mem.config.nom, tokens(&texte));
    montrer(s, d, json, format!("{tete}\n{}", texte.trim_start()));
    Ok(())
}
