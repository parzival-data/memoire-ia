# memo : une seule commande pour retrouver ce que disent des notes

Branche d'essai, à part de l'outil complet (`main`, `v1`). Le but, les choix et ce qui ferait abandonner sont dans [CADRAGE.md](CADRAGE.md).

```
python3 memo.py "mots de la question" "autre question"
```

Affiche d'un coup, pour chaque question :

1. les passages entiers les plus proches, avec fichier, ligne, date et statut s'ils existent ;
2. les notes plus récentes sur le même sujet ;
3. ce qui cite ailleurs les passages affichés (un compte rendu qui nomme la décision `D-012`, par exemple), le plus récent d'abord ;
4. la liste des autres fichiers trouvés et non affichés.

Un seul fichier Python 3, sans dépendance, sans index écrit sur le disque. Aucun format de note n'est exigé.

- `--dans ../autre-projet` ajoute un dossier à la recherche.
- `--taille 9000` change la place donnée aux passages (en caractères).
- `--installer`, lancé à la racine d'un projet, dépose la règle de recherche dans `AGENTS.md` (et crée `CLAUDE.md` s'il n'existe pas). Sans question ; sans effet la seconde fois.

Règles courtes pour un projet qui part de zéro : [consigne.md](consigne.md).

## Ce qu'il lit, ce qu'il ignore

Il lit les fichiers `.md`, `.markdown`, `.qmd` et `.txt` de moins de 3 Mo, en UTF-8. Il ignore les dossiers cachés, `node_modules`, `target`, `venv`, les fichiers de consigne (`AGENTS.md`, `CLAUDE.md`) et tout autre format. Tout est relu à chaque appel : compter une à sept secondes pour 150 à 3 000 notes.

La date d'une note vient de son en-tête (`maj`, `date`), sinon du nom du fichier, sinon de la dernière date écrite dans son texte, sinon de son dernier commit quand les commits ont des dates différentes. Une note peut donc porter la date d'un fait qu'elle cite. Une note sans date n'est jamais dite « plus récente ».

## Ce que l'outil ne fait pas

Il ne contrôle rien, ne suit aucun lien déclaré, ne valide aucune décision. Il ne dit jamais qu'il a tout montré : une information écrite avec d'autres mots, dans une note que rien ne relie à la décision, peut lui échapper comme elle échappe à `grep`.

## État

Essai en cours. Aucun résultat n'est publié ici tant qu'il n'a pas été jugé sur des questions que cette branche ne voit pas.
