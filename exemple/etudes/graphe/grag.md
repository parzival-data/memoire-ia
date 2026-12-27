---
type: etude
resume: "Récupère des sous-graphes textuels afin de combiner structure relationnelle et contenu linguistique."
maj: 2026-12-27
sujets: [graphe]
---
# GRAG

GRAG: Graph Retrieval-Augmented Generation, 2024. [arXiv 2405.16506](https://arxiv.org/abs/2405.16506)

**Question :** Qu’apporte la structure d’un sous-graphe par rapport à la seule récupération des textes portés par ses nœuds ?

## Fonctionnement

La recherche décompose le graphe pour repérer les sous-structures pertinentes. Leur texte et leur structure sont encodés pour conditionner la réponse du modèle. La méthode cherche à éviter une énumération naïve des sous-graphes.

## Protocole

Les expériences portent sur des tâches de raisonnement dans des graphes dont les nœuds ou relations contiennent des textes, avec comparaison aux approches RAG existantes.

## Résultats des auteurs

Les auteurs rapportent des gains sur les tâches étudiées lorsque le contexte conserve l’organisation du graphe.

## Limites

La qualité dépend du graphe de départ. Le mécanisme évalué ici diffère de la synthèse de communautés du projet GraphRAG de Microsoft.

## Pour un système d'agents

Conserver les identifiants des sources derrière les entités, les arêtes et les synthèses.

Test possible : Comparer le graphe réel à une permutation des arêtes qui conserve les textes. Mesurer la chute de performance sur les questions qui exigent un chemin précis.

## Liens

À comparer : [[graphrag]], [[magma]], [[biais-relationnels-et-reseaux-de-graphes]]
