# Règles pour toute IA qui travaille sur cet outil

- `src/` : le programme. `texte` (mots, dates), `note` (lire une note), `objet` (lignes de tableau), `fonction` (une fonction dans un fichier de code), `vocabulaire` (mots du projet, sens commun), `memoire` (recherche et contrôles), `couche` (projets reliés, thèmes), `index` (pages calculées), `examiner` (projet existant), `installation`, `main` (commandes).
- `modele/` et `arbre-mere/` : ce que `memoire installer` dépose. Ils sont intégrés au programme : recompile après un changement.
- `exemple/` : les études qui fondent ces choix, et les décisions. Avant de changer un comportement : `cargo run -q -- --racine exemple chercher <mots-clés> --type decision`.

Changer de version : `Cargo.toml`, `installer.sh`, `installer.ps1` et `modele/.github/workflows/memoire.yml` ; un test vérifie qu'ils concordent.

Avant de livrer : `cargo test`. Les réponses attendues sont dans `tests/scenarios.json`. Après un changement voulu, `MEMOIRE_ENREGISTRER=1 cargo test --test scenarios`, puis relis chaque ligne du diff.

Une même commande doit donner la même réponse sous Windows, Mac et Linux : chemins affichés avec `/`, textes en UTF-8, fins de ligne `\n` à l'écriture.
