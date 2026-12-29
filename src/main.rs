//! memoire : une mémoire de projet en Markdown, lisible par toute IA à faible coût.
//!
//! Les notes sont la seule source : rien n'est stocké ailleurs, tout se recalcule.

#[macro_use]
mod langue;

mod audit;
mod carte;
mod couche;
mod examiner;
mod fonction;
mod index;
mod installation;
mod memoire;
mod note;
mod objet;
mod oreille;
mod propager;
mod recent;
mod renommage;
mod texte;
mod usage;
mod valeur;
mod vocabulaire;
mod vue;

use couche::*;
use memoire::*;
use note::{Note, lire_entete, modifier_entete};
use renommage::Parti;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use texte::*;
use vocabulaire::{STATUTS, dire_sens};

type Resultat<T> = Result<T, String>;

const AIDE: &str = "\
Mémoire de projet en Markdown pour les IA et les humains.

memoire [--racine DOSSIER] [--projet NOM] <commande>

  chercher <mots>          trouver où lire (--max, --type, --tout, --json)

  fiche <note>             statut, liens et plan d'une note, sans son texte (--json)
  lire <note>[#section]    lire une note, ou une section (--tout)
  impact <note ou fichier> ce qui est à relire si cette note ou ce fichier change, et qui en parle ; plusieurs à la fois (--json)
  liste                    notes par type, statut ou champ (--type, --statut, --champ qui=ana, --max, --json)
  vue [sujet]              à l'essai, vue d'ensemble du projet, ou d'un sujet : décisions, règles, questions (--max, --json)
  code [zone]              à l'essai, carte du code : un dossier, un fichier ou une fonction, ce qui s'en sert et ses notes (--json)
  usage [phrase]           le journal local des recherches et des corrections, s'il est allumé (--json)
  nouveau <type> <titre>   créer une note, complète en une fois (--resume, --texte, --sujets a,b, --depend-de, --remplace, --preuves,
                           --decide-par, --dossier)
  a-revoir [journal]       les notes les plus risquées à recontrôler, ou les comptes rendus à relier aux règles (--max, --json)
  fin                      contrôle automatique de fin de réponse (appelé par les hooks)
  revu <note…>             noter que des notes relues sont toujours vraies
  valider <note> --par X   réservé à l'humain : valider une décision ou une règle
  verifier                 chercher les incohérences (--depuis, --max, --json)
  audit                    faire relire toutes les notes par une IA : où on en est, et la méthode (--fait complet ou court)
  relire [page]            le texte de toutes les notes, par pages, pour un audit (--changees, --json)
  construire               recalculer index/
  mettre-a-jour            passer ce projet à la version du programme : règles, contrôle sur GitHub, index
  examiner                 pour un projet existant : ses mots, et de quoi compléter memoire.toml
  installer <dossier>      poser les règles et la configuration, sans rien remplacer (--couche)

Depuis une couche ou l'arbre mère :

  ou <phrase>              de quel projet parle-t-on ? (--json)
  projets                  le catalogue (--theme, --etat, --json)
  themes [nom]             les thèmes communs, ou les notes d'un thème (--max, --json)
  chercher <mots>          ajoute --projets, ou --theme <thème>
  lire <projet>:<note>     de même pour fiche et impact
  --projet NOM <commande>  lire un projet relié sans y aller : chercher, liste, verifier, examiner…

Outil trop lourd pour un projet ? Il peut garder sa façon de faire et rester relié :
https://github.com/parzival-data/memoire-ia/blob/main/docs/memoire-sur-mesure.md";

const AIDE_EN: &str = "\
Project memory in Markdown for AIs and humans.

memoire [--root FOLDER] [--project NAME] <command>

  search <words>           find where to read (--max, --type, --all, --json)

  card <note>              status, links and outline of a note, without its text (--json)
  read <note>[#section]    read a note, or one section (--all)
  impact <note or file>    what to read again if this note or this file changes, and what mentions it; several at once (--json)
  list                     notes by type, status or field (--type, --status, --field who=ana, --max, --json)
  overview [topic]         on trial, the whole project, or one topic: decisions, rules, questions (--max, --json)
  code [area]              on trial, code map: a folder, a file or a function, what uses it and its notes (--json)
  usage [sentence]         the local log of searches and corrections, if it is on (--json)
  new <type> <title>       create a note, complete in one go (--summary, --text, --topics a,b, --depends-on, --replaces, --evidence,
                           --decided-by, --folder)
  stale [journal]          the riskiest notes to check again, or the reports to link to the rules (--max, --json)
  done                     automatic check at the end of an answer (called by the hooks)
  reviewed <note…>         record that notes were read again and are still true
  approve <note> --by X    for the human only: approve a decision or a rule
  check                    look for inconsistencies (--since, --max, --json)
  audit                    have an AI read every note again: where things stand, and the method (--finished full or short)
  reread [page]            the text of every note, page by page, for an audit (--changed, --json)
  build                    recompute index/
  upgrade                  move this project to the version of the program: rules, GitHub check, index
  examine                  for an existing project: its words, and how to complete memoire.toml
  install <folder>         add the rules and the settings, without replacing anything (--layer, --language en|fr)

From a layer or the parent tree:

  which <sentence>         which project is it about? (--json)
  projects                 the catalogue (--theme, --state, --json)
  themes [name]            the shared themes, or the notes of a theme (--max, --json)
  search <words>           add --projects, or --theme <theme>
  read <project>:<note>    same for card and impact
  --project NAME <command> read a linked project without going there: search, list, check, examine…

Too heavy for one project? It can keep its own way and stay linked (guide in French):
https://github.com/parzival-data/memoire-ia/blob/main/docs/memoire-sur-mesure.md

The French names work too: memoire aide.";

/// Le nom anglais de chaque commande et de chaque option.
const COMMANDES_ANGLAISES: [(&str, &str); 19] = [
    ("search", "chercher"), ("which", "ou"), ("projects", "projets"), ("card", "fiche"), ("read", "lire"), ("list", "liste"), ("overview", "vue"), ("new", "nouveau"),
    ("stale", "a-revoir"), ("done", "fin"), ("reviewed", "revu"), ("approve", "valider"), ("check", "verifier"), ("build", "construire"),
    ("examine", "examiner"), ("upgrade", "mettre-a-jour"), ("install", "installer"), ("help", "aide"), ("reread", "relire"),
];
const OPTIONS_ANGLAISES: [(&str, &str); 24] = [
    ("root", "racine"), ("project", "projet"), ("all", "tout"), ("projects", "projets"), ("status", "statut"), ("field", "champ"), ("summary", "resume"),
    ("folder", "dossier"), ("by", "par"), ("since", "depuis"), ("layer", "couche"), ("language", "langue"), ("state", "etat"),
    ("topics", "sujets"), ("text", "texte"), ("depends-on", "depend_de"), ("depend-de", "depend_de"), ("replaces", "remplace"), ("evidence", "preuves"), ("decided-by", "decide_par"), ("origin", "origine"), ("decide-par", "decide_par"),
    ("changed", "changees"), ("finished", "fait"),
];

fn en_francais<'a>(noms: &[(&str, &'a str)], nom: &'a str) -> &'a str {
    noms.iter().find(|x| x.0 == nom).map_or(nom, |x| x.1)
}

/// Commande, options à valeur, options simples, mots attendus au moins.
const COMMANDES: [(&str, &[&str], &[&str], usize); 23] = [
    ("chercher", &["max", "type", "theme"], &["tout", "projets", "json"], 1),
    ("ou", &[], &["json"], 1),
    ("themes", &["max"], &["json"], 0),
    ("projets", &["theme"], &["etat", "json"], 0),
    ("fiche", &[], &["json"], 1),
    ("lire", &[], &["tout"], 1),
    ("impact", &[], &["json"], 1),
    ("liste", &["type", "statut", "champ", "max"], &["json"], 0),
    ("vue", &["max"], &["json"], 0),
    ("code", &[], &["json"], 0),
    ("usage", &[], &["json"], 0),
    ("nouveau", &["resume", "dossier", "sujets", "texte", "depend_de", "remplace", "preuves", "decide_par", "origine"], &[], 2),
    ("a-revoir", &["max"], &["json"], 0),
    ("fin", &[], &[], 0),
    ("revu", &[], &[], 1),
    ("valider", &["par"], &[], 1),
    ("verifier", &["depuis", "max"], &["json"], 0),
    ("audit", &["fait"], &[], 0),
    ("relire", &[], &["changees", "json"], 0),
    ("construire", &[], &[], 0),
    ("mettre-a-jour", &[], &[], 0),
    ("examiner", &[], &[], 0),
    ("installer", &["langue"], &["couche"], 1),
];

#[derive(Default)]
struct Demande {
    racine: PathBuf,
    projet: String,
    mots: Vec<String>,
    options: BTreeMap<String, String>,
}

impl Demande {
    fn option(&self, nom: &str) -> &str {
        self.options.get(nom).map_or("", String::as_str)
    }
    fn a(&self, nom: &str) -> bool {
        self.options.contains_key(nom)
    }
    fn max(&self, defaut: usize) -> usize {
        self.option("max").parse().ok().filter(|n| *n > 0).unwrap_or(defaut)
    }
}

fn main() -> ExitCode {
    let mut sortie = String::new();
    let resultat = lire_demande().and_then(|(commande, d)| {
        let r = executer(&commande, &d, &mut sortie);
        usage::noter(&commande, &d, &sortie, r.is_ok());
        r
    });
    // Un lecteur qui ferme le tube tôt (head) n'est pas une erreur.
    let _ = std::io::stdout().write_all(sortie.as_bytes());
    match resultat {
        Ok(code) => ExitCode::from(code),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}

fn lire_demande() -> Resultat<(String, Demande)> {
    let mut d = Demande::default();
    let mut commande: Option<(&str, &[&str], &[&str], usize)> = None;
    let mut racine = None;
    let mut arguments = std::env::args().skip(1);
    let mut libre = false; // après « -- », tout est du texte
    while let Some(a) = arguments.next() {
        if libre || !a.starts_with("--") {
            match commande {
                Some(_) => d.mots.push(a),
                None if a == "version" => return Ok((a, d)),
                None => {
                    // Sans projet pour choisir la langue, le mot employé la dit.
                    let nom = en_francais(&COMMANDES_ANGLAISES, &a);
                    langue::choisir(nom != a);
                    if nom == "aide" {
                        return Ok((nom.into(), d));
                    }
                    let trouvee = COMMANDES.iter().find(|c| c.0 == nom);
                    commande = Some(*trouvee.ok_or(f!("Commande « {a} » inconnue. Essaie : memoire aide", "Unknown command “{a}”. Try: memoire help"))?);
                }
            }
            continue;
        }
        let (nom, valeur) = a[2..].split_once('=').map_or((&a[2..], None), |(n, v)| (n, Some(v.to_string())));
        let nom = en_francais(&OPTIONS_ANGLAISES, nom);
        let mut valeur_de = || valeur.clone().or_else(|| arguments.next()).ok_or(f!("--{nom} attend une valeur", "--{nom} needs a value"));
        match commande {
            _ if nom.is_empty() => libre = true,
            None if nom == "racine" => racine = Some(PathBuf::from(valeur_de()?)),
            None if nom == "projet" => d.projet = valeur_de()?,
            None if nom == "version" => return Ok((nom.into(), d)),
            None if nom == "help" => {
                langue::choisir(true);
                return Ok(("aide".into(), d));
            }
            Some(c) if nom == "help" || nom == "aide" => {
                if let Ok(r) = racine.clone().map_or_else(|| trouver_racine(&std::env::current_dir().unwrap_or_default()), Ok) && let Some(anglais) = Config::langue(&r) {
                    langue::choisir(anglais);
                }
                d.mots = vec![c.0.into()];
                return Ok(("aide".into(), d));
            }
            Some(c) if c.1.contains(&nom) => {
                d.options.insert(nom.into(), valeur_de()?);
            }
            Some(c) if c.2.contains(&nom) => {
                d.options.insert(nom.into(), String::new());
            }
            _ => return Err(f!("Option --{nom} inconnue ici. Essaie : memoire aide", "Option --{nom} unknown here. Try: memoire help")),
        }
    }
    let Some(c) = commande else {
        return Ok(("aide".into(), d));
    };
    if d.a("max") && !d.option("max").parse::<usize>().is_ok_and(|n| n > 0) {
        return Err(f!("--max attend un nombre, pas « {} »", "--max needs a number, not “{}”", d.option("max")));
    }
    if d.mots.len() < c.3 {
        return Err(f!("« {} » attend plus de mots. Essaie : memoire aide", "“{}” needs more words. Try: memoire help", c.0));
    }
    if c.0 == "installer" {
        if let Some(anglais) = langue::lire(d.option("langue"))?.or(Config::langue(Path::new(&d.mots[0]))) {
            langue::choisir(anglais);
        }
        return Ok((c.0.into(), d));
    }
    let mot_anglais = langue::anglais();
    d.racine = match racine {
        Some(r) => r,
        // Le contrôle automatique se tait là où il n'y a pas de mémoire.
        None if c.0 == "fin" => trouver_racine(&std::env::current_dir().map_err(|e| e.to_string())?).unwrap_or_default(),
        None => trouver_racine(&std::env::current_dir().map_err(|e| e.to_string())?)?,
    };
    langue::choisir(Config::langue(&d.racine).unwrap_or(false));
    if c.0 == "valider" && mot_anglais && !langue::anglais() {
        // Les réglages d'un projet en français ne font demander l'accord de l'humain que pour « memoire valider ».
        return Err("« approve » s'emploie dans un projet en anglais. Ici, l'humain valide avec « memoire valider ». Rien n'a été fait".into());
    }
    Ok((c.0.into(), d))
}

/// La ligne d'aide d'une seule commande.
fn aide_de(commande: &str) -> String {
    let nom = if langue::anglais() { COMMANDES_ANGLAISES.iter().find(|x| x.1 == commande).map_or(commande, |x| x.0) } else { commande };
    let siennes: Vec<&str> = t!(AIDE, AIDE_EN).lines().filter(|l| l.split_whitespace().next() == Some(nom)).map(str::trim).collect();
    let types = if commande == "nouveau" { t!("Types : decision, regle, question, methode, note, et ceux de memoire.toml.\n", "Types: decision, rule, question, method, note, and those of memoire.toml.\n") } else { "" };
    f!("memoire {}\n{types}Toutes les commandes : memoire aide\n", "memoire {}\n{types}All commands: memoire help\n", siennes.join("\nmemoire "))
}

fn executer(commande: &str, d: &Demande, s: &mut String) -> Resultat<u8> {
    match commande {
        "aide" if !d.mots.is_empty() => *s = aide_de(&d.mots[0]),
        "aide" => *s = format!("{}\n", t!(AIDE, AIDE_EN)),
        "version" => *s = format!("{}\n", env!("CARGO_PKG_VERSION")),
        _ if !d.projet.is_empty() && ["nouveau", "revu", "valider", "construire", "mettre-a-jour", "fin", "installer", "usage", "audit"].contains(&commande) => {
            return Err(refus(commande, &d.projet));
        }
        "fin" if !d.mots.is_empty() => return Err(t!("« fin » contrôle tout le projet où elle est lancée, pas une note. Rien n'a été fait", "“done” checks the whole project where it is run, not one note. Nothing was done").into()),
        "fin" => fin(d, s)?,
        "installer" => *s = installation::installer(Path::new(&d.mots[0]), d.a("couche"))?,
        _ => {
            let depart = Memoire::ouvrir(&d.racine)?;
            let (projet, note) = vise_ailleurs(&depart, commande, d)?;
            let ailleurs = Demande { mots: note.into_iter().chain(d.mots.iter().skip(1).cloned()).collect(), options: d.options.clone(), ..Demande::default() };
            let (mem, d) = match projet {
                Some(p) => (p.local()?.ok_or_else(|| f!("{} : pas de copie locale", "{}: no local copy", p.nom))?, if ailleurs.mots.is_empty() { d } else { &ailleurs }),
                None => (&depart, d),
            };
            if let Some(p) = projet.filter(|_| !d.a("json")) {
                let acces = if mem.config.dehors && mem.config.acces.is_empty() { prive().into() } else { mem.config.acces.join(", ") };
                *s = format!("[{}] {}{}\n", p.nom, p.ou(), if acces.is_empty() { acces } else { format!(" · {acces}") });
            }
            match commande {
                "chercher" => chercher(mem, projet.map(|p| (&depart, p.nom.as_str())), d, s)?,
                "ou" => ou(mem, d, s)?,
                "themes" => themes(mem, d, s)?,
                "projets" => projets(mem, d, s)?,
                "fiche" => fiche(mem, d, s)?,
                "lire" => lire(mem, d, s)?,
                "impact" => impact(mem, d, s)?,
                "liste" => liste(mem, d, s)?,
                "vue" => vue::vue(mem, d, s)?,
                "code" => carte::code(mem, d, s)?,
                "usage" => usage::usage(mem, d, s)?,
                "nouveau" => nouveau(mem, d, s)?,
                "a-revoir" => a_revoir(mem, d, s)?,
                "revu" => revu(mem, d, s)?,
                "valider" => valider(mem, d, s)?,
                "audit" => audit::audit(mem, d, s)?,
                "relire" => audit::relire(mem, d, s)?,
                "examiner" => *s += &examiner::examiner(mem),
                "verifier" => return verifier(mem, d, s),
                "mettre-a-jour" => {
                    for ligne in installation::mettre_a_jour(&mem.racine)? {
                        *s += &format!("{ligne}\n");
                    }
                    let (total, changees) = index::construire(&Memoire::ouvrir(&mem.racine)?)?;
                    *s += &f!("Index : {total} pages, {changees} mises à jour\nEnsuite : lance « memoire verifier », puis enregistre ces changements dans Git.\n", "Index: {total} pages, {changees} updated\nNext: run “memoire check”, then commit these changes.\n");
                }
                _ => {
                    let (total, changees) = index::construire(mem)?;
                    *s = f!("Index : {total} pages, {changees} mises à jour\n", "Index: {total} pages, {changees} updated\n");
                }
            }
        }
    }
    Ok(0)
}

fn refus(commande: &str, projet: &str) -> String {
    let commande = COMMANDES_ANGLAISES.iter().find(|x| langue::anglais() && x.1 == commande).map_or(commande, |x| x.0);
    f!("« {commande} » peut écrire, et {projet} se lit seulement depuis ici. Rien n'a été fait. Avec l'accord de l'humain, lance-la dans le dossier de ce projet, s'il a un memoire.toml", "“{commande}” can write, and {projet} is read-only from here. Nothing was done. With the human's agreement, run it in the folder of that project, if it has a memoire.toml")
}

/// Le projet relié que vise la demande, par `--projet` ou par `projet:note`, et le nom de la note chez lui.
fn vise_ailleurs<'a>(mem: &'a Memoire, commande: &str, d: &Demande) -> Resultat<(Option<&'a Projet>, Option<String>)> {
    let trouver = |nom: &str| Ok::<_, String>(mem.projets()?.iter().find(|p| p.nom == nom));
    if !d.projet.is_empty() {
        let p = trouver(&d.projet)?.ok_or_else(|| {
            let connus: Vec<&str> = mem.projets().unwrap_or_default().iter().map(|p| p.nom.as_str()).collect();
            f!("Projet « {} » non relié ici.{} Projets : {}", "Project “{}” is not linked here.{} Projects: {}", d.projet, proche(&projets_voisins(mem, &d.projet)), connus.join(", "))
        })?;
        return Ok((Some(p), d.mots.first().cloned()));
    }
    if ["lire", "fiche", "impact", "revu", "valider"].contains(&commande)
        && let Some((nom, note)) = d.mots[0].split_once(':')
        && let Some(p) = trouver(nom)?
    {
        if ["revu", "valider"].contains(&commande) {
            return Err(refus(commande, nom));
        }
        return Ok((Some(p), Some(note.into())));
    }
    if let Some((nom, _)) = d.mots.first().and_then(|m| m.split_once(':')).filter(|x| !x.0.contains(['/', '.', '#']))
        && let voisins @ [_, ..] = &projets_voisins(mem, nom)[..]
        && mem.resoudre(&d.mots[0], None).is_empty()
    {
        return Err(f!("Projet « {nom} » non relié ici.{}", "Project “{nom}” is not linked here.{}", proche(voisins)));
    }
    Ok((None, None))
}

fn proche(noms: &[String]) -> String {
    if noms.is_empty() { String::new() } else { f!(" Proche : {}.", " Close: {}.", noms.join(", ")) }
}

fn montrer(s: &mut String, d: &Demande, donnees: Value, texte: String) {
    *s += &if d.a("json") { donnees.to_string() } else { texte };
    s.push('\n');
}

fn ou_rien(date: Option<chrono::NaiveDate>, sinon: &str) -> String {
    date.map_or(sinon.into(), |x| x.to_string())
}

/// `depuis` : la couche d'où l'on cherche dans un seul de ses projets, et le nom de ce projet.
fn chercher(mem: &Memoire, depuis: Option<(&Memoire, &str)>, d: &Demande, s: &mut String) -> Resultat<()> {
    let demande = d.mots.join(" ");
    let limite = d.max(mem.config.budget("resultats"));
    let mut ici = mem.chercher(&demande, limite, d.a("tout"), d.option("type"))?;
    // « --max » demande le détail : la réponse courte ne vaut que par défaut.
    let bref = if d.a("max") { 0 } else { mem.config.budget("reponse") };
    let theme = d.option("theme");
    let relies = if d.a("projets") || !theme.is_empty() { projets_du_theme(mem, theme)? } else { vec![] };
    // Le nom d'un projet mal écrit ne se trouve dans aucune note.
    let nommes = match projets_entendus(mem, &demande) {
        p if p.is_empty() && ici.total == 0 => projets_voisins(mem, &demande),
        p => p,
    };
    let nommes: Vec<String> = nommes.into_iter().filter(|n| !sans_accents(&demande).contains(&sans_accents(n))).collect();
    let nommes = if nommes.is_empty() { vec![] } else { vec![f!("Un projet porte un nom proche : {}", "A project has a close name: {}", nommes.join(", "))] };
    if relies.is_empty() {
        type_connu(mem, d)?;
        ici.valeurs = valeur::valeurs(mem, &demande, 2);
        usage::recherche(ici.total, ici.faible);
        let mut lignes = nommes;
        let (vide, faible) = (ici.total == 0 && ici.entendues.is_empty(), ici.faible || ici.total == 0);
        let paquet = montrer_reponse(mem, &demande, ici, bref, &mut lignes)?;
        // Dans un seul projet choisi exprès, les autres n'aident que si lui ne répond pas.
        let ailleurs = match depuis {
            _ if d.a("json") => vec![],
            Some((couche, nom)) if faible => deja_ailleurs(couche, nom, d, &demande)?,
            Some(_) => vec![],
            None => deja_ailleurs(mem, "", d, &demande)?,
        };
        if vide && !ailleurs.is_empty() {
            // Un autre projet répond : « n'existe nulle part » serait faux, et ferait croire à un échec.
            lignes.retain(|l| [avec_tout(), autre_type(), dehors()].iter().any(|x| l.starts_with(x)));
            lignes.push(t!("Rien dans ce projet.", "Nothing in this project.").into());
        }
        lignes.extend(ailleurs);
        montrer(s, d, json!({ mem.config.nom.as_str(): paquet }), lignes.join("\n"));
        return Ok(());
    }
    chercher_partout(mem, relies, d, &demande, nommes, s)
}

/// Un seul classement pour les notes de tous les projets : les meilleures d'abord, d'où qu'elles viennent.
fn chercher_partout(mem: &Memoire, relies: Vec<&Projet>, d: &Demande, demande: &str, nommes: Vec<String>, s: &mut String) -> Resultat<()> {
    let limite = d.max(mem.config.budget("resultats").max(PARTOUT));
    let bref = if d.a("max") { 0 } else { mem.config.budget("reponse") };
    let large = avec_themes(mem, demande);
    let (mut illisibles, mut loin) = (vec![], vec![]);
    let mut comptees = vec![(mem.config.nom.as_str(), None, mem, demande, mem.compter_demande(demande, d.a("tout"), d.option("type"))?)];
    for p in relies {
        match p.local() {
            Ok(Some(autre)) => comptees.push((p.nom.as_str(), Some(p.nom.as_str()), autre, &large, autre.compter_demande(&large, d.a("tout"), d.option("type"))?)),
            Ok(None) => loin.push(p.nom.as_str()),
            Err(_) => illisibles.push(p.nom.as_str()),
        }
    }
    let mut frequences = Frequences::default();
    comptees.iter().for_each(|x| frequences.ajouter(&x.4));
    let reponses = comptees.into_iter().map(|(nom, projet, autre, demande, c)| Ok((nom, projet, autre, autre.classer(c, &frequences, demande, limite, d.option("type"))?)))
        .collect::<Resultat<Vec<_>>>()?;

    // Le même tri que dans un seul projet, puis la même coupe : la queue faible coûte sans servir.
    let cle = |x: &Trouvaille| (std::cmp::Reverse(x.rang), -x.score);
    let mut ordre: Vec<(usize, usize)> = reponses.iter().enumerate().flat_map(|(i, x)| (0..x.3.resultats.len()).map(move |j| (i, j))).collect();
    ordre.sort_by(|a, b| {
        let (x, y) = (cle(&reponses[a.0].3.resultats[a.1]), cle(&reponses[b.0].3.resultats[b.1]));
        x.0.cmp(&y.0).then(x.1.total_cmp(&y.1))
    });
    let meilleur = reponses.iter().flat_map(|x| &x.3.resultats).map(|x| x.score).fold(0.0, f64::max);
    ordre.retain(|(i, j)| { let x = &reponses[*i].3.resultats[*j]; x.rang > 0 || x.score >= 0.25 * meilleur });
    ordre.truncate(limite);

    // Un mot absent d'un projet mais présent dans un autre n'apprend rien.
    let absents: Vec<String> = reponses[0].3.absents.iter().map(|x| x.0.clone())
        .filter(|m| reponses.iter().all(|x| x.3.absents.iter().any(|a| a.0 == *m))).collect();
    let mut lignes = nommes;
    lignes.extend(absents.iter().map(|m| {
        let noms: BTreeSet<&str> = reponses.iter().flat_map(|x| &x.3.absents).filter(|x| x.0 == *m).flat_map(|x| x.1.iter().map(String::as_str)).collect();
        f!("« {m} » n'existe nulle part.{}", "“{m}” does not exist anywhere.{}", proche(&noms.into_iter().take(4).map(String::from).collect::<Vec<_>>()))
    }));
    let (mut remplacees, mut montrees, mut autour) = (vec![], vec![vec![]; reponses.len()], vec![]);
    for (nom, projet, autre, r) in &reponses {
        let mut siennes = vec![];
        remplacees.push(montrer_autour(autre, *projet, demande, r, &mut siennes)?);
        autour.extend(siennes.into_iter().filter(|l| l.contains(entendu()) || [avec_tout(), autre_type(), dehors()].iter().any(|x| l.starts_with(x))).map(|l| format!("[{nom}] {l}")));
    }
    // Le journal du projet qui répond le mieux, puis une ligne pour chacun des autres projets trouvés.
    let (mut vus, mut du_code): (Vec<usize>, Vec<String>) = (vec![], vec![]);
    for i in ordre.iter().map(|x| x.0) {
        if !vus.contains(&i) {
            let (_, projet, autre, r) = &reponses[i];
            let siennes = dire_journal(autre, &projet.map_or(String::new(), |p| format!("{p}:")), r, match vus.len() { 0 => usize::MAX, 1 | 2 => 1, _ => 0 });
            lignes.extend(siennes.into_iter().skip(lignes.iter().any(|l| l.starts_with("- ")) as usize));
            // Deux lignes en tout : dans un grand arbre, une par projet ferait lire du bruit.
            let max = 2_usize.saturating_sub(du_code.len().saturating_sub(1));
            du_code.extend(dire_valeurs(&valeur::valeurs(autre, demande, max), &projet.map_or(String::new(), |p| format!("{p}:"))).into_iter().skip(!du_code.is_empty() as usize));
            vus.push(i);
        }
    }
    lignes.extend(du_code);
    for (place, (i, j)) in ordre.iter().enumerate() {
        let (_, projet, autre, r) = &reponses[*i];
        let detail = if bref > 0 { Detail::Partout { extrait: place == 0 } } else { Detail::Partout { extrait: d.a("max") || place < 3 } };
        let (siennes, mut donnee) = montrer_resultat(autre, *projet, &r.resultats[*j], r, detail)?;
        if bref > 0 && place > 0 && tokens(&lignes.join("\n")) + tokens(&siennes.join("\n")) > bref {
            break;
        }
        lignes.extend(siennes);
        donnee["place"] = json!(place + 1);
        montrees[*i].push(donnee);
    }
    // Un projet dont aucune note n'est montrée garde une ligne pour sa meilleure note, si elle répond à l'essentiel.
    for ((_, projet, autre, r), siennes_montrees) in reponses.iter().zip(&mut montrees).filter(|x| x.1.is_empty() && !x.0.3.faible) {
        let Some(x) = r.resultats.first() else { continue };
        let (siennes, donnee) = montrer_resultat(autre, *projet, x, r, Detail::Partout { extrait: false })?;
        lignes.push(siennes.iter().map(|l| l.trim()).collect::<Vec<_>>().join(" · "));
        siennes_montrees.push(donnee);
    }
    let restes: Vec<(&str, usize)> = reponses.iter().zip(&montrees).map(|(x, m)| (x.0, x.3.total - m.len())).filter(|x| x.1 > 0).collect();
    if !restes.is_empty() {
        let l: Vec<String> = restes.iter().map(|(nom, k)| format!("{nom} {k}")).collect();
        lignes.push(f!("(autres notes : {}. Précise la demande, ou ajoute --max)", "(other notes: {}. Narrow the request, or add --max)", l.join(", ")));
    }
    lignes.extend(autour);
    let mut prives = vec![];
    for (nom, projet, autre, _) in reponses.iter().zip(&montrees).filter(|x| !x.1.is_empty()).map(|x| x.0) {
        if projet.is_some() && !autre.config.acces.is_empty() {
            lignes.push(f!("[{nom}] réservé à {}", "[{nom}] reserved for {}", autre.config.acces.join(", ")));
        } else if autre.config.dehors {
            prives.push(*nom);
        }
    }
    if !prives.is_empty() {
        lignes.push(format!("[{}] {}", prives.join(", "), prive()));
    }
    if let Some(l) = reponses.iter().filter(|x| x.3.total > 0).min_by_key(|x| x.3.manque.len()).and_then(|x| manque(&x.3)) {
        lignes.push(l);
    }
    if reponses.iter().all(|x| x.3.faible) {
        lignes.push([dire_faible(), reformuler()].concat());
    }
    usage::recherche(reponses.iter().map(|x| x.3.total).sum(), reponses.iter().all(|x| x.3.faible));
    let (muets, vides): (Vec<&str>, Vec<&str>) = reponses.iter().filter(|x| x.3.total == 0).map(|x| (x.0, x.1.is_some() && examiner::sans_note(x.2).is_some()))
        .fold((vec![], vec![]), |mut l, (nom, muet)| { if muet { l.0.push(nom) } else { l.1.push(nom) }; l });
    if !muets.is_empty() {
        lignes.push(f!("Sans note Markdown, hors README.md, donc presque rien n'est lu : {}", "Without a Markdown note, apart from README.md, so almost nothing is read: {}", muets.join(", ")));
    }
    if !vides.is_empty() {
        lignes.push(f!("Rien dans : {}", "Nothing in: {}", vides.join(", ")));
    }
    if !illisibles.is_empty() {
        lignes.push(f!("⚠ Non consultés, réglages illisibles : {}", "⚠ Not searched, unreadable settings: {}", illisibles.join(", ")));
    }
    if !loin.is_empty() {
        lignes.push(f!("Non consultés, sans copie locale : {}", "Not searched, no local copy: {}", loin.join(", ")));
    }
    let mut paquets: serde_json::Map<String, Value> = illisibles.iter().chain(&loin).map(|nom| (nom.to_string(), Value::Null)).collect();
    for (((nom, _, autre, r), remplacees), donnees) in reponses.into_iter().zip(remplacees).zip(montrees) {
        paquets.insert(nom.into(), paquet(autre, demande, r, remplacees, donnees));
    }
    montrer(s, d, Value::Object(paquets), lignes.join("\n"));
    Ok(())
}

/// Depuis une couche, le même sujet est peut-être déjà réglé dans un projet relié : on le dit sans attendre `--projets`.
/// La meilleure note de trois projets au plus, et seulement si elle réunit l'essentiel de la demande.
fn deja_ailleurs(mem: &Memoire, sauf: &str, d: &Demande, demande: &str) -> Resultat<Vec<String>> {
    if mem.projets()?.is_empty() {
        return Ok(vec![]);
    }
    let voulus = termes(demande);
    let large = avec_themes(mem, demande);
    let mut trouvees = vec![];
    for p in projets_du_theme(mem, "")?.into_iter().filter(|p| p.nom != sauf) {
        // Un projet illisible ou sans copie locale est annoncé par `--projets` et par `verifier`.
        let Ok(Some(autre)) = p.local() else { continue };
        let r = autre.chercher(&large, 1, false, d.option("type"))?;
        if let Some(x) = r.resultats.first().filter(|_| !r.faible) {
            let n = &autre.notes[x.note];
            let lecteurs = if !autre.config.acces.is_empty() {
                f!(" (réservé à {})", " (reserved for {})", autre.config.acces.join(", "))
            } else if autre.config.dehors {
                format!(" ({})", prive())
            } else {
                String::new()
            };
            let siens = termes(&format!("{} {}", n.titre, n.resume));
            let precise = voulus.iter().filter(|t| siens.contains(t)).count();
            trouvees.push((precise, format!("- {}:{}{lecteurs} : {}", p.nom, n.id, presentation(n, 100)), autre, n));
        }
    }
    if trouvees.is_empty() {
        return Ok(vec![]);
    }
    trouvees.sort_by_key(|x| std::cmp::Reverse(x.0));
    let titre = t!("Dans d'autres projets (tout voir : --projets) :", "In other projects (see all: --projects):").to_string();
    let mut lignes = vec![titre];
    for (_, ligne, autre, n) in trouvees.into_iter().take(3) {
        lignes.push(ligne);
        lignes.extend(autre.alertes(n, date_du_jour())?.into_iter().map(|m| format!("  ⚠ {m}")));
    }
    Ok(lignes)
}

fn prive() -> &'static str {
    t!("privé, lecteurs non déclarés", "private, readers not declared")
}
fn avec_tout() -> &'static str {
    t!("Ajoute --tout pour ", "Add --all for ")
}
fn autre_type() -> &'static str {
    t!("Retire --type pour ", "Remove --type for ")
}
fn entendu() -> &'static str {
    t!(" s'entend comme ", " sounds like ")
}
fn dehors() -> &'static str {
    t!("Lis ", "Read ")
}
fn dire_faible() -> &'static str {
    t!("Résultat faible. ", "Weak result. ")
}
fn sujets() -> &'static str {
    t!("Sujets de ce projet : ", "Topics of this project: ")
}
fn reformuler() -> &'static str {
    t!("Reformule avec 2 à 4 autres mots avant de conclure : synonyme, terme technique, mot anglais. Dans le doute, donne deux mots : « TVA ou taxes ».", "Rephrase with 2 to 4 other words before concluding: synonym, technical term, the language of the notes. If unsure, give two words: “VAT or taxes”.")
}

/// Combien de notes au plus, pour une recherche dans plusieurs projets.
const PARTOUT: usize = 10;

/// Ce qu'une note trouvée montre d'elle.
#[derive(Clone, Copy, PartialEq)]
enum Detail {
    Entier,
    /// La réponse courte d'un projet. Vrai pour la première note.
    Bref(bool),
    /// Parmi d'autres projets : l'adresse à donner à `lire` remplace le chemin du fichier.
    Partout { extrait: bool },
}

/// Les notes du journal plus récentes que la réponse, chacune avec le passage qui la touche. La première ligne les annonce.
fn dire_journal(mem: &Memoire, tete: &str, r: &Reponse, max: usize) -> Vec<String> {
    let l = &r.recentes.demande;
    let montres = l.len().min(max);
    let autres = r.recentes.autres + l.len() - montres;
    if montres == 0 {
        return if autres > 0 && max > 0 { vec![f!("Journal plus récent que la réponse : {autres} autres avec un mot demandé, --tout les montre", "Journal more recent than the answer: {autres} others with a requested word, --all shows them")] } else { vec![] };
    }
    let reste = if autres > 0 { f!(" ({autres} autres : --tout)", " ({autres} others: --all)") } else { String::new() };
    let annonce = f!("Journal plus récent que la réponse{reste}. S'il touche la question ou la raison d'une règle, lis-le et dis-le, même si la règle tient :", "Journal more recent than the answer{reste}. If it touches the question or the reason for a rule, read it and say so, even if the rule stands:");
    std::iter::once(annonce).chain(l[..montres].iter().map(|x| ligne_du_journal(mem, tete, x))).collect()
}

fn ligne_du_journal(mem: &Memoire, tete: &str, x: &Trouvaille) -> String {
    let n = &mem.notes[x.note];
    let dit = if x.extrait.is_empty() { presentation(n, 160) } else { x.extrait.clone() };
    f!("- {tete}{}:{} ({}) : {dit}", "- {tete}{}:{} ({}): {dit}", n.id, x.ligne, ou_rien(recent::date(n), t!("sans date", "no date")))
}

/// Les comptes rendus qui disent toucher une règle, à montrer juste à côté d'elle.
fn dire_touchee(mem: &Memoire, tete: &str, (siennes, autres): &(Vec<Trouvaille>, usize), max: usize) -> Vec<String> {
    if siennes.is_empty() {
        return vec![];
    }
    let autres = autres + siennes.len().saturating_sub(max);
    let reste = if autres > 0 { f!(" ({autres} autres dans « lire »)", " ({autres} others in “read”)") } else { String::new() };
    let annonce = f!("Un texte plus récent vise cette règle{reste}. Dis-le dans ta réponse, même si elle tient :", "A more recent text targets this rule{reste}. Say so in your answer, even if it stands:");
    std::iter::once(annonce).chain(siennes.iter().take(max).map(|x| ligne_du_journal(mem, tete, x))).collect()
}

/// Les mêmes, pour qui ouvre une décision ou une règle.
fn journal_sur(mem: &Memoire, n: &Note) -> Vec<String> {
    dire_touchee(mem, "", &recent::sur(mem, n), usize::MAX)
}

/// Les valeurs que le code donne sur le sujet : une note peut en porter une ancienne.
fn dire_valeurs(valeurs: &[valeur::Valeur], tete: &str) -> Vec<String> {
    if valeurs.is_empty() {
        return vec![];
    }
    let annonce = t!("Dans le code. Si une valeur contredit la note, dis-le en donnant les deux :", "In the code. If a value contradicts the note, say so and give both:");
    std::iter::once(annonce.to_string()).chain(valeurs.iter().map(|v| f!("- {tete}{}:{} : {}", "- {tete}{}:{}: {}", v.fichier, v.ligne, v.extrait))).collect()
}

/// Ce qu'il faut savoir avant de lire les résultats : mots absents ou écartés, noms entendus, notes remplacées. Rend ces dernières.
fn montrer_autour(mem: &Memoire, projet: Option<&str>, demande: &str, r: &Reponse, lignes: &mut Vec<String>) -> Resultat<Vec<Value>> {
    let tete = projet.map_or(String::new(), |p| format!("{p}:"));
    for (mot, proches) in r.absents.iter().filter(|(m, _)| !r.entendues.iter().any(|x| x.0.split(' ').any(|d| d == m))) {
        let suite = if proches.is_empty() { String::new() } else { f!(" Proche : {}", " Close: {}", proches.join(", ")) };
        lignes.push(f!("« {mot} » n'existe nulle part.{suite}", "“{mot}” does not exist anywhere.{suite}"));
    }
    if !r.ecartes.is_empty() {
        let reste = if r.ou_ecartes.len() > 3 { f!(" et {} autres", " and {} others", r.ou_ecartes.len() - 3) } else { String::new() };
        let ou = r.ou_ecartes.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
        lignes.push(f!("{}{} : seulement dans le journal ou une note remplacée ({ou}{reste})", "{}{}: only in the journal or a replaced note ({ou}{reste})", avec_tout(), r.ecartes.join(", ")));
    }
    for (mot, fichier) in &r.dehors {
        lignes.push(f!("{}{fichier} pour {mot} : absent des notes", "{}{fichier} for {mot}: absent from the notes", dehors()));
    }
    if let Some((fichier, mots)) = &r.mieux {
        lignes.push(f!("{}{fichier} : il réunit {}, mieux que les notes", "{}{fichier}: it has {}, better than the notes", dehors(), mots.join(", ")));
    }
    if !r.autre_type.is_empty() {
        lignes.push(f!("{}{} : seulement dans des notes d'un autre type", "{}{}: only in notes of another type", autre_type(), r.autre_type.join(", ")));
    }
    for (dit, i) in &r.entendues {
        let n = &mem.notes[*i];
        let statut = if ["", "valide", "actif"].contains(&n.statut()) { String::new() } else { format!(" [{}]", n.mot_statut()) };
        lignes.push(f!("« {dit} »{}{tete}{}{statut} : {}", "“{dit}”{}{tete}{}{statut}: {}", entendu(), n.id, presentation(n, 100)));
    }
    if projet.is_none() {
        lignes.extend(dire_journal(mem, "", r, usize::MAX));
        lignes.extend(dire_valeurs(&r.valeurs, ""));
    }
    let mut remplacees = vec![];
    for n in r.remplacees.iter().map(|i| &mem.notes[*i]) {
        let alerte = mem.alertes(n, date_du_jour())?.join(" ; ");
        // Quelques mots du titre, et la remplaçante déjà en tête : rien à ajouter.
        let demandee = termes(&n.titre).iter().all(|t| termes(demande).contains(t));
        if !demandee && r.resultats.first().is_some_and(|x| alerte.split([' ', ',']).any(|m| m == mem.notes[x.note].id)) {
            continue;
        }
        lignes.push(f!("{}« {} » ({}) : {alerte}", "{}“{}” ({}): {alerte}", avec_tout(), court(&n.titre, 80), n.id));
        remplacees.push(json!({"id": n.id, "alerte": alerte}));
    }
    Ok(remplacees)
}

fn montrer_resultat(mem: &Memoire, projet: Option<&str>, x: &Trouvaille, r: &Reponse, detail: Detail) -> Resultat<(Vec<String>, Value)> {
    let n = &mem.notes[x.note];
    // Hors de son projet, un mot ne suffit pas : on ajoute son sens commun.
    let etiquette = if projet.is_some() { mem.config.etiquette_commune(n) } else { n.etiquette() };
    let alertes = mem.alertes(n, date_du_jour())?;
    let e = if etiquette.is_empty() { String::new() } else { format!(" [{etiquette}]") };
    let section = if x.section.is_empty() { String::new() } else { format!(" § {}", x.section) };
    let adresse = if let Detail::Partout { .. } = detail {
        // Un nom que deux notes portent ne s'ouvre pas : le chemin, lui, n'en désigne qu'une.
        let nom = if mem.une(&n.id).is_ok() { n.id.as_str() } else { n.fichier() };
        format!("{}{nom}:{}{e}", projet.map_or(String::new(), |p| format!("{p}:")), x.ligne)
    } else {
        format!("{}{e} {}:{}", n.id, n.fichier(), x.ligne)
    };
    let court = matches!(detail, Detail::Bref(false) | Detail::Partout { extrait: false });
    let mut lignes = vec![format!("{adresse}{section} (~{} tk)\n  {}", n.taille, presentation(n, if court { 80 } else { 120 }))];
    lignes.extend(alertes.iter().map(|m| format!("  ⚠ {m}")));
    if !court && !x.extrait.is_empty() && !n.resume.contains(&x.extrait.chars().take(60).collect::<String>()) {
        lignes.push(format!("  > {}", x.extrait));
    }
    if detail == Detail::Entier && !x.aussi.is_empty() {
        lignes.push(f!("  aussi ligne {}", "  also line {}", x.aussi.iter().map(|l| l.to_string()).collect::<Vec<_>>().join(", ")));
    }
    let (rien, max) = ((vec![], 0), if court { 1 } else { usize::MAX });
    let siennes = r.recentes.par_note.get(&x.note).unwrap_or(&rien);
    let tete = projet.map_or(String::new(), |p| format!("{p}:"));
    lignes.extend(dire_touchee(mem, &tete, siennes, max).into_iter().map(|l| format!("  {l}")));
    let recentes: Vec<Value> = siennes.0.iter().take(max).map(|y| json!({"id": mem.notes[y.note].id, "ligne": y.ligne, "extrait": y.extrait})).collect();
    let donnee = json!({"id": n.id, "titre": n.titre, "etiquette": etiquette, "chemin": n.fichier(), "ligne": x.ligne, "plus_recentes": recentes,
        "section": x.section, "resume": n.resume, "extrait": x.extrait, "tokens": n.taille, "alertes": alertes, "aussi": x.aussi});
    Ok((lignes, donnee))
}

fn montrer_reponse(mem: &Memoire, demande: &str, r: Reponse, bref: usize, lignes: &mut Vec<String>) -> Resultat<Value> {
    let remplacees = montrer_autour(mem, None, demande, &r, lignes)?;
    let (mut montres, mut donnees) = (0, vec![]);
    for x in &r.resultats {
        let avant = lignes.len();
        let (siennes, donnee) = montrer_resultat(mem, None, x, &r, if bref > 0 { Detail::Bref(montres == 0) } else { Detail::Entier })?;
        lignes.extend(siennes);
        // Le premier résultat se montre toujours. Un résultat entier ou rien : une alerte ne se perd pas.
        if bref > 0 && montres > 0 && tokens(&lignes.join("\n")) > bref {
            lignes.truncate(avant);
            break;
        }
        montres += 1;
        donnees.push(donnee);
    }
    if r.total > montres {
        lignes.push(if bref > 0 { f!("({} autres : --max 6)", "({} autres: --max 6)", r.total - montres) } else { f!("({} autres : précise la demande ou ajoute --max)", "({} others: narrow the request or add --max)", r.total - montres) });
    }
    if let Some(l) = manque(&r) {
        lignes.push(l);
    }
    if r.total == 0 && !r.entendues.is_empty() {
        // Le bon nom est proposé : pas de quoi reformuler.
    } else if r.total == 0 {
        lignes.push(f!("Rien trouvé. {}", "Nothing found. {}", reformuler()));
    } else if r.faible {
        lignes.push(if bref > 0 { t!("Résultat faible : reformule avec d'autres mots avant de conclure.", "Weak result: rephrase with other words before concluding.").into() } else { [dire_faible(), reformuler()].concat() });
    }
    if !r.sujets.is_empty() && bref == 0 {
        lignes.push(format!("{}{}", sujets(), r.sujets.join(", ")));
    }
    Ok(paquet(mem, demande, r, remplacees, donnees))
}

/// Dit si la recherche suffit, ou quels mots ne sont pas dans la note la plus complète, sauf s'il est déjà dit qu'ils ne sont dans aucune.
fn manque(r: &Reponse) -> Option<String> {
    let dits = |m: &String| r.absents.iter().any(|x| x.0 == *m) || r.ecartes.contains(m) || r.autre_type.contains(m) || r.dehors.iter().any(|x| x.0 == *m);
    // La même recherche avec grep ne dirait rien de plus. D'autres mots, si : ne pas le taire.
    if r.total > 0 && !r.faible && r.manque.is_empty() && r.absents.is_empty() && r.mieux.is_none() && r.recentes.vide() && r.valeurs.is_empty() {
        return Some(t!("Une note réunit tous les mots demandés. Une autre peut le dire autrement : reformule si l'enjeu est important.", "One note has all the requested words. Another may say it differently: rephrase if the stakes are high.").into());
    }
    let mots: Vec<&str> = r.manque.iter().filter(|m| !dits(m)).map(String::as_str).collect();
    (!mots.is_empty() && !r.faible).then(|| f!("Aucune note ne réunit tous les mots. Il manque à la plus complète : {}", "No note gathers all the words. The most complete one lacks: {}", mots.join(", ")))
}

fn paquet(mem: &Memoire, demande: &str, r: Reponse, remplacees: Vec<Value>, donnees: Vec<Value>) -> Value {
    let entendues: Vec<Value> = r.entendues.iter().map(|(dit, i)| json!({"dit": dit, "id": mem.notes[*i].id})).collect();
    let absents: serde_json::Map<String, Value> = r.absents.into_iter().map(|(k, v)| (k, json!(v))).collect();
    json!({"demande": demande, "total": r.total, "absents": absents, "entendues": entendues, "ecartes": r.ecartes, "dehors": r.dehors.iter().map(|(m, f)| json!({"mot": m, "fichier": f})).collect::<Vec<_>>(), "autre_type": r.autre_type, "remplacees": remplacees, "plus_recentes": r.recentes.toutes().map(|x| &mem.notes[x.note].id).collect::<BTreeSet<_>>(), "autres_recentes": r.recentes.autres, "code": r.valeurs.iter().map(|v| json!({"fichier": v.fichier, "ligne": v.ligne, "extrait": v.extrait})).collect::<Vec<_>>(), "resultats": donnees, "faible": r.faible, "sujets": r.sujets, "manque": r.manque, "mieux": r.mieux.map(|(f, m)| json!({"fichier": f, "mots": m}))})
}

/// Le résumé, précédé du titre s'il n'a pas été écrit : une première phrase ne suffit pas à reconnaître la note.
fn presentation(n: &Note, taille: usize) -> String {
    let texte = match (n.resume_ecrit, n.resume.is_empty()) {
        (true, _) => n.resume.clone(),
        (_, true) => n.titre.clone(),
        _ => f!("{} : {}", "{}: {}", n.titre, n.resume),
    };
    court(&texte, taille)
}

fn type_connu(mem: &Memoire, d: &Demande) -> Resultat<()> {
    let genre = d.option("type");
    if genre.is_empty() || mem.config.genre(genre).is_some() || mem.notes.iter().any(|n| mem.config.est_du_type(n, genre)) {
        return Ok(());
    }
    Err(f!("Type inconnu. Types possibles : {}", "Unknown type. Possible types: {}", mem.config.types.iter().map(|t| t.nom.as_str()).collect::<Vec<_>>().join(", ")))
}

/// Le sas : de quel projet parle cette phrase ?
fn ou(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    let (trouves, par_contenu) = aiguiller(mem, &d.mots.join(" "))?;
    let mut l: Vec<String> = trouves.iter().map(|(_, p)| {
        // Entre plusieurs, le rôle de chacun aide à choisir.
        let role = if trouves.len() > 1 && !p.resume.is_empty() { format!("\n  {}", court(&p.resume, 100)) } else { String::new() };
        format!("{}{} → {}{role}", p.nom, dans(p), if p.chemin.is_some() { p.ou() } else { p.depot.clone() })
    }).collect();
    let sur = !par_contenu && !trouves.is_empty();
    let mut entendus = if sur { projets_entendus(mem, &d.mots.join(" ")) } else { projets_voisins(mem, &d.mots.join(" ")) };
    entendus.retain(|n| !trouves.iter().any(|x| x.1.nom == *n));
    if l.is_empty() {
        l.push(f!("Aucun projet reconnu.{} Liste : projets", "No project recognised.{} List: projects", proche(&entendus)));
    } else if par_contenu {
        l.insert(0, t!("Trouvé dans le contenu, pas dans le catalogue :", "Found in the content, not in the catalogue:").into());
    }
    if !trouves.is_empty() && !entendus.is_empty() {
        l.push(f!("Peut-être un nom mal écrit.{}", "Maybe a misspelt name.{}", proche(&entendus)));
    }
    if trouves.len() > 1 {
        l.push(t!("Plusieurs projets possibles : prends-les tous si la demande est globale, sinon demande lequel.", "Several possible projects: take them all if the request is global, otherwise ask which one.").into());
    }
    let donnees: Vec<Value> =
        trouves.iter().map(|(score, p)| json!({"nom": p.nom, "score": score, "depot": p.depot, "chemin": p.ou()})).collect();
    montrer(s, d, json!(donnees), l.join("\n"));
    Ok(())
}

/// Les nœuds partagés par plusieurs projets, calculés à partir des notes.
fn themes(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    let projets = projets_du_theme(mem, "")?;
    let (noeuds, absents) = themes_communs(mem, false)?;
    let mut l = vec![];
    if !absents.is_empty() {
        l.push(f!("Sans copie lisible, donc non comptés : {}", "No readable copy, so not counted: {}", absents.join(", ")));
    }
    if !d.mots.is_empty() {
        let theme = trouver_theme(mem, &noeuds, &d.mots.join(" "))?;
        let definition = mem.config.section("themes").find(|t| *t.0 == theme).and_then(|t| t.1.get("definition")).and_then(|x| x.as_str());
        l.push(definition.filter(|x| !x.is_empty()).map_or(theme.clone(), |x| f!("{theme} : {x}", "{theme}: {x}")));
        let mut donnees = serde_json::Map::new();
        for (projet, notes) in &noeuds[&theme] {
            let base = projets.iter().find(|p| p.nom == *projet).map(|p| p.ou()).unwrap_or_default();
            l.push(if notes.is_empty() { f!("{projet} : tout le projet", "{projet}: the whole project") } else { format!("{projet} ({})", notes.len()) });
            l.extend(notes.iter().take(d.max(5)).map(|n| f!("  {projet}:{} {base}/{} : {}", "  {projet}:{} {base}/{}: {}", n.id, n.chemin, court(&n.resume, 100))));
            let siennes: Vec<Value> = notes.iter().map(|n| json!({"id": n.id, "chemin": n.chemin, "resume": n.resume})).collect();
            donnees.insert(projet.clone(), json!(siennes));
        }
        montrer(s, d, json!({"theme": theme, "projets": donnees}), l.join("\n"));
        return Ok(());
    }
    let mut communs: Vec<(&String, Vec<&String>)> =
        noeuds.iter().filter(|x| x.1.len() > 1).map(|(t, ps)| (t, ps.keys().collect())).collect();
    communs.sort_by(|a, b| (b.1.len(), a.0).cmp(&(a.1.len(), b.0)));
    let total = communs.len();
    communs.truncate(d.max(40));
    l.extend(communs.iter().map(|(t, ps)| f!("{t} : {}", "{t}: {}", ps.iter().map(|p| p.as_str()).collect::<Vec<_>>().join(", "))));
    if total > communs.len() {
        l.push(f!("({} autres : ajoute --max)", "({} others: add --max)", total - communs.len()));
    }
    let doublons = presque_pareils(&noeuds.keys().cloned().collect::<Vec<_>>());
    if !doublons.is_empty() {
        let paires: Vec<String> = doublons.iter().take(8).map(|(a, b)| format!("{a} / {b}")).collect();
        l.push(f!("Peut-être le même thème, à fusionner avec « synonymes » : {}", "Maybe the same theme, to merge with “synonymes”: {}", paires.join("; ")));
    }
    if l.is_empty() {
        l.push(t!("Aucun thème commun pour l'instant.", "No shared theme for now.").into());
    }
    let montres: serde_json::Map<String, Value> = communs.into_iter().map(|(t, ps)| (t.clone(), json!(ps))).collect();
    montrer(s, d, json!({"communs": montres, "doublons": doublons}), l.join("\n"));
    Ok(())
}

/// Le catalogue, avec l'état de chaque projet présent sur la machine.
/// Les projets que relie cette couche, chacun suivi des siens.
fn ranger<'a>(projets: &[&'a Projet], couche: &str, sortie: &mut Vec<&'a Projet>) {
    for p in projets.iter().filter(|p| p.dans == couche) {
        sortie.push(p);
        ranger(projets, &p.nom, sortie);
    }
}

fn dans(p: &Projet) -> String {
    if p.dans.is_empty() { String::new() } else { f!(" (dans {})", " (in {})", p.dans) }
}

fn projets(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    let projets = projets_du_theme(mem, d.option("theme"))?;
    let mut l = vec![f!("{} projet(s)", "{} project(s)", projets.len())];
    let mut donnees = vec![];
    // Les dépôts d'un même projet se lisent sous la couche qui les réunit.
    let mut ranges = vec![];
    for p in projets.iter().filter(|p| !projets.iter().any(|x| x.nom == p.dans)) {
        ranges.push(*p);
        ranger(&projets, &p.nom, &mut ranges);
    }
    for p in ranges {
        let racine = p.chemin.as_deref().filter(|c| c.is_dir());
        let chemin = racine.map(affiche).unwrap_or_default();
        let depot = if p.depot.is_empty() { String::new() } else { format!(" · {}", p.depot) };
        l.push(format!("{}{} [{}] {}\n  {}{depot}", p.nom, dans(p), p.themes.join(", "), court(&p.resume, 140),
                       if chemin.is_empty() { t!("pas de copie locale", "no local copy") } else { &chemin }));
        let mut x = json!({"nom": p.nom, "resume": p.resume, "depot": p.depot, "themes": p.themes, "chemin": chemin, "dans": p.dans});
        if d.a("etat") && let Some(texte) = racine.and_then(|r| note::lire_texte(&r.join("ETAT.md")).ok()) {
            let lignes: Vec<&str> = texte.split('\n').collect();
            let etat: String = lignes[lire_entete(&lignes).1..].join("\n").trim().chars().take(1200).collect();
            if !etat.is_empty() {
                l.push(format!("  | {}", etat.replace('\n', "\n  | ")));
            }
            x["etat"] = json!(etat);
        }
        donnees.push(x);
    }
    montrer(s, d, json!(donnees), l.join("\n"));
    Ok(())
}

/// Un tableau placé avant la première section n'a pas de titre : sans cette ligne, le plan le cacherait.
fn tableaux_en_tete(n: &Note) -> Vec<String> {
    let lignes: Vec<&str> = n.texte.split('\n').collect();
    let fin = n.sections.iter().find(|s| s.niveau > 1).map_or(lignes.len(), |s| s.ligne - 1);
    let est = |i: usize| lignes.get(i).is_some_and(|l| l.trim_start().starts_with('|'));
    (n.corps..fin).filter(|i| est(*i) && (*i == 0 || !est(i - 1))).filter_map(|i| {
        let nombre = (i..fin).take_while(|k| est(*k)).count();
        (nombre > 2).then(|| f!("  {0}: tableau de {1} lignes, « lire {2}:{0} » le montre", "  {0}: table of {1} rows, “read {2}:{0}” shows it", i + 1, nombre - 2, n.id))
    }).collect()
}

fn plan(n: &Note) -> Vec<String> {
    plan_entre(n, 1, usize::MAX)
}

fn plan_entre(n: &Note, debut: usize, fin: usize) -> Vec<String> {
    let lignes: Vec<&str> = n.texte.split('\n').collect();
    n.sections.iter().filter(|x| x.ligne >= debut && x.ligne <= fin).take(40).map(|x| {
        let t = tokens(&lignes[x.ligne - 1..x.fin].join("\n"));
        format!("  {}: {}{} (~{t} tk)", x.ligne, "  ".repeat(x.niveau.saturating_sub(2)), x.titre)
    }).collect()
}

fn fiche(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    let n = mem.une(&d.mots[0])?;
    let (entrants, alertes) = (mem.entrants(n), mem.alertes(n, date_du_jour())?);
    let statut = match n.mot_statut() {
        mot if mot.is_empty() || mot == dire_sens(n.statut()) => mot,
        mot => format!("{mot} ({})", dire_sens(n.statut())),
    };
    let montres = mem.config.montres(n);
    let mut l = vec![
        format!("{} ({})", n.titre, n.id),
        f!("{} · {} · maj {} · {} · ~{} tk", "{} · {} · updated {} · {} · ~{} tk", n.genre(), if statut.is_empty() { t!("sans statut", "no status") } else { &statut },
                ou_rien(n.maj(), "?"), n.chemin, n.taille),
    ];
    l.extend(Some(court(&n.resume, 300)).filter(|r| !r.is_empty()));
    l.extend(alertes.iter().map(|m| format!("⚠ {m}")));
    l.extend(journal_sur(mem, n));
    l.extend(montres.iter().map(|(c, v)| f!("{c} : {v}", "{c}: {v}")));
    l.extend(n.relations.iter().map(|r| format!("{} → {}", r.nom, r.cibles.join(", "))));
    let mut groupes: Vec<(&str, Vec<String>)> = vec![];
    for (_, i, ligne, r) in entrants {
        let x = &mem.notes[*i];
        let e = x.etiquette();
        let texte = format!("{}{} ({}:{ligne})", x.id, if e.is_empty() { e } else { format!(" [{e}]") }, x.chemin);
        match groupes.iter_mut().find(|g| g.0 == r) {
            Some(g) => g.1.push(texte),
            None => groupes.push((r, vec![texte])),
        }
    }
    for (r, xs) in &groupes {
        let nom = if *r == "cite" { t!("cité par", "cited by").into() } else { format!("← {r}") };
        let reste = if xs.len() > 10 { f!(" et {} autres", " and {} others", xs.len() - 10) } else { String::new() };
        l.push(f!("{nom} : {}{reste}", "{nom}: {}{reste}", xs[..xs.len().min(10)].join(", ")));
    }
    // Citer une décision remplacée est souvent normal, dans un historique : `verifier` n'en parle pas, mais qui lit la note le voit.
    let mut vues = BTreeSet::new();
    let depassees: Vec<String> = n.liens.iter().filter(|x| !externe(&x.0) && !n.finie()).filter_map(|x| match mem.resoudre(&x.0, Some(n))[..] {
        [i] if mem.notes[i].statut() == "remplace" && !n.relations.iter().any(|r| r.cibles.contains(&x.0)) && vues.insert(i) => Some(&mem.notes[i]),
        _ => None,
    }).map(|c| Ok((c, mem.alertes(c, date_du_jour())?.join(" ; ")))).collect::<Resultat<Vec<_>>>()?.into_iter()
        // Celle qui en remplace une autre la cite forcément.
        .filter(|(_, alerte)| !alerte.split([' ', ',']).any(|mot| mot == n.id)).map(|(c, alerte)| format!("{} ({alerte})", c.id)).collect();
    if !depassees.is_empty() {
        l.push(f!("⚠ cite ce qui n'est plus en vigueur : {}", "⚠ cites what is no longer in force: {}", depassees.join(", ")));
    }
    let tableaux = tableaux_en_tete(n);
    if !n.sections.is_empty() || !tableaux.is_empty() {
        l.push(t!("plan :", "outline:").into());
        l.extend(tableaux);
        l.extend(plan(n));
    }
    let relations: serde_json::Map<String, Value> = n.relations.iter().map(|r| (r.nom.clone(), json!(r.cibles))).collect();
    let recus: Vec<Value> = entrants.iter().map(|(_, i, ligne, r)| {
        json!({"relation": r, "id": mem.notes[*i].id, "chemin": mem.notes[*i].chemin, "ligne": ligne})
    }).collect();
    let sections: Vec<Value> = n.sections.iter().map(|x| json!({"titre": x.titre, "ligne": x.ligne})).collect();
    let donnees = json!({"id": n.id, "titre": n.titre, "type": n.genre(), "statut": n.mot_statut(), "sens": n.statut(), "chemin": n.chemin,
        "champs": montres.into_iter().collect::<BTreeMap<_, _>>(),
        "maj": ou_rien(n.maj(), ""), "resume": n.resume, "relations": relations, "alertes": alertes,
        "entrants": recus, "plan": sections});
    montrer(s, d, donnees, l.join("\n"));
    Ok(())
}

fn lire(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    let (nom, mut voulue) = d.mots[0].split_once('#').unwrap_or((&d.mots[0], ""));
    // « note:611 », comme l'écrit la recherche : le paragraphe ou la ligne de tableau à cet endroit.
    if let Some((note, ligne)) = d.mots[0].rsplit_once(':')
        && let Ok(ligne) = ligne.parse::<usize>()
    {
        let mut n = mem.une(note)?;
        // La ligne d'une entrée de registre : c'est la décision qu'on lit, pas le fichier.
        let visee = mem.objets().iter().find(|o| !n.est_objet() && o.fichier() == n.chemin && n.objets.iter().any(|(id, a, b)| *id == o.id && *a == o.ligne && (*a..=*b).contains(&ligne))).unwrap_or(n);
        for m in mem.alertes(n, date_du_jour())? {
            *s += &format!("⚠ {m}\n");
        }
        if let Some(i) = mem.numero(n.fichier()).filter(|_| n.est_objet()) {
            n = &mem.notes[i]; // les lignes se comptent dans le fichier
        }
        let texte = n.autour(ligne, mem.config.budget("note")).ok_or(f!("{} n'a pas de ligne {ligne}", "{} has no line {ligne}", n.chemin))?;
        *s += &format!("{}:{ligne}\n{texte}\n", n.chemin);
        for l in n.renvois(ligne).iter().filter(|l| !texte.contains(**l)).take(3) {
            *s += &format!("{}\n", court(l, 200));
        }
        for l in journal_sur(mem, visee) {
            *s += &format!("{l}\n");
        }
        return Ok(());
    }
    let mut n = mem.une(nom)?;
    if let Some(o) = mem.une(&d.mots[0]).ok().filter(|x| x.est_objet()) {
        (n, voulue) = (o, "");
    }
    for m in mem.alertes(n, date_du_jour())? {
        *s += &format!("⚠ {m}\n");
    }
    let homonymes = n.homonymes(voulue);
    if homonymes.len() > 1 {
        let l: Vec<String> = homonymes.iter().map(|x| format!("  {0}:{1}  {0}#{2}", n.id, x.ligne, n.adresse(x))).collect();
        return Err(f!("« {voulue} » désigne {} sections de {}. Précise laquelle :\n{}", "“{voulue}” names {} sections of {}. Say which one:\n{}", homonymes.len(), n.id, l.join("\n")));
    }
    if !voulue.is_empty() {
        let Some(x) = n.passage(voulue) else {
            return Err(f!("Pas de section « {voulue} » dans {}. Plan :\n{}", "No section “{voulue}” in {}. Outline:\n{}", n.id, plan(n).join("\n")));
        };
        let texte = n.lignes(x.ligne, x.fin);
        if tokens(&texte) > mem.config.budget("note") && !d.a("tout") {
            *s += &f!("« {} » pèse ~{} tokens. Cherche un mot précis puis lis sa ligne avec « lire {}:<ligne> », ou tout avec --tout.\n", "“{}” weighs ~{} tokens. Search a precise word then read its line with “read {}:<line>”, or everything with --all.\n", x.titre, tokens(&texte), n.id);
            let dedans = plan_entre(n, x.ligne + 1, x.fin);
            if !dedans.is_empty() {
                *s += &format!("{}\n", dedans.join("\n"));
            }
        } else {
            *s += &format!("{}:{}\n{texte}\n", n.chemin, x.ligne);
        }
    } else if n.taille > mem.config.budget("note") && !n.sections.is_empty() && !d.a("tout") {
        *s += &f!("{0} pèse ~{1} tokens. Lis une section avec « lire {0}#titre », ou tout avec --tout.\n{2}\n", "{0} weighs ~{1} tokens. Read one section with “read {0}#title”, or everything with --all.\n{2}\n",
                       n.id, n.taille, plan(n).join("\n"));
    } else {
        *s += &format!("{}\n{}\n", n.chemin, n.texte);
    }
    // En dernier, à côté de la raison qui vient d'être lue.
    for l in journal_sur(mem, n) {
        *s += &format!("{l}\n");
    }
    Ok(())
}

/// Qui faut-il relire si cette note change ? Suit depend_de à l'envers.
fn impact(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    let (mut tout, mut donnees) = (vec![], vec![]);
    for demande in &d.mots {
        let (lignes, siennes) = impact_de(mem, demande)?;
        if d.mots.len() > 1 {
            tout.push(format!("== {demande}"));
        }
        tout.extend(lignes);
        donnees.extend(siennes);
    }
    montrer(s, d, json!(donnees), tout.join("\n"));
    Ok(())
}

fn impact_de(mem: &Memoire, demande: &str) -> Resultat<(Vec<String>, Vec<Value>)> {
    let fichier = demande.replace('\\', "/");
    let fichier = normaliser(fichier.strip_prefix(&format!("{}/", affiche(&mem.racine))).unwrap_or(&fichier));
    if let Some((f, nom)) = fonction::visee(&fichier) && mem.racine.join(f).is_file() {
        return carte::impact_fonction(mem, (f, nom));
    }
    let temoins = mem.temoins(&BTreeSet::from([fichier.clone()]));
    let (mut lignes, mut donnees) = (vec![], vec![]);
    let (mut vues, mut file) = (BTreeSet::new(), VecDeque::new());
    let est_note = !mem.resoudre(demande, None).is_empty();
    if !est_note && !mem.racine.join(&fichier).is_dir() && (!temoins.is_empty() || mem.racine.join(&fichier).is_file()) {
        for n in temoins {
            vues.insert(&n.chemin);
            file.push_back((n, 1));
            lignes.push(f!("{} ({}) cite {fichier}", "{} ({}) cites {fichier}", n.id, n.chemin));
            donnees.push(json!({"id": n.id, "chemin": n.chemin, "niveau": 1, "via": fichier}));
        }
        // Écrire son chemin dans le texte suffit pour être retrouvé, sans déclarer de preuve.
        for n in mem.actives().into_iter().filter(|n| citations(&n.texte, &fichier) > 0) {
            if vues.insert(&n.chemin) {
                lignes.push(f!("{} ({}) mentionne {fichier}", "{} ({}) mentions {fichier}", n.id, n.chemin));
                donnees.push(json!({"id": n.id, "chemin": n.chemin, "niveau": 1, "via": fichier}));
            }
        }
    } else {
        let depart = mem.une(demande)?;
        vues.insert(&depart.chemin);
        file.push_back((depart, 0));
    }
    while let Some((n, niveau)) = file.pop_front() {
        // Citer un objet, c'est viser une seule ligne : on le signale aussi.
        for (r, i, ..) in mem.entrants(n).iter().filter(|e| e.0 == "depend_de" || (niveau == 0 && n.est_objet())) {
            let x = &mem.notes[*i];
            if vues.insert(&x.chemin) {
                if r == "depend_de" {
                    file.push_back((x, niveau + 1));
                }
                let lien = if r == "depend_de" { "via" } else { "cite" };
                lignes.push(format!("{}{} ({}) {lien} {}", "  ".repeat(niveau), x.id, x.chemin, n.id));
                donnees.push(json!({"id": x.id, "chemin": x.chemin, "niveau": niveau + 1, "via": n.id}));
            }
        }
    }
    let total = lignes.len();
    lignes.truncate(30);
    if total > 30 {
        lignes.push(f!("({} autres, voir --json)", "({} others, see --json)", total - 30));
    }
    if total == 0 {
        lignes.push(if est_note {
            let n = mem.une(demande)?;
            let citee = mem.entrants(n).len();
            let suite = if citee > 0 { f!(" {citee} la cite(nt) : fiche {}", " {citee} cite it: card {}", n.id) } else { String::new() };
            f!("Aucune note ne dépend de {}.{suite}", "No note depends on {}.{suite}", n.id)
        } else { f!("Aucune note ne cite {fichier}.", "No note cites {fichier}.") });
    }
    if !est_note {
        carte::dire_impact(mem, &fichier, &mut lignes);
    }
    if est_note {
        let n = mem.une(demande)?;
        let passages = if propager::engage(mem, n) { propager::parlent_aussi(mem, n) } else { (vec![], 0) };
        if !passages.0.is_empty() {
            lignes.push(t!("Parlent du même sujet, à relire si le fond change :", "About the same topic, to read again if the substance changes:").into());
            lignes.extend(propager::dire(&passages));
        }
    }
    Ok((lignes, donnees))
}

fn liste(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    let (genre, statut) = (d.option("type"), d.option("statut"));
    type_connu(mem, d)?;
    if !statut.is_empty() && !STATUTS.contains(&statut) && !mem.notes.iter().any(|n| n.mot_statut() == statut) && mem.config.mots.statut(genre, statut).is_none() {
        return Err(f!("Statut inconnu. Statuts possibles : {}", "Unknown status. Possible statuses: {}", mem.config.mots.statuts_possibles(genre)));
    }
    let champ = d.option("champ");
    let voulu = champ.split_once('=').map(|(c, v)| (sans_accents(c.trim()), sans_accents(v.trim())));
    if d.a("champ") && voulu.is_none() {
        return Err(t!("Écris --champ nom=valeur, par exemple --champ qui=ana", "Write --field name=value, for example --field who=ana").into());
    }
    let mut notes: Vec<&Note> = mem.notes.iter().filter(|n| {
        voulu.as_ref().is_none_or(|(c, v)| {
            n.champs.0.iter().any(|(nom, x)| sans_accents(nom) == *c && x.liste().iter().any(|x| citations(&sans_accents(x), v) > 0))
        }) && mem.config.est_du_type(n, genre) && if statut.is_empty() { n.statut() != "remplace" } else { n.statut() == statut || n.mot_statut() == statut }
    }).collect();
    notes.sort_by(|a, b| (b.maj(), &b.chemin).cmp(&(a.maj(), &a.chemin)));
    let total = notes.len();
    notes.truncate(d.max(20));
    let mut lignes: Vec<String> = notes.iter().map(|n| {
        let e = n.etiquette();
        let montres: String = mem.config.montres(n).iter().map(|(c, v)| f!(" · {c} : {}", " · {c}: {}", court(v, 40))).collect();
        f!("{} [{}] {} : {}{montres}", "{} [{}] {}: {}{montres}", n.id, if e.is_empty() { n.genre() } else { e }, ou_rien(n.maj(), ""),
                presentation(n, 110))
    }).collect();
    if total > notes.len() {
        lignes.push(f!("({} autres : ajoute --max)", "({} others: add --max)", total - notes.len()));
    }
    if total == 0 {
        lignes.push(t!("Aucune note.", "No note.").into());
    } else if d.a("champ") {
        lignes.push(f!("{total} au total", "{total} in total"));
    }
    let donnees: Vec<Value> = notes.iter().map(|n| {
        json!({"id": n.id, "type": n.genre(), "statut": n.mot_statut(), "sens": n.statut(), "chemin": n.chemin, "resume": n.resume,
            "champs": mem.config.montres(n).into_iter().collect::<BTreeMap<_, _>>()})
    }).collect();
    montrer(s, d, json!(donnees), lignes.join("\n"));
    Ok(())
}

/// Un petit audit ciblé : les notes les plus risquées d'abord.
fn a_revoir(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    match d.mots.first().map(String::as_str) {
        None => {}
        Some("journal") => {
            revoir_les_rendus(mem, d, s);
            return Ok(());
        }
        Some(autre) => return Err(f!("« {autre} » ? Essaie « memoire a-revoir » ou « memoire a-revoir journal ».", "“{autre}”? Try “memoire stale” or “memoire stale journal”.")),
    }
    let jour = date_du_jour();
    let mut risques: BTreeMap<&str, (f64, String)> = BTreeMap::new();
    let mut suivantes = BTreeSet::new();
    for c in mem.verifier(Some(jour), None)?.into_iter().chain(pas_encore_commites(mem)) {
        let chemin = if mem.numero(&c.ou).is_some() { c.ou.as_str() } else { c.ou.rsplit_once(':').map_or(c.ou.as_str(), |x| x.0) };
        let prouve = ["à revérifier", "date ", "preuve", "s'appuie", "modifiée après", "chiffre", "to recheck", "expiry date", "evidence", "relies on", "modified after", "figure"].iter().any(|p| c.message.starts_with(p));
        // Relire cette note-ci ne servirait à rien tant que l'autre projet n'a pas relu la sienne.
        let prouve = prouve && !c.message.ends_with(pas_relue_ailleurs());
        if let Some(i) = mem.numero(chemin).filter(|_| prouve) {
            let n = &mem.notes[i];
            if en_attente_d_une_autre(&c.message) {
                suivantes.insert(&n.chemin);
                continue; // la relire avant celle dont elle dépend serait à refaire
            }
            let base = if c.message.starts_with("date ") && !c.message.starts_with("date de") { 5e5 } else { 1e6 };
            let poids = base + mem.entrants(n).len() as f64;
            if risques.get(n.chemin.as_str()).is_none_or(|x| x.0 <= poids) {
                risques.insert(&n.chemin, (poids, c.message));
            }
        }
    }
    for n in mem.actives() {
        let age = mem.trop_vieille(n, jour);
        if age > 0 && !risques.contains_key(n.chemin.as_str()) {
            let poids = age as f64 * (1 + mem.entrants(n).len()) as f64;
            risques.insert(&n.chemin, (poids, f!("vérifiée il y a {age} jours", "checked {age} days ago")));
        } else if n.vue().is_none() && mem.date_utile(n) && !risques.contains_key(n.chemin.as_str()) {
            risques.insert(&n.chemin, (90.0 * (1 + mem.entrants(n).len()) as f64, t!("sans date, donc d'âge inconnu", "no date, so of unknown age").into()));
        }
    }
    let risques_vus: BTreeSet<&str> = risques.keys().copied().collect();
    let mut tri: Vec<(&str, (f64, String))> = risques.into_iter().collect();
    tri.sort_by(|a, b| b.1.0.total_cmp(&a.1.0).then(a.0.cmp(b.0)));
    let total = tri.len();
    tri.truncate(d.max(5));
    let id = |c: &str| mem.notes[mem.numero(c).unwrap()].id.clone();
    let mut lignes: Vec<String> = tri.iter().map(|(c, x)| f!("{} ({c}) : {}", "{} ({c}): {}", id(c), x.1)).collect();
    if total > tri.len() {
        lignes.push(format!("({} autres)", total - tri.len()));
    }
    suivantes.retain(|c| !risques_vus.contains(c.as_str()));
    if !suivantes.is_empty() {
        lignes.push(f!("({} notes en dépendent et attendent cette relecture)", "({} notes depend on them and wait for this reading)", suivantes.len()));
    }
    // Une note sans date échappe aux contrôles d'âge : « rien à revoir » serait une fausse assurance.
    let actives: Vec<&Note> = mem.actives().into_iter().filter(|n| !n.finie()).collect();
    let sans_date = actives.iter().filter(|n| n.vue().is_none()).count();
    lignes.push(match (total, sans_date) {
        (0, 0) => t!("Rien à revoir.", "Nothing to review.").into(),
        (0, k) if k == actives.len() => t!("Aucune note n'a pu être jugée.", "No note could be assessed.").into(),
        (0, _) => t!("Rien à revoir parmi les notes datées.", "Nothing to review among the dated notes.").into(),
        _ => t!("Pour chacune : relis, corrige si besoin, sinon « revu <note> ».", "For each one: read it again, fix it if needed, otherwise “reviewed <note>”.").into(),
    });
    if sans_date > 0 {
        lignes.push(f!("⚠ {sans_date} note(s) sur {} sans date : leur âge n'est pas contrôlé. « revu <note> » en pose une après relecture.", "⚠ {sans_date} note(s) out of {} without a date: their age is not checked. “reviewed <note>” sets one after reading.", actives.len()));
    }
    let donnees: Vec<Value> = tri.iter().map(|(c, x)| json!({"id": id(c), "chemin": c, "raison": x.1})).collect();
    montrer(s, d, json!(donnees), lignes.join("\n"));
    Ok(())
}

fn nouveau(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    let voulu = d.mots[0].to_lowercase();
    // `new rule` et `nouveau regle` se comprennent dans les deux langues, quel que soit le mot du projet.
    let traduit = memoire::TYPES_ANGLAIS.iter().find_map(|x| if x.0 == voulu { Some(x.1) } else if x.1 == voulu { Some(x.0) } else { None });
    let Some(genre) = mem.config.genre(&d.mots[0]).or_else(|| mem.config.genre(traduit?)) else {
        let types: Vec<&str> = mem.config.types.iter().map(|t| t.nom.as_str()).collect();
        return Err(f!("Type inconnu. Types possibles : {}", "Unknown type. Possible types: {}", types.join(", ")));
    };
    let titre = espaces_simples(&d.mots[1..].join(" "));
    let mots: BTreeSet<String> = termes(&titre).into_iter().collect();
    let commun = |n: &Note| termes(&n.titre).into_iter().collect::<BTreeSet<_>>().intersection(&mots).count();
    let trouvees = mem.chercher(&titre, 3, false, "")?.resultats;
    let proches: Vec<&str> =
        trouvees.iter().map(|x| &mem.notes[x.note]).filter(|n| commun(n) >= 2).map(|n| n.chemin.as_str()).collect();
    let jour = date_du_jour();
    let nom = if genre.sens == "decision" { format!("{jour}-{}", slug(&titre)) } else { slug(&titre) };
    if let Some(i) = mem.resoudre(&nom, None).first() {
        return Err(f!("Une note « {nom} » existe déjà : {}", "A note “{nom}” already exists: {}", mem.notes[*i].chemin));
    }
    let mots_du_projet = &mem.config.mots;
    let depart = if genre.sens == "question" { "ouvert" } else if genre.humain { "propose" } else { "" };
    let statut = if depart.is_empty() { String::new() } else { format!("{}: {}\n", mots_du_projet.nom_ecrit("statut", |_| false), mots_du_projet.mot_statut(&genre.nom, depart)) };
    let resume = if d.option("resume").is_empty() { t!("À COMPLÉTER en une phrase", "TO COMPLETE in one sentence").into() } else { note::citer(d.option("resume")) };
    let dossier = if d.option("dossier").is_empty() { &genre.dossier } else { d.option("dossier") };
    let dossier = dossier.replace('\\', "/");
    let dossier = dossier.trim_matches('/');
    if Path::new(dossier).is_absolute() || dossier.contains(':') || dossier.split('/').any(|p| p == "..") {
        return Err(t!("Le dossier doit être dans le projet.", "The folder must be inside the project.").into());
    }
    let morceaux = |nom: &str| -> Vec<String> { d.option(nom).split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect() };
    let mut champs = String::new();
    let mut ajouter = |champ: &str, valeurs: Vec<String>| if !valeurs.is_empty() {
        champs += &format!("{}: [{}]\n", mots_du_projet.nom_ecrit(champ, |_| false), valeurs.join(", "));
    };
    ajouter("sujets", morceaux("sujets").iter().map(|x| note::citer(x)).collect());
    ajouter("preuves", preuves_ecrites(&mem.racine, d.option("preuves")).iter().map(|x| note::citer(x)).collect());
    for relation in ["depend_de", "remplace"] {
        let mut liens = vec![];
        for x in morceaux(relation) {
            let x = x.trim_matches(['[', ']']).to_string();
            // Un lien vers une note qui n'existe pas serait une erreur dès sa naissance.
            if !externe(&x) {
                mem.une(&x)?;
            }
            liens.push(format!("\"[[{x}]]\""));
        }
        ajouter(relation, liens);
    }
    if d.a("origine") {
        champs += &format!("{}: {}\n", mots_du_projet.nom_ecrit("origine", |_| false), note::citer(d.option("origine")));
    }
    if d.a("decide_par") {
        champs += &format!("decide_par: {}\n", note::citer(d.option("decide_par")));
    }
    let texte = d.option("texte").trim();
    let chemin = format!("{dossier}/{nom}.md");
    note::creer(&mem.racine.join(&chemin),
                &format!("---\ntype: {}\n{statut}{}: {resume}\n{champs}{}: {jour}\n---\n# {titre}\n\n{texte}{}", genre.nom, mots_du_projet.nom_ecrit("resume", |_| false), mots_du_projet.nom_ecrit("maj", |_| false), if texte.is_empty() { "" } else { "\n" }))?;
    *s += &format!("{chemin}\n");
    if ["decision", "regle"].contains(&genre.sens.as_str()) || !champs.is_empty() || !texte.is_empty() {
        let mem = Memoire::ouvrir(&mem.racine)?;
        if let Some(i) = mem.numero(&chemin) {
            // Retenu dès maintenant, pour ne rien écrire dans la note après son enregistrement dans Git.
            let connues = versions_lues(&mem, &mem.notes[i]);
            if !connues.is_empty() {
                let jamais = liste_noms(mem.notes[i].relation("depend_de").map(|x| cle_relue(x)));
                modifier_entete(&mem.racine.join(&chemin), &mem.config.mots, &[("relu_avec", &liste_relu(&connues)), ("jamais_relu", &jamais)])?;
            }
            let mut suivi = Suivi::du_projet(&mem);
            dire_documents(&mem, &[&mem.notes[i]], &mut suivi, &BTreeSet::new(), proches.is_empty(), |l| *s += &format!("{l}\n"));
            for l in [dire_appuis(&mem, &[&mem.notes[i]], &mut suivi), dire_conclusions(&mem, &[&mem.notes[i]], &mut suivi)].into_iter().flatten() {
                *s += &format!("{l}\n");
            }
            let _ = suivi.enregistrer();
        }
    }
    if ["decision", "regle"].contains(&genre.sens.as_str()) && genre.humain && !d.a("decide_par") {
        *s += &f!("Un humain l'a décidé ? Ajoute « decide_par: <nom> » et « preuves: [\"dit par <nom> le {jour}\"] » : elle s'appliquera tout de suite. Sinon, elle reste une proposition.\n", "Did a human decide it? Add “decided_by: <name>” and “evidence: [\"said by <name> on {jour}\"]”: it will apply right away. Otherwise it stays a proposal.\n");
    }
    if !proches.is_empty() {
        *s += &f!("Déjà proche, à compléter plutôt que dupliquer ? {}\n", "Already close, complete it rather than duplicate? {}\n", proches.join(", "));
    }
    Ok(())
}

/// Réservé à l'humain : passe une note en « valide » et marque celles qu'elle remplace.
/// Les preuves données en une ligne, séparées par des virgules. Dans « fichier :: passage », une virgule appartient au
/// passage, sauf si une autre preuve commence juste après.
fn preuves_ecrites(racine: &Path, texte: &str) -> Vec<String> {
    let mut sortie: Vec<String> = vec![];
    for x in texte.split(',') {
        let net = x.trim();
        let commence = net.contains("::") || net.starts_with("http") || fonction::visee(net).is_some() || (!net.is_empty() && racine.join(net).exists());
        match sortie.last_mut().filter(|p| p.contains("::") && !commence) {
            Some(p) => *p += &format!(",{x}"),
            None => sortie.push(x.to_string()),
        }
    }
    sortie.iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}

fn valider(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    let par = d.option("par");
    if par.is_empty() {
        return Err(t!("Indique qui valide : --par <nom>", "Say who approves: --by <name>").into());
    }
    // Tout est contrôlé avant la première écriture.
    let notes = d.mots.iter().map(|m| mem.une(m)).collect::<Resultat<Vec<_>>>()?;
    for n in &notes {
        a_validable(mem, n, par)?;
    }
    notes.into_iter().try_for_each(|n| valider_une(mem, n, par, s))
}

fn a_validable(mem: &Memoire, n: &Note, par: &str) -> Resultat<()> {
    refuser_objet(n)?;
    if !mem.config.validateurs.is_empty() && !mem.config.validateurs.iter().any(|v| v == par) {
        return Err(f!("« {par} » ne figure pas dans les validateurs de memoire.toml : {}", "“{par}” is not among the approvers in memoire.toml: {}", mem.config.validateurs.join(", ")));
    }
    if let Some((_, i, ..)) = mem.entrants(n).iter().find(|e| e.0 == "remplace" && mem.notes[e.1].statut() == "valide")
        && !mem.completee_par(n).iter().any(|x| x.0.chemin == mem.notes[*i].chemin)
    {
        return Err(f!("{} est remplacée par {} : crée une nouvelle note plutôt que de la valider", "{} is replaced by {}: create a new note rather than approving it", n.id, mem.notes[*i].id));
    }
    n.relation("remplace").filter(|x| !externe(x)).try_for_each(|x| mem.une(x.split('#').next().unwrap()).map(|_| ()))
}

fn valider_une(mem: &Memoire, n: &Note, par: &str, s: &mut String) -> Resultat<()> {
    // Valider ne change pas le texte : `maj` reste, pour ne pas faire douter les notes qui en dépendent.
    let remplacees = n.relation("remplace").filter(|x| !externe(x)).map(|x| mem.une(x).map(|r| (x, r))).collect::<Resultat<Vec<_>>>()?;
    let jour = date_du_jour().to_string();
    modifier_entete(&mem.racine.join(&n.chemin), &mem.config.mots, &[("statut", mem.config.mots.mot_statut(&n.genre(), "valide")), ("valide_par", &note::citer(par)), ("verifie", &jour), ("texte_valide", &n.empreinte_validee())])?;
    *s += &f!("{} : valide, par {par}\n", "{}: approved, by {par}\n", n.id);
    for (nom, r) in remplacees {
        if r.est_objet() {
            *s += &f!("{} : change son statut dans {}\n", "{}: change its status in {}\n", r.id, r.chemin);
            continue;
        }
        if let Some((_, partie)) = nom.split_once('#') {
            *s += &f!("{} : reste en vigueur, sauf « {partie} »\n", "{}: still in force, except “{partie}”\n", r.id);
            continue;
        }
        modifier_entete(&mem.racine.join(&r.chemin), &mem.config.mots, &[("statut", mem.config.mots.mot_statut(&r.genre(), "remplace")), ("verifie", &jour)])?;
        *s += &f!("{} : remplacée\n", "{}: replaced\n", r.id);
    }
    Ok(())
}

fn revu(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    // Toutes sont trouvées avant la première écriture.
    let notes = d.mots.iter().map(|m| mem.une(m)).collect::<Resultat<Vec<_>>>()?;
    notes.iter().try_for_each(|n| refuser_objet(n))?;
    if let Some(n) = notes.iter().find(|n| n.texte.trim().is_empty()) {
        return Err(f!("{} est vide : rien à relire", "{} is empty: nothing to read again", n.chemin));
    }
    notes.into_iter().try_for_each(|n| revu_une(mem, n, s))
}

/// Ce que sa note connaît aujourd'hui de chaque texte et de chaque fonction dont elle dépend.
/// Ce qui est illisible d'ici garde la version connue : l'oublier ferait passer un changement inaperçu.
fn versions_lues(mem: &Memoire, n: &Note) -> Vec<(String, String)> {
    let connues = n.relu_avec();
    let ancienne = |cle: &str| connues.iter().find(|x| x.0 == cle).map(|x| x.1.clone());
    n.relation("depend_de").filter_map(|nom| {
        let cle = cle_relue(nom);
        let v = mem.amont(n, nom).map(|a| version(n, nom, a)).or_else(|| ancienne(&cle))?;
        Some((cle, v))
    }).chain(mem.fonctions(n).into_iter().filter_map(|(nom, f)| {
        let v = f.ok().or_else(|| ancienne(&nom))?;
        Some((nom, v))
    })).collect()
}

fn revu_une(mem: &Memoire, n: &Note, s: &mut String) -> Resultat<()> {
    let jour = date_du_jour().to_string();
    let connues = versions_lues(mem, n);
    let caches: Vec<&str> = mem.hors_de_vue(n).map(String::as_str).collect();
    // Sans version connue, seule la date dira un jour que l'autre note a changé : elle ne doit pas avancer.
    let sans_repere = caches.iter().any(|x| !connues.iter().any(|c| c.0 == cle_relue(x)));
    let mut champs = if sans_repere { vec![] } else { vec![("verifie", jour)] };
    if !connues.is_empty() {
        champs.push(("relu_avec", liste_relu(&connues)));
    }
    // Ce qui ne se lit pas d'ici n'a pas été relu.
    champs.push(("jamais_relu", liste_noms(n.jamais_relu().into_iter().filter(|x| caches.iter().any(|c| cle_relue(c) == *x)))));
    let champs: Vec<(&str, &str)> = champs.iter().map(|(c, v)| (*c, v.as_str())).collect();
    modifier_entete(&mem.racine.join(&n.chemin), &mem.config.mots, &champs)?;
    if caches.is_empty() {
        *s += &f!("{} : relue, toujours vraie\n", "{}: read again, still true\n", n.id);
        return Ok(());
    }
    *s += &f!("{} : relue en partie. Impossible de lire d'ici {} : ce qu'on en savait est gardé\n", "{}: read again in part. Cannot be read from here: {}. What was known of it is kept\n", n.id, caches.join(", "));
    if sans_repere {
        *s += t!("  Sa date de relecture ne change pas. « verifier » dit ce qui manque, puis recommence.\n", "  Its review date does not change. “check” says what is missing, then do it again.\n");
    }
    Ok(())
}

fn refuser_objet(n: &Note) -> Resultat<()> {
    if n.est_objet() {
        return Err(f!("{} est une {} : change son statut dans {}", "{} is a {}: change its status in {}", n.id, if n.entree { t!("entrée de journal", "journal entry") } else { t!("ligne de tableau", "table row") }, n.chemin));
    }
    Ok(())
}

/// Une liste pour un en-tête, ou rien si elle est vide.
fn liste_noms(noms: impl Iterator<Item = String>) -> String {
    let l: Vec<String> = noms.map(|n| format!("\"{n}\"")).collect();
    if l.is_empty() { String::new() } else { format!("[{}]", l.join(", ")) }
}

fn liste_relu(connues: &[(String, String)]) -> String {
    format!("[{}]", connues.iter().map(|(n, e)| format!("\"{n} = {e}\"")).collect::<Vec<_>>().join(", "))
}

// -------------------------------------------------------------------- Git

fn git(racine: &Path, arguments: &[&str]) -> Resultat<String> {
    let r = Command::new("git").args(["-c", "core.quotepath=off"]).args(arguments).current_dir(racine).output()
        .map_err(|e| f!("git : {e}", "git: {e}"))?;
    if !r.status.success() {
        return Err(f!("git {} : {}", "git {}: {}", arguments.join(" "), String::from_utf8_lossy(&r.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&r.stdout).into_owned())
}

/// Le contenu de chaque objet, demandé par son empreinte, dans l'ordre, ou rien s'il n'existe pas.
fn git_en_lot(racine: &Path, objets: &[&str]) -> Option<Vec<Option<String>>> {
    use std::io::Write;
    use std::process::Stdio;
    let mut p = Command::new("git").args(["cat-file", "--batch"]).current_dir(racine).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut entree = p.stdin.take()?;
    let demande = objets.join("\n") + "\n";
    // Écrire et lire en même temps : sinon, chacun attend l'autre dès que les tuyaux sont pleins.
    let ecriture = std::thread::spawn(move || entree.write_all(demande.as_bytes()));
    let sortie = p.wait_with_output().ok()?.stdout;
    ecriture.join().ok()?.ok()?;
    let (mut reste, mut lus) = (&sortie[..], vec![]);
    for _ in objets {
        let fin = reste.iter().position(|o| *o == b'\n')?;
        let tete = String::from_utf8_lossy(&reste[..fin]).into_owned();
        reste = &reste[fin + 1..];
        // « <empreinte> blob <taille> », ou « <empreinte> missing ».
        let mots: Vec<&str> = tete.split(' ').collect();
        let taille = match mots[..] {
            [_, genre, taille] => Some((taille.parse::<usize>().ok()?, genre == "blob")),
            _ => None,
        };
        lus.push(match taille {
            Some((t, texte)) => {
                let contenu = reste.get(..t)?;
                reste = reste.get(t + 1..)?;
                texte.then(|| String::from_utf8_lossy(contenu).into_owned())
            }
            None => None,
        });
    }
    Some(lus)
}

fn noms_changes(racine: &Path, reference: &[&str]) -> Resultat<Vec<String>> {
    let sortie = git(racine, &[&["diff", "--name-only", "--no-renames", "--relative"], reference].concat())?;
    Ok(sortie.lines().map(str::to_string).collect())
}

fn noms_nouveaux(racine: &Path) -> Resultat<Vec<String>> {
    Ok(git(racine, &["ls-files", "--others", "--exclude-standard"])?.lines().map(str::to_string).collect())
}

/// Les fichiers changés depuis ce jour, exclu, selon Git : la date `maj` d'une note ne le dit que si quelqu'un l'a tenue.
/// Un dépôt cloné sans son histoire donnerait tous ses fichiers : là, seul ce qui n'est pas enregistré compte.
fn noms_depuis(racine: &Path, jour: chrono::NaiveDate) -> HashSet<String> {
    let lendemain = jour + chrono::Days::new(1);
    let entier = git(racine, &["rev-parse", "--is-shallow-repository"]).is_ok_and(|x| x.trim() == "false");
    let histoire = || git(racine, &["log", &format!("--since={lendemain}T00:00:00"), "--name-only", "--no-renames", "--relative", "--format="]).unwrap_or_default();
    let passes = if entier { histoire() } else { String::new() };
    passes.lines().map(str::to_string).chain(noms_changes(racine, &["HEAD"]).unwrap_or_default()).chain(noms_nouveaux(racine).unwrap_or_default()).collect()
}

/// Vrai pour une note que rien ne met en doute, sinon celle dont elle dépend, elle-même à relire.
fn en_attente_d_une_autre(message: &str) -> bool {
    message.starts_with("à revérifier après") || message.starts_with("to recheck after")
}

/// Une note déjà trop longue, ou sans résumé, au dernier commit : y toucher ne rend pas l'alerte nouvelle.
fn deja_ainsi(avant: &Avant, fichier: &str, message: &str) -> bool {
    let trop_longue = message.ends_with(t!("à découper", "to split"));
    (trop_longue || message == t!("aucun résumé", "no summary"))
        && avant.note(fichier).is_some_and(|n| if trop_longue { n.taille > avant.mem.config.budget("note") } else { n.resume.is_empty() })
}

fn verifier(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<u8> {
    let mut constats = mem.verifier(Some(date_du_jour()), None)?;
    constats.extend(pas_encore_commites(mem));
    constats.extend(fichiers_changes(mem, d.option("depuis")));
    for (nom, manque) in installation::manques(&mem.racine).into_iter().filter(|_| !mem.config.dehors) {
        constats.push(Constat { erreur: false, ou: nom.into(), message: f!("{manque}. « memoire installer . » affiche quoi ajouter", "{manque}. “memoire install .” shows what to add") });
    }
    for message in installation::regles_en_retard(&mem.racine) {
        constats.push(Constat { erreur: false, ou: "AGENTS.md".into(), message });
    }
    if let Some(message) = installation::version_fixee(&mem.racine) {
        constats.push(Constat { erreur: false, ou: installation::CONTROLE_GITHUB.into(), message });
    }
    // « 0 erreur » sur un projet relié que l'outil n'a pas pu lire ferait croire qu'il va bien.
    if mem.config.dehors && let Some(vide) = examiner::sans_note(mem) {
        constats.push(Constat { erreur: false, ou: mem.config.nom.clone(), message: vide });
    }
    for p in mem.projets()? {
        if let Ok(Some(autre)) = p.local() && let Some(vide) = examiner::sans_note(autre) {
            constats.push(Constat { erreur: false, ou: p.nom.clone(), message: vide });
        }
    }
    let ailleurs = installation::index_laisse_a_github(&mem.racine);
    let retard = if ailleurs { 0 } else { index::en_retard(mem)? };
    if retard > 0 {
        constats.push(Constat { erreur: false, ou: "index/".into(), message: f!("{retard} page(s) en retard sur les notes : « memoire construire », ou laisse GitHub le faire sur main", "{retard} page(s) behind the notes: “memoire build”, or let GitHub do it on main") });
    }
    let (mut fins, mut changement) = (vec![], Value::Null);
    if d.a("depuis") && !d.option("depuis").is_empty() {
        let (nouveaux, suite, donnees) = comparer(mem, d.option("depuis"))?;
        constats.splice(0..0, nouveaux);
        (fins, changement) = (suite, donnees);
    }
    // Ce qui est apparu depuis le dernier commit passe devant les anciennes alertes, qui le cacheraient.
    let neufs: BTreeSet<String> = noms_changes(&mem.racine, &["HEAD"]).unwrap_or_default().into_iter().chain(noms_nouveaux(&mem.racine).unwrap_or_default()).collect();
    let avant = Avant { mem, base: "HEAD".into(), prefixe: git(&mem.racine, &["rev-parse", "--show-prefix"]).unwrap_or_default().trim().into() };
    constats.sort_by_cached_key(|c| {
        let fichier = c.ou.split(':').next().unwrap();
        (c.rang().min(2), !neufs.contains(fichier) || deja_ainsi(&avant, fichier, &c.message), c.rang())
    });
    let erreurs = constats.iter().filter(|c| c.erreur).count();
    let max = d.max(40);
    // Une même cause sur beaucoup de notes tient en une ligne.
    let mut lieux: BTreeMap<(bool, &str), Vec<&str>> = BTreeMap::new();
    for c in &constats {
        lieux.entry((c.erreur, &c.message)).or_default().push(&c.ou);
    }
    let mut l: Vec<String> = vec![];
    // Relire la première suffit souvent à libérer les suivantes : elles tiennent en une ligne.
    let suivantes: Vec<&str> = constats.iter().filter(|c| en_attente_d_une_autre(&c.message)).map(|c| c.ou.as_str()).collect();
    for c in constats.iter().filter(|c| suivantes.len() < 2 || !en_attente_d_une_autre(&c.message)) {
        match &lieux[&(c.erreur, c.message.as_str())][..] {
            ici if ici.len() < 4 => l.push(f!("{:13} {} : {}", "{:13} {}: {}", c.niveau_dit(), c.ou, c.message)),
            ici if ici[0] == c.ou => l.push(f!("{:13} {} fois : {} ({}, …)", "{:13} {} times: {} ({}, …)", c.niveau_dit(), ici.len(), c.message, ici[..3].join(", "))),
            _ => {}
        }
    }
    if suivantes.len() > 1 {
        let noms = if suivantes.len() > 3 && !d.a("max") { format!("{}, …", suivantes[..3].join(", ")) } else { suivantes.join(", ") };
        l.push(f!("{:13} {} notes attendent qu'on relise d'abord celle dont elles dépendent : {noms}", "{:13} {} notes wait for the one they depend on to be read again first: {noms}", t!("avertissement", "warning"), suivantes.len()));
    }
    if l.len() > max {
        let reste = l.len() - max;
        l.truncate(max);
        l.push(f!("({reste} autres : ajoute --max)", "({reste} others: add --max)"));
    }
    l.extend(fins);
    // « 0 erreur » ne dit rien des notes que rien ne relie à une source, ni de deux notes qui se contredisent.
    let (suivies, vives) = mem.suivies();
    if suivies < vives {
        l.push(f!("Notes suivies : {suivies} sur {vives}. Les autres n'ont ni dépendance ni preuve : l'outil ne voit ni qu'elles sont devenues fausses, ni que deux notes se contredisent. Seule une relecture le dira.", "Notes followed: {suivies} out of {vives}. The others have neither a dependency nor evidence: the tool cannot see that they have become false, nor that two notes contradict each other. Only a reading will tell."));
    }
    let rendus = rendus_a_revoir(mem);
    if !rendus.is_empty() && !recent::a_rapprocher(mem, &rendus).is_empty() {
        l.push(f!("Comptes rendus qui ne disent pas quelles règles ils touchent : {}. Reliés seulement par leurs mots, la recherche peut les manquer : « memoire a-revoir journal ».", "Reports that do not say which rules they affect: {}. Linked only by their words, search may miss them: “memoire stale journal”.", rendus.len()));
    }
    let jamais = mem.jamais_relues();
    if !jamais.is_empty() {
        let noms = if jamais.len() > 3 { format!("{}, …", jamais[..3].join(", ")) } else { jamais.join(", ") };
        l.push(f!("Jamais relues avec leur source : {} note(s), {noms}. Compare-les, puis « memoire revu <note> ».", "Never read again with their source: {} note(s), {noms}. Compare them, then “memoire reviewed <note>”.", jamais.len()));
    }
    l.extend(audit::proposer(mem));
    l.push(f!("{}, {erreurs} erreur(s), {} avertissement(s)", "{}, {erreurs} error(s), {} warning(s)", mem.compte(), constats.len() - erreurs));
    let liste: Vec<Value> = constats.iter().map(|c| json!({"niveau": c.niveau(), "ou": c.ou, "message": c.message})).collect();
    montrer(s, d, json!({"constats": liste, "changement": changement, "suivies": {"notes": suivies, "sur": vives, "jamais_relues": jamais}}), l.join("\n"));
    Ok((erreurs > 0) as u8)
}

/// Les fichiers cités ou donnés en preuve qui ont bougé depuis un commit, le dernier par défaut.
fn fichiers_changes(mem: &Memoire, reference: &str) -> Vec<Constat> {
    let depuis = if reference.is_empty() { "HEAD" } else { reference };
    let Ok(base) = git(&mem.racine, &["merge-base", depuis, "HEAD"]) else { return vec![] };
    let (Ok(noms), Ok(prefixe)) = (noms_changes(&mem.racine, &[base.trim()]), git(&mem.racine, &["rev-parse", "--show-prefix"])) else { return vec![] };
    let noms: BTreeSet<String> = noms.into_iter().chain(noms_nouveaux(&mem.racine).unwrap_or_default()).collect();
    let avant = Avant { mem, base: base.trim().into(), prefixe: prefixe.trim().into() };
    let avis = |ou: String, message: String| Constat { erreur: false, ou, message };
    let mut sortie: Vec<Constat> = renommage::citations(mem, &partis(&avant, &noms), &hors_notes(mem), |n| libre(mem, n)).iter().map(|c| {
        let aide = match () {
            _ if c.corrigee.is_some() && !mem.config.dehors => t!(". « memoire fin » le corrige", ". “memoire done” fixes it"),
            _ if c.passe => t!(". Passage d'historique, laissé tel quel", ". History passage, left as it is"),
            _ => "",
        };
        avis(format!("{}:{}", c.chemin, c.ligne), c.dire() + aide)
    }).collect();
    let pages = noms.iter().filter(|n| n.starts_with("index/")).count();
    if pages > 0 && !reference.is_empty() && installation::index_laisse_a_github(&mem.racine) {
        sortie.push(avis("index/".into(), f!("{pages} page(s) calculée(s) dans cette branche : deux branches se gêneraient à la fusion. GitHub les refait sur main, retire-les : « git checkout {depuis} -- index »", "{pages} computed page(s) in this branch: two branches would get in each other's way when merging. GitHub rebuilds them on main, take them out: “git checkout {depuis} -- index”")));
    }
    sortie.extend(preuves_modifiees(&avant, &noms).into_iter().map(|(n, p)| avis(n, f!("à revérifier : sa preuve {p} a changé", "to recheck: its evidence {p} has changed"))));
    sortie
}

/// Les notes dont une dépendance a changé depuis le dernier commit, quand aucune empreinte ne permet encore de le dire.
fn pas_encore_commites(mem: &Memoire) -> Vec<Constat> {
    let (Ok(mut noms), Ok(prefixe)) = (noms_changes(&mem.racine, &["HEAD"]), git(&mem.racine, &["rev-parse", "--show-prefix"])) else { return vec![] };
    noms.extend(noms_nouveaux(&mem.racine).unwrap_or_default());
    let avant = Avant { mem, base: "HEAD".into(), prefixe: prefixe.trim().into() };
    let mut sortie = vec![];
    // Une note modifiée elle aussi tient compte du changement.
    for n in mem.actives().into_iter().filter(|n| !n.finie() && !noms.contains(&n.chemin) && mem.remplacantes_proposees(n).next().is_none()) {
        for nom in n.relation("depend_de").filter(|x| !externe(x) && !n.relu_avec().iter().any(|r| r.0 == cle_relue(x))) {
            if let Some(amont) = mem.amont(n, nom).filter(|a| noms.iter().any(|x| x == a.fichier()) && a_change(n, nom, a).is_none())
                && avant.amont(amont).is_some_and(|a| version(n, nom, &a) != version(n, nom, amont))
            {
                sortie.push(Constat { erreur: false, ou: n.chemin.clone(), message: f!("à revérifier : {} a changé depuis le dernier commit", "to recheck: {} has changed since the last commit", amont.id) });
            }
        }
    }
    sortie
}

/// Les notes telles qu'elles étaient dans un commit.
struct Avant<'a> {
    mem: &'a Memoire,
    base: String,
    prefixe: String,
}

/// Les anciens textes déjà lus par cette commande, par « commit:chemin ».
static ANCIENS: std::sync::LazyLock<std::sync::Mutex<HashMap<String, Option<String>>>> = std::sync::LazyLock::new(Default::default);

impl Avant<'_> {
    fn fichier(&self, chemin: &str) -> Option<String> {
        if self.base.is_empty() {
            return None; // rien avant le premier commit, ou pas de Git
        }
        let objet = format!("{}:{}{}", self.base, self.prefixe, normaliser(chemin));
        if let Some(lu) = ANCIENS.lock().unwrap().get(&objet) {
            return lu.clone();
        }
        let lu = git(&self.mem.racine, &["show", &objet]).ok();
        ANCIENS.lock().unwrap().insert(objet, lu.clone());
        lu
    }

    /// Lit d'un coup l'ancien texte de tous ces fichiers : un appel à Git pour chacun prendrait des minutes sur un grand projet.
    fn prelire(&self, noms: &BTreeSet<String>) {
        if self.base.is_empty() || noms.len() < 8 {
            return;
        }
        // Demander chaque fichier par son empreinte : par son chemin, Git relirait tout le dossier à chaque fois.
        let Ok(liste) = git(&self.mem.racine, &["ls-tree", "-r", "-z", &self.base]) else { return };
        let connus: HashMap<&str, &str> = liste.split('\0').filter_map(|l| l.split_once('\t')).filter_map(|(infos, nom)| Some((nom, infos.split(' ').nth(2)?))).collect();
        let (la, absents): (Vec<&String>, Vec<&String>) = noms.iter().partition(|n| connus.contains_key(n.as_str()));
        let empreintes: Vec<&str> = la.iter().map(|n| connus[n.as_str()]).collect();
        let Some(lus) = git_en_lot(&self.mem.racine, &empreintes) else { return };
        let nom_complet = |n: &String| format!("{}:{}{}", self.base, self.prefixe, normaliser(n));
        let mut anciens = ANCIENS.lock().unwrap();
        anciens.extend(la.into_iter().map(nom_complet).zip(lus));
        anciens.extend(absents.into_iter().map(|n| (nom_complet(n), None)));
    }

    fn lire(&self, chemin: &str) -> Option<(Note, Vec<Note>)> {
        let texte = self.fichier(chemin)?;
        let texte = texte.strip_prefix('\u{feff}').unwrap_or(&texte).replace("\r\n", "\n");
        let mut n = Note::depuis(texte, chemin.into(), &self.mem.config.mots);
        self.mem.config.ranger(&mut n);
        let objets = objet::extraire(&mut n, &self.mem.config.objets, &self.mem.config.mots);
        Some((n, objets))
    }

    fn note(&self, chemin: &str) -> Option<Note> {
        self.lire(chemin).map(|x| x.0)
    }

    fn objets(&self, fichier: &str) -> Vec<Note> {
        self.lire(fichier).map_or(vec![], |x| x.1)
    }

    /// La version d'avant d'une note ou d'un objet.
    fn amont(&self, n: &Note) -> Option<Note> {
        if n.est_objet() { self.objets(n.fichier()).into_iter().find(|o| o.id == n.id) } else { self.note(&n.chemin) }
    }
}

fn a_la_main() -> &'static str {
    t!("marquée valide, ou modifiée une fois validée, sans passer par « memoire valider » : remets « statut: propose »", "marked as approved, or modified once approved, without “memoire approve”: set “status: proposed” again")
}

/// Vrai si une note réservée à l'humain est devenue valide, ou a changé, sans que la commande `valider` l'ait enregistré.
fn validee_a_la_main(mem: &Memoire, n: &Note, ancien: Option<&Note>) -> bool {
    mem.config.genre(&n.genre()).is_some_and(|g| g.humain) && n.statut() == "valide" && n.champs.texte("texte_valide").is_empty() && n.statut_dit.is_empty()
        && ancien.is_none_or(|a| a.statut() != "valide" || a.empreinte_validee() != n.empreinte_validee())
}

/// Ce qu'un changement demande : dates à tenir, validation humaine, notes à relire.
fn comparer(mem: &Memoire, reference: &str) -> Resultat<(Vec<Constat>, Vec<String>, Value)> {
    let base = git(&mem.racine, &["merge-base", reference, "HEAD"])?.trim().to_string();
    let avant = Avant { mem, base: base.clone(), prefixe: git(&mem.racine, &["rev-parse", "--show-prefix"])?.trim().to_string() };
    let mut noms: Vec<String> = vec![];
    for n in [noms_changes(&mem.racine, &[&base])?, noms_nouveaux(&mem.racine)?].concat() {
        if !noms.contains(&n) {
            noms.push(n);
        }
    }
    let touchees: Vec<&Note> = noms.iter().filter_map(|n| mem.numero(n)).map(|i| &mem.notes[i]).collect();
    let (mut constats, mut a_valider, mut a_relire) = (vec![], vec![], vec![]);
    let mut pilotage = false;
    for n in &touchees {
        let ancien = avant.note(&n.chemin);
        if let Some(ancien) = &ancien
            && !mem.est_journal(n) && n.champs.lire("maj").is_some() && n.champs.lire("maj") == ancien.champs.lire("maj") && n.maj() != Some(date_du_jour())
            && ancien.empreinte_validee() != n.empreinte_validee()
            && !renommage::seuls_les_chemins(ancien, n, &partis(&avant, &noms.iter().cloned().collect()))
        {
            constats.push(Constat { erreur: true, ou: n.chemin.clone(), message: t!("modifiée sans changer le champ maj", "modified without changing the update date").into() });
        }
        if validee_a_la_main(mem, n, ancien.as_ref()) {
            constats.push(Constat { erreur: true, ou: n.chemin.clone(), message: a_la_main().into() });
        }
        if mem.config.genre(&n.genre()).is_some_and(|g| g.humain) {
            a_valider.push(n.chemin.clone());
        }
        pilotage |= ["decision", "question"].contains(&mem.config.sens_genre(n).as_str());
        // Une date ou un statut modifié ne rend pas faux ce qui en dépend, ni une autre ligne d'un registre.
        let anciens = if n.objets.is_empty() { vec![] } else { avant.objets(&n.chemin) };
        let siens = mem.objets().iter().filter(|o| o.fichier() == n.chemin).map(|o| (o, anciens.iter().find(|a| a.id == o.id)));
        for (x, ancien) in std::iter::once((*n, ancien.as_ref())).chain(siens) {
            for (_, i, ..) in mem.entrants(x).iter().filter(|e| e.0 == "depend_de") {
                let autre = &mem.notes[*i];
                let change = autre.relation("depend_de").filter(|nom| mem.amont(autre, nom).is_some_and(|a| a.chemin == x.chemin))
                    .any(|nom| ancien.is_none_or(|a| version(autre, nom, a) != version(autre, nom, x)));
                if change && !touchees.iter().any(|t| t.chemin == autre.fichier()) && !a_relire.iter().any(|(c, _)| *c == autre.chemin) {
                    a_relire.push((autre.chemin.clone(), x.id.clone()));
                }
            }
        }
    }
    a_valider.extend(["AGENTS.md", "memoire.toml"].iter().map(|x| x.to_string()).filter(|x| noms.contains(x)));
    let oublie = pilotage && !noms.iter().any(|n| n == "ETAT.md");
    let mut l = vec![];
    if !a_valider.is_empty() {
        l.push(f!("À VALIDER PAR UN HUMAIN : {}", "TO BE APPROVED BY A HUMAN: {}", a_valider.join(", ")));
    }
    if oublie {
        l.push(t!("ETAT.md n'a pas bougé alors qu'une décision ou une question a changé : est-il encore juste ?", "ETAT.md did not change although a decision or a question did: is it still right?").into());
    }
    if !a_relire.is_empty() {
        let v: Vec<String> = a_relire.iter().take(20).map(|(c, v)| f!("{c} (à cause de {v})", "{c} (because of {v})")).collect();
        let reste = if a_relire.len() > 20 { f!(" et {} autres", " and {} others", a_relire.len() - 20) } else { String::new() };
        l.push(f!("À RELIRE, car elles dépendent d'une note modifiée : {}{reste}", "TO READ AGAIN, because they depend on a modified note: {}{reste}", v.join(", ")));
    }
    let relire: serde_json::Map<String, Value> = a_relire.into_iter().map(|(c, v)| (c, json!(v))).collect();
    let sans_date: Vec<&str> = constats.iter().filter(|c| c.message != a_la_main()).map(|c| c.ou.as_str()).collect();
    let donnees = json!({"etat_oublie": oublie, "notes_modifiees": touchees.len(), "sans_date": sans_date,
        "a_valider": a_valider, "a_relire": relire});
    Ok((constats, l, donnees))
}

/// Appelée par l'outil quand l'IA finit de répondre. Muette, donc gratuite, si tout va bien.
fn fin(d: &Demande, s: &mut String) -> Resultat<()> {
    let mut entree = String::new();
    if !std::io::stdin().is_terminal() {
        // Lancé à la main par une IA, rien n'arrive et rien ne se ferme : ne pas attendre sans fin.
        let (envoi, recu) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut lu = String::new();
            let _ = std::io::stdin().read_to_string(&mut lu);
            let _ = envoi.send(lu);
        });
        entree = recu.recv_timeout(std::time::Duration::from_secs(5)).unwrap_or_default();
    }
    let entree: Value = serde_json::from_str(&entree).unwrap_or(Value::Null);
    if entree["stop_hook_active"].as_bool() == Some(true) || d.racine.as_os_str().is_empty() {
        return Ok(()); // déjà relancée une fois, ou pas de mémoire ici : on ne gêne pas le travail
    }
    let session = entree["session_id"].as_str().unwrap_or("").to_string();
    let mut mem = match Memoire::ouvrir(&d.racine) {
        Ok(mem) => mem,
        // Se taire laisserait croire que tout va bien.
        Err(e) => {
            let mut suivi = Suivi::lire(std::env::temp_dir().join(format!("memoire-{}.json", empreinte(&affiche(&d.racine)))));
            let neuve = suivi.premiere_fois(&format!("{session}:{e}"));
            let raison = f!("La mémoire du projet ne s'ouvre pas, aucun contrôle n'a eu lieu : {e}", "The project memory cannot be opened, no check was made: {e}");
            return conclure(&suivi, if neuve { std::slice::from_ref(&raison) } else { &[] }, s);
        }
    };
    let Ok((noms, base, prefixe, mut suivi)) = depuis_la_derniere_fois(&mem) else {
        return fin_sans_git(d, mem, &session, s);
    };
    let en_cours: Vec<String> = noms_changes(&d.racine, &["HEAD"]).unwrap_or_default();
    let index_a_jour = d.racine.join("index/accueil.md").is_file() && !installation::index_laisse_a_github(&d.racine) && index::en_retard(&mem)? == 0;
    for r in ["HEAD", &base] {
        Avant { mem: &mem, base: r.into(), prefixe: prefixe.clone() }.prelire(&noms);
    }
    if retenir_versions(&Avant { mem: &mem, base: base.clone(), prefixe: prefixe.clone() }, &noms)? {
        mem = Memoire::ouvrir(&d.racine)?;
    }
    let (corrigees, renommes, restent) = suivre_renommages(&Avant { mem: &mem, base: base.clone(), prefixe: prefixe.clone() }, &noms)?;
    if !corrigees.is_empty() {
        mem = Memoire::ouvrir(&d.racine)?;
    }
    if tenir_les_dates(&Avant { mem: &mem, base: base.clone(), prefixe: prefixe.clone() }, &noms)? {
        mem = Memoire::ouvrir(&d.racine)?;
    }
    let avant = Avant { mem: &mem, base, prefixe };
    let notes: BTreeSet<String> = noms.iter().filter(|n| mem.numero(n).is_some()).cloned().collect();
    let modifiees: Vec<&Note> = notes.iter().filter_map(|c| mem.numero(c)).map(|i| &mem.notes[i]).collect();
    let disparues: Vec<Note> = noms.iter()
        .filter(|n| n.ends_with(".md") && !n.starts_with("index/") && !mem.racine.join(n).exists()).filter_map(|n| avant.note(n)).collect();
    let mut raisons: Vec<String> = vec![];

    // Les notes modifiées, celles qu'elles remplacent ou qui en dépendent, et celles dont une preuve est dans un fichier modifié.
    let mut a_controler = notes.clone();
    a_controler.extend(mem.temoins(&noms).iter().map(|n| n.chemin.clone()));
    for n in &modifiees {
        a_controler.extend(mem.entrants(n).iter().filter(|e| e.0 == "depend_de").map(|e| mem.notes[e.1].chemin.clone()));
        a_controler.extend(n.relation("remplace").filter_map(|x| mem.amont(n, x)).map(|x| x.chemin.clone()));
    }
    let ailleurs = ["preuve", "s'appuie sur", "remplacée par", "evidence", "relies on", "replaced by"];
    let mut erreurs: Vec<String> = mem.verifier(Some(date_du_jour()), Some(&a_controler))?.iter()
        .filter(|c| (c.erreur || ["chiffre", "figure"].iter().any(|d| c.message.starts_with(d))) && (notes.contains(&c.ou) || c.ou.rsplit_once(':').is_some_and(|x| notes.contains(x.0)) || ailleurs.iter().any(|a| c.message.starts_with(a))))
        .map(|c| f!("- {} : {}", "- {}: {}", c.ou, c.message)).collect();
    if noms.contains("ETAT.md") {
        erreurs.extend(mem.verifier_etat().iter().filter(|c| c.erreur).map(|c| f!("- {} : {}", "- {}: {}", c.ou, c.message)));
    }
    let deja: BTreeSet<String> = erreurs.iter().cloned().collect();
    erreurs.extend(orphelins(&mem, &disparues).into_iter().filter(|x| !deja.contains(x)));
    let mut validees = vec![];
    for n in &modifiees {
        if n.statut() != "valide" || !mem.config.genre(&n.genre()).is_some_and(|g| g.humain) {
            continue;
        }
        let (ancien, empreinte) = (avant.note(&n.chemin), n.champs.texte("texte_valide"));
        if validee_a_la_main(&mem, n, ancien.as_ref()) {
            erreurs.push(f!("- {} : {}", "- {}: {}", n.chemin, a_la_main()));
        } else if empreinte == n.empreinte_validee() && ancien.is_none_or(|a| a.champs.texte("texte_valide") != empreinte)
            && suivi.premiere_fois(&format!("valide:{}:{empreinte}", n.chemin))
        {
            validees.push(f!("- {}, par {}", "- {}, by {}", n.id, n.champs.texte("valide_par")));
        }
    }
    // Une ligne de registre n'a pas de commande pour être validée : on montre ce qui a changé.
    let fichiers: BTreeSet<&str> = mem.objets().iter().map(Note::fichier).filter(|f| notes.contains(*f)).collect();
    for f in fichiers {
        let anciens = avant.objets(f);
        for o in mem.objets().iter().filter(|o| o.fichier() == f && o.statut() == "valide" && mem.config.genre(&o.genre()).is_some_and(|g| g.humain)) {
            let ancien = anciens.iter().find(|a| a.id == o.id);
            if ancien.is_none_or(|a| a.empreinte() != o.empreinte()) && suivi.premiere_fois(&format!("valide:{}:{}", o.id, o.empreinte())) {
                let fait = if ancien.is_some_and(|a| a.statut() == "valide") { t!("déjà validée, texte modifié", "already approved, text modified") } else { t!("marquée valide", "marked as approved") };
                validees.push(f!("- {} : {fait}", "- {}: {fait}", o.id));
            }
        }
    }
    raisons.extend(dire_erreurs(&erreurs, t!(" dans les notes que tu as modifiées, ou à cause d'un fichier que tu as modifié", " in the notes you modified, or because of a file you modified")));
    if !renommes.is_empty() {
        raisons.push(f!("Des fichiers ont changé de nom. L'outil a corrigé leur chemin dans ces notes, dis-le à l'humain en une phrase :\n{}", "Some files were renamed. The tool fixed their path in these notes, tell the human in one sentence:\n{}", quelques(&renommes)));
    }
    let restent: Vec<String> = restent.into_iter().filter(|x| suivi.premiere_fois(&format!("parti:{session}:{x}"))).collect();
    if !restent.is_empty() {
        raisons.push(f!("Des textes citent un fichier que tu viens de déplacer ou de supprimer. Corrige chacun, ou écris qu'il a disparu :\n{}", "Some texts cite a file you just moved or deleted. Fix each one, or write that it is gone:\n{}", quelques(&restent)));
    }
    let entieres: Vec<String> = preuves_modifiees(&avant, &noms).into_iter().filter(|(n, p)| suivi.premiere_fois(&format!("preuve:{session}:{n}:{p}")))
        .map(|(n, p)| f!("- {n} s'appuie sur {p}", "- {n} relies on {p}")).collect();
    if !entieres.is_empty() {
        raisons.push(f!("Tu as modifié un fichier qui sert de preuve entière. Vérifie que ces notes restent vraies :\n{}", "You modified a file that is used as evidence in full. Check that these notes are still true:\n{}", quelques(&entieres)));
    }
    raisons.extend(dire_doutes(&mem, &mut suivi, &session, |amont| notes.contains(amont.fichier())));
    raisons.extend(dire_ebranlees(&mem, &mut suivi, |nouvelle| notes.contains(&nouvelle.chemin)));
    let nouvelles: Vec<&Note> = modifiees.iter().copied().chain(mem.objets().iter().filter(|o| notes.contains(o.fichier())))
        .filter(|n| propager::engage(&mem, n) && avant.amont(n).is_none_or(|a| (&a.titre, &a.resume) != (&n.titre, &n.resume))).take(5).collect();
    dire_documents(&mem, &nouvelles, &mut suivi, &noms, false, |l| raisons.push(l));
    let rendus: Vec<&Note> = modifiees.iter().copied().filter(|n| mem.est_journal(n) && recent::suite_non_examinee(n, avant.note(&n.chemin).as_ref())).collect();
    if rendus.len() <= IMPORT {
        raisons.extend(dire_rendus(&mem, &rendus, &session, &mut suivi));
    }
    raisons.extend(dire_appuis(&mem, &modifiees, &mut suivi));
    let mut creees: Vec<&Note> = modifiees.iter().copied().filter(|n| avant.note(&n.chemin).is_none()).collect();
    if creees.len() > IMPORT {
        creees.clear(); // un projet qu'on importe, pas des notes qu'on vient d'écrire
    }
    raisons.extend(dire_conclusions(&mem, &creees, &mut suivi));
    raisons.extend(dire_reduites(&avant, &modifiees, &mut suivi));
    raisons.extend(dire_validees(&validees));
    if noms.contains("memoire.toml") {
        raisons.extend(dire_reglages(&avant, &mut suivi));
    }
    let descendues = ecritures_plus_bas(&mem)?;
    if !descendues.is_empty() && suivi.premiere_fois(&format!("{session}:bas")) {
        raisons.push(f!("Tu travailles dans une couche privée et ces projets ont des changements non enregistrés : {}. \
                              Dis à l'humain ce que tu y as écrit, ce qui vient d'une source privée, et demande son accord avant tout envoi.", "You are working in a private layer and these projects have uncommitted changes: {}. Tell the human what you wrote there, what comes from a private source, and ask for agreement before sending anything.",
                             descendues.join(", ")));
    }
    let ecrites = modifiees.iter().any(|n| avant.note(&n.chemin).is_none_or(|a| a.statut() != n.statut() || a.empreinte_validee() != n.empreinte_validee()));
    if raisons.is_empty() && !ecrites && disparues.is_empty() && !noms.contains("ETAT.md") && noms.iter().any(|n| !n.starts_with("index/") && !notes.contains(n) && n != "memoire.toml")
        && !session.is_empty() && suivi.premiere_fois(&session)
    {
        raisons.push(t!("Des fichiers ont changé, pas la mémoire. Une décision, un fait durable ou un piège est-il apparu ? \
                      Si oui, note-le maintenant. Sinon, termine sans rien ajouter.", "Files changed, but not the memory. Did a decision, a lasting fact or a pitfall come up? If so, write it down now. Otherwise, finish without adding anything.").into());
    }
    // Le programme vient d'écrire dans des notes déjà enregistrées : sans cette ligne, ces changements resteraient en suspens.
    // Un index juste avant ces écritures doit le rester, sinon il attendrait un `construire` que personne n'a de raison de lancer.
    if index_a_jour && index::en_retard(&mem)? > 0 {
        index::construire(&mem)?;
    }
    let ecrites_ici: Vec<String> = noms_changes(&d.racine, &["HEAD"]).unwrap_or_default().into_iter().filter(|n| !en_cours.contains(n) && !n.starts_with("index/")).collect();
    if !raisons.is_empty() && !ecrites_ici.is_empty() {
        raisons.push(f!("L'outil a complété l'en-tête de ces notes : enregistre-les aussi dans Git, avec le reste.\n{}", "The tool completed the header of these notes: commit them too, with the rest.\n{}", quelques(&ecrites_ici.iter().map(|n| format!("- {n}")).collect::<Vec<_>>())));
    }
    let regles = dire_regles(&avant, &noms, &mut suivi);
    dire_a_l_humain(&suivi, &raisons, regles, s)
}

/// Sans Git, on ne sait pas ce qui vient de changer : chaque anomalie de la mémoire est dite une fois par conversation.
fn fin_sans_git(d: &Demande, mut mem: Memoire, session: &str, s: &mut String) -> Resultat<()> {
    let nom = format!("memoire-{}.json", empreinte(&affiche(&mem.racine)));
    let mut suivi = Suivi::lire(std::env::temp_dir().join(nom));
    let premiere = suivi.cles.is_empty();
    suivi.premiere_fois("vue");
    if retenir_versions(&Avant { mem: &mem, base: String::new(), prefixe: String::new() }, &BTreeSet::new())? {
        mem = Memoire::ouvrir(&d.racine)?;
    }
    let erreurs: Vec<String> = mem.verifier(Some(date_du_jour()), None)?.iter().filter(|c| c.erreur)
        .map(|c| f!("- {} : {}", "- {}: {}", c.ou, c.message)).filter(|e| suivi.premiere_fois(&format!("{session}:{e}"))).collect();
    let mut validees = vec![];
    for n in mem.actives().into_iter().filter(|n| n.statut() == "valide" && !n.champs.texte("texte_valide").is_empty()) {
        // La première visite découvre les validations déjà faites : rien à annoncer.
        if suivi.premiere_fois(&format!("valide:{}:{}", n.chemin, n.champs.texte("texte_valide"))) && !premiere {
            validees.push(f!("- {}, par {}", "- {}, by {}", n.id, n.champs.texte("valide_par")));
        }
    }
    let mut raisons = vec![];
    raisons.extend(dire_erreurs(&erreurs, ""));
    raisons.extend(dire_doutes(&mem, &mut suivi, session, |_| true));
    raisons.extend(dire_ebranlees(&mem, &mut suivi, |_| true));
    raisons.extend(dire_validees(&validees));
    conclure(&suivi, &raisons, s)
}

/// Les textes qui parlent du sujet de ces règles et décisions nouvelles. Chaque version d'une note n'est dite qu'une fois.
fn dire_documents(mem: &Memoire, nouvelles: &[&Note], suivi: &mut Suivi, traites: &BTreeSet<String>, a_la_creation: bool, mut dire: impl FnMut(String)) {
    // Une proposition ne rend encore rien faux.
    let appliquee = |n: &Note| n.statut() != "propose" || !n.champs.texte("decide_par").is_empty();
    let (mut l, mut vides) = (vec![], false);
    for n in nouvelles.iter().filter(|n| propager::engage(mem, n)) {
        if suivi.premiere_fois(&format!("documents:{}:{}", n.id, empreinte(&sans_accents(&format!("{} {}", n.titre, n.resume))))) {
            // Un texte modifié dans le même travail vient d'être relu avec la décision.
            let mut passages = propager::parlent_aussi(mem, n);
            passages.0.retain(|p| !traites.contains(&p.chemin));
            vides |= passages.0.is_empty() && !appliquee(n);
            if !passages.0.is_empty() {
                l.push(f!("« {} » :", "“{}”:", n.titre));
                l.extend(propager::dire(&passages));
            }
        }
    }
    let _ = suivi.enregistrer();
    if !l.is_empty() {
        dire(f!("Ces textes parlent du même sujet et disent peut-être encore autre chose. Lis-les. Si la règle vient d'un humain, corrige toi-même, maintenant, ceux qui ne sont plus vrais ; pour ceux marqués « attend l'accord » seulement, propose le nouveau texte à l'humain, tous en une fois, à la fin de ta réponse. Rien à changer : n'en parle pas.\n{}",
                "These texts are about the same topic and may still say something else. Read them. If the rule comes from a human, fix yourself, now, those that are no longer true; only for those marked “needs approval”, propose the new text to the human, all at once, at the end of your answer. Nothing to change: do not mention it.\n{}", l.join("\n")));
    }
    if a_la_creation && vides && mem.config.documents {
        dire(t!("Aucun texte du même sujet n'a été trouvé. Si cette règle change une habitude, cherche avec d'autres mots ce qui dit encore le contraire.", "No text about the same topic was found. If this rule changes a habit, search with other words for what still says the opposite.").into());
    }
}

fn conclure(suivi: &Suivi, raisons: &[String], s: &mut String) -> Resultat<()> {
    dire_a_l_humain(suivi, raisons, None, s)
}

/// `raisons` relance l'IA. `message` s'affiche à l'humain sans l'arrêter : l'IA peut être celle qui a fait le changement.
fn dire_a_l_humain(suivi: &Suivi, raisons: &[String], message: Option<String>, s: &mut String) -> Resultat<()> {
    let _ = suivi.enregistrer(); // au pire, un rappel se répète
    let mut reponse = serde_json::Map::new();
    if !raisons.is_empty() {
        reponse.insert("decision".into(), json!("block"));
        reponse.insert("reason".into(), json!(raisons.join("\n\n")));
    }
    reponse.extend(message.map(|m| ("systemMessage".to_string(), json!(m))));
    if !reponse.is_empty() {
        *s += &format!("{}\n", Value::Object(reponse));
    }
    Ok(())
}

/// Les fichiers qui disent aux IA quoi faire, ou ce qu'elles ont le droit de lancer.
const REGLES_DES_IA: [&str; 9] = ["AGENTS.md", "CLAUDE.md", "GEMINI.md", ".claude/", ".codex/", ".cursor/", ".gemini/", ".github/copilot-instructions.md", ".mcp.json"];

/// Une consigne ajoutée à ces fichiers vaut pour toutes les conversations suivantes : l'humain doit la voir passer.
fn dire_regles(avant: &Avant, noms: &BTreeSet<String>, suivi: &mut Suivi) -> Option<String> {
    let mut l = vec![];
    for nom in noms.iter().filter(|n| REGLES_DES_IA.iter().any(|r| n == r || r.ends_with('/') && n.starts_with(r))) {
        let neuf = note::lire_texte(&avant.mem.racine.join(nom)).unwrap_or_default();
        let ancien = avant.fichier(nom).unwrap_or_default().replace("\r\n", "\n");
        if ancien == neuf || !suivi.premiere_fois(&format!("regles:{nom}:{}", empreinte(&neuf))) {
            continue;
        }
        let lignes = |t: &str| t.lines().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect::<Vec<_>>();
        let (vieilles, neuves) = (lignes(&ancien), lignes(&neuf));
        let ajoutees: Vec<&String> = neuves.iter().filter(|x| !vieilles.contains(x)).collect();
        let retirees = vieilles.iter().filter(|x| !neuves.contains(x)).count();
        l.push(f!("- {nom} : {} ligne(s) ajoutée(s), {retirees} retirée(s)", "- {nom}: {} line(s) added, {retirees} removed", ajoutees.len()));
        l.extend(ajoutees.iter().take(3).map(|x| format!("  + {}", court(x, 160))));
    }
    (!l.is_empty()).then(|| f!("Les règles données aux IA ont changé. Vérifie que c'est voulu :\n{}", "The rules given to the AIs have changed. Check that it is intended:\n{}", l.join("\n")))
}

fn dire_erreurs(erreurs: &[String], ou: &str) -> Option<String> {
    (!erreurs.is_empty()).then(|| f!("La mémoire a des erreurs{ou}. Corrige-les :\n{}", "The memory has errors{ou}. Fix them:\n{}", quelques(erreurs)))
}

/// « Possible grâce à [[x]] » sans `depend_de` : le changement de x passerait inaperçu.
/// Une note nouvelle peut changer une conclusion qui ne la connaît pas.
/// Au-delà, les notes créées d'un coup viennent d'ailleurs : comparer chacune à toutes les autres prendrait des minutes.
const IMPORT: usize = 30;

fn dire_conclusions(mem: &Memoire, nouvelles: &[&Note], suivi: &mut Suivi) -> Option<String> {
    let mut l = vec![];
    for n in nouvelles.iter().filter(|n| suivi.premiere_fois(&format!("conclusions:{}", n.chemin))) {
        l.extend(propager::conclusions_proches(mem, n).iter().map(|c| f!("- {} : {}", "- {}: {}", c.id, court(&c.resume, 110))));
    }
    l.sort();
    l.dedup();
    l.truncate(3);
    (!l.is_empty()).then(|| f!("Ces conclusions portent sur le même sujet que ta nouvelle note. Relis-les : tiennent-elles encore ? Si l'une s'appuie aussi sur elle, ajoute-la à son « depend_de ». Rien à changer : n'en parle pas.\n{}", "These conclusions are about the same topic as your new note. Read them: do they still hold? If one also relies on it, add it to its “depend_de”. Nothing to change: do not mention it.\n{}", l.join("\n")))
}

/// Une note qui a perdu la moitié de son texte, sans qu'on le retrouve ailleurs : condenser efface des faits sans le dire.
fn dire_reduites(avant: &Avant, modifiees: &[&Note], suivi: &mut Suivi) -> Option<String> {
    let mut l = vec![];
    for n in modifiees.iter().filter(|n| !n.finie()) {
        let Some(ancienne) = avant.note(&n.chemin) else { continue };
        let lignes = |x: &Note| x.texte.lines().map(|l| l.trim().to_string()).filter(|l| l.chars().count() > 20).collect::<Vec<_>>();
        let taille = |l: &[String]| l.iter().map(|x| x.chars().count()).sum::<usize>();
        let (vieilles, neuves) = (lignes(&ancienne), lignes(n));
        if taille(&neuves) * 2 > taille(&vieilles) {
            continue;
        }
        let perdues: Vec<String> = vieilles.iter().filter(|x| !avant.mem.notes.iter().any(|m| m.texte.contains(x.as_str()))).cloned().collect();
        if taille(&perdues) >= 600 && taille(&perdues) * 2 > taille(&vieilles) && suivi.premiere_fois(&format!("reduite:{}:{}", n.chemin, n.empreinte())) {
            l.push(f!("- {} : {} lignes retirées, introuvables ailleurs", "- {}: {} lines removed, found nowhere else", n.chemin, perdues.len()));
        }
    }
    (!l.is_empty()).then(|| f!("Ces notes ont perdu plus de la moitié de leur texte. Compare avec « git diff » : chaque fait encore vrai doit rester, ici ou dans une autre note.\n{}", "These notes lost more than half of their text. Compare with “git diff”: every fact that is still true must remain, here or in another note.\n{}", quelques(&l)))
}

/// Un compte rendu dément rarement une règle avec ses mots : celui qui l'écrit dit lesquelles il touche.
/// Demandé une fois par conversation, à la fin : la liste des règles, longue, y est relue le moins souvent.
fn dire_rendus(mem: &Memoire, rendus: &[&Note], session: &str, suivi: &mut Suivi) -> Option<String> {
    let l: Vec<&Note> = rendus.iter().copied().filter(|n| mem.est_journal(n) && !n.est_objet() && !n.modele_a_remplir()).collect();
    let regles = if l.is_empty() { vec![] } else { recent::a_rapprocher(mem, &l) };
    if regles.is_empty() {
        return None;
    }
    let l: Vec<&str> = l.into_iter().filter(|n| suivi.premiere_fois(&format!("rendu:{session}:{}", n.chemin))).map(|n| n.id.as_str()).collect();
    if l.is_empty() {
        return None;
    }
    let regles = if suivi.premiere_fois(&format!("regles:{session}")) { regles.join("\n") } else {
        t!("Celles déjà montrées dans cette conversation. « memoire a-revoir journal » les redonne.", "Those already shown in this conversation. “memoire stale journal” gives them again.").into()
    };
    Some(f!("{}\nCompte rendu : {}\nRègles en vigueur :\n{regles}", "{}\nReport: {}\nRules in force:\n{regles}", consigne_des_rendus(), l.join(", ")))
}

fn consigne_des_rendus() -> &'static str {
    t!("Quelles règles ce compte rendu touche-t-il, dans leur texte ou dans leur raison, même dit avec d'autres mots ? Ajoute-lui une ligne pour chacune : « Touche [[nom]] : ce qui change, en une phrase ». Aucune : « Aucune règle trouvée. » Si l'humain a changé la règle elle-même, crée plutôt la décision qui la remplace.",
       "Which rules does this report affect, in their text or in their reason, even said with other words? Add one line to it for each: “Affects [[name]]: what changes, in one sentence”. None: “No rule found.” If the human changed the rule itself, create the decision that replaces it instead.")
}

/// Les comptes rendus écrits avant que l'outil ne pose la question, les plus récents d'abord.
fn rendus_a_revoir(mem: &Memoire) -> Vec<&Note> {
    let mut l: Vec<&Note> = mem.notes.iter().filter(|n| mem.est_journal(n) && !n.est_objet() && !n.modele_a_remplir() && !recent::examine(n)).collect();
    l.sort_by(|a, b| recent::date(b).cmp(&recent::date(a)).then_with(|| a.chemin.cmp(&b.chemin)));
    l
}

fn revoir_les_rendus(mem: &Memoire, d: &Demande, s: &mut String) {
    let tous = rendus_a_revoir(mem);
    let l = &tous[..tous.len().min(d.max(10))];
    let regles = recent::a_rapprocher(mem, l);
    let mut lignes = vec![];
    if l.is_empty() || regles.is_empty() {
        lignes.push(t!("Rien à revoir : chaque compte rendu dit quelles règles il touche, ou aucune règle n'est en vigueur.", "Nothing to review: each report says which rules it affects, or no rule is in force.").to_string());
    } else {
        lignes.push(f!("{}\nLis chacun de ces comptes rendus, puis relance la commande ({} restent) :", "{}\nRead each of these reports, then run the command again ({} left):", consigne_des_rendus(), tous.len()));
        lignes.extend(l.iter().map(|n| f!("- {} : {}", "- {}: {}", n.chemin, court(&n.resume, 140))));
        lignes.push(t!("Règles en vigueur :", "Rules in force:").into());
        lignes.extend(regles);
    }
    let donnees: Vec<Value> = l.iter().map(|n| json!({"id": n.id, "chemin": n.chemin})).collect();
    montrer(s, d, json!({"total": tous.len(), "comptes_rendus": donnees}), lignes.join("\n"));
}

fn dire_appuis(mem: &Memoire, notes: &[&Note], suivi: &mut Suivi) -> Option<String> {
    let l: Vec<String> = notes.iter().filter(|n| !n.finie()).flat_map(|n| propager::dependances_ecrites(mem, n).into_iter().map(|x| (n.id.clone(), x)))
        .filter(|(n, x)| suivi.premiere_fois(&format!("appui:{n}:{x}"))).map(|(n, x)| f!("- {n} s'appuie sur [[{x}]]", "- {n} relies on [[{x}]]")).collect();
    (!l.is_empty()).then(|| f!("Ces textes disent dépendre d'une note, sans la déclarer. Si c'est vrai, ajoute-la à « depend_de », pour être prévenu quand elle changera :\n{}", "These texts say they depend on a note, without declaring it. If so, add it to “depend_de”, to be told when it changes:\n{}", quelques(&l)))
}

/// Une proposition veut remplacer une note dont d'autres dépendent : leur fondement tombera avec elle. Dit une seule fois.
fn dire_ebranlees(mem: &Memoire, suivi: &mut Suivi, recente: impl Fn(&Note) -> bool) -> Option<String> {
    let mut l = vec![];
    for ancienne in &mem.notes {
        for nouvelle in mem.remplacantes_proposees(ancienne).filter(|x| recente(x)) {
            // Une décision ou une règle qui cite seulement l'ancienne en vit peut-être aussi. Une simple note, rarement.
            let touchees = mem.entrants(ancienne).iter().map(|e| (e.0 == "depend_de", &mem.notes[e.1])).filter(|(s, n)| *s || propager::engage(mem, n));
            for (sure, n) in touchees.filter(|(_, n)| !n.finie() && n.chemin != nouvelle.chemin) {
                if suivi.premiere_fois(&format!("ebranlee:{}:{}:{}", n.chemin, ancienne.chemin, nouvelle.chemin)) {
                    let dictee = !nouvelle.champs.texte("decide_par").is_empty();
                    l.push(if dictee {
                        let lien = if sure { t!("s'appuie sur", "relies on") } else { t!("cite", "mentions") };
                        f!("- {} {lien} {}, remplacée par {}", "- {} {lien} {}, replaced by {}", n.id, ancienne.id, nouvelle.id)
                    } else if sure {
                        f!("- {} s'appuie sur {}, que {} propose de remplacer", "- {} relies on {}, which {} proposes to replace", n.id, ancienne.id, nouvelle.id)
                    } else {
                        f!("- {} cite {}, que {} propose de remplacer", "- {} mentions {}, which {} proposes to replace", n.id, ancienne.id, nouvelle.id)
                    });
                }
            }
        }
    }
    (!l.is_empty()).then(|| f!("Le fondement de ces notes tombe, ou va peut-être tomber. Relis-les. Si la nouvelle est décidée par un humain, corrige tout de suite les simples notes devenues fausses ; pour le reste, dis-lui en une phrase ce qui ne tiendrait plus :\n{}", "The basis of these notes falls, or may be about to. Read them again. If the new one was decided by a human, fix right away the plain notes that became false; for the rest, tell them in one sentence what would no longer hold:\n{}", quelques(&l)))
}

fn dire_validees(validees: &[String]) -> Option<String> {
    (!validees.is_empty()).then(|| f!("Ceci vient d'être validé, ou modifié après validation. Dis-le à l'humain en une phrase, pour qu'il puisse corriger si ce n'était pas sa demande :\n{}", "This was just approved, or modified after approval. Tell the human in one sentence, so they can correct it if it was not their request:\n{}", quelques(validees)))
}

/// Un mot rattaché au mauvais sens, ou une validation retirée, fausserait tout sans bruit : un humain doit le voir.
fn dire_reglages(avant: &Avant, suivi: &mut Suivi) -> Option<String> {
    let lire = |t: String| -> BTreeMap<String, String> {
        let table: toml::Table = t.parse().unwrap_or_default();
        let mut l = BTreeMap::new();
        let mut noter = |ou: String, v: Option<&toml::Value>| match v {
            Some(toml::Value::Table(t)) => l.extend(t.iter().map(|(k, v)| (format!("{ou}{k}"), v.to_string()))),
            Some(v) => { l.insert(ou.trim_end_matches(" : ").into(), v.to_string()); }
            None => {}
        };
        for cle in ["statuts", "relations", "champs"] {
            noter(f!("{cle} : ", "{cle}: "), table.get(cle));
        }
        for (nom, t) in table.get("types").and_then(|t| t.as_table()).into_iter().flatten() {
            for cle in ["sens", "statuts", "champs", "validation"] {
                noter(f!("type {nom}, {cle} : ", "type {nom}, {cle}: "), t.get(cle));
            }
        }
        noter("dossier ".into(), table.get("dossiers").and_then(|d| d.get("types")));
        noter("validateurs".into(), table.get("verification").and_then(|v| v.get("validateurs")));
        l
    };
    // Un projet qui vient d'adopter l'outil n'a rien d'ancien à comparer.
    let ancien = lire(avant.fichier("memoire.toml")?);
    let nouveau = lire(note::lire_texte(&avant.mem.racine.join("memoire.toml")).ok()?);
    let cles: BTreeSet<&String> = ancien.keys().chain(nouveau.keys()).collect();
    let valeur = |t: &BTreeMap<String, String>, c: &String| t.get(c).cloned().unwrap_or(t!("rien", "nothing").into());
    let l: Vec<String> = cles.into_iter().filter(|c| ancien.get(*c) != nouveau.get(*c))
        .map(|c| f!("- {c} = {}, avant : {}", "- {c} = {}, before: {}", valeur(&nouveau, c), valeur(&ancien, c))).collect();
    (!l.is_empty() && suivi.premiere_fois(&format!("reglages:{}", empreinte(&l.join("\n"))))).then(|| {
        f!("Le sens des mots ou la validation a changé dans memoire.toml, ce qui change tous les contrôles. Montre-le à l'humain :\n{}", "The meaning of the words or the approval rules changed in memoire.toml, which changes every check. Show it to the human:\n{}", quelques(&l))
    })
}

/// Les notes à relire, une seule fois par conversation pour un même changement.
fn dire_doutes(mem: &Memoire, suivi: &mut Suivi, session: &str, concerne: impl Fn(&Note) -> bool) -> Option<String> {
    let mut douteuses = vec![];
    for n in mem.actives().into_iter().filter(|n| !n.finie()) {
        for (nom, amont) in mem.changes(n) {
            if (externe(nom) || concerne(amont)) && suivi.premiere_fois(&format!("doute:{session}:{}:{nom}:{}", n.chemin, version(n, nom, amont))) {
                douteuses.push(f!("- {} dépend de {nom}", "- {} depends on {nom}", n.id));
            }
        }
        for (nom, f) in mem.fonctions_changees(n) {
            if suivi.premiere_fois(&format!("doute:{session}:{}:{nom}:{f}", n.chemin)) {
                douteuses.push(f!("- {} s'appuie sur le code de {nom}", "- {} relies on the code of {nom}", n.id));
            }
        }
    }
    (!douteuses.is_empty()).then(|| f!("Des notes dépendent d'un texte qui vient de changer. Relis chacune, corrige-la si besoin, puis lance « memoire revu <note> » :\n{}", "Some notes depend on a text that just changed. Read each one again, fix it if needed, then run “memoire reviewed <note>”:\n{}", quelques(&douteuses)))
}

/// Les liens restés vers une note supprimée ou renommée.
fn orphelins(mem: &Memoire, disparues: &[Note]) -> Vec<String> {
    let court = |x: &str| sans_accents(x.split('#').next().unwrap().trim().trim_end_matches(".md").rsplit('/').next().unwrap());
    let noms: BTreeSet<String> = disparues.iter().flat_map(|n| [vec![n.id.clone(), n.chemin.clone()], n.aliases()].concat()).map(|x| court(&x)).collect();
    let mut sortie = vec![];
    if noms.is_empty() {
        return sortie;
    }
    for n in mem.actives().into_iter().filter(|n| !renommage::genere(n)) {
        // Un lien Markdown dans un passage d'historique reste tel quel : « verifier » le montre.
        let passe = renommage::passees(mem, n, &n.texte.split('\n').collect::<Vec<_>>());
        let liens = n.liens.iter().filter(|l| !(l.0.ends_with(".md") && passe[l.1 - 1])).map(|l| &l.0);
        let cites = n.relations.iter().flat_map(|r| r.cibles.iter()).chain(liens);
        let perdus: BTreeSet<&String> = cites.filter(|x| !externe(x) && noms.contains(&court(x)) && mem.resoudre(x, Some(n)).is_empty()).collect();
        sortie.extend(perdus.iter().map(|x| {
            // Le même texte sous un seul nouveau nom : on le propose, sans rien écrire.
            let ancienne = disparues.iter().find(|d| [vec![d.id.clone(), d.chemin.clone()], d.aliases()].concat().iter().any(|a| court(a) == court(x)));
            let memes: Vec<&Note> = ancienne.map_or(vec![], |a| mem.notes.iter().filter(|m| !m.est_objet() && m.empreinte() == a.empreinte()).collect());
            match memes[..] {
                [m] => f!("- {} cite « {x} », renommée en « {} »", "- {} cites “{x}”, renamed to “{}”", n.chemin, m.id),
                _ => f!("- {} cite « {x} », supprimée ou renommée", "- {} cites “{x}”, deleted or renamed", n.chemin),
            }
        }));
    }
    sortie
}

/// Met `maj` au jour même quand le texte d'une note a changé sans que sa date suive.
fn tenir_les_dates(avant: &Avant, noms: &BTreeSet<String>) -> Resultat<bool> {
    let (mem, jour) = (avant.mem, date_du_jour());
    let partis = partis(avant, noms);
    let mut ecrit = false;
    for n in noms.iter().filter_map(|c| mem.numero(c)).map(|i| &mem.notes[i]).filter(|n| !mem.est_journal(n) && !n.entete_ouvert() && n.maj() != Some(jour)) {
        // Un CHANGELOG, une page de site ou un fichier d'essai n'est pas une note : l'outil n'y met pas de date.
        let tenue = ["maj", "type", "statut", "resume"].iter().any(|c| n.champs.lire(c).is_some());
        // Une note écrite à la main naît sans date. Un lot importé ou un fichier déplacé, lui, n'est pas d'aujourd'hui.
        let neuve = n.champs.lire("maj").is_none() && n.champs.lire("type").is_some() && noms.len() <= IMPORT && !avant.base.is_empty() && partis.is_empty() && avant.note(&n.chemin).is_none();
        if neuve && inscriptible(mem, n) {
            modifier_entete(&mem.racine.join(&n.chemin), &mem.config.mots, &[("maj", &jour.to_string())])?;
            ecrit = true;
        } else if tenue && let Some(ancien) = avant.note(&n.chemin)
            && inscriptible(mem, n)
            && ancien.champs.lire("maj") == n.champs.lire("maj") && ancien.empreinte_validee() != n.empreinte_validee()
            && !renommage::seuls_les_chemins(&ancien, n, &partis)
        {
            modifier_entete(&mem.racine.join(&n.chemin), &mem.config.mots, &[("maj", &jour.to_string())])?;
            ecrit = true;
        }
    }
    Ok(ecrit)
}

fn quelques(lignes: &[String]) -> String {
    let reste = if lignes.len() > 8 { f!("\n({} autres : memoire verifier)", "\n({} others: memoire check)", lignes.len() - 8) } else { String::new() };
    lignes[..lignes.len().min(8)].join("\n") + &reste
}

/// Les fichiers changés depuis le dernier contrôle, même déjà enregistrés dans Git, et le commit auquel les comparer.
fn depuis_la_derniere_fois(mem: &Memoire) -> Resultat<(BTreeSet<String>, String, String, Suivi)> {
    let r = &mem.racine;
    let mut noms: BTreeSet<String> = noms_changes(r, &["HEAD"])?.into_iter().collect();
    noms.extend(noms_nouveaux(r)?);
    let tete = git(r, &["rev-parse", "HEAD"])?.trim().to_string();
    let mut suivi = Suivi::lire(Path::new(git(r, &["rev-parse", "--absolute-git-dir"])?.trim()).join("memoire-rappels.json"));
    let vue = suivi.derniere_tete(&tete).and_then(|vue| git(r, &["merge-base", &vue, "HEAD"]).ok()).map(|b| b.trim().to_string());
    // Les commits faits ici depuis le dernier contrôle, ou depuis un jour la première fois, et ceux qui ne sont pas encore envoyés.
    let recents = match &vue {
        Some(b) => git(r, &["rev-list", &format!("{b}..HEAD")]),
        None => git(r, &["rev-list", "--since=1.day", "HEAD"]),
    }?;
    let en_attente = git(r, &["rev-list", "@{upstream}..HEAD"]).unwrap_or_default(); // vide pour une branche sans suivi distant
    let ici = faits_ici(r);
    let siens: Vec<&str> = recents.lines().chain(en_attente.lines()).filter(|c| ici.contains(*c)).collect();
    if !siens.is_empty() {
        let lus = git(r, &[&["show", "--name-only", "--no-renames", "--relative", "--format="], &siens[..]].concat())?;
        noms.extend(lus.lines().filter(|l| !l.is_empty()).map(str::to_string));
    }
    let base = vue.or_else(|| {
        let premier = siens.last()?; // rev-list va du plus récent au plus ancien
        Some(git(r, &["rev-parse", "--verify", "-q", &format!("{premier}^")]).map_or(String::new(), |b| b.trim().into()))
    }).unwrap_or(tete);
    Ok((noms, base, git(r, &["rev-parse", "--show-prefix"])?.trim().to_string(), suivi))
}

/// Les commits faits dans cette copie, d'après le journal que Git y tient. Ceux reçus d'ailleurs ont été contrôlés chez leur auteur,
/// et un nom ne suffit pas à les reconnaître : une même personne travaille avec plusieurs IA ou plusieurs machines.
/// Le tout premier commit d'un dépôt sert de point de départ : il ne change rien.
fn faits_ici(racine: &Path) -> HashSet<String> {
    let actions = ["commit", "cherry-pick", "revert", "am", "rebase (pick)", "rebase (reword)", "rebase (squash)", "rebase (fixup)", "rebase (edit)", "rebase (continue)"];
    let journal = git(racine, &["log", "-g", "--format=%H %gs", "HEAD"]).unwrap_or_default();
    journal.lines().filter_map(|l| l.split_once(' ')).filter(|(_, quoi)| !quoi.starts_with("commit (initial)") && actions.iter().any(|a| quoi.starts_with(a)))
        .map(|(c, _)| c.to_string()).collect()
}

/// Note dans `relu_avec` la version de chaque note dont une autre dépend, quand personne ne l'a encore fait.
/// Si seule la note en amont a changé, on retient sa version d'avant : le changement reste ainsi visible.
fn retenir_versions(avant: &Avant, noms: &BTreeSet<String>) -> Resultat<bool> {
    let mem = avant.mem;
    let dernier_commit = Avant { mem, base: "HEAD".into(), prefixe: avant.prefixe.clone() };
    let mut en_cours = noms_changes(&mem.racine, &["HEAD"]).unwrap_or_default();
    en_cours.extend(noms_nouveaux(&mem.racine).unwrap_or_default());
    // Une note écrite ou enregistrée après un changement en tient compte. Sinon, on compare à ce qu'elle connaissait.
    let connu = |n: &Note, amont: &str| match () {
        _ if !noms.contains(amont) || en_cours.contains(&n.chemin) => None,
        _ if noms.contains(&n.chemin) => Some(&dernier_commit),
        _ => Some(avant),
    };
    let mut ecrit = false;
    for n in mem.actives().into_iter().filter(|n| !n.finie()) {
        let deja = n.relu_avec();
        let mut connues = vec![];
        let mut nouvelle = false;
        let mut jamais = n.jamais_relu();
        // Une dépendance déjà là avant ce travail a pu être relue sans que l'outil le sache : il n'invente rien.
        // Une note restée telle quelle avait déjà toutes ses dépendances : inutile de demander à Git.
        let anciennes: Option<Vec<String>> = noms.contains(&n.chemin)
            .then(|| avant.note(&n.chemin).map_or(vec![], |a| a.relation("depend_de").map(|x| cle_relue(x)).collect()));
        for nom in n.relation("depend_de") {
            if let Some(x) = deja.iter().find(|x| x.0 == cle_relue(nom)) {
                connues.push(x.clone());
            } else if let Some(amont) = mem.amont(n, nom).filter(|a| a_change(n, nom, a).is_none()) {
                let ancienne = connu(n, amont.fichier()).filter(|_| !externe(nom))
                    .and_then(|v| v.amont(amont).or_else(|| dernier_commit.amont(amont)));
                connues.push((cle_relue(nom), version(n, nom, ancienne.as_ref().unwrap_or(amont))));
                if anciennes.as_ref().is_some_and(|a| !a.contains(&cle_relue(nom))) && !jamais.contains(&cle_relue(nom)) && !avant.base.is_empty() {
                    jamais.push(cle_relue(nom));
                }
                nouvelle = true;
            }
        }
        for (nom, f) in mem.fonctions(n) {
            if let Some(x) = deja.iter().find(|x| x.0 == nom) {
                connues.push(x.clone());
            } else if let Ok(actuelle) = f {
                // Le code a changé sans que la note bouge : on retient la fonction d'avant.
                let (fichier, fonction) = nom.split_once('#').unwrap();
                let ancienne = connu(n, &normaliser(fichier)).and_then(|v| v.fichier(fichier).or_else(|| dernier_commit.fichier(fichier)))
                    .and_then(|t| fonction::trouver(fichier, &t, fonction).ok()).map(|f| f.empreinte);
                connues.push((nom, ancienne.unwrap_or(actuelle)));
                nouvelle = true;
            }
        }
        if nouvelle && inscriptible(mem, n) {
            modifier_entete(&mem.racine.join(&n.chemin), &mem.config.mots, &[("relu_avec", &liste_relu(&connues)), ("jamais_relu", &liste_noms(jamais.into_iter()))])?;
            ecrit = true;
        }
    }
    Ok(ecrit)
}

/// Les fichiers qui étaient là avant et qui n'y sont plus, avec leur nouveau chemin s'il se retrouve.
fn partis(avant: &Avant, noms: &BTreeSet<String>) -> Vec<Parti> {
    let racine = &avant.mem.racine;
    let la = |n: &str| std::fs::symlink_metadata(racine.join(n)).is_ok();
    if noms.iter().all(|n| la(n)) {
        return vec![];
    }
    // Un fichier créé puis déplacé depuis le dernier contrôle n'est connu que du dernier commit.
    let liste: String = ["HEAD", &avant.base].iter().filter(|r| !r.is_empty()).filter_map(|r| git(racine, &["ls-tree", "-r", r]).ok()).collect();
    let connus: HashMap<&str, &str> = liste.lines().filter_map(|l| l.split_once('\t')).filter_map(|(infos, nom)| Some((nom, infos.split(' ').nth(2)?))).collect();
    let anciens: Vec<(String, String)> = noms.iter().filter(|n| !la(n) && !n.starts_with("index/")).filter_map(|n| Some((n.clone(), connus.get(n.as_str())?.to_string()))).collect();
    let nouveaux: Vec<&str> = noms.iter().map(String::as_str).filter(|n| la(n) && !connus.contains_key(n) && racine.join(n).is_file()).collect();
    let mut contenus = vec![];
    for paquet in nouveaux.chunks(50) {
        if let Ok(l) = git(racine, &[&["hash-object", "--"], paquet].concat()) {
            // Deux fichiers vides, ou presque, se ressemblent sans être le même : leur contenu ne prouve rien.
            let parlant = |n: &str| std::fs::read(racine.join(n)).is_ok_and(|o| o.iter().filter(|x| !x.is_ascii_whitespace()).count() >= 10);
            contenus.extend(paquet.iter().zip(l.lines()).map(|(n, h)| (n.to_string(), if parlant(n) { h.to_string() } else { String::new() })));
        }
    }
    renommage::associer(&anciens, &contenus)
}

/// ETAT.md se corrige comme une note. Les règles du projet se lisent seulement : un humain les valide.
fn hors_notes(mem: &Memoire) -> Vec<Note> {
    ["ETAT.md", "AGENTS.md", "CLAUDE.md", "README.md"].iter().filter_map(|n| Note::analyser(&mem.racine, n.to_string(), &mem.config.mots).ok()).collect()
}

/// Une note que le contrôle de fin peut compléter sans l'abîmer. `verifier` dit pourquoi les autres ne le sont pas.
fn inscriptible(mem: &Memoire, n: &Note) -> bool {
    note::cles_en_double(&n.texte).is_empty() && !note::pas_en_utf8(&mem.racine.join(&n.chemin))
}

/// Une note que l'outil peut corriger sans défaire l'accord de l'humain.
fn libre(mem: &Memoire, n: &Note) -> bool {
    let humaine = mem.config.genre(&n.genre()).is_some_and(|g| g.humain) && n.statut() == "valide";
    // Un statut inconnu veut peut-être dire « figée ».
    let connu = n.statut().is_empty() || STATUTS.contains(&n.statut());
    connu && !["AGENTS.md", "CLAUDE.md", "README.md"].contains(&n.chemin.as_str()) && (!humaine || n.champs.texte("texte_valide") == n.empreinte_validee())
}

/// Corrige dans les notes le chemin d'un fichier renommé, quand il n'y a aucun doute. Rend les notes écrites, ce qui a été fait et ce qui reste à voir.
fn suivre_renommages(avant: &Avant, noms: &BTreeSet<String>) -> Resultat<(BTreeSet<String>, Vec<String>, Vec<String>)> {
    let mem = avant.mem;
    let trouvees = renommage::citations(mem, &partis(avant, noms), &hors_notes(mem), |n| libre(mem, n));
    let mut par_note: BTreeMap<&str, Vec<&renommage::Citation>> = BTreeMap::new();
    for c in trouvees.iter().filter(|c| c.corrigee.is_some()) {
        par_note.entry(&c.chemin).or_default().push(c);
    }
    let restent: Vec<String> = trouvees.iter().filter(|c| c.corrigee.is_none() && !c.passe).map(|c| format!("- {}:{} {}", c.chemin, c.ligne, c.dire())).collect();
    if par_note.is_empty() {
        return Ok((BTreeSet::new(), vec![], restent));
    }
    // Une note que l'outil abîmerait en l'écrivant reste telle quelle : ses citations sont à corriger à la main.
    let refusees: Vec<&str> = par_note.keys().copied().filter(|c| note::pas_en_utf8(&mem.racine.join(c))).collect();
    let restent: Vec<String> = refusees.iter().flat_map(|c| &par_note[c]).map(|c| format!("- {}:{} {}", c.chemin, c.ligne, c.dire())).chain(restent).collect();
    par_note.retain(|c, _| !refusees.contains(c));
    if par_note.is_empty() {
        return Ok((BTreeSet::new(), vec![], restent));
    }
    for (chemin, citations) in &par_note {
        let lignes: Vec<(usize, &str, &str)> = citations.iter().map(|c| (c.ligne, c.avant.as_str(), c.corrigee.as_deref().unwrap())).collect();
        note::modifier_lignes(&mem.racine.join(chemin), &lignes)?;
    }
    // Un chemin corrigé ne change pas le sens : la validation tient, et les notes qui en dépendent restent relues.
    let apres = Memoire::ouvrir(&mem.racine)?;
    for n in apres.notes.iter().filter(|n| !n.est_objet()) {
        let Some(ancien) = mem.numero(&n.chemin).map(|i| &mem.notes[i]) else { continue };
        let mut champs = vec![];
        if par_note.contains_key(n.chemin.as_str()) && !ancien.champs.texte("texte_valide").is_empty() && ancien.champs.texte("texte_valide") == ancien.empreinte_validee() {
            champs.push(("texte_valide", n.empreinte_validee()));
        }
        let mut relues = n.relu_avec();
        let mut jamais = n.champs.liste("jamais_relu");
        for (vieux, neuf) in ancien.relation("depend_de").zip(n.relation("depend_de")) {
            jamais.iter_mut().filter(|j| **j == cle_relue(vieux)).for_each(|j| *j = cle_relue(neuf));
            let Some(r) = relues.iter_mut().find(|r| r.0 == cle_relue(vieux)) else { continue };
            r.0 = cle_relue(neuf);
            if let (Some(a), Some(b)) = (mem.amont(ancien, vieux), apres.amont(n, neuf))
                && par_note.contains_key(b.fichier()) && version(ancien, vieux, a) == r.1
            {
                r.1 = version(n, neuf, b);
            }
        }
        if relues != n.relu_avec() {
            champs.push(("relu_avec", liste_relu(&relues)));
        }
        if jamais != n.champs.liste("jamais_relu") {
            champs.push(("jamais_relu", liste_noms(jamais.into_iter())));
        }
        if !champs.is_empty() && inscriptible(&apres, n) {
            let champs: Vec<(&str, &str)> = champs.iter().map(|(c, v)| (*c, v.as_str())).collect();
            modifier_entete(&apres.racine.join(&n.chemin), &apres.config.mots, &champs)?;
        }
    }
    let faits = trouvees.iter().filter(|c| c.corrigee.is_some() && !refusees.contains(&c.chemin.as_str())).map(|c| f!("- {}:{} : {} devient {}", "- {}:{}: {} becomes {}", c.chemin, c.ligne, c.ancien, if c.ancien == c.nouveau { t!("lien refait depuis son nouveau dossier", "link redone from its new folder") } else { &c.nouveau })).collect();
    Ok((par_note.keys().map(|c| c.to_string()).collect(), faits, restent))
}

/// Les notes dont une preuve est un fichier entier qui vient d'être modifié, sans qu'elles le soient.
fn preuves_modifiees(avant: &Avant, noms: &BTreeSet<String>) -> Vec<(String, String)> {
    let mem = avant.mem;
    let mut en_cours = noms_changes(&mem.racine, &["HEAD"]).unwrap_or_default();
    en_cours.extend(noms_nouveaux(&mem.racine).unwrap_or_default());
    // Une note écrite avec la preuve, ou après elle, en tient compte.
    let connu = |n: &Note, p: &String| if en_cours.contains(p) { en_cours.contains(&n.chemin) } else { noms.contains(&n.chemin) };
    mem.temoins(noms).into_iter().filter(|n| !n.finie()).flat_map(|n| {
        renommage::preuves_entieres(n).into_iter().filter(|p| noms.contains(p) && !connu(n, p) && mem.racine.join(p).is_file() && avant.fichier(p).is_some())
            .map(|p| (n.chemin.clone(), p)).collect::<Vec<_>>()
    }).collect()
}

/// Ce qui a déjà été dit sur cette machine, gardé dans le dossier de Git : un rappel ne se répète pas.
struct Suivi {
    fichier: PathBuf,
    cles: Vec<String>,
}

impl Suivi {
    fn lire(fichier: PathBuf) -> Suivi {
        let cles = std::fs::read_to_string(&fichier).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        Suivi { fichier, cles }
    }

    /// Celui du projet, gardé dans son dossier Git. Sans Git, rien n'est retenu ici.
    fn du_projet(mem: &Memoire) -> Suivi {
        let dossier = git(&mem.racine, &["rev-parse", "--absolute-git-dir"]).map(|x| x.trim().to_string());
        Suivi::lire(dossier.map_or(PathBuf::new(), |d| Path::new(&d).join("memoire-rappels.json")))
    }

    /// Vrai la première fois qu'on voit cette clé.
    fn premiere_fois(&mut self, cle: &str) -> bool {
        let nouvelle = !self.cles.iter().any(|x| x == cle);
        if nouvelle {
            self.cles.push(cle.into());
        }
        nouvelle
    }

    /// Rend le commit vu au dernier contrôle, et le remplace par celui-ci.
    fn derniere_tete(&mut self, tete: &str) -> Option<String> {
        let vue = self.cles.iter().position(|x| x.starts_with("tete:")).map(|i| self.cles.remove(i)[5..].to_string());
        self.cles.push(format!("tete:{tete}"));
        vue
    }

    fn enregistrer(&self) -> Resultat<()> {
        let garde = &self.cles[self.cles.len().saturating_sub(1000)..];
        std::fs::write(&self.fichier, json!(garde).to_string()).map_err(|e| f!("{} : {e}", "{}: {e}", self.fichier.display()))
    }
}

/// Les projets reliés, plus largement lus que cette couche, où quelque chose a été écrit sans être enregistré dans Git.
fn ecritures_plus_bas(mem: &Memoire) -> Resultat<Vec<String>> {
    let ouvert_a_d_autres = |c: &Config| c.acces.is_empty() || c.acces.iter().any(|x| !mem.config.acces.contains(x));
    let mut sortie = vec![];
    for p in mem.projets()? {
        if let Some(c) = p.present()
            && p.config(c).map_or(true, |x| ouvert_a_d_autres(&x))
            && git(c, &["status", "--porcelain", "--", "."]).is_ok_and(|x| !x.trim().is_empty())
        {
            sortie.push(p.nom.clone());
        }
    }
    Ok(sortie)
}
