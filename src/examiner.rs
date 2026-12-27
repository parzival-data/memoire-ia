//! Regarde comment un projet existant écrit ses notes, et propose de quoi compléter `memoire.toml`. N'écrit rien.

use crate::memoire::Memoire;
use crate::note::Note;
use crate::texte::*;
use crate::vocabulaire::RELATIONS;
use std::collections::BTreeMap;

/// Mots courants, sans accents, et le sens qu'ils ont d'habitude.
const STATUTS_COURANTS: [(&str, &str); 6] = [
    ("valide", "valide validee accepte acceptee decide decidee acte actee approuve approuvee accepted approved"),
    ("propose", "propose proposee brouillon draft proposed relu relue a-valider a-relire"),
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
const CHAMPS_COURANTS: [(&str, &str); 5] = [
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

fn cle(mot: &str) -> String {
    if !mot.is_empty() && mot.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') { mot.into() } else { format!("{mot:?}") }
}

fn plus_frequent(valeurs: impl Iterator<Item = String>) -> String {
    let mut comptes: BTreeMap<String, usize> = BTreeMap::new();
    valeurs.for_each(|v| *comptes.entry(v).or_default() += 1);
    comptes.into_iter().max_by_key(|x| x.1).map_or(String::new(), |x| x.0)
}

/// Des tableaux dont les lignes commencent par un identifiant : préfixe, nombre et fichier le plus fréquent.
fn registres(mem: &Memoire) -> Vec<(String, usize, String)> {
    let mut trouves: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for n in mem.notes.iter().filter(|n| !n.est_objet()) {
        for l in n.cherchable().split('\n').filter(|l| l.trim_start().starts_with('|')) {
            let debut = l.trim_start_matches(|c: char| !c.is_alphanumeric());
            let id: String = debut.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
            let prefixe = id.trim_end_matches(|c: char| c.is_ascii_digit());
            if prefixe.len() < id.len() && !prefixe.is_empty() && prefixe.len() <= 12 && prefixe.chars().all(|c| c.is_ascii_uppercase() || c == '-') {
                trouves.entry(prefixe.into()).or_default().push(n.chemin.clone());
            }
        }
    }
    trouves.into_iter().filter(|x| x.1.len() >= 3).map(|(p, f)| (p, f.len(), plus_frequent(f.into_iter()))).collect()
}

pub fn examiner(mem: &Memoire) -> String {
    let notes: Vec<&Note> = mem.notes.iter().filter(|n| !n.est_objet() && !mem.est_journal(n)).collect();
    let sans = |f: &dyn Fn(&Note) -> bool| notes.iter().filter(|n| f(n)).count();
    let mut l = vec![
        format!("{} notes : {} sans type, {} sans résumé écrit, {} sans date maj.", notes.len(),
                sans(&|n| n.champs.lire("type").is_none()), sans(&|n| !n.resume_ecrit), sans(&|n| n.champs.lire("maj").is_none())),
    ];
    let lourdes = sans(&|n| n.taille > mem.config.budget("note"));
    if lourdes > 0 {
        l.push(format!("{lourdes} notes dépassent le budget de lecture : les découper aide plus que tout le reste."));
    }
    let mots = &mem.config.mots;
    let (mut statuts, mut relations, mut champs) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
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
            if mots.relation(nom).is_some() || mots.champ(&genre, nom).is_some() || nom == "relu_avec" {
                continue;
            }
            if v.liste().iter().any(|v| v.contains("[[")) {
                *relations.entry(nom.clone()).or_insert(0) += 1;
            } else {
                *champs.entry(nom.clone()).or_insert(0) += 1;
            }
        }
    }
    let mut bloc = vec![];
    let mut table = |titre: &str, trouves: &BTreeMap<String, usize>, sens: &dyn Fn(&str) -> &'static str| {
        let lignes: Vec<String> = trouves.iter().map(|(m, k)| (m, k, sens(m))).filter(|x| !x.2.is_empty())
            .map(|(m, k, s)| format!("{} = \"{s}\"  # {k} note(s)", cle(m))).collect();
        if !lignes.is_empty() {
            bloc.push(format!("[{titre}]\n{}", lignes.join("\n")));
        }
    };
    table("statuts", &statuts, &|m| deviner(&STATUTS_COURANTS, m, "actif"));
    table("relations", &relations, &|m| deviner(&RELATIONS_COURANTES, m, RELATIONS[3]));
    table("champs", &champs, &|m| deviner(&CHAMPS_COURANTS, m, ""));
    for (nom, siennes) in &types {
        let dossier = plus_frequent(siennes.iter().map(|n| crate::memoire::parent(&n.chemin).to_string()));
        bloc.push(format!("[types.{}]  # {} note(s)\ndossier = {:?}\nvalidation = \"ia\"  # ou \"humain\", si toi seul peux valider", cle(nom), siennes.len(),
                          if dossier.is_empty() { "notes" } else { &dossier }));
    }
    for (prefixe, k, fichier) in registres(mem) {
        bloc.push(format!("[[objets]]  # {k} lignes de tableau\ntype = \"decision\"  # à choisir\nmotif = \"{prefixe}[0-9]+\"\nfichiers = [{fichier:?}]\n# statut = \"nom de la colonne\""));
    }
    let autres: Vec<String> = champs.iter().filter(|x| deviner(&CHAMPS_COURANTS, x.0, "").is_empty()).map(|(c, k)| format!("{c} ({k})")).collect();
    if !autres.is_empty() {
        l.push(format!("Champs propres au projet, gardés tels quels : {}. « afficher = [\"{}\"] » dans un type les montre.",
                       autres.join(", "), autres[0].split(' ').next().unwrap()));
    }
    if bloc.is_empty() {
        l.push("Tous les mots du projet ont déjà un sens. Rien à déclarer.".into());
    } else {
        l.push(format!("\nÀ relire, puis à ajouter dans memoire.toml. Les sens sont devinés d'après les mots :\n\n{}", bloc.join("\n\n")));
    }
    l.join("\n") + "\n"
}
