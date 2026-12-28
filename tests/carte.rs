//! La carte du code : où est chaque fonction, qui s'en sert, et les notes qui en parlent.

mod outils;
use outils::Essai;

fn dit(e: &Essai, mots: &[&str], attendus: &[&str], absents: &[&str]) {
    let (code, texte) = e.lancer("p", mots);
    assert_eq!(code, 0, "{texte}");
    for x in attendus {
        assert!(texte.contains(x), "« {x} » absent de {mots:?} :\n{texte}");
    }
    for x in absents {
        assert!(!texte.contains(x), "« {x} » en trop dans {mots:?} :\n{texte}");
    }
}

fn projet(nom: &str) -> Essai {
    let e = Essai::nouveau(nom);
    e.projet("p", &[], &[]);
    e
}

fn boutique(nom: &str) -> Essai {
    let e = projet(nom);
    e.ecrire("p/src/prix.py", "TAUX = 0.2\n\n\ndef total(x):\n    def local(y):\n        return y\n    return local(x) * (1 + TAUX)\n\n\nclass Panier:\n    def somme(self):\n        return total(1)\n\n    def dire(self):\n        return f\"{self.somme()} euros\"\n");
    e.ecrire("p/src/caisse.py", "from .prix import total as calcul\nfrom . import prix\n\n\ndef payer(x):\n    # total(x) dans un commentaire ne compte pas\n    return calcul(x) + prix.Panier().somme()\n\n\ndef total_du_jour():\n    return \"total(3)\"\n");
    e.ecrire("p/tests/test_caisse.py", "from src.caisse import payer\n\n\ndef test_payer():\n    assert payer(1)\n");
    e.ecrire("p/outils/seul.py", "def total():\n    return 0\n");
    e.note("p/decisions/tva", "type: decision\nstatut: valide\npreuves: [\"src/prix.py#total\"]\n", "La TVA est comptée une fois.");
    e.note("p/notes/caisse", "type: note\n", "Le paiement est dans src/caisse.py.");
    e
}

#[test]
fn une_fonction_dit_qui_s_en_sert_et_quelle_decision_en_parle() {
    let e = boutique("carte-fonction");
    dit(&e, &["code", "src/prix.py#total"], &["src/prix.py:4 à 7", "Se sert de : ici (TAUX)", "src/caisse.py (payer)", "ici (Panier.somme)", "1 qui passent par d'autres", "- tva [decision · valide]"], &["total_du_jour", "Peut-être", "- caisse"]);
    // Un nom défini deux fois montre les deux, sans choisir.
    dit(&e, &["code", "total"], &["src/prix.py:4", "outils/seul.py:1", "Aucune utilisation trouvée"], &[]);
    dit(&e, &["impact", "src/prix.py#total"], &["src/caisse.py (payer)", "- tva"], &[]);
    // Une méthode appelée par `self`, même dans une chaîne formatée.
    dit(&e, &["code", "Panier.somme"], &["Panier.dire"], &[]);
}

#[test]
fn le_projet_un_dossier_puis_un_fichier() {
    let e = boutique("carte-niveaux");
    dit(&e, &["code"], &["4 fichiers", "- src/ : 2 fichier(s)", "notes : caisse, tva", "- tests/ : 1 fichier(s), 1 définitions · se sert de src/", "Plus près : memoire code"], &["local"]);
    dit(&e, &["code", "src"], &["- caisse.py : payer, total_du_jour · se sert de prix.py", "- prix.py : TAUX, total, Panier · sert à caisse.py", "- tva"], &["local"]);
    dit(&e, &["code", "caisse.py"], &["Définit : payer :5, total_du_jour :10", "Importe : src/prix.py", "Utilisé par : tests/test_caisse.py (test_payer)", "Tests du fichier : tests/test_caisse.py", "- caisse [note]"], &[]);
    dit(&e, &["impact", "src/caisse.py"], &["caisse (notes/caisse.md) mentionne", "Dans le code :", "tests/test_caisse.py"], &[]);
    dit(&e, &["vue"], &["Code : 4 fichier(s)"], &[]);
    let (code, texte) = e.lancer("p", &["code", "payé"]);
    assert!(code == 2 && texte.contains("Proche : ") && texte.contains("payer"), "{texte}");
    let (_, json) = e.lancer("p", &["code", "src/prix.py", "--json"]);
    assert!(json.contains(r#""vise":"total""#) && json.contains(r#""sur":true"#), "{json}");
}

#[test]
fn un_projet_sans_code_n_en_entend_pas_parler() {
    let e = projet("carte-sans-code");
    e.note("p/notes/semis", "type: note\n", "Semer en mars.");
    let (_, vue) = e.lancer("p", &["vue"]);
    assert!(!vue.contains("Code"), "{vue}");
    let (code, texte) = e.lancer("p", &["code"]);
    assert!(code == 2 && texte.contains("Aucun fichier de code"), "{texte}");
}

/// Un raccourci d'import, un fichier qui en fait suivre un autre, une page, un modèle de texte, un objet sans type connu.
#[test]
fn en_javascript_et_en_typescript() {
    let e = projet("carte-js");
    e.ecrire("p/src/logique/prix.ts", "type Prix = { v: number };\nexport const total = (p: Prix): number => {\n  return p.v;\n};\nexport class Panier<T extends { id: number }> {\n  vider(\n    tout: boolean,\n  ): void {\n    this.compter();\n  }\n  compter() { return 1; }\n}\nexport default Panier;\n");
    e.ecrire("p/src/logique/index.ts", "export * from \"./prix\";\nexport * as prix from \"./prix\";\n");
    e.ecrire("p/src/ecran.tsx", "import { total, prix } from \"@/logique\";\nimport React from \"react\";\n\nexport function Ecran() {\n  return <p>L'écran : {`${total(1)} euros`}</p>;\n}\nexport const Titre = () => <Ecran a={1} b=\"x\">\n  <b>{prix.total(2)}</b>\n</Ecran>;\nexport function fermer(x) {\n  x.compter();\n}\n");
    e.ecrire("p/src/autre.js", "const { total: t } = require('./logique/prix');\nfunction suite() { return t(3); }\n");
    e.ecrire("p/index.html", "<script src=\"src/autre.js\"></script>\n");
    dit(&e, &["code", "src/logique/prix.ts#total"], &["src/autre.js (suite)", "src/ecran.tsx (Ecran, Titre)"], &["fermer"]);
    dit(&e, &["code", "Panier.compter"], &["ici (Panier.vider)", "Peut-être utilisé par (même nom, lien non prouvé) : src/ecran.tsx (fermer)"], &[]);
    dit(&e, &["code", "Ecran"], &["ici (Titre)"], &[]);
    dit(&e, &["code", "src/autre.js"], &["Utilisé par : index.html"], &[]);
}

#[test]
fn les_autres_langages_suivis() {
    let e = projet("carte-langages");
    e.ecrire("p/rs/main.rs", "mod prix;\nuse crate::prix::{total, Panier as P};\nuse regex::Regex;\n\nfn main() {\n    total(1);\n    prix::arrondi(2);\n    P::vide();\n}\n");
    e.ecrire("p/rs/prix.rs", "pub struct Panier;\n\nimpl Panier {\n    pub fn vide() -> Panier { Panier }\n}\n\npub fn total(x: i32) -> i32 { x }\npub fn arrondi(x: i32) -> i32 { x }\n");
    e.ecrire("p/c/prix.h", "int taxe(int x);\n");
    e.ecrire("p/c/prix.c", "#include \"prix.h\"\n\nint taxe(int x) {\n  return x;\n}\n");
    e.ecrire("p/c/main.c", "#include \"prix.h\"\n\nint main(void) {\n  return taxe(2);\n}\n");
    e.ecrire("p/java/app/Stock.java", "package app;\n\npublic class Stock {\n  public static int reste(int x) {\n    return x;\n  }\n}\n");
    e.ecrire("p/java/app/Vente.java", "package app;\n\npublic class Vente {\n  void vendre() {\n    Stock.reste(1);\n  }\n}\n");
    e.ecrire("p/r/outils.R", "moyenne.simple <- function(x) {\n  sum(x) / length(x)\n}\n");
    e.ecrire("p/r/analyse.R", "source(\"outils.R\")\nresumer <- function(x) {\n  moyenne.simple(x)\n}\n");
    e.ecrire("p/ml/pile.ml", "let ajouter x l = x :: l\n");
    e.ecrire("p/ml/jeu.ml", "let jouer l = Pile.ajouter 1 l\n");
    dit(&e, &["code", "rs/prix.rs"], &["Utilisé par : rs/main.rs (main)"], &[]);
    for (nom, chez) in [("rs/prix.rs#total", "rs/main.rs (main)"), ("arrondi", "rs/main.rs (main)"), ("Panier.vide", "rs/main.rs (main)"), ("taxe", "c/main.c (main)"),
                        ("Stock.reste", "java/app/Vente.java (Vente.vendre)"), ("moyenne.simple", "r/analyse.R (resumer)"), ("ajouter", "ml/jeu.ml (jouer)")] {
        dit(&e, &["code", nom], &[&format!("Utilisé par : {chez}")], &[]);
    }
}

/// Un dépôt à plusieurs paquets : un import par nom de paquet se suit, et un import perdu s'annonce.
#[test]
fn les_paquets_d_un_meme_depot() {
    let e = projet("carte-paquets");
    e.ecrire("p/packages/prix/package.json", r#"{"name": "@atelier/prix", "exports": {".": {"types": "./dist/index.d.ts", "default": "./dist/index.js"}, "./calcul/*": "./src/calcul/*.ts"}}"#);
    e.ecrire("p/packages/prix/src/index.ts", "export const TAUX = 2;\nexport { remise } from \"./calcul/remise\";\n");
    e.ecrire("p/packages/prix/src/calcul/remise.ts", "export function remise(x: number) { return x; }\n");
    e.ecrire("p/packages/nu/package.json", r#"{"name": "nu"}"#);
    e.ecrire("p/packages/nu/index.js", "export function vide() {}\n");
    e.ecrire("p/apps/site/ecran.tsx", "import { TAUX, remise } from \"@atelier/prix\";\nimport { vide } from \"nu\";\nimport image from \"./logo.png\";\nexport function Ecran() { vide(); return remise(TAUX); }\n");
    e.ecrire("p/apps/site/panneau.ts", "import { remise as r } from \"@atelier/prix/calcul/remise\";\nexport function panneau() { return r(1); }\n");
    dit(&e, &["code", "TAUX"], &["Utilisé par : apps/site/ecran.tsx (Ecran)"], &["incomplète"]);
    dit(&e, &["code", "remise"], &["apps/site/ecran.tsx (Ecran) ; apps/site/panneau.ts (panneau)"], &["incomplète"]);
    dit(&e, &["code", "vide"], &["apps/site/ecran.tsx (Ecran)"], &[]);
    e.ecrire("p/apps/site/autre.ts", "import { x } from \"@atelier/prix/absent\";\nimport { y } from \"react\";\nimport { z } from \"@radix/menu\";\nx(y, z);\n");
    dit(&e, &["code", "TAUX"], &["1 imports du projet n'ont pas été retrouvés, dont @atelier/prix/absent"], &[]);
    dit(&e, &["code", "vide"], &[], &["incomplète"]);
}

#[test]
fn un_parametre_cache_l_import_du_meme_nom() {
    let e = projet("carte-parametres");
    e.ecrire("p/prix.py", "def total(x):\n    return x\n\n\ndef remise(x):\n    return x\n");
    e.ecrire("p/caisse.py", "from prix import total, remise\n\n\ndef recu(total: int, taux=remise(1)):\n    return total(3)\n\n\ndef payer(x):\n    return total(x)\n");
    e.ecrire("p/a.ts", "export function total(x) { return x; }\nexport function remise(x) { return x; }\n");
    e.ecrire("p/b.ts", "import { total, remise } from \"./a\";\nexport const recu = ({ total, n: remise }: { a: string }, fin: () => void) => {\n  return total(remise(1));\n};\nexport const payer = (x: number) => total(x);\n");
    dit(&e, &["code", "prix.py#total"], &["Utilisé par : caisse.py (payer)"], &["recu"]);
    dit(&e, &["code", "prix.py#remise"], &["caisse.py (recu)"], &[]);
    dit(&e, &["code", "a.ts#total"], &["Utilisé par : b.ts (payer)"], &["recu"]);
    dit(&e, &["code", "a.ts#remise"], &["Aucune utilisation trouvée"], &["recu"]);
}
