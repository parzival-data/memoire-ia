//! L'audit : deux notes sans lien peuvent se contredire sans que l'outil le voie, une IA les relit toutes.
//!
//! L'outil donne le texte entier par pages, retient la date du dernier audit et propose le suivant. Il ne le lance jamais.

use crate::memoire::Memoire;
use crate::note::{self, Note, lire_texte};
use crate::propager::engage;
use crate::texte::date_du_jour;
use crate::{Demande, montrer, noms_depuis};
use chrono::NaiveDate;
use serde_json::json;
use std::collections::{BTreeSet, HashSet};

type Resultat<T> = Result<T, String>;

/// Une page tient dans une seule réponse : au-delà, l'application d'une IA coupe le texte sans toujours le dire.
const PAGE: usize = 25_000;

/// Notes changées sans être suivies, puis décisions, à partir desquelles un audit se propose. Un compromis de coût, réglable sous `[audit]`.
const SEUILS: [(&str, usize); 2] = [("notes", 100), ("decisions", 10)];

fn date(mem: &Memoire, cle: &str) -> Option<NaiveDate> {
    mem.config.section("audit").find(|x| x.0 == cle).and_then(|x| x.1.as_str().map(str::to_string).or_else(|| x.1.as_datetime().map(|d| d.to_string())))
        .and_then(|d| d.parse().ok())
}

fn seuil(mem: &Memoire, k: usize) -> usize {
    let (cle, defaut) = SEUILS[k];
    mem.config.section("audit").find(|x| x.0 == cle).and_then(|x| x.1.as_integer()).map_or(defaut, |n| n.max(0) as usize)
}

/// Une règle ou une décision qui s'applique : une simple proposition ne contredit encore personne.
fn en_vigueur(mem: &Memoire, n: &Note) -> bool {
    engage(mem, n) && mem.dictee_a_la_place(n).is_none() && (n.statut() != "propose" || !n.champs.texte("decide_par").is_empty())
}

/// Ce qu'un audit relit : le journal raconte le passé, une note finie ne vaut plus, un modèle attend d'être rempli.
fn relisibles(mem: &Memoire) -> Vec<&Note> {
    mem.notes.iter().filter(|n| !n.est_objet() && !n.finie() && !n.modele_a_remplir() && !mem.est_journal(n)).collect()
}

/// Les décisions nouvelles depuis le dernier audit complet, et les notes changées depuis le dernier audit que rien d'autre ne surveille.
fn changements(mem: &Memoire) -> (usize, usize) {
    let (dernier, complet) = (date(mem, "dernier"), date(mem, "dernier_complet"));
    let decisions = mem.notes.iter().filter(|n| en_vigueur(mem, n) && (complet.is_none() || n.maj() > complet)).count();
    let touchees = dernier.map(|d| noms_depuis(&mem.racine, d)).unwrap_or_default();
    let notes = relisibles(mem).into_iter().filter(|n| !engage(mem, n) && !mem.suivie(n) && (dernier.is_none() || n.maj() > dernier || touchees.contains(&n.chemin))).count();
    (decisions, notes)
}

/// Ce que relit un audit court. Le jour même du dernier, mieux vaut relire une note de trop. Sans date, rien ne dit qu'elle n'a pas changé.
fn a_relire<'a>(mem: &Memoire, notes: Vec<&'a Note>) -> Vec<&'a Note> {
    let Some(dernier) = date(mem, "dernier") else { return notes };
    let touchees: HashSet<String> = noms_depuis(&mem.racine, dernier);
    notes.into_iter().filter(|n| n.maj().is_none_or(|d| d >= dernier) || touchees.contains(&n.chemin)).collect()
}

/// Une ligne à dire à l'humain quand assez de choses ont changé.
pub fn proposer(mem: &Memoire) -> Option<String> {
    if mem.config.dehors {
        return None;
    }
    let (decisions, notes) = changements(mem);
    let assez = |n: usize, k: usize| seuil(mem, k) > 0 && n >= seuil(mem, k);
    let quoi = match date(mem, "dernier") {
        _ if !assez(decisions, 1) && !assez(notes, 0) => return None,
        None => f!("Aucun audit encore, et {decisions} décisions ou règles, {notes} notes que rien ne surveille", "No audit yet, and {decisions} decisions or rules, {notes} notes that nothing watches"),
        _ if assez(decisions, 1) => f!("{decisions} décisions ou règles nouvelles depuis le dernier audit complet", "{decisions} new decisions or rules since the last full audit"),
        Some(d) => f!("{notes} notes changées depuis l'audit du {d}, que rien ne surveille : un audit court suffit", "{notes} notes changed since the audit of {d}, that nothing watches: a short audit is enough"),
    };
    Some(f!("Audit : {quoi}. Propose-le à l'humain, sans le lancer toi-même. S'il est d'accord : « memoire audit ».", "Audit: {quoi}. Suggest it to the human, without starting it yourself. If they agree: “memoire audit”."))
}

/// `memoire audit` dit où en est la mémoire et donne la méthode, `--fait` note l'audit terminé.
pub fn audit(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    if d.a("fait") {
        let complet = match d.option("fait") {
            "complet" | "full" => true,
            "court" | "short" => false,
            _ => return Err(t!("Écris « --fait complet » ou « --fait court »", "Write “--finished full” or “--finished short”").into()),
        };
        if !complet && date(mem, "dernier_complet").is_none() {
            return Err(t!("Le premier audit doit être complet : le court ne relit que ce qui a changé depuis", "The first audit must be a full one: the short one only reads what has changed since").into());
        }
        let jour = date_du_jour().to_string();
        let cles: &[&str] = if complet { &["dernier", "dernier_complet"] } else { &["dernier"] };
        let fichier = mem.racine.join("memoire.toml");
        let texte = cles.iter().fold(if fichier.is_file() { lire_texte(&fichier)? } else { String::new() }, |t, cle| regler(&t, cle, &jour));
        // Un fichier que l'outil ne sait pas compléter reste tel quel.
        texte.parse::<toml::Table>().map_err(|e| format!("memoire.toml : {e}"))?;
        note::ecrire(&fichier, &texte)?;
        *s += &f!("Audit du {jour} noté dans memoire.toml, sous [audit].\n", "Audit of {jour} recorded in memoire.toml, under [audit].\n");
        return Ok(());
    }
    let (decisions, notes) = changements(mem);
    let court = a_relire(mem, relisibles(mem).into_iter().filter(|n| !en_vigueur(mem, n)).collect()).len();
    let dit = |cle: &str| date(mem, cle).map_or(t!("jamais", "never").to_string(), |d| d.to_string());
    *s += &f!("Dernier audit : {}. Dernier audit complet : {}. Depuis : {decisions} décisions ou règles nouvelles, {notes} notes changées que rien ne surveille. Un audit court relirait {court} notes.\n\n{}",
              "Last audit: {}. Last full audit: {}. Since then: {decisions} new decisions or rules, {notes} changed notes that nothing watches. A short audit would read {court} notes.\n\n{}",
              dit("dernier"), dit("dernier_complet"), t!(include_str!("audit.fr.md"), include_str!("audit.en.md")));
    Ok(())
}

/// Écrit une date sous `[audit]`, sans toucher au reste du fichier ni à ses commentaires.
fn regler(texte: &str, cle: &str, jour: &str) -> String {
    let neuve = format!("{cle} = \"{jour}\"");
    let mut lignes: Vec<String> = texte.trim_end().split('\n').map(str::to_string).collect();
    let Some(titre) = lignes.iter().position(|l| l.split('#').next().unwrap().trim() == "[audit]") else {
        return format!("{}\n\n[audit]\n{neuve}\n", texte.trim_end()).trim_start().to_string();
    };
    let fin = lignes.iter().skip(titre + 1).position(|l| l.trim_start().starts_with('[')).map_or(lignes.len(), |k| titre + 1 + k);
    match (titre + 1..fin).find(|k| lignes[*k].split('=').next().unwrap().trim() == cle) {
        Some(k) => lignes[k] = neuve,
        None => lignes.insert(titre + 1, neuve),
    }
    lignes.join("\n") + "\n"
}

/// Une note entière sur une ligne. Son résumé n'y est que s'il donne un nombre absent du texte : c'est là qu'une ancienne valeur se cache.
fn en_une_ligne(mem: &Memoire, n: &Note) -> String {
    let texte: Vec<String> = n.cherchable().split('\n').skip(n.corps).map(str::trim).filter(|l| !l.is_empty() && !l.starts_with("# "))
        .map(|l| if l.starts_with("##") { format!("§ {} :", l.trim_start_matches('#').trim()) } else { l.to_string() }).collect();
    let texte = texte.join(" ");
    let nombres = |t: &str| t.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).map(str::to_string).collect::<BTreeSet<String>>();
    let resume = match () {
        _ if texte.is_empty() => n.resume.clone(),
        _ if !nombres(&n.resume).is_subset(&nombres(&texte)) => f!(" (résumé : {})", " (summary: {})", n.resume),
        _ => String::new(),
    };
    let etiquette = n.etiquette();
    let etiquette = if etiquette.is_empty() { etiquette } else { format!(" [{etiquette}{}]", mem.precision(n)) };
    f!("- {}{etiquette} : {texte}{resume}", "- {}{etiquette}: {texte}{resume}", n.id)
}

/// `memoire relire <page>` : les règles en vigueur, puis le texte de toutes les notes, ou de celles qui ont changé depuis le dernier audit.
pub fn relire(mem: &Memoire, d: &Demande, s: &mut String) -> Resultat<()> {
    if d.a("changees") && date(mem, "dernier").is_none() {
        return Err(t!("Aucun audit n'est noté : commence par un audit complet, « memoire relire 1 »", "No audit is recorded: start with a full audit, “memoire reread 1”").into());
    }
    let (regles, notes): (Vec<&Note>, Vec<&Note>) = relisibles(mem).into_iter().partition(|n| en_vigueur(mem, n));
    let total = notes.len();
    let notes = if d.a("changees") { a_relire(mem, notes) } else { notes };
    let mut lignes = vec![f!("# Règles et décisions en vigueur ({})", "# Rules and decisions in force ({})", regles.len())];
    lignes.extend(regles.iter().map(|n| en_une_ligne(mem, n)));
    lignes.push(if d.a("changees") { f!("# Notes changées depuis le dernier audit ({} sur {total})", "# Notes changed since the last audit ({} out of {total})", notes.len()) } else { format!("# Notes ({total})") });
    lignes.extend(notes.iter().map(|n| en_une_ligne(mem, n)));
    let pages = paginer(&lignes);
    let voulue = match d.mots.first() {
        None => 1,
        Some(x) => x.parse::<usize>().ok().filter(|k| (1..=pages.len()).contains(k)).ok_or_else(|| f!("Page attendue : un nombre de 1 à {}", "Expected page: a number from 1 to {}", pages.len()))?,
    };
    let option = if d.a("changees") { t!("--changees ", "--changed ") } else { "" };
    let suite = if voulue < pages.len() {
        f!("(page {voulue} sur {} : « memoire relire {option}{} »)", "(page {voulue} of {}: “memoire reread {option}{}”)", pages.len(), voulue + 1)
    } else {
        f!("(page {voulue} sur {}, la dernière. Ni le journal ni les notes closes ou remplacées n'y sont.)", "(page {voulue} of {}, the last one. Neither the journal nor closed or replaced notes are included.)", pages.len())
    };
    montrer(s, d, json!({"page": voulue, "pages": pages.len(), "texte": pages[voulue - 1]}), format!("{}\n{suite}", pages[voulue - 1]));
    Ok(())
}

/// Rien n'est coupé : une note plus longue qu'une page continue sur la suivante.
fn paginer(lignes: &[String]) -> Vec<String> {
    let mut pages = vec![String::new()];
    let mut place = PAGE;
    for l in lignes {
        let lettres: Vec<char> = l.chars().collect();
        for (k, bout) in lettres.chunks(PAGE).enumerate() {
            if bout.len() + 1 > place && place < PAGE {
                pages.push(String::new());
                place = PAGE;
            }
            let page = pages.last_mut().unwrap();
            if !page.is_empty() {
                page.push('\n');
            }
            page.push_str(if k > 0 { t!("(suite) ", "(continued) ") } else { "" });
            page.extend(bout);
            place = place.saturating_sub(bout.len() + 1);
        }
    }
    pages
}
