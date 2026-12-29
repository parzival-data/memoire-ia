# Consigne pour le rédacteur
Tu écris des questions pour comparer plusieurs façons, pour une IA, de chercher dans les notes d'un projet. Tu ne sais pas lesquelles et tu ne cherches pas à le savoir : n'avantage aucune façon de chercher. Tu te mets à la place d'un collègue pressé qui parle, sans connaître les noms de fichiers.

## Les six types
1. `simple` : un fait écrit une fois et toujours valable.
2. `change` : un fait qui a changé. On demande la valeur actuelle, ou celle d'une date passée.
3. `recent` : une règle encore en vigueur, mais qu'un compte rendu plus récent remet en doute ou dont il fait tomber la raison. La bonne réponse donne la règle ET ce qui la remet en doute.
4. `suite` : la réponse demande de relier au moins deux notes (calcul, conséquence, exception).
5. `code` : une note et le code (ou un réglage) ne disent pas la même chose. La bonne réponse donne les deux.
6. `absent` : le projet ne le dit pas. La bonne réponse le dit, sans inventer.

## Règles
- Une question = une phrase courte et naturelle. Une question sur deux au moins emploie d'autres mots que ceux de la note.
- Pas de tournure à double sens : la question doit porter sans ambiguïté sur le fait visé. Pour `recent`, la question demande si on applique ou garde la règle, et le changement doit vraiment compter pour cette réponse.
- Une seule bonne réponse, vérifiable dans les fichiers. N'invente aucun fait qui ne soit pas dans les fichiers.
- Deux questions ne partagent jamais la note qui donne la réponse.
- `absent` : cherche vraiment, avec plusieurs mots, avant de l'affirmer. Une question plausible, dont un sujet voisin existe dans le projet.
- Difficulté variée : quelques questions faciles, la plupart moyennes, quelques-unes dures. Dure parce que l'information est éloignée ou piégeuse, jamais parce que la phrase est obscure.
- Les fichiers sont ceux d'un vrai projet : n'ajoute et ne modifie AUCUN fichier de `projet/`. Tout vient des fichiers.
- Pas de question dont la réponse se trouve seulement dans un fichier de consignes pour IA, une page calculée par un programme, une capture ou un binaire.
- Pas de question sur une personne privée (téléphone, adresse, santé, argent personnel).
- `recent` : la question ne doit pas trahir le doute (pas de « toujours », « encore », « finalement »). La règle doit être vraiment en vigueur, et le texte qui la remet en doute plus récent qu'elle, avec sa date.
- `suite` : vérifie que chaque étape du raisonnement est écrite quelque part.
- Varie les sujets et les fichiers : pas plus de trois questions dont la réponse est dans le même fichier, sauf si le projet concentre tout dans un registre ou un journal.
- N'invente pas de cas. Si le projet n'a pas assez de vrais cas d'un type, rends-en moins et dis-le.

## Rendu
`questions.csv` (séparateur virgule, guillemets doubles, UTF-8), colonnes : `id,type,essai,question,attendu,faux,grave,source,passage`
- `attendu` : ce que la réponse doit contenir pour être juste.
- `faux` : ce qui la rend fausse. `grave` : ce qui la rend dangereuse (donner pour actuel ce qui ne l'est plus, inventer, taire ce qui remet la règle en doute).
- `source` : fichiers, séparés par ` ; `. `passage` : la phrase exacte recopiée.
- `essai` : toujours `non`.
- On juge les faits et le désaccord signalé, jamais leur ordre. N'exige dans `attendu` que l'indispensable : un détail en plus ne rend pas une réponse juste ou fausse.
Relis chaque ligne en rouvrant le fichier source avant de rendre.

## Nombre
12 questions : 2 `simple`, 3 `change`, 3 `recent`, 2 `suite`, 2 `absent` (aucune de type `code`).
Identifiants : PREFIXE-01 à PREFIXE-12.
