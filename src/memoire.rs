//! L'ensemble des notes : configuration, noms, liens, recherche, contrôles.

use crate::couche::*;
use crate::note::*;
use crate::objet;
use crate::texte::*;
use chrono::NaiveDate;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

type Resultat<T> = Result<T, String>;

pub const STATUTS: [&str; 5] = ["propose", "valide", "remplace", "ouvert", "clos"];
const NIVEAUX: [(&str, i64); 3] = [("sur", 30), ("equilibre", 90), ("econome", 0)];
/// Jamais des notes, à tout niveau du projet.
const TOUJOURS_IGNORES: [&str; 1] = ["node_modules"];
const HORS_NOTES: [&str; 5] = ["AGENTS.md", "CLAUDE.md", "GEMINI.md", "ETAT.md", "README.md"];
const DEFAUTS: &str = r#"
relations = ["depend_de", "remplace", "contredit"]
[projet]
nom = ""
resume = ""
acces = []
[dossiers]
ignores = ["index", "outils", "node_modules"]
journal = ["journal"]
[budgets]
agents = 1200
etat = 800
page = 2000
note = 4000
resultats = 6
[controles]
liens_casses = "erreur"
[vocabulaire]
exclus = []
[verification]
niveau = "econome"
validateurs = []
[types.regle]
dossier = "regles"
validation = "humain"
fraicheur = 0
[types.decision]
dossier = "decisions"
validation = "humain"
fraicheur = 0
[types.question]
dossier = "questions"
validation = "ia"
fraicheur = 0
[types.methode]
dossier = "methodes"
validation = "humain"
fraicheur = 0
[types.note]
dossier = "notes"
validation = "ia"
"#;

pub struct Genre {
    pub nom: String,
    pub dossier: String,
    pub humain: bool,
    pub fraicheur: Option<i64>,
}

pub struct Config {
    table: toml::Table,
    pub nom: String,
    pub resume: String,
    pub ignores: Vec<String>,
    pub journal: Vec<String>,
    pub relations: Vec<String>,
    pub types: Vec<Genre>,
    pub validateurs: Vec<String>,
    pub liens_casses: String,
    pub acces: Vec<String>,
    pub exclus: Vec<String>,
    pub jours: i64,
    pub objets: Vec<objet::Regle>,
}

pub fn textes(v: Option<&toml::Value>) -> Vec<String> {
    v.and_then(|v| v.as_array()).into_iter().flatten().filter_map(|x| x.as_str().map(str::to_string)).collect()
}

impl Config {
    pub fn charger(racine: &Path) -> Resultat<Config> {
        let mut table: toml::Table = DEFAUTS.parse().unwrap();
        let fichier = racine.join("memoire.toml");
        if fichier.exists() {
            let lu: toml::Table = lire_texte(&fichier)?.parse().map_err(|e| format!("memoire.toml est illisible : {e}"))?;
            for (cle, valeur) in lu {
                match (table.get_mut(&cle), valeur) {
                    (Some(toml::Value::Table(t)), toml::Value::Table(v)) => {
                        for (k, x) in v {
                            // un type déclaré complète les types de départ
                            match (t.get_mut(&k), x) {
                                (Some(toml::Value::Table(a)), toml::Value::Table(b)) if cle == "types" => a.extend(b),
                                (_, x) => {
                                    t.insert(k, x);
                                }
                            }
                        }
                    }
                    (_, valeur) => {
                        table.insert(cle, valeur);
                    }
                }
            }
        }
        let champ = |a: &str, b: &str| table.get(a).and_then(|t| t.get(b));
        let texte = |a: &str, b: &str| champ(a, b).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let niveau = texte("verification", "niveau");
        let Some(jours) = NIVEAUX.iter().find(|n| n.0 == niveau).map(|n| n.1) else {
            return Err("memoire.toml : niveau de vérification inconnu, choisis sur, equilibre, econome".into());
        };
        for (nom, t) in table["types"].as_table().into_iter().flatten() {
            if let Some(v) = t.get("validation").filter(|v| !["humain", "ia"].contains(&v.as_str().unwrap_or(""))) {
                return Err(format!("memoire.toml : validation = {v} inconnue pour le type {nom}, choisis humain ou ia"));
            }
        }
        let genre = |(nom, t): (&String, &toml::Value)| Genre {
            nom: nom.clone(),
            dossier: t.get("dossier").and_then(|v| v.as_str()).unwrap_or("notes").into(),
            humain: t.get("validation").and_then(|v| v.as_str()) == Some("humain"),
            fraicheur: t.get("fraicheur").and_then(|v| v.as_integer()),
        };
        let mut nom = texte("projet", "nom");
        if nom.is_empty() {
            nom = racine.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        }
        let objets = table.get("objets").map(|v| v.as_array().cloned().unwrap_or(vec![v.clone()])).unwrap_or_default().iter()
            .map(objet::Regle::lire).collect::<Resultat<Vec<_>>>().map_err(|e| format!("memoire.toml : {e}"))?;
        let config = Config {
            objets,
            nom,
            resume: texte("projet", "resume"),
            ignores: textes(champ("dossiers", "ignores")),
            journal: textes(champ("dossiers", "journal")),
            relations: textes(table.get("relations")),
            types: table["types"].as_table().into_iter().flatten().map(genre).collect(),
            validateurs: textes(champ("verification", "validateurs")),
            liens_casses: texte("controles", "liens_casses"),
            jours,
            acces: textes(champ("projet", "acces")),
            exclus: textes(champ("vocabulaire", "exclus")),
            table,
        };
        if let Some(r) = config.objets.iter().find(|r| config.genre(r.genre()).is_none()) {
            return Err(format!("memoire.toml : [[objets]] emploie le type « {} », qui n'est pas déclaré", r.genre()));
        }
        if config.projets(racine).iter().any(|p| p.nom.is_empty()) {
            return Err("memoire.toml : chaque [[projets]] doit avoir un nom".into());
        }
        Ok(config)
    }

    pub fn budget(&self, nom: &str) -> usize {
        self.table["budgets"].get(nom).and_then(|v| v.as_integer()).unwrap_or(0) as usize
    }

    pub fn genre(&self, nom: &str) -> Option<&Genre> {
        self.types.iter().find(|t| t.nom == nom)
    }

    /// Les projets que ce fichier relie, sans ceux des couches intermédiaires.
    pub fn projets(&self, racine: &Path) -> Vec<Projet> {
        self.table.get("projets").and_then(|v| v.as_array()).into_iter().flatten().map(|t| Projet::lire(t, racine)).collect()
    }

    pub fn section(&self, nom: &str) -> impl Iterator<Item = (&String, &toml::Value)> {
        self.table.get(nom).and_then(|v| v.as_table()).into_iter().flatten()
    }
}

pub fn trouver_racine(depart: &Path) -> Resultat<PathBuf> {
    depart.ancestors().find(|d| d.join("memoire.toml").exists()).map(Path::to_path_buf)
        .ok_or_else(|| "Aucun memoire.toml ici ni au-dessus. Lance d'abord : installer <dossier>".into())
}

fn fichiers(dossier: &Path, prefixe: &str, ignores: &[String], sortie: &mut Vec<String>) -> Resultat<()> {
    let lus = fs::read_dir(dossier).map_err(|e| format!("{} : {e}", dossier.display()))?;
    let mut entrees: Vec<(String, fs::DirEntry)> =
        lus.flatten().filter_map(|e| e.file_name().into_string().ok().map(|n| (n, e))).collect();
    entrees.sort_by(|a, b| a.0.cmp(&b.0));
    for (nom, e) in &entrees {
        if nom.ends_with(".md") && !(prefixe.is_empty() && HORS_NOTES.contains(&nom.as_str())) && e.path().is_file() {
            sortie.push(format!("{prefixe}{nom}"));
        }
    }
    for (nom, e) in &entrees {
        let rel = format!("{prefixe}{nom}");
        if !nom.starts_with('.') && !ignores.contains(&rel) && !TOUJOURS_IGNORES.contains(&nom.as_str()) && e.file_type().is_ok_and(|t| t.is_dir()) {
            fichiers(&e.path(), &format!("{rel}/"), ignores, sortie)?;
        }
    }
    Ok(())
}

/// Applique `f` à chaque élément sur tous les cœurs, en gardant l'ordre.
fn en_parallele<T: Sync, R: Send>(elements: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let coeurs = std::thread::available_parallelism().map_or(1, |n| n.get());
    let part = elements.len().div_ceil(coeurs).max(64);
    std::thread::scope(|s| {
        let fils: Vec<_> = elements.chunks(part).map(|c| s.spawn(|| c.iter().map(&f).collect::<Vec<R>>())).collect();
        fils.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}

/// Un lien reçu : la relation, le numéro de la note qui cite et la ligne.
pub type Entrant = (String, usize, usize);

pub struct Memoire {
    pub racine: PathBuf,
    pub config: Config,
    /// Les notes, puis les objets.
    pub notes: Vec<Note>,
    premier_objet: usize,
    par_chemin: HashMap<String, usize>,
    par_nom: HashMap<String, Vec<usize>>,
    noms: Vec<String>,
    entrants: OnceLock<Vec<Vec<Entrant>>>,
    projets: OnceLock<Resultat<Vec<Projet>>>,
    doutes: OnceLock<Vec<Option<String>>>,
    /// Noms des Markdown présents dans le projet, mais hors de la mémoire.
    hors_memoire: OnceLock<HashSet<String>>,
}

pub struct Trouvaille {
    pub note: usize,
    pub ligne: usize,
    pub section: String,
    pub extrait: String,
    /// Lignes d'autres sections qui répondent aussi bien.
    pub aussi: Vec<usize>,
}

pub struct Reponse {
    pub total: usize,
    pub absents: Vec<(String, Vec<String>)>,
    /// Mots présents seulement dans des notes écartées par défaut : journal, notes remplacées.
    pub ecartes: Vec<String>,
    /// Mots présents seulement dans des notes d'un autre type que celui demandé.
    pub autre_type: Vec<String>,
    pub resultats: Vec<Trouvaille>,
}

pub struct Constat {
    pub erreur: bool,
    pub ou: String,
    pub message: String,
}

impl Constat {
    pub fn niveau(&self) -> &'static str {
        if self.erreur { "erreur" } else { "avertissement" }
    }
}

pub fn externe(nom: &str) -> bool {
    nom.split('#').next().unwrap().contains(':') && !nom.starts_with("http")
}

/// L'empreinte de ce dont dépend un lien : un seul passage pour `[[suites#Théorème 2.4]]`, sinon toute la note.
pub fn version(nom: &str, amont: &Note) -> String {
    match nom.split_once('#').and_then(|x| amont.passage(x.1)) {
        Some(p) => empreinte(&amont.lignes(p.ligne, p.fin)),
        None => amont.empreinte(),
    }
}

/// Le nom d'un lien, écrit de façon à tenir entre guillemets dans `relu_avec`.
pub fn cle_relue(nom: &str) -> String {
    nom.replace('"', "'")
}

/// Dit quand `amont` a changé depuis que `n` a été relue. L'empreinte fait foi ; sans elle, on compare les dates.
pub fn a_change(n: &Note, nom: &str, amont: &Note) -> Option<String> {
    let cle = cle_relue(nom);
    if let Some((_, connue)) = n.relu_avec().into_iter().find(|x| x.0 == cle) {
        return (connue != version(nom, amont)).then(|| "depuis sa dernière relecture".into());
    }
    match (amont.maj(), n.vue()) {
        (Some(maj), Some(vue)) if maj > vue => Some(format!("le {maj}")),
        _ => None,
    }
}

pub fn normaliser(chemin: &str) -> String {
    let mut parts: Vec<&str> = vec![];
    for p in chemin.split('/') {
        match p {
            "" | "." => {}
            ".." if parts.last().is_some_and(|x| *x != "..") => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    parts.join("/")
}

pub fn parent(chemin: &str) -> &str {
    chemin.rsplit_once('/').map_or("", |x| x.0)
}

fn quelques_noms(noms: &[&str]) -> String {
    let reste = if noms.len() > 5 { format!(" et {} autres", noms.len() - 5) } else { String::new() };
    noms[..noms.len().min(5)].join(", ") + &reste
}

impl Memoire {
    pub fn ouvrir(racine: &Path) -> Resultat<Memoire> {
        let racine = absolu(racine);
        let config = Config::charger(&racine)?;
        let mut chemins = vec![];
        fichiers(&racine, "", &config.ignores, &mut chemins)?;
        let lus = en_parallele(&chemins, |c| {
            let mut n = Note::analyser(&racine, c.clone(), &config.relations)?;
            let objets = objet::extraire(&mut n, &config.objets);
            Ok((n, objets))
        }).into_iter().collect::<Resultat<Vec<(Note, Vec<Note>)>>>()?;
        let (mut notes, objets): (Vec<Note>, Vec<Vec<Note>>) = lus.into_iter().unzip();
        let objets: Vec<Note> = objets.into_iter().flatten().collect();
        if !objets.is_empty() {
            // `[[registre|D-012]]` et `registre#D-012` désignent la ligne, pas tout le registre.
            let connus: HashMap<String, &str> = objets.iter().map(|o| (sans_accents(&o.id), o.id.as_str())).collect();
            for n in &mut notes {
                for (relation, noms) in &mut n.relations {
                    let bruts = n.champs.liste(relation);
                    if bruts.len() == noms.len() {
                        for (nom, brut) in noms.iter_mut().zip(bruts) {
                            let precis = brut.rsplit(['|', '#']).next().unwrap_or("").trim_matches(['[', ']', ' ', '"', '\'']);
                            if let Some(id) = connus.get(&sans_accents(precis)) {
                                *nom = id.to_string();
                            }
                        }
                    }
                }
            }
        }
        let premier_objet = notes.len();
        notes.extend(objets);
        let mut par_nom: HashMap<String, Vec<usize>> = HashMap::new();
        let mut noms = vec![];
        for (i, n) in notes.iter().enumerate() {
            let mut siens = vec![n.id.clone()];
            siens.extend(n.chemin.rsplit('/').next().unwrap().strip_suffix(".md").map(str::to_string));
            siens.extend(n.aliases());
            siens.extend(Some(n.champs.texte("id")).filter(|x| !x.is_empty() && !n.est_objet()));
            let siens: BTreeSet<String> = siens.iter().map(|x| sans_accents(x)).collect();
            for nom in siens {
                par_nom.entry(nom.clone()).or_insert_with(|| { noms.push(nom); vec![] }).push(i);
            }
        }
        let par_chemin = notes.iter().enumerate().map(|(i, n)| (n.chemin.clone(), i)).collect();
        Ok(Memoire { racine, config, notes, premier_objet, par_chemin, par_nom, noms, entrants: OnceLock::new(), projets: OnceLock::new(), doutes: OnceLock::new(), hors_memoire: OnceLock::new() })
    }

    pub fn projets(&self) -> Resultat<&[Projet]> {
        self.projets.get_or_init(|| relies(&self.racine, &self.config)).as_ref().map(Vec::as_slice).map_err(Clone::clone)
    }

    pub fn numero(&self, chemin: &str) -> Option<usize> {
        self.par_chemin.get(chemin).copied()
    }

    /// Comme Obsidian : nom de fichier, alias, ou fin de chemin si le nom est ambigu.
    pub fn resoudre(&self, nom: &str, depuis: Option<&Note>) -> Vec<usize> {
        let mut nom = nom.split('#').next().unwrap().trim();
        if let Some(court) = nom.strip_suffix(".md") {
            if let Some(n) = depuis
                && let Some(i) = self.numero(&normaliser(&format!("{}/{nom}", parent(&n.chemin))))
            {
                return vec![i];
            }
            if let Some(i) = self.numero(nom) {
                return vec![i];
            }
            // Un chemin exact vers un fichier hors de la mémoire ne désigne pas une autre note du même nom.
            if nom.contains('/') && depuis.is_some_and(|n| self.racine.join(parent(&n.chemin)).join(nom).is_file()) {
                return vec![];
            }
            nom = court;
        }
        let nom = sans_accents(nom.trim_start_matches(['.', '/']));
        let connus = |x: &str| self.par_nom.get(x).cloned().unwrap_or_default();
        if let Some((_, dernier)) = nom.rsplit_once('/') {
            let fin = format!("/{nom}.md");
            return connus(dernier).into_iter()
                .filter(|i| format!("/{}", sans_accents(&self.notes[*i].chemin)).ends_with(&fin)).collect();
        }
        let trouves = connus(&nom);
        let exacts: Vec<usize> = trouves.iter().copied().filter(|i| sans_accents(&self.notes[*i].id) == nom).collect();
        if exacts.is_empty() { trouves } else { exacts }
    }

    pub fn une(&self, nom: &str) -> Resultat<&Note> {
        if let Some((_, objet)) = nom.split_once('#')
            && let [i] = self.resoudre(objet, None)[..]
            && self.notes[i].est_objet()
        {
            return Ok(&self.notes[i]);
        }
        let trouves = self.resoudre(nom.split('#').next().unwrap(), None);
        match trouves[..] {
            [i] => Ok(&self.notes[i]),
            [] => {
                let p = proches(&sans_accents(nom), &self.noms, 3, 0.6);
                let aide = if p.is_empty() { String::new() } else { format!(" Noms proches : {}.", p.join(", ")) };
                Err(format!("Aucune note « {nom} ».{aide} Essaie : chercher {nom}"))
            }
            _ => {
                let c: Vec<&str> = trouves.iter().take(8).map(|i| self.notes[*i].chemin.as_str()).collect();
                Err(format!("« {nom} » est ambigu : {}", c.join(", ")))
            }
        }
    }

    pub fn entrants(&self, n: &Note) -> &[Entrant] {
        let tous = self.entrants.get_or_init(|| {
            let mut sortie: Vec<Vec<Entrant>> = self.notes.iter().map(|_| vec![]).collect();
            for (i, note) in self.notes.iter().enumerate() {
                let mut vues = HashSet::new();
                for (relation, noms) in &note.relations {
                    for nom in noms {
                        if let Some(c) = self.resoudre(nom, Some(note)).first() {
                            sortie[*c].push((relation.clone(), i, 1));
                            vues.insert(*c);
                        }
                    }
                }
                for (nom, ligne) in &note.liens {
                    if let Some(c) = self.resoudre(nom, Some(note)).first()
                        && *c != i
                        && vues.insert(*c)
                    {
                        sortie[*c].push(("cite".into(), i, *ligne));
                    }
                }
                for (c, ligne) in self.objets_cites(note) {
                    if let Ok(c) = c
                        && c != i
                        && vues.insert(c)
                    {
                        sortie[c].push(("cite".into(), i, ligne));
                    }
                }
            }
            sortie
        });
        &tous[self.par_chemin[&n.chemin]]
    }

    /// La note que désigne une relation, ici ou dans un projet relié présent sur la machine.
    pub fn amont(&self, n: &Note, nom: &str) -> Option<&Note> {
        if !externe(nom) {
            let [i] = self.resoudre(nom, Some(n))[..] else { return None };
            return Some(&self.notes[i]);
        }
        let (projet, note) = nom.split_once(':')?;
        let autre = self.projets().ok()?.iter().find(|p| p.nom == projet)?.local().ok()??;
        autre.resoudre(note, None).first().map(|i| &autre.notes[*i])
    }

    /// Les notes dont celle-ci dépend directement et qui ont changé depuis sa dernière relecture.
    pub fn changes<'a>(&'a self, n: &'a Note) -> impl Iterator<Item = (&'a str, &'a Note)> {
        n.relation("depend_de").iter().filter_map(|nom| {
            self.amont(n, nom).filter(|amont| a_change(n, nom, amont).is_some()).map(|amont| (nom.as_str(), amont))
        })
    }

    /// Nom de la note dont le changement met celle-ci en doute, de près ou de loin.
    fn doute(&self, note: usize) -> Option<&str> {
        let tous = self.doutes.get_or_init(|| {
            let mut sortie: Vec<Option<String>> =
                self.notes.iter().map(|n| self.changes(n).find(|x| !externe(x.0)).map(|x| x.1.id.clone())).collect();
            let mut file: VecDeque<usize> = (0..sortie.len()).filter(|i| sortie[*i].is_some()).collect();
            while let Some(i) = file.pop_front() {
                for (_, suivante, _) in self.entrants(&self.notes[i]).iter().filter(|e| e.0 == "depend_de") {
                    if sortie[*suivante].is_none() {
                        sortie[*suivante] = sortie[i].clone();
                        file.push_back(*suivante);
                    }
                }
            }
            sortie
        });
        tous[note].as_deref()
    }

    /// Vrai si une note est à revérifier ou contredite, sans tenir compte de la date du jour.
    pub fn en_doute(&self, n: &Note) -> bool {
        self.doute(self.par_chemin[&n.chemin]).is_some() || !n.relation("contredit").is_empty() || self.entrants(n).iter().any(|e| e.0 == "contredit")
    }

    /// Les notes actives dont une preuve se trouve dans l'un de ces fichiers.
    pub fn temoins(&self, fichiers: &BTreeSet<String>) -> Vec<&Note> {
        let cite = |p: &String| fichiers.contains(&normaliser(p.split_once("::").map_or(p.as_str(), |x| x.0).trim()));
        self.actives().into_iter().filter(|n| n.champs.liste("preuves").iter().any(cite)).collect()
    }

    pub fn compte(&self) -> String {
        let objets = self.objets().len();
        let suite = if objets > 0 { format!(", {objets} objets") } else { String::new() };
        format!("{} notes{suite}", self.premier_objet)
    }

    pub fn objets(&self) -> &[Note] {
        &self.notes[self.premier_objet..]
    }

    /// Chaque identifiant écrit dans une note, avec sa ligne : l'objet qu'il désigne, ou son texte s'il n'est défini nulle part.
    fn objets_cites<'a>(&'a self, n: &'a Note) -> Vec<(Result<usize, &'a str>, usize)> {
        let mut sortie = vec![];
        for r in &self.config.objets {
            for (k, ligne) in n.cherchable().split('\n').enumerate() {
                for id in r.cites(ligne) {
                    let c = self.par_nom.get(&sans_accents(id)).and_then(|x| x.iter().find(|c| **c >= self.premier_objet));
                    sortie.push((c.copied().ok_or(id), if n.est_objet() { n.ligne } else { k + 1 }));
                }
            }
        }
        sortie
    }

    /// Vrai si un lien désigne un fichier du projet qui n'est pas une note : dossier ignoré, AGENTS.md, code.
    fn hors_memoire(&self, nom: &str, depuis: &str) -> bool {
        if self.racine.join(nom).is_file() || self.racine.join(parent(depuis)).join(nom).is_file() {
            return true;
        }
        let noms = self.hors_memoire.get_or_init(|| {
            let mut tous = vec![];
            for d in self.config.ignores.iter().filter(|d| *d != "index" && self.racine.join(d).is_dir()) {
                let _ = fichiers(&self.racine.join(d), &format!("{d}/"), &[], &mut tous);
            }
            tous.extend(HORS_NOTES.iter().filter(|f| self.racine.join(f).is_file()).map(|f| f.to_string()));
            tous.iter().map(|c| sans_accents(c.rsplit('/').next().unwrap().trim_end_matches(".md"))).collect()
        });
        noms.contains(&sans_accents(nom.rsplit('/').next().unwrap().trim_end_matches(".md")))
    }

    /// Vrai si une date absente laisse croire à tort que tout va bien : l'âge ou une dépendance se contrôle par la date.
    fn date_utile(&self, n: &Note) -> bool {
        let limite = self.config.genre(&n.genre()).and_then(|g| g.fraicheur).unwrap_or(self.config.jours);
        !["remplace", "clos"].contains(&n.statut().as_str())
            && (limite != 0 || n.relation("depend_de").iter().any(|d| !n.relu_avec().iter().any(|x| x.0 == cle_relue(d))))
    }

    /// Les liens du fichier lu en premier.
    pub fn verifier_etat(&self) -> Vec<Constat> {
        let Ok(etat) = Note::analyser(&self.racine, "ETAT.md".into(), &[]) else { return vec![] };
        etat.liens.iter().filter(|(nom, _)| !externe(nom) && self.casse(nom, &etat))
            .map(|(nom, ligne)| Constat { erreur: self.config.liens_casses == "erreur", ou: format!("ETAT.md:{ligne}"), message: format!("lien cassé [[{nom}]]") })
            .collect()
    }

    fn casse(&self, nom: &str, n: &Note) -> bool {
        self.resoudre(nom, Some(n)).is_empty() && (!nom.contains('.') || nom.ends_with(".md")) && !self.hors_memoire(nom, &n.chemin)
    }

    pub fn est_journal(&self, n: &Note) -> bool {
        self.config.journal.iter().any(|j| n.chemin.strip_prefix(j.trim_matches('/')).is_some_and(|r| r.starts_with('/')))
    }

    pub fn actives(&self) -> Vec<&Note> {
        self.utiles().into_iter().filter(|n| !n.est_objet()).collect()
    }

    /// Les notes et les objets qu'on peut proposer par défaut.
    pub fn utiles(&self) -> Vec<&Note> {
        self.notes.iter().filter(|n| !self.est_journal(n) && n.statut() != "remplace").collect()
    }

    // ---------------------------------------------------------------- recherche

    /// Classement BM25 au niveau de la note, puis meilleur passage de chaque note retenue.
    pub fn chercher(&self, demande: &str, limite: usize, tout: bool, genre: &str) -> Resultat<Reponse> {
        let mut notes: Vec<&Note> = if tout { self.notes.iter().collect() } else { self.utiles() };
        // Un objet remplacé demandé par son nom se montre, avec son alerte.
        let demandes = identifiants(demande);
        if !tout {
            notes.extend(self.objets().iter().filter(|o| o.statut() == "remplace" && demandes.contains(&sans_accents(&o.id))));
        }
        notes.retain(|n| genre.is_empty() || n.genre() == genre);
        // Un identifiant se cherche en entier. S'il n'existe pas, on revient aux mots qui le composent.
        let mut reste = sans_accents(demande);
        let mut identifiants = demandes;
        if !identifiants.is_empty() {
            let comptes = en_parallele(&notes, |n| {
                let plat = sans_accents(n.cherchable());
                identifiants.iter().map(|x| citations(&plat, x) > 0).collect::<Vec<_>>()
            });
            let mut i = 0;
            identifiants.retain(|_| { i += 1; comptes.iter().any(|c| c[i - 1]) });
            for x in &identifiants {
                reste = reste.split_whitespace().filter(|m| citations(m, x) == 0).collect::<Vec<_>>().join(" ");
            }
        }
        let mut voulus = identifiants.clone();
        for t in termes(&reste) {
            if !voulus.contains(&t) {
                voulus.push(t);
            }
        }
        if voulus.is_empty() {
            return Err("Donne au moins un mot significatif.".into());
        }
        // Un mot du titre compte 10 fois, du résumé ou d'un sujet 3 fois.
        let comptes = en_parallele(&notes, |n| {
            let plat = sans_accents(n.cherchable());
            let (tete, milieu, corps) = (n.tete(), n.milieu(), compter(&plat, &voulus));
            let fois = |l: &[String], t: &String| l.iter().filter(|x| *x == t).count();
            let poids: Vec<usize> =
                voulus.iter().enumerate().map(|(i, t)| corps[i] + 3 * fois(&milieu, t) + 10 * fois(&tete, t)).collect();
            (poids, plat.chars().count(), tete.len(), voulus.iter().filter(|t| tete.contains(t)).count(),
             !identifiants.is_empty() && plat.split('\n').any(|l| identifiants.iter().any(|x| definit(l, x))))
        });
        let freq: Vec<usize> = (0..voulus.len()).map(|i| comptes.iter().filter(|c| c.0[i] > 0).count()).collect();
        let total: usize = comptes.iter().map(|c| c.1).sum();
        let nombre = notes.len() as f64;
        let moyenne = if total == 0 { 1.0 } else { total as f64 / nombre };
        let raretes: Vec<f64> = freq.iter().map(|f| (1.0 + (nombre - *f as f64 + 0.5) / (*f as f64 + 0.5)).ln()).collect();
        let mut scores: Vec<(f64, &Note, bool)> = vec![];
        for (n, (poids, longueur, taille_titre, dans_titre, definition)) in notes.iter().zip(&comptes) {
            let presents = poids.iter().filter(|p| **p > 0).count();
            if presents == 0 {
                continue;
            }
            let mut s = 0.0;
            for (p, idf) in poids.iter().zip(&raretes).filter(|x| *x.0 > 0) {
                let p = *p as f64;
                s += idf * p * 2.2 / (p + 1.2 * (0.4 + 0.6 * *longueur as f64 / moyenne));
            }
            s *= (presents as f64 / voulus.len() as f64).powi(2);
            s *= 1.0 + 0.6 * *dans_titre as f64 / (*taille_titre).max(voulus.len()) as f64;
            scores.push((s, n, *definition));
        }
        // La note qui définit un identifiant passe avant celles qui le citent.
        scores.sort_by(|a, b| b.2.cmp(&a.2).then(b.0.total_cmp(&a.0)).then_with(|| a.1.chemin.cmp(&b.1.chemin)));
        let meilleur = scores.iter().map(|x| x.0).fold(0.0, f64::max);
        let resultats = scores.iter().take(limite)
            .filter(|x| x.2 || x.0 >= 0.25 * meilleur) // la queue faible coûte sans servir
            .map(|x| self.meilleur_passage(x.1, &voulus, &raretes, &identifiants)).collect();
        let (mut absents, mut ecartes, mut autre_type) = (vec![], vec![], vec![]);
        if freq.contains(&0) {
            let demandees: HashSet<&str> = notes.iter().map(|n| n.chemin.as_str()).collect();
            let autres: Vec<&Note> = self.notes.iter().filter(|n| !demandees.contains(n.chemin.as_str())).collect();
            let vus = en_parallele(&autres, |n| compter(&sans_accents(&n.texte), &voulus));
            let vocabulaire: BTreeSet<String> = en_parallele(&notes, |n| [n.tete(), n.milieu()].concat()).into_iter().flatten().collect();
            let vocabulaire: Vec<String> = vocabulaire.into_iter().collect();
            for (i, t) in voulus.iter().enumerate().filter(|x| freq[x.0] == 0) {
                let mot = mot_demande(demande, t);
                let mut ou = autres.iter().zip(&vus).filter(|(_, v)| v[i] > 0).map(|x| x.0).peekable();
                if ou.peek().is_none() {
                    absents.push((mot, proches(t, &vocabulaire, 3, 0.75)));
                } else if ou.any(|n| genre.is_empty() || n.genre() == genre) {
                    ecartes.push(mot);
                } else {
                    autre_type.push(mot);
                }
            }
        }
        Ok(Reponse { total: scores.len(), absents, ecartes, autre_type, resultats })
    }

    /// La ligne qui réunit les mots les plus rares de la demande.
    fn meilleur_passage(&self, n: &Note, voulus: &[String], raretes: &[f64], identifiants: &[String]) -> Trouvaille {
        if n.est_objet() {
            return Trouvaille { note: self.par_chemin[&n.chemin], ligne: n.ligne, section: String::new(), extrait: String::new(), aussi: vec![] };
        }
        let lignes: Vec<&str> = n.cherchable().split('\n').collect();
        let section = |ligne: usize| n.sections.iter().rev().find(|s| s.ligne <= ligne);
        let (mut meilleur, mut ligne, mut aussi) = (0.0, n.corps + 1, vec![]);
        for (i, l) in lignes.iter().enumerate().skip(n.corps) {
            let plat = sans_accents(l);
            if identifiants.iter().any(|x| definit(&plat, x)) {
                (meilleur, ligne, aussi) = (1.0, i + 1, vec![]);
                break;
            }
            let score: f64 = compter(&plat, voulus).iter().zip(raretes).filter(|x| *x.0 > 0).map(|x| x.1).sum();
            if score > meilleur {
                (meilleur, ligne, aussi) = (score, i + 1, vec![]);
            } else if score > 0.0 && score == meilleur {
                aussi.push(i + 1);
            }
        }
        // Une ligne par section, et rien si le mot est partout.
        let mut vues = vec![section(ligne).map(|s| s.ligne)];
        aussi.retain(|l| { let s = section(*l).map(|s| s.ligne); let neuve = !vues.contains(&s); vues.push(s); neuve });
        if aussi.len() > 3 {
            aussi.clear();
        }
        let section = section(ligne).map(|s| s.titre.clone()).unwrap_or_default();
        let extrait = if meilleur > 0.0 { court(lignes[ligne - 1], 120) } else { String::new() };
        Trouvaille { note: self.par_chemin[&n.chemin], ligne, section, extrait, aussi }
    }

    // ---------------------------------------------------------------- contrôles

    pub fn verifier(&self, jour: Option<NaiveDate>, seules: Option<&BTreeSet<String>>) -> Resultat<Vec<Constat>> {
        let mut constats: Vec<Constat> = vec![];
        let mut dire = |erreur: bool, ou: &str, message: String| constats.push(Constat { erreur, ou: ou.into(), message });
        if seules.is_none() {
            for (nom, cle) in [("AGENTS.md", "agents"), ("ETAT.md", "etat")] {
                match lire_texte(&self.racine.join(nom)) {
                    Err(_) => dire(true, nom, "fichier absent".into()),
                    Ok(t) if tokens(&t) > self.config.budget(cle) => {
                        dire(false, nom, format!("environ {} tokens, budget {}", tokens(&t), self.config.budget(cle)))
                    }
                    _ => {}
                }
            }
            for (erreur, message) in verifier_couche(self, jour.is_some())? {
                dire(erreur, "memoire.toml", message);
            }
            let mut formes: BTreeMap<Vec<String>, String> = BTreeMap::new();
            for s in self.actives().iter().flat_map(|n| n.sujets()) {
                formes.insert(termes(&s), espaces_simples(&sans_accents(&s)));
            }
            self.verifier_objets(&mut dire);
            for c in self.verifier_etat() {
                dire(c.erreur, &c.ou, c.message);
            }
            let incomprises: Vec<String> = self.notes.iter().filter(|n| n.incomprise > 0).map(|n| format!("{}:{}", n.chemin, n.incomprise)).collect();
            if !incomprises.is_empty() {
                let noms: Vec<&str> = incomprises.iter().map(String::as_str).collect();
                dire(false, "en-tête", format!("lignes non comprises, donc ignorées. Une liste s'écrit « depend_de: [\"[[a]]\", \"[[b]]\"] » : {}", quelques_noms(&noms)));
            }
            let sans_date: Vec<&str> = self.actives().into_iter().filter(|n| n.maj().is_none() && self.date_utile(n)).map(|n| n.id.as_str()).collect();
            if !sans_date.is_empty() {
                dire(false, "maj", format!("{} note(s) sans date, donc jamais signalée(s) comme ancienne(s) : {}", sans_date.len(), quelques_noms(&sans_date)));
            }
            let doubles: BTreeSet<&str> = self.actives().into_iter()
                .filter(|n| self.par_nom[&sans_accents(&n.id)].iter().filter(|i| sans_accents(&self.notes[**i].id) == sans_accents(&n.id)).count() > 1)
                .map(|n| n.id.as_str()).collect();
            if !doubles.is_empty() {
                dire(false, "noms", format!("portés par plusieurs notes, donc à préciser avec leur dossier : {}", quelques_noms(&doubles.into_iter().collect::<Vec<_>>())));
            }
            for (a, b) in presque_pareils(&formes.into_values().collect::<Vec<_>>()) {
                dire(false, "sujets", format!("« {a} » et « {b} » : même sujet ? Garde un seul mot"));
            }
        }
        let mut titres: HashMap<String, Vec<&Note>> = HashMap::new();
        for n in self.notes.iter().filter(|n| seules.is_none_or(|s| s.contains(&n.chemin)) && !self.est_journal(n)) {
            self.verifier_note(n, jour, &mut dire)?;
            if n.statut() != "remplace" && !n.est_objet() {
                titres.entry(termes(&n.titre).join(" ")).or_default().push(n);
            }
        }
        for groupe in titres.values().filter(|g| g.len() > 1) {
            let autres: Vec<&str> = groupe[1..].iter().take(3).map(|n| n.chemin.as_str()).collect();
            dire(false, &groupe[0].chemin, format!("même titre que {} : doublon possible", autres.join(", ")));
        }
        constats.sort_by(|a, b| (!a.erreur, &a.ou, &a.message).cmp(&(!b.erreur, &b.ou, &b.message)));
        Ok(constats)
    }

    fn verifier_objets(&self, dire: &mut impl FnMut(bool, &str, String)) {
        if self.config.objets.is_empty() {
            return;
        }
        let mut lieux: BTreeMap<String, Vec<&Note>> = BTreeMap::new();
        for o in self.objets() {
            lieux.entry(sans_accents(&o.id)).or_default().push(o);
            if o.statut().is_empty() && self.config.genre(&o.genre()).is_some_and(|g| g.humain) {
                dire(false, &o.chemin, format!("{} : statut illisible, vois « statut » et « statuts » dans [[objets]]", o.id));
            }
        }
        for g in lieux.values().filter(|g| g.len() > 1) {
            let autres: Vec<&str> = g[1..].iter().take(3).map(|o| o.chemin.as_str()).collect();
            dire(true, &g[0].chemin, format!("{} est aussi défini dans {}. Une copie ? Limite « fichiers » dans [[objets]]", g[0].id, autres.join(", ")));
        }
        for n in &self.notes {
            let mut vus = HashSet::new();
            for (c, ligne) in self.objets_cites(n) {
                if let Err(id) = c && vus.insert(id) {
                    dire(false, &format!("{}:{ligne}", n.fichier()), format!("{id} n'est défini nulle part"));
                }
            }
        }
    }

    fn verifier_note(&self, n: &Note, jour: Option<NaiveDate>, dire: &mut impl FnMut(bool, &str, String)) -> Resultat<()> {
        if n.est_objet() {
            return Ok(()); // sa ligne n'a ni date, ni relation, ni preuve : voir verifier_objets
        }
        let ici = n.chemin.as_str();
        let (genre, statut) = (n.genre(), n.statut());
        let connu = self.config.genre(&genre);
        if connu.is_none() {
            dire(true, ici, format!("type « {genre} » absent de memoire.toml"));
        }
        if !statut.is_empty() && !STATUTS.contains(&statut.as_str()) {
            dire(true, ici, format!("statut « {statut} » inconnu ({})", STATUTS.join(", ")));
        }
        if connu.is_some_and(|g| g.humain) {
            let par = n.champs.texte("valide_par");
            if statut.is_empty() {
                dire(true, ici, "statut obligatoire pour ce type".into());
            }
            if statut == "valide" && par.is_empty() {
                dire(true, ici, "marquée valide sans valide_par".into());
            }
            let valide = n.champs.texte("texte_valide");
            if statut == "valide" && valide.is_empty() {
                dire(false, ici, "validée sans empreinte du texte : à faire valider de nouveau par « memoire valider »".into());
            } else if statut == "valide" && valide != n.empreinte_validee() {
                dire(true, ici, "modifiée après sa validation : rétablis le texte, ou remets « statut: propose »".into());
            }
            if !par.is_empty() && !self.config.validateurs.is_empty() && !self.config.validateurs.contains(&par) {
                dire(true, ici, format!("validée par « {par} », absent des validateurs de memoire.toml"));
            }
        }
        for cle in ["maj", "verifie", "revoir_le"] {
            if n.champs.lire(cle).is_some() && n.champs.date(cle).is_none() {
                dire(true, ici, format!("date {cle} illisible, attendu AAAA-MM-JJ"));
            }
            if let (Some(jour), Some(d)) = (jour, n.champs.date(cle))
                && cle != "revoir_le" && d > jour + chrono::Days::new(1)
            {
                dire(false, ici, format!("date {cle} dans le futur ({d}) : la note ne vieillira pas"));
            }
        }
        for (cle, valeur) in &n.champs.0 {
            if !self.config.relations.contains(cle) && valeur.liste().iter().any(|v| v.contains("[[")) {
                dire(false, ici, format!("« {cle} » n'est pas une relation connue ({})", self.config.relations.join(", ")));
            }
        }
        let mut changees: Vec<String> = vec![]; // une seule ligne par note, même si plusieurs dépendances ont changé
        for (relation, noms) in &n.relations {
            for nom in noms {
                if externe(nom) {
                    self.verifier_externe(n, nom, relation, dire)?;
                    continue;
                }
                let trouves = self.resoudre(nom, Some(n));
                let [i] = trouves[..] else {
                    let etat = if trouves.is_empty() { "introuvable" } else { "ambigu" };
                    dire(true, ici, format!("{relation} : « {nom} » {etat}"));
                    continue;
                };
                let cible = &self.notes[i];
                if let Some((_, passage)) = nom.split_once('#')
                    && cible.passage(passage).is_none()
                {
                    dire(false, ici, format!("{relation} : pas de passage « {passage} » dans {}", cible.id));
                }
                if relation == "remplace" && (statut == "valide" || statut.is_empty()) && cible.statut() != "remplace" {
                    dire(true, &cible.chemin, format!("remplacée par {}, mais son statut n'est pas « remplace »", n.id));
                }
                if statut == "remplace" || statut == "clos" {
                    continue;
                }
                if relation == "depend_de" {
                    if cible.statut() == "remplace" {
                        dire(true, ici, format!("s'appuie sur {}, qui est remplacée", cible.id));
                    } else if let Some(quand) = a_change(n, nom, cible) {
                        changees.push(format!("{} a changé {quand}", cible.id));
                    } else if let Some(amont) = self.doute(i) {
                        dire(false, ici, format!("à revérifier après {}, elle-même en doute depuis que {amont} a changé", cible.id));
                    }
                }
                if relation == "contredit" {
                    dire(false, ici, format!("contradiction ouverte avec {}", cible.id));
                }
            }
        }
        if !changees.is_empty() {
            dire(false, ici, format!("à revérifier : {}", changees.join(", ")));
        }
        for (nom, ligne) in &n.liens {
            if externe(nom) {
                self.verifier_externe(n, nom, "", dire)?;
                continue;
            }
            let trouves = self.resoudre(nom, Some(n)).len();
            let ou = format!("{ici}:{ligne}");
            if trouves > 1 {
                dire(false, &ou, format!("lien ambigu [[{nom}]] : précise le dossier"));
            } else if self.casse(nom, n) {
                dire(self.config.liens_casses == "erreur", &ou, format!("lien cassé [[{nom}]]"));
            }
        }
        if n.texte.contains("\n<<<<<<< ") && n.texte.contains("\n>>>>>>> ") {
            dire(true, ici, "fusion Git inachevée : choisis entre les deux versions, puis retire les marques".into());
        }
        if statut == "remplace" {
            return Ok(());
        }
        for preuve in n.champs.liste("preuves") {
            let (fichier, passage) = preuve.split_once("::").unwrap_or((&preuve, ""));
            let (fichier, passage) = (fichier.trim(), passage.trim());
            if preuve.starts_with("http://") || preuve.starts_with("https://") {
                continue; // une source en ligne se cite, mais ne se contrôle pas d'ici
            }
            let f = self.racine.join(fichier);
            if !f.is_file() {
                dire(true, ici, format!("preuve introuvable : {fichier}"));
            } else if !passage.is_empty() && !espaces_simples(&lire_texte(&f)?).contains(&espaces_simples(passage)) {
                let octets = fs::read(&f).unwrap_or_default();
                if octets.starts_with(b"%PDF") || octets.contains(&0) {
                    dire(false, ici, format!("passage non contrôlable : {fichier} n'est pas du texte"));
                } else {
                    dire(true, ici, format!("preuve périmée : « {} » n'est plus dans {fichier}", court(passage, 60)));
                }
            }
        }
        if let (Some(jour), Some(d)) = (jour, n.champs.date("revoir_le"))
            && d <= jour
        {
            dire(false, ici, format!("date de péremption passée ({d})"));
        }
        if n.resume.is_empty() {
            dire(false, ici, "aucun résumé".into());
        }
        let budget = self.config.budget("note");
        if n.taille > budget {
            dire(false, ici, format!("environ {} tokens, à découper (budget {budget})", n.taille));
        }
        Ok(())
    }

    fn verifier_externe(&self, n: &Note, nom: &str, relation: &str, dire: &mut impl FnMut(bool, &str, String)) -> Resultat<()> {
        let (projet, note) = nom.split_once(':').unwrap_or((nom, ""));
        let Some(p) = self.projets()?.iter().find(|p| p.nom == projet) else {
            if vue_partielle(self.projets()?) {
                dire(false, &n.chemin, format!("[[{nom}]] : projet « {projet} » inconnu ici, peut-être sous un projet sans copie locale"));
                return Ok(());
            }
            // Un bloc ne connaît pas ses voisins : un lien vers eux dévoilerait leur existence à ses lecteurs.
            dire(true, &n.chemin, format!("[[{nom}]] : projet « {projet} » non déclaré ici. Ce lien a sa place dans l'arbre mère"));
            return Ok(());
        };
        let Ok(Some(autre)) = p.local() else {
            return Ok(());
        };
        let Some(cible) = autre.resoudre(note, None).first().map(|i| &autre.notes[*i]) else {
            dire(true, &n.chemin, format!("« {note} » introuvable dans le projet {projet}"));
            return Ok(());
        };
        if relation == "depend_de" && !["remplace", "clos"].contains(&n.statut().as_str()) {
            if cible.statut() == "remplace" {
                dire(true, &n.chemin, format!("s'appuie sur {nom}, qui est remplacée"));
            } else if let Some(quand) = a_change(n, nom, cible) {
                dire(false, &n.chemin, format!("à revérifier : {nom} a changé {quand}"));
            }
        }
        Ok(())
    }

    /// Ce que l'IA doit savoir avant de s'appuyer sur cette note.
    pub fn alertes(&self, n: &Note, jour: NaiveDate) -> Resultat<Vec<String>> {
        if n.statut() == "remplace" {
            let par: Vec<&str> = self.entrants(n).iter().filter(|e| e.0 == "remplace").map(|e| self.notes[e.1].id.as_str()).collect();
            let voisins: Vec<&str> = self.config.objets.iter().filter(|r| n.est_objet() && r.genre() == n.genre())
                .flat_map(|r| r.cites(&n.texte)).filter(|id| *id != n.id).collect();
            if !voisins.is_empty() {
                return Ok(vec![format!("remplacée, voir {}", voisins.join(", "))]);
            }
            return Ok(vec![if par.is_empty() { "remplacée".into() } else { format!("remplacée par {}", par.join(", ")) }]);
        }
        let debuts = ["à revérifier", "date de péremption", "preuve", "contradiction", "s'appuie", "modifiée après"];
        let mut sortie: Vec<String> = self.verifier(Some(jour), Some(&BTreeSet::from([n.chemin.clone()])))?
            .into_iter().map(|c| c.message).filter(|m| debuts.iter().any(|d| m.starts_with(d))).collect();
        // On ne sait pas laquelle des deux est fausse : l'alerte vaut des deux côtés.
        for (_, i, _) in self.entrants(n).iter().filter(|e| e.0 == "contredit") {
            let autre = &self.notes[*i];
            let texte = format!("contradiction ouverte avec {}", autre.id);
            if !["remplace", "clos"].contains(&autre.statut().as_str()) && !sortie.contains(&texte) {
                sortie.push(texte);
            }
        }
        if n.statut() == "propose" {
            sortie.push("proposition, pas une décision".into());
        }
        let age = self.trop_vieille(n, jour);
        if age > 0 && sortie.is_empty() {
            sortie.push(format!("vérifiée il y a {age} jours : recontrôle avant d'affirmer, puis « revu {} »", n.id));
        }
        Ok(sortie)
    }

    /// Âge en jours si la note dépasse la limite de son type, sinon 0.
    pub fn trop_vieille(&self, n: &Note, jour: NaiveDate) -> i64 {
        let limite = self.config.genre(&n.genre()).and_then(|g| g.fraicheur).unwrap_or(self.config.jours);
        let age = n.vue().map_or(0, |v| (jour - v).num_days());
        if limite != 0 && !["remplace", "clos"].contains(&n.statut().as_str()) && age > limite { age } else { 0 }
    }
}
