# Règles pour une couche au-dessus d'autres projets

Ajoutées à la fin de `AGENTS.md` par `memoire installer <dossier> --couche`.

## Projets reliés

1. Pour savoir de quel projet on parle : `memoire ou <phrase>`. S'il en propose plusieurs, prends-les tous pour une demande globale, sinon demande lequel.
2. Pour chercher : `memoire chercher <mots> --projets`, ou `--theme <thème>`. Pour citer : `[[projet:note]]`.
3. **Pour travailler longtemps sur un projet partagé, propose d'ouvrir une conversation dans ce projet seul.** Tu n'y verras rien de privé.
4. **Tout écrit dans un projet situé plus bas attend l'accord de l'humain.** Dis d'abord ce que tu veux y mettre. Si une information vient d'ici, précise qu'elle est privée à l'origine.
5. **Un résumé est aussi privé que sa source la plus privée.** Un chiffre reformulé reste le même secret : il se range ici, pas plus bas.
6. Un projet ne cite jamais une couche située au-dessus de lui, même pour dire d'où vient une idée.

### Domaines et méthodes

Un domaine (graphisme, statistiques…) est une base de connaissances comme une autre, dans son propre dépôt. Pour l'appliquer à un projet :

1. Cherche dans le domaine, puis produis le résultat dans le projet, après accord. Il doit se suffire à lui-même : ses lecteurs ne verront pas le domaine.
2. Ici, garde la trace dans une note `methode` : `depend_de: ["[[domaine:note]]"]`, un lien vers le résultat `[[projet:note]]`, et comment le contrôler.
3. Si le domaine change, cette note est signalée « à revérifier ». Propose la mise à jour, ne touche pas au projet sans accord.

Deux projets suivent des consignes différentes ? Demande si c'est une préférence générale, une variante selon le contexte ou un choix abandonné, et note la réponse dans le domaine.
