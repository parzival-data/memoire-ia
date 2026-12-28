# Règles pour une couche au-dessus d'autres projets

Ajoutées à la fin de `AGENTS.md` par `memoire installer <dossier> --couche`.

## Projets reliés

1. Pour savoir de quel projet on parle : `memoire ou <phrase>`. Plusieurs ? Prends-les tous pour une demande globale, sinon demande.
2. Pour chercher : `memoire chercher <mots> --projets`, ou `--theme <thème>`. Pour lire : `memoire lire projet:note`, pour citer : `[[projet:note]]`.
3. **Avant de résoudre un problème, de choisir un outil ou une méthode : cherche si un autre projet l'a déjà fait** (`chercher … --projets`).
4. **Pour travailler longtemps sur un projet partagé, propose d'ouvrir une conversation dans ce projet seul.** Tu n'y verras rien de privé.
5. **Tout écrit dans un projet situé plus bas attend l'accord de l'humain.** Dis ce qui vient d'ici, donc du privé.
6. **Un résumé est aussi privé que sa source la plus privée.** Un chiffre reformulé reste secret.
7. Un projet ne cite jamais une couche au-dessus de lui, même pour dire d'où vient une idée.

### Domaines et méthodes

Un domaine (graphisme, statistiques…) est une base de connaissances dans son propre dépôt. Pour l'appliquer à un projet :

1. Produis le résultat dans le projet, après accord. Il doit se suffire à lui-même : ses lecteurs ne verront pas le domaine.
2. Ici, garde la trace dans une note `methode` : `depend_de: ["[[domaine:note]]"]`, un lien vers le résultat `[[projet:note]]`, et comment le contrôler.
3. Si le domaine change, cette note est signalée « à revérifier ». Propose la mise à jour.

Deux projets suivent des consignes différentes ? Demande laquelle vaut, et où, puis note la réponse dans le domaine.
