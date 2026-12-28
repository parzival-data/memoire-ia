//! La recherche large : après une décision, les notes qu'elle rend fausses n'emploient pas ses mots.
//! On cherche beaucoup de mots voisins à la fois, et chaque note qui en emploie un seul se montre en une ligne.

use crate::memoire::{Memoire, en_parallele};
use crate::note::Note;
use crate::texte::{court, familles, termes};
use std::collections::BTreeSet;

pub struct Ligne<'a> {
    pub note: &'a Note,
    pub ligne: usize,
    pub texte: String,
}

/// Les notes en vigueur qui emploient au moins un de ces mots, celles qui en réunissent le plus de rares d'abord. Chacune avec sa ligne la plus proche.
/// Le journal raconte le passé : une décision nouvelle ne le rend pas faux.
pub fn chercher<'a>(mem: &'a Memoire, demande: &str) -> Vec<Ligne<'a>> {
    let voulus: Vec<BTreeSet<String>> = termes(demande).into_iter().filter(|t| t.chars().count() > 2).collect::<BTreeSet<_>>().into_iter()
        .map(|t| familles(&t)).collect();
    let notes: Vec<&Note> = mem.notes.iter().filter(|n| !n.finie() && !n.est_objet() && !mem.est_journal(n)).collect();
    // Pour chaque note, ses lignes qui emploient un mot voulu, et lesquels.
    let lues: Vec<Vec<(usize, Vec<usize>)>> = en_parallele(&notes, |n| {
        n.cherchable().split('\n').enumerate().filter_map(|(i, l)| {
            let siens: BTreeSet<String> = termes(l).iter().flat_map(|t| familles(t)).collect();
            let vus: Vec<usize> = (0..voulus.len()).filter(|k| !voulus[*k].is_disjoint(&siens)).collect();
            (!vus.is_empty()).then_some((i + 1, vus))
        }).collect()
    });
    let poids: Vec<f64> = (0..voulus.len()).map(|k| {
        let dans = lues.iter().filter(|l| l.iter().any(|x| x.1.contains(&k))).count();
        (1.0 + notes.len() as f64 / (dans + 1) as f64).ln()
    }).collect();
    let valeur = |vus: &BTreeSet<usize>| vus.iter().map(|k| poids[*k]).sum::<f64>();
    let mut l: Vec<(f64, Ligne)> = notes.iter().zip(&lues).filter(|x| !x.1.is_empty()).map(|(n, lignes)| {
        let tous: BTreeSet<usize> = lignes.iter().flat_map(|x| x.1.iter().copied()).collect();
        // Une phrase du texte dit plus que l'en-tête, à mots égaux.
        let (ligne, _) = lignes.iter().map(|(i, vus)| (*i, valeur(&vus.iter().copied().collect()) + if *i > n.corps { 0.01 } else { 0.0 }))
            .fold((0, f64::MIN), |a, b| if b.1 > a.1 { b } else { a });
        // Le nom de la note est déjà son titre : à sa place, le résumé en dit plus.
        let texte = n.cherchable().split('\n').nth(ligne - 1).map(str::trim).filter(|l| ligne > n.corps && !l.starts_with("# ")).unwrap_or(&n.resume);
        (valeur(&tous), Ligne { note: n, ligne, texte: court(texte.trim_start_matches(['-', '*', '>', '#', ' ']), 150) })
    }).collect();
    l.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.note.chemin.cmp(&b.1.note.chemin)));
    l.into_iter().map(|x| x.1).collect()
}
