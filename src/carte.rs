//! La carte du code : par dossier, fichier ou fonction, ce qui s'y trouve, ce qui s'en sert, et les notes qui en parlent.
//!
//! Elle est calculée à la demande et ne s'écrit nulle part. Le code est lu sans analyseur complet : un lien n'est dit
//! sûr que si un import, ou le même fichier, le prouve. Les autres sont marqués « peut-être ».

use crate::fonction::{Definition, Genre, Langage, Mot, Source, langage};
use crate::memoire::{Memoire, en_parallele, normaliser, parent};
use crate::note::{Note, lire_texte};
use crate::oreille::voisins;
use crate::texte::{citations, tokens};
use crate::vue::part;
use crate::{Demande, Resultat, montrer, proche};
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::path::Path;
use std::sync::LazyLock;

/// Ce qu'un fichier fait entrer d'un autre.
#[derive(Default)]
struct Entree {
    /// Nom employé ici, fichier d'où il vient, nom là-bas.
    noms: Vec<(String, usize, String)>,
    /// Préfixe employé ici (`prix.total`), et son fichier.
    prefixes: Vec<(String, usize)>,
    /// Fichiers dont tous les noms sont visibles.
    ouverts: BTreeSet<usize>,
    fichiers: BTreeSet<usize>,
    /// Imports qui visent ce projet, mais dont le fichier n'a pas été retrouvé.
    perdus: BTreeSet<String>,
    /// Dossiers des paquets que visent ces imports perdus.
    paquets_perdus: BTreeSet<String>,
    /// Lignes d'import : un nom qui s'y trouve n'est pas encore employé.
    lignes: BTreeSet<usize>,
}

struct Fichier {
    chemin: String,
    langage: Option<Langage>,
    source: Source,
    definitions: Vec<Definition>,
}

impl Fichier {
    /// Les noms des paramètres d'une fonction, en Python et en JavaScript. Ni les types ni les valeurs par défaut.
    fn parametres(&self, d: &Definition) -> BTreeSet<String> {
        let mut noms = BTreeSet::new();
        if !matches!(self.langage, Some(Langage::Python | Langage::JavaScript)) || matches!(d.genre, Genre::Classe | Genre::Bloc) {
            return noms;
        }
        let texte: String = self.source.sans_commentaires.lines().skip(d.ligne).take(d.fin - d.ligne + 1).flat_map(|l| [l, "\n"]).collect();
        let suite = texte.find(d.nom.as_str()).map_or("", |i| &texte[i + d.nom.len()..]);
        // `const total = PRIX.map((x) => …)` n'a pas de paramètres : la parenthèse doit suivre le nom, ou `=`.
        let Some(debut) = suite.find('(').filter(|i| !suite[..*i].contains([';', '{', '.', '\n']) || suite.starts_with('<')) else { return noms };
        let entre = suite[..debut].rsplit('=').next().unwrap_or("").trim();
        if suite[..debut].contains('=') && !["", "async", "function", "async function"].contains(&entre) {
            return noms;
        }
        let (mut fermer, mut mot, mut muet): (Vec<char>, String, Option<usize>) = (vec![], String::new(), None);
        // La flèche d'un type `() => void` ne ferme rien.
        for c in suite[debut..].replace("=>", "  ").chars() {
            if c.is_alphanumeric() || c == '_' || c == '$' {
                mot.push(c);
                continue;
            }
            // `{ a: b }` nomme `b`, mais `x: Type` nomme `x`.
            let defait = fermer.len() > 1 && muet.is_none();
            if !mot.is_empty() && muet.is_none() && !(c == ':' && defait) && !mot.starts_with(|x: char| x.is_ascii_digit()) {
                noms.insert(std::mem::take(&mut mot));
            }
            mot.clear();
            match c {
                '(' | '{' | '[' | '<' => fermer.push(c),
                ')' | '}' | ']' | '>' => {
                    fermer.pop();
                    if muet.is_some_and(|m| fermer.len() < m) {
                        muet = None;
                    }
                    if fermer.is_empty() {
                        break;
                    }
                }
                ',' if muet == Some(fermer.len()) => muet = None,
                ':' if !defait && muet.is_none() => muet = Some(fermer.len()),
                '=' if muet.is_none() => muet = Some(fermer.len()),
                _ => {}
            }
        }
        noms
    }
}

/// Une définition : son fichier, et sa place dedans. `None` : le fichier hors de toute fonction.
type Place = (usize, Option<usize>);

pub struct Carte {
    fichiers: Vec<Fichier>,
    entrees: Vec<Entree>,
    /// Qui se sert de quoi. Vrai si c'est sûr.
    liens: BTreeMap<(Place, Place), bool>,
}

/// Des méthodes si courantes que leur nom ne dit rien de leur classe.
const COURANTES: [&str; 34] = [
    "get", "set", "push", "pop", "map", "filter", "open", "close", "read", "write", "join", "split", "find", "send", "init", "update", "delete", "remove", "start", "stop", "clear",
    "append", "insert", "keys", "values", "items", "next", "load", "save", "parse", "format", "clone", "render", "reset",
];

/// Tous les fichiers du projet, sans ce que Git ignore ni les bibliothèques.
pub fn fichiers_du_projet(mem: &Memoire) -> Vec<String> {
    fn parcourir(dossier: &Path, prefixe: &str, sortie: &mut Vec<String>) {
        for e in std::fs::read_dir(dossier).into_iter().flatten().flatten() {
            let nom = e.file_name().to_string_lossy().into_owned();
            match e.file_type() {
                _ if nom.starts_with('.') => {}
                Ok(t) if t.is_dir() => parcourir(&e.path(), &format!("{prefixe}{nom}/"), sortie),
                Ok(t) if t.is_file() => sortie.push(format!("{prefixe}{nom}")),
                _ => {}
            }
        }
    }
    let mut noms = match crate::git(&mem.racine, &["ls-files", "-co", "--exclude-standard"]) {
        Ok(t) => t.lines().map(str::to_string).collect(),
        Err(_) => {
            let mut l = vec![];
            parcourir(&mem.racine, "", &mut l);
            l
        }
    };
    noms.retain(|n| {
        let sauf = |d: &str| ["node_modules", "target", "vendor", "dist", "build", "__pycache__", "venv"].contains(&d);
        !parent(n).split('/').any(sauf)
    });
    noms.sort();
    noms.dedup();
    noms
}

/// Ses fichiers de code et ses pages.
fn lister(mem: &Memoire) -> Vec<String> {
    let mut noms = fichiers_du_projet(mem);
    noms.retain(|n| (langage(n).is_some() || est_page(n)) && !n.ends_with(".min.js") && mem.racine.join(n).is_file());
    noms
}

fn est_page(nom: &str) -> bool {
    nom.ends_with(".html") || nom.ends_with(".htm")
}

pub fn est_test(chemin: &str) -> bool {
    static TEST: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(^|/)(tests?|__tests__|spec)/|(^|/)test_[^/]*$|[._-](test|spec)\.\w+$|Test\.java$").unwrap());
    TEST.is_match(chemin)
}

/// Les fichiers du projet, retrouvés par leur chemin ou par sa fin.
struct Annuaire<'a> {
    exacts: HashMap<&'a str, usize>,
    par_nom: HashMap<&'a str, Vec<usize>>,
    chemins: Vec<&'a str>,
    paquets: Vec<Paquet>,
}

/// Un paquet JavaScript de ce dépôt, que les autres importent par son nom : `@atelier/prix`.
struct Paquet {
    nom: String,
    dossier: String,
    /// Ce qu'il ouvre aux autres, et les fichiers qui peuvent l'être : `./calcul` mène à `src/calcul.ts`.
    portes: Vec<(String, Vec<String>)>,
}

/// Toutes les adresses d'une entrée d'`exports`, quelle que soit la condition (`import`, `types`…).
fn adresses(v: &Value, l: &mut Vec<String>) {
    match v {
        Value::String(x) => l.push(x.clone()),
        Value::Array(x) => x.iter().for_each(|x| adresses(x, l)),
        Value::Object(x) => x.values().for_each(|x| adresses(x, l)),
        _ => {}
    }
}

fn paquets(mem: &Memoire) -> Vec<Paquet> {
    let mut trouves: Vec<Paquet> = fichiers_du_projet(mem).iter().filter(|n| n.rsplit('/').next() == Some("package.json")).filter_map(|n| {
        let v: Value = serde_json::from_str(&lire_texte(&mem.racine.join(n)).ok()?).ok()?;
        let toutes = |v: &Value| { let mut l = vec![]; adresses(v, &mut l); l };
        let mut portes = match &v["exports"] {
            Value::Object(o) if o.keys().any(|k| k.starts_with('.')) => o.iter().map(|(k, x)| (k.clone(), toutes(x))).collect(),
            Value::Null => vec![],
            x => vec![(".".to_string(), toutes(x))],
        };
        let entrees: Vec<String> = ["source", "types", "module", "main"].iter().filter_map(|c| v[*c].as_str().map(String::from)).collect();
        portes.push((".".into(), entrees));
        Some(Paquet { nom: v["name"].as_str()?.to_string(), dossier: parent(n).to_string(), portes })
    }).collect();
    // `@atelier/prix-net` ne doit pas passer pour `@atelier/prix`.
    trouves.sort_by_key(|p| std::cmp::Reverse(p.nom.len()));
    trouves
}

impl Paquet {
    /// Les fichiers possibles derrière `@atelier/prix/calcul`, du plus sûr au moins sûr.
    fn derriere(&self, importe: &str) -> Option<Vec<String>> {
        let suite = importe.strip_prefix(&self.nom)?;
        if !suite.is_empty() && !suite.starts_with('/') {
            return None;
        }
        let voulue = format!(".{suite}");
        let mut l: Vec<String> = vec![];
        for (porte, cibles) in &self.portes {
            if *porte == voulue {
                l.extend(cibles.iter().cloned());
            } else if let Some((avant, apres)) = porte.split_once('*') && let Some(milieu) = voulue.strip_prefix(avant).and_then(|x| x.strip_suffix(apres)) {
                l.extend(cibles.iter().map(|c| c.replace('*', milieu)));
            }
        }
        // Ce qui est publié est souvent compilé ailleurs : la source porte le même nom sous `src`.
        let sources: Vec<String> = l.iter().flat_map(|c| ["dist", "build", "lib"].map(|d| c.replacen(&format!("{d}/"), "src/", 1))).collect();
        l.extend(sources);
        let nue = suite.trim_start_matches('/');
        l.extend(if nue.is_empty() { ["src/index".into(), "index".into()] } else { [nue.to_string(), format!("src/{nue}")] });
        Some(l.iter().map(|c| normaliser(&format!("{}/{}", self.dossier, c.trim_end_matches(".d.ts")))).collect())
    }
}

impl Annuaire<'_> {
    fn exact(&self, chemin: &str) -> Option<usize> {
        self.exacts.get(chemin).copied()
    }
    /// Le fichier dont le chemin finit ainsi. S'il y en a plusieurs, le plus proche de `depuis`, si un seul l'est.
    fn finit(&self, depuis: &str, fin: &str) -> Option<usize> {
        let nom = fin.rsplit('/').next().unwrap();
        let possibles: Vec<usize> = self.par_nom.get(nom)?.iter().copied().filter(|i| format!("/{}", self.chemins[*i]).ends_with(&format!("/{fin}"))).collect();
        let commun = |i: &usize| self.chemins[*i].split('/').zip(depuis.split('/')).take_while(|(a, b)| a == b).count();
        let plus = possibles.iter().map(commun).max()?;
        let proches: Vec<&usize> = possibles.iter().filter(|i| commun(i) == plus).collect();
        if let [i] = proches[..] { Some(*i) } else { None }
    }
}

/// `a::b::{c, d as e}` donne `a::b::c` et `a::b::d as e`.
fn deplier(chemin: &str) -> Vec<String> {
    let Some(debut) = chemin.find('{') else { return vec![chemin.trim().to_string()] };
    let (avant, dedans) = (&chemin[..debut], chemin[debut + 1..].trim_end().trim_end_matches('}'));
    let (mut profondeur, mut morceaux) = (0, vec![String::new()]);
    for c in dedans.chars() {
        profondeur += (c == '{') as i32 - (c == '}') as i32;
        if c == ',' && profondeur == 0 { morceaux.push(String::new()) } else { morceaux.last_mut().unwrap().push(c) }
    }
    morceaux.iter().filter(|m| !m.trim().is_empty()).flat_map(|m| deplier(&format!("{}{}", avant.trim(), m.trim()))).collect()
}

fn renomme(x: &str) -> (&str, &str) {
    let x = x.trim();
    x.split_once(" as ").map_or((x, x), |(a, b)| (a.trim(), b.trim()))
}

macro_rules! motif {
    ($nom:ident, $texte:expr) => {
        static $nom: LazyLock<Regex> = LazyLock::new(|| Regex::new($texte).unwrap());
    };
}

fn entrees(racine: &Path, a: &Annuaire, f: &Fichier) -> Entree {
    motif!(PY_DE, r"(?m)^[ \t]*from\s+([.\w]+)\s+import\s+(\([^)]*\)|[^\n]+)");
    motif!(PY, r"(?m)^[ \t]*import\s+([^\n(]+)");
    motif!(JS, r#"(?:^|[;\n])\s*(?:import|export)\s+(?:type\s+)?([^'"`;]*?)\s*from\s*['"]([^'"\n]+)['"]"#);
    motif!(JS_NU, r#"\b(?:import|require)\s*\(?\s*['"]([^'"\n]+)['"]"#);
    motif!(JS_EXIGE, r#"(?:const|let|var)\s+(\{[^}]*\}|[\w$]+)\s*=\s*(?:await\s+)?(?:require|import)\s*\(\s*['"]([^'"\n]+)['"]"#);
    motif!(RS, r"(?m)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?use\s+([^;]+);");
    motif!(RS_MOD, r"(?m)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;");
    motif!(C, r#"(?m)^[ \t]*#\s*include\s*"([^"\n]+)""#);
    motif!(JAVA, r"(?m)^[ \t]*import\s+(?:static\s+)?([\w.]+(?:\.\*)?)\s*;");
    motif!(R, r#"\bsource\s*\(\s*['"]([^'"\n]+)['"]"#);
    motif!(ML, r"(?m)^[ \t]*(?:open|include)!?\s+(\w+)");
    motif!(PAGE, r#"<(?:script|link)\b[^>]*?\b(?:src|href)\s*=\s*["']([^"'\n]+)["']"#);
    let mut e = Entree::default();
    let (ici, texte) = (f.chemin.as_str(), f.source.sans_commentaires.as_str());
    let pres = |x: &str| normaliser(&format!("{}/{x}", parent(ici)));
    let mut lignes = BTreeSet::new();
    let mut marquer = |r: std::ops::Range<usize>| {
        let debut = texte[..r.start].matches('\n').count();
        // Le motif peut commencer par la fin de la ligne d'avant.
        let vide = texte[r.clone()].len() - texte[r.clone()].trim_start().len();
        let passe = texte[r.start..r.start + vide].matches('\n').count();
        lignes.extend(debut + passe..=debut + texte[r].matches('\n').count());
    };
    let essayer = |base: &str, trouver: &dyn Fn(&str) -> Option<usize>| {
        let sans = base.strip_suffix(".js").or_else(|| base.strip_suffix(".jsx")).unwrap_or(base);
        let essais = [base.to_string(), format!("{sans}.ts"), format!("{sans}.tsx"), format!("{sans}.js"), format!("{sans}.jsx"), format!("{sans}.mjs"), format!("{base}.ts"), format!("{base}.js"),
                      format!("{base}/index.ts"), format!("{base}/index.tsx"), format!("{base}/index.js"), format!("{base}/index.jsx")];
        essais.iter().find_map(|c| trouver(c))
    };
    let js = |x: &str| {
        let nu = x.split(['?', '#']).next().unwrap();
        if nu.starts_with('.') {
            return essayer(&pres(nu), &|c| a.exact(c));
        }
        if let Some(derriere) = a.paquets.iter().find_map(|p| p.derriere(nu)) {
            return derriere.iter().find_map(|b| essayer(b, &|c| a.exact(c)));
        }
        // « @/logique/prix » : un raccourci du projet. « react » : une bibliothèque, qu'aucun fichier ne porte.
        if nu.contains('/') { essayer(nu.trim_start_matches(['@', '~', '/']), &|c| a.finit(ici, c)) } else { None }
    };
    // Un import du projet resté sans fichier : à annoncer, sinon la liste des utilisations paraîtrait complète.
    let perdu = |x: &str| {
        let nu = x.split(['?', '#']).next().unwrap();
        let sien = nu.starts_with('.') || nu.starts_with("@/") || nu.starts_with("~/") || a.paquets.iter().any(|p| p.derriere(nu).is_some());
        // Une image, une feuille de style ou des données ne sont pas du code.
        let autre = nu.rsplit('/').next().unwrap().rsplit_once('.').is_some_and(|(_, e)| ["css", "scss", "json", "svg", "png", "jpg", "webp", "glb", "gltf", "mp3", "mp4", "woff2", "txt", "md", "html", "wasm", "glsl"].contains(&e));
        sien && !autre && js(x).is_none() && !(nu.starts_with('.') && racine.join(pres(nu)).is_file())
    };
    match f.langage {
        Some(Langage::Python) => {
            let module = |m: &str| {
                let points = m.len() - m.trim_start_matches('.').len();
                let chemin = m.trim_start_matches('.').replace('.', "/");
                let chercher = |c: &str| if points > 0 {
                    a.exact(&normaliser(&format!("{}/{}{c}", parent(ici), "../".repeat(points - 1))))
                } else { a.finit(ici, c) };
                if chemin.is_empty() { chercher("__init__.py") } else { chercher(&format!("{chemin}.py")).or_else(|| chercher(&format!("{chemin}/__init__.py"))) }
            };
            for c in PY_DE.captures_iter(texte) {
                marquer(c.get(0).unwrap().range());
                let source = module(&c[1]);
                for x in c[2].trim_matches(['(', ')']).split(',').map(renomme).filter(|x| !x.0.is_empty()) {
                    let sous = format!("{}{}{}", &c[1], if c[1].ends_with('.') { "" } else { "." }, x.0);
                    match (source, module(&sous)) {
                        (_, Some(i)) if x.0 != "*" => { e.prefixes.push((x.1.into(), i)); e.fichiers.insert(i); }
                        (Some(i), _) if x.0 == "*" => { e.ouverts.insert(i); }
                        (Some(i), _) => e.noms.push((x.1.into(), i, x.0.into())),
                        _ => {}
                    }
                }
                e.fichiers.extend(source.filter(|_| !e.prefixes.iter().any(|p| c[2].contains(&p.0)) || !e.noms.is_empty()));
            }
            for c in PY.captures_iter(texte) {
                marquer(c.get(0).unwrap().range());
                for x in c[1].split(',').map(renomme) {
                    if let Some(i) = module(x.0) {
                        e.prefixes.push((x.1.rsplit('.').next().unwrap().into(), i));
                        e.fichiers.insert(i);
                    }
                }
            }
        }
        Some(Langage::JavaScript) => {
            let mut lire = |clause: &str, i: usize| {
                let (dehors, dedans) = clause.split_once('{').map_or((clause, ""), |(x, y)| (x, y.split('}').next().unwrap()));
                for x in dedans.split(',').map(|x| x.trim().trim_start_matches("type ")).filter(|x| !x.is_empty()) {
                    // `const { a: b } = require(…)` renomme comme `{ a as b }`.
                    let (la, ici) = x.split_once(':').map_or_else(|| renomme(x), |(a, b)| (a.trim(), b.trim()));
                    e.noms.push((ici.into(), i, la.into()));
                }
                for x in dehors.split(',').map(str::trim).filter(|x| !x.is_empty()) {
                    match x.strip_prefix('*') {
                        Some(y) => match y.trim().strip_prefix("as ") {
                            Some(nom) => e.prefixes.push((nom.trim().into(), i)),
                            None => { e.ouverts.insert(i); }
                        },
                        None => { e.noms.push((x.into(), i, "default".into())); e.prefixes.push((x.into(), i)); }
                    }
                }
            };
            for m in [&JS, &JS_EXIGE] {
                for c in m.captures_iter(texte) {
                    marquer(c.get(0).unwrap().range());
                    if let Some(i) = js(&c[2]) {
                        lire(&c[1], i);
                    }
                }
            }
            e.fichiers.extend(JS.captures_iter(texte).filter_map(|c| js(&c[2])));
            e.fichiers.extend(JS_NU.captures_iter(texte).filter_map(|c| js(&c[1])));
            e.perdus.extend(JS.captures_iter(texte).map(|c| c[2].to_string()).chain(JS_NU.captures_iter(texte).map(|c| c[1].to_string())).filter(|x| perdu(x)));
            e.paquets_perdus = e.perdus.iter().filter_map(|x| a.paquets.iter().find(|p| p.derriere(x).is_some())).map(|p| p.dossier.clone()).collect();
        }
        Some(Langage::Rust) => {
            for c in RS_MOD.captures_iter(texte) {
                let base = f.chemin.trim_end_matches("mod.rs").trim_end_matches("lib.rs").trim_end_matches("main.rs").trim_end_matches(".rs").trim_end_matches('/');
                let trouve = [format!("{base}/{}.rs", &c[1]), format!("{base}/{}/mod.rs", &c[1])].iter().find_map(|x| a.exact(&normaliser(x)));
                e.fichiers.extend(trouve);
                e.prefixes.extend(trouve.map(|i| (c[1].to_string(), i)));
            }
            for c in RS.captures_iter(texte) {
                marquer(c.get(0).unwrap().range());
                for x in deplier(&c[1]) {
                    let (chemin, ici_nom) = renomme(&x);
                    let segments: Vec<&str> = chemin.split("::").map(str::trim).collect();
                    // `use regex::Regex` vient d'une bibliothèque, sauf si le chemin part du projet.
                    let du_projet = ["crate", "self", "super"].contains(&segments[0]);
                    let utiles: Vec<&str> = segments.iter().copied().filter(|s| !["crate", "self", "super"].contains(s)).collect();
                    let module = |s: &[&str]| if s.is_empty() { None } else { a.finit(ici, &format!("{}.rs", s.join("/"))).or_else(|| a.finit(ici, &format!("{}/mod.rs", s.join("/")))) };
                    let Some((dernier, avant)) = utiles.split_last() else { continue };
                    let nom = if chemin == ici_nom { dernier } else { ici_nom };
                    let racine = || ["main.rs", "lib.rs"].iter().find_map(|x| a.finit(ici, x));
                    if !du_projet && module(&utiles[..1]).is_none() {
                        continue;
                    }
                    if let Some(i) = module(&utiles) {
                        e.prefixes.push((nom.to_string(), i));
                        e.fichiers.insert(i);
                    } else if let Some(i) = module(avant).or_else(|| if avant.len() > 1 { module(&avant[..avant.len() - 1]) } else if avant.is_empty() { racine() } else { None }) {
                        if *dernier == "*" { e.ouverts.insert(i); } else { e.noms.push((nom.to_string(), i, dernier.to_string())); }
                        e.fichiers.insert(i);
                    }
                }
            }
        }
        Some(Langage::C) => for c in C.captures_iter(texte) {
            if let Some(i) = a.exact(&pres(&c[1])).or_else(|| a.finit(ici, &c[1])) {
                e.fichiers.insert(i);
                e.ouverts.insert(i);
                // L'en-tête annonce, le fichier du même nom définit.
                e.ouverts.extend(a.finit(a.chemins[i], &format!("{}.c", c[1].rsplit('/').next().unwrap().trim_end_matches(".h"))));
            }
        },
        Some(Langage::Java) => {
            for c in JAVA.captures_iter(texte) {
                marquer(c.get(0).unwrap().range());
                if let Some(i) = a.finit(ici, &format!("{}.java", c[1].replace('.', "/"))) {
                    e.noms.push((c[1].rsplit('.').next().unwrap().into(), i, c[1].rsplit('.').next().unwrap().into()));
                    e.fichiers.insert(i);
                }
            }
            // Les classes du même dossier se voient sans import.
            e.ouverts.extend(a.chemins.iter().enumerate().filter(|(_, c)| c.ends_with(".java") && parent(c) == parent(ici) && **c != ici).map(|x| x.0));
        }
        Some(Langage::R) => for c in R.captures_iter(texte) {
            if let Some(i) = a.exact(&pres(&c[1])).or_else(|| a.finit(ici, c[1].trim_start_matches(['.', '/']))) {
                e.fichiers.insert(i);
                e.ouverts.insert(i);
            }
        },
        Some(Langage::OCaml) => for c in ML.captures_iter(texte) {
            let mut nom = c[1].to_string();
            nom[..1].make_ascii_lowercase();
            if let Some(i) = a.finit(ici, &format!("{nom}.ml")) {
                e.fichiers.insert(i);
                e.ouverts.insert(i);
            }
        },
        None => {
            let trouves: Vec<usize> = PAGE.captures_iter(texte).filter(|c| !c[1].contains("://")).filter_map(|c| a.exact(&pres(&c[1])).or_else(|| a.exact(c[1].trim_start_matches('/')))).collect();
            e.fichiers.extend(trouves);
        }
    }
    e.lignes = lignes;
    e
}

impl Carte {
    pub fn lire(mem: &Memoire) -> Carte {
        let fichiers = en_parallele(&lister(mem), |chemin| {
            let texte = lire_texte(&mem.racine.join(chemin)).unwrap_or_default();
            let source = Source::lire(chemin, &texte);
            Fichier { langage: langage(chemin), definitions: source.definitions(), source, chemin: chemin.clone() }
        });
        let mut a = Annuaire { exacts: HashMap::new(), par_nom: HashMap::new(), chemins: fichiers.iter().map(|f| f.chemin.as_str()).collect(), paquets: paquets(mem) };
        for (i, c) in a.chemins.iter().enumerate() {
            a.exacts.insert(c, i);
            a.par_nom.entry(c.rsplit('/').next().unwrap()).or_default().push(i);
        }
        let entrees = en_parallele(&fichiers, |f| entrees(&mem.racine, &a, f));
        // Chaque nom, avec ses définitions : seul, et après sa classe.
        let mut simples: HashMap<&str, Vec<(usize, usize)>> = HashMap::new();
        let mut methodes: HashMap<&str, Vec<(usize, usize)>> = HashMap::new();
        for (i, f) in fichiers.iter().enumerate() {
            for (k, d) in f.definitions.iter().enumerate() {
                let table = if d.classe.is_empty() { &mut simples } else { &mut methodes };
                table.entry(d.nom.as_str()).or_default().push((i, k));
            }
        }
        // Un nom importé d'un fichier qui le fait seulement suivre se cherche un peu plus loin.
        let origine = |i: usize, nom: &str| -> Option<(usize, usize)> {
            let (mut file, mut vus) = (VecDeque::from([(i, nom.to_string())]), BTreeSet::new());
            while let Some((i, nom)) = file.pop_front() {
                if !vus.insert((i, nom.clone())) || vus.len() > 200 {
                    continue;
                }
                let defs = &fichiers[i].definitions;
                if let Some(k) = defs.iter().position(|d| d.classe.is_empty() && (d.nom == nom || nom == "default" && d.par_defaut)) {
                    return Some((i, k));
                }
                file.extend(entrees[i].noms.iter().filter(|x| x.0 == nom).map(|x| (x.1, x.2.clone())));
                file.extend(entrees[i].ouverts.iter().map(|j| (*j, nom.clone())));
            }
            None
        };
        let numeros: Vec<usize> = (0..fichiers.len()).collect();
        let trouves = en_parallele(&numeros, |&i| {
            let (f, e) = (&fichiers[i], &entrees[i]);
            let Some(l) = f.langage else { return vec![] };
            let mut sortie = vec![];
            let meme = |x: &&(usize, usize)| fichiers[x.0].langage == Some(l);
            let noms: HashMap<&str, (usize, &str)> = e.noms.iter().map(|x| (x.0.as_str(), (x.1, x.2.as_str()))).collect();
            let prefixes: HashMap<&str, usize> = e.prefixes.iter().map(|x| (x.0.as_str(), x.1)).collect();
            let locale = |nom: &str| f.definitions.iter().position(|d| d.classe.is_empty() && d.nom == nom).map(|k| (i, k));
            let peut_etre = |m: &Mot| {
                let possibles: Vec<_> = methodes.get(m.nom).into_iter().flatten().filter(meme).filter(|_| m.appel && m.nom.len() > 3 && !COURANTES.contains(&m.nom)).collect();
                if let [x] = possibles[..] { Some(((x.0, Some(x.1)), false)) } else { None }
            };
            let methode = |j: usize, classe: &str, nom: &str| fichiers[j].definitions.iter().position(|d| d.classe == classe && d.nom == nom).map(|k| (j, k));
            let parametres: Vec<BTreeSet<String>> = f.definitions.iter().map(|d| f.parametres(d)).collect();
            f.source.mots(&mut |ligne, m| {
                if e.lignes.contains(&ligne) {
                    return;
                }
                let chez = f.definitions.iter().enumerate().filter(|(_, d)| d.debut <= ligne && ligne <= d.fin).max_by_key(|(_, d)| d.debut);
                if chez.is_some_and(|(_, d)| ligne == d.ligne && d.nom == m.nom) {
                    return;
                }
                // Un paramètre qui porte le nom d'un import le cache dans toute la fonction.
                let cache = |nom: &str| f.definitions.iter().zip(&parametres).any(|(d, p)| d.debut <= ligne && ligne <= d.fin && p.contains(nom));
                let capitale = m.nom.starts_with(|c: char| c.is_uppercase());
                let vers = if m.avant.is_empty() && cache(m.nom) {
                    None
                } else if m.avant.is_empty() {
                    if let Some((j, la)) = noms.get(m.nom) {
                        // Le nom vient de là : à défaut de définition reconnue, le lien va au fichier.
                        Some((origine(*j, la).map_or((*j, None), |x| (x.0, Some(x.1))), true))
                    } else if !(m.appel || capitale) || m.membre {
                        None
                    } else if let Some(x) = locale(m.nom) {
                        Some(((x.0, Some(x.1)), true))
                    } else {
                        let visibles: Vec<_> = simples.get(m.nom).into_iter().flatten().filter(|x| e.ouverts.contains(&x.0)).collect();
                        let tous: Vec<_> = simples.get(m.nom).into_iter().flatten().filter(meme).filter(|x| x.0 != i).collect();
                        match (&visibles[..], &tous[..]) {
                            ([x], _) => Some(((x.0, Some(x.1)), true)),
                            // En Python et dans un module JavaScript, un nom ni défini ni importé ne vient pas d'un autre fichier.
                            (_, [x]) if m.appel && m.nom.len() > 3 && l != Langage::Python && (l != Langage::JavaScript || e.fichiers.is_empty()) => Some(((x.0, Some(x.1)), false)),
                            _ => None,
                        }
                    }
                } else if ["self", "this", "cls", "Self"].contains(&m.avant) {
                    chez.map(|(_, d)| if d.classe.is_empty() { d.nom.as_str() } else { d.classe.as_str() }).and_then(|c| methode(i, c, m.nom)).map(|x| ((x.0, Some(x.1)), true))
                } else if cache(m.avant) {
                    peut_etre(&m)
                } else if let Some(j) = prefixes.get(m.avant).filter(|_| !m.apres_membre) && let Some(x) = origine(*j, m.nom) {
                    Some(((x.0, Some(x.1)), true))
                } else if let Some((j, la)) = noms.get(m.avant) && let Some(x) = entrees[*j].prefixes.iter().find(|p| p.0 == *la).and_then(|p| origine(p.1, m.nom)) {
                    // `export * as format from "./format"`, importé ailleurs.
                    Some(((x.0, Some(x.1)), true))
                } else if let Some(x) = noms.get(m.avant).map(|x| (x.0, x.1)).or(locale(m.avant).map(|x| (x.0, m.avant))).and_then(|(j, c)| origine(j, c)).and_then(|(j, k)| methode(j, &fichiers[j].definitions[k].nom, m.nom)) {
                    Some(((x.0, Some(x.1)), true))
                } else if let Some(j) = module_nomme(&a, f, l, m.avant) && let Some(x) = origine(j, m.nom).or_else(|| methode(j, m.avant, m.nom)) {
                    Some(((x.0, Some(x.1)), true))
                } else {
                    peut_etre(&m)
                };
                let ici = (i, chez.map(|x| x.0));
                if let Some((la, sur)) = vers && la != ici {
                    sortie.push(((ici, la), sur));
                }
            });
            sortie
        });
        let mut liens: BTreeMap<(Place, Place), bool> = BTreeMap::new();
        for (x, sur) in trouves.into_iter().flatten() {
            *liens.entry(x).or_default() |= sur;
        }
        Carte { fichiers, entrees, liens }
    }

    fn nom(&self, p: Place) -> String {
        match p.1 {
            Some(k) => self.fichiers[p.0].definitions[k].entier(),
            None => t!("(hors fonction)", "(outside any function)").into(),
        }
    }

    /// Les fichiers qui importent celui-ci, ou se servent sûrement d'une de ses définitions.
    fn utilisateurs(&self, i: usize) -> BTreeSet<usize> {
        let par_import = self.entrees.iter().enumerate().filter(|(_, e)| e.fichiers.contains(&i)).map(|x| x.0);
        par_import.chain(self.liens.iter().filter(|(x, sur)| **sur && x.1.0 == i).map(|(x, _)| x.0.0)).filter(|j| *j != i).collect()
    }

    /// Les tests qui atteignent ce fichier : tout droit, puis par d'autres fichiers.
    fn tests(&self, i: usize) -> (Vec<&str>, usize) {
        let directs = self.utilisateurs(i);
        let (mut vus, mut file) = (directs.clone(), VecDeque::from_iter(directs.iter().copied()));
        while let Some(j) = file.pop_front() {
            for k in self.utilisateurs(j) {
                if k != i && vus.insert(k) {
                    file.push_back(k);
                }
            }
        }
        let test = |j: &&usize| est_test(&self.fichiers[**j].chemin);
        (directs.iter().filter(test).map(|j| self.fichiers[*j].chemin.as_str()).collect(), vus.difference(&directs).filter(test).count())
    }

    /// « a.py (f, g) ; b.py (h) », les liens sûrs, puis les autres.
    fn grouper(&self, places: impl Iterator<Item = (Place, bool)>, ici: usize) -> [String; 2] {
        let mut groupes: [BTreeMap<usize, BTreeSet<String>>; 2] = Default::default();
        for (p, sur) in places {
            groupes[!sur as usize].entry(p.0).or_default().insert(if p.1.is_some() { self.nom(p) } else { String::new() });
        }
        groupes.map(|g| {
            let montres = part(g.len(), 12);
            let l: Vec<String> = g.iter().take(montres).map(|(i, noms)| {
                let noms: Vec<&str> = noms.iter().map(String::as_str).filter(|x| !x.is_empty()).collect();
                let k = part(noms.len(), 8);
                let reste = if noms.len() > k { format!(", +{}", noms.len() - k) } else { String::new() };
                let liste = noms[..k].join(", ");
                match (*i == ici, noms.is_empty()) {
                    (true, true) => t!("ici (hors fonction)", "here (outside any function)").into(),
                    (true, _) => f!("ici ({liste}{reste})", "here ({liste}{reste})"),
                    (_, true) => self.fichiers[*i].chemin.clone(),
                    _ => format!("{} ({liste}{reste})", self.fichiers[*i].chemin),
                }
            }).collect();
            let reste = if g.len() > montres { f!(" ; et {} autres fichiers", "; and {} more files", g.len() - montres) } else { String::new() };
            format!("{}{reste}", l.join(" ; "))
        })
    }

    /// Ce qui se sert de ce fichier, ou d'une seule de ses définitions, et les tests à lancer.
    fn autour(&self, i: usize, def: Option<usize>, l: &mut Vec<String>) {
        let vises = |p: &Place| p.0 == i && (def.is_none() || p.1 == def);
        let entrants = self.liens.iter().filter(|(x, _)| vises(&x.1) && !(def.is_none() && x.0.0 == i)).map(|(x, sur)| (x.0, *sur));
        let importe = self.entrees.iter().enumerate().filter(|(j, e)| def.is_none() && *j != i && e.fichiers.contains(&i)).map(|(j, _)| ((j, None), true));
        let [surs, doutes] = self.grouper(entrants.chain(importe), i);
        if !surs.is_empty() {
            l.push(f!("Utilisé par : {surs}", "Used by: {surs}"));
        }
        if !doutes.is_empty() {
            l.push(f!("Peut-être utilisé par (même nom, lien non prouvé) : {doutes}", "Maybe used by (same name, link not proven): {doutes}"));
        }
        if surs.is_empty() && doutes.is_empty() {
            l.push(t!("Aucune utilisation trouvée. Un appel construit pendant l'exécution ne se voit pas.", "No use found. A call built at run time cannot be seen.").into());
        }
        // Seulement ceux qui pourraient viser ce fichier : son nom, son dossier, ou son paquet.
        let chemin = &self.fichiers[i].chemin;
        let racine = |x: &str| x.rsplit('/').next().unwrap().split('.').next().unwrap().to_string();
        let noms = [racine(chemin), racine(parent(chemin))];
        let perdus: BTreeSet<&str> = self.entrees.iter().flat_map(|e| {
            let paquet = e.paquets_perdus.iter().any(|d| chemin.starts_with(&format!("{d}/")));
            e.perdus.iter().filter(move |x| paquet && !x.starts_with('.')).chain(e.perdus.iter().filter(|x| noms.contains(&racine(x))))
        }).map(String::as_str).collect();
        if self.fichiers[i].langage == Some(Langage::JavaScript) && !perdus.is_empty() {
            l.push(f!("⚠ Liste peut-être incomplète : {} imports du projet n'ont pas été retrouvés, dont {}.", "⚠ The list may be incomplete: {} imports of the project were not found, such as {}.", perdus.len(), perdus.iter().take(3).copied().collect::<Vec<_>>().join(", ")));
        }
        let (tests, loin) = self.tests(i);
        if !tests.is_empty() || loin > 0 {
            let k = part(tests.len(), 8);
            let mut dits: Vec<String> = tests[..k].iter().map(|x| x.to_string()).collect();
            if tests.len() + loin > k {
                dits.push(f!("{} qui passent par d'autres fichiers", "{} that go through other files", tests.len() - k + loin));
            }
            l.push(f!("Tests du fichier : {}", "Tests of the file: {}", dits.join(", ")));
        }
    }

    fn numero(&self, chemin: &str) -> Option<usize> {
        self.fichiers.iter().position(|f| f.chemin == chemin)
    }

    fn definition(&self, i: usize, nom: &str) -> Option<usize> {
        self.fichiers[i].definitions.iter().position(|d| d.entier() == nom || d.classe.is_empty() && d.nom == nom)
            .or_else(|| self.fichiers[i].definitions.iter().position(|d| d.nom == nom))
    }

    fn chercher(&self, i: usize, nom: &str) -> Resultat<usize> {
        self.definition(i, nom).ok_or_else(|| {
            let noms: Vec<String> = self.fichiers[i].definitions.iter().map(Definition::entier).collect();
            f!("« {nom} » n'est pas défini dans {}.{}", "“{nom}” is not defined in {}.{}", self.fichiers[i].chemin, proche(&voisins(nom, &noms, 3, 0.6)))
        })
    }

    fn json_autour(&self, i: usize, def: Option<usize>) -> Value {
        let l: Vec<Value> = self.liens.iter().filter(|(x, _)| x.1.0 == i && (def.is_none() || x.1.1 == def)).map(|(x, sur)| json!({"fichier": self.fichiers[x.0.0].chemin, "nom": x.0.1.map(|_| self.nom(x.0)), "vise": x.1.1.map(|_| self.nom(x.1)), "sur": sur})).collect();
        json!(l)
    }
}

/// En Rust, en OCaml et en Java, le préfixe nomme le fichier : `texte::court`, `Prix.total`.
fn module_nomme(a: &Annuaire, f: &Fichier, l: Langage, avant: &str) -> Option<usize> {
    match l {
        Langage::Rust => a.finit(&f.chemin, &format!("{avant}.rs")),
        Langage::Java => a.finit(&f.chemin, &format!("{avant}.java")),
        Langage::OCaml if avant.starts_with(|c: char| c.is_ascii_uppercase()) => {
            let mut nom = avant.to_string();
            nom[..1].make_ascii_lowercase();
            a.finit(&f.chemin, &format!("{nom}.ml"))
        }
        _ => None,
    }
}

/// Vrai si le texte cite `total(` ou `calculTotal`. Un mot courant seul, comme `prix`, ne compte que si le fichier est cité aussi.
fn cite_fonction(texte: &str, nom: &str, fichier: &str) -> bool {
    let courant = !nom.contains(['_', '.', '$']) && !nom.chars().skip(1).any(|c| c.is_uppercase());
    texte.contains(&format!("`{nom}(")) || texte.contains(&format!("`{nom}`")) && (!courant || citations(texte, fichier) > 0)
}

/// Les notes qui citent ce fichier en preuve ou dans leur texte. Avec un nom, celles qui parlent de cette fonction.
fn notes<'a>(mem: &'a Memoire, fichier: &str, nom: Option<&str>) -> Vec<&'a Note> {
    let vise = |n: &&Note| match nom {
        None => citations(&n.texte, fichier) > 0 || n.champs.liste("preuves").iter().any(|p| normaliser(p.split(['#']).next().unwrap().split("::").next().unwrap().trim()) == fichier),
        Some(nom) => n.champs.liste("preuves").iter().any(|p| p.trim() == format!("{fichier}#{nom}")) || cite_fonction(&n.texte, nom, fichier),
    };
    mem.actives().into_iter().filter(vise).collect()
}

fn dire_notes(mem: &Memoire, siennes: &[&Note], l: &mut Vec<String>) {
    if siennes.is_empty() {
        return;
    }
    let k = part(siennes.len(), 6);
    let reste = if siennes.len() > k { f!(" (et {} autres)", " (and {} more)", siennes.len() - k) } else { String::new() };
    l.push(f!("Notes{reste} :", "Notes{reste}:"));
    l.extend(siennes[..k].iter().map(|n| {
        let doute = if mem.en_doute(n) { "⚠ " } else { "" };
        f!("- {doute}{} [{}] : {}", "- {doute}{} [{}]: {}", n.id, if n.etiquette().is_empty() { "note".into() } else { n.etiquette() }, crate::presentation(n, 110))
    }));
}

fn noms_de(f: &Fichier, franc: usize) -> String {
    let noms: Vec<&str> = f.definitions.iter().filter(|d| d.classe.is_empty()).map(|d| d.nom.as_str()).collect();
    let k = part(noms.len(), franc);
    format!("{}{}", noms[..k].join(", "), if noms.len() > k { format!(", +{}", noms.len() - k) } else { String::new() })
}

/// Un dossier par ligne : ce qu'il contient, ce dont il a besoin, les notes qui en parlent.
fn ensemble(mem: &Memoire, c: &Carte, l: &mut Vec<String>) -> Value {
    let mut dossiers: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, f) in c.fichiers.iter().enumerate() {
        dossiers.entry(parent(&f.chemin)).or_default().push(i);
    }
    let dire = |d: &str| if d.is_empty() { "./".to_string() } else { format!("{d}/") };
    let mut json = vec![];
    let montres = part(dossiers.len(), 40);
    for (d, siens) in dossiers.iter().take(montres) {
        let besoins: BTreeSet<&str> = siens.iter().flat_map(|i| &c.entrees[*i].fichiers).map(|j| parent(&c.fichiers[*j].chemin)).filter(|x| x != d).collect();
        let noms: BTreeSet<&str> = siens.iter().flat_map(|i| notes(mem, &c.fichiers[*i].chemin, None)).map(|n| n.id.as_str()).collect();
        let definitions: usize = siens.iter().map(|i| c.fichiers[*i].definitions.len()).sum();
        let besoin = if besoins.is_empty() { String::new() } else { f!(" · se sert de {}", " · uses {}", besoins.iter().map(|x| dire(x)).collect::<Vec<_>>().join(", ")) };
        let k = part(noms.len(), 4);
        let suite = if noms.len() > k { format!(", +{}", noms.len() - k) } else { String::new() };
        let dites = if noms.is_empty() { String::new() } else { f!(" · notes : {}{suite}", " · notes: {}{suite}", noms.iter().take(k).copied().collect::<Vec<_>>().join(", ")) };
        l.push(f!("- {} : {} fichier(s), {definitions} définitions{besoin}{dites}", "- {}: {} file(s), {definitions} definitions{besoin}{dites}", dire(d), siens.len()));
        json.push(json!({"dossier": d, "fichiers": siens.len(), "definitions": definitions, "se_sert_de": besoins, "notes": noms}));
    }
    if dossiers.len() > montres {
        l.push(f!("(et {} autres dossiers : memoire code <dossier>)", "(and {} more folders: memoire code <folder>)", dossiers.len() - montres));
    }
    let mut appels: HashMap<Place, BTreeSet<usize>> = HashMap::new();
    for (x, _) in c.liens.iter().filter(|(x, sur)| **sur && x.1.1.is_some() && x.0.0 != x.1.0 && !est_test(&c.fichiers[x.0.0].chemin)) {
        appels.entry(x.1).or_default().insert(x.0.0);
    }
    let mut appels: Vec<(usize, Place)> = appels.into_iter().map(|(p, x)| (x.len(), p)).filter(|x| x.0 > 1).collect();
    appels.sort_by_key(|(n, p)| (std::cmp::Reverse(*n), *p));
    if !appels.is_empty() {
        let dits: Vec<String> = appels.iter().take(10).map(|(n, p)| f!("{} ({}, {n} fichiers)", "{} ({}, {n} files)", c.nom(*p), c.fichiers[p.0].chemin)).collect();
        l.push(f!("Les plus utilisés : {}", "Most used: {}", dits.join(" ; ")));
    }
    json!(json)
}

fn dossier(mem: &Memoire, c: &Carte, voulu: &str, l: &mut Vec<String>) -> Value {
    let siens: Vec<usize> = (0..c.fichiers.len()).filter(|i| c.fichiers[*i].chemin.starts_with(&format!("{voulu}/"))).collect();
    let montres = part(siens.len(), 40);
    let court = |j: &usize| c.fichiers[*j].chemin.strip_prefix(&format!("{voulu}/")).unwrap_or(&c.fichiers[*j].chemin).to_string();
    let liste = |x: &BTreeSet<usize>| {
        let k = part(x.len(), 5);
        format!("{}{}", x.iter().take(k).map(court).collect::<Vec<_>>().join(", "), if x.len() > k { format!(", +{}", x.len() - k) } else { String::new() })
    };
    let mut json = vec![];
    let mut dites: BTreeMap<&str, &Note> = BTreeMap::new();
    for i in siens.iter().take(montres) {
        let f = &c.fichiers[*i];
        let noms = noms_de(f, 8);
        let utilise = c.utilisateurs(*i);
        let mut ligne = f!("- {} : {}", "- {}: {}", court(i), if noms.is_empty() { t!("aucune définition reconnue", "no definition recognised") } else { &noms });
        if !c.entrees[*i].fichiers.is_empty() {
            ligne += &f!(" · se sert de {}", " · uses {}", liste(&c.entrees[*i].fichiers));
        }
        if !utilise.is_empty() {
            ligne += &f!(" · sert à {}", " · used by {}", liste(&utilise));
        }
        l.push(ligne);
        dites.extend(notes(mem, &f.chemin, None).into_iter().map(|n| (n.id.as_str(), n)));
        json.push(json!({"fichier": f.chemin, "definitions": f.definitions.iter().map(Definition::entier).collect::<Vec<_>>(), "utilise_par": utilise.iter().map(|j| &c.fichiers[*j].chemin).collect::<Vec<_>>()}));
    }
    if siens.len() > montres {
        l.push(f!("(et {} autres fichiers : précise le dossier)", "(and {} more files: give a narrower folder)", siens.len() - montres));
    }
    dire_notes(mem, &dites.into_values().collect::<Vec<_>>(), l);
    json!(json)
}

fn un_fichier(mem: &Memoire, c: &Carte, i: usize, l: &mut Vec<String>) -> Value {
    let f = &c.fichiers[i];
    l.push(f!("{} · {} lignes", "{} · {} lines", f.chemin, f.source.lignes()));
    let montres = part(f.definitions.len(), 60);
    let dites: Vec<String> = f.definitions.iter().take(montres).map(|d| format!("{} :{}", d.entier(), d.ligne + 1)).collect();
    if !dites.is_empty() {
        let reste = if f.definitions.len() > montres { format!(", +{}", f.definitions.len() - montres) } else { String::new() };
        l.push(f!("Définit : {}{reste}", "Defines: {}{reste}", dites.join(", ")));
    }
    let besoins: Vec<&str> = c.entrees[i].fichiers.iter().map(|j| c.fichiers[*j].chemin.as_str()).collect();
    if !besoins.is_empty() {
        l.push(f!("Importe : {}", "Imports: {}", besoins.join(", ")));
    }
    c.autour(i, None, l);
    let siennes = notes(mem, &f.chemin, None);
    dire_notes(mem, &siennes, l);
    json!({"fichier": f.chemin, "definitions": f.definitions.iter().map(|d| json!({"nom": d.entier(), "ligne": d.ligne + 1})).collect::<Vec<_>>(), "importe": besoins, "utilise_par": c.json_autour(i, None), "notes": siennes.iter().map(|n| &n.id).collect::<Vec<_>>()})
}

fn une_definition(mem: &Memoire, c: &Carte, (i, k): (usize, usize), l: &mut Vec<String>) -> Value {
    let (f, d) = (&c.fichiers[i], &c.fichiers[i].definitions[k]);
    l.push(f!("{} · {}:{} à {}", "{} · {}:{} to {}", d.entier(), f.chemin, d.debut + 1, d.fin + 1));
    l.push(format!("  {}", crate::texte::court(f.source.ligne(d.ligne).trim(), 160)));
    let [surs, doutes] = c.grouper(c.liens.iter().filter(|(x, _)| x.0 == (i, Some(k))).map(|(x, sur)| (x.1, *sur)), i);
    if !surs.is_empty() {
        l.push(f!("Se sert de : {surs}", "Uses: {surs}"));
    }
    if !doutes.is_empty() {
        l.push(f!("Peut-être aussi de : {doutes}", "Maybe also: {doutes}"));
    }
    c.autour(i, Some(k), l);
    let siennes = notes(mem, &f.chemin, Some(&d.entier()));
    dire_notes(mem, &siennes, l);
    json!({"nom": d.entier(), "fichier": f.chemin, "debut": d.debut + 1, "fin": d.fin + 1, "utilise_par": c.json_autour(i, Some(k)), "notes": siennes.iter().map(|n| &n.id).collect::<Vec<_>>()})
}

/// Dans `impact` : le code qui se sert de ce fichier, après les notes qui le citent.
pub fn dire_impact(mem: &Memoire, fichier: &str, l: &mut Vec<String>) {
    if langage(fichier).is_some() {
        let c = Carte::lire(mem);
        if let Some(i) = c.numero(fichier) {
            l.push(t!("Dans le code :", "In the code:").into());
            c.autour(i, None, l);
        }
    }
}

/// `memoire impact src/prix.py#total` : les notes qui parlent de cette fonction, puis le code qui s'en sert.
pub fn impact_fonction(mem: &Memoire, (fichier, nom): (&str, &str)) -> Resultat<(Vec<String>, Vec<Value>)> {
    let c = Carte::lire(mem);
    let i = c.numero(fichier).ok_or_else(|| f!("« {fichier} » n'est pas dans le code suivi.", "“{fichier}” is not in the code followed."))?;
    let k = c.chercher(i, nom)?;
    let mut l = vec![];
    let json = une_definition(mem, &c, (i, k), &mut l);
    Ok((l, vec![json]))
}

/// Dans la vue d'ensemble : une ligne, et seulement s'il y a du code.
pub fn en_une_ligne(mem: &Memoire) -> Option<String> {
    let noms = lister(mem);
    let nombre = noms.iter().filter(|n| langage(n).is_some()).count();
    (nombre > 0).then(|| f!("Code : {nombre} fichier(s). Ce qu'ils contiennent, qui s'en sert et leurs notes : memoire code.", "Code: {nombre} file(s). What they hold, what uses them and their notes: memoire code."))
}

/// `memoire code [dossier, fichier ou nom]`.
pub fn code(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    let c = Carte::lire(mem);
    if c.fichiers.is_empty() {
        return Err(t!("Aucun fichier de code reconnu ici. Langages suivis : Python, R, JavaScript, TypeScript, Rust, C, Java, OCaml.", "No code file recognised here. Languages: Python, R, JavaScript, TypeScript, Rust, C, Java, OCaml.").into());
    }
    let demande = d.mots.join(" ").replace('\\', "/");
    let voulu = normaliser(demande.strip_prefix(&format!("{}/", crate::couche::affiche(&mem.racine))).unwrap_or(&demande));
    let mut l = vec![];
    let (fichier, nom) = voulu.split_once('#').unwrap_or((&voulu, ""));
    let finissent: Vec<usize> = (0..c.fichiers.len()).filter(|i| !fichier.is_empty() && format!("/{}", c.fichiers[*i].chemin).ends_with(&format!("/{fichier}"))).collect();
    let json = if voulu.is_empty() {
        ensemble(mem, &c, &mut l)
    } else if let Some(i) = c.numero(fichier).or(if let [i] = finissent[..] { Some(i) } else { None }) {
        if nom.is_empty() {
            un_fichier(mem, &c, i, &mut l)
        } else {
            let k = c.chercher(i, nom)?;
            une_definition(mem, &c, (i, k), &mut l)
        }
    } else if c.fichiers.iter().any(|f| f.chemin.starts_with(&format!("{voulu}/"))) {
        dossier(mem, &c, &voulu, &mut l)
    } else {
        let places = |f: &dyn Fn(&Definition) -> bool| -> Vec<(usize, usize)> { c.fichiers.iter().enumerate().flat_map(|(i, x)| x.definitions.iter().enumerate().filter(|(_, d)| f(d)).map(move |(k, _)| (i, k))).collect() };
        let mut trouves = places(&|d| d.nom == voulu || d.entier() == voulu);
        if trouves.is_empty() {
            trouves = places(&|d| d.nom.eq_ignore_ascii_case(&voulu) || d.entier().eq_ignore_ascii_case(&voulu));
        }
        if trouves.is_empty() {
            let mut noms: BTreeSet<String> = c.fichiers.iter().flat_map(|f| f.definitions.iter().map(|d| d.nom.clone())).collect();
            noms.extend(c.fichiers.iter().map(|f| f.chemin.clone()));
            noms.extend(c.fichiers.iter().map(|f| f.chemin.rsplit('/').next().unwrap().to_string()));
            let noms: Vec<String> = noms.into_iter().collect();
            let bas = voulu.to_lowercase();
            let mut pistes: Vec<String> = noms.iter().filter(|n| bas.len() > 2 && n.to_lowercase().contains(&bas)).take(8).cloned().collect();
            if pistes.is_empty() {
                pistes = voisins(&voulu, &noms, 4, 0.65);
            }
            return Err(f!("Ni dossier, ni fichier, ni fonction « {voulu} » dans le code.{}", "No folder, file or function “{voulu}” in the code.{}", proche(&pistes)));
        }
        let mut json = vec![];
        for (rang, x) in trouves.iter().take(4).enumerate() {
            if rang > 0 {
                l.push(String::new());
            }
            json.push(une_definition(mem, &c, *x, &mut l));
        }
        if trouves.len() > 4 {
            let autres: Vec<&str> = trouves[4..].iter().take(10).map(|x| c.fichiers[x.0].chemin.as_str()).collect();
            l.push(f!("Aussi défini dans : {}. Précise : memoire code <fichier>#{voulu}", "Also defined in: {}. Be precise: memoire code <file>#{voulu}", autres.join(", ")));
        }
        json!(json)
    };
    let texte = l.join("\n");
    let tete = if voulu.is_empty() {
        f!("Code de {} : {} fichiers, environ {} tokens. Plus près : memoire code <dossier, fichier ou nom>.\n", "Code of {}: {} files, about {} tokens. Closer: memoire code <folder, file or name>.\n", mem.config.nom, c.fichiers.len(), tokens(&texte))
    } else { String::new() };
    montrer(s, d, json, format!("{tete}{texte}"));
    Ok(())
}
