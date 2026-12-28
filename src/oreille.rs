//! Un nom dicté s'écrit souvent comme il s'entend : « torréfaxion », « hind sight », « mem zéro ».
//!
//! On rapproche les mots de même son pour proposer le bon nom. Rien n'est remplacé en silence, et rien ne s'enregistre.

use crate::texte::{proches, sans_accents};

/// Du plus long au plus court : la première écriture reconnue l'emporte.
const SONS: [(&str, &str); 26] = [
    ("tion", "sion"), ("sch", "S"), ("eau", "o"), ("cqu", "k"), ("ph", "f"), ("qu", "k"), ("ck", "k"), ("ch", "S"), ("sh", "S"),
    ("au", "o"), ("ai", "e"), ("ei", "e"), ("ay", "e"), ("ey", "e"), ("ce", "se"), ("ci", "si"), ("cy", "si"), ("ge", "je"),
    ("gi", "ji"), ("gy", "ji"), ("x", "ks"), ("c", "k"), ("q", "k"), ("y", "i"), ("z", "s"), ("w", "v"),
];
const CHIFFRES: [&str; 10] = ["zero", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf"];

/// Ce qu'on entend, à peu près : sans accents, sans espaces, sans lettres doubles ni finale muette.
pub fn son(texte: &str) -> String {
    let mut plat = String::new();
    for c in sans_accents(texte).chars().filter(|c| c.is_alphanumeric()) {
        match c.to_digit(10) {
            Some(k) => plat += CHIFFRES[k as usize],
            None => plat.push(c),
        }
    }
    let mut dit = String::new();
    let mut reste = plat.as_str();
    while let Some(c) = reste.chars().next() {
        let (lu, entendu) = SONS.iter().find(|x| reste.starts_with(x.0)).map_or((c.len_utf8(), c.to_string()), |x| (x.0.len(), x.1.into()));
        for e in entendu.chars().filter(|e| *e != 'h') {
            if !dit.ends_with(e) {
                dit.push(e);
            }
        }
        reste = &reste[lu..];
    }
    // « boites » s'entend « boit », « bois » s'entend « boi » : après un e muet, la consonne compte.
    let sans_s = dit.strip_suffix('s').unwrap_or(&dit);
    let court = sans_s.strip_suffix('e').or_else(|| sans_s.strip_suffix(['t', 'd'])).unwrap_or(sans_s);
    if court.chars().count() < 3 { dit } else { court.into() }
}

/// Les noms qui ressemblent à ce mot : ceux de même son d'abord, puis ceux d'une écriture voisine.
pub fn voisins(mot: &str, choix: &[String], nombre: usize, seuil: f64) -> Vec<String> {
    let dit = son(mot);
    let mut sortie: Vec<String> = choix.iter().filter(|x| dit.len() > 2 && x.len().abs_diff(mot.len()) < 8 && son(x) == dit).take(nombre).cloned().collect();
    for p in proches(&sans_accents(mot), choix, nombre, seuil) {
        if sortie.len() < nombre && !sortie.contains(&p) {
            sortie.push(p);
        }
    }
    sortie
}

/// Les suites d'un à trois mots de la demande, avec leur son : un nom a pu être coupé en deux.
pub fn suites(demande: &str) -> Vec<(String, String)> {
    let mots: Vec<&str> = demande.split(|c: char| !c.is_alphanumeric()).filter(|m| !m.is_empty()).collect();
    (1..=3).rev().flat_map(|k| mots.windows(k)).map(|m| (m.join(" "), son(&m.concat()))).filter(|x| x.1.chars().count() > 3).collect()
}

/// Les noms entendus dans une phrase, chacun avec les mots qui l'ont dit.
pub fn entendus<'a>(demande: &str, noms: impl Iterator<Item = &'a str>) -> Vec<(String, &'a str)> {
    let suites = suites(demande);
    noms.filter_map(|n| {
        let dit = son(n);
        suites.iter().find(|s| s.1 == dit).map(|s| (s.0.clone(), n))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_mots_de_meme_son_se_rejoignent() {
        for (dicte, ecrit) in [("torréfaxion", "torrefaction"), ("voiajer", "voyager"), ("mem zéro", "mem0"), ("graf rag", "graphrag"), ("budjet", "budget"), ("claude mème", "claude-mem"), ("bou tique", "boutique")] {
            assert_eq!(son(dicte), son(ecrit), "{dicte}");
        }
        for (a, b) in [("cout", "stock"), ("vente", "vernis"), ("bois", "boite"), ("client", "calendrier")] {
            assert_ne!(son(a), son(b), "{a}");
        }
    }
}
