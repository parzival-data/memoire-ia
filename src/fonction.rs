//! Une preuve qui vise une fonction du code : `src/prix.py#total`, ou `src/prix.py#Panier.total`.
//!
//! Le texte est découpé sans analyseur complet : assez pour trouver où une fonction commence et finit, et pour
//! ignorer les espaces. Un langage absent d'ici se cite par un passage : `fichier :: passage`.

use crate::texte::empreinte;
use regex::Regex;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Langage {
    Python,
    R,
    JavaScript,
    Rust,
    C,
    Java,
    OCaml,
}

pub fn langage(fichier: &str) -> Option<Langage> {
    match fichier.rsplit_once('.')?.1.to_ascii_lowercase().as_str() {
        "py" => Some(Langage::Python),
        "r" => Some(Langage::R),
        "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" => Some(Langage::JavaScript),
        "rs" => Some(Langage::Rust),
        "c" | "h" => Some(Langage::C),
        "java" => Some(Langage::Java),
        "ml" => Some(Langage::OCaml),
        _ => None,
    }
}

/// Le fichier et la fonction d'une preuve, si elle en vise une.
pub fn visee(preuve: &str) -> Option<(&str, &str)> {
    let (fichier, nom) = preuve.trim().split_once('#')?;
    (!preuve.contains("::") && !nom.trim().is_empty() && langage(fichier).is_some()).then(|| (fichier.trim(), nom.trim()))
}

/// La marque d'une chaîne Python sur plusieurs lignes : son retrait ne compte pas.
const LONGUE: char = '\u{1}';

/// Le même texte, où chaînes et commentaires sont remplacés par des `_` et des espaces : les accolades restantes comptent.
fn sans_textes(texte: &str, l: Langage) -> Vec<char> {
    let c: Vec<char> = texte.chars().collect();
    let mut sortie = c.clone();
    let barres = matches!(l, Langage::JavaScript | Langage::Rust | Langage::C | Langage::Java);
    let diese = matches!(l, Langage::Python | Langage::R);
    let suit = |i: usize, t: &str| t.chars().enumerate().all(|(k, x)| c.get(i + k) == Some(&x));
    let mut i = 0;
    while i < c.len() {
        let (marque, remplace, saut) = if (diese && c[i] == '#') || (barres && suit(i, "//")) {
            ("\n", ' ', 0)
        } else if barres && suit(i, "/*") {
            ("*/", ' ', 2)
        } else if l == Langage::OCaml && suit(i, "(*") {
            ("*)", ' ', 2)
        } else if l == Langage::Python && suit(i, "\"\"\"") {
            ("\"\"\"", LONGUE, 3)
        } else if l == Langage::Python && suit(i, "'''") {
            ("'''", LONGUE, 3)
        } else if c[i] == '"' {
            ("\"", '_', 1)
        } else if c[i] == '`' && l == Langage::JavaScript {
            ("`", '_', 1)
        } else if c[i] == '\'' && (!matches!(l, Langage::Rust | Langage::OCaml) || c.get(i + 1) == Some(&'\\') || c.get(i + 2) == Some(&'\'')) {
            ("'", '_', 1) // en Rust et en OCaml, `'a` seul n'ouvre pas un caractère
        } else {
            i += 1;
            continue;
        };
        let commentaire = remplace == ' ';
        let mut j = i + saut;
        while j < c.len() && !suit(j, marque) {
            j += if c[j] == '\\' && !commentaire { 2 } else { 1 };
        }
        let fin = if marque == "\n" { j } else { j + marque.len() }.min(c.len());
        for x in &mut sortie[i..fin] {
            if *x != '\n' {
                *x = remplace;
            }
        }
        i = fin.max(i + 1);
    }
    sortie
}

/// Les débuts de lignes qui définissent ce nom.
fn motif(l: Langage, nom: &str, contenant: bool) -> Regex {
    let n = regex::escape(nom);
    let texte = match l {
        Langage::Python => format!(r"^\s*(?:async\s+)?(?:def|class)\s+{n}\b"),
        Langage::R => format!(r"^\s*{n}\s*(?:<<?-|=)\s*(?:function\b|\\\()"),
        Langage::JavaScript => format!(
            r"^\s*(?:export\s+)?(?:default\s+)?(?:(?:async\s+)?function\b\s*\*?\s*{n}\b|(?:abstract\s+)?class\s+{n}\b|(?:const|let|var)\s+{n}\b[^=]*=\s*(?:async\b\s*)?(?:function\b|\(|\w+\s*=>)|(?:(?:static|async|get|set|public|private|protected|override)\s+)*{n}\s*(?:<[^>]*>)?\([^;]*\)\s*(?::[^{{;]+)?\{{)"),
        Langage::Rust if contenant => format!(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?(?:impl\b.*|trait\s+|mod\s+)\b{n}\b"),
        Langage::Rust => format!(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:(?:default|const|async|unsafe|extern)\s+(?:_+\s+)?)*(?:fn|struct|enum|trait)\s+{n}\b"),
        Langage::C => format!(r"^(?:[\w*\s]+[\s*])?{n}\s*\(|^\s*(?:typedef\s+)?(?:struct|enum|union)\s+{n}\s*\{{?\s*$"),
        Langage::Java => format!(
            r"^\s*(?:@\w+\s+)*(?:(?:public|private|protected|static|final|abstract|sealed|synchronized|default)\s+)*(?:(?:class|interface|enum|record)\s+{n}\b|(?:[\w<>\[\],.?\s]+\s)?{n}\s*\()"),
        Langage::OCaml if contenant => format!(r"^\s*module\s+{n}\b"),
        Langage::OCaml => format!(r"^\s*(?:let(?:\s+rec)?|and)\s+{n}\b"),
    };
    // Une constante ou un type, au bord de la ligne : ailleurs, ce serait une variable de passage.
    let nomme = match l {
        Langage::JavaScript => format!(r"^(?:export\s+)?(?:declare\s+)?(?:const\s+enum|const|let|var|type|interface|enum|namespace)\s+{n}(?:[^\w$]|$)"),
        Langage::Python => format!(r"^{n}\s*(?::[^=]+)?=(?:[^=]|$)"),
        Langage::Rust => format!(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const|static|type)\s+(?:mut\s+)?{n}\b"),
        _ => return Regex::new(&texte).unwrap(),
    };
    Regex::new(&format!("{texte}|{nomme}")).unwrap()
}

/// Première et dernière lignes, à partir de 0, de ce qui commence à cette ligne.
fn etendue(lignes: &[String], debut: usize, l: Langage) -> Option<(usize, usize)> {
    let creux = |x: &str| x.len() - x.trim_start().len();
    let mut profondeur = 0i32;
    if matches!(l, Langage::Python | Langage::OCaml) {
        let suite = |x: &str| match l {
            Langage::Python => x.starts_with(LONGUE),
            _ => ["|", ")", "in ", "end", ";;"].iter().any(|d| x.starts_with(d)),
        };
        let marge = creux(&lignes[debut]);
        let mut fin = debut;
        for (i, x) in lignes.iter().enumerate().skip(debut) {
            if i > debut && profondeur <= 0 && !x.trim().is_empty() && creux(x) <= marge && !suite(x.trim_start()) {
                break;
            }
            profondeur += x.matches(['(', '[', '{']).count() as i32 - x.matches([')', ']', '}']).count() as i32;
            if !x.trim().is_empty() {
                fin = i;
            }
        }
        // La fin du bloc qui la contient n'appartient pas à la fonction.
        while l == Langage::OCaml && fin > debut && creux(&lignes[fin]) < marge {
            fin -= 1;
        }
        let decorateurs = lignes[..debut].iter().rev().take_while(|x| x.trim_start().starts_with('@')).count();
        return Some((debut - decorateurs, fin));
    }
    let mut corps = false; // l'accolade du corps est ouverte
    for (i, x) in lignes.iter().enumerate().skip(debut) {
        for (k, c) in x.char_indices() {
            match c {
                '{' if profondeur == 0 => (corps, profondeur) = (true, 1),
                '(' | '[' | '{' => profondeur += 1,
                ')' | ']' | '}' => {
                    profondeur -= 1;
                    if c == '}' && profondeur == 0 && corps {
                        // En TypeScript, un type entre accolades précède parfois la valeur, ou se combine à un autre.
                        // Dans une page, une accolade ferme une valeur : `<Carte prix={x} nom="a" />`.
                        let suite = x[k + 1..].trim_start();
                        let attribut = suite.trim_start_matches(|c: char| c.is_alphanumeric() || c == '-');
                        if l == Langage::JavaScript && (suite.starts_with(['=', '&', '|', '[', '>', '/', '<']) || attribut.len() < suite.len() && attribut.starts_with('=')) {
                            corps = false;
                            continue;
                        }
                        return Some((debut, i));
                    }
                }
                // En C et en Java, sans corps, c'est un appel ou une déclaration.
                ';' if profondeur == 0 => return (!matches!(l, Langage::C | Langage::Java)).then_some((debut, i)),
                _ => {}
            }
        }
        // Une fonction d'une ligne, sans accolades : `f <- function(x) x + 1` ou `const f = x => x + 1`.
        let suite = lignes[i + 1..].iter().map(|x| x.trim_start()).find(|x| !x.is_empty()).unwrap_or("");
        let en_cours = x.trim_end().ends_with(['=', '>', '+', '-', '*', '/', '&', '|', ',', '%', '<']) || suite.starts_with(['{', '.', '+', '|', '?', ':']) || l == Langage::JavaScript && suite.starts_with('<');
        let sans_corps = l == Langage::R && i == debut && x.trim_end().ends_with(')') && x.matches('(').count() == 1;
        if matches!(l, Langage::R | Langage::JavaScript) && profondeur == 0 && !en_cours && !sans_corps {
            return Some((debut, i));
        }
    }
    None
}

/// Le texte sans ses espaces inutiles. En Python, le rang du retrait reste : il change le sens.
fn compacter(lignes: &[&str], nues: &[String], l: Langage) -> String {
    let mot = |c: char| c.is_alphanumeric() || c == '_';
    let (mut sortie, mut marges, mut profondeur) = (String::new(), vec![], 0i32);
    for (x, nue) in lignes.iter().zip(nues).filter(|x| !x.0.trim().is_empty()) {
        if l == Langage::Python && profondeur <= 0 && !nue.trim().is_empty() {
            let marge = x.len() - x.trim_start().len();
            marges.retain(|m| *m < marge);
            marges.push(marge);
            sortie += &format!("\n{}:", marges.len());
        }
        profondeur += nue.matches(['(', '[', '{']).count() as i32 - nue.matches([')', ']', '}']).count() as i32;
        for m in x.split_whitespace() {
            if sortie.ends_with(mot) && m.starts_with(mot) {
                sortie.push(' ');
            }
            sortie += m;
        }
    }
    sortie
}

/// Les espaces écrits dans les chaînes de caractères, que `compacter` ne voit pas : « 1 000 » et « 1000 » s'affichent autrement.
/// Vide si aucune chaîne n'en contient. Le retrait d'une chaîne sur plusieurs lignes ne compte pas.
fn chaines(lignes: &[&str], nues: &[String]) -> String {
    let mut sortie = String::new();
    for (x, nue) in lignes.iter().zip(nues) {
        let dedans: String = x.chars().zip(nue.chars()).filter(|c| ['_', LONGUE].contains(&c.1)).map(|c| c.0).collect();
        let suite = nue.starts_with(['_', LONGUE]) && x.starts_with(char::is_whitespace);
        sortie += if suite { dedans.trim_start() } else { &dedans };
    }
    // `empreinte` réduit les suites d'espaces : ici, chacun compte.
    if sortie.contains(char::is_whitespace) { sortie.replace(char::is_whitespace, "\u{1}") } else { String::new() }
}

/// Vrai si le code n'a pas changé depuis cette empreinte. Celles d'avant la 0.11.0 n'ont pas la partie sur les chaînes.
pub fn meme_code(connue: &str, actuelle: &str) -> bool {
    connue == actuelle || (!connue.contains('.') && actuelle.split('.').next() == Some(connue))
}

pub struct Fonction {
    pub texte: String,
    /// Ne change pas quand seuls les espaces changent.
    pub empreinte: String,
}

/// La fonction de ce nom, ou la raison qui empêche de la suivre.
pub fn trouver(fichier: &str, texte: &str, nom: &str) -> Result<Fonction, String> {
    let l = langage(fichier).ok_or(t!("langage non suivi", "language not supported"))?;
    let texte = texte.replace("\r\n", "\n");
    let lignes: Vec<&str> = texte.split('\n').collect();
    let nues: Vec<String> = sans_textes(&texte, l).into_iter().collect::<String>().split('\n').map(str::to_string).collect();
    let dans = |nom: &str, contenant: bool, (debut, fin): (usize, usize)| -> Vec<(usize, usize)> {
        let m = motif(l, nom, contenant);
        (debut..=fin).filter(|i| m.is_match(&nues[*i])).filter_map(|i| etendue(&nues, i, l)).collect()
    };
    let tout = (0, nues.len() - 1);
    let mut trouvees = dans(nom, false, tout);
    if trouvees.is_empty() && let Some((classe, methode)) = nom.rsplit_once('.') {
        let classe = classe.rsplit('.').next().unwrap();
        trouvees = dans(classe, true, tout).into_iter().filter(|x| x.1 > x.0).flat_map(|(a, b)| dans(methode, false, (a + 1, b))).collect();
        trouvees.sort();
        trouvees.dedup();
    }
    // Le constructeur d'une classe Java porte le nom de la classe : seul le plus large compte.
    let larges = trouvees.clone();
    trouvees.retain(|x| !larges.iter().any(|y| y != x && y.0 <= x.0 && y.1 >= x.1));
    match trouvees[..] {
        [] => Err(f!("fonction introuvable : {nom} n'est pas dans {fichier}", "function not found: {nom} is not in {fichier}")),
        [(a, b)] => {
            let (code, dedans) = (empreinte(&compacter(&lignes[a..=b], &nues[a..=b], l)), chaines(&lignes[a..=b], &nues[a..=b]));
            let empreinte = if dedans.is_empty() { code } else { format!("{code}.{}", empreinte(&dedans)) };
            Ok(Fonction { texte: lignes[a..=b].join("\n"), empreinte })
        }
        _ => {
            let l: Vec<String> = trouvees.iter().map(|x| (x.0 + 1).to_string()).collect();
            Err(f!("fonction ambiguë : {nom} est défini {} fois dans {fichier}, lignes {}. Précise « Classe.{nom} », ou cite un passage avec « :: »", "ambiguous function: {nom} is defined {} times in {fichier}, lines {}. Write “Class.{nom}”, or quote a passage with “::”", l.len(), l.join(", ")))
        }
    }
}

/// Ce que nomme une définition.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Genre {
    Classe,
    /// Un bloc qui range des méthodes sans rien définir : `impl Panier`.
    Bloc,
    Fonction,
    Methode,
    /// Une constante ou un type.
    Nom,
}

pub struct Definition {
    pub nom: String,
    pub classe: String,
    pub genre: Genre,
    /// Lignes comptées à partir de 0. `ligne` porte le nom, `debut` ses décorateurs.
    pub ligne: usize,
    pub debut: usize,
    pub fin: usize,
    pub par_defaut: bool,
}

impl Definition {
    pub fn entier(&self) -> String {
        if self.classe.is_empty() { self.nom.clone() } else { format!("{}.{}", self.classe, self.nom) }
    }
}

/// Un mot du code : `avant` est le préfixe de `prix.total`, `appel` dit qu'une parenthèse le suit.
pub struct Mot<'a> {
    pub nom: &'a str,
    pub avant: &'a str,
    pub appel: bool,
    /// Vient après un point, même si ce qui précède n'est pas un nom : `f().total`.
    pub membre: bool,
    /// Le préfixe suit lui-même un point : `a.prix.total`.
    pub apres_membre: bool,
}

/// Comme `sans_textes`, mais garde le code écrit dans une chaîne (`${total(x)}`, `f"{total(x)}"`), et n'ouvre pas de
/// chaîne sur l'apostrophe d'un texte affiché. À part, pour ne pas changer l'empreinte des preuves déjà relues.
fn pour_la_carte(texte: &str, l: Langage) -> Vec<char> {
    if !matches!(l, Langage::JavaScript | Langage::Python) {
        return sans_textes(texte, l);
    }
    let c: Vec<char> = texte.chars().collect();
    let mut prepare = c.clone();
    let suit = |i: usize, t: &str| t.chars().enumerate().all(|(k, x)| c.get(i + k) == Some(&x));
    // Pour chaque modèle ouvert, combien d'accolades il reste à refermer avant d'y revenir.
    let mut ouverts: Vec<usize> = vec![];
    let mut dans_modele = false;
    let mut i = 0;
    while i < c.len() {
        if dans_modele {
            match c[i] {
                '\\' => i += 1,
                '`' => dans_modele = false,
                '$' if suit(i, "${") => {
                    prepare[i] = ' ';
                    prepare[i + 1] = ' ';
                    (dans_modele, i) = (false, i + 2);
                    ouverts.push(0);
                    continue;
                }
                _ => {}
            }
            if i < c.len() && c[i] != '\n' {
                prepare[i] = ' ';
            }
            i += 1;
            continue;
        }
        let commentaire = match l {
            Langage::JavaScript if suit(i, "//") => Some("\n"),
            Langage::JavaScript if suit(i, "/*") => Some("*/"),
            Langage::Python if c[i] == '#' => Some("\n"),
            Langage::Python if suit(i, "\"\"\"") => Some("\"\"\""),
            Langage::Python if suit(i, "'''") => Some("'''"),
            _ => None,
        };
        if let Some(fin) = commentaire {
            i += if fin == "\n" { 1 } else { fin.len() };
            while i < c.len() && !suit(i, fin) {
                i += 1;
            }
            i += if fin == "\n" { 0 } else { fin.len() };
            continue;
        }
        match c[i] {
            '`' if l == Langage::JavaScript => {
                prepare[i] = ' ';
                dans_modele = true;
            }
            '{' if !ouverts.is_empty() => *ouverts.last_mut().unwrap() += 1,
            '}' if ouverts.last() == Some(&0) => {
                ouverts.pop();
                prepare[i] = ' ';
                dans_modele = true;
            }
            '}' if !ouverts.is_empty() => *ouverts.last_mut().unwrap() -= 1,
            marque @ ('"' | '\'') => {
                let mut j = i + 1;
                while j < c.len() && c[j] != marque && c[j] != '\n' {
                    j += if c[j] == '\\' { 2 } else { 1 };
                }
                if c.get(j) != Some(&marque) {
                    if l == Langage::JavaScript {
                        prepare[i] = ' ';
                    }
                } else {
                    if l == Langage::Python && i > 0 && matches!(c[i - 1], 'f' | 'F') {
                        // `f"{a} et {b}"` se lit comme `"" a "" b ""`.
                        let (mut dehors, mut cite) = (true, None);
                        for k in i..=j {
                            match c[k] {
                                x if cite.is_some() => cite = cite.filter(|c| *c != x),
                                '"' | '\'' if !dehors => cite = Some(c[k]),
                                '{' => dehors = false,
                                '}' => dehors = true,
                                _ if !dehors => continue,
                                _ => {}
                            }
                            prepare[k] = ' ';
                        }
                    }
                    i = j;
                }
            }
            _ => {}
        }
        i += 1;
    }
    sans_textes(&prepare.into_iter().collect::<String>(), l)
}

/// Un fichier de code, avec et sans ses chaînes et ses commentaires.
pub struct Source {
    langage: Option<Langage>,
    pub sans_commentaires: String,
    lignes: Vec<String>,
    nues: Vec<String>,
}

/// Des mots qui précèdent une parenthèse sans être des fonctions.
const MOTS_CLES: [&str; 20] = ["if", "for", "while", "switch", "catch", "return", "function", "else", "new", "throw", "do", "with", "sizeof", "match", "elif", "not", "and", "or", "in", "assert"];

type Motifs = Vec<(Genre, Regex)>;

fn motifs(l: Langage) -> &'static [(Genre, Regex)] {
    use std::sync::OnceLock;
    static TOUS: OnceLock<Vec<(Langage, Motifs)>> = OnceLock::new();
    let tous = TOUS.get_or_init(|| {
        let visible = r"^\s*(?:pub(?:\([^)]*\))?\s+)?";
        let java = r"^\s*(?:@\w+\s+)*(?:(?:public|private|protected|static|final|abstract|sealed|synchronized|default)\s+)*";
        [
            (Langage::Python, vec![(Genre::Classe, r"^\s*class\s+(\w+)".to_string()), (Genre::Fonction, r"^\s*(?:async\s+)?def\s+(\w+)".into()), (Genre::Nom, r"^([A-Z][A-Z0-9_]+)\s*(?::[^=]+)?=(?:[^=]|$)".into())]),
            (Langage::R, vec![(Genre::Fonction, r"^([\w.]+)\s*(?:<<?-|=)\s*(?:function\b|\\\()".into())]),
            (Langage::JavaScript, vec![
                (Genre::Classe, r"^\s*(?:export\s+)?(?:default\s+)?(?:abstract\s+)?class\s+(\w+)".into()),
                (Genre::Fonction, r"^\s*(?:export\s+)?(?:default\s+)?(?:async\s+)?function\b\s*\*?\s*([\w$]+)".into()),
                (Genre::Nom, r"^(?:export\s+)?(?:declare\s+)?(?:const\s+enum|const|let|var|type|interface|enum|namespace)\s+([\w$]+)".into()),
                (Genre::Methode, r"^\s+(?:(?:static|async|get|set|public|private|protected|override)\s+)*([\w$]+)\s*(?:<[^>]*>)?\((?:[^;]*\)\s*(?::[^{;]+)?\{.*|[^;)]*)$".into()),
            ]),
            (Langage::Rust, vec![
                (Genre::Fonction, format!(r"{visible}(?:(?:default|const|async|unsafe|extern)\s+(?:_+\s+)?)*fn\s+(\w+)")),
                (Genre::Classe, format!(r"{visible}(?:unsafe\s+)?(?:struct|enum|trait|union)\s+(\w+)")),
                (Genre::Bloc, r"^\s*(?:unsafe\s+)?impl\b(?:<[^{]*?>)?\s*(?:[^{]*\bfor\s+)?&?(?:'\w+\s+)?(\w+)".into()),
                (Genre::Nom, format!(r"{visible}(?:const|static|type)\s+(?:mut\s+)?(\w+)\s*[:=<]")),
            ]),
            (Langage::C, vec![(Genre::Classe, r"^\s*(?:typedef\s+)?(?:struct|enum|union)\s+(\w+)\s*\{?\s*$".into()), (Genre::Fonction, r"^(?:[A-Za-z_][\w*\s]*[\s*])?(\w+)\s*\([^;]*$".into())]),
            (Langage::Java, vec![(Genre::Classe, format!(r"{java}(?:class|interface|enum|record)\s+(\w+)")), (Genre::Methode, format!(r"{java}(?:<[^>]*>\s*)?(?:[\w<>\[\],.?]+\s+)?(\w+)\s*\("))]),
            (Langage::OCaml, vec![(Genre::Classe, r"^\s*module\s+(\w+)\s*(?::[^=]*)?=\s*struct".into()), (Genre::Fonction, r"^\s*(?:let(?:\s+rec)?|and)\s+(\w+)".into())]),
        ].into_iter().map(|(l, x)| (l, x.into_iter().map(|(g, m)| (g, Regex::new(&m).unwrap())).collect())).collect()
    });
    tous.iter().find(|x| x.0 == l).map_or(&[], |x| &x.1)
}

impl Source {
    pub fn lire(fichier: &str, texte: &str) -> Source {
        let texte = texte.replace("\r\n", "\n");
        let l = langage(fichier);
        let Some(l) = l else {
            return Source { langage: None, sans_commentaires: texte, lignes: vec![], nues: vec![] };
        };
        let nu = pour_la_carte(&texte, l);
        let sans_commentaires = texte.chars().zip(&nu).map(|(c, n)| if *n == ' ' { ' ' } else { c }).collect();
        Source { langage: Some(l), sans_commentaires, lignes: texte.split('\n').map(str::to_string).collect(), nues: nu.into_iter().collect::<String>().split('\n').map(str::to_string).collect() }
    }

    pub fn lignes(&self) -> usize {
        self.lignes.len().max(self.sans_commentaires.lines().count())
    }

    pub fn ligne(&self, i: usize) -> &str {
        &self.lignes[i]
    }

    /// Les définitions du fichier, sans celles qui vivent à l'intérieur d'une fonction.
    pub fn definitions(&self) -> Vec<Definition> {
        let Some(l) = self.langage else { return vec![] };
        let mut toutes: Vec<Definition> = vec![];
        for (i, x) in self.nues.iter().enumerate() {
            let dedans = toutes.iter().rposition(|d| d.debut < i && i <= d.fin);
            // À l'intérieur d'une fonction ou d'une constante, tout est local.
            if dedans.is_some_and(|k| !matches!(toutes[k].genre, Genre::Classe | Genre::Bloc)) {
                continue;
            }
            let Some((genre, nom)) = motifs(l).iter().find_map(|(g, m)| m.captures(x).map(|c| (*g, c[1].to_string()))) else { continue };
            if MOTS_CLES.contains(&nom.as_str()) || genre == Genre::Methode && (dedans.is_none() || MOTS_CLES.contains(&x.split_whitespace().next().unwrap_or(""))) {
                continue;
            }
            let Some((debut, fin)) = etendue(&self.nues, i, l) else { continue };
            let classe = dedans.map_or(String::new(), |k| toutes[k].nom.clone());
            toutes.push(Definition { nom, classe, genre, ligne: i, debut, fin, par_defaut: x.contains("export default") });
        }
        // `export default Panier;` à la fin du fichier.
        for x in &self.nues {
            if let Some(nom) = x.trim().strip_prefix("export default ") {
                let nom = nom.trim_end_matches(';').trim();
                toutes.iter_mut().filter(|d| d.nom == nom && d.classe.is_empty()).for_each(|d| d.par_defaut = true);
            }
        }
        toutes.retain(|d| d.genre != Genre::Bloc);
        toutes
    }

    /// Chaque mot du code, avec sa ligne, hors des chaînes et des commentaires.
    pub fn mots(&self, f: &mut impl FnMut(usize, Mot)) {
        let r = self.langage == Some(Langage::R);
        let lettre = |c: char| c.is_alphanumeric() || c == '_' || c == '$' && self.langage == Some(Langage::JavaScript) || c == '.' && r;
        for (i, x) in self.nues.iter().enumerate() {
            let (mut avant, mut avant_membre, mut fin) = ("", false, 0);
            while let Some(debut) = x[fin..].find(lettre).map(|k| k + fin) {
                let entre = x[fin..debut].trim();
                fin = x[debut..].find(|c| !lettre(c)).map_or(x.len(), |k| k + debut);
                let nom = &x[debut..fin];
                let lie = [".", "::", "->", "?."].contains(&entre) && !avant.is_empty();
                let membre = lie || entre.ends_with('.') && !entre.ends_with("..") || entre.ends_with("->") || entre.ends_with("::");
                let suite = x[fin..].trim_start();
                let appel = suite.starts_with('(') || suite.starts_with("!(") || entre.ends_with('<') && self.langage == Some(Langage::JavaScript) || self.langage == Some(Langage::OCaml);
                if !nom.starts_with(|c: char| c.is_ascii_digit()) && !MOTS_CLES.contains(&nom) && !nom.chars().all(|c| c == '_') {
                    f(i, Mot { nom, avant: if lie { avant } else { "" }, appel, membre, apres_membre: avant_membre });
                }
                (avant, avant_membre) = (nom, membre);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(f: &str, t: &str, n: &str) -> String {
        trouver(f, t, n).unwrap_or_else(|x| panic!("{x}")).empreinte
    }
    fn texte(f: &str, t: &str, n: &str) -> String {
        trouver(f, t, n).unwrap_or_else(|x| panic!("{x}")).texte
    }

    #[test]
    fn python() {
        let t = "import x\n\n@cache\ndef total(a,\n          b=(1, 2)):\n    \"\"\"Une } accolade\ndef faux():\n\"\"\"\n    if a:\n        return a+b  # somme\n    return 0\n\nclass Panier:\n    def total(self):\n        return 1\n\nclass Autre:\n    def total(self): return 2\n";
        assert!(trouver("a.py", t, "total").err().unwrap().contains("3 fois"));
        assert!(trouver("a.py", t, "rien").err().unwrap().contains("introuvable"));
        assert_eq!(texte("a.py", t, "Panier.total"), "    def total(self):\n        return 1");
        let seul = t.split("class Panier").next().unwrap();
        assert!(texte("a.py", seul, "total").starts_with("@cache") && texte("a.py", seul, "total").ends_with("return 0"));
        // Les espaces ne comptent pas, le retrait qui change le sens et le code comptent.
        let base = e("a.py", seul, "total");
        assert_eq!(base, e("a.py", &seul.replace("a+b", "a + b").replace("    ", "  ").replace('\n', "\r\n"), "total"));
        assert_eq!(base, e("a.py", &format!("y = 2\n{seul}\ndef autre(): pass\n"), "total"));
        assert_ne!(base, e("a.py", &seul.replace("    return 0", "        return 0"), "total"));
        assert_ne!(base, e("a.py", &seul.replace("a+b", "a-b"), "total"));
        assert_ne!(base, e("a.py", &seul.replace("b=(1, 2)", "b=(1, 3)"), "total"));
    }

    #[test]
    fn les_espaces_d_un_texte_comptent() {
        let t = "def dire(a):\n    # deux  mots\n    x_y = a+1\n    return \"prix : 1 000 euros\"\n";
        let base = e("a.py", t, "dire");
        assert_ne!(base, e("a.py", &t.replace("1 000", "1000"), "dire"));
        assert_ne!(base, e("a.py", &t.replace("prix : ", "prix :  "), "dire"));
        assert_eq!(base, e("a.py", &t.replace("a+1", "a + 1").replace("deux  mots", "deux mots").replace("    ", "  "), "dire"));
        // Une empreinte écrite par une version plus ancienne reste valable, et voit toujours un changement du code.
        let ancienne = base.split('.').next().unwrap();
        assert!(ancienne != base && meme_code(ancienne, &base) && meme_code(&base, &base));
        assert!(!meme_code(ancienne, &e("a.py", &t.replace("a+1", "a+2"), "dire")));
        assert!(!meme_code(&base, &e("a.py", &t.replace("1 000", "1000"), "dire")));
    }

    #[test]
    fn langage_r() {
        let t = "prix.total <- function(x, y = \"}\") {\n  if (x > 0) { x * y } else { 0 } # }\n}\ncarre = function(x) x^2\nlong <- function(x)\n  x + 1\nautre <- \\(x) x\nprix.total(3)\n";
        assert_eq!(texte("a.R", t, "prix.total").lines().count(), 3);
        assert_eq!(texte("a.R", t, "carre"), "carre = function(x) x^2");
        assert_eq!(texte("a.R", t, "long"), "long <- function(x)\n  x + 1");
        assert_eq!(texte("a.R", t, "autre"), "autre <- \\(x) x");
    }

    #[test]
    fn javascript() {
        let t = "export async function total(a, b = {}) {\n  // }\n  return `}${a}` + b\n}\nconst double = (x) => x * 2;\nconst tri = async (x) => {\n  return x\n}\nclass Panier {\n  static vider(x: number): void {\n    total(x)\n  }\n}\ntotal(3)\n";
        assert_eq!(texte("a.ts", t, "total").lines().count(), 4);
        assert_eq!(texte("a.ts", t, "double"), "const double = (x) => x * 2;");
        assert_eq!(texte("a.ts", t, "tri").lines().count(), 3);
        assert_eq!(texte("a.ts", t, "Panier.vider").lines().count(), 3);
        let t = "export const TAUX: { a: number } = {\n  a: 1,\n}\nexport interface Lot extends Base {\n  prix: number\n}\nexport type Etat =\n  | 'neuf'\n  | 'vendu'\nexport type Deux = { a: 1 } & {\n  b: 2\n}\nconst listes = [\n  1,\n]\nexport const schema = z.object({\n  prix: z.number(),\n})\nexport const enum Sens { Haut }\nfunction f() {\n  const TAUX = 3\n}\n";
        for (nom, lignes) in [("TAUX", 3), ("Lot", 3), ("Etat", 3), ("Deux", 3), ("listes", 3), ("schema", 3), ("Sens", 1)] {
            assert_eq!(texte("a.ts", t, nom).lines().count(), lignes, "{nom} : {}", texte("a.ts", t, nom));
        }
        assert_ne!(e("a.ts", t, "Deux"), e("a.ts", &t.replace("b: 2", "b: 3"), "Deux"));
    }

    #[test]
    fn rust() {
        let t = "pub struct Panier<'a> {\n    x: &'a str,\n}\nimpl<'a> Panier<'a> {\n    pub fn total(&self) -> [u8; 2] {\n        let c = '}'; let d = \"}\";\n        [1, 2]\n    }\n}\npub(crate) const fn total() -> u8 { 1 }\nstruct Vide;\n";
        assert_eq!(texte("a.rs", t, "Panier.total").lines().count(), 4);
        assert_eq!(texte("a.rs", t, "Panier").lines().count(), 3);
        assert_eq!(texte("a.rs", t, "Vide"), "struct Vide;");
        assert_eq!(texte("a.rs", "pub const MAX: [u8; 2] = [\n    1, 2\n];\n", "MAX").lines().count(), 3);
        assert_eq!(texte("a.py", "TAUX: float = 0.2\nLISTE = [\n    1,\n]\nif TAUX == 3: pass\n", "LISTE").lines().count(), 3);
        assert_eq!(texte("a.py", "TAUX: float = 0.2\nx = TAUX\n", "TAUX"), "TAUX: float = 0.2");
        assert!(trouver("a.rs", t, "total").is_err());
    }

    #[test]
    fn langage_c() {
        let t = "#include <a.h>\nstatic int total(int a, char *b);\n\nstatic int total(int a,\n                 char *b)\n{\n    /* } */\n    if (a) { return total(a - 1, \"}\"); }\n    return '}';\n}\nstruct panier {\n    int x;\n};\nchar *\nnom(void) { return 0; }\n";
        assert_eq!(texte("a.c", t, "total").lines().count(), 7);
        assert_eq!(texte("a.c", t, "panier").lines().count(), 3);
        assert_eq!(texte("a.c", t, "nom"), "nom(void) { return 0; }");
        assert_eq!(e("a.c", t, "total"), e("a.c", &t.replace("a - 1", "a-1").replace("\n{", " {"), "total"));
    }

    #[test]
    fn java() {
        let t = "public class Panier {\n    public Panier(int a) { this.a = a; }\n    @Override\n    public static <T> List<T> total(int a)\n            throws Erreur {\n        return total(a - 1);\n    }\n    int vide() { return 1; }\n    int vide(int a) { return 2; }\n}\n";
        assert_eq!(texte("A.java", t, "total").lines().count(), 4);
        assert_eq!(texte("A.java", t, "Panier").lines().count(), 10);
        assert!(trouver("A.java", t, "Panier.vide").err().unwrap().contains("2 fois"));
    }

    #[test]
    fn ocaml() {
        let t = "(* let total = 0 *)\nlet rec total l = match l with\n  | [] -> 0\n  | x :: r -> x + total r\n\nand autre (x : 'a) = x\nmodule Panier = struct\n  let vide = \"let\"\n  let plein = 1\nend\nlet fin = 2\n";
        assert_eq!(texte("a.ml", t, "total").lines().count(), 3);
        assert_eq!(texte("a.ml", t, "autre"), "and autre (x : 'a) = x");
        assert_eq!(texte("a.ml", t, "Panier.plein"), "  let plein = 1");
    }

    #[test]
    fn seules_les_preuves_vers_du_code_sont_visees() {
        assert_eq!(visee("src/a.py#total"), Some(("src/a.py", "total")));
        assert!(visee("notes.txt#total").is_none() && visee("src/a.py :: x # y").is_none() && visee("src/a.py").is_none());
    }
}
