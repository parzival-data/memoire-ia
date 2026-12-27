---
type: etude
resume: "Apprend des fonctions réutilisables dans un monde ouvert grâce à l’exploration et au retour d’exécution."
maj: 2026-12-27
sujets: [compétence]
---
# Voyager

Voyager: An Open-Ended Embodied Agent with Large Language Models, 2023. [arXiv 2305.16291](https://arxiv.org/abs/2305.16291)

**Question :** Comment transmettre à un nouveau monde une action que l’agent a découverte et vérifiée dans le précédent ?

## Fonctionnement

Un programme adaptatif choisit un objectif. Le modèle produit du code, reçoit erreurs et observations, puis réessaie. Une procédure de vérification décide de la réussite. Le code validé est décrit, indexé et rappelé pour composer de nouvelles actions.

## Protocole

L’agent est évalué dans Minecraft sur les objets distincts, l’exploration, les jalons technologiques et le transfert des compétences vers un monde neuf.

## Résultats des auteurs

Les auteurs annoncent 3,3 fois plus d’objets distincts et une distance 2,3 fois plus grande que leurs références. Ils observent aussi la réutilisation de code dans un autre monde.

## Limites

Les interfaces du jeu et les capacités du modèle de code conditionnent les gains. Le transfert à des outils professionnels reste à démontrer.

## Pour un système d'agents

Donner à chaque procédure une version, des préconditions, des effets attendus et un test de retrait.

Test possible : Stocker chaque compétence avec préconditions, version et test. Rejouer sur une carte inédite en séparant rappel de code, réécriture et réussite effective.

## Liens

Logiciel : [[voyager-logiciel]]

À comparer : [[inducing-programmatic-skills]], [[proactrl]], [[language-models-as-tool-makers]]
