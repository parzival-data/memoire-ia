<!-- Page calculée par memoire : ne pas modifier à la main. -->
# Écrire sans le programme

1. Cherche d'abord la note qui existe : [accueil](accueil.md), [lexique](lexique.md). Un `⚠` signale une note douteuse.
2. Relis le fichier juste avant de le modifier : une autre IA a pu y toucher. Ne change que ton passage.
3. Mets `maj` à la date du jour. Ne marque jamais une note validée, et ne touche ni à `relu_avec`, ni à `texte_valide`, ni à `index/`.
4. Ouvre les notes qui citent celle que tu as changée, et corrige-les ou dis à l'humain qu'elles sont à revoir.
5. Dis à l'humain que les contrôles n'ont pas tourné : « memoire verifier » les fera.

Une nouvelle note s'appelle `<dossier>/<nom-court>.md` et commence ainsi :

```
---
type: note
resume: "Une phrase."
maj: AAAA-MM-JJ
sujets: [un, deux]
---
# Titre
```

Types de ce projet :

- `regle` dans `regles/`, avec `statut: propose` : un humain valide
- `decision` dans `decisions/`, avec `statut: propose` : un humain valide
- `question` dans `questions/`
- `methode` dans `methodes/`, avec `statut: propose` : un humain valide
- `note` dans `notes/`
