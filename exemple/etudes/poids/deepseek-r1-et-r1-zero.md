---
type: etude
resume: "Analyse le développement de capacités de raisonnement par apprentissage à partir de récompenses."
maj: 2026-12-27
sujets: [poids]
---
# DeepSeek-R1 et R1-Zero

DeepSeek-R1: Incentivizing Reasoning Capability in LLMs via Reinforcement Learning, 2025. [arXiv 2501.12948](https://arxiv.org/abs/2501.12948)

**Question :** Quelles capacités de raisonnement peuvent se développer avec une récompense vérifiable et peu de démonstrations humaines ?

## Fonctionnement

R1-Zero explore le renforcement sans étape supervisée préalable spécifique à ce raisonnement. La variante R1 ajoute des données d’amorçage et plusieurs phases d’entraînement. Des sorties servent aussi à adapter des modèles plus petits.

## Protocole

L’étude compare les modèles sur mathématiques, programmation et autres tâches vérifiables et examine le transfert par distillation.

## Résultats des auteurs

Les auteurs décrivent l’émergence de comportements de vérification et de révision ainsi que des gains sur plusieurs bancs de raisonnement.

## Limites

Le résultat concerne un entraînement paramétrique coûteux. L’utilisation ultérieure d’un modèle préentraîné ne reproduit pas ce cycle dans un agent personnel.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Évaluer deux versions du modèle à budget de génération identique, mémoire externe désactivée. Séparer exactitude, longueur de réponse et capacité à réviser une erreur.

## Liens

À comparer : [[clear]], [[constitutional-ai]], [[deep-reinforcement-learning-from-human-preferences]]
