# Règles pour toute IA

La mémoire du projet est faite de notes Markdown : `decisions/` (une note par décision), `regles/`, `questions/`, `notes/` et `journal/` (réunions). Lis `ETAT.md` au début. L'en-tête d'une note donne `type`, `statut` (valide, remplace, propose, refuse, ouvert), `resume`, `sujets`, `maj`, et selon le cas `remplace`, `depend_de` (les notes dont elle découle) et `preuves` (le code concerné).

- Avant de répondre ou de modifier du code, cherche avec `grep` dans ces dossiers ce qui s'y applique, et lis les notes utiles. Une note au statut `remplace` ne s'applique plus.
- Dès que l'humain décide ou t'apprend quelque chose de durable, écris-le dans une note au même format. Une décision ne se modifie pas : crée la nouvelle, avec `remplace`, et passe l'ancienne à `statut: remplace`.
- Après un changement, cherche les notes qui deviennent fausses, et corrige-les.
- Une contradiction, ou une décision qui perd sa raison d'être : dis-le à la fin de ta réponse.
- `ETAT.md` se réécrit, il ne s'allonge pas.
