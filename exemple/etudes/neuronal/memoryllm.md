---
type: etude
resume: "Ajoute une réserve de représentations internes qui peut être mise à jour à partir de textes."
maj: 2026-12-27
sujets: [neuronal]
---
# MemoryLLM

MEMORYLLM: Towards Self-Updatable Large Language Models, 2024. [arXiv 2402.04624](https://arxiv.org/abs/2402.04624)

**Question :** Une réserve interne de taille bornée peut-elle intégrer des connaissances successives en conservant un comportement stable ?

## Fonctionnement

La mémoire occupe un ensemble de représentations à l’intérieur des couches du modèle. Le système encode un nouveau texte, met à jour une partie du réservoir et interroge ensuite cette mémoire au cours de la génération.

## Protocole

Les auteurs étudient acquisition de connaissances, conservation après injections successives et stabilité sur des séquences prolongées de mises à jour.

## Résultats des auteurs

Ils signalent une stabilité sur un essai proche d’un million de mises à jour. Cette observation globale ne signifie pas que chaque ancien fait reste accessible.

## Limites

Une représentation latente offre peu de prises pour retrouver, corriger ou retirer exactement une assertion individuelle.

## Pour un système d'agents

Distinguer les activations transitoires, l’état externe adressable et les paramètres appris.

Test possible : Injecter des identifiants sentinelles à intervalles connus. Mesurer leur rappel par ancienneté, après correction et après réinitialisation de la mémoire, à poids de base identiques.

## Liens

Logiciel : [[memoryllm-logiciel]]

À comparer : [[memorizing-transformers]], [[titans]], [[reseaux-de-hopfield-modernes]]
