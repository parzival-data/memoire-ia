# Essai : mettre la mémoire à jour après une décision

- `critere.md` : le critère, écrit avant l'essai. Un nom de personne et des noms internes y ont été remplacés, rien d'autre.
- `corrige.json` : les notes que chaque décision rend fausses, et les voisines qui restent vraies (`voisine`).
- `resultats.csv` : le verdict de chaque note, par séance. `notes-avant-apres.json` : le texte de chaque note avant et après, pour le vérifier.
- `reponses/`, `commandes/`, `consignes/` : réponses finales, commandes lancées, règles données à l'IA. `so` = avec `memoire`, `sg` = `grep`, `sr` = même consigne sans `memoire`.
- `cout.csv` : texte relu, par rapport à `grep`, selon la taille supposée de ce qu'une IA charge avant de commencer (15 000, 30 000 ou 60 000 tokens). La page cite le cas du milieu.
- `scripts/` : le programme qui écrit le projet inventé, et les demandes faites à l'IA. Les chemins sont à adapter.
