# Règles pour toute IA qui travaille sur cet outil

- `src/` : le programme. `texte` (mots, dates), `note` (lire une note), `objet` (lignes de tableau), `fonction` (une fonction dans un fichier de code), `vocabulaire` (mots du projet, sens commun), `memoire` (recherche et contrôles), `langue` (français ou anglais), `couche` (projets reliés, thèmes), `renommage` (fichiers cités qui changent de nom), `index` (pages calculées), `vue` (vue d'ensemble), `carte` (carte du code), `propager` (textes à mettre à jour après une règle ou une décision), `oreille` (noms mal transcrits), `recent` (les règles qu'un compte rendu du journal dit toucher), `audit` (relecture de toutes les notes par une IA, et quand la proposer), `valeur` (lignes du code qui donnent une valeur), `usage` (journal local, éteint par défaut), `examiner` (projet existant), `installation`, `main` (commandes).
- Un texte que l'outil affiche s'écrit dans les deux langues, avec `t!` ou `f!`. `tests/anglais.rs` cherche le français oublié. `modele/en/` est le modèle anglais : change-le avec le français.
- `modele/` et `arbre-mere/` : ce que `memoire installer` dépose. Ils sont intégrés au programme : recompile après un changement.
- `exemple/` : une petite mémoire fictive, pour essayer les commandes. Rien d'un vrai projet n'y entre.
- `tests/projet-0.5.0/` : une mémoire laissée par la 0.5.0, qui doit rester valide. Ne la modifie pas, corrige le programme.
- `mesures/` : les tests et comparaisons publics. Les tableaux viennent de `tableaux.py`, jamais de la main. `README.md` et `README.fr.md` s'y modifient ensemble aussi.
- `README.md` (anglais) et `README.fr.md` (français) : la présentation, courte. **Si tu modifies l'un, traduis le changement dans l'autre, dans le même commit.** Un test compare leurs titres, listes, commandes et liens, pas le sens des phrases : relis-les. Le détail va dans `docs/`, les images dans `docs/images/`.

Changer de version : `Cargo.toml`, `README.md`, `README.fr.md`, `installer.sh`, `installer.ps1` et `modele/.github/workflows/memoire.yml` ; un test vérifie qu'ils concordent. Ajoute les lignes de la nouvelle version à `src/regles-posees.txt`, qu'un test te donne, sans retirer celles des versions publiées : `memoire mettre-a-jour` s'en sert pour reconnaître des règles restées intactes.

Après un changement de dépendance : `python3 .github/licences.py`, qui récrit `LICENCES-TIERCES.txt`, joint aux programmes publiés.

Avant de livrer : `cargo test`. Les réponses attendues sont dans `tests/scenarios.json`. Après un changement voulu, `MEMOIRE_ENREGISTRER=1 cargo test --test scenarios`, puis relis chaque ligne du diff.

Une même commande doit donner la même réponse sous Windows, Mac et Linux : chemins affichés avec `/`, textes en UTF-8, fins de ligne `\n` à l'écriture.
