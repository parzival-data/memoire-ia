---
type: etude
resume: "Produit des tâches d’entraînement à partir d’un petit stock d’instructions initiales."
maj: 2026-12-27
sujets: [poids]
---
# Self-Instruct

Self-Instruct: Aligning Language Models with Self-Generated Instructions, 2022. [arXiv 2212.10560](https://arxiv.org/abs/2212.10560)

**Question :** Comment étendre un corpus de consignes sans devoir rédiger manuellement chaque exemple ?

## Fonctionnement

Échantillonner des instructions de départ, générer de nouvelles tâches, leur attribuer entrées et réponses, filtrer les duplications et cas inadaptés puis ajuster le modèle sur l’ensemble synthétique.

## Protocole

Les auteurs évaluent le suivi d’instructions sur des tâches réservées et mènent des évaluations humaines sur des demandes nouvellement rédigées.

## Résultats des auteurs

Ils observent une progression par rapport au modèle de base et mettent à disposition un corpus synthétique pour étudier cet apprentissage.

## Limites

La génération peut reproduire des biais ou des erreurs. La diversité textuelle ne garantit pas la nouveauté fonctionnelle des tâches.

## Pour un système d'agents

Archiver l’état des paramètres et le protocole d’entraînement indépendamment des souvenirs consultables.

Test possible : Dédupliquer par famille de transformation avant partage entraînement et test. Revoir manuellement un échantillon de consignes ambiguës et mesurer le suivi sur des tâches créées indépendamment.

## Liens

À comparer : [[gradient-episodic-memory]], [[elastic-weight-consolidation]], [[synaptic-intelligence]]
