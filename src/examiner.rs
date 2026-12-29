//! Regarde comment un projet existant écrit ses notes, et propose de quoi compléter `memoire.toml`. N'écrit rien.

use crate::memoire::{archivee, normaliser, Config, Memoire};
use crate::note::{lire_texte, Note};
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;
use crate::texte::*;
use crate::vocabulaire::RELATIONS;
use std::collections::{BTreeMap, BTreeSet};

/// Mots courants, sans accents, et le sens qu'ils ont d'habitude.
const STATUTS_COURANTS: [(&str, &str); 6] = [
    ("valide", "valide validee accepte acceptee decide decidee acte actee approuve approuvee accepted approved"),
    ("propose", "propose proposee brouillon draft proposed a-valider a-relire"),
    ("ouvert", "ouvert ouverte a-faire todo en-cours en-attente open wip"),
    ("clos", "clos close fait faite fini finie termine terminee livre livree fige figee archive archivee done closed archived"),
    ("remplace", "remplace remplacee obsolete perime perimee superseded deprecated"),
    ("refuse", "refuse refusee rejete rejetee abandonne abandonnee rejected"),
];
const RELATIONS_COURANTES: [(&str, &str); 3] = [
    ("depend_de", "depend_de depends_on dependencies requires utilise demontre prouve teste implemente source sources"),
    ("remplace", "remplace replaces supersedes"),
    ("contredit", "contredit contradicts"),
];
const CHAMPS_COURANTS: [(&str, &str); 6] = [
    ("statut", "status state"),
    ("maj", "date updated modified modifie last_updated mise_a_jour date_maj"),
    ("resume", "summary abstract sommaire"),
    ("sujets", "keywords topics themes mots_cles"),
    ("revoir_le", "echeance due deadline date_limite expire"),
    ("doute", "a_verifier incertain unverified"),
];

fn deviner<'a>(table: &[(&'a str, &str)], mot: &str, sinon: &'a str) -> &'a str {
    let mot = sans_accents(mot).replace(' ', "-");
    table.iter().find(|(_, mots)| mots.split(' ').any(|m| m == mot)).map_or(sinon, |x| x.0)
}

/// Le sens d'un statut : « a-poser » reste à faire, « question-ouverte » est ouverte.
fn deviner_statut<'a>(mot: &str, sinon: &'a str) -> &'a str {
    let plat = sans_accents(mot).replace([' ', '_'], "-");
    match deviner(&STATUTS_COURANTS, &plat, "") {
        "" if (plat.starts_with("a-") && plat != "a-jour") || plat.split('-').any(|m| ["question", "ouvert", "ouverte"].contains(&m)) => "ouvert",
        "" => sinon,
        s => s,
    }
}

fn cle(mot: &str) -> String {
    if !mot.is_empty() && mot.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') { mot.into() } else { format!("{mot:?}") }
}

fn plus_frequent(valeurs: impl Iterator<Item = String>) -> String {
    let mut comptes: BTreeMap<String, usize> = BTreeMap::new();
    valeurs.for_each(|v| *comptes.entry(v).or_default() += 1);
    comptes.into_iter().max_by_key(|x| x.1).map_or(String::new(), |x| x.0)
}

/// Le type que suggèrent le nom du fichier, puis le préfixe des identifiants. Rien si on ne peut pas le dire.
fn type_probable(fichier: &str, prefixe: &str) -> &'static str {
    let (fichier, prefixe) = (sans_accents(fichier).replace("questionnaire", ""), sans_accents(prefixe.trim_end_matches('-')));
    let indices = [("decision", "decision", "d dec adr"), ("question", "question", "q"), ("regle", "regle", "r reg"), ("exigence", "regle", "ex exg req")];
    indices.iter().find(|x| fichier.contains(x.0)).or_else(|| indices.iter().find(|x| x.2.split(' ').any(|p| p == prefixe))).map_or("", |x| x.1)
}

/// Des tableaux dont les lignes commencent par un identifiant : préfixe, nombre de lignes et fichier qui les définit.
/// Une suite numérotée est un registre ; des numéros épars sont des références, comme un brevet ou une marque.
fn registres(mem: &Memoire) -> Vec<(String, usize, String)> {
    let mut trouves: BTreeMap<String, BTreeMap<&str, BTreeSet<u64>>> = BTreeMap::new();
    for n in mem.notes.iter().filter(|n| !n.est_objet()) {
        for l in n.cherchable().split('\n').filter(|l| l.trim_start().starts_with('|')) {
            let debut = l.trim_start_matches(|c: char| !c.is_alphanumeric());
            let id: String = debut.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
            let prefixe = id.trim_end_matches(|c: char| c.is_ascii_digit());
            if prefixe.len() < id.len() && !prefixe.is_empty() && prefixe.len() <= 12 && prefixe.chars().all(|c| c.is_ascii_uppercase() || c == '-') {
                trouves.entry(prefixe.into()).or_default().entry(&n.chemin).or_default().insert(id[prefixe.len()..].parse().unwrap_or(u64::MAX));
            }
        }
    }
    // Une analyse ou une archive recopie des lignes : le registre est le fichier vivant qui en a le plus.
    let passe: BTreeSet<&str> = mem.notes.iter().filter(|n| archivee(n)).map(Note::fichier).collect();
    let maisons: Vec<(String, usize, &str, bool)> = trouves.into_iter().map(|(p, fichiers)| {
        let tous: BTreeSet<u64> = fichiers.values().flatten().copied().collect();
        let suivie = tous.len() >= 3 && *tous.last().unwrap() <= 10 * tous.len() as u64 + 20;
        let (ou, lignes) = fichiers.into_iter().rev().max_by_key(|(f, n)| (!passe.contains(f), n.len())).unwrap();
        (p, lignes.len(), ou, suivie)
    }).collect();
    // Les préfixes rares d'un fichier qui en réunit plusieurs, dont une vraie suite, sont de la même famille.
    let famille = |ou: &str| maisons.iter().filter(|x| x.2 == ou && (x.3 || x.0.ends_with('-'))).count() >= 3 && maisons.iter().any(|x| x.2 == ou && x.3);
    maisons.iter().filter(|(p, _, ou, suivie)| *suivie || (p.ends_with('-') && famille(ou))).map(|(p, k, ou, _)| (p.clone(), *k, ou.to_string())).collect()
}

/// Le sens qu'une marque a d'habitude, à défaut de légende dans le fichier.
const MARQUES: [(&str, &str); 6] = [("valide", "✅ ☑ ✔ 🟢"), ("propose", "🟡 🟠 📝"), ("ouvert", "⏳ 🔄 🚧 ❓ 🔴"), ("remplace", "↩ ♻ 🔁"), ("refuse", "❌ 🚫 ✖ ⛔"), ("clos", "🏁 📦 🗄")];

fn est_marque(c: char) -> bool {
    matches!(c as u32, 0x2190..=0x21FF | 0x2300..=0x23FF | 0x25A0..=0x27BF | 0x2B00..=0x2BFF | 0x1F000..=0x1FAFF)
}

#[derive(Default)]
struct Marques {
    colonne: String,
    connues: Vec<(String, &'static str)>,
    inconnues: Vec<String>,
}

/// Les marques et les mots de statut d'un registre, avec leur sens.
fn marques_du_registre(note: &Note, prefixe: &str) -> Marques {
    let lignes: Vec<Vec<String>> = note.cherchable().split('\n').filter(|l| l.trim_start().starts_with('|')).map(crate::objet::cellules).collect();
    let mut colonne = None;
    let mut comptes: BTreeMap<String, usize> = BTreeMap::new();
    let mut entete: &[String] = &[];
    for c in &lignes {
        let premiere = c.first().map_or("", |x| x.trim_start_matches(|c: char| !c.is_alphanumeric()));
        if !premiere.starts_with(prefixe) || !premiere[prefixe.len()..].starts_with(|c: char| c.is_ascii_digit()) {
            if !c.iter().all(|x| x.chars().all(|c| "-: ".contains(c))) {
                entete = c;
            }
            continue;
        }
        let k = entete.iter().position(|x| ["statut", "etat", "status", "state"].contains(&sans_accents(x).trim_matches(['*', ' '])));
        if let Some(k) = k {
            colonne = Some(entete[k].clone());
        }
        let Some(cellule) = c.get(k.unwrap_or(0)).filter(|c| crate::objet::remplacante(c).is_none()) else { continue };
        if let Some(m) = cellule.chars().find(|c| est_marque(*c)) {
            *comptes.entry(m.to_string()).or_default() += 1;
        } else if k.is_some() && !cellule.is_empty() && cellule.chars().count() <= 25 {
            *comptes.entry(cellule.clone()).or_default() += 1;
        }
    }
    let sens = |signe: &str| {
        let mot = signe.trim_matches(['*', '_', ' ', '.']);
        if !signe.chars().all(est_marque) {
            return deviner_statut(mot, "");
        }
        // « ✅ validée · 🟡 à confirmer » : la légende du fichier l'emporte sur l'habitude.
        let legende = note.texte.split('\n').filter(|l| !l.trim_start().starts_with('|') || !l.contains(prefixe)).find_map(|l| {
            let suite = l.split_once(signe)?.1.trim_start_matches(|c: char| !c.is_alphanumeric());
            let mot: String = suite.chars().take_while(|c| c.is_alphanumeric() || *c == '-').collect();
            Some(deviner_statut(&mot, "")).filter(|s| !s.is_empty())
        });
        legende.unwrap_or_else(|| MARQUES.iter().find(|x| x.1.contains(signe)).map_or("", |x| x.0))
    };
    let (mut connus, mut inconnus) = (vec![], vec![]);
    for (signe, k) in comptes {
        match sens(&signe) {
            "" => inconnus.push(format!("{signe} ({k})")),
            s => connus.push((signe, s)),
        }
    }
    // « non validé » contient « validé » : le plus long se lit d'abord.
    connus.sort_by_key(|x| (std::cmp::Reverse(x.0.len()), x.0.clone()));
    Marques { colonne: colonne.unwrap_or_default(), connues: connus, inconnues: inconnus }
}

/// Les dossiers dont le nom dit ce qu'ils contiennent, avec leurs notes sans type.
fn dossiers_parlants<'a>(notes: &[&'a Note]) -> BTreeMap<(&'a str, &'static str), usize> {
    const NOMS: [(&str, &str); 4] = [("decision", "decision decisions adr adrs rfc rfcs kep keps sep seps design-proposals design-documents design-docs"), ("question", "question questions"), ("regle", "regle regles rule rules"), ("methode", "methode methodes")];
    let mut trouves = BTreeMap::new();
    for n in notes.iter().filter(|n| n.champs.texte("type").is_empty() && n.objets.is_empty()) {
        for (fin, _) in n.chemin.match_indices('/') {
            let dossier = &n.chemin[..fin];
            let nom = sans_accents(dossier.rsplit('/').next().unwrap());
            if let Some(x) = NOMS.iter().find(|x| x.1.split(' ').any(|m| m == nom)) {
                *trouves.entry((dossier, x.0)).or_insert(0) += 1;
                break;
            }
        }
    }
    trouves.retain(|_, k| *k >= 2);
    trouves
}

/// Les dossiers dont la plupart des notes annoncent un statut de fiche de décision, comme « Status: Accepted », quel que soit leur nom.
fn dossiers_de_fiches<'a>(notes: &[&'a Note]) -> BTreeMap<&'a str, usize> {
    static STATUT: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"(?im)^[\s#>|*_-]*status[\s*_|]*:?[\s*_|]*({})\b", crate::objet::STATUTS_ANGLAIS.map(|x| x.0).join("|"))).unwrap());
    let mut comptes: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for n in notes.iter().filter(|n| n.champs.texte("type").is_empty() && n.objets.is_empty()) {
        let debut = n.texte.char_indices().nth(3000).map_or(n.texte.as_str(), |(i, _)| &n.texte[..i]);
        let fiche = STATUT.is_match(debut) as usize;
        for (fin, _) in n.chemin.match_indices('/') {
            let c = comptes.entry(&n.chemin[..fin]).or_default();
            *c = (c.0 + fiche, c.1 + 1);
        }
    }
    let assez: Vec<(&str, usize)> = comptes.into_iter().filter(|(_, (fiches, tout))| *fiches >= 5 && fiches * 2 >= *tout).map(|(d, c)| (d, c.1)).collect();
    // Le dossier le plus haut suffit : son type vaut pour ce qu'il contient.
    assez.iter().filter(|(d, _)| !assez.iter().any(|(x, _)| d.strip_prefix(x).is_some_and(|r| r.starts_with('/')))).copied().collect()
}

/// Vrai si les notes sont écrites en anglais, à leurs petits mots.
fn en_anglais(notes: &[&Note]) -> bool {
    let compter = |mots: &[&str]| notes.iter().take(200).map(|n| {
        n.texte.split(|c: char| !c.is_alphabetic()).filter(|m| mots.contains(m)).count()
    }).sum::<usize>();
    let anglais = compter(&["the", "and", "of", "is", "this", "with"]);
    anglais >= 30 && anglais > 5 * compter(&["le", "la", "les", "des", "et", "est", "une", "dans"])
}

/// Les fichiers qui tiennent plusieurs entrées datées : un journal, dont chaque entrée peut compter à part.
fn journaux(mem: &Memoire) -> Vec<(&str, usize)> {
    mem.notes.iter().filter(|n| !n.est_objet() && n.objets.is_empty())
        .map(|n| (n.chemin.as_str(), n.sections.iter().filter(|s| date_en_tete(&s.titre).is_some()).count())).filter(|x| x.1 >= 5).collect()
}

/// Les dossiers de comptes rendus que les réglages ne connaissent pas : la recherche annonce ceux qui sont plus récents qu'une décision, si elle sait où ils sont.
/// Un dossier se reconnaît à son nom, ou au type de ses notes. Celui qui contient une décision ou un registre n'en est pas un : elle ne sortirait plus.
fn dossiers_de_rendus<'a>(mem: &Memoire, notes: &[&'a Note]) -> Vec<(&'a str, usize)> {
    const NOMS: &str = "journal journaux reunion reunions compte-rendu compte-rendus comptes-rendus cr crs meeting meetings meeting-notes minutes standup standups";
    let connu = |mot: &str| NOMS.split(' ').any(|m| m == sans_accents(mot).replace([' ', '_'], "-"));
    #[derive(Default)]
    struct Dossier { notes: usize, datees: usize, rendus: usize, autres: usize }
    let mut comptes: BTreeMap<&str, Dossier> = BTreeMap::new();
    for n in notes.iter().filter(|n| !n.chemin.ends_with("README.md")) {
        let genre = n.champs.texte("type");
        let engage = !n.objets.is_empty() || ["decision", "regle", "question"].contains(&mem.config.sens_genre(n).as_str());
        for (fin, _) in n.chemin.match_indices('/') {
            let d = comptes.entry(&n.chemin[..fin]).or_default();
            d.notes += 1;
            // Le champ qui porte la date n'est pas encore déclaré, le plus souvent : toute date de l'en-tête compte.
            d.datees += (crate::recent::date(n).is_some() || n.champs.0.iter().any(|x| lire_date(&x.1.texte()).is_some())) as usize;
            // Un type ne parle que de son propre dossier : « pilotage » n'est pas un dossier de réunions parce qu'il en contient un.
            d.rendus += (connu(&genre) && !n.chemin[fin + 1..].contains('/')) as usize;
            // Dans un dossier au nom clair, une simple note ou un type inconnu ne gêne pas.
            d.autres += if engage { 1000 } else { !genre.is_empty() as usize };
        }
    }
    let trouves: Vec<(&str, usize)> = comptes.into_iter().filter(|(nom, d)| {
        let nomme = connu(nom.rsplit('/').next().unwrap()) && d.autres < 1000;
        let types = d.rendus >= 2 && 2 * d.rendus >= d.notes && d.autres == d.rendus;
        d.notes >= 2 && 2 * d.datees >= d.notes && (nomme || types)
    }).map(|(nom, d)| (nom, d.notes)).collect();
    trouves.iter().filter(|(d, _)| !trouves.iter().any(|(x, _)| d.strip_prefix(x).is_some_and(|r| r.starts_with('/')))).copied().collect()
}

/// Garde les réglages qui n'ajoutent aucune erreur, en les essayant l'un après l'autre sans rien écrire.
/// Rend aussi ceux qui en ajouteraient, avec leur nombre.
fn essayer(mem: &Memoire, blocs: Vec<String>) -> (Vec<String>, Vec<(String, usize)>) {
    // Un bloc déjà présent dans le fichier ne se répète pas : son essai est illisible, et on le laisse à relire.
    let erreurs = |gardes: &[String]| Config::lire(&mem.racine, format!("{}\n{}", mem.config.source, gardes.join("\n\n")))
        .and_then(|mut c| { c.dehors = mem.config.dehors; Memoire::ouvrir_avec(&mem.racine, c) }).and_then(|m| m.verifier(None, None))
        .map(|c| c.iter().filter(|c| c.erreur).count()).ok();
    let (mut gardes, mut rejetes): (Vec<String>, Vec<(String, usize)>) = (vec![], vec![]);
    let mut connues = erreurs(&[]).unwrap_or(0);
    // Le plus souvent, tout convient : un seul essai suffit alors.
    if erreurs(&blocs).is_some_and(|k| k <= connues) {
        return (blocs, rejetes);
    }
    for bloc in blocs {
        let mut essai = gardes.clone();
        essai.push(bloc.clone());
        match erreurs(&essai) {
            Some(k) if k > connues => {
                // Dans une table de mots, une seule ligne peut être en cause.
                let lignes: Vec<&str> = bloc.lines().collect();
                let table = ["[statuts]", "[relations]", "[champs]", "[dossiers.types]"].contains(&lignes[0]);
                let mut bonnes = lignes[0].to_string();
                for l in lignes[1..].iter().filter(|_| table) {
                    *essai.last_mut().unwrap() = format!("{bonnes}\n{l}");
                    match erreurs(&essai) {
                        Some(k) if k > connues => rejetes.push((l.split(" = ").next().unwrap().into(), k - connues)),
                        k => (bonnes, connues) = (format!("{bonnes}\n{l}"), k.unwrap_or(connues)),
                    }
                }
                if !table {
                    let utiles = bloc.lines().filter(|l| ["[", "type", "motif", "fichiers"].iter().any(|d| l.starts_with(d)));
                    rejetes.push((utiles.map(|l| l.split("  #").next().unwrap()).collect::<Vec<_>>().join(" "), k - connues));
                } else if bonnes.contains('\n') {
                    gardes.push(bonnes);
                }
            }
            k => {
                connues = k.unwrap_or(connues);
                gardes = essai;
            }
        }
    }
    (gardes, rejetes)
}

/// Le bloc à écrire pour un registre en tableau, avec le sens de ses marques.
fn registre(mem: &Memoire, genre: &str, membres: &[(String, usize)], fichier: &str) -> String {
    let k: usize = membres.iter().map(|x| x.1).sum();
    let prefixes: Vec<&str> = membres.iter().map(|x| x.0.as_str()).collect();
    let motif = if let [seul] = prefixes[..] { seul.to_string() } else { format!("({})", prefixes.join("|")) };
    let mut l = vec![f!("[[objets]]  # {k} lignes de tableau", "[[objets]]  # {k} table rows"), f!("type = {genre:?}  # à vérifier", "type = {genre:?}  # to check"), format!("motif = \"{motif}[0-9]+\""), format!("fichiers = [{fichier:?}]")];
    let note = mem.numero(fichier).map(|i| &mem.notes[i]);
    let mut m = Marques::default();
    for p in &prefixes {
        let x = note.map(|n| marques_du_registre(n, p)).unwrap_or_default();
        if m.colonne.is_empty() {
            m.colonne = x.colonne;
        }
        for c in x.connues {
            if !m.connues.contains(&c) {
                m.connues.push(c);
            }
        }
        m.inconnues.extend(x.inconnues);
    }
    let Marques { colonne, connues: signes, inconnues: inconnus } = m;
    if signes.is_empty() {
        l.push(t!("# statut = \"nom de la colonne\"", "# statut = \"column name\"").into());
    } else {
        if !colonne.is_empty() {
            l.push(format!("statut = {:?}", espaces_simples(&sans_accents(&colonne))));
        }
        let paires: Vec<String> = signes.iter().map(|(s, sens)| format!("{s:?} = {sens:?}")).collect();
        l.push(f!("statuts = {{ {} }}  # sens devinés, à vérifier", "statuts = {{ {} }}  # guessed meanings, to check", paires.join(", ")));
        if !inconnus.is_empty() {
            l.push(f!("# signes sans sens connu : {}", "# signs without a known meaning: {}", inconnus.into_iter().take(8).collect::<Vec<_>>().join(", ")));
        }
    }
    l.join("\n")
}

const DOCUMENTATION: [&str; 4] = ["rst", "adoc", "org", "mdx"];
const DONNEES: [&str; 13] = ["rst", "adoc", "org", "mdx", "toml", "json", "jsonl", "yaml", "yml", "csv", "txt", "html", "pdf"];

/// Un projet dont l'outil ne lit aucune note n'est pas un projet sans défaut : le dire, avec ce qu'il contient à la place.
pub fn sans_note(mem: &Memoire) -> Option<String> {
    if !mem.notes.iter().all(|n| n.chemin == "README.md") {
        return None;
    }
    let (format, k) = autres_formats(&mem.racine, &mem.config.ignores, &DONNEES);
    // Une simple page de présentation se suffit.
    if k == 0 && !mem.notes.is_empty() {
        return None;
    }
    let suite = if k > 0 { f!(", et {k} fichiers .{format} non lus", ", and {k} .{format} files not read") } else { String::new() };
    Some(f!("aucune note Markdown, hors README.md, donc rien à contrôler{suite}", "no Markdown note, apart from README.md, so nothing to check{suite}"))
}

/// La documentation écrite autrement qu'en Markdown, que l'outil ne lit pas : le format le plus fréquent et son nombre de fichiers.
fn autres_formats(racine: &Path, ignores: &[String], formats: &[&'static str]) -> (&'static str, usize) {
    fn compter(dossier: &Path, prefixe: &str, ignores: &[String], comptes: &mut [(&'static str, usize)]) {
        for e in std::fs::read_dir(dossier).into_iter().flatten().flatten() {
            let nom = e.file_name().to_string_lossy().into_owned();
            let rel = format!("{prefixe}{nom}");
            if nom.starts_with('.') || ignores.contains(&rel) || ["node_modules", "target", "vendor"].contains(&nom.as_str()) {
                continue;
            }
            match e.file_type() {
                Ok(t) if t.is_dir() => compter(&e.path(), &format!("{rel}/"), ignores, comptes),
                _ => comptes.iter_mut().filter(|c| nom.rsplit_once('.').is_some_and(|x| x.1 == c.0)).for_each(|c| c.1 += 1),
            }
        }
    }
    let mut comptes: Vec<(&'static str, usize)> = formats.iter().map(|f| (*f, 0)).collect();
    compter(racine, "", ignores, &mut comptes);
    comptes.into_iter().max_by_key(|c| c.1).unwrap()
}

/// Ce qu'une IA lit à chaque conversation : les règles et leurs imports `@fichier`, à coup sûr.
/// Un fichier que les règles disent de lire l'est peut-être en partie, ou selon le besoin : on le nomme sans l'additionner.
fn poids_au_depart(mem: &Memoire) -> Option<String> {
    static CITE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"@?[\w./-]+\.md\b").unwrap());
    static LIRE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(lis|lire|lisez|relis|relire|ouvre|ouvrir|commenc\w*|demarrage|read|start|open|first)\b").unwrap());
    let lourd = mem.config.budget("demarrage");
    let mut vus = BTreeSet::new(); // AGENTS.md est parfois un lien symbolique vers CLAUDE.md
    let mut peser = |nom: &str| {
        let chemin = mem.racine.join(nom);
        let neuf = std::fs::canonicalize(&chemin).is_ok_and(|c| vus.insert(c));
        lire_texte(&chemin).ok().filter(|_| neuf)
    };
    let mut surs: Vec<(String, usize)> = vec![];
    let mut peut_etre = vec![];
    let mut file: Vec<String> = vec!["AGENTS.md".into(), "CLAUDE.md".into()];
    let mut cites = vec![];
    while let Some(nom) = file.pop() {
        let Some(texte) = peser(&nom) else { continue };
        surs.push((nom, tokens(&texte)));
        for ligne in texte.split('\n') {
            for m in CITE.find_iter(ligne).map(|m| m.as_str()) {
                match m.strip_prefix('@') {
                    Some(importe) => file.push(normaliser(importe)),
                    None if LIRE.is_match(&sans_accents(ligne)) => cites.push(normaliser(m)),
                    None => {}
                }
            }
        }
    }
    for nom in cites {
        if let Some(k) = peser(&nom).map(|t| tokens(&t)).filter(|k| *k >= lourd) {
            peut_etre.push((nom, k));
        }
    }
    let total: usize = surs.iter().map(|x| x.1).sum();
    if total < lourd && peut_etre.is_empty() {
        return None;
    }
    let noms = |l: &mut Vec<(String, usize)>| {
        l.sort_by_key(|x| std::cmp::Reverse(x.1));
        l.iter().take(4).map(|(n, k)| format!("{n} ~{k} tk")).collect::<Vec<_>>().join(", ")
    };
    let suite = if peut_etre.is_empty() { String::new() } else { f!(" Les règles citent aussi, peut-être à lire en entier : {}.", " The rules also mention, maybe to be read in full: {}.", noms(&mut peut_etre)) };
    Some(f!("Au démarrage, une IA lit ~{total} tk de règles : {}.{suite} Sans gravité si le reste du travail lit peu. Sinon, garde l'essentiel dans les règles et mets le détail dans des notes lues à la demande.", "At startup, an AI reads ~{total} tk of rules: {}.{suite} Harmless if the rest of the work reads little. Otherwise, keep the essentials in the rules and move the detail to notes read on demand.", noms(&mut surs)))
}

pub fn examiner(mem: &Memoire) -> String {
    rapport(mem, "")
}

/// `tete` : ce qui précède les réglages proposés, pour qu'ils se collent ensemble.
fn rapport(mem: &Memoire, tete: &str) -> String {
    let notes: Vec<&Note> = mem.notes.iter().filter(|n| !n.est_objet() && !mem.est_journal(n) && !n.modele_a_remplir()).collect();
    // Des notes en anglais se relisent avec le réglage qui fait comprendre leurs mots : le reste des propositions en dépend.
    if !mem.config.source.contains("langue") && en_anglais(&notes) {
        const LANGUE: &str = "[projet]\nlangue = \"en\"";
        let (deja, source) = match mem.config.source.contains("[projet]") {
            true => (true, mem.config.source.replacen("[projet]", LANGUE, 1)),
            false => (false, format!("{LANGUE}\n{}", mem.config.source)),
        };
        let relu = Config::lire(&mem.racine, source).and_then(|mut c| {
            c.dehors = mem.config.dehors;
            c.acces = mem.config.acces.clone();
            Memoire::ouvrir_avec(&mem.racine, c)
        });
        if let Ok(relu) = relu {
            if deja {
                return f!("Les notes sont en anglais. Ajoute d'abord sous [projet] : langue = \"en\". Les propositions ci-dessous en dépendent.\n{}",
                          "The notes are in English. First add under [projet]: langue = \"en\". The proposals below depend on it.\n{}", rapport(&relu, ""));
            }
            return f!("Les notes sont en anglais, d'où langue = \"en\" dans les propositions.\n{}", "The notes are in English, hence langue = \"en\" in the proposals.\n{}", rapport(&relu, LANGUE));
        }
    }
    let sans = |f: &dyn Fn(&Note) -> bool| notes.iter().filter(|n| f(n)).count();
    let mut l = vec![
        f!("{} notes : {} sans type, {} sans résumé écrit, {} sans date maj.", "{} notes: {} without type, {} without a written summary, {} without an update date.", notes.len(),
                sans(&|n| n.champs.lire("type").is_none()), sans(&|n| !n.resume_ecrit), sans(&|n| n.champs.lire("maj").is_none())),
    ];
    let lourdes = sans(&|n| n.taille > mem.config.budget("note"));
    if lourdes > 0 {
        l.push(f!("{lourdes} notes dépassent le budget de lecture : les découper aide plus que tout le reste.", "{lourdes} notes exceed the reading budget: splitting them helps more than anything else."));
    }
    let ailleurs = autres_formats(&mem.racine, &mem.config.ignores, &DOCUMENTATION);
    if let Some(vide) = sans_note(mem) {
        l.push(f!("Ce projet : {vide}.", "This project: {vide}."));
    } else if ailleurs.1 > notes.len() {
        l.push(f!("La documentation est surtout en .{} : {} fichiers, contre {} notes en Markdown. L'outil ne lit que le Markdown, donc presque rien d'elle.",
                  "The documentation is mostly in .{}: {} files, against {} Markdown notes. The tool only reads Markdown, so almost nothing of it.", ailleurs.0, ailleurs.1, notes.len()));
    }
    l.extend(poids_au_depart(mem));
    let mots = &mem.config.mots;
    let (mut statuts, mut relations, mut champs) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    let mut suivis: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut code: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut ecartes = vec![];
    let mut types: BTreeMap<String, Vec<&Note>> = BTreeMap::new();
    for n in &notes {
        let genre = n.genre();
        if mem.config.genre(&genre).is_none() {
            types.entry(genre.clone()).or_default().push(n);
        }
        if !n.mot_statut().is_empty() && mots.statut(&genre, &n.mot_statut()).is_none() {
            *statuts.entry(n.mot_statut()).or_insert(0) += 1;
        }
        for (nom, v) in &n.champs.0 {
            if mots.relation(nom).is_some() || mots.champ(&genre, nom).is_some() || ["relu_avec", "jamais_relu"].contains(&nom.as_str()) || nom == "remplacee_par" && n.remplacee_dite {
                continue;
            }
            if v.liste().iter().any(|v| v.contains("[[")) {
                for x in crate::note::cibles(&v.liste()) {
                    let c = suivis.entry(nom.clone()).or_insert((0, 0));
                    c.0 += (mem.resoudre(&x, Some(n)).len() == 1) as usize;
                    c.1 += 1;
                }
                *relations.entry(nom.clone()).or_insert(0) += 1;
            } else {
                // « src/prix.ts#total », ou un fichier du projet : c'est là que la note se vérifie.
                let (vus, total) = code.entry(nom.clone()).or_insert((0, 0));
                for v in v.liste() {
                    let (fichier, suite) = v.split_once('#').unwrap_or((&v, ""));
                    *total += 1;
                    *vus += (!fichier.ends_with(".md") && !fichier.contains(' ') && !suite.contains(' ') && fichier.contains('.') && mem.racine.join(fichier).is_file()) as usize;
                }
                *champs.entry(nom.clone()).or_insert(0) += 1;
            }
        }
    }
    // Des cibles qui ne sont pas des notes donneraient autant d'erreurs : ce champ n'est pas une relation.
    relations.retain(|nom: &String, _: &mut usize| suivis.get(nom).is_none_or(|(bons, total)| {
        if 2 * bons < *total { ecartes.push(f!("{nom} ({} cibles sur {total} introuvables)", "{nom} ({} targets out of {total} not found)", total - bons)); }
        2 * bons >= *total
    }));
    if !ecartes.is_empty() {
        l.push(f!("Champs avec des liens qui ne mènent pas à une note, à laisser tels quels : {}.", "Fields with links that do not lead to a note, to leave as they are: {}.", ecartes.join(", ")));
    }
    // Un doute porté par la plupart des notes ne distingue plus rien : l'alerte serait partout.
    let partout: Vec<String> = champs.iter().filter(|(m, k)| deviner(&CHAMPS_COURANTS, m, "") == "doute" && **k >= 5 && 2 * **k > notes.len()).map(|(m, _)| m.clone()).collect();
    for m in &partout {
        l.push(f!("« {m} » est dans {} notes sur {} : le déclarer comme doute mettrait une alerte presque partout. À laisser tel quel.", "“{m}” is in {} notes out of {}: declaring it as a doubt would raise a warning almost everywhere. Leave it as it is.", champs[m], notes.len()));
    }
    let mut bloc = vec![];
    let mut table = |titre: &str, trouves: &BTreeMap<String, usize>, sens: &dyn Fn(&str) -> &'static str| {
        let lignes: Vec<String> = trouves.iter().map(|(m, k)| (m, k, sens(m))).filter(|x| !x.2.is_empty())
            .map(|(m, k, s)| format!("{} = \"{s}\"  # {k} note(s)", cle(m))).collect();
        if !lignes.is_empty() {
            bloc.push(format!("[{titre}]\n{}", lignes.join("\n")));
        }
    };
    table("statuts", &statuts, &|m| deviner_statut(m, "actif"));
    table("relations", &relations, &|m| deviner(&RELATIONS_COURANTES, m, RELATIONS[3]));
    table("champs", &champs, &|m| if code.get(m).is_some_and(|(vus, total)| *vus >= 2 && 2 * vus > *total) { "preuves" } else if partout.iter().any(|x| x == m) { "" } else { deviner(&CHAMPS_COURANTS, m, "") });
    for (nom, siennes) in &types {
        let dossier = plus_frequent(siennes.iter().map(|n| crate::memoire::parent(&n.chemin).to_string()));
        bloc.push(f!("[types.{}]  # {} note(s)\ndossier = {:?}\nvalidation = \"ia\"  # ou \"humain\", si toi seul peux valider", "[types.{}]  # {} note(s)\ndossier = {:?}\nvalidation = \"ia\"  # or \"humain\", if only you can approve", cle(nom), siennes.len(),
                          if dossier.is_empty() { "notes" } else { &dossier }));
    }
    let rendus = dossiers_de_rendus(mem, &notes);
    if !rendus.is_empty() {
        let k: usize = rendus.iter().map(|x| x.1).sum();
        let tous: Vec<String> = mem.config.journal.iter().map(String::as_str).chain(rendus.iter().map(|x| x.0)).map(|d| format!("{d:?}")).collect();
        let ligne = format!("journal = [{}]", tous.join(", "));
        if mem.config.source.lines().any(|x| x.split('#').next().unwrap().trim() == "[dossiers]") {
            l.push(f!("Comptes rendus : {k} notes que la recherche ne reconnaît pas comme telles. Sous [dossiers], remplace la ligne « journal » par : {ligne}. Ceux qui sont plus récents qu'une décision seront alors annoncés avec elle.",
                      "Reports: {k} notes that the search does not recognise as such. Under [dossiers], replace the “journal” line with: {ligne}. Those more recent than a decision will then be announced with it."));
        } else {
            bloc.push(f!("[dossiers]  # {k} comptes rendus, annoncés s'ils sont plus récents qu'une décision\n{ligne}", "[dossiers]  # {k} reports, announced when more recent than a decision\n{ligne}"));
        }
    }
    let mut dossiers = dossiers_parlants(&notes);
    for (d, k) in dossiers_de_fiches(&notes) {
        let dedans = |x: &str| x == d || x.strip_prefix(d).is_some_and(|r| r.starts_with('/')) || d.strip_prefix(x).is_some_and(|r| r.starts_with('/'));
        if !dossiers.keys().any(|x| dedans(x.0)) {
            dossiers.insert((d, "decision"), k);
        }
    }
    if !dossiers.is_empty() {
        let nomme = |t: &str| mem.config.genre(t).map_or(t.to_string(), |g| g.nom.clone());
        let lignes: Vec<String> = dossiers.iter().map(|((d, t), k)| (d, nomme(t), k)).map(|(d, t, k)| f!("{d:?} = \"{t}\"  # {k} note(s) sans type", "{d:?} = \"{t}\"  # {k} note(s) without type")).collect();
        bloc.push(format!("[dossiers.types]\n{}", lignes.join("\n")));
    }
    for (fichier, k) in journaux(mem) {
        let genre = type_probable(fichier, "");
        bloc.push(f!("[[objets]]  # {k} entrées datées\ntype = {:?}  # à vérifier\nforme = \"journal\"\nfichiers = [{fichier:?}]\n{}defaut = \"valide\"  # le statut d'une entrée qui n'en dit rien", "[[objets]]  # {k} dated entries\ntype = {:?}  # to check\nforme = \"journal\"\nfichiers = [{fichier:?}]\n{}defaut = \"valide\"  # the status of an entry that does not say it", if genre.is_empty() { "note" } else { genre }, if genre == "decision" { "" } else { "# " }));
    }
    let mut incertains = vec![];
    // Des préfixes sans sens connu, dans un même fichier : une famille, si d'autres notes en citent les lignes.
    let mut familles: BTreeMap<String, Vec<(String, usize)>> = BTreeMap::new();
    let trouves = registres(mem);
    for (prefixe, k, fichier) in trouves.clone() {
        let genre = type_probable(&fichier, &prefixe);
        // « D1 à D7 » à côté d'un grand registre « D-001 » : des réponses numérotées, pas des décisions.
        let lettres = |p: &str| p.replace('-', "");
        let ecrase = trouves.iter().any(|x| x.1 >= 3 * k && x.0 != prefixe && type_probable(&x.2, &x.0) == genre
            && (lettres(&x.0) == lettres(&prefixe) || type_probable(&fichier, "").is_empty()));
        match if ecrase { "" } else { genre } {
            "" => familles.entry(fichier).or_default().push((prefixe, k)),
            genre => bloc.push(registre(mem, genre, &[(prefixe, k)], &fichier)),
        }
    }
    for (fichier, membres) in familles {
        let citee = |p: &str| mem.notes.iter().filter(|n| n.chemin != fichier).any(|n| {
            n.cherchable().match_indices(p).any(|(i, _)| n.cherchable()[i + p.len()..].starts_with(|c: char| c.is_ascii_digit()) && !n.cherchable()[..i].ends_with(|c: char| c.is_alphanumeric() || c == '-'))
        });
        // Une famille dont une ligne est citée se déclare entière.
        let nommes = |x: &(String, usize)| x.0.trim_end_matches('-').len() > 1;
        let entiere = membres.len() >= 3 && membres.iter().any(|x| nommes(x) && citee(&x.0));
        let (cites, autres): (Vec<_>, Vec<_>) = membres.into_iter().partition(|x| nommes(x) && (entiere || citee(&x.0)));
        if !cites.is_empty() {
            bloc.push(registre(mem, "note", &cites, &fichier));
        }
        incertains.extend(autres.iter().map(|(prefixe, k)| f!("{prefixe}1, {prefixe}2… ({k} lignes, {fichier})", "{prefixe}1, {prefixe}2… ({k} rows, {fichier})")));
    }
    if !incertains.is_empty() {
        l.push(f!("Lignes numérotées de sens inconnu : {}. À déclarer dans [[objets]] seulement si on les cite ailleurs.", "Numbered rows of unknown meaning: {}. Declare them in [[objets]] only if they are cited elsewhere.", incertains.join(" ; ")));
    }
    // Un résumé chiffré qui a des preuves : le contrôle existe, mais il ne se devine pas.
    let chiffrees = |g: &str| notes.iter().filter(|n| n.genre() == g && !nombres(&n.resume).is_empty() && !n.champs.liste("preuves").is_empty()).count();
    let types_chiffres: Vec<String> = mem.config.types.iter().filter(|t| t.chiffres.is_none()).map(|t| (t, chiffrees(&t.nom))).filter(|x| x.1 >= 3)
        .map(|(t, k)| format!("[types.{}] ({k} notes)", cle(&t.nom))).collect();
    if !types_chiffres.is_empty() {
        l.push(f!("Des résumés donnent des chiffres et des preuves. Sous {}, « chiffres = true » signale un écart, « chiffres = \"erreur\" » bloque ceux que la note nomme dans « chiffres: [...] ».", "Some summaries give figures and evidence. Under {}, “chiffres = true” reports a mismatch, “chiffres = \"erreur\"” blocks those the note names in “chiffres: [...]”.", types_chiffres.join(", ")));
    }
    let autres: Vec<String> = champs.iter().filter(|x| deviner(&CHAMPS_COURANTS, x.0, "").is_empty()).map(|(c, k)| format!("{c} ({k})")).collect();
    if !autres.is_empty() {
        l.push(f!("Champs propres au projet, gardés tels quels : {}. « afficher = [\"{}\"] » dans un type les montre.", "Fields specific to this project, kept as they are: {}. “afficher = [\"{}\"]” in a type shows them.",
                       autres.join(", "), autres[0].split(' ').next().unwrap()));
    }
    let (mut bloc, rejetes) = essayer(mem, bloc);
    if !tete.is_empty() {
        bloc.insert(0, tete.into());
    }
    if !rejetes.is_empty() {
        let noms: Vec<String> = rejetes.iter().map(|(nom, k)| format!("{nom} (+{k})")).collect();
        l.push(f!("Réglages écartés, car ils ajouteraient des erreurs : {}. Corrige d'abord les notes, ou laisse ces mots tels quels.", "Settings left out, because they would add errors: {}. Fix the notes first, or leave these words as they are.", noms.join(", ")));
    }
    if bloc.is_empty() {
        l.push(t!("Tous les mots du projet ont déjà un sens. Rien à déclarer.", "Every word of the project already has a meaning. Nothing to declare.").into());
    } else {
        l.push(f!("\nÀ relire, puis à ajouter dans {}. Les sens sont devinés d'après les mots :\n\n{}", "\nTo read again, then to add to {}. The meanings are guessed from the words:\n\n{}", if mem.config.dehors { t!("le fichier « reglages » de ce projet, dans la couche", "the “reglages” file of this project, in the layer") } else { "memoire.toml" }, bloc.join("\n\n")));
    }
    l.join("\n") + "\n"
}
