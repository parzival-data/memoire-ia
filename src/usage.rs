//! Le journal d'usage : ce que ce projet demande à l'outil, gardé sur cette machine.
//!
//! Rien n'est noté sans `[usage] journal = true`. Rien n'est envoyé, et Git ignore le dossier entier.

use crate::memoire::Memoire;
use crate::texte::{court, tokens};
use crate::{Demande, montrer};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::sync::OnceLock;

type Resultat<T> = Result<T, String>;

const DOSSIER: &str = ".memoire";
const FICHIER: &str = "usage.jsonl";
/// Ce que le bilan montre de chaque liste.
const MONTRES: usize = 10;

/// Combien de notes la recherche a trouvées, et si elle s'est dite faible.
static RECHERCHE: OnceLock<(usize, bool)> = OnceLock::new();

pub fn recherche(total: usize, faible: bool) {
    let _ = RECHERCHE.set((total, faible));
}

/// Une ligne pour une commande qui a répondu. Un échec d'écriture se tait : le journal ne doit jamais gêner une réponse.
pub fn noter(commande: &str, d: &Demande, sortie: &str, reussi: bool) {
    // `fin` passe à chaque réponse sans que personne ne la demande, `usage` lit ce journal.
    if ["fin", "usage", "aide", "version", "installer"].contains(&commande) || !actif(&d.racine) {
        return;
    }
    let mut x = json!({"quand": maintenant(), "commande": commande, "mots": d.mots.join(" "), "tokens": tokens(sortie)});
    if !d.projet.is_empty() {
        x["projet"] = json!(d.projet);
    }
    if !reussi {
        x["echec"] = json!(true);
    }
    if let Some((total, faible)) = RECHERCHE.get() {
        x["trouvees"] = json!(total);
        x["faible"] = json!(faible);
    }
    let _ = ajouter(&d.racine, &x);
}

fn maintenant() -> String {
    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string()
}

/// Le réglage se lit seul : une commande rapide ne doit pas rouvrir toute la mémoire.
fn actif(racine: &Path) -> bool {
    std::fs::read_to_string(racine.join("memoire.toml")).ok().and_then(|t| t.parse::<toml::Table>().ok())
        .and_then(|t| t.get("usage")?.get("journal")?.as_bool()).unwrap_or(false)
}

fn ajouter(racine: &Path, x: &Value) -> std::io::Result<()> {
    let dossier = racine.join(DOSSIER);
    std::fs::create_dir_all(&dossier)?;
    // Le dossier s'ignore lui-même : rien à ajouter au .gitignore du projet, et aucun oubli possible.
    let garde = dossier.join(".gitignore");
    if !garde.is_file() {
        std::fs::write(garde, "*\n")?;
    }
    // Une seule écriture : deux IA qui travaillent ensemble ne mêlent pas leurs lignes.
    std::fs::OpenOptions::new().create(true).append(true).open(dossier.join(FICHIER))?.write_all(format!("{x}\n").as_bytes())
}

/// `memoire usage` résume le journal, `memoire usage <phrase>` y note une correction de l'humain.
pub fn usage(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    if !actif(&mem.racine) {
        return Err(t!("Le journal d'usage est éteint. Pour l'allumer, écris dans memoire.toml : [usage] puis journal = true. Il reste sur cette machine, hors de Git", "The usage log is off. To turn it on, write in memoire.toml: [usage] then journal = true. It stays on this machine, out of Git").into());
    }
    if !d.mots.is_empty() {
        let phrase = d.mots.join(" ");
        ajouter(&mem.racine, &json!({"quand": maintenant(), "commande": "correction", "mots": phrase})).map_err(|e| format!("{DOSSIER}/{FICHIER} : {e}"))?;
        *s += t!("Correction notée dans le journal d'usage. Corrige aussi la note fausse.\n", "Correction written in the usage log. Fix the wrong note too.\n");
        return Ok(());
    }
    let texte = std::fs::read_to_string(mem.racine.join(DOSSIER).join(FICHIER)).unwrap_or_default();
    // Une ligne coupée par un arrêt brutal ne fait pas perdre les autres.
    let lignes: Vec<Value> = texte.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    let mot = |x: &Value, champ: &str| x[champ].as_str().unwrap_or("").to_string();
    let mut par_commande: BTreeMap<String, (usize, u64)> = BTreeMap::new();
    for x in lignes.iter().filter(|x| x["commande"] != "correction") {
        let c = par_commande.entry(mot(x, "commande")).or_default();
        *c = (c.0 + 1, c.1 + x["tokens"].as_u64().unwrap_or(0));
    }
    let de = |f: &dyn Fn(&Value) -> bool| lignes.iter().filter(|x| f(x)).collect::<Vec<_>>();
    let vides = de(&|x| x["trouvees"] == 0);
    let faibles = de(&|x| x["faible"] == true && x["trouvees"] != 0);
    let corrections = de(&|x| x["commande"] == "correction");
    let donnees = json!({"depuis": lignes.first().map(|x| mot(x, "quand")), "commandes": par_commande.iter().map(|(c, (n, k))| (c.clone(), json!({"fois": n, "tokens": k}))).collect::<serde_json::Map<_, _>>(),
        "sans_resultat": vides, "faibles": faibles, "corrections": corrections});
    let mut l = vec![];
    match lignes.first() {
        None => l.push(t!("Le journal d'usage est allumé, et encore vide.", "The usage log is on, and still empty.").to_string()),
        Some(x) => {
            let (fois, lus) = par_commande.values().fold((0, 0), |a, c| (a.0 + c.0, a.1 + c.1));
            l.push(f!("Depuis le {} : {fois} commandes, ~{lus} tokens donnés à lire", "Since {}: {fois} commands, ~{lus} tokens given to read", mot(x, "quand").chars().take(10).collect::<String>()));
            l.extend(par_commande.iter().map(|(c, (n, k))| format!("- {c} : {n} × (~{k} tk)")));
        }
    }
    let mut liste = |titre: String, quoi: &[&Value]| {
        if !quoi.is_empty() {
            l.push(format!("{titre} {}", quoi.len()));
            l.extend(quoi.iter().rev().take(MONTRES).map(|x| format!("- {} : {}", mot(x, "quand").chars().take(10).collect::<String>(), court(&mot(x, "mots"), 160))));
        }
    };
    liste(t!("Recherches sans résultat :", "Searches without result:").into(), &vides);
    liste(t!("Recherches au résultat faible :", "Searches with a weak result:").into(), &faibles);
    liste(t!("Corrections de l'humain :", "Corrections by the human:").into(), &corrections);
    l.push(t!("Seules les commandes de l'outil sont comptées, sur cette machine : ni grep, ni un fichier ouvert directement.", "Only the commands of the tool are counted, on this machine: neither grep nor a file opened directly.").into());
    if !std::fs::read_to_string(mem.racine.join("AGENTS.md")).unwrap_or_default().contains("memoire usage") {
        l.push(t!("Pour que l'IA note tes corrections, ajoute à AGENTS.md : « L'humain corrige un fait venu des notes ? Lance `memoire usage \"ce qui était faux\"`. »", "For the AI to write down your corrections, add to AGENTS.md: “The human corrects a fact from the notes? Run `memoire usage \"what was wrong\"`.”").into());
    }
    montrer(s, d, donnees, l.join("\n"));
    Ok(())
}
