---
type: etude
resume: "Apprend par auto-supervision à insérer des appels d’outils utiles dans une séquence de texte."
maj: 2026-12-27
sujets: [poids]
---
# Toolformer

Toolformer: Language Models Can Teach Themselves to Use Tools, 2023. [arXiv 2302.04761](https://arxiv.org/abs/2302.04761)

**Question :** Peut-on apprendre la sélection d’outils à partir de leur contribution à la prédiction du texte futur ?

## Fonctionnement

Proposer des appels à partir de quelques démonstrations. Les exécuter puis comparer la prédiction du texte futur avec et sans résultat. Les appels jugés utiles enrichissent les données d’ajustement du modèle.

## Protocole

L’étude emploie plusieurs outils dont calculatrice, recherche, calendrier et traduction et examine les performances sur des tâches en aval.

## Résultats des auteurs

Les auteurs rapportent des gains sur plusieurs tâches sans perte majeure des capacités de modélisation de langue évaluées.

## Limites

Une API utile pour prédire du texte ne convient pas automatiquement à une action irréversible. L’objectif ne vérifie pas toutes les autorisations.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Fournir des outils factices dont certains sont lents ou indisponibles. Mesurer précision des arguments, proportion d’appels inutiles et capacité de repli.

## Liens

À comparer : [[playing-atari-with-deep-reinforcement-learning]], [[deep-reinforcement-learning-from-human-preferences]], [[proximal-policy-optimization]]
