//! Une règle ou une décision vient d'être posée : quels textes en parlent, et risquent de dire encore l'ancienne version ?
//!
//! Rien n'est corrigé ici. L'outil donne les passages, l'IA propose le texte, l'humain tranche.

use crate::memoire::{Memoire, externe};
use crate::note::{Note, lire_texte};
use crate::texte::{court, espaces_simples, termes};
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::LazyLock;

pub struct Passage {
    pub chemin: String,
    pub ligne: usize,
    pub extrait: String,
    /// Un texte de travail se corrige tout de suite. Une décision, une règle ou un document du projet attend l'humain.
    pub libre: bool,
}

/// Au-delà, la liste ne serait plus lue.
const MONTRES: usize = 5;

/// Une décision ou une règle, encore en vigueur ou proposée.
pub fn engage(mem: &Memoire, n: &Note) -> bool {
    ["decision", "regle"].contains(&mem.config.sens_genre(n).as_str()) && !n.finie()
}

/// Les passages qui parlent du même sujet que cette note, les plus proches d'abord, et le nombre de textes laissés de côté.
pub fn parlent_aussi(mem: &Memoire, n: &Note) -> (Vec<Passage>, usize) {
    if !mem.config.documents {
        return (vec![], 0);
    }
    // Le résumé posé par `nouveau` en attendant le vrai ne dit rien du sujet.
    let resume = if ["À COMPLÉTER", "TO COMPLETE"].iter().any(|x| n.resume.starts_with(x)) { "" } else { n.resume.as_str() };
    let voulus: BTreeSet<String> = termes(&format!("{} {resume}", n.titre)).into_iter().filter(|t| t.chars().count() > 2).collect();
    // Les notes liées sont déjà signalées, et l'ancienne version sera marquée remplacée.
    let mut exclues: BTreeSet<&str> = BTreeSet::from([n.fichier()]);
    exclues.extend(mem.entrants(n).iter().filter(|e| e.0 == "depend_de").map(|e| mem.notes[e.1].fichier()));
    exclues.extend(["remplace", "depend_de"].iter().flat_map(|r| n.relation(r)).filter_map(|x| mem.amont(n, x)).map(Note::fichier));
    let mut textes: Vec<(&str, String, bool)> = mem.actives().into_iter()
        .filter(|x| !x.est_objet() && !x.finie() && !exclues.contains(x.chemin.as_str()) && !mem.est_journal(x))
        .map(|x| (x.chemin.as_str(), x.texte.clone(), !mem.config.genre(&x.genre()).is_some_and(|g| g.humain))).collect();
    // Les règles posées par l'outil dans AGENTS.md ne parlent pas du projet : seules les autres lignes comptent.
    let posees = REGLES.map(crate::installation::modele).join("\n");
    let presentations = presentations(mem);
    textes.extend(presentations.iter().filter(|f| !exclues.contains(f.as_str())).filter_map(|f| {
        let lu = lire_texte(&mem.racine.join(f)).ok()?;
        let sien: Vec<&str> = lu.lines().map(|l| if !f.ends_with("README.md") && posees.contains(l) { "" } else { l }).collect();
        Some((f.as_str(), sien.join("\n"), f == "ETAT.md"))
    }));
    let lignes: Vec<(usize, usize, &str, BTreeSet<String>)> = textes.iter().enumerate().flat_map(|(i, x)| {
        // L'en-tête compte pour son résumé, le reste ligne par ligne.
        x.1.lines().enumerate().filter(|(_, l)| l.trim().len() > 12 && !l.trim_start().starts_with('`')).map(move |(k, l)| (i, k + 1, l))
    }).map(|(i, k, l)| (i, k, l, termes(l).into_iter().collect::<BTreeSet<_>>())).filter(|x| !x.3.is_disjoint(&voulus)).collect();
    // Un mot que presque tous les textes emploient ne dit pas le sujet.
    let mut dans: HashMap<&str, BTreeSet<usize>> = HashMap::new();
    for (i, _, _, mots) in &lignes {
        for m in mots.intersection(&voulus) {
            dans.entry(m).or_default().insert(*i);
        }
    }
    let nombre = textes.len() as f64;
    let poids = |m: &String| (1.0 + nombre / (dans.get(m.as_str()).map_or(0, BTreeSet::len) as f64 + 0.5)).ln();
    // Un mot que personne n'emploie est la nouveauté elle-même : il ne doit pas éloigner les textes qui disent l'ancienne version.
    let total: f64 = voulus.iter().filter(|m| dans.contains_key(m.as_str())).map(poids).sum();
    let mut meilleurs: BTreeMap<usize, (f64, usize, &str)> = BTreeMap::new();
    for (i, k, l, mots) in &lignes {
        let communs: Vec<&String> = mots.intersection(&voulus).collect();
        let note = communs.iter().map(|m| poids(m)).sum::<f64>() / total;
        if (communs.len() >= 3.min(voulus.len()) && note >= 0.4 || communs.len() == 2 && note >= 0.6) && meilleurs.get(i).is_none_or(|x| x.0 < note) {
            meilleurs.insert(*i, (note, *k, l));
        }
    }
    let mut tri: Vec<(usize, (f64, usize, &str))> = meilleurs.into_iter().collect();
    tri.sort_by(|a, b| b.1.0.total_cmp(&a.1.0).then(a.0.cmp(&b.0)));
    // Loin derrière le premier, un passage n'a en commun que des mots du projet.
    let seuil = tri.first().map_or(0.0, |x| x.1.0 * 0.6);
    tri.retain(|x| x.1.0 >= seuil);
    let reste = tri.len().saturating_sub(MONTRES);
    (tri.into_iter().take(MONTRES).map(|(i, (_, ligne, l))| Passage {
        chemin: textes[i].0.to_string(), ligne, libre: textes[i].2,
        extrait: court(espaces_simples(l).trim_start_matches(['#', '-', '*', '>', '|', ' ']), 110),
    }).collect(), reste)
}

const REGLES: [&str; 1] = ["AGENTS.md"];

/// Les conclusions qu'une note nouvelle peut remettre en cause : même sujet, et des mots communs avec elles ou avec leurs sources.
/// Aucun lien ne peut le dire, puisque la note n'existait pas quand ils ont été écrits.
pub fn conclusions_proches<'a>(mem: &'a Memoire, n: &Note) -> Vec<&'a Note> {
    let mots = |x: &Note| -> BTreeSet<String> { termes(&format!("{} {}", x.titre, x.resume)).into_iter().filter(|t| t.chars().count() > 2).collect() };
    let plats = |x: &Note| -> BTreeSet<String> { x.sujets().iter().map(|s| crate::texte::sans_accents(s)).collect() };
    let (sujets, voulus) = (plats(n), mots(n));
    if !mem.config.documents || sujets.is_empty() || n.finie() || n.est_objet() || mem.est_journal(n) {
        return vec![];
    }
    let liees: BTreeSet<&str> = n.relations.iter().flat_map(|r| r.cibles.iter()).filter_map(|x| mem.amont(n, x)).map(|x| x.chemin.as_str())
        .chain(mem.entrants(n).iter().map(|e| mem.notes[e.1].chemin.as_str())).collect();
    let mut l: Vec<(usize, &Note)> = mem.actives().into_iter()
        .filter(|x| x.chemin != n.chemin && !x.finie() && !x.est_objet() && !liees.contains(x.chemin.as_str()) && !plats(x).is_disjoint(&sujets)).filter_map(|x| {
            let sources: Vec<&Note> = x.relation("depend_de").filter_map(|s| mem.amont(x, s)).collect();
            let siens: BTreeSet<String> = sources.iter().flat_map(|s| mots(s)).chain(mots(x)).collect();
            let communs = siens.intersection(&voulus).count();
            (!sources.is_empty() && communs >= 3).then_some((communs, x))
        }).collect();
    l.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.chemin.cmp(&b.1.chemin)));
    l.into_iter().take(3).map(|x| x.1).collect()
}

/// Les textes lus par les humains et les IA sans être des notes : ceux de la racine, et le README de chaque dossier.
fn presentations(mem: &Memoire) -> Vec<String> {
    let mut l: Vec<String> = ["README.md", "ETAT.md", "AGENTS.md", "CLAUDE.md"].map(String::from).into();
    if let Ok(t) = crate::git(&mem.racine, &["ls-files", "-co", "--exclude-standard", "--", "*README.md", "*AGENTS.md"]) {
        l.extend(t.lines().filter(|f| f.contains('/') && !mem.notes.iter().any(|n| n.chemin == *f)).map(String::from));
    }
    l
}

/// « - docs/guide.md:12 (attend l'accord) : L'inscription est ouverte à 18 ans. »
pub fn dire((passages, reste): &(Vec<Passage>, usize)) -> Vec<String> {
    let suite = (*reste > 0).then(|| f!("- et {reste} autres textes proches. Des cas particuliers ? Demande à l'humain si la nouvelle règle vaut aussi pour eux, avant de les changer", "- and {reste} other close texts. Special cases? Ask the human whether the new rule also applies to them, before changing them"));
    passages.iter().map(|p| {
        let attend = if p.libre { "" } else { t!(" (attend l'accord)", " (needs approval)") };
        f!("- {}:{}{attend} : {}", "- {}:{}{attend}: {}", p.chemin, p.ligne, p.extrait)
    }).chain(suite).collect()
}

/// Les notes citées juste après « grâce à », « tant que »… sans être déclarées dans `depend_de` : leur changement passerait inaperçu.
pub fn dependances_ecrites(mem: &Memoire, n: &Note) -> Vec<String> {
    static APPUI: LazyLock<Regex> = LazyLock::new(|| Regex::new(
        r"(?i)\b(?:grâce (?:à|au|aux)|tant que|à condition que|financée?s? par|repose(?:nt)? sur|dépend(?:ent)? d[eu]s?|thanks to|as long as|provided that|funded by|relies on|depends? on)\b([^.\n\[]{0,60})\[\[([^\]|\n]+)").unwrap());
    let declarees: BTreeSet<&str> = ["depend_de", "remplace"].iter().flat_map(|r| n.relation(r)).filter_map(|x| mem.amont(n, x)).map(|x| x.chemin.as_str()).collect();
    let mut sortie: Vec<String> = vec![];
    for c in APPUI.captures_iter(&n.texte) {
        let nom = c[2].trim().to_string();
        let connue = if externe(&nom) { n.relation("depend_de").any(|x| *x == nom) } else { mem.amont(n, &nom).is_none_or(|a| declarees.contains(a.chemin.as_str()) || a.chemin == n.chemin) };
        if !connue && !sortie.contains(&nom) {
            sortie.push(nom);
        }
    }
    sortie
}
