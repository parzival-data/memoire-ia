---
type: etude
resume: "Combine apprentissage d’une représentation et dictionnaire de valeurs accessibles par voisinage."
maj: 2026-12-27
sujets: [neuronal]
---
# Neural Episodic Control

Neural Episodic Control, 2017. [arXiv 1703.01988](https://arxiv.org/abs/1703.01988)

**Question :** Une représentation entraînée conjointement avec un dictionnaire de valeurs accélère-t-elle les premières étapes de l’apprentissage ?

## Fonctionnement

Un réseau encode l’observation. Un dictionnaire neuronal différentiable par action retrouve des clés proches et pondère leurs valeurs. Les retours à plusieurs pas ajustent ces valeurs pendant que le réseau apprend une représentation utile.

## Protocole

Les auteurs suivent la progression sur des jeux Atari et la comparent aux contrôleurs épisodiques et aux méthodes de renforcement profond disponibles.

## Résultats des auteurs

Les performances précoces indiquent une meilleure efficacité en nombre d’interactions dans plusieurs environnements.

## Limites

La géométrie des clés évolue avec l’encodeur. Les entrées anciennes peuvent devenir moins comparables aux nouvelles.

## Pour un système d'agents

Distinguer les activations transitoires, l’état externe adressable et les paramètres appris.

Test possible : Figer l’encodeur à différentes étapes. Mesurer voisinages, performances après peu d’interactions et avantage du recalcul périodique des clés.

## Liens

À comparer : [[meta-apprentissage-a-memoire-augmentee]], [[memorizing-transformers]], [[memory-networks]]
