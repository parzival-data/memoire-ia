//! Mots, accents, dates et petites fonctions de texte.

use chrono::NaiveDate;
use std::collections::HashMap;

/// Comme `round` en Python : la moitié va vers le nombre pair.
pub fn tokens_de(caracteres: usize) -> usize {
    (caracteres as f64 / 3.5).round_ties_even() as usize
}

pub fn tokens(texte: &str) -> usize {
    tokens_de(texte.chars().count())
}

fn base(c: char) -> Option<&'static str> {
    Some(match c {
        'À' => "A",
        'Á' => "A",
        'Â' => "A",
        'Ã' => "A",
        'Ä' => "A",
        'Å' => "A",
        'Æ' => "ae",
        'Ç' => "C",
        'È' => "E",
        'É' => "E",
        'Ê' => "E",
        'Ë' => "E",
        'Ì' => "I",
        'Í' => "I",
        'Î' => "I",
        'Ï' => "I",
        'Ñ' => "N",
        'Ò' => "O",
        'Ó' => "O",
        'Ô' => "O",
        'Õ' => "O",
        'Ö' => "O",
        'Ù' => "U",
        'Ú' => "U",
        'Û' => "U",
        'Ü' => "U",
        'Ý' => "Y",
        'à' => "a",
        'á' => "a",
        'â' => "a",
        'ã' => "a",
        'ä' => "a",
        'å' => "a",
        'æ' => "ae",
        'ç' => "c",
        'è' => "e",
        'é' => "e",
        'ê' => "e",
        'ë' => "e",
        'ì' => "i",
        'í' => "i",
        'î' => "i",
        'ï' => "i",
        'ñ' => "n",
        'ò' => "o",
        'ó' => "o",
        'ô' => "o",
        'õ' => "o",
        'ö' => "o",
        'ù' => "u",
        'ú' => "u",
        'û' => "u",
        'ü' => "u",
        'ý' => "y",
        'ÿ' => "y",
        'Ā' => "A",
        'ā' => "a",
        'Ă' => "A",
        'ă' => "a",
        'Ą' => "A",
        'ą' => "a",
        'Ć' => "C",
        'ć' => "c",
        'Ĉ' => "C",
        'ĉ' => "c",
        'Ċ' => "C",
        'ċ' => "c",
        'Č' => "C",
        'č' => "c",
        'Ď' => "D",
        'ď' => "d",
        'Ē' => "E",
        'ē' => "e",
        'Ĕ' => "E",
        'ĕ' => "e",
        'Ė' => "E",
        'ė' => "e",
        'Ę' => "E",
        'ę' => "e",
        'Ě' => "E",
        'ě' => "e",
        'Ĝ' => "G",
        'ĝ' => "g",
        'Ğ' => "G",
        'ğ' => "g",
        'Ġ' => "G",
        'ġ' => "g",
        'Ģ' => "G",
        'ģ' => "g",
        'Ĥ' => "H",
        'ĥ' => "h",
        'Ĩ' => "I",
        'ĩ' => "i",
        'Ī' => "I",
        'ī' => "i",
        'Ĭ' => "I",
        'ĭ' => "i",
        'Į' => "I",
        'į' => "i",
        'İ' => "I",
        'Ĵ' => "J",
        'ĵ' => "j",
        'Ķ' => "K",
        'ķ' => "k",
        'Ĺ' => "L",
        'ĺ' => "l",
        'Ļ' => "L",
        'ļ' => "l",
        'Ľ' => "L",
        'ľ' => "l",
        'Ń' => "N",
        'ń' => "n",
        'Ņ' => "N",
        'ņ' => "n",
        'Ň' => "N",
        'ň' => "n",
        'Ō' => "O",
        'ō' => "o",
        'Ŏ' => "O",
        'ŏ' => "o",
        'Ő' => "O",
        'ő' => "o",
        'Œ' => "oe",
        'œ' => "oe",
        'Ŕ' => "R",
        'ŕ' => "r",
        'Ŗ' => "R",
        'ŗ' => "r",
        'Ř' => "R",
        'ř' => "r",
        'Ś' => "S",
        'ś' => "s",
        'Ŝ' => "S",
        'ŝ' => "s",
        'Ş' => "S",
        'ş' => "s",
        'Š' => "S",
        'š' => "s",
        'Ţ' => "T",
        'ţ' => "t",
        'Ť' => "T",
        'ť' => "t",
        'Ũ' => "U",
        'ũ' => "u",
        'Ū' => "U",
        'ū' => "u",
        'Ŭ' => "U",
        'ŭ' => "u",
        'Ů' => "U",
        'ů' => "u",
        'Ű' => "U",
        'ű' => "u",
        'Ų' => "U",
        'ų' => "u",
        'Ŵ' => "W",
        'ŵ' => "w",
        'Ŷ' => "Y",
        'ŷ' => "y",
        'Ÿ' => "Y",
        'Ź' => "Z",
        'ź' => "z",
        'Ż' => "Z",
        'ż' => "z",
        'Ž' => "Z",
        'ž' => "z",
        'Ơ' => "O",
        'ơ' => "o",
        'Ư' => "U",
        'ư' => "u",
        'Ǎ' => "A",
        'ǎ' => "a",
        'Ǐ' => "I",
        'ǐ' => "i",
        'Ǒ' => "O",
        'ǒ' => "o",
        'Ǔ' => "U",
        'ǔ' => "u",
        'Ǖ' => "U",
        'ǖ' => "u",
        'Ǘ' => "U",
        'ǘ' => "u",
        'Ǚ' => "U",
        'ǚ' => "u",
        'Ǜ' => "U",
        'ǜ' => "u",
        'Ǟ' => "A",
        'ǟ' => "a",
        'Ǡ' => "A",
        'ǡ' => "a",
        'Ǣ' => "Æ",
        'ǣ' => "æ",
        'Ǧ' => "G",
        'ǧ' => "g",
        'Ǩ' => "K",
        'ǩ' => "k",
        'Ǫ' => "O",
        'ǫ' => "o",
        'Ǭ' => "O",
        'ǭ' => "o",
        'Ǯ' => "Ʒ",
        'ǯ' => "ʒ",
        'ǰ' => "j",
        'Ǵ' => "G",
        'ǵ' => "g",
        'Ǹ' => "N",
        'ǹ' => "n",
        'Ǻ' => "A",
        'ǻ' => "a",
        'Ǽ' => "Æ",
        'ǽ' => "æ",
        'Ǿ' => "Ø",
        'ǿ' => "ø",
        'Ȁ' => "A",
        'ȁ' => "a",
        'Ȃ' => "A",
        'ȃ' => "a",
        'Ȅ' => "E",
        'ȅ' => "e",
        'Ȇ' => "E",
        'ȇ' => "e",
        'Ȉ' => "I",
        'ȉ' => "i",
        'Ȋ' => "I",
        'ȋ' => "i",
        'Ȍ' => "O",
        'ȍ' => "o",
        'Ȏ' => "O",
        'ȏ' => "o",
        'Ȑ' => "R",
        'ȑ' => "r",
        'Ȓ' => "R",
        'ȓ' => "r",
        'Ȕ' => "U",
        'ȕ' => "u",
        'Ȗ' => "U",
        'ȗ' => "u",
        'Ș' => "S",
        'ș' => "s",
        'Ț' => "T",
        'ț' => "t",
        'Ȟ' => "H",
        'ȟ' => "h",
        'Ȧ' => "A",
        'ȧ' => "a",
        'Ȩ' => "E",
        'ȩ' => "e",
        'Ȫ' => "O",
        'ȫ' => "o",
        'Ȭ' => "O",
        'ȭ' => "o",
        'Ȯ' => "O",
        'ȯ' => "o",
        'Ȱ' => "O",
        'ȱ' => "o",
        'Ȳ' => "Y",
        'ȳ' => "y",
        // Une formule écrit « λ » ou « \lambda » : les deux se cherchent de la même façon.
        'α' | 'Α' => "alpha",
        'β' | 'Β' => "beta",
        'γ' | 'Γ' => "gamma",
        'δ' | 'Δ' => "delta",
        'ε' | 'ϵ' | 'Ε' => "epsilon",
        'ζ' | 'Ζ' => "zeta",
        'η' | 'Η' => "eta",
        'θ' | 'Θ' => "theta",
        'ι' | 'Ι' => "iota",
        'κ' | 'Κ' => "kappa",
        'λ' | 'Λ' => "lambda",
        'μ' | 'µ' | 'Μ' => "mu",
        'ν' | 'Ν' => "nu",
        'ξ' | 'Ξ' => "xi",
        'ο' | 'Ο' => "omicron",
        'π' | 'Π' => "pi",
        'ρ' | 'Ρ' => "rho",
        'σ' | 'ς' | 'Σ' => "sigma",
        'τ' | 'Τ' => "tau",
        'υ' | 'Υ' => "upsilon",
        'φ' | 'ϕ' | 'Φ' => "phi",
        'χ' | 'Χ' => "chi",
        'ψ' | 'Ψ' => "psi",
        'ω' | 'Ω' => "omega",
        '\u{300}'..='\u{36f}' => "",
        _ => return None,
    })
}

pub fn sans_accents(texte: &str) -> String {
    if texte.is_ascii() {
        return texte.to_ascii_lowercase();
    }
    let mut sortie = String::with_capacity(texte.len());
    for c in texte.chars() {
        if c.is_ascii() {
            sortie.push(c.to_ascii_lowercase());
        } else if let Some(b) = base(c) {
            sortie.extend(b.chars().flat_map(char::to_lowercase));
        } else {
            sortie.extend(c.to_lowercase());
        }
    }
    sortie
}

const MOTS_VIDES: &str = " a au aux avec ce ces cette comme comment dans de des du elle en est et il ils je la le les leur \
mais ne nous on ou par pas plus pour que quel quelle qui sa se ses son sont sur un une vous y d l \
s n qu c j the of and to in is ";

fn est_vide(mot: &str) -> bool {
    mot.len() <= 7 && MOTS_VIDES.split(' ').any(|v| v == mot)
}

/// Sans marque simple de pluriel ni e final. Rien pour un mot vide.
fn racine_mot(mot: &str) -> Option<String> {
    if est_vide(mot) {
        return None;
    }
    let mut r = mot.to_string();
    if r.len() > 4 && r.ends_with("aux") {
        if r.ends_with("eaux") {
            r.pop();
        } else {
            r.truncate(r.len() - 3);
            r.push_str("al");
        }
    } else if r.len() > 3 && r.ends_with(['s', 'x']) {
        r.pop();
    }
    if r.len() > 4 && r.ends_with('e') {
        r.pop();
    }
    // « policy » et « policies ».
    if r.len() > 3 && r.ends_with('y') && !r[..r.len() - 1].ends_with(['a', 'e', 'i', 'o', 'u']) {
        r.pop();
        r.push('i');
    }
    Some(r)
}

/// Ce que partagent « livrer », « livré » et « livraison », ou « filter » et « filtering ». Rien si ce qui reste est trop court pour être sûr.
fn famille(racine: &str) -> Option<String> {
    const FINS: [&str; 27] = [
        "issement", "ement", "ment", "ateur", "atric", "ation", "ition", "aison", "ion", "euse", "eus", "eur", "ant", "anc", "abl", "ibl", "age",
        "ing", "ed", "er", "or", "ir", "if", "iv", "at", "e", "i",
    ];
    if !racine.bytes().all(|c| c.is_ascii_lowercase()) {
        return None;
    }
    let mut r = racine;
    while let Some(court) = FINS.iter().filter_map(|f| r.strip_suffix(f)).find(|c| c.len() >= 4) {
        r = court;
    }
    // « splitting » vient de « split ».
    let b = r.as_bytes();
    if b.len() > 4 && r.len() < racine.len() && b[b.len() - 1] == b[b.len() - 2] {
        r = &r[..r.len() - 1];
    }
    (r.len() >= 4).then(|| r.into())
}

/// Un mot de la même famille compte moins que le mot demandé. Mesuré : 0,8 fait passer de mauvaises notes devant.
const PARENT: f64 = 0.4;

/// Une idée de la demande : ses mots, et ce que vaut chacun. « ~livr » désigne la famille d'un mot.
pub type Idee = Vec<(String, f64)>;

/// Entre un mot et ceux de son thème, dans une demande préparée par `couche::avec_themes`.
pub const OU_THEME: &str = "ou~";

/// Les idées d'une demande. « TVA ou taxes » n'en fait qu'une : l'un des deux mots suffit.
pub fn idees(demande: &str, anglais: bool) -> Vec<Idee> {
    let mut sortie: Vec<Idee> = vec![];
    let mut lie = None;
    for mot in demande.split_whitespace() {
        let plat = sans_accents(mot);
        if plat == OU_THEME {
            lie = Some(PARENT);
            continue;
        }
        if plat == "ou" || anglais && plat == "or" {
            lie = Some(1.0);
            continue;
        }
        for (i, t) in termes(mot).into_iter().enumerate() {
            if sortie.iter().flatten().any(|x| x.0 == t) {
                continue;
            }
            match (sortie.last_mut(), lie) {
                (Some(idee), Some(valeur)) if i == 0 => idee.push((t, valeur)),
                _ => sortie.push(vec![(t, 1.0)]),
            }
        }
        lie = None;
    }
    let mut vues: Vec<String> = vec![];
    for idee in &mut sortie {
        for f in idee.iter().filter_map(|x| famille(&x.0)).collect::<Vec<_>>() {
            let f = format!("~{f}");
            if !vues.contains(&f) {
                vues.push(f.clone());
                idee.push((f, PARENT));
            }
        }
    }
    sortie
}

/// Suites de lettres et de chiffres d'un texte déjà passé par `sans_accents`, dans tous les alphabets.
fn mots(plat: &str) -> impl Iterator<Item = &str> {
    plat.split(|c: char| !(c.is_ascii_alphanumeric() || (!c.is_ascii() && c.is_alphabetic()))).filter(|m| !m.is_empty())
}

/// Un nombre se cherche en entier, qu'il soit écrit `4,13`, `4.13`, `1 500` ou `1500`.
/// Rend la suite de chiffres qui commence ici, sous une seule forme, et sa longueur dans le texte.
fn nombre(texte: &str) -> (String, usize) {
    let chiffres = |t: &str| t.bytes().take_while(u8::is_ascii_digit).count();
    let mut fin = chiffres(texte);
    let mut sortie = texte[..fin].to_string();
    let mut milliers = fin <= 3;
    while let Some(c) = texte[fin..].chars().next() {
        let apres = fin + c.len_utf8();
        let k = chiffres(&texte[apres..]);
        if milliers && k == 3 && matches!(c, ' ' | '\u{a0}' | '\u{202f}') {
            sortie += &texte[apres..apres + k];
        } else if k > 0 && matches!(c, ',' | '.') {
            milliers = false;
            sortie += ".";
            sortie += &texte[apres..apres + k];
        } else {
            break;
        }
        fin = apres + k;
    }
    (sortie, fin)
}

/// Les mots à comparer : comme `mots`, avec les nombres entiers.
fn mots_et_nombres(plat: &str, mut f: impl FnMut(&str)) {
    let lettre = |c: char| c.is_ascii_alphanumeric() || (!c.is_ascii() && c.is_alphabetic());
    let mut reste = plat;
    while let Some(debut) = reste.find(lettre) {
        reste = &reste[debut..];
        let fin = reste.find(|c| !lettre(c)).unwrap_or(reste.len());
        if reste.as_bytes()[..fin].iter().all(u8::is_ascii_digit) {
            let (n, long) = nombre(reste);
            // « 1.2b » n'est pas un nombre.
            if !reste[long..].starts_with(lettre) {
                f(&n);
                reste = &reste[long..];
                continue;
            }
        }
        f(&reste[..fin]);
        reste = &reste[fin..];
    }
}

/// Les nombres d'un texte, sous une seule forme.
pub fn nombres(texte: &str) -> Vec<String> {
    let mut sortie = vec![];
    mots_et_nombres(&sans_accents(texte), |m| {
        if m.bytes().all(|c| c.is_ascii_digit() || c == b'.') {
            sortie.push(m.to_string());
        }
    });
    sortie
}

/// Mots normalisés, dans l'ordre du texte.
pub fn termes(texte: &str) -> Vec<String> {
    let mut sortie = vec![];
    mots_et_nombres(&sans_accents(texte), |m| sortie.extend(racine_mot(m)));
    sortie
}

/// Un mot sous toutes ses formes comparables : sa racine, et sa famille s'il en a une.
pub fn familles(racine: &str) -> std::collections::BTreeSet<String> {
    [Some(racine.to_string()), famille(racine)].into_iter().flatten().collect()
}

/// Le mot tel qu'il a été demandé, plutôt que sa racine : « salle » et non « sall ».
pub fn mot_demande(demande: &str, terme: &str) -> String {
    demande.split_whitespace().find(|m| termes(m).iter().any(|t| t == terme)).map_or(terme, |m| m.trim_matches(|c: char| !c.is_alphanumeric())).into()
}

/// Un numéro de décision, d'exigence ou de ticket : `d-012`, `pret-stock-006`, `q41`.
fn est_identifiant(mot: &str) -> bool {
    let lettres = mot.trim_end_matches(|c: char| c.is_ascii_digit());
    lettres.len() < mot.len() && !lettres.is_empty()
        && lettres.strip_suffix('-').unwrap_or(lettres).split('-').all(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_lowercase()))
}

pub fn identifiants(demande: &str) -> Vec<String> {
    let mut sortie: Vec<String> = vec![];
    for m in sans_accents(demande).split(|c: char| !(c.is_ascii_alphanumeric() || c == '-')).filter(|m| est_identifiant(m)) {
        if !sortie.iter().any(|x| x == m) {
            sortie.push(m.into());
        }
    }
    sortie
}

/// Nombre de fois où un identifiant apparaît en entier : `d-012` n'est ni dans `id-012` ni dans `d-0123`.
pub fn citations(plat: &str, identifiant: &str) -> usize {
    let colle = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '-');
    plat.match_indices(identifiant).filter(|(i, m)| {
        !colle(plat[..*i].chars().next_back()) && !plat[i + m.len()..].starts_with(|c: char| c.is_alphanumeric())
    }).count()
}

/// La ligne qui définit un identifiant : un titre ou une ligne de tableau qui commence par lui.
pub fn definit(ligne_plate: &str, identifiant: &str) -> bool {
    ligne_plate.starts_with(['|', '#'])
        && ligne_plate.trim_start_matches(|c: char| !c.is_alphanumeric()).strip_prefix(identifiant)
            .is_some_and(|r| !r.starts_with(|c: char| c.is_alphanumeric() || c == '-'))
}

/// Empreinte courte et stable d'un texte, sans tenir compte des espaces ni des retours à la ligne (FNV-1a).
pub fn empreinte(texte: &str) -> String {
    let h = espaces_simples(texte).bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, o| (h ^ o as u64).wrapping_mul(0x100_0000_01b3));
    format!("{:010x}", h >> 24)
}

/// Le terme voulu que ce mot satisfait : lui-même, sinon sa famille.
pub fn place(voulus: &[String], racine: &str) -> Option<usize> {
    voulus.iter().position(|v| v == racine).or_else(|| {
        if !voulus.iter().any(|v| v.starts_with('~')) {
            return None;
        }
        let f = famille(racine)?;
        voulus.iter().position(|v| v.strip_prefix('~') == Some(&f))
    })
}

/// Nombre d'apparitions de chaque terme voulu dans un texte sans accents.
pub fn compter(plat: &str, voulus: &[String]) -> Vec<usize> {
    let mut nombres = vec![0; voulus.len()];
    // La racine garde toujours les deux premières lettres : un filtre rapide avant le calcul complet.
    let debuts: Vec<&[u8]> = voulus.iter().map(|v| v.trim_start_matches('~').as_bytes()).map(|v| &v[..v.len().min(2)]).collect();
    mots_et_nombres(plat, |mot| {
        if debuts.iter().any(|d| mot.as_bytes().starts_with(d))
            && let Some(r) = racine_mot(mot)
            && let Some(i) = place(voulus, &r)
        {
            nombres[i] += 1;
        }
    });
    for (i, v) in voulus.iter().enumerate().filter(|x| x.1.contains('-')) {
        nombres[i] = citations(plat, v);
    }
    nombres
}

pub fn espaces_simples(texte: &str) -> String {
    texte.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Pour comparer un passage cité à son fichier : une remise en forme n'est pas un changement.
fn sans_espaces(texte: &str) -> String {
    texte.split_whitespace().collect()
}

/// Vrai si le passage se trouve dans le texte, aux espaces près. Un nombre se compare en entier : « 12 » n'est ni dans
/// « 120 », ni dans « 12,5 », ni dans « -12 ».
pub fn contient_passage(texte: &str, passage: &str) -> bool {
    let passage = sans_espaces(passage);
    // La même longueur que `sans_espaces`, et pour chaque caractère sa place dans le texte d'origine.
    let (mut serre, mut places) = (String::new(), vec![]);
    for (i, c) in texte.char_indices().filter(|x| !x.1.is_whitespace()) {
        serre.push(c);
        places.extend(std::iter::repeat_n(i, c.len_utf8()));
    }
    let chiffre = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    // Dans « bois,12 », la virgule sépare des colonnes : elle ne dit plus rien d'un nombre à virgule.
    let colonnes = passage.contains(',');
    let decimale = |c: Option<char>| c == Some('.') || (c == Some(',') && !colonnes);
    serre.match_indices(&passage).any(|(i, _)| {
        let Some(fin) = passage.chars().next_back() else { return true };
        let mut avant = texte[..places[i]].chars().rev();
        let mut apres = texte[places[i + passage.len() - 1] + fin.len_utf8()..].chars();
        let (a, b) = (avant.next(), avant.next());
        let coupe_avant = chiffre(passage.chars().next())
            && (chiffre(a) || (decimale(a) && chiffre(b)) || (matches!(a, Some('-' | '−')) && !b.is_some_and(char::is_alphanumeric)));
        let (a, b) = (apres.next(), apres.next());
        !coupe_avant && !(chiffre(Some(fin)) && (chiffre(a) || (decimale(a) && chiffre(b))))
    })
}

/// Une adresse où les accents sont écrits `%C3%A9`, telle qu'on la lit.
pub fn decoder(adresse: &str) -> String {
    let (o, mut sortie, mut i) = (adresse.as_bytes(), vec![], 0);
    while i < o.len() {
        let lu = (o[i] == b'%').then(|| adresse.get(i + 1..i + 3).and_then(|x| u8::from_str_radix(x, 16).ok())).flatten();
        sortie.push(lu.unwrap_or(o[i]));
        i += if lu.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&sortie).into_owned()
}

pub fn court(texte: &str, n: usize) -> String {
    let texte = espaces_simples(texte);
    if texte.chars().count() <= n {
        return texte;
    }
    let debut: String = texte.chars().take(n - 1).collect();
    format!("{}…", debut.rsplit_once(' ').map_or(debut.as_str(), |x| x.0))
}

/// Comme `court`, mais autour des mots cherchés quand ils sont plus loin dans la ligne.
pub fn court_autour(texte: &str, n: usize, valeur: impl Fn(&str) -> f64) -> String {
    let texte = espaces_simples(texte);
    if texte.chars().count() <= n {
        return texte;
    }
    let mots: Vec<&str> = texte.split(' ').collect();
    let longueurs: Vec<usize> = mots.iter().map(|m| m.chars().count() + 1).collect();
    let (mut meilleur, mut depart) = (f64::MIN, 0);
    for i in 0..mots.len() {
        let mut taille = 0;
        let fin = (i..mots.len()).find(|j| { taille += longueurs[*j]; taille > n - 1 }).unwrap_or(mots.len());
        let score = valeur(&mots[i..fin].join(" "));
        if score > meilleur + 1e-9 {
            (meilleur, depart) = (score, i);
        }
        if fin == mots.len() {
            break;
        }
    }
    if depart == 0 {
        return court(&texte, n);
    }
    format!("… {}", court(&mots[depart..].join(" "), n - 2))
}

pub fn slug(texte: &str) -> String {
    let morceaux: Vec<String> = mots(&sans_accents(texte)).map(|m| m.chars().filter(char::is_ascii).collect())
        .filter(|m: &String| !m.is_empty()).collect();
    let mut s = morceaux.join("-");
    s.truncate(70);
    let s = s.trim_end_matches('-');
    if s.is_empty() { "note".into() } else { s.into() }
}

/// La date par laquelle commence un titre, et le reste du titre : « 26 décembre 2026 · Sujet », « 2026-12-26 », « 26/12/2026 ».
pub fn date_en_tete(titre: &str) -> Option<(NaiveDate, String)> {
    static DEBUT: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(
        r"^\W*(?:(\d{4})-(\d{2})-(\d{2})|(\d{1,2})(?:er)?[ /.](\d{1,2}|[a-z]{3,9}\.?)[ /.](\d{4}))(?:\D|$)").unwrap());
    // « March 5, 2024 » : le mois passe après le jour.
    static ANGLAIS: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(
        r"^(\W*)([a-z]{3,9})\.? (\d{1,2})(?:st|nd|rd|th)?,? (\d{4})\b").unwrap());
    let plat = espaces_simples(&sans_accents(titre));
    let plat = ANGLAIS.replace(&plat, "$1$3 $2 $4").into_owned();
    let c = DEBUT.captures(&plat)?;
    let nombre = |i: usize| c.get(i).and_then(|m| m.as_str().parse::<u32>().ok());
    let (annee, mois, jour) = match nombre(1) {
        Some(a) => (a, nombre(2)?, nombre(3)?),
        None => (nombre(6)?, nombre(5).or_else(|| {
            let mois = ["jan", "fev feb", "mar", "avr apr", "mai may", "juin jun", "juil jul", "aou aug", "sep", "oct", "nov", "dec"];
            mois.iter().position(|m| m.split(' ').any(|m| c[5].starts_with(m))).map(|i| i as u32 + 1)
        })?, nombre(4)?),
    };
    let fin = c.get(3).or(c.get(6))?.end();
    Some((NaiveDate::from_ymd_opt(annee as i32, mois, jour)?, plat[fin..].to_string()))
}

pub fn lire_date(texte: &str) -> Option<NaiveDate> {
    let debut: String = texte.chars().take(10).collect();
    let o = debut.as_bytes();
    let forme = o.len() == 10
        && o.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() });
    if !forme || debut.starts_with("0000") {
        return None;
    }
    NaiveDate::parse_from_str(&debut, "%Y-%m-%d").ok()
}

/// La date locale. MEMOIRE_JOUR la fixe, pour que les tests donnent toujours le même résultat.
pub fn date_du_jour() -> NaiveDate {
    std::env::var("MEMOIRE_JOUR").ok().and_then(|j| lire_date(&j)).unwrap_or_else(|| chrono::Local::now().date_naive())
}

/// Ressemblance de deux mots entre 0 et 1, selon Ratcliff et Obershelp (celle de `difflib`).
fn ressemblance(a: &[char], b: &[char]) -> f64 {
    fn communs(a: &[char], b: &[char]) -> usize {
        let (mut ma, mut mb, mut long) = (0, 0, 0);
        let mut avant = vec![0usize; b.len() + 1];
        for (i, x) in a.iter().enumerate() {
            let mut ligne = vec![0usize; b.len() + 1];
            for (j, y) in b.iter().enumerate() {
                if x == y {
                    let k = avant[j] + 1;
                    ligne[j + 1] = k;
                    if k > long {
                        (ma, mb, long) = (i + 1 - k, j + 1 - k, k);
                    }
                }
            }
            avant = ligne;
        }
        if long == 0 {
            return 0;
        }
        long + communs(&a[..ma], &b[..mb]) + communs(&a[ma + long..], &b[mb + long..])
    }
    if a.is_empty() && b.is_empty() { 1.0 } else { 2.0 * communs(a, b) as f64 / (a.len() + b.len()) as f64 }
}

pub fn proches(mot: &str, choix: &[String], nombre: usize, seuil: f64) -> Vec<String> {
    let cible: Vec<char> = mot.chars().collect();
    let mut lettres: HashMap<char, usize> = HashMap::new();
    for c in &cible {
        *lettres.entry(*c).or_default() += 1;
    }
    let mut notes: Vec<(f64, &String)> = Vec::new();
    for x in choix {
        let c: Vec<char> = x.chars().collect();
        let total = (c.len() + cible.len()) as f64;
        if 2.0 * c.len().min(cible.len()) as f64 / total < seuil {
            continue;
        }
        let mut reste = lettres.clone();
        let partagees = c.iter().filter(|l| reste.get_mut(l).is_some_and(|n| *n > 0 && { *n -= 1; true })).count();
        if 2.0 * partagees as f64 / total < seuil {
            continue;
        }
        let r = ressemblance(&c, &cible);
        if r >= seuil {
            notes.push((r, x));
        }
    }
    notes.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.cmp(a.1)));
    notes.into_iter().take(nombre).map(|x| x.1.clone()).collect()
}
