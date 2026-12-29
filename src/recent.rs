//! Ce que le journal dit de plus récent qu'une règle, d'après le journal lui-même.
//!
//! Un compte rendu dément une règle avec d'autres mots qu'elle : les comparer mot à mot en manque la moitié.
//! Celui qui l'écrit, lui, sait quelle règle il touche. Il le note une fois, en clair :
//! « Touche [[regle]] : ce qui change », ou « Aucune règle trouvée ». Un simple [[lien]] compte aussi.

use crate::memoire::{Memoire, Trouvaille};
use crate::note::Note;
use crate::propager;
use crate::texte::{court, date_en_tete, sans_accents, termes};
use chrono::NaiveDate;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::LazyLock;

/// Combien de lignes accompagnent la règle qui répond, et chaque autre.
const POUR_LA_REPONSE: usize = 2;
const POUR_UNE_AUTRE: usize = 1;
/// Combien de règles on montre en entier à qui écrit un compte rendu, et combien par leur nom.
const REGLES_DITES: usize = 100;

static TOUCHE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\s>*_-]*(?i:touche|affects)\b[\s*_:]*((?:\[\[[^\]]+\]\][\s,]*(?:et\b|and\b)?\s*)+)[\s*_:.]*(.*)$").unwrap());
static AUCUNE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^[\s>*_-]*(?:aucune r[èe]gle trouv(?:é|e)e|ne touche aucune r[èe]gle|no rule found|affects no rule)\b").unwrap());
static LIEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\[([^\]|]+)[^\]]*\]\]").unwrap());
static RAISON: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(raisons?|parce que|car|puisque|a cause|faute de|tant que|because|reasons?|since|due to|as long as)\b").unwrap());

/// Ce qu'un compte rendu dit d'une règle.
pub struct Dit<'a> {
    pub note: &'a Note,
    pub ligne: usize,
    pub texte: String,
    /// Vrai si le compte rendu dit la toucher, faux s'il la cite seulement.
    touche: bool,
}

/// Ce que le journal ajoute à une recherche.
#[derive(Default)]
pub struct Recentes {
    /// Pour chaque règle montrée, les lignes qui la visent, et combien d'autres.
    pub par_note: HashMap<usize, (Vec<Trouvaille>, usize)>,
    /// Les comptes rendus les plus proches de la demande, par leurs mots.
    pub demande: Vec<Trouvaille>,
    /// Les comptes rendus qui emploient un mot demandé et ne sont pas montrés.
    pub autres: usize,
}

impl Recentes {
    pub fn vide(&self) -> bool {
        self.par_note.is_empty() && self.demande.is_empty()
    }
    pub fn toutes(&self) -> impl Iterator<Item = &Trouvaille> {
        self.par_note.values().flat_map(|x| &x.0).chain(&self.demande)
    }
}

/// Une règle en vigueur, ou une idée refusée : si la raison du refus tombe, elle peut revenir.
fn visable(mem: &Memoire, n: &Note) -> bool {
    propager::engage(mem, n) || n.statut() == "refuse" && ["decision", "regle"].contains(&mem.config.sens_genre(n).as_str())
}

pub fn date(n: &Note) -> Option<NaiveDate> {
    n.maj().or_else(|| date_en_tete(&n.id).map(|d| d.0))
}

/// Les lignes où un compte rendu répond sur les règles qu'il touche.
fn reponses(n: &Note) -> Vec<&str> {
    n.cherchable().split('\n').skip(n.corps).filter(|l| TOUCHE.is_match(l) || AUCUNE.is_match(l)).collect()
}

/// La place d'une note dans ce projet. Un compte rendu d'une couche peut citer la règle d'un autre projet, parfois sous le même chemin.
fn place(mem: &Memoire, n: &Note) -> Option<usize> {
    mem.par_chemin.get(&n.chemin).copied().filter(|i| std::ptr::eq(&mem.notes[*i], n))
}

/// Vrai si quelqu'un a dit quelles règles ce compte rendu touche.
pub fn examine(n: &Note) -> bool {
    !reponses(n).is_empty()
}

/// Tous les liens du journal vers des règles en vigueur, par règle : celles qu'il dit toucher d'abord, puis les plus récentes.
/// Une autre note cite des règles à tout propos : chez elle, seul « Touche [[regle]] » compte.
pub fn liens(mem: &Memoire) -> HashMap<usize, Vec<Dit<'_>>> {
    let mut l: HashMap<usize, Vec<Dit>> = HashMap::new();
    for n in mem.notes.iter().filter(|n| (!n.est_objet() || n.entree) && !n.modele_a_remplir()) {
        let journal = mem.est_journal(n) && !n.est_objet();
        let debut = n.ligne.max(1); // une entrée de registre commence au milieu de son fichier
        if !journal && n.finie() {
            continue;
        }
        for (i, ligne) in n.cherchable().split('\n').enumerate().skip(n.corps).filter(|(_, l)| l.contains("[[")) {
            let marque = TOUCHE.captures(ligne);
            if !journal && marque.is_none() {
                continue;
            }
            let (visees, dit) = marque.as_ref().map_or((ligne, ""), |c| (c.get(1).unwrap().as_str(), c.get(2).unwrap().as_str()));
            let texte = match (&marque, dit.is_empty()) {
                (Some(_), true) => &n.resume,
                (Some(_), false) => dit,
                (None, _) => ligne.trim().trim_start_matches(['-', '*', '>', ' ']),
            };
            for c in LIEN.captures_iter(visees) {
                let Some(regle) = mem.amont(n, &c[1]).filter(|r| visable(mem, r) && r.chemin != n.chemin) else { continue };
                // Citer une règle le jour où on l'écrit ne dit rien de neuf. Dire qu'on la touche, si.
                let recente = date(n).is_none_or(|d| date(regle).is_none_or(|a| if marque.is_some() { d >= a } else { d > a }));
                let Some(i_regle) = place(mem, regle) else { continue };
                let siens = l.entry(i_regle).or_default();
                if recente && !siens.iter().any(|x| x.note.chemin == n.chemin && x.ligne == i + debut) {
                    siens.push(Dit { note: n, ligne: i + debut, texte: court(texte, 200), touche: marque.is_some() });
                }
            }
        }
    }
    l.retain(|_, x| !x.is_empty());
    for x in l.values_mut() {
        x.sort_by(|a, b| b.touche.cmp(&a.touche).then(date(b.note).cmp(&date(a.note))).then_with(|| a.note.chemin.cmp(&b.note.chemin)).then(a.ligne.cmp(&b.ligne)));
    }
    l
}

fn montrer(mem: &Memoire, l: &[Dit], max: usize) -> (Vec<Trouvaille>, usize) {
    let montres = l.iter().take(max).map(|x| Trouvaille { note: mem.par_chemin[&x.note.chemin], rang: 0, score: 0.0, ligne: x.ligne, section: String::new(), extrait: x.texte.clone(), aussi: vec![] }).collect();
    (montres, l.len().saturating_sub(max))
}

/// Ce que le journal dit de cette seule règle, pour qui l'ouvre.
pub fn sur(mem: &Memoire, n: &Note) -> (Vec<Trouvaille>, usize) {
    let Some(i) = place(mem, n).filter(|_| visable(mem, n)) else { return Default::default() };
    liens(mem).get(&i).map_or(Default::default(), |l| montrer(mem, l, 5))
}

/// Les lignes du journal qui visent chaque règle trouvée, la meilleure d'abord.
pub fn sous_les_regles(mem: &Memoire, trouvees: &[&Note]) -> HashMap<usize, (Vec<Trouvaille>, usize)> {
    let liens = liens(mem);
    trouvees.iter().filter(|n| visable(mem, n)).filter_map(|n| place(mem, n)).enumerate()
        .filter_map(|(place, i)| Some((i, montrer(mem, liens.get(&i)?, if place == 0 { POUR_LA_REPONSE } else { POUR_UNE_AUTRE })))).collect()
}

/// Les règles dont un compte rendu dit, depuis leur dernière relecture, que quelque chose a changé.
pub fn touchees(mem: &Memoire) -> Vec<(&Note, &Note)> {
    let mut l: Vec<(&Note, &Note)> = liens(mem).into_iter().filter_map(|(i, dits)| {
        let regle = &mem.notes[i];
        let recent = dits.into_iter().filter(|x| x.touche).map(|x| x.note).find(|n| date(n) > regle.vue().max(date(regle)))?;
        Some((regle, recent))
    }).collect();
    l.sort_by(|a, b| a.0.chemin.cmp(&b.0.chemin));
    l
}

/// La raison d'une règle, si son texte la donne.
fn raison(n: &Note) -> String {
    n.cherchable().split('\n').skip(n.corps).find(|l| !l.starts_with('#') && RAISON.is_match(&sans_accents(l))).map_or(String::new(), |l| court(l.trim(), 140))
}

/// Les règles que ces comptes rendus peuvent toucher, à montrer à celui qui vient de les écrire : les plus proches avec leur raison, les autres par leur nom.
/// Vide si le projet n'en a aucune d'antérieure.
pub fn a_rapprocher(mem: &Memoire, rendus: &[&Note]) -> Vec<String> {
    let mots = |x: &Note| termes(x.cherchable()).into_iter().filter(|t| t.chars().count() > 2).collect::<BTreeSet<String>>();
    let siens: BTreeSet<String> = rendus.iter().flat_map(|n| mots(n)).collect();
    // Sans date, il peut parler de toutes.
    let jusqu_a = rendus.iter().map(|n| date(n).unwrap_or(NaiveDate::MAX)).max();
    let regles: Vec<(&Note, BTreeSet<String>)> = mem.notes.iter()
        .filter(|r| visable(mem, r) && mem.dictee_a_la_place(r).is_none() && (r.statut() != "propose" || !r.champs.texte("decide_par").is_empty()) && date(r).is_none_or(|a| jusqu_a.is_none_or(|d| a <= d)))
        .map(|r| (r, mots(r))).collect();
    let mut dans: BTreeMap<&str, usize> = BTreeMap::new();
    regles.iter().flat_map(|r| &r.1).for_each(|m| *dans.entry(m).or_default() += 1);
    let mut l: Vec<(f64, &Note)> = regles.iter().map(|(r, m)| (m.intersection(&siens).map(|m| (1.0 + regles.len() as f64 / dans[m.as_str()] as f64).ln()).sum(), *r)).collect();
    l.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.chemin.cmp(&b.1.chemin)));
    let mut sortie: Vec<String> = l.iter().take(REGLES_DITES).map(|(_, r)| {
        let raison = raison(r);
        let raison = if raison.is_empty() || r.resume.contains(&raison) { String::new() } else { format!(" ({raison})") };
        let refusee = if r.statut() == "refuse" { t!("idée refusée : ", "rejected idea: ") } else { "" };
        f!("- [[{}]] : {refusee}{}{raison}", "- [[{}]]: {refusee}{}{raison}", r.id, court(&r.resume, 140))
    }).collect();
    if l.len() > REGLES_DITES {
        sortie.push(f!("({} autres, dont les mots sont plus éloignés : « memoire liste --type decision --max {} »)", "({} others, whose words are less close: “memoire list --type decision --max {}”)", l.len() - REGLES_DITES, l.len()));
    }
    sortie
}

/// Vrai si ce compte rendu a grandi depuis `ancien` sans que personne n'ait dit ce que la suite touche.
pub fn suite_non_examinee(n: &Note, ancien: Option<&Note>) -> bool {
    !examine(n) || ancien.is_some_and(|a| examine(a) && reponses(a) == reponses(n) && a.cherchable().split('\n').skip(a.corps).count() < n.cherchable().split('\n').skip(n.corps).count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_reponse_d_un_compte_rendu_se_lit_sous_plusieurs_formes() {
        for (ligne, cibles, dit) in [
            ("Touche [[a]] : le mildiou est revenu.", "[[a]]", "le mildiou est revenu."),
            ("- **Touche [[a]] et [[b]]** : rien n'est livré", "[[a]] et [[b]]", "rien n'est livré"),
            ("* Affects [[a]], [[b]]: gone", "[[a]], [[b]]", "gone"),
            ("touche [[a|la règle]]", "[[a|la règle]]", ""),
        ] {
            let c = TOUCHE.captures(ligne).unwrap_or_else(|| panic!("{ligne}"));
            assert_eq!((c[1].trim(), &c[2]), (cibles, dit), "{ligne}");
        }
        assert!(!TOUCHE.is_match("On touche [[a]]") && !TOUCHE.is_match("Touche pas à ça"));
        assert!(AUCUNE.is_match("- Ne touche aucune règle.") && AUCUNE.is_match("Aucune règle trouvée.") && AUCUNE.is_match("No rule found.") && AUCUNE.is_match("Affects no rule"));
    }
}
