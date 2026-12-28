//! Une preuve qui vise une fonction du code : `src/prix.py#total`, ou `src/prix.py#Panier.total`.
//!
//! Le texte est découpé sans analyseur complet : assez pour trouver où une fonction commence et finit, et pour
//! ignorer les espaces. Un langage absent d'ici se cite par un passage : `fichier :: passage`.

use crate::texte::empreinte;
use regex::Regex;

#[derive(Clone, Copy, PartialEq)]
enum Langage {
    Python,
    R,
    JavaScript,
    Rust,
    C,
    Java,
    OCaml,
}

fn langage(fichier: &str) -> Option<Langage> {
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
                        if l == Langage::JavaScript && x[k + 1..].trim_start().starts_with(['=', '&', '|', '[']) {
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
        let en_cours = x.trim_end().ends_with(['=', '>', '+', '-', '*', '/', '&', '|', ',', '%', '<']) || suite.starts_with(['{', '.', '+', '|', '?', ':']);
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
        [(a, b)] => Ok(Fonction { texte: lignes[a..=b].join("\n"), empreinte: empreinte(&compacter(&lignes[a..=b], &nues[a..=b], l)) }),
        _ => {
            let l: Vec<String> = trouvees.iter().map(|x| (x.0 + 1).to_string()).collect();
            Err(f!("fonction ambiguë : {nom} est défini {} fois dans {fichier}, lignes {}. Précise « Classe.{nom} », ou cite un passage avec « :: »", "ambiguous function: {nom} is defined {} times in {fichier}, lines {}. Write “Class.{nom}”, or quote a passage with “::”", l.len(), l.join(", ")))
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
