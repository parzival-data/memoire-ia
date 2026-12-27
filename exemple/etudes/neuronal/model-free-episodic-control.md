---
type: etude
resume: "Choisit une action à partir de rendements déjà observés dans des états identiques ou proches."
maj: 2026-12-27
sujets: [neuronal]
---
# Model-Free Episodic Control

Model-Free Episodic Control, 2016. [arXiv 1606.04460](https://arxiv.org/abs/1606.04460)

**Question :** Jusqu’où un agent peut-il décider à partir de ses meilleurs épisodes passés dans des états proches ?

## Fonctionnement

Un tampon conserve pour chaque action les meilleurs retours observés. Si l’état n’est pas connu exactement, la valeur est estimée à partir des états voisins dans une représentation compacte. Le choix privilégie les actions les mieux notées.

## Protocole

Les auteurs comparent vitesse d’acquisition et récompenses sur des jeux Atari et des environnements de navigation en trois dimensions.

## Résultats des auteurs

Le contrôle épisodique apprend rapidement et peut dépasser les références de l’époque sur certains environnements.

## Limites

Le maximum historique surestime une action qui n’a réussi que par chance. Une représentation inadéquate confond des états d’effet opposé.

## Pour un système d'agents

Distinguer les activations transitoires, l’état externe adressable et les paramètres appris.

Test possible : Introduire une récompense rare et aléatoire. Comparer maximum, rendement moyen et estimation prudente sur les retours obtenus après répétition.

## Liens

À comparer : [[end-to-end-memory-networks]], [[neural-turing-machines]], [[memorizing-transformers]]
