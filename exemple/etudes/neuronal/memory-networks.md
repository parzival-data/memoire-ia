---
type: etude
resume: "Sépare l’enregistrement d’informations et les opérations de raisonnement sur leur contenu."
maj: 2026-12-27
sujets: [neuronal]
---
# Memory Networks

Memory Networks, 2014. [arXiv 1410.3916](https://arxiv.org/abs/1410.3916)

**Question :** Comment composer des phrases justificatives depuis une mémoire dynamique pour résoudre une question ?

## Fonctionnement

L’entrée est encodée, une mémoire dynamique est modifiée, puis un module sélectionne les éléments utiles. Un décodeur produit la réponse. Plusieurs recherches peuvent enchaîner des phrases d’appui.

## Protocole

Les auteurs étudient des questions sur des bases de connaissances et des récits synthétiques, avec supervision possible des faits justificatifs.

## Résultats des auteurs

Des suites de phrases peuvent être mobilisées pour résoudre des relations et des actions implicites dans des récits contrôlés.

## Limites

Les annotations d’appui facilitent l’apprentissage mais sont rarement disponibles dans les journaux d’une équipe.

## Pour un système d'agents

Distinguer les activations transitoires, l’état externe adressable et les paramètres appris.

Test possible : Construire un récit contenant deux déplacements d’objets et des distracteurs. Noter à la fois la réponse et les phrases utilisées pour la justifier.

## Liens

À comparer : [[memoryllm]], [[reseaux-de-hopfield-modernes]], [[neural-episodic-control]]
