//! Regarde comment un projet existant écrit ses notes, et propose de quoi compléter `memoire.toml`. N'écrit rien.

use crate::memoire::Memoire;
use crate::note::Note;
use crate::texte::*;
use crate::vocabulaire::RELATIONS;
use std::collections::BTreeMap;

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

/// Le type que suggèrent le nom du fichier, puis le préfixe des identifiants. Rien si on ne peut pas le dire.
fn type_probable(fichier: &str, prefixe: &str) -> &'static str {
    let (fichier, prefixe) = (sans_accents(fichier), sans_accents(prefixe.trim_end_matches('-')));
    let indices = [("decision", "decision", "d dec adr"), ("question", "question", "q"), ("regle", "regle", "r reg"), ("exigence", "regle", "ex exg req")];
    indices.iter().find(|x| fichier.contains(x.0)).or_else(|| indices.iter().find(|x| x.2.split(' ').any(|p| p == prefixe))).map_or("", |x| x.1)
}

/// Des tableaux dont les lignes commencent par un identifiant : préfixe, nombre et fichier le plus fréquent.
/// Une suite numérotée est un registre ; des numéros épars sont des références, comme un brevet ou une marque.
fn registres(mem: &Memoire) -> Vec<(String, usize, String)> {
    let mut numeros: BTreeMap<String, std::collections::BTreeSet<u64>> = BTreeMap::new();
    let mut trouves: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for n in mem.notes.iter().filter(|n| !n.est_objet()) {
        for l in n.cherchable().split('\n').filter(|l| l.trim_start().starts_with('|')) {
            let debut = l.trim_start_matches(|c: char| !c.is_alphanumeric());
            let id: String = debut.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
            let prefixe = id.trim_end_matches(|c: char| c.is_ascii_digit());
            if prefixe.len() < id.len() && !prefixe.is_empty() && prefixe.len() <= 12 && prefixe.chars().all(|c| c.is_ascii_uppercase() || c == '-') {
                numeros.entry(prefixe.into()).or_default().insert(id[prefixe.len()..].parse().unwrap_or(u64::MAX));
                trouves.entry(prefixe.into()).or_default().push(n.chemin.clone());
            }
        }
    }
    trouves.into_iter().filter(|x| {
        let n = &numeros[&x.0];
        n.len() >= 3 && *n.last().unwrap() <= 10 * n.len() as u64 + 20
    }).map(|(p, f)| (p, f.len(), plus_frequent(f.into_iter()))).collect()
}

/// Les dossiers dont le nom dit ce qu'ils contiennent, avec leurs notes sans type.
fn dossiers_parlants<'a>(notes: &[&'a Note]) -> BTreeMap<(&'a str, &'static str), usize> {
    const NOMS: [(&str, &str); 4] = [("decision", "decision decisions adr adrs"), ("question", "question questions"), ("regle", "regle regles rule rules"), ("methode", "methode methodes")];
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

/// Les fichiers qui tiennent plusieurs entrées datées : un journal, dont chaque entrée peut compter à part.
fn journaux(mem: &Memoire) -> Vec<(&str, usize)> {
    mem.notes.iter().filter(|n| !n.est_objet() && n.objets.is_empty())
        .map(|n| (n.chemin.as_str(), n.sections.iter().filter(|s| date_en_tete(&s.titre).is_some()).count())).filter(|x| x.1 >= 5).collect()
}

/// Garde les réglages qui n'ajoutent aucune erreur, en les essayant l'un après l'autre sans rien écrire.
/// Rend aussi ceux qui en ajouteraient, avec leur nombre.
fn essayer(mem: &Memoire, blocs: Vec<String>) -> (Vec<String>, Vec<(String, usize)>) {
    // Un bloc déjà présent dans le fichier ne se répète pas : son essai est illisible, et on le laisse à relire.
    let erreurs = |gardes: &[String]| Memoire::ouvrir_avec(&mem.racine, &gardes.join("\n\n")).and_then(|m| m.verifier(None, None))
        .map(|c| c.iter().filter(|c| c.erreur).count()).ok();
    let (mut gardes, mut rejetes): (Vec<String>, Vec<(String, usize)>) = (vec![], vec![]);
    let mut connues = erreurs(&[]).unwrap_or(0);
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
                    rejetes.push((bloc.lines().take(2).map(|l| l.split("  #").next().unwrap()).collect::<Vec<_>>().join(" "), k - connues));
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
    let mut suivis: BTreeMap<String, (usize, usize)> = BTreeMap::new();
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
            if mots.relation(nom).is_some() || mots.champ(&genre, nom).is_some() || nom == "relu_avec" || nom == "remplacee_par" && n.remplacee_dite {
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
                *champs.entry(nom.clone()).or_insert(0) += 1;
            }
        }
    }
    // Des cibles qui ne sont pas des notes donneraient autant d'erreurs : ce champ n'est pas une relation.
    relations.retain(|nom: &String, _: &mut usize| suivis.get(nom).is_none_or(|(bons, total)| {
        if 2 * bons < *total { ecartes.push(format!("{nom} ({} cibles sur {total} introuvables)", total - bons)); }
        2 * bons >= *total
    }));
    if !ecartes.is_empty() {
        l.push(format!("Champs avec des liens qui ne mènent pas à une note, à laisser tels quels : {}.", ecartes.join(", ")));
    }
    // Un doute porté par la plupart des notes ne distingue plus rien : l'alerte serait partout.
    let partout: Vec<String> = champs.iter().filter(|(m, k)| deviner(&CHAMPS_COURANTS, m, "") == "doute" && **k >= 5 && 2 * **k > notes.len()).map(|(m, _)| m.clone()).collect();
    for m in &partout {
        l.push(format!("« {m} » est dans {} notes sur {} : le déclarer comme doute mettrait une alerte presque partout. À laisser tel quel.", champs[m], notes.len()));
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
    table("champs", &champs, &|m| if partout.iter().any(|x| x == m) { "" } else { deviner(&CHAMPS_COURANTS, m, "") });
    for (nom, siennes) in &types {
        let dossier = plus_frequent(siennes.iter().map(|n| crate::memoire::parent(&n.chemin).to_string()));
        bloc.push(format!("[types.{}]  # {} note(s)\ndossier = {:?}\nvalidation = \"ia\"  # ou \"humain\", si toi seul peux valider", cle(nom), siennes.len(),
                          if dossier.is_empty() { "notes" } else { &dossier }));
    }
    let dossiers = dossiers_parlants(&notes);
    if !dossiers.is_empty() {
        let lignes: Vec<String> = dossiers.iter().map(|((d, t), k)| format!("{d:?} = \"{t}\"  # {k} note(s) sans type")).collect();
        bloc.push(format!("[dossiers.types]\n{}", lignes.join("\n")));
    }
    for (fichier, k) in journaux(mem) {
        let genre = type_probable(fichier, "");
        bloc.push(format!("[[objets]]  # {k} entrées datées\ntype = {:?}  # à vérifier\nforme = \"journal\"\nfichiers = [{fichier:?}]\n# defaut = \"valide\"  # le statut d'une entrée qui n'en dit rien", if genre.is_empty() { "note" } else { genre }));
    }
    let mut incertains = vec![];
    for (prefixe, k, fichier) in registres(mem) {
        match type_probable(&fichier, &prefixe) {
            "" => incertains.push(format!("{prefixe}1, {prefixe}2… ({k} lignes, {fichier})")),
            genre => bloc.push(format!("[[objets]]  # {k} lignes de tableau\ntype = {genre:?}  # à vérifier\nmotif = \"{prefixe}[0-9]+\"\nfichiers = [{fichier:?}]\n# statut = \"nom de la colonne\"")),
        }
    }
    if !incertains.is_empty() {
        l.push(format!("Lignes numérotées de sens inconnu : {}. À déclarer dans [[objets]] seulement si on les cite ailleurs.", incertains.join(" ; ")));
    }
    // Un résumé chiffré qui a des preuves : le contrôle existe, mais il ne se devine pas.
    let chiffrees = |g: &str| notes.iter().filter(|n| n.genre() == g && !nombres(&n.resume).is_empty() && !n.champs.liste("preuves").is_empty()).count();
    let types_chiffres: Vec<String> = mem.config.types.iter().filter(|t| t.chiffres.is_none()).map(|t| (t, chiffrees(&t.nom))).filter(|x| x.1 >= 3)
        .map(|(t, k)| format!("[types.{}] ({k} notes)", cle(&t.nom))).collect();
    if !types_chiffres.is_empty() {
        l.push(format!("Des résumés donnent des chiffres et des preuves. Sous {}, « chiffres = true » signale un écart, « chiffres = \"erreur\" » bloque ceux que la note nomme dans « chiffres: [...] ».", types_chiffres.join(", ")));
    }
    let autres: Vec<String> = champs.iter().filter(|x| deviner(&CHAMPS_COURANTS, x.0, "").is_empty()).map(|(c, k)| format!("{c} ({k})")).collect();
    if !autres.is_empty() {
        l.push(format!("Champs propres au projet, gardés tels quels : {}. « afficher = [\"{}\"] » dans un type les montre.",
                       autres.join(", "), autres[0].split(' ').next().unwrap()));
    }
    let (bloc, rejetes) = essayer(mem, bloc);
    if !rejetes.is_empty() {
        let noms: Vec<String> = rejetes.iter().map(|(nom, k)| format!("{nom} (+{k})")).collect();
        l.push(format!("Réglages écartés, car ils ajouteraient des erreurs : {}. Corrige d'abord les notes, ou laisse ces mots tels quels.", noms.join(", ")));
    }
    if bloc.is_empty() {
        l.push("Tous les mots du projet ont déjà un sens. Rien à déclarer.".into());
    } else {
        l.push(format!("\nÀ relire, puis à ajouter dans memoire.toml. Les sens sont devinés d'après les mots :\n\n{}", bloc.join("\n\n")));
    }
    l.join("\n") + "\n"
}
