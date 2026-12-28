//! Un fichier cité par une note a changé de nom ou disparu.
//! Renommage certain : le chemin est corrigé dans la note. Sinon, on le dit et on propose. Le passé ne se corrige pas.

use crate::memoire::{archivee, normaliser, parent, Memoire};
use crate::note::Note;
use crate::texte::{date_en_tete, sans_accents};
use regex::Regex;
use std::sync::LazyLock;

/// Un fichier qui n'est plus à sa place. Le nouveau chemin est sûr si le contenu est le même et s'il n'y a qu'une possibilité.
pub struct Parti {
    pub ancien: String,
    pub nouveau: String,
    pub sur: bool,
}

pub struct Citation {
    pub chemin: String,
    pub ligne: usize,
    pub ancien: String,
    pub nouveau: String,
    /// La ligne corrigée, ou rien si c'est à l'IA de décider.
    pub avant: String,
    pub corrigee: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Forme {
    /// Un chemin avec un dossier : assez précis pour être reconnu partout.
    Chemin,
    /// Un nom seul : il doit être entre accents graves, dans un lien ou dans l'en-tête.
    Nom,
    /// Relatif au dossier de la note : seulement dans un lien.
    Lien,
    /// `[[note]]`
    Interne,
}

static HISTOIRE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(#+)\s.*\b(historique|journal|changelog|history|archives?)\b").unwrap());
static PARTI_DIT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(supprim|retire|renomm|deplac|ancien|remove|delete|rename|moved|former|previous)").unwrap());

fn relatif(depuis: &str, vers: &str) -> String {
    let (a, b): (Vec<&str>, Vec<&str>) = (depuis.split('/').filter(|x| !x.is_empty()).collect(), vers.split('/').collect());
    let commun = a.iter().zip(&b[..b.len() - 1]).take_while(|(x, y)| x == y).count();
    "../".repeat(a.len() - commun) + &b[commun..].join("/")
}

/// Où cette forme est écrite dans la ligne, en entier.
fn places(ligne: &str, texte: &str, forme: Forme, entete: bool) -> Vec<usize> {
    let mot = |c: char| c.is_alphanumeric() || ['-', '_'].contains(&c);
    ligne.match_indices(texte).map(|x| x.0).filter(|i| {
        let (gauche, droite) = (&ligne[..*i], &ligne[i + texte.len()..]);
        let (avant, mut suite) = (gauche.chars().next_back(), droite.chars());
        let apres = suite.next();
        // « prix.py. » finit une phrase, « prix.py.bak » est un autre fichier.
        let fini = apres.is_none_or(|c| !mot(c) && c != '/' && (c != '.' || !suite.next().is_some_and(mot)));
        let lien = gauche.ends_with("](") || gauche.ends_with("](./");
        fini && match forme {
            Forme::Interne => apres.is_some_and(|c| [']', '|', '#', '\\'].contains(&c)),
            Forme::Lien => lien,
            Forme::Nom => lien || avant == Some('`') || (entete && avant.is_some_and(|c| ['"', '\''].contains(&c))),
            // « HEAD:src/prix.py » vise une version passée, et une adresse web un autre endroit.
            Forme::Chemin => !avant.is_some_and(|c| mot(c) || ['.', '/', '\\'].contains(&c)) && !(gauche.ends_with(':') && gauche[..gauche.len() - 1].ends_with(mot)),
        }
    }).collect()
}

/// Les lignes qui racontent le passé : section d'historique, entrée datée, objet remplacé ou refusé.
fn passees(mem: &Memoire, n: &Note, lignes: &[&str]) -> Vec<bool> {
    let mut niveau = 0; // celui du titre qui ouvre une partie passée
    let mut sortie: Vec<bool> = lignes.iter().map(|l| {
        let titre = l.chars().take_while(|c| *c == '#').count();
        if titre > 0 && l[titre..].starts_with(' ') {
            if niveau > 0 && titre <= niveau {
                niveau = 0;
            }
            if niveau == 0 && (HISTOIRE.is_match(&sans_accents(l)) || date_en_tete(l).is_some()) {
                niveau = titre;
            }
        }
        niveau > 0 || date_en_tete(l).is_some()
    }).collect();
    for o in mem.objets().iter().filter(|o| o.fichier() == n.chemin && (o.entree || ["remplace", "refuse"].contains(&o.statut()))) {
        for (_, debut, fin) in n.objets.iter().filter(|x| x.0 == o.id) {
            sortie.iter_mut().take(*fin).skip(debut - 1).for_each(|x| *x = true);
        }
    }
    sortie
}

fn formes(mem: &Memoire, n: &Note, p: &Parti) -> Vec<(String, String, Forme)> {
    let forme = |x: &str| if x.contains('/') { Forme::Chemin } else { Forme::Nom };
    let dossier = parent(&n.chemin);
    let mut sortie = vec![(p.ancien.clone(), p.nouveau.clone(), forme(&p.ancien))];
    if sortie[0].2 == Forme::Chemin {
        sortie.push((format!("./{}", p.ancien), format!("./{}", p.nouveau), Forme::Chemin));
        sortie.push((p.ancien.replace('/', "\\"), p.nouveau.replace('/', "\\"), Forme::Chemin));
    }
    if !dossier.is_empty() {
        let r = relatif(dossier, &p.ancien);
        let f = if r.starts_with("../") { Forme::Chemin } else { Forme::Lien };
        sortie.push((r, if p.nouveau.is_empty() { String::new() } else { relatif(dossier, &p.nouveau) }, f));
    }
    if let (Some(ancien), Some(nouveau)) = (p.ancien.strip_suffix(".md"), p.nouveau.strip_suffix(".md")) {
        let nom = |x: &str| x.rsplit('/').next().unwrap().to_string();
        let (vieux, neuf) = (nom(ancien), nom(nouveau));
        let trouve = mem.resoudre(&neuf, None);
        let neuf = if trouve.len() == 1 && mem.notes[trouve[0]].chemin == p.nouveau { neuf } else { nouveau.to_string() };
        for (a, b) in [(vieux, neuf), (ancien.to_string(), nouveau.to_string())] {
            if mem.resoudre(&a, None).is_empty() {
                sortie.push((format!("[[{a}"), format!("[[{b}"), Forme::Interne));
                sortie.push((format!("[[{a}.md"), format!("[[{b}.md"), Forme::Interne));
            }
        }
    }
    sortie
}

/// Chaque endroit où une note en vigueur cite un fichier parti. `libre` dit si l'outil peut corriger cette note lui-même.
pub fn citations(mem: &Memoire, partis: &[Parti], autres: &[Note], libre: impl Fn(&Note) -> bool) -> Vec<Citation> {
    let mut sortie = vec![];
    if partis.is_empty() {
        return sortie;
    }
    for n in mem.actives().into_iter().filter(|n| !n.finie() && !archivee(n)).chain(autres) {
        let presents: Vec<_> = partis.iter().filter(|p| {
            let nom = p.ancien.rsplit('/').next().unwrap();
            n.texte.contains(nom.strip_suffix(".md").unwrap_or(nom))
        }).map(|p| (p, formes(mem, n, p))).collect();
        if presents.is_empty() {
            continue;
        }
        let lignes: Vec<&str> = n.texte.split('\n').collect();
        let passe = passees(mem, n, &lignes);
        for (k, ligne) in lignes.iter().enumerate().filter(|x| !passe[x.0]) {
            let entete = k + 1 < n.corps;
            let mut corrigee = ligne.to_string();
            for (p, formes) in &presents {
                let mut trouve = false;
                let mut essai = corrigee.clone();
                for (ancien, nouveau, forme) in formes {
                    let ou = places(&essai, ancien, *forme, entete);
                    trouve |= !ou.is_empty() && *forme != Forme::Interne || (p.sur && !ou.is_empty());
                    for i in ou.into_iter().rev().filter(|_| p.sur) {
                        essai.replace_range(i..i + ancien.len(), nouveau);
                    }
                }
                if !trouve || (!p.nouveau.is_empty() && ligne.contains(&p.nouveau)) {
                    continue; // la ligne dit déjà le nouveau chemin
                }
                let dit = PARTI_DIT.is_match(&sans_accents(&ligne.replace(p.ancien.rsplit('/').next().unwrap(), "")));
                if dit && !p.sur {
                    continue; // elle dit déjà qu'il est parti
                }
                let corrige = p.sur && !dit && libre(n);
                if corrige {
                    corrigee = essai;
                }
                sortie.push(Citation { chemin: n.chemin.clone(), ligne: k + 1, ancien: p.ancien.clone(), nouveau: p.nouveau.clone(),
                    avant: ligne.to_string(), corrigee: corrige.then(String::new) });
            }
            for c in sortie.iter_mut().rev().take_while(|c| c.chemin == n.chemin && c.ligne == k + 1).filter(|c| c.corrigee.is_some()) {
                c.corrigee = Some(corrigee.clone());
            }
        }
    }
    sortie
}

impl Citation {
    pub fn dire(&self) -> String {
        match self.nouveau.as_str() {
            "" => format!("cite {}, qui n'existe plus", self.ancien),
            n => format!("cite {}, sans doute devenu {n}", self.ancien),
        }
    }
}

/// Associe chaque fichier parti à son nouveau chemin, d'après l'empreinte que Git donne à son contenu.
pub fn associer(partis: &[(String, String)], nouveaux: &[(String, String)]) -> Vec<Parti> {
    let nom = |x: &str| x.rsplit('/').next().unwrap().to_string();
    let seul = |l: Vec<&(String, String)>| if l.len() == 1 { l[0].0.clone() } else { String::new() };
    partis.iter().map(|(ancien, contenu)| {
        let memes = nouveaux.iter().filter(|x| !contenu.is_empty() && x.1 == *contenu).collect();
        let certain = if partis.iter().filter(|x| x.1 == *contenu).count() == 1 { seul(memes) } else { String::new() };
        let sur = !certain.is_empty();
        let nouveau = if sur { certain } else { seul(nouveaux.iter().filter(|x| nom(&x.0) == nom(ancien)).collect()) };
        Parti { ancien: ancien.clone(), nouveau, sur }
    }).collect()
}

/// Les fichiers entiers qu'une note donne en preuve, sans fonction ni passage.
pub fn preuves_entieres(n: &Note) -> Vec<String> {
    n.champs.liste("preuves").iter().filter(|p| !p.contains("::") && !p.contains('#') && !p.contains("://")).map(|p| normaliser(p.trim())).collect()
}
