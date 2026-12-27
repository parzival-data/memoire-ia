---
type: etude
resume: "Intègre la recherche de segments voisins au calcul interne d’un modèle de langue."
maj: 2026-12-27
sujets: [recherche]
---
# RETRO

Improving language models by retrieving from trillions of tokens, 2021. [arXiv 2112.04426](https://arxiv.org/abs/2112.04426)

**Question :** Comment intégrer une très grande collection de segments de référence à la génération neuronale ?

## Fonctionnement

Découper le texte en blocs, retrouver leurs voisins avec un encodeur figé, encoder les segments et leurs suites puis injecter ces représentations par attention croisée dans le générateur. L’apprentissage exploite ce mécanisme de lecture.

## Protocole

L’étude examine des bases atteignant des milliers de milliards de jetons, la modélisation de langue et des tâches de questions-réponses. Les recouvrements des données sont discutés.

## Résultats des auteurs

Les auteurs rapportent qu’un modèle enrichi par récupération peut rivaliser avec des modèles paramétriques sensiblement plus grands dans certaines mesures.

## Limites

Le volume de l’index, le voisinage approché et les coûts d’entraînement rendent la transposition à une machine personnelle incertaine.

## Pour un système d'agents

Rendre le classement des sources observable indépendamment du générateur.

Test possible : Construire un corpus réduit et dédupliqué. Varier taille de bloc et nombre de voisins, puis mesurer le gain marginal face au coût mémoire et au délai de requête.

## Liens

À comparer : [[knn-lm]], [[replug]], [[rag-lewis-et-coll]]
