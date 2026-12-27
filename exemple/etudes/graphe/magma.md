---
type: etude
resume: "Représente un souvenir par quatre graphes complémentaires pour adapter la recherche à la question."
maj: 2026-12-27
sujets: [graphe]
---
# MAGMA

MAGMA: A Multi-Graph based Agentic Memory Architecture for AI Agents, 2026. [arXiv 2601.03236](https://arxiv.org/abs/2601.03236)

**Question :** Comment choisir entre un lien temporel, sémantique ou causal selon ce que la question exige ?

## Fonctionnement

Associer chaque élément à des vues sémantique, temporelle, causale et par entités. Une politique de recherche choisit les relations à suivre selon la requête. Le système récupère les événements reliés et construit un contexte traçable.

## Protocole

Les auteurs étudient les raisonnements sur des historiques de dialogue avec LoCoMo et LongMemEval et comparent plusieurs architectures de mémoire.

## Résultats des auteurs

Ils rapportent des gains sur les deux bancs d’essai, notamment quand plusieurs relations sont nécessaires pour retrouver les éléments utiles.

## Limites

La relation causale dépend de la qualité de l’extraction. Suivre une arête incorrecte peut fabriquer une justification plausible.

## Pour un système d'agents

Conserver les identifiants des sources derrière les entités, les arêtes et les synthèses.

Test possible : Générer des épisodes où un événement en précède un autre sans le provoquer. Désactiver chaque vue à tour de rôle et mesurer rappel temporel et causal séparément.

## Liens

À comparer : [[hipporag-2]], [[zep]], [[hipporag]]
