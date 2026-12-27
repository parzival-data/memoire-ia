---
type: etude
resume: "Protège les anciennes politiques en ajoutant des modules au lieu de réécrire tous les paramètres."
maj: 2026-12-27
sujets: [poids]
---
# Progressive Neural Networks

Progressive Neural Networks, 2016. [arXiv 1606.04671](https://arxiv.org/abs/1606.04671)

**Question :** Peut-on réutiliser des représentations existantes pour une nouvelle tâche sans modifier les anciennes politiques ?

## Fonctionnement

Entraîner une colonne neuronale par tâche. Geler les colonnes anciennes. Des connexions latérales transmettent certaines de leurs activations à la nouvelle colonne, qui choisit comment les exploiter.

## Protocole

Les expériences de transfert entre tâches de renforcement incluent Atari. Une analyse de sensibilité cherche à identifier les couches dont les représentations sont réemployées.

## Résultats des auteurs

Les auteurs observent des transferts aux niveaux perceptif et décisionnel tout en protégeant les paramètres des anciennes colonnes.

## Limites

La taille de l’ensemble augmente avec les tâches et la sélection de la bonne colonne peut supposer que l’identité de tâche est connue.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Ajouter une succession de tâches proches puis éloignées. Mesurer performance de transfert par paramètre ajouté et tester un routage dont l’identité de tâche n’est pas donnée.

## Liens

À comparer : [[elastic-weight-consolidation]], [[clear]], [[constitutional-ai]]
