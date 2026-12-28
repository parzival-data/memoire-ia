//! Les lignes du code qui donnent une valeur sur le sujet demandé.
//!
//! Une note dit 40, le code dit 60 : la recherche montre les deux, sans dire qui a raison.

use crate::carte::{est_test, fichiers_du_projet};
use crate::fonction::langage;
use crate::memoire::{Memoire, en_parallele};
use crate::note::lire_texte;
use crate::texte::{court, espaces_simples, idees, sans_accents, termes};
use regex::Regex;
use std::borrow::Cow;
use std::collections::BTreeSet;
use std::sync::LazyLock;

pub struct Valeur {
    pub fichier: String,
    pub ligne: usize,
    pub extrait: String,
}

/// Les autres langages et les réglages, que la carte du code ne lit pas.
const AUSSI: [&str; 19] = ["go", "cs", "cpp", "cc", "hpp", "php", "rb", "kt", "swift", "scala", "sh", "ps1", "sql", "toml", "yaml", "yml", "json", "ini", "cfg"];
/// Au-delà, c'est une donnée ou un fichier produit par un programme.
const TAILLE: u64 = 300_000;

/// Une valeur écrite en clair : un nombre, un mot entre guillemets, vrai ou faux.
static EN_CLAIR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(?i)([=:]|<-|\|\||\?\?|\b(return|default|else)\b)\s*\(?\s*(-?\d|["'`][\w.%-]+["'`]\s*[,;)}]*\s*(#.*|//.*)?$|(true|false)\b)|[<>]=?\s*-?\d|\(\s*-?\d{2,}"#).unwrap());
/// Un nom qui reçoit sa valeur : « max = 40 », « "max": 40 », « max: Duration = 40 », « max <- 40 ».
static RECOIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^\s*[\w\s."'$@-]+(:\s*[\w<>\[\]&' .]+)?\s*(=|:|<-|:=|=>)\s*[^=>]"#).unwrap());
/// Un nombre se contredit plus souvent qu'un mot.
static NOMBRE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"(^|[^\w."'])-?\d|["']\d+ ?\w{0,3}["']"#).unwrap());
/// Une phrase entre guillemets s'adresse à quelqu'un : ce n'est pas un réglage.
static PHRASE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""[^"]*\s[^"]*"|'[^']*\s[^']*'|`[^`]*\s[^`]*`"#).unwrap());
/// Des exemples, des traductions, des données d'essai ou l'histoire d'une base : rien de cela ne dit la valeur en vigueur.
static A_COTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(^|/)(migrations?|seeds?|fixtures?|mocks?|__mocks__|translations?|locales?|i18n|examples?|exemples?|samples?|snapshots?|__snapshots__)(/|\.\w+$)").unwrap());
/// Une clé ou un mot de passe ne doit jamais sortir, même d'un dépôt mal tenu.
static SECRET: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)secret|passw|passphrase|mot_?de_?passe|token|credential|private|api_?key|access_?key|auth|bearer|://[^/\s]*:[^/\s]*@|[A-Za-z0-9+/_-]{32,}").unwrap());
static BOSSE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([a-z0-9])([A-Z])").unwrap());
static COMMENTAIRE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^\s*(#|//|/\*|\*|--|;|""")"#).unwrap());

/// « fraisDeLivraison » et « FRAIS_DE_LIVRAISON » parlent de frais et de livraison. Le début d'un mot suffit : « livraisons ».
fn cles(texte: &str) -> BTreeSet<String> {
    let mots = BOSSE.replace_all(texte, "$1 $2").replace(['_', '-', '.', '/'], " ");
    termes(&mots).iter().filter(|t| !t.chars().any(|c| c.is_ascii_digit())).map(|t| cle(t)).collect()
}

fn cle(terme: &str) -> String {
    // « max » et « min » s'abrègent dans tous les codes.
    if terme.starts_with("maxim") || terme.starts_with("minim") {
        return terme[..3].into();
    }
    terme.chars().take(7).collect()
}

/// Une ligne sans ses phrases entre guillemets. Un commentaire reste entier.
fn nue(ligne: &str) -> Cow<'_, str> {
    if COMMENTAIRE.is_match(ligne) { Cow::Borrowed(ligne) } else { PHRASE.replace_all(ligne, "") }
}

/// Les lignes qui contiennent celle-ci, d'après leur retrait : sa fonction, sa classe, sa section de réglages.
fn contenants(lignes: &[&str], i: usize) -> Vec<usize> {
    let retrait = |l: &str| l.len() - l.trim_start().len();
    let (mut sien, mut trouves) = (retrait(lignes[i]), vec![]);
    for k in (0..i).rev() {
        if sien == 0 || trouves.len() == 3 {
            break;
        }
        let l = lignes[k];
        if !l.trim().is_empty() && retrait(l) < sien && !COMMENTAIRE.is_match(l) {
            sien = retrait(l);
            trouves.push(k);
        }
    }
    trouves
}

/// Les lignes qui touchent le plus la demande, `max` au plus. Une par fichier et par texte.
pub fn valeurs(mem: &Memoire, demande: &str, max: usize) -> Vec<Valeur> {
    let voulues: Vec<BTreeSet<String>> = idees(demande, crate::langue::anglais()).into_iter()
        .map(|i| i.into_iter().filter(|x| !x.0.starts_with('~') && x.0.chars().count() > 2 && !x.0.chars().any(|c| c.is_ascii_digit())).map(|x| cle(&x.0)).collect::<BTreeSet<_>>())
        .filter(|i| !i.is_empty()).collect();
    if voulues.is_empty() {
        return vec![];
    }
    let noms: Vec<String> = fichiers_du_projet(mem).into_iter().filter(|n| {
        let fin = n.rsplit_once('.').map_or("", |x| x.1).to_ascii_lowercase();
        (langage(n).is_some() || AUSSI.contains(&fin.as_str())) && !est_test(n) && !A_COTE.is_match(n) && !n.contains(".min.") && !n.contains("lock") && n != "memoire.toml"
            && !n.split('/').any(|d| d.starts_with('.')) && std::fs::metadata(mem.racine.join(n)).is_ok_and(|m| m.is_file() && m.len() < TAILLE)
    }).collect();
    let touche = |mots: &BTreeSet<String>| -> Vec<bool> { voulues.iter().map(|i| i.iter().any(|m| mots.contains(m))).collect() };
    // Le début de chaque mot, pour écarter sans les découper les lignes qui n'ont rien.
    let debuts: Vec<String> = voulues.iter().flatten().map(|m| m.chars().take(5).collect()).collect();
    type Ligne = (usize, String, Vec<f64>);
    let lus: Vec<Vec<Ligne>> = en_parallele(&noms, |nom| {
        let Ok(texte) = lire_texte(&mem.racine.join(nom)) else { return vec![] };
        let lignes: Vec<&str> = texte.split('\n').collect();
        let vide = || vec![false; voulues.len()];
        let trouvees: Vec<Vec<bool>> = lignes.iter().map(|l| {
            let plat = if l.len() < 400 { sans_accents(l) } else { String::new() };
            if debuts.iter().any(|d| plat.contains(d.as_str())) { touche(&cles(&nue(l))) } else { vide() }
        }).collect();
        let fichier = touche(&cles(nom));
        lignes.iter().enumerate().filter(|(_, l)| l.len() < 400 && EN_CLAIR.is_match(&nue(l)) && !COMMENTAIRE.is_match(l) && !SECRET.is_match(l)).filter_map(|(i, l)| {
            // Le commentaire du dessus, la fonction ou la clé qui la contient et le nom du fichier disent de quoi parle la valeur.
            let commentaires = || (0..i).rev().take(3).take_while(|k| COMMENTAIRE.is_match(lignes[*k]));
            let contenants = contenants(&lignes, i);
            let touchent = |k: &usize| trouvees[*k].contains(&true);
            let parts: Vec<f64> = (0..voulues.len()).map(|v| {
                let explique = commentaires().chain(contenants.iter().copied()).any(|k| trouvees[k][v]);
                if trouvees[i][v] { 1.0 } else if explique { 0.8 } else if fichier[v] { 0.5 } else { 0.0 }
            }).collect();
            // « MAXIMUM = 60 » ne dit rien sans la ligne qui l'explique.
            let explique = commentaires().find(touchent).map(|k| lignes[k].trim().to_string())
                .or_else(|| contenants.iter().copied().find(touchent).map(|k| f!("(dans « {} »)", "(in “{}”)", court(lignes[k].trim().trim_end_matches(['{', ':', ' ']), 60))))
                .filter(|x| !SECRET.is_match(x));
            let dit = match &explique {
                Some(x) if !touchent(&i) => format!("{l} {x}"),
                _ => l.to_string(),
            };
            (touchent(&i) || explique.is_some()).then(|| (i + 1, espaces_simples(&dit), parts))
        }).collect()
    });
    let toutes: Vec<(&String, Ligne)> = noms.iter().zip(lus).flat_map(|(n, l)| l.into_iter().map(move |x| (n, x))).collect();
    // Un mot rare dans le code rapproche plus qu'un mot qui y est partout. Un mot qui n'y est pas compte comme le moins rare :
    // la note dit « livraison offerte », le code « fraisDeLivraison ».
    let mut poids: Vec<f64> = (0..voulues.len()).map(|k| {
        let dans = toutes.iter().filter(|x| x.1.2[k] > 0.0).count() as f64;
        if dans == 0.0 { 0.0 } else { (1.0 + (toutes.len() as f64 + 1.0) / (dans + 0.5)).ln() }
    }).collect();
    let courant = poids.iter().copied().filter(|p| *p > 0.0).fold(f64::INFINITY, f64::min);
    poids.iter_mut().filter(|p| **p == 0.0).for_each(|p| *p = courant);
    let total: f64 = poids.iter().sum();
    let mut l: Vec<(f64, &String, Ligne)> = toutes.into_iter().map(|(n, x)| {
        let part = poids.iter().zip(&x.2).map(|(p, part)| p * part).sum::<f64>() / total;
        let nombre = if NOMBRE.is_match(&x.1) { 1.0 } else { 0.5 };
        (nombre * if RECOIT.is_match(&x.1) { part } else { 0.8 * part }, n, x)
    }).filter(|x| x.0 >= PROCHE).collect();
    l.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)).then(a.2.0.cmp(&b.2.0)));
    let mut vus = BTreeSet::new();
    l.retain(|x| vus.insert(x.2.1.clone()));
    l.into_iter().take(max).map(|(_, n, x)| Valeur { fichier: n.clone(), ligne: x.0, extrait: court(&x.1, 120) }).collect()
}

/// La part de la demande qu'une ligne doit toucher : une valeur sans rapport ferait relire pour rien.
const PROCHE: f64 = 0.3;
