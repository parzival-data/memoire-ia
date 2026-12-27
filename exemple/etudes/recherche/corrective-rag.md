---
type: etude
resume: "Évalue la pertinence des documents avant de décider comment construire la réponse."
maj: 2026-12-27
sujets: [recherche]
---
# Corrective RAG

Corrective Retrieval Augmented Generation, 2024. [arXiv 2401.15884](https://arxiv.org/abs/2401.15884)

**Question :** Comment décider qu’un lot de documents doit être conservé, filtré ou remplacé ?

## Fonctionnement

Un évaluateur attribue une confiance aux passages récupérés. Une politique déclenche conservation, filtrage, recherche supplémentaire ou combinaison de sources selon ce signal. Le texte utile est décomposé et recomposé.

## Protocole

Comparaisons sur quatre jeux de données pour réponses courtes et longues, avec analyse de l’effet des mécanismes de correction.

## Résultats des auteurs

Les auteurs rapportent des gains sur plusieurs variantes de RAG lorsque la qualité du rappel initial est variable.

## Limites

Le seuil de confiance dépend du domaine. Un recours au Web modifie le périmètre documentaire et peut être incompatible avec un mode hors ligne.

## Pour un système d'agents

Rendre le classement des sources observable indépendamment du générateur.

Test possible : Perturber le classement initial par des documents proches mais faux. Utiliser un second index local comme recours et comparer corrections, abstentions et coût supplémentaire.

## Liens

À comparer : [[rag-lewis-et-coll]], [[docling-rapport-technique]], [[is-agentic-rag-worth-it]]
