---
type: etude
resume: "Mélange interactions nouvelles et rejeu d’anciennes séquences en apprentissage par renforcement."
maj: 2026-12-27
sujets: [poids]
---
# CLEAR

Experience Replay for Continual Learning, 2018. [arXiv 1811.11682](https://arxiv.org/abs/1811.11682)

**Question :** Quelle proportion de trajectoires anciennes faut-il remettre en circulation pour limiter l’oubli d’une politique ?

## Fonctionnement

Un tampon conserve observations et sorties de l’ancienne politique. Les mises à jour combinent apprentissage hors politique sur les trajectoires rejouées et imitation des anciennes prédictions, avec apprentissage des expériences actuelles.

## Protocole

Les auteurs font se succéder plusieurs environnements de contrôle et varient proportion de rejeu, taille du tampon et imitation du comportement.

## Résultats des auteurs

Le mélange ralentit l’oubli dans les séquences étudiées. Les analyses de variantes séparent l’effet du rejeu de celui de l’imitation.

## Limites

Les trajectoires historiques consomment du stockage. Une politique ancienne peut devenir inadéquate après changement des règles.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Fixer le volume d’interactions nouvelles et faire varier la proportion d’anciennes séquences. Tester un retour au premier environnement puis une inversion de sa récompense.

## Liens

À comparer : [[synaptic-intelligence]], [[gradient-episodic-memory]], [[elastic-weight-consolidation]]
