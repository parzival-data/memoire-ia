//! Une couche : une mémoire qui en relie d'autres. Elle lit ce qui est en dessous, jamais l'inverse.

use crate::memoire::*;
use crate::note::Note;
use crate::oreille::{entendus, suites, voisins};
use crate::texte::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;

type Resultat<T> = Result<T, String>;

pub struct Projet {
    pub nom: String,
    pub resume: String,
    pub depot: String,
    pub themes: Vec<String>,
    pub mots: Vec<String>,
    pub chemin: Option<PathBuf>,
    /// Les réglages tenus par cette couche, pour un projet qui n'a pas de `memoire.toml`.
    pub reglages: Option<PathBuf>,
    /// La couche intermédiaire qui le relie, ou rien s'il est relié d'ici.
    pub dans: String,
    acces: Vec<String>,
    ouvert: OnceLock<Resultat<Option<Memoire>>>,
}

impl Projet {
    pub fn lire(t: &toml::Value, base: &Path) -> Projet {
        let texte = |cle: &str| t.get(cle).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let (chemin, reglages) = (texte("chemin"), texte("reglages"));
        Projet {
            nom: texte("nom"),
            resume: texte("resume"),
            depot: texte("depot"),
            dans: String::new(),
            themes: textes(t.get("themes")),
            mots: textes(t.get("mots")),
            chemin: (!chemin.is_empty()).then(|| absolu(&base.join(chemin))),
            reglages: (!reglages.is_empty()).then(|| absolu(&base.join(reglages))),
            acces: textes(t.get("acces")),
            ouvert: OnceLock::new(),
        }
    }

    /// La mémoire du projet, si une copie se trouve sur cette machine.
    pub fn local(&self) -> Resultat<Option<&Memoire>> {
        let ouvrir = || self.present().map(|c| Memoire::ouvrir_avec(c, self.config(c)?)).transpose();
        self.ouvert.get_or_init(ouvrir).as_ref().map(Option::as_ref).map_err(Clone::clone)
    }

    /// Son dossier, s'il est sur cette machine.
    pub fn present(&self) -> Option<&Path> {
        self.chemin.as_deref().filter(|c| c.is_dir())
    }

    /// Ses réglages : les siens s'il en a, sinon ceux que tient cette couche. Rien n'est écrit chez lui.
    pub fn config(&self, racine: &Path) -> Resultat<Config> {
        if racine.join("memoire.toml").exists() {
            return Config::charger(racine);
        }
        let mut c = match &self.reglages {
            None => Config::lire(racine, String::new())?,
            Some(f) => Config::lire(racine, crate::note::lire_texte(f)?).map_err(|e| e.replacen("memoire.toml", &affiche(f), 1))?,
        };
        c.nom = self.nom.clone();
        c.dehors = true;
        if c.acces.is_empty() {
            c.acces = self.acces.clone();
        }
        Ok(c)
    }

    pub fn ou(&self) -> String {
        self.chemin.as_deref().map(affiche).unwrap_or_default()
    }
}

/// Chemin complet sans `..`, même si le dossier n'existe pas.
pub fn absolu(chemin: &Path) -> PathBuf {
    // Sous Windows, canonicalize rend un chemin en \\?\ que Git refuse comme dossier de travail.
    if !cfg!(windows) && let Ok(c) = chemin.canonicalize() {
        return c;
    }
    let mut sortie = PathBuf::new();
    for c in std::path::absolute(chemin).unwrap_or_else(|_| chemin.into()).components() {
        if c == Component::ParentDir { sortie.pop(); } else { sortie.push(c); }
    }
    sortie
}

/// Un chemin écrit avec des `/` partout, comme dans les notes.
pub fn affiche(chemin: &Path) -> String {
    let texte = chemin.to_string_lossy();
    if cfg!(windows) { texte.replace('\\', "/") } else { texte.into_owned() }
}

/// Un projet relié est introuvable ici : des projets situés sous lui peuvent donc nous échapper.
pub fn vue_partielle(projets: &[Projet]) -> bool {
    projets.iter().any(|p| p.present().is_none())
}

/// Ce qui rendrait un lien `projet:note` trompeur ou montrerait une couche à quelqu'un qui n'a pas accès au dessous.
/// `ici` : signaler aussi ce qui ne tient qu'à cette machine.
pub fn verifier_couche(mem: &Memoire, ici: bool) -> Resultat<Vec<(bool, String)>> {
    let mut sortie: Vec<(bool, String)> = Vocabulaire::lire(&mem.config).erreurs.into_iter().map(|e| (true, e)).collect();
    let mut chemins: HashMap<String, PathBuf> = HashMap::new();
    let (mut file, mut vus) = (VecDeque::from(mem.config.projets(&mem.racine)), HashSet::from([mem.racine.clone()]));
    while let Some(p) = file.pop_front() {
        let Some(c) = p.present().map(Path::to_path_buf) else {
            if ici && p.chemin.is_some() {
                sortie.push((false, f!("« {} » introuvable dans {} : déplacé, ou absent de cette machine ?", "“{}” not found in {}: moved, or missing from this machine?", p.nom, p.ou())));
            }
            continue;
        };
        if let Some(autre) = chemins.insert(p.nom.clone(), c.clone()).filter(|a| *a != c) {
            sortie.push((true, f!("« {} » désigne deux dossiers : {} et {}", "“{}” names two folders: {} and {}", p.nom, affiche(&autre), affiche(&c))));
        }
        if p.reglages.is_some() && c.join("memoire.toml").exists() {
            sortie.push((false, f!("« {} » a maintenant son propre memoire.toml : « reglages » est sans effet, retire-le", "“{}” now has its own memoire.toml: “reglages” has no effect, remove it", p.nom)));
        }
        let config = match p.config(&c) {
            Ok(config) => config,
            Err(e) => {
                sortie.push((true, f!("« {} » est ignoré : {}", "“{}” is ignored: {}", p.nom, e.lines().next().unwrap_or(""))));
                continue;
            }
        };
        if config.nom != p.nom {
            sortie.push((false, f!("« {} » s'appelle « {} » chez lui : emploie le même nom partout", "“{}” calls itself “{}”: use the same name everywhere", p.nom, config.nom)));
        }
        let exclus: BTreeSet<&str> = mem.config.acces.iter().filter(|x| !config.acces.contains(x)).map(String::as_str).collect();
        if !config.acces.is_empty() && !exclus.is_empty() {
            let noms: Vec<&str> = exclus.into_iter().collect();
            sortie.push((true, f!("{} lit cette couche sans avoir accès à {}", "{} reads this layer without having access to {}", noms.join(", "), p.nom)));
        }
        if config.dehors && config.acces.is_empty() && !mem.config.acces.is_empty() {
            sortie.push((false, f!("« {} » : lecteurs inconnus, donc tenu pour privé. Écris « acces » dans son bloc [[projets]]", "“{}”: readers unknown, so treated as private. Write “acces” in its [[projets]] block", p.nom)));
        }
        if !config.dehors && config.acces.is_empty() && !mem.config.acces.is_empty() {
            sortie.push((false, f!("« {} » ne dit pas qui peut le lire : écris « acces » dans son memoire.toml, sinon rien ne contrôle qui voit ses notes ici", "“{}” does not say who can read it: write “acces” in its memoire.toml, or nothing checks who sees its notes here", p.nom)));
        }
        if vus.insert(c.clone()) {
            file.extend(config.projets(&c));
        }
    }
    sortie.sort();
    sortie.dedup();
    Ok(sortie)
}

/// Les projets reliés, y compris ceux que relie une couche intermédiaire présente ici.
pub fn relies(racine: &Path, config: &Config) -> Resultat<Vec<Projet>> {
    let (mut sortie, mut vus, mut noms) = (vec![], HashSet::from([racine.to_path_buf()]), HashSet::new());
    let mut file = VecDeque::from(config.projets(racine));
    while let Some(p) = file.pop_front() {
        if p.chemin.as_ref().is_some_and(|c| vus.contains(c)) || !noms.insert(p.nom.clone()) {
            continue;
        }
        if let Some(c) = &p.chemin {
            vus.insert(c.clone());
            if c.is_dir() {
                // Un projet illisible ne doit pas bloquer les autres : verifier_couche le signale.
                file.extend(p.config(c).map(|x| x.projets(c)).unwrap_or_default().into_iter().map(|x| Projet { dans: p.nom.clone(), ..x }));
            }
        }
        sortie.push(p);
    }
    Ok(sortie)
}

// ------------------------------------------------------------------ thèmes

#[derive(Default)]
struct Theme {
    synonymes: Vec<String>,
    dans: String,
    remplace_par: String,
}

/// Traduit les mots de chaque projet vers un thème commun. Les projets n'ont rien à changer.
pub struct Vocabulaire {
    themes: Vec<(String, Theme)>,
    exclus: HashSet<Vec<String>>,
    noms: Vec<(Vec<String>, String)>,
    pub erreurs: Vec<String>,
}

impl Vocabulaire {
    pub fn lire(config: &Config) -> Vocabulaire {
        let mut themes = vec![];
        for (nom, t) in config.section("themes") {
            let texte = |cle: &str| t.get(cle).and_then(|v| v.as_str()).unwrap_or("").to_string();
            themes.push((nom.clone(), Theme { synonymes: textes(t.get("synonymes")), dans: texte("dans"), remplace_par: texte("remplace_par") }));
        }
        let mut exclus: HashSet<Vec<String>> = config.exclus.iter().map(|x| termes(x)).collect();
        exclus.extend(config.types.iter().map(|t| termes(&t.dossier)));
        exclus.insert(vec![]);
        let mut v = Vocabulaire { themes, exclus, noms: vec![], erreurs: vec![] };
        for (nom, t) in &v.themes {
            for label in std::iter::once(nom).chain(&t.synonymes) {
                let cle = termes(label);
                match v.noms.iter().find(|x| x.0 == cle) {
                    Some((_, autre)) if autre != nom => v.erreurs.push(f!("« {label} » désigne deux thèmes : {autre} et {nom}", "“{label}” names two themes: {autre} and {nom}")),
                    Some(_) => {}
                    None => v.noms.push((cle, nom.clone())),
                }
            }
        }
        for (nom, t) in &v.themes {
            for (lien, vers) in [("dans", &t.dans), ("remplace_par", &t.remplace_par)] {
                if !vers.is_empty() && v.theme(vers).is_none() {
                    v.erreurs.push(f!("thème {nom} : {lien} = « {vers} », qui n'existe pas", "theme {nom}: {lien} = “{vers}”, which does not exist"));
                }
                let (mut vus, mut x) = (HashSet::from([nom]), vers);
                while let Some(suivant) = v.theme(x) {
                    if !vus.insert(x) {
                        v.erreurs.push(f!("thème {nom} : boucle dans « {lien} »", "theme {nom}: loop in “{lien}”"));
                        break;
                    }
                    x = if lien == "dans" { &suivant.dans } else { &suivant.remplace_par };
                }
            }
        }
        v
    }

    fn theme(&self, nom: &str) -> Option<&Theme> {
        self.themes.iter().find(|t| t.0 == nom).map(|t| &t.1)
    }

    /// Nom du thème, ou le mot lui-même s'il n'a pas d'entrée. Vide s'il est exclu.
    fn canon(&self, label: &str) -> String {
        let cle = termes(label);
        if self.exclus.contains(&cle) {
            return String::new();
        }
        let Some((_, mut nom)) = self.noms.iter().find(|x| x.0 == cle).map(|x| (&x.0, &x.1)) else {
            return espaces_simples(&sans_accents(label));
        };
        let mut vus = HashSet::new();
        while let Some(t) = self.theme(nom)
            && self.theme(&t.remplace_par).is_some()
            && vus.insert(nom)
        {
            nom = &t.remplace_par;
        }
        nom.clone()
    }

    fn ancetres(&self, nom: &str) -> Vec<String> {
        let mut sortie = vec![nom.to_string()];
        while let Some(t) = self.theme(&sortie[sortie.len() - 1])
            && !t.dans.is_empty()
            && !sortie.contains(&t.dans)
        {
            sortie.push(t.dans.clone());
        }
        sortie
    }

    /// Tous les mots qui mènent à ces thèmes ou à ceux qui les contiennent.
    pub fn mots(&self, labels: &[String]) -> Vec<String> {
        let mut noms = BTreeSet::new();
        for label in labels {
            noms.extend(self.ancetres(&self.canon(label)).into_iter().filter(|x| !x.is_empty()));
        }
        noms.into_iter().flat_map(|n| {
            let synonymes = self.theme(&n).map(|t| t.synonymes.clone()).unwrap_or_default();
            std::iter::once(n).chain(synonymes)
        }).collect()
    }
}

/// thème → projet → notes.
pub type Noeuds<'a> = BTreeMap<String, BTreeMap<String, Vec<&'a Note>>>;

/// Les thèmes de tous les projets reliés, et la liste des projets sans copie locale.
/// `partages` écarte les notes que Git ignore dans leur projet, pour ce qui sera publié.
pub fn themes_communs(mem: &Memoire, partages: bool) -> Resultat<(Noeuds<'_>, Vec<String>)> {
    let voc = Vocabulaire::lire(&mem.config);
    let mut noeuds = Noeuds::new();
    let mut absents = vec![];
    let mut formes: HashMap<Vec<String>, String> = HashMap::new(); // singulier et pluriel donnent un seul thème
    let mut themes_de = |labels: Vec<String>| {
        let mut sortie = BTreeSet::new();
        for label in labels {
            let mut nom = voc.canon(&label);
            if nom.is_empty() {
                continue;
            }
            if voc.theme(&nom).is_none() {
                nom = formes.entry(termes(&nom)).or_insert(nom).clone();
            }
            sortie.extend(voc.ancetres(&nom));
        }
        sortie
    };
    for p in mem.projets()? {
        for nom in themes_de(p.themes.clone()) {
            noeuds.entry(nom).or_default().entry(p.nom.clone()).or_default(); // le projet entier porte ce thème
        }
        let Ok(Some(autre)) = p.local() else {
            absents.push(p.nom.clone());
            continue;
        };
        for n in autre.actives().into_iter().filter(|n| !partages || !autre.ignores_par_git().contains(n.fichier())) {
            let mut labels = n.sujets();
            labels.extend(n.theme.split('/').map(str::to_string));
            let titres: Vec<Vec<String>> = std::iter::once(&n.titre).chain(&n.aliases()).map(|x| termes(x)).collect();
            labels.extend(voc.noms.iter().filter(|(cle, _)| titres.iter().any(|t| cle.iter().all(|m| t.contains(m)))).map(|x| x.1.clone()));
            for nom in themes_de(labels) {
                noeuds.entry(nom).or_default().entry(p.nom.clone()).or_default().push(n);
            }
        }
        for notes in noeuds.values_mut().filter_map(|x| x.get_mut(&p.nom)) {
            notes.sort_by(|a, b| (autre.entrants(b).len(), &a.chemin).cmp(&(autre.entrants(a).len(), &b.chemin)));
        }
    }
    Ok((noeuds, absents))
}

pub fn trouver_theme(mem: &Memoire, noeuds: &Noeuds, demande: &str) -> Resultat<String> {
    let voulu = Vocabulaire::lire(&mem.config).canon(demande);
    if let Some(t) = noeuds.keys().find(|t| **t == voulu).or_else(|| noeuds.keys().find(|t| termes(t) == termes(&voulu))) {
        return Ok(t.clone());
    }
    let noms: Vec<String> = noeuds.keys().cloned().collect();
    let p = voisins(demande, &noms, 4, 0.5);
    let aide = if p.is_empty() { String::new() } else { f!(" Proches : {}.", " Proches: {}.", p.join(", ")) };
    Err(f!("Thème « {demande} » inconnu.{aide} Liste : themes", "Theme “{demande}” unknown.{aide} List: themes"))
}

/// Les projets reliés qui portent ce thème, ou tous si le thème est vide.
pub fn projets_du_theme<'a>(mem: &'a Memoire, theme: &str) -> Resultat<Vec<&'a Projet>> {
    let projets = mem.projets()?;
    if projets.is_empty() {
        return Err(f!("Le projet « {} » n'en relie aucun autre. Lance cette commande dans l'arbre mère, sans --projet.", "The project “{}” links no other. Run this command in the parent tree, without --project.", mem.config.nom));
    }
    if theme.is_empty() {
        return Ok(projets.iter().collect());
    }
    let (noeuds, _) = themes_communs(mem, false)?;
    let porteurs = &noeuds[&trouver_theme(mem, &noeuds, theme)?];
    Ok(projets.iter().filter(|p| porteurs.contains_key(&p.nom)).collect())
}

/// La demande, où chaque mot qui nomme un thème amène ses synonymes déclarés ici : « budget » trouve aussi « dépenses ».
pub fn avec_themes(mem: &Memoire, demande: &str) -> String {
    let voc = Vocabulaire::lire(&mem.config);
    let deja = termes(demande);
    demande.split_whitespace().map(|mot| {
        let cle = termes(mot);
        let theme = voc.themes.iter().find(|(nom, t)| !cle.is_empty() && std::iter::once(nom).chain(&t.synonymes).any(|x| termes(x) == cle));
        // Un synonyme de plusieurs mots ne vaut pas un mot : il ajouterait d'autres idées.
        let siens = theme.iter().flat_map(|(nom, t)| std::iter::once(nom).chain(&t.synonymes)).filter(|x| matches!(&termes(x)[..], [m] if !deja.contains(m)));
        std::iter::once(mot.to_string()).chain(siens.map(|x| format!("{OU_THEME} {x}"))).collect::<Vec<_>>().join(" ")
    }).collect::<Vec<_>>().join(" ")
}

/// Le sas : de quel projet parle cette phrase ? Le booléen dit si la réponse vient du contenu.
pub fn aiguiller<'a>(mem: &'a Memoire, demande: &str) -> Resultat<(Vec<(usize, &'a Projet)>, bool)> {
    let voulus: BTreeSet<String> = termes(demande).into_iter().collect();
    let communs = |texte: &str| termes(texte).into_iter().collect::<BTreeSet<_>>().intersection(&voulus).count();
    let voc = Vocabulaire::lire(&mem.config);
    let projets = projets_du_theme(mem, "")?;
    let mut trouves: Vec<(usize, &Projet)> = vec![];
    for p in &projets {
        let etiquettes = [voc.mots(&p.themes), p.mots.clone()].concat().join(" ");
        // Un mot courant pris dans un nom composé, comme « github » dans « atlas-github », ne nomme pas ce projet.
        let (nom, dits) = (p.nom.replace('-', " "), communs(&p.nom.replace('-', " ")));
        let entier = dits == termes(&nom).into_iter().collect::<BTreeSet<_>>().len();
        let score = if entier { 10 } else { 4 } * dits + 5 * communs(&etiquettes) + 2 * communs(&p.resume);
        trouves.push((score, p));
    }
    trouves.retain(|x| x.0 > 0);
    if trouves.is_empty() {
        let (noeuds, _) = themes_communs(mem, false)?; // un thème commun est-il nommé ?
        let nomme = |t: &String| voc.mots(std::slice::from_ref(t)).iter().map(|m| termes(m)).any(|c| !c.is_empty() && c.iter().all(|x| voulus.contains(x)));
        let nommes: Vec<_> = noeuds.iter().filter(|(t, _)| nomme(t)).map(|x| x.1).collect();
        for p in &projets {
            let score = nommes.iter().filter(|ps| ps.contains_key(&p.nom)).count();
            if score > 0 {
                trouves.push((score, p));
            }
        }
    }
    let par_contenu = trouves.is_empty();
    if par_contenu {
        for p in &projets {
            if let Ok(Some(autre)) = p.local()
                && let Some(x) = autre.chercher(demande, 1, false, "")?.resultats.first()
            {
                let n = &autre.notes[x.note];
                let score = communs(&format!("{} {} {}", n.titre, n.resume, x.extrait));
                if score > 0 {
                    trouves.push((score, p));
                }
            }
        }
    }
    trouves.sort_by(|a, b| (b.0, &a.1.nom).cmp(&(a.0, &b.1.nom)));
    let seuil = trouves.first().map_or(0, |x| x.0);
    trouves.retain(|x| 2 * x.0 >= seuil);
    trouves.truncate(5);
    Ok((trouves, par_contenu))
}

/// Les projets dont le nom s'entend dans cette phrase.
pub fn projets_entendus(mem: &Memoire, demande: &str) -> Vec<String> {
    let noms = noms_d_usage(mem);
    let dits: BTreeSet<&str> = entendus(demande, noms.iter().map(|x| x.0.as_str())).into_iter().map(|x| x.1).collect();
    noms.iter().filter(|x| dits.contains(x.0.as_str())).map(|x| x.1.clone()).collect::<BTreeSet<_>>().into_iter().collect()
}

/// Les noms sous lesquels on parle d'un projet, et celui qu'il porte ici : son dossier s'appelle parfois tout autrement.
fn noms_d_usage(mem: &Memoire) -> Vec<(String, String)> {
    let mut sortie = vec![];
    for p in mem.projets().unwrap_or_default() {
        let mut siens = vec![p.nom.clone()];
        for f in ["README.md", "AGENTS.md", "CLAUDE.md"] {
            let Some(texte) = p.present().and_then(|c| crate::note::lire_texte(&c.join(f)).ok()) else { continue };
            let titre = texte.lines().find_map(|l| l.strip_prefix("# ")).unwrap_or("");
            // « Moulin7, le café du quartier » : le nom vient d'abord, et il est court.
            let nom = titre.split([',', ':', '(', '—', '–', '|']).next().unwrap().split(" - ").next().unwrap().trim();
            if nom.split_whitespace().count() <= 3 && nom.chars().count() > 4 && !GENERIQUES.contains(&sans_accents(nom).as_str()) {
                siens.push(nom.to_string());
            }
        }
        sortie.extend(siens.into_iter().map(|n| (sans_accents(&n).replace([' ', '-'], ""), p.nom.clone())));
    }
    sortie
}
const GENERIQUES: [&str; 8] = ["readme", "regles pour toute ia", "rules for any ai", "claude", "agents", "repository guidelines", "projet", "project"];

/// Les mêmes, ou à défaut ceux dont le nom ressemble à une suite de mots.
pub fn projets_voisins(mem: &Memoire, demande: &str) -> Vec<String> {
    let connus = noms_d_usage(mem);
    let noms: Vec<String> = connus.iter().map(|x| x.0.clone()).collect();
    let mut sortie = projets_entendus(mem, demande);
    if sortie.is_empty() {
        // Une lettre changée, ou une syllabe du mot d'avant collée au nom.
        sortie = suites(demande).iter().filter(|x| x.1.len() > 4).flat_map(|x| voisins(&x.0.replace(' ', ""), &noms, 1, 0.78))
            .filter_map(|n| connus.iter().find(|x| x.0 == n).map(|x| x.1.clone())).collect::<BTreeSet<_>>().into_iter().take(3).collect();
    }
    sortie
}

pub fn presque_pareils(labels: &[String]) -> Vec<(String, String)> {
    let labels: Vec<String> = labels.iter().cloned().collect::<BTreeSet<_>>().into_iter().collect();
    let voisins = |(i, a): (usize, &String)| proches(a, &labels[i + 1..], 3, 0.86).into_iter().map(|b| (a.clone(), b)).collect::<Vec<_>>();
    labels.iter().enumerate().flat_map(voisins).collect()
}
