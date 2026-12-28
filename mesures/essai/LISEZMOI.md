# Refaire un essai

- `projet-1.tgz` : l'association inventée, pour les questions 1 à 12. `projet-2.tgz` : la même, avec quatre comptes rendus de plus et deux réglages changés dans le code, pour les questions 13 à 24. Dans chacun, `notes/` est le projet nu, `notes-avec-memoire/` le même après `memoire installer`. `python3 ../methodes.py notes <sortie>` écrit les trois autres rangements.
- `questions-2026-12.csv` : les questions, la réponse attendue et ce qui compte comme faux.
- `essai.py` : lance les commandes de l'IA et compte ce qu'elle lit.

Pour chaque essai, ouvre une conversation neuve et donne à l'IA le texte de `consignes/<essai>.txt`. Remplace `/tmp/e/lancer3 <essai>` par `python3 essai.py lancer <essai>` et `/projet` par le dossier du projet. Enregistre sa réponse dans `reponses/`, corrige-la sans regarder la méthode, puis remplis `essais.csv` et `verdicts.csv`.

Dans `verdicts.csv`, la cause `outil` veut dire que la recherche n'a jamais montré la source utile. `ia` veut dire que la source était affichée ou annoncée, ou que l'IA cherchait seule avec `grep` et ne l'a pas ouverte.

Deux essais appelés `grep-temoin` refont des essais de l'autre série, pour vérifier que les deux se comparent. `memoire-reponses-courtes` est un réglage à l'essai, à part.
