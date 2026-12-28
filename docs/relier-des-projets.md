# Relier des projets

Tes projets n'ont pas besoin d'avoir installé l'outil : une couche sait [lire un projet tel qu'il est](#lire-un-projet-sans-rien-y-écrire). Pour donner sa propre mémoire à un projet, vois la [présentation](../README.fr.md) et le [guide](guide.md). Pour lui donner une mémoire à sa façon, sans perdre le lien : [une mémoire sur mesure](memoire-sur-mesure.md).

## Pourquoi

Un projet isolé ne répond pas à « où en sont tous mes budgets ? », et ne profite pas de ce que tu as appris ailleurs. Une mémoire unique le ferait, mais elle mélangerait tout : trop de sujets pour l'IA, et des informations visibles par les mauvaises personnes.

Ici, chaque projet reste complet et utilisable seul. Ce qui les relie se trouve au-dessus, dans un dépôt appelé **couche**. La couche la plus haute est l'**arbre mère**. Elle permet de :

- savoir de quel projet on parle, puis y aller directement ;
- chercher dans plusieurs projets à la fois, ou les comparer ;
- suivre un thème présent dans plusieurs projets ;
- garder à part ce que les autres lecteurs n'ont pas à voir ;
- réutiliser dans un projet ce qu'on a appris dans un autre.

## Construire un dépôt au-dessus d'autres

Une couche est une mémoire comme les autres, avec ses notes et ses règles. Elle a en plus une liste de projets.

1. Place les dépôts côte à côte sur ta machine, puis crée la couche :

   ```sh
   memoire installer arbre-mere --couche
   ```

2. Déclare chaque projet dans `arbre-mere/memoire.toml` :

   ```toml
   [[projets]]
   nom = "entreprise"       # le nom qu'il se donne dans son propre memoire.toml
   resume = "Un logiciel de réservation."
   themes = ["travail"]
   chemin = "../entreprise"
   ```

3. Vérifie, puis sers-t'en :

   ```sh
   memoire verifier
   memoire ou regarde les réservations     # de quel projet parle-t-on ?
   memoire projets --etat                  # tous les projets et leur état
   memoire chercher tarifs --projets       # chercher partout
   memoire themes budget                   # les notes de budget, projet par projet
   memoire vue                             # chaque projet : sujets, décisions, questions ouvertes
   memoire vue budget                      # le budget dans tous les projets, avec les résumés
   ```

Aucune note n'est déplacée ni copiée : la couche lit les projets là où ils sont. Seules les pages [`index/communs/`](#les-thèmes-communs) reprennent des résumés. Elle peut elle-même être reliée par une autre, autant de fois qu'il le faut. L'arbre mère voit alors aussi les projets des étages du dessous.

Pour lire ou contrôler un seul de ces projets sans quitter la couche : `memoire lire entreprise:tarifs`, ou `memoire --projet entreprise verifier`.

**Un seul classement.** Avec `--projets`, les notes de tous les projets sont comparées ensemble : les dix meilleures au plus, d'où qu'elles viennent. Un projet moins bien placé, mais qui répond, garde une ligne. L'adresse affichée s'ouvre telle quelle : `memoire lire entreprise:tarifs:12`.

**Un thème ouvre toutes ses branches.** Avec `synonymes = ["dépenses", "coûts"]` sous `[themes.budget]`, chercher « budget » dans les projets reliés trouve aussi leurs notes sur les dépenses et les coûts. Le mot demandé passe devant.

**Un problème déjà réglé ailleurs.** Depuis une couche, une simple recherche montre aussi la meilleure note de trois projets reliés au plus, si elle réunit l'essentiel de la demande. Avec `memoire --projet entreprise chercher …`, les autres projets n'apparaissent que si sa réponse est jugée faible : s'il répond à côté, rien ne le signale. Des mots techniques trouvent mieux que la phrase de départ. L'IA doit tout de même penser à chercher. Depuis un projet ouvert seul, elle ne voit rien des autres : pour en profiter, ouvre la conversation dans l'arbre mère. Un projet ne sait pas ce qui se trouve au-dessus de lui.

**Quand ajouter une couche ?** Quand les lecteurs changent. Pour un simple sujet, un dossier suffit.

## Lire un projet sans rien y écrire

Un projet partagé, ou qui a déjà sa façon de faire, se relie sans aucun fichier ajouté chez lui. Son bloc `[[projets]]` suffit : ses fichiers Markdown sont ses notes. S'il n'a pas de Markdown, vois [comment construire un pont](memoire-sur-mesure.md#construire-un-pont).

S'il a un registre, un journal ou ses propres mots, garde ses réglages dans la couche :

1. Lance `memoire --projet entreprise examiner`. Il propose des réglages : registres, sens des marques comme ✅ ou 🟡, journal, mots du projet.
2. Relis-les, car les sens sont devinés, puis enregistre-les dans la couche et indique leur fichier :

   ```toml
   [[projets]]
   nom = "entreprise"
   chemin = "../entreprise"
   reglages = "reglages/entreprise.toml"  # même contenu qu'un memoire.toml
   acces = ["ana", "luc"]                  # sans cette ligne, le projet est tenu pour privé
   ```

3. Contrôle avec `memoire --projet entreprise verifier`.

Un projet relié qui ne remplit pas `acces` est signalé dès que la couche, elle, le remplit : sans cette ligne, rien ne contrôle qui voit ses notes.

Dans `acces`, donne à chaque personne un seul nom, le même dans tous les projets, par exemple son nom d'utilisateur GitHub. L'outil compare ces noms lettre par lettre : « ana » et « ana-dupont » seraient deux personnes.

Le projet reste en lecture seule : `revu`, `valider` et `fin` ne s'y appliquent pas. Si tu lui donnes plus tard son propre `memoire.toml`, même de deux lignes (`[projet]` et `nom`), c'est lui qui compte.

## Insérer une brique entre deux autres

```mermaid
flowchart LR
    subgraph Avant
        direction TB
        M1["Arbre mère"] --> E1["Entreprise"]
    end
    subgraph Après
        direction TB
        M2["Arbre mère"] --> P2["Pôle"] --> E2["Entreprise"]
    end
    Avant ~~~ Après
```

1. Crée `pole` avec `--couche` et relie-lui `entreprise`.
2. Dans l'arbre mère, relie `pole`. Tu peux retirer `entreprise` ou le garder : il ne sera compté qu'une fois.
3. Lance `memoire verifier` dans l'arbre mère.

**Un projet fait de plusieurs dépôts** se range de la même façon : une couche porte son nom et relie ses dépôts. `memoire projets` les montre alors ensemble, et `memoire ou` dit le rôle de chacun.

Aucune note ne change, car un lien `[[entreprise:note]]` suit le nom du projet, pas sa place. Un projet doit donc porter le même nom partout.

## Les thèmes communs

Chaque projet est un arbre de dossiers et de notes. Un thème est un nœud posé au-dessus, qui relie les notes de plusieurs arbres :

```mermaid
flowchart TD
    T(["thème : budget"])
    subgraph Entreprise
        A["Dépenses de l'année"]
    end
    subgraph Association
        B["Coûts du festival"]
    end
    subgraph Maison
        C["Budget des travaux"]
    end
    T --- A
    T --- B
    T --- C
```

Il est calculé à partir des sujets, des dossiers et des titres : un mot présent dans deux projets suffit. Les projets gardent leurs mots. C'est l'arbre mère qui sait que « dépenses » et « coûts » mènent à `budget`, dans son [`memoire.toml`](../arbre-mere/memoire.toml). C'est aussi là qu'un thème se renomme, se range dans un autre ou se retire.

`memoire construire` écrit dans `index/communs/` une page par thème commun, avec le résumé d'une ligne des notes de chaque projet, leur statut et un `⚠` si l'une est douteuse. **Ces résumés sont des copies** : qui lit le dépôt de la couche les lit, même sans accès aux projets. Garde donc ce dépôt aussi privé que le plus privé des projets qu'il relie.

## Réutiliser ses connaissances : domaines et méthodes

```mermaid
flowchart LR
    subgraph prive["Privé"]
        D["Domaine<br/>le graphisme"]
        M["Méthode<br/>faire la charte"]
    end
    subgraph partage["Projet partagé"]
        R["Résultat<br/>la charte graphique"]
    end
    M -- depend_de --> D
    M -- "produit, après accord" --> R
```

- Un **domaine** est une base de connaissances dans son propre dépôt.
- Une **méthode** l'applique à un besoin précis. C'est une note de la couche privée.
- Le **résultat** seul entre dans le projet partagé, et se comprend sans le reste.

Si le domaine évolue, la méthode est signalée « à revérifier ». Le projet ne bouge pas tant que personne ne l'a demandé.

## Être prévenu d'un changement dans un autre projet

Une note peut dépendre d'une note d'un projet relié : `depend_de: ["[[atelier:cafe-vert]]"]`. Deux alertes se suivent alors :

1. **Dès que la preuve change.** Un prix est modifié dans `achats.csv`, que cite la note de l'atelier. Ta note affiche : « s'appuie sur atelier:cafe-vert, dont la preuve a changé ». C'est une information, jamais un blocage. Elle disparaît quand l'atelier a relu sa note ou corrigé sa preuve.
2. **Quand la note change.** Ta note est « à revérifier », jusqu'à `memoire revu`.

Pour éviter les alertes en chaîne, la première ne passe qu'un étage. Elle ne regarde que les preuves précises : une fonction (`src/prix.py#total`) ou un passage (`achats.csv :: ethiopie,7.80`), pas un fichier entier. Si l'autre projet n'est pas sur ta machine, la note le dit, et `memoire revu` garde ce qu'il en savait. Rien n'est écrit dans l'autre projet, qui n'apprend pas que tu dépends de lui. L'alerte se calcule à chaque commande, d'après les copies présentes sur ta machine.

## Ce qui est privé le reste

1. Pour travailler sur un projet partagé, ouvre la conversation dans ce projet : l'IA n'y voit rien de privé.
2. Depuis une couche privée, l'IA demande un accord avant d'écrire plus bas, et dit ce qui est privé à l'origine. `memoire fin` le rappelle.
3. Un lien vers une couche située au-dessus est une erreur, et `verifier` signale un lecteur qui n'a pas accès à tout ce que sa couche relie.

Une note que Git ignore se cherche sur ta machine, mais n'entre ni dans `index/`, ni dans les pages communes.

Le programme ne reconnaît pas une information privée reformulée : relis avant d'envoyer.
