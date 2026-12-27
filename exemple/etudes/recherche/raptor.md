---
type: etude
resume: "Construit une arborescence de synthèses pour interroger des textes à plusieurs niveaux d’abstraction."
maj: 2026-12-27
sujets: [recherche]
---
# RAPTOR

RAPTOR: Recursive Abstractive Processing for Tree-Organized Retrieval, 2024. [arXiv 2401.18059](https://arxiv.org/abs/2401.18059)

**Question :** Comment une synthèse de haut niveau peut-elle soutenir le raisonnement sans faire perdre les passages détaillés ?

## Fonctionnement

Encoder des passages, regrouper les vecteurs proches et produire un résumé par groupe. Répéter récursivement la construction. Lors de la recherche, parcourir l’arbre ou sélectionner directement des nœuds parmi plusieurs profondeurs.

## Protocole

Les expériences couvrent notamment QuALITY, NarrativeQA et QASPER avec différents lecteurs et stratégies de recherche.

## Résultats des auteurs

Associé à GPT-4, RAPTOR améliore de 20 points absolus la meilleure précision de référence citée sur QuALITY dans l’article.

## Limites

Une synthèse erronée peut contaminer les niveaux supérieurs. Le coût de construction et de mise à jour est séparé du coût de requête.

## Pour un système d'agents

Rendre le classement des sources observable indépendamment du générateur.

Test possible : Comparer questions portant sur un détail, une chronologie et une synthèse du document. Exiger que chaque conclusion issue d’un résumé puisse être rattachée à une feuille.

## Liens

Logiciel : [[raptor-logiciel]]

À comparer : [[retro]], [[rag-lewis-et-coll]], [[replug]]
