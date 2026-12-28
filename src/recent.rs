//! Ce que le journal dit de plus récent qu'une règle.
//!
//! Un compte rendu parle de tout, et rarement avec les mots de la règle qu'il dément : il touche sa raison.
//! Chaque phrase du journal est donc comparée à chaque règle, et se montre à côté de celle qu'elle touche le plus.
//! Rien n'est écarté en silence : ce qui n'est pas montré est compté.

use crate::memoire::{Memoire, Trouvaille, en_parallele};
use crate::note::Note;
use crate::propager::engage;
use crate::texte::{court, date_en_tete, famille, sans_accents, termes};
use chrono::NaiveDate;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::LazyLock;

type Mots = BTreeSet<String>;

/// Combien de phrases accompagnent la note qui répond, chaque autre règle montrée, et la demande elle-même.
pub const POUR_LA_REPONSE: usize = 2;
const POUR_UNE_AUTRE: usize = 1;
const POUR_LA_DEMANDE: usize = 3;

/// La raison d'une règle : c'est elle qu'un fait nouveau fait tomber.
static RAISON: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(raisons?|parce que|car|puisque|a cause|faute de|tant que|because|reasons?|since|due to|as long as)\b").unwrap());
/// Une date commune ne rapproche pas deux textes.
static MOIS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(janvi|fevri|mars$|avril|mai$|juin|juill|aout|septemb|octob|novemb|decemb|januar|februar|march$|april|may$|june?$|july?$|jul[iy]|august)").unwrap());
/// Des mots qui lient une phrase ou comptent une durée, dans les deux langues : les partager ne dit rien du sujet. Après `termes`, donc sans pluriel ni e final.
const LIAISONS: &str = " jusqu lorsqu puisqu parc car donc alor ainsi aussi encor deja mem tout tou toutes aucun autr chaqu entre sous sans ver chez dont ou quand \
depui avant apr pendant apre ete etre est sont ont avoir avait etait sera fait fair faut peut peuvent doit doiv cel cela celui leur notr votr mon ton lui ell \
tre peu beaucoup moin trop bien plusieur quelqu rien person seul seulement maintenant desormai \
raison because reason since until with without from for are was were been has have had will would can could must should may not but only also now then than \
they them their our your his her its this that these those there here when where which who what how all any each every some more most very into onto over under about \
after befor again ";
/// « Deux heures » et « six minutes » parlent toutes deux d'une durée : un rapport, mais faible.
const UNITES: [(&str, &str); 2] = [("#temps", " jour semain moi anne an heur minut second day week month year hour minut "), ("#argent", " euro dollar centim cent ")];
static PHRASES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[.!?;] ").unwrap());

struct Phrase<'a> {
    note: &'a Note,
    ligne: usize,
    texte: String,
    mots: Mots,
}

/// Une règle, ou la première note trouvée : ses mots, et ceux de sa raison.
struct Regle {
    mots: Mots,
    raison: Mots,
}

/// Le journal découpé en phrases, prêt à être comparé.
pub struct Journal<'a> {
    mem: &'a Memoire,
    phrases: Vec<Phrase<'a>>,
    raretes: HashMap<String, f64>,
    regles: Vec<(&'a str, Regle)>,
    /// Pour chaque mot, les règles qui l'emploient, et si c'est dans leur raison.
    par_mot: HashMap<String, Vec<(usize, bool)>>,
}

/// Ce que le journal ajoute à une recherche.
#[derive(Default)]
pub struct Recentes {
    /// Pour chaque note montrée, les phrases qui la touchent.
    pub par_note: HashMap<usize, Vec<Trouvaille>>,
    /// Les phrases qui touchent la demande, sans toucher surtout une note montrée.
    pub demande: Vec<Trouvaille>,
    /// Les comptes rendus qui emploient un mot demandé et ne sont pas montrés.
    pub autres: usize,
}

impl Recentes {
    pub fn vide(&self) -> bool {
        self.par_note.is_empty() && self.demande.is_empty()
    }
    pub fn toutes(&self) -> impl Iterator<Item = &Trouvaille> {
        self.par_note.values().flatten().chain(&self.demande)
    }
}

/// « livrer » et « livraisons » se rapprochent, « surveiller » et « surveillance » aussi.
fn cle(terme: &str) -> String {
    if let Some(u) = UNITES.iter().find(|u| u.1.contains(&format!(" {terme} "))) {
        return u.0.into();
    }
    famille(terme).unwrap_or(terme.into()).chars().take(7).collect()
}

fn cles(l: Vec<String>) -> Mots {
    l.iter().filter(|t| t.chars().count() > 2 && !t.starts_with('~') && !t.chars().any(|c| c.is_ascii_digit()) && !MOIS.is_match(t) && !LIAISONS.contains(&format!(" {t} "))).map(|t| cle(t)).collect()
}

fn date(n: &Note) -> Option<NaiveDate> {
    n.maj().or_else(|| date_en_tete(&n.id).map(|d| d.0))
}

fn corps(n: &Note) -> impl Iterator<Item = (usize, &str)> {
    n.cherchable().split('\n').enumerate().skip(if n.est_objet() { 0 } else { n.corps }).filter(|(_, l)| !l.starts_with("# "))
}

fn mots_de(n: &Note) -> Mots {
    cles([n.tete(), n.milieu(), corps(n).flat_map(|x| termes(x.1)).collect()].concat())
}

/// Les phrases d'un compte rendu, chacune avec sa ligne, et son résumé s'il est écrit.
fn phrases(n: &Note) -> Vec<Phrase<'_>> {
    let resume = n.cherchable().split('\n').take(n.corps).position(|l| l.starts_with("resume")).unwrap_or(0);
    corps(n).filter(|(_, l)| !crate::objet::separateur(l)).flat_map(|(i, l)| PHRASES.split(l).map(move |p| (i, p.trim().trim_start_matches(['-', '*', '>', ' ']).to_string())))
        .chain(n.resume_ecrit.then(|| (resume, n.resume.clone()))).filter(|x| !x.1.is_empty())
        .map(|(i, texte)| Phrase { note: n, ligne: i + 1 + n.ligne.saturating_sub(1), mots: cles(termes(&texte)), texte }).collect()
}

impl<'a> Journal<'a> {
    /// Rien si le projet ne tient pas de journal plus récent que la plus ancienne de ces notes.
    pub fn lire(mem: &'a Memoire, notes: &[&Note], montrees: &HashSet<&str>) -> Option<Journal<'a>> {
        let depuis = notes.iter().map(|n| date(n)).min()?;
        let recentes: Vec<&Note> = mem.notes.iter().filter(|x| mem.est_journal(x) && !x.est_objet() && !montrees.contains(x.chemin.as_str()) && plus_recente(date(x), depuis)).collect();
        if recentes.is_empty() {
            return None;
        }
        let phrases: Vec<Phrase> = en_parallele(&recentes, |x| phrases(x)).into_iter().flatten().collect();
        let notes: Vec<&Note> = mem.notes.iter().filter(|x| !x.est_objet() && !mem.est_journal(x)).collect();
        let lues = en_parallele(&notes, |x| mots_de(x));
        // Une phrase recopiée dans dix comptes rendus ne rend pas ses mots courants : elle compte une fois.
        let distinctes: BTreeMap<&str, &Mots> = phrases.iter().map(|x| (x.texte.as_str(), &x.mots)).collect();
        let mut vus: HashMap<&String, usize> = HashMap::new();
        lues.iter().chain(distinctes.values().copied()).flatten().for_each(|m| *vus.entry(m).or_default() += 1);
        let nombre = (lues.len() + distinctes.len()) as f64;
        // Au carré : un mot que presque personne d'autre n'emploie, comme « mildiou », vaut plus que trois mots de tous les jours.
        let raretes = vus.into_iter().map(|(m, dans)| (m.clone(), (1.0 + (nombre - dans as f64 + 0.5) / (dans as f64 + 0.5)).ln().powi(2))).collect();
        let regles: Vec<(&str, Regle)> = mem.notes.iter().filter(|n| engage(mem, n)).map(|n| (n.chemin.as_str(), Regle::lire(n))).collect();
        let mut par_mot: HashMap<String, Vec<(usize, bool)>> = HashMap::new();
        for (i, (_, r)) in regles.iter().enumerate() {
            r.mots.iter().for_each(|m| par_mot.entry(m.clone()).or_default().push((i, r.raison.contains(m))));
        }
        Some(Journal { mem, phrases, raretes, regles, par_mot })
    }

    fn commun(&self, siens: &Mots, tous: &Mots, raison: &Mots) -> f64 {
        siens.iter().filter(|m| tous.contains(*m)).map(|m| self.poids(m, raison.contains(m))).sum()
    }

    fn poids(&self, mot: &str, dans_la_raison: bool) -> f64 {
        self.raretes.get(mot).copied().unwrap_or(0.0) * if mot.starts_with('#') { 0.3 } else if dans_la_raison { 3.0 } else { 1.0 }
    }

    /// Ce que cette phrase a de commun avec la règle, autre que `sauf`, qu'elle touche le plus.
    fn ailleurs(&self, siens: &Mots, sauf: &str) -> f64 {
        let mut sommes: HashMap<usize, f64> = HashMap::new();
        for m in siens {
            let (simple, raison) = (self.poids(m, false), self.poids(m, true));
            for (i, dans) in self.par_mot.get(m).into_iter().flatten() {
                *sommes.entry(*i).or_default() += if *dans { raison } else { simple };
            }
        }
        sommes.into_iter().filter(|x| self.regles[x.0].0 != sauf).map(|x| x.1).fold(0.0, f64::max)
    }

    /// Les phrases plus récentes que cette note qui la touchent, la plus proche d'abord. `demande` départage.
    fn touchent(&self, n: &Note, demande: &Mots) -> Vec<(f64, &Phrase<'a>)> {
        let lue;
        let regle = match self.regles.iter().find(|x| x.0 == n.chemin) {
            Some(x) => &x.1,
            None => { lue = Regle::lire(n); &lue }
        };
        let deja: Mots = termes(n.cherchable()).iter().map(|t| cle(t)).collect();
        let depuis = date(n);
        let notees = en_parallele(&self.phrases, |p| {
            let touche = if plus_recente(date(p.note), depuis) { self.commun(&p.mots, &regle.mots, &regle.raison) } else { 0.0 };
            if touche == 0.0 {
                return 0.0;
            }
            // Une phrase qui touche davantage une autre règle parle de celle-là.
            let autre = self.ailleurs(&p.mots, &n.chemin);
            (touche + self.commun(&p.mots, demande, &Mots::new()) / 2.0) * neuf(&p.texte, &deja) * (touche / autre.max(touche)).powi(2)
        });
        classer(self.phrases.iter().zip(notees).map(|(p, s)| (s, p)).collect())
    }

    fn montrer(&self, p: &Phrase, score: f64) -> Trouvaille {
        Trouvaille { note: self.mem.par_chemin[&p.note.chemin], rang: 0, score, ligne: p.ligne, section: String::new(), extrait: court(&p.texte, 160), aussi: vec![] }
    }

    /// Ce que le journal dit de plus récent que cette seule note, pour qui l'ouvre.
    pub fn sur(&self, n: &Note) -> Vec<Trouvaille> {
        self.touchent(n, &Mots::new()).into_iter().take(POUR_LA_REPONSE).map(|(s, p)| self.montrer(p, s)).collect()
    }

    /// Ce que le journal ajoute aux notes trouvées par une recherche, la meilleure d'abord.
    pub fn pour(&self, trouvees: &[&Note], voulus: &[String]) -> Recentes {
        let demande = cles(voulus.to_vec());
        // La première trouvée, et la première décision ou règle : c'est elle qu'une IA applique.
        let engagee = trouvees.iter().position(|n| engage(self.mem, n));
        let mut r = Recentes::default();
        let mut dites: HashSet<&Mots> = HashSet::new();
        for (i, n) in trouvees.iter().enumerate().filter(|(i, n)| *i == 0 || engage(self.mem, n)) {
            let max = if Some(i) == engagee || engagee.is_none() { POUR_LA_REPONSE } else { POUR_UNE_AUTRE };
            let siennes: Vec<Trouvaille> = self.touchent(n, &demande).into_iter().filter(|x| !dites.contains(&x.1.mots)).take(max).collect::<Vec<_>>()
                .into_iter().map(|(s, p)| { dites.insert(&p.mots); self.montrer(p, s) }).collect();
            if !siennes.is_empty() {
                r.par_note.insert(self.mem.par_chemin[&n.chemin], siennes);
            }
        }
        let deja: Mots = trouvees.iter().take(1).flat_map(|n| termes(n.cherchable())).map(|t| cle(&t)).collect();
        let depuis = trouvees.iter().enumerate().filter(|(i, _)| *i == 0 || Some(*i) == engagee).map(|(_, n)| date(n)).min().flatten();
        let notees = self.phrases.iter().filter(|p| plus_recente(date(p.note), depuis)).map(|p| {
            let titre = self.commun(&cles(p.note.tete()), &demande, &Mots::new()) / 4.0;
            let touche = self.commun(&p.mots, &demande, &Mots::new());
            (if touche + titre > 0.0 { (touche + titre) * neuf(&p.texte, &deja) } else { 0.0 }, p)
        }).collect();
        let proches: Vec<_> = classer(notees).into_iter().filter(|x| !dites.contains(&x.1.mots)).take(POUR_LA_DEMANDE).collect();
        r.demande = proches.into_iter().map(|(s, p)| self.montrer(p, s)).collect();
        let montres: HashSet<usize> = r.toutes().map(|x| x.note).collect();
        let touches: HashSet<usize> = self.phrases.iter().filter(|p| plus_recente(date(p.note), depuis) && !p.mots.is_disjoint(&demande)).map(|p| self.mem.par_chemin[&p.note.chemin]).collect();
        r.autres = touches.difference(&montres).count();
        r
    }
}

impl Regle {
    fn lire(n: &Note) -> Regle {
        let raison = n.cherchable().split(['.', '\n']).filter(|l| RAISON.is_match(&sans_accents(l))).flat_map(termes).collect();
        Regle { mots: mots_de(n), raison: cles(raison) }
    }
}

/// Sans date, tout peut être plus récent.
fn plus_recente(x: Option<NaiveDate>, depuis: Option<NaiveDate>) -> bool {
    x.is_none_or(|d| depuis.is_none_or(|a| d >= a))
}

/// La part de mots, chiffres compris, que la réponse n'a pas déjà : la redire n'apprend rien.
fn neuf(phrase: &str, deja: &Mots) -> f64 {
    let tous: Mots = termes(phrase).iter().map(|t| cle(t)).collect();
    tous.iter().filter(|t| !deja.contains(*t)).count() as f64 / tous.len().max(1) as f64
}

/// La plus proche d'abord, puis la plus récente. La même phrase, à une date ou un nombre près, ne se dit qu'une fois.
fn classer<'b, 'a>(mut l: Vec<(f64, &'b Phrase<'a>)>) -> Vec<(f64, &'b Phrase<'a>)> {
    l.retain(|x| x.0 > 0.0);
    l.sort_by(|a, b| b.0.total_cmp(&a.0).then(date(b.1.note).cmp(&date(a.1.note))).then_with(|| a.1.note.chemin.cmp(&b.1.note.chemin)).then(a.1.ligne.cmp(&b.1.ligne)));
    let mut dites = HashSet::new();
    l.retain(|x| dites.insert(&x.1.mots));
    l
}
