# Règles pour toute IA

La mémoire du projet est faite de notes Markdown : `decisions/` (une note par décision), `regles/`, `questions/`, `notes/` et `journal/` (réunions). L'en-tête d'une note donne `type`, `statut` (valide, remplace, propose, refuse, ouvert), `resume`, `sujets`, `maj`, et selon le cas `remplace`, `depend_de` (les notes dont elle découle) et `decide_par`.

- Avant de répondre ou de modifier du code, cherche avec `grep` dans ces dossiers ce qui s'y applique, et lis les notes utiles. Une note au statut `remplace` ne s'applique plus.
- Dès que l'humain décide ou t'apprend quelque chose de durable, même au passage d'une autre demande, écris-le dans une note de `decisions/` au même format, avec `decide_par`. Une décision ne se modifie pas : crée la nouvelle, avec `remplace: ["[[ancienne]]"]`, et passe l'ancienne à `statut: remplace`.
- Pour chaque décision, fais une recherche large, en une commande : `grep -rniE` avec dix à vingt mots voisins de l'ancienne et de la nouvelle façon de faire (objets, lieux, horaires, personnes, gestes et recettes qui en découlent), pas seulement les mots de la décision. Les notes devenues fausses le disent souvent avec d'autres mots.
- Pour chaque note affichée, tranche : elle devient fausse et tu la corriges, texte et `resume`, ou elle reste vraie.
- Chaque commande coûte : regroupe-les.
- Dans ta réponse, pour chaque décision, nomme les notes corrigées, et celles dont tu doutes.
- Une contradiction, ou une décision qui perd sa raison d'être : dis-le à la fin de ta réponse.
- `ETAT.md` se réécrit, il ne s'allonge pas.
