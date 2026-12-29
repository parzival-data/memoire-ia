//! Lecture d'une note : en-tête, sections, liens.

use crate::texte::*;
use crate::vocabulaire::Mots;
use chrono::NaiveDate;
use regex::Regex;
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::LazyLock;

type Resultat<T> = Result<T, String>;

macro_rules! regle {
    ($nom:ident, $motif:expr) => {
        static $nom: LazyLock<Regex> = LazyLock::new(|| Regex::new($motif).unwrap());
    };
}
regle!(CLE, r"^([\w-]+)\s*:(?:\s+(.*)|\s*)$");
// Un théorème ou une définition au début d'un paragraphe : `**Théorème 2.4 (Cesàro).**` ou `> [!theorem] Cesàro`.
regle!(ENCADRE, r"^(?:\*\*([^*]+)\*\*|>\s*\[![\w-]+\][+-]?\s+(.+))");
regle!(PUCE, r"^\s*-\s+");
regle!(COMMENTAIRE, r"\s+#.*$");
regle!(TITRE, r"^(#{1,6})\s+(.+?)\s*#*$");
regle!(LIEN, r"!?\[\[([^\]\n]+)\]\]");
regle!(LIEN_MD, r"\]\(<?([^)\s>#]+\.md)(?:#([^)>]*))?>?\)");
// `#L12` ou `#L12-L20` vise des lignes, pas un titre.
regle!(LIGNE_VISEE, r"^L\d+([-C]L?\d+)*$");
regle!(CODE, r"`[^`]*`");
// Le code et les formules : `$[[1,m]]$` n'est pas un lien. « 5 $ » n'ouvre pas une formule.
regle!(HORS_TEXTE, r"`[^`]*`|\$\$.*?\$\$|\$[^\s$](?:[^$]*[^\s$])?\$");
regle!(MISE_EN_FORME, r"[*`]|\b_+\B|\B_+\b|\[\[|\]\]|\]\([^)]*\)|\]\[[^\]]*\]|\[");

// « Superseded by [[b]] », « Remplacée en partie par [[b]] », « Cette décision remplace [[a]] », en début de ligne.
regle!(DIT_REMPLACE, concat!(
    r"(?i)^[\s*_-]*(?:\d{4}[.-]\d\d[.-]\d\d[\s:–—-]+)?(?:(statut|status)[\s*_]*:[\s*_]*)?(?:(?:obsol[èe]te?|deprecated|dépréciée?)[\s:,;(–—-]+)?",
    r"(?:(?:this|cette|ce|cet) [\w-]+ (?:was|is|has been|est|a été) )?(en partie |partiellement |partially |partly )?(?:",
    r"(superceded|superseded|replaced|obsoleted|remplacée?s?|abrogée?s?)|",
    r"(?:(?:cette (?:décision|note|règle|version)|this (?:decision|adr|note|document|record|rule)|elle|it) )?(remplace|supersedes|supercedes|replaces|abroge))\b",
    r"( en partie| partiellement| partially| partly| in part)?(.*)$"));
regle!(PAR, r"(?i)^(?:[:,]? \(?\d{4}-\d\d-\d\d\)?| (?:le|on|en|depuis|since) [^\[.]{1,30})? (?:by|par)\b");
regle!(CIBLE_DITE, r"\[\[([^\]\n]+)\]\]|\[[^\]]*\]\(<?([^)\s>#:]+(?:\.md|/))(?:#[^)>]*)?>?\)");
// « remplacé par 0045-suppression.md » : le nom du fichier, sans lien.
regle!(FICHIER_DIT, r"^\W*([\p{L}\d][\p{L}\d._/-]*\.md)\b");
regle!(NUMEROTEE, r"(?:^|/)\d{3,4}-\D[^/]*$");
regle!(DEFINITION, r"^\[[^\]]+\]: ");
regle!(NUMERO_DIT, r"(?i)^\W*(?:(?:la|the) )?(?:adr|rfc|décision|decision)[\s#n°-]*0*(\d{1,5})\b");
// Après la note remplacée : « Remplace [[a]] par [[b]] » ou « Remplace [[le filtre]] tous les ans » est une consigne, pas un remplacement.
regle!(FIN_DITE, r#"^[\s*_"')]*(?:$|[.,;:(—–]|(?:du|le|on|of|qui|depuis)\b)"#);

#[derive(Clone, Debug, PartialEq)]
pub enum Valeur {
    Texte(String),
    Liste(Vec<String>),
}

impl Valeur {
    pub fn vide(&self) -> bool {
        match self {
            Valeur::Texte(t) => t.is_empty(),
            Valeur::Liste(l) => l.is_empty(),
        }
    }
    pub fn liste(&self) -> Vec<String> {
        match self {
            Valeur::Texte(t) if t.is_empty() => vec![],
            Valeur::Texte(t) => vec![t.clone()],
            Valeur::Liste(l) => l.clone(),
        }
    }
    pub fn texte(&self) -> String {
        match self {
            Valeur::Texte(t) => t.clone(),
            Valeur::Liste(l) => l.join(", "),
        }
    }
}

/// Champs de l'en-tête, dans l'ordre du fichier.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Champs(pub Vec<(String, Valeur)>);

impl Champs {
    pub fn lire(&self, cle: &str) -> Option<&Valeur> {
        self.0.iter().find(|x| x.0 == cle).map(|x| &x.1).filter(|v| !v.vide())
    }
    pub fn texte(&self, cle: &str) -> String {
        self.lire(cle).map(Valeur::texte).unwrap_or_default()
    }
    pub fn liste(&self, cle: &str) -> Vec<String> {
        self.lire(cle).map(Valeur::liste).unwrap_or_default()
    }
    pub fn date(&self, cle: &str) -> Option<NaiveDate> {
        lire_date(&self.texte(cle))
    }
    pub fn poser(&mut self, cle: &str, v: Valeur) {
        match self.0.iter_mut().find(|x| x.0 == cle) {
            Some(x) => x.1 = v,
            None => self.0.push((cle.into(), v)),
        }
    }
}

fn scalaire(brut: &str) -> String {
    let brut = brut.trim();
    if let Some(g) = brut.chars().next().filter(|c| ['"', '\''].contains(c)) {
        let (mut texte, mut c) = (String::new(), brut[1..].char_indices().peekable());
        while let Some((i, x)) = c.next() {
            let suivant = c.peek().map(|s| s.1);
            if x == g && !(g == '\'' && suivant == Some('\'')) {
                // Après le guillemet fermant, seul un commentaire est permis.
                let suite = &brut[i + 2..];
                if suite.is_empty() || suite.starts_with([' ', '\t']) && suite.trim_start().starts_with('#') {
                    return texte;
                }
                break;
            }
            // `\"` et `\\` entre guillemets, `''` entre apostrophes. Le reste, comme `\lambda`, est gardé tel quel.
            let double = if g == '"' { x == '\\' && [Some('"'), Some('\\')].contains(&suivant) } else { x == g };
            texte.push(if double { c.next().unwrap().1 } else { x });
        }
    }
    COMMENTAIRE.replace(brut, "").into_owned()
}

/// Une valeur d'en-tête qui sera relue à l'identique : sur une ligne, entre guillemets seulement s'il le faut.
pub fn citer(texte: &str) -> String {
    let t = texte.split_whitespace().collect::<Vec<_>>().join(" ");
    let simple = t.starts_with(char::is_alphanumeric) && !t.contains(": ") && !t.contains(" #") && !t.ends_with(':');
    if simple { t } else { format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\"")) }
}

fn liste(brut: &str) -> Vec<String> {
    let brut = brut.trim();
    let (mut morceaux, mut courant, mut guillemet, mut niveau) = (vec![], String::new(), None, 0);
    let mut echappe = false;
    for c in brut[1..brut.len() - 1].chars() {
        if let Some(g) = guillemet {
            if c == g && !echappe {
                guillemet = None;
            }
            echappe = g == '"' && c == '\\' && !echappe;
        } else if (c == '"' || c == '\'') && courant.trim().is_empty() {
            guillemet = Some(c);
        } else if c == '[' {
            niveau += 1;
        } else if c == ']' {
            niveau -= 1;
        } else if c == ',' && niveau == 0 {
            morceaux.push(std::mem::take(&mut courant));
            continue;
        }
        courant.push(c);
    }
    morceaux.push(courant);
    morceaux.iter().filter(|m| !m.trim().is_empty()).map(|m| scalaire(m)).collect()
}

/// Une relation écrite sous forme de bloc : `- type: depend_de` puis `cible: sol`. Les deux noms ont des variantes courantes.
fn relation_en_bloc(bloc: &[(String, String)]) -> Option<(String, String)> {
    let valeur = |noms: &[&str]| bloc.iter().find(|x| noms.contains(&x.0.as_str())).map(|x| x.1.clone()).filter(|v| !v.is_empty());
    let cible = valeur(&["cible", "vers", "note", "target", "to"])?;
    let cible = if cible.contains("[[") { cible } else { format!("[[{cible}]]") };
    Some((valeur(&["type", "relation", "nom", "rel", "kind"])?, cible))
}

/// Le sous-ensemble de YAML utile (texte, listes). Rend les champs et la première ligne du corps.
pub fn lire_entete(lignes: &[&str]) -> (Champs, usize) {
    let (champs, corps, _) = analyser_entete(lignes);
    (champs, corps)
}

/// Rend aussi la première ligne que cet outil ne sait pas lire, 0 s'il a tout compris.
fn analyser_entete(lignes: &[&str]) -> (Champs, usize, usize) {
    let mut champs = Champs::default();
    if lignes[0].trim() != "---" {
        return (champs, 0, 0);
    }
    let Some(fin) = lignes.iter().skip(1).position(|l| l.trim() == "---").map(|i| i + 1) else {
        // Un simple trait en haut du texte n'est pas un en-tête, un champ juste dessous si.
        return (champs, 0, lignes.get(1).is_some_and(|l| CLE.is_match(l.trim())) as usize);
    };
    let (mut cle, mut incomprise) = (String::new(), 0);
    let mut bloc: Option<(usize, Vec<(String, String)>)> = None;
    let paire = |texte: &str| CLE.captures(texte.trim()).map(|t| (t[1].to_string(), scalaire(t.get(2).map_or("", |m| m.as_str()))));
    let finir = |bloc: &mut Option<(usize, Vec<(String, String)>)>, champs: &mut Champs, incomprise: &mut usize| {
        let Some((ligne, paires)) = bloc.take() else { return };
        match relation_en_bloc(&paires) {
            Some((nom, cible)) => {
                let mut l = champs.liste(&nom);
                l.push(cible);
                champs.poser(&nom, Valeur::Liste(l));
            }
            None if *incomprise == 0 => *incomprise = ligne,
            None => {}
        }
    };
    let (mut multiligne, mut vide) = (false, false);
    for (i, ligne) in lignes.iter().enumerate().take(fin).skip(1) {
        let mut perdue = false;
        if let Some(t) = CLE.captures(ligne) {
            finir(&mut bloc, &mut champs, &mut incomprise);
            cle = t[1].to_string();
            let brut = t.get(2).map_or("", |m| m.as_str()).trim();
            multiligne = [">", "|", ">-", "|-"].contains(&brut);
            vide = brut.is_empty();
            let v = if multiligne {
                Valeur::Texte(String::new())
            } else if brut.len() >= 2 && brut.starts_with('[') && brut.ends_with(']') {
                Valeur::Liste(liste(brut))
            } else {
                perdue = brut.starts_with('{') || (brut.starts_with('[') && !brut.contains(']'));
                Valeur::Texte(scalaire(brut))
            };
            champs.poser(&cle, v);
        } else if let Some(p) = PUCE.find(ligne).filter(|_| !cle.is_empty() && !multiligne) {
            finir(&mut bloc, &mut champs, &mut incomprise);
            let element = ligne[p.end()..].trim();
            if let Some(x) = paire(element) {
                bloc = Some((i + 1, vec![x]));
            } else if element.starts_with('{') && element.ends_with('}') {
                bloc = Some((i + 1, element[1..element.len() - 1].split(',').filter_map(paire).collect()));
            } else {
                let v = &mut champs.0.iter_mut().find(|x| x.0 == cle).unwrap().1;
                let mut l = v.liste();
                l.push(scalaire(element));
                *v = Valeur::Liste(l);
            }
        } else if let Some((_, paires)) = &mut bloc
            && let Some(x) = paire(ligne)
        {
            paires.push(x);
        } else if !cle.is_empty() && ligne.starts_with([' ', '\t']) {
            perdue = !ligne.trim().is_empty() && vide && !multiligne && CLE.is_match(ligne.trim());
            match &mut champs.0.iter_mut().find(|x| x.0 == cle).unwrap().1 {
                Valeur::Texte(t) => *t = format!("{t} {}", ligne.trim()).trim().to_string(),
                Valeur::Liste(_) => perdue = !ligne.trim().is_empty(),
            }
        } else {
            perdue = !ligne.trim().is_empty() && !ligne.trim().starts_with('#');
        }
        if perdue && incomprise == 0 {
            incomprise = i + 1;
        }
    }
    finir(&mut bloc, &mut champs, &mut incomprise);
    (champs, fin + 1, incomprise)
}

/// Retire le gras, les liens et le code, sans toucher aux formules.
pub fn sans_mise_en_forme(texte: &str) -> String {
    let (mut sortie, mut fin) = (String::new(), 0);
    for m in HORS_TEXTE.find_iter(texte).filter(|m| m.as_str().starts_with('$')) {
        sortie += &MISE_EN_FORME.replace_all(&texte[fin..m.start()], "");
        sortie += m.as_str();
        fin = m.end();
    }
    sortie + &MISE_EN_FORME.replace_all(&texte[fin..], "")
}

/// Noms de notes cités dans un champ de relation, avec ou sans [[ ]].
pub fn cibles(valeurs: &[String]) -> Vec<String> {
    let coins: &[char] = &['[', ']', '"', '\'', ' '];
    valeurs.iter().map(|v| v.trim().trim_matches(coins).split('|').next().unwrap().trim().trim_end_matches('#').to_string()).filter(|v| !v.is_empty()).collect()
}

/// Les clés écrites plusieurs fois dans un en-tête : on en lirait une et on en changerait une autre.
pub fn cles_en_double(texte: &str) -> Vec<String> {
    let lignes: Vec<&str> = texte.split('\n').collect();
    let (_, corps, _) = analyser_entete(&lignes);
    let mut vues = BTreeSet::new();
    let cles = lignes.iter().take(corps.saturating_sub(1)).skip(1).filter_map(|l| CLE.captures(l)).map(|c| c[1].to_string());
    cles.filter(|c| !vues.insert(c.clone())).collect::<BTreeSet<_>>().into_iter().collect()
}

/// Vrai si ce fichier existe et n'est pas en UTF-8 : le récrire perdrait ses accents pour de bon.
pub fn pas_en_utf8(chemin: &Path) -> bool {
    patienter(|| fs::read(chemin)).is_ok_and(|o| String::from_utf8(o).is_err())
}

pub fn dire_pas_en_utf8() -> &'static str {
    t!("ce fichier n'est pas en UTF-8 : ses accents sont mal lus, et l'outil n'y écrira rien. Enregistre-le en UTF-8", "this file is not in UTF-8: its accents are misread, and the tool will write nothing in it. Save it as UTF-8")
}

pub fn dire_en_double(cles: &[String]) -> String {
    f!("champ écrit deux fois dans l'en-tête : {}. Seul le dernier est lu : garde le bon", "field written twice in the header: {}. Only the last one is read: keep the right one", cles.join(", "))
}

fn autoriser(chemin: &Path) -> Resultat<()> {
    if pas_en_utf8(chemin) { Err(format!("{} : {}", chemin.display(), dire_pas_en_utf8())) } else { Ok(()) }
}

/// Écrit ces champs, ou les retire si leur valeur est vide, sous le nom que le projet leur donne si l'en-tête l'emploie déjà.
pub fn modifier_entete(chemin: &Path, mots: &Mots, nouveaux: &[(&str, &str)]) -> Resultat<()> {
    let _verrou = verrouiller(chemin);
    autoriser(chemin)?;
    let brut = patienter(|| fs::read_to_string(chemin)).map_err(|e| format!("{} : {e}", chemin.display()))?;
    let texte = brut.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let mut lignes: Vec<&str> = texte.split('\n').collect();
    let (_, mut debut, incomprise) = analyser_entete(&lignes);
    if debut == 0 && incomprise > 0 {
        return Err(f!("{} : en-tête non fermé. Ajoute une ligne « --- » après son dernier champ, puis recommence", "{}: unclosed header. Add a “---” line after its last field, then try again", chemin.display()));
    }
    if debut == 0 {
        lignes.splice(0..0, ["---", "---"]);
        debut = 2;
    }
    let mut entete: Vec<String> = lignes[1..debut - 1].iter().map(|l| l.to_string()).collect();
    for (cle, valeur) in nouveaux {
        let commence = |l: &String, cle: &str| l.strip_prefix(cle).is_some_and(|r| r.trim_start().starts_with(':'));
        let cle = mots.nom_ecrit(cle, |nom| entete.iter().any(|l| commence(l, nom)));
        let ligne = format!("{cle}: {valeur}");
        let a_ce_nom = |l: &String| commence(l, cle);
        if entete.iter().filter(|l| a_ce_nom(l)).count() > 1 {
            return Err(format!("{} : {}", chemin.display(), dire_en_double(&[cle.to_string()])));
        }
        match entete.iter().position(a_ce_nom) {
            None if valeur.is_empty() => {}
            Some(i) => {
                entete[i] = ligne;
                // La valeur précédente pouvait tenir sur plusieurs lignes.
                while entete.get(i + 1).is_some_and(|l| l.starts_with([' ', '\t']) || PUCE.is_match(l)) {
                    entete.remove(i + 1);
                }
                if valeur.is_empty() {
                    entete.remove(i);
                }
            }
            None => entete.push(ligne),
        }
    }
    let sortie = format!("---\n{}\n---\n{}", entete.join("\n"), lignes[debut..].join("\n"));
    remplacer(chemin, &sortie)
}

/// Sous Windows, un fichier qu'un autre programme lit ou remplace est refusé un court instant : on réessaie, 5 secondes au plus.
fn patienter<T>(faire: impl Fn() -> std::io::Result<T>) -> std::io::Result<T> {
    let mut essais = 0;
    loop {
        match faire() {
            Err(e) if essais < 200 && cfg!(windows) && (e.kind() == std::io::ErrorKind::PermissionDenied || e.raw_os_error() == Some(32)) => {
                essais += 1;
                std::thread::sleep(std::time::Duration::from_millis(25));
            }
            r => return r,
        }
    }
}

/// Le fichier à écrire : un lien symbolique reste un lien, c'est sa cible qui change.
/// `canonicalize` ne suit que le dossier : sur un fichier qu'un autre programme remplace au même instant,
/// Windows donne le chemin de l'ancien, déjà rangé parmi les fichiers supprimés, où rien ne s'écrit.
fn vrai_chemin(chemin: &Path) -> std::path::PathBuf {
    let mut c = chemin.to_path_buf();
    for _ in 0..16 {
        let Ok(cible) = fs::read_link(&c) else { break };
        c = c.parent().map(|d| d.join(&cible)).unwrap_or(cible);
    }
    match (c.parent().map(|d| patienter(|| fs::canonicalize(d))), c.file_name()) {
        (Some(Ok(dossier)), Some(nom)) => dossier.join(nom),
        _ => c,
    }
}

/// Un seul programme à la fois modifie ce fichier. Le verrou, hors du projet, tombe tout seul à la fin du programme.
/// Windows refuse de verrouiller un fichier ouvert en ajout seul : il faut aussi pouvoir le lire.
fn verrouiller(chemin: &Path) -> Option<fs::File> {
    let nom = format!("memoire-{}.verrou", empreinte(&vrai_chemin(chemin).to_string_lossy()));
    let f = patienter(|| fs::File::options().read(true).create(true).append(true).open(std::env::temp_dir().join(&nom))).ok()?;
    f.lock().ok()?;
    Some(f)
}

/// Un fichier déjà écrit à la façon de Windows le reste : changer chaque fin de ligne noierait dans Git la seule ligne modifiée.
fn sous_la_forme(chemin: &Path, texte: &str) -> String {
    let ancien = patienter(|| fs::read(chemin)).unwrap_or_default();
    let premiere = ancien.iter().position(|o| *o == b'\n');
    let texte = if premiere.is_some_and(|i| i > 0 && ancien[i - 1] == b'\r') { texte.replace("\r\n", "\n").replace('\n', "\r\n") } else { texte.to_string() };
    if ancien.starts_with("\u{feff}".as_bytes()) && !texte.starts_with('\u{feff}') { format!("\u{feff}{texte}") } else { texte }
}

/// Remplace un fichier d'un seul coup : un lecteur voit l'ancien texte ou le nouveau, jamais un fichier vide.
fn remplacer(chemin: &Path, texte: &str) -> Resultat<()> {
    let texte = &sous_la_forme(chemin, texte);
    let faire = || {
        let but = vrai_chemin(chemin);
        let dossier = but.parent().unwrap();
        fs::create_dir_all(dossier)?;
        let provisoire = dossier.join(format!(".memoire-{}-{}.tmp", std::process::id(), empreinte(&but.to_string_lossy())));
        // Chaque étape peut être refusée un instant, le fichier provisoire compris : un antivirus l'ouvre dès sa création.
        let ecrit = patienter(|| fs::write(&provisoire, texte)).and_then(|_| {
            if let Ok(m) = fs::metadata(&but) {
                patienter(|| fs::set_permissions(&provisoire, m.permissions()))?;
            }
            patienter(|| fs::rename(&provisoire, &but))
        });
        if ecrit.is_err() {
            let _ = fs::remove_file(&provisoire);
        }
        ecrit
    };
    faire().map_err(|e: std::io::Error| format!("{} : {e}", chemin.display()))
}

/// Remplace des lignes, si elles sont encore telles qu'on les a lues.
pub fn modifier_lignes(chemin: &Path, changees: &[(usize, &str, &str)]) -> Resultat<()> {
    let _verrou = verrouiller(chemin);
    autoriser(chemin)?;
    let texte = lire_texte(chemin)?;
    let mut lignes: Vec<&str> = texte.split('\n').collect();
    for (k, avant, apres) in changees {
        if lignes.get(k - 1) == Some(avant) {
            lignes[k - 1] = apres;
        }
    }
    remplacer(chemin, &lignes.join("\n"))
}

pub fn ecrire(chemin: &Path, texte: &str) -> Resultat<()> {
    let _verrou = verrouiller(chemin);
    remplacer(chemin, texte)
}

/// Crée un fichier, sans jamais en écraser un.
pub fn creer(chemin: &Path, texte: &str) -> Resultat<()> {
    let faire = || {
        fs::create_dir_all(chemin.parent().unwrap())?;
        fs::File::create_new(chemin)?.write_all(texte.as_bytes())
    };
    faire().map_err(|e: std::io::Error| match e.kind() {
        std::io::ErrorKind::AlreadyExists => f!("{} existe déjà", "{} already exists", chemin.display()),
        _ => format!("{} : {e}", chemin.display()),
    })
}

pub fn lire_texte(chemin: &Path) -> Resultat<String> {
    let octets = patienter(|| fs::read(chemin)).map_err(|e| format!("{} : {e}", chemin.display()))?;
    let texte = String::from_utf8_lossy(&octets);
    Ok(texte.strip_prefix('\u{feff}').unwrap_or(&texte).replace("\r\n", "\n"))
}

pub struct Section {
    pub titre: String,
    pub ligne: usize, // à partir de 1
    pub fin: usize,
    pub niveau: usize,
}

/// Un lien déclaré dans l'en-tête : le mot du projet, son sens commun et les notes visées.
pub struct Relation {
    pub nom: String,
    pub sens: String,
    pub cibles: Vec<String>,
}

/// « Status: Accepted », « - **Date** : 2024-02-03 », en tête d'une fiche.
static TETE_DITE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^[\s*_-]*(statut|status|date|created|start date)[\s*_]*:[\s*_]*(\w.*)$").unwrap());

/// Une ligne qui dit cette note remplacée par une autre, ou l'inverse.
pub struct Dit {
    pub remplacee: bool,
    pub en_partie: bool,
    /// Vrai si la ligne est un statut, donc parle de cette note à coup sûr.
    pub en_statut: bool,
    pub cibles: Vec<String>,
    /// Sans lien, le numéro de l'autre : « Superseded by ADR-0004 ».
    pub numero: Option<u32>,
    pub phrase: String,
}

impl Dit {
    fn lire(ligne: &str, en_statut: bool) -> Option<Dit> {
        // La plupart des lignes n'en parlent pas : un test rapide évite l'expression.
        if ligne.len() > 600 || !["emplac", "uperse", "uperce", "eplace", "brog", "bsolete"].iter().any(|m| ligne.contains(m)) {
            return None;
        }
        let ligne = CODE.replace_all(ligne, "");
        let c = DIT_REMPLACE.captures(&ligne)?;
        let remplacee = c.get(3).is_some();
        // « - Remplace [[le filtre]]. » dans une liste est une étape à faire. « Supersedes » ne se dit que d'un texte.
        let liste = ligne.trim_start().starts_with(['-', '*']) && !ligne.trim_start().starts_with("**");
        if liste && !en_statut && c.get(4).is_some_and(|m| !m.as_str().eq_ignore_ascii_case("supersedes")) {
            return None;
        }
        let mut suite = &c[6];
        if remplacee {
            suite = &suite[PAR.find(suite)?.end()..];
        }
        let (mut cibles, mut fin) = (vec![], 0);
        for m in CIBLE_DITE.captures_iter(suite) {
            let tout = m.get(0).unwrap();
            let entre = &suite[fin..tout.start()];
            let suivante = ["", ",", "et", "and", "&"].contains(&entre.trim().trim_matches(['*', '_']));
            if entre.len() > 60 || entre.contains(['.', ';', '!', '?']) || !cibles.is_empty() && !suivante {
                break;
            }
            cibles.push(m.get(1).or(m.get(2)).unwrap().as_str().split('|').next().unwrap().trim().replace("%20", " "));
            fin = tout.end();
        }
        if remplacee && cibles.is_empty() && let Some(f) = FICHIER_DIT.captures(suite) {
            cibles.push(f[1].to_string());
        }
        if !remplacee && !cibles.is_empty() && !FIN_DITE.is_match(&suite[fin..]) {
            return None;
        }
        let numero = NUMERO_DIT.captures(suite).filter(|_| cibles.is_empty()).and_then(|n| n[1].parse().ok());
        Some(Dit { remplacee, en_partie: c.get(2).or(c.get(5)).is_some(), en_statut: en_statut || c.get(1).is_some(), cibles, numero, phrase: sans_mise_en_forme(ligne.trim()) })
    }
}

/// Le sens d'un statut de fiche écrit dans le texte, dans une section qui ne contient que lui : « Accepté », « Deprecated », « Obsolète : … ».
/// Une phrase, comme « Accepté par le client, il reste à… », n'est pas un statut.
pub fn sens_dit(texte: &str) -> Option<&'static str> {
    let plat = sans_accents(texte);
    let mot = plat.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("");
    let suite = plat[mot.len()..].trim_start_matches(['*', '_']).trim_start();
    let seul = suite.chars().next().is_none_or(|c| !c.is_alphanumeric()) || texte.len() < 50 && ["le ", "on ", "par ", "by "].iter().any(|x| suite.starts_with(x));
    if !seul || texte.len() > 160 {
        return None;
    }
    let debuts = [
        ("valide", &["accept", "adopt", "approuv", "approved", "confirm", "valid", "implemented"][..]),
        ("propose", &["propos", "draft", "brouillon"][..]),
        ("remplace", &["supersed", "superced", "replaced", "remplac"][..]),
        ("clos", &["obsol", "deprec", "abandon", "caduque", "caduc"][..]),
        ("refuse", &["reject", "refus", "rejet"][..]),
    ];
    let sens = debuts.iter().find(|(_, mots)| mots.iter().any(|m| mot.starts_with(m)))?.0;
    // « Remplace l'ADR 9 » parle d'une autre note : celle-ci est en vigueur.
    (!["remplace", "remplacer", "supersedes", "supercedes"].contains(&mot)).then_some(sens)
}

/// Un statut écrit dans le texte qui dit la note pas encore, ou jamais, adoptée.
fn pas_adoptee(ligne: &str) -> bool {
    let plat = sans_accents(ligne);
    let mot = plat.trim_start_matches(|c: char| !c.is_alphanumeric());
    ["propos", "draft", "brouillon", "reject", "rejet", "refus"].iter().any(|x| mot.starts_with(x))
}

pub struct Note {
    pub id: String,
    pub chemin: String,
    pub champs: Champs,
    pub titre: String,
    pub resume: String,
    /// Faux si le résumé vient du premier paragraphe, faute de mieux.
    pub resume_ecrit: bool,
    /// Ligne de l'en-tête qui n'a pas pu être lue, 0 s'il n'y en a pas.
    pub incomprise: usize,
    pub corps: usize,
    pub theme: String,
    pub sections: Vec<Section>,
    pub liens: Vec<(String, usize)>,
    /// Les liens vers un titre précis, `[[note#titre]]` : la note, le titre et la ligne.
    pub titres_vises: Vec<(String, String, usize)>,
    pub relations: Vec<Relation>,
    /// Le sens commun du statut, quel que soit le mot du projet.
    pub sens: String,
    pub texte: String,
    pub taille: usize,
    /// Pour un objet, le numéro de sa ligne dans le fichier ; 0 pour une note.
    pub ligne: usize,
    /// Vrai pour une entrée de journal : un titre et le texte qui le suit, au lieu d'une ligne de tableau.
    pub entree: bool,
    /// Pour une entrée, la phrase qui parle d'un remplacement sans lien reconnu. On la montre, on ne la devine pas.
    pub remplacement_dit: String,
    /// Vrai si cette phrase dit que l'entrée en remplace une autre : elle est alors en vigueur.
    pub remplace_autre: bool,
    /// Pour une entrée, les liens « [Règle actuelle](#...) » vers celles qui la remplacent, et vrai si le reste de l'entrée tient encore.
    pub actuelles: (Vec<String>, bool),
    /// Pour une note, les remplacements que dit son texte, avant de savoir vers quelles notes ils mènent.
    pub dits: Vec<Dit>,
    /// Le statut et la date d'une fiche de décision qui les écrit dans son texte : « ## Status », « Accepted », « Date: 2024-02-03 ».
    pub statut_dit: String,
    /// Vrai si ce statut est seul dans une section « ## Status » ou « ## État » du début : la note parle alors bien d'elle-même.
    pub statut_en_section: bool,
    pub date_dite: Option<NaiveDate>,
    /// Vrai si une ligne de statut du texte la dit proposée ou refusée.
    pub en_attente: bool,
    /// Vrai si seul un texte la dit remplacée, sans que son en-tête le déclare.
    pub remplacee_dite: bool,
    /// Vrai si son type vient de son dossier, et non d'elle.
    pub type_du_dossier: bool,
    /// Pour une note qui contient des objets, son texte sans leurs lignes.
    pub sans_objets: Option<String>,
    /// Ses objets : identifiant, première et dernière ligne.
    pub objets: Vec<(String, usize, usize)>,
}

/// « dit par Ana le 2026-03-12 », « réunion du 12 mars 2026 » : une parole datée se cite, mais ne se contrôle pas.
pub fn orale(preuve: &str) -> bool {
    static DATE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b\d{4}-\d{2}-\d{2}\b|\b\d{1,2}/\d{1,2}/\d{4}\b|\b\d{1,2}(er)? \p{L}+ \d{4}\b|\b\p{L}+ \d{1,2}, \d{4}\b").unwrap());
    static FICHIER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"::|#|\.\w{1,8}$").unwrap());
    preuve.trim().contains(' ') && !FICHIER.is_match(preuve.trim()) && DATE.is_match(preuve)
}

impl Note {
    pub fn genre(&self) -> String {
        let t = self.champs.texte("type");
        if t.is_empty() { "note".into() } else { t }
    }
    /// Le sens commun du statut : c'est lui que lisent les contrôles et les autres projets.
    pub fn statut(&self) -> &str {
        &self.sens
    }
    /// Le statut tel que le projet l'écrit.
    pub fn mot_statut(&self) -> String {
        let ecrit = if self.est_objet() { String::new() } else { self.champs.texte("statut") };
        if self.est_objet() || ecrit.is_empty() && !self.statut_dit.is_empty() { crate::vocabulaire::dire_sens(&self.sens).into() } else { ecrit }
    }
    /// Plus rien à y revérifier.
    pub fn finie(&self) -> bool {
        ["remplace", "clos", "refuse"].contains(&self.statut())
    }
    pub fn aliases(&self) -> Vec<String> {
        self.champs.liste("aliases")
    }
    pub fn sujets(&self) -> Vec<String> {
        let s = self.champs.liste("sujets");
        if s.is_empty() { self.champs.liste("tags") } else { s }
    }
    pub fn maj(&self) -> Option<NaiveDate> {
        self.champs.date("maj").or(self.date_dite)
    }
    pub fn vue(&self) -> Option<NaiveDate> {
        self.maj().max(self.champs.date("verifie"))
    }
    /// Vrai si l'en-tête commence par « --- » sans jamais finir : aucun de ses champs n'est lu.
    pub fn entete_ouvert(&self) -> bool {
        self.corps == 0 && self.incomprise == 1
    }
    /// Vrai pour un modèle de fiche, comme `template.md`, dont les champs attendent d'être remplis : ses exemples ne sont pas des erreurs.
    pub fn modele_a_remplir(&self) -> bool {
        static TROU: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{[^{}\n]*\p{L}[^{}\n]*\}|\[[^\]\n]* \| [^\]\n]*\]|(?i:yyyy|aaaa)-?mm").unwrap());
        let nom = sans_accents(self.chemin.rsplit('/').next().unwrap());
        nom.trim_end_matches(".md").split(|c: char| !c.is_alphanumeric()).any(|m| ["template", "modele", "gabarit"].contains(&m)) && TROU.is_match(&self.texte)
    }
    /// Vrai si une des preuves peut se contrôler d'ici.
    pub fn a_une_preuve(&self) -> bool {
        self.champs.liste("preuves").iter().any(|p| !p.starts_with("http://") && !p.starts_with("https://") && !orale(p))
    }
    /// Vrai si le texte vient d'ailleurs : page web, message, document reçu.
    pub fn externe(&self) -> bool {
        ["externe", "external"].contains(&sans_accents(&self.champs.texte("origine")).as_str())
    }
    /// Vrai si la note se dit elle-même incertaine, par son champ `doute`.
    pub fn marquee_incertaine(&self) -> bool {
        let doute = self.champs.texte("doute");
        !doute.is_empty() && !["non", "no", "false", "faux", "0"].contains(&sans_accents(&doute).as_str())
    }
    pub fn etiquette(&self) -> String {
        let genre = self.genre();
        let mut x = vec![if genre == "note" { String::new() } else { genre }, self.mot_statut()];
        x.retain(|t| !t.is_empty());
        x.join(" · ")
    }
    /// Les notes visées par toutes les relations de ce sens.
    pub fn relation(&self, sens: &str) -> impl Iterator<Item = &String> {
        self.relations.iter().filter(move |r| r.sens == sens).flat_map(|r| &r.cibles)
    }
    /// Une ligne de tableau. Son chemin finit par son numéro de ligne, donc il reste unique.
    pub fn objet(id: &str, fichier: &str, ligne: usize, texte: &str, titre: String, champs: Champs) -> Note {
        let titre = court(sans_mise_en_forme(&titre).trim(), 200);
        Note {
            id: id.into(),
            chemin: format!("{fichier}:{ligne}"),
            sens: champs.texte("statut"),
            champs,
            resume: titre.clone(),
            resume_ecrit: true,
            incomprise: 0,
            titre,
            corps: 0,
            theme: String::new(),
            sections: vec![],
            liens: vec![],
            titres_vises: vec![],
            relations: vec![],
            taille: tokens(texte),
            texte: texte.trim().into(),
            ligne,
            entree: false,
            remplacement_dit: String::new(),
            remplace_autre: false,
            actuelles: (vec![], false),
            dits: vec![],
            en_attente: false,
            statut_dit: String::new(),
            statut_en_section: false,
            date_dite: None,
            remplacee_dite: false,
            type_du_dossier: false,
            sans_objets: None,
            objets: vec![],
        }
    }

    pub fn est_objet(&self) -> bool {
        self.ligne > 0
    }

    /// Le fichier où se trouve cette note ou cet objet.
    pub fn fichier(&self) -> &str {
        if self.est_objet() { self.chemin.rsplit_once(':').unwrap().0 } else { &self.chemin }
    }

    pub fn cherchable(&self) -> &str {
        self.sans_objets.as_deref().unwrap_or(&self.texte)
    }

    pub fn tete(&self) -> Vec<String> {
        if self.est_objet() {
            return [termes(&self.titre), vec![sans_accents(&self.id)]].concat();
        }
        termes(&format!("{} {} {}", self.titre, self.id, self.aliases().join(" ")))
    }
    pub fn milieu(&self) -> Vec<String> {
        let ailleurs = |s: &Section| self.objets.iter().any(|o| (o.1..=o.2).contains(&s.ligne));
        let sections: Vec<&str> = self.sections.iter().filter(|s| !ailleurs(s)).map(|s| s.titre.as_str()).collect();
        if self.est_objet() {
            return vec![]; // le titre dit déjà tout
        }
        termes(&format!("{} {} {}", self.resume, self.sujets().join(" "), sections.join(" ")))
    }

    /// Ce que dit la note, sans ses dates ni son statut : ce que lit une note qui en dépend.
    pub fn empreinte(&self) -> String {
        empreinte(&format!("{} {} {}", self.titre, self.resume, self.contenu(&self.texte)))
    }

    /// La même, vue par une note qui dépend de tout un registre : si elle en cite des lignes, les autres ne comptent pas.
    pub fn empreinte_pour(&self, lecteur: &Note) -> String {
        if self.objets.is_empty() {
            return self.empreinte();
        }
        let plat = sans_accents(&lecteur.texte);
        let cites: Vec<String> = self.objets.iter().filter(|o| citations(&plat, &sans_accents(&o.0)) > 0).map(|o| self.lignes(o.1, o.2)).collect();
        if cites.is_empty() {
            return self.empreinte();
        }
        empreinte(&format!("{} {} {} {}", self.titre, self.resume, self.contenu(self.cherchable()), cites.join(" ")))
    }

    /// Ce qu'un humain valide : le texte, plus ce sur quoi il s'appuie et ce qu'il remplace.
    /// Les objets d'un registre n'en font pas partie : chacun a son propre statut.
    pub fn empreinte_validee(&self) -> String {
        let liens = ["depend_de", "remplace"].map(|r| self.relation(r).cloned().collect::<Vec<_>>().join(", ")).join(" ; ");
        empreinte(&format!("{} {} {liens} {} {}", self.genre(), self.titre, self.resume, self.contenu(self.cherchable())))
    }

    pub fn lignes(&self, debut: usize, fin: usize) -> String {
        self.texte.split('\n').skip(debut - 1).take(fin + 1 - debut).collect::<Vec<_>>().join("\n")
    }

    /// Le paragraphe autour d'une ligne. Dans un tableau, l'en-tête et cette seule ligne.
    pub fn autour(&self, ligne: usize, budget: usize) -> Option<String> {
        let lignes: Vec<&str> = self.texte.split('\n').collect();
        let i = ligne.checked_sub(1).filter(|i| *i < lignes.len())?;
        let mut debut = i;
        let mut fin = i;
        let tableau = lignes[i].trim_start().starts_with('|');
        let suit = |l: &str| !l.trim().is_empty() && l.trim_start().starts_with('|') == tableau;
        if lignes[i].trim().is_empty() {
            return Some(String::new());
        }
        while debut > self.corps && suit(lignes[debut - 1]) {
            debut -= 1;
        }
        if tableau {
            // L'en-tête demandé, c'est le tableau entier, tant qu'il reste court.
            let entier: Vec<&str> = lignes[debut..].iter().copied().take_while(|l| suit(l)).collect();
            if i < debut + 2 && tokens(&entier.join("\n")) <= budget {
                return Some(entier.join("\n"));
            }
            let mut choisies = lignes[debut..(debut + 2).min(i)].to_vec();
            choisies.push(lignes[i]);
            return Some(choisies.join("\n"));
        }
        while fin + 1 < lignes.len() && suit(lignes[fin + 1]) {
            fin += 1;
        }
        let texte = lignes[debut..=fin].join("\n");
        Some(if tokens(&texte) > budget { lignes[i].into() } else { texte })
    }

    /// Les renvois de la partie qui contient cette ligne : « À lire avec : [[autre]] », « Touche [[regle]] : … ». Lire un seul paragraphe les cacherait.
    pub fn renvois(&self, ligne: usize) -> Vec<&str> {
        static RENVOI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\s>*_-]*(?:[^:|\[\]]{1,40}:[\s*_]*|(?i:touche|affects)\s+)\[\[").unwrap());
        let partie = self.objets.iter().map(|x| (x.1, x.2)).chain(self.sections.iter().map(|s| (s.ligne, s.fin)))
            .filter(|(a, b)| (*a..=*b).contains(&ligne)).min_by_key(|(a, b)| b - a);
        let Some((a, b)) = partie else { return vec![] };
        self.texte.split('\n').skip(a - 1).take(b + 1 - a).map(str::trim).filter(|l| RENVOI.is_match(l)).collect()
    }

    /// Les titres sous lesquels se trouve une section, du plus large au plus proche.
    pub fn parents(&self, s: &Section) -> Vec<&Section> {
        let mut sortie: Vec<&Section> = vec![];
        for x in self.sections.iter().take_while(|x| x.ligne < s.ligne) {
            sortie.retain(|p| p.niveau < x.niveau);
            sortie.push(x);
        }
        sortie.retain(|p| p.niveau < s.niveau);
        sortie
    }

    /// Le titre à écrire après `note#` : précédé de celui du dessus si un autre passage porte le même.
    pub fn adresse(&self, s: &Section) -> String {
        let double = self.sections.iter().filter(|x| x.titre == s.titre).count() > 1;
        match self.parents(s).last().filter(|_| double) {
            Some(p) => format!("{}#{}", p.titre, s.titre),
            None => s.titre.clone(),
        }
    }

    /// Les sections qui portent exactement ce titre. `Caution#Montant` précise sous quel titre.
    pub fn homonymes(&self, nom: &str) -> Vec<&Section> {
        let plat = |t: &str| espaces_simples(&sans_accents(t));
        let (dessus, titre) = nom.rsplit_once('#').unwrap_or(("", nom));
        self.sections.iter().filter(|s| plat(&s.titre) == plat(titre))
            .filter(|s| dessus.is_empty() || self.parents(s).iter().any(|p| plat(&p.titre) == plat(dessus))).collect()
    }

    /// Une section, ou à défaut un théorème, une définition ou un encadré, d'après un bout de son titre.
    /// Vrai si un lien « note#titre » mène quelque part : un titre, son ancre, un repère `<a id>` ou un bloc `^nom`.
    /// Vrai si une ancre Markdown, `#mon-titre` ou `#mon-titre-1`, mène à un titre de cette note.
    pub fn a_l_ancre(&self, ancre: &str) -> bool {
        self.a_le_titre(ancre) || ancre.rsplit_once('-').is_some_and(|(debut, k)| k.parse::<u32>().is_ok() && self.a_le_titre(debut))
    }

    pub fn a_le_titre(&self, titre: &str) -> bool {
        let lettres = |x: &str| sans_accents(x).chars().filter(|c| c.is_alphanumeric()).collect::<String>();
        let dernier = titre.rsplit('#').next().unwrap().trim(); // Obsidian écrit « note#partie#sous-partie »
        self.passage(dernier).is_some() || self.sections.iter().any(|s| lettres(&s.titre) == lettres(dernier))
            || lettres(&self.titre) == lettres(dernier) || self.texte.contains(dernier) && [format!("id=\"{dernier}\""), format!("name=\"{dernier}\""), dernier.to_string()].iter().any(|x| (x != dernier || x.starts_with('^')) && self.texte.contains(x.as_str()))
    }

    pub fn passage(&self, nom: &str) -> Option<Section> {
        let copie = |s: &Section| Section { titre: s.titre.clone(), ligne: s.ligne, fin: s.fin, niveau: s.niveau };
        if let Some(s) = self.homonymes(nom).first() {
            return Some(copie(s));
        }
        let cherche = espaces_simples(&sans_accents(nom));
        // « 2.1 » ne désigne pas « 2.10 ».
        let convient = |titre: &str| {
            let titre = espaces_simples(&sans_accents(titre));
            titre.match_indices(&cherche).any(|(i, m)| {
                !(m.ends_with(|c: char| c.is_ascii_digit()) && titre[i + m.len()..].starts_with(|c: char| c.is_ascii_digit()))
            })
        };
        if cherche.is_empty() {
            return None;
        }
        if let Some(s) = self.sections.iter().find(|s| convient(&s.titre)) {
            return Some(copie(s));
        }
        let lignes: Vec<&str> = self.texte.split('\n').collect();
        let titre = |l: &str| ENCADRE.captures(l).map(|c| c.get(1).or(c.get(2)).unwrap().as_str().to_string());
        let debut = (self.corps..lignes.len()).find(|i| titre(lignes[*i]).is_some_and(|t| convient(&t)))?;
        let encadre = lignes[debut].starts_with('>');
        let fin = (debut + 1..lignes.len()).find(|i| {
            let l = lignes[*i];
            if encadre { !l.starts_with('>') } else { TITRE.is_match(l) || ENCADRE.is_match(l) }
        }).unwrap_or(lignes.len());
        Some(Section { titre: titre(lignes[debut])?, ligne: debut + 1, fin, niveau: 7 })
    }

    pub fn contenu(&self, texte: &str) -> String {
        texte.split('\n').skip(self.corps).collect::<Vec<_>>().join("\n")
    }

    /// Pour chaque note dont celle-ci dépend, l'empreinte du texte connu à la dernière relecture.
    /// Les dépendances que personne n'a déclaré avoir relues, parmi celles que la note a encore.
    pub fn jamais_relu(&self) -> Vec<String> {
        let cles: Vec<String> = self.relation("depend_de").map(|x| crate::memoire::cle_relue(x)).collect();
        self.champs.liste("jamais_relu").into_iter().filter(|x| cles.contains(x)).collect()
    }
    pub fn relu_avec(&self) -> Vec<(String, String)> {
        self.champs.liste("relu_avec").iter().filter_map(|x| x.rsplit_once(" = ")).map(|(n, e)| (n.into(), e.into())).collect()
    }

    pub fn analyser(racine: &Path, rel: String, mots: &Mots) -> Resultat<Note> {
        let texte = lire_texte(&racine.join(&rel))?;
        Ok(Note::depuis(texte, rel, mots))
    }

    pub fn depuis(texte: String, rel: String, mots: &Mots) -> Note {
        let lignes: Vec<&str> = texte.split('\n').collect();
        let (mut champs, corps, incomprise) = analyser_entete(&lignes);
        mots.traduire(&mut champs);
        let (mut sections, mut liens): (Vec<Section>, Vec<(String, usize)>) = (vec![], vec![]);
        let mut titres_vises = vec![];
        let statut_ecrit = ["statut", "status"].map(|c| champs.texte(c)).into_iter().find(|x| !x.is_empty()).unwrap_or_default();
        let mut dits: Vec<Dit> = Dit::lire(&statut_ecrit, true).into_iter().collect();
        let mut en_attente = pas_adoptee(&statut_ecrit);
        let (mut statut_dit, mut statut_en_section, mut date_dite) = (String::new(), false, None);
        let (mut h1, mut ligne_h1, mut premier, mut faute_de_mieux, mut dans_code) = (String::new(), 0, "", "", "");
        for (i, ligne) in lignes.iter().enumerate().skip(corps) {
            let nue = ligne.trim_start();
            if nue.starts_with("```") || nue.starts_with("~~~") {
                let marque = &nue[..3];
                if dans_code == marque {
                    dans_code = "";
                } else if dans_code.is_empty() {
                    dans_code = marque;
                }
                continue;
            }
            if !dans_code.is_empty() {
                continue;
            }
            let en_statut = sections.last().is_some_and(|s| ["statut", "status", "etat"].contains(&sans_accents(&s.titre).as_str()));
            if ligne.starts_with('#') {
                if let Some(t) = TITRE.captures(ligne) {
                    if t[1].len() == 1 && h1.is_empty() {
                        (h1, ligne_h1) = (t[2].to_string(), i + 1);
                    } else {
                        sections.push(Section { titre: t[2].into(), ligne: i + 1, fin: lignes.len(), niveau: t[1].len() });
                    }
                    continue;
                }
            } else if premier.is_empty() && !nue.is_empty() && (!nue.starts_with(['|', '-', '*', '!', '<', '{', '$', '>']) || nue.starts_with("**")) && !DEFINITION.is_match(nue) {
                // La date et le statut d'une fiche ne la résument pas, sauf si elle ne dit rien d'autre.
                if nue.len() < 60 && TETE_DITE.is_match(nue) || en_statut && (sens_dit(nue).is_some() || sans_accents(nue).starts_with("amend") || Dit::lire(nue, true).is_some()) {
                    faute_de_mieux = if faute_de_mieux.is_empty() { nue } else { faute_de_mieux };
                } else {
                    premier = nue;
                }
            }
            dits.extend(Dit::lire(ligne, en_statut));
            if (sections.is_empty() || en_statut) && ligne.len() < 200 && let Some(c) = TETE_DITE.captures(nue) {
                if c.get(1).is_some_and(|m| !m.as_str().to_lowercase().starts_with("stat")) {
                    date_dite = date_dite.or(date_en_tete(&c[2]).map(|x| x.0));
                } else if statut_dit.is_empty() && c.get(1).is_some() {
                    statut_dit = c[2].to_string();
                }
            }
            if en_statut && statut_dit.is_empty() && nue.starts_with(|c: char| c.is_alphanumeric() || c == '*') {
                statut_dit = nue.trim_start_matches('*').to_string();
                // Une fiche numérotée, « 0006-etiquettes.md », peut finir par son statut.
                statut_en_section = sections.len() <= 3 || NUMEROTEE.is_match(&rel);
            }
            en_attente |= en_statut && pas_adoptee(ligne) || ligne.len() < 60 && sans_accents(ligne).trim_start_matches(['*', '_', '-', ' ', '>']).strip_prefix("stat").and_then(|x| x.split_once(':')).is_some_and(|x| ["ut", "us"].contains(&x.0.trim_matches(['*', ' '])) && pas_adoptee(x.1));
            if ligne.contains("[[") {
                let texte = HORS_TEXTE.replace_all(ligne, "");
                for m in LIEN.captures_iter(&texte) {
                    // `[[1]][ref]` et `[[1]](adresse)` sont des liens Markdown dont le texte est entre crochets.
                    let suite = &texte[m.get(0).unwrap().end()..];
                    if suite.starts_with('(') || suite.starts_with('[') && !suite.starts_with("[[") {
                        continue;
                    }
                    let avant = m[1].split('|').next().unwrap().split('#').next().unwrap();
                    let cible = avant.trim_end_matches('\\').trim();
                    if !cible.is_empty() {
                        if let Some((_, titre)) = m[1].split('|').next().unwrap().trim_end_matches('\\').split_once('#') {
                            titres_vises.push((cible.into(), titre.trim().into(), i + 1));
                        }
                        liens.push((cible.into(), i + 1));
                    }
                }
            }
            if ligne.contains(".md") {
                for m in LIEN_MD.captures_iter(&CODE.replace_all(ligne, "")) {
                    if !m[1].contains("://") {
                        let cible = m[1].replace("%20", " ");
                        if let Some(ancre) = m.get(2).map(|x| x.as_str().split(" \"").next().unwrap().trim()).filter(|a| !a.is_empty() && !LIGNE_VISEE.is_match(a)) {
                            titres_vises.push((cible.clone(), decoder(ancre), i + 1));
                        }
                        liens.push((cible, i + 1));
                    }
                }
            }
        }
        let premier = if premier.is_empty() { faute_de_mieux } else { premier };
        // Plusieurs titres de premier niveau : aucun n'est celui de la note, ce sont des sections.
        let plusieurs = sections.iter().any(|s| s.niveau == 1);
        if plusieurs {
            sections.push(Section { titre: h1.clone(), ligne: ligne_h1, fin: lignes.len(), niveau: 1 });
            sections.sort_by_key(|s| s.ligne);
        }
        for k in 0..sections.len() {
            if let Some(x) = sections[k + 1..].iter().find(|x| x.niveau <= sections[k].niveau) {
                sections[k].fin = x.ligne - 1;
            }
        }
        let (parent, nom) = rel.rsplit_once('/').unwrap_or(("", &rel));
        let declare = champs.texte("theme");
        let theme = if declare.is_empty() { parent.to_string() } else { declare.trim_matches('/').to_string() };
        let mut id = nom.strip_suffix(".md").unwrap().to_string();
        if ["index", "readme"].contains(&id.to_lowercase().as_str()) && !parent.is_empty() {
            id = parent.rsplit('/').next().unwrap().into();
        }
        let ou = |a: &str, b: &str| {
            let t = champs.texte(a);
            if t.is_empty() { champs.texte(b) } else { t }
        };
        let mut titre = ou("titre", "title");
        if titre.is_empty() && (plusieurs || h1.is_empty()) {
            titre = champs.texte("name");
        }
        if titre.is_empty() {
            titre = if h1.is_empty() { id.clone() } else { h1 };
        }
        let mut resume = ou("resume", "description");
        let resume_ecrit = !resume.is_empty();
        if resume.is_empty() && !premier.is_empty() {
            resume = court(&sans_mise_en_forme(premier), 160);
        }
        let relations = champs.0.iter().filter_map(|(nom, v)| {
            let sens = mots.relation(nom)?;
            let mut valeurs = v.liste();
            // Une simple citation peut aussi porter un texte libre, comme « contact: secrétariat ».
            valeurs.retain(|v| sens != "cite" || v.contains("[["));
            (!valeurs.is_empty()).then(|| Relation { nom: nom.clone(), sens: sens.into(), cibles: cibles(&valeurs) })
        }).collect();
        let statut = champs.texte("statut");
        let genre = ou("type", "type");
        let sens = mots.statut(if genre.is_empty() { "note" } else { &genre }, &statut).map_or(statut, str::to_string);
        let taille = tokens(&texte);
        Note { id, chemin: rel, champs, titre, resume, resume_ecrit, incomprise, corps, theme, sections, liens, titres_vises, relations, sens, taille, texte, ligne: 0, entree: false, remplacement_dit: String::new(), remplace_autre: false, actuelles: (vec![], false), dits, en_attente, statut_dit, statut_en_section, date_dite, remplacee_dite: false, type_du_dossier: false, sans_objets: None, objets: vec![] }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn essai(nom: &str, texte: &str) -> std::path::PathBuf {
        let f = std::env::temp_dir().join(format!("memoire-note-{}-{nom}.md", std::process::id()));
        fs::write(&f, texte).unwrap();
        f
    }

    #[test]
    fn creer_n_ecrase_rien() {
        let f = essai("creer", "déjà là");
        assert!(creer(&f, "autre").is_err());
        assert_eq!(fs::read_to_string(&f).unwrap(), "déjà là");
        fs::remove_file(f).unwrap();
    }

    #[test]
    fn une_ligne_changee_entre_temps_est_laissee() {
        let f = essai("lignes", "un\ndeux\n");
        modifier_lignes(&f, &[(1, "un", "1"), (2, "lu avant", "2")]).unwrap();
        assert_eq!(fs::read_to_string(&f).unwrap(), "1\ndeux\n");
        fs::remove_file(f).unwrap();
    }

    /// Sans verrou, deux écritures qui se croisent en perdent une.
    #[test]
    fn deux_ecritures_en_meme_temps_se_gardent_toutes() {
        let f = essai("verrou", "---\ntype: note\n---\n# Essai\n");
        std::thread::scope(|s| {
            for i in 0..8 {
                let f = &f;
                s.spawn(move || for j in 0..10 { modifier_lignes(f, &[]).unwrap(); let t = format!("c{i}_{j}"); modifier_entete(f, &Mots::default(), &[(&t, "vu")]).unwrap(); });
            }
        });
        let texte = fs::read_to_string(&f).unwrap();
        assert_eq!(texte.matches(": vu").count(), 80, "{texte}");
        fs::remove_file(f).unwrap();
    }
}
