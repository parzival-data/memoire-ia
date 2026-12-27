//! Rejoue `scenarios.json` : des projets d'essai, des commandes et les réponses attendues.
//!
//! Après un changement voulu : `MEMOIRE_ENREGISTRER=1 cargo test --test scenarios`, puis relis le diff.

use serde_json::{Value, json};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Stdio;

mod outils;
use outils::{Essai, programme};

fn contenu(base: &Path, dossier: &Path, garder: &dyn Fn(&str) -> bool, sortie: &mut serde_json::Map<String, Value>) {
    let mut entrees: Vec<_> = fs::read_dir(dossier).into_iter().flatten().flatten().map(|e| e.path()).collect();
    entrees.sort();
    for e in entrees {
        let nom = e.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/");
        if e.is_dir() {
            contenu(base, &e, garder, sortie);
        } else if garder(&nom) {
            sortie.insert(nom, json!(fs::read_to_string(&e).unwrap()));
        }
    }
}

fn lancer(dossier: &Path, mots: &[&str], entree: &str) -> Value {
    let mut p = programme().arg("--racine").arg(dossier).args(mots)
        .env("MEMOIRE_JOUR", "2026-06-15").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let _ = p.stdin.take().unwrap().write_all(entree.as_bytes()); // une commande qui n'attend rien peut déjà être finie
    let r = p.wait_with_output().unwrap();
    let texte = |o: Vec<u8>| String::from_utf8(o).unwrap();
    json!({"code": r.status.code(), "sortie": texte(r.stdout), "erreur": texte(r.stderr)})
}

fn jouer(nom: &str) {
    let fichier = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenarios.json");
    let mut tous: Value = serde_json::from_str(&fs::read_to_string(&fichier).unwrap()).unwrap();
    let essai = Essai::nouveau(nom);
    for (f, texte) in tous[nom]["fichiers"].as_object().unwrap() {
        essai.ecrire(f, texte.as_str().unwrap());
    }
    let mut ecarts = vec![];
    for (i, etape) in tous[nom]["etapes"].as_array_mut().unwrap().iter_mut().enumerate() {
        let (d, cas) = (essai.chemin(etape[0].as_str().unwrap()), etape[1].as_str().unwrap().to_string());
        let (commande, reste) = cas.split_once(' ').unwrap_or((&cas, ""));
        let recu = match commande {
            "INDEX" | "FICHIERS" => {
                let mut m = serde_json::Map::new();
                let index = commande == "INDEX";
                contenu(&d, &d, &|n| n.ends_with(".md") && n.starts_with("index/") == index && (index || !n.starts_with("catalogue/")), &mut m);
                Value::Object(m)
            }
            "GIT" => {
                essai.commit(etape[0].as_str().unwrap());
                Value::Null
            }
            "ECRIRE" => {
                let mut f = fs::OpenOptions::new().append(true).create(true).open(d.join(reste)).unwrap();
                writeln!(f, "Ajout {i}. [[nulle-part]]").unwrap();
                Value::Null
            }
            "FIN" => lancer(&d, &["fin"], reste),
            _ => lancer(&d, &cas.split(' ').collect::<Vec<_>>(), ""),
        };
        let recu: Value = serde_json::from_str(&recu.to_string().replace(&essai.racine(), "<RACINE>")).unwrap();
        if etape[2] != recu {
            ecarts.push(format!("--- {}> {cas}\nattendu : {}\nreçu    : {recu}", etape[0], etape[2]));
            etape[2] = recu;
        }
    }
    if std::env::var_os("MEMOIRE_ENREGISTRER").is_some() {
        fs::write(&fichier, serde_json::to_string_pretty(&tous).unwrap() + "\n").unwrap();
    } else {
        assert!(ecarts.is_empty(), "{} écart(s)\n{}", ecarts.len(), ecarts[..ecarts.len().min(5)].join("\n"));
    }
}

#[test]
fn scenarios() {
    jouer("projet");
    jouer("foret");
}
