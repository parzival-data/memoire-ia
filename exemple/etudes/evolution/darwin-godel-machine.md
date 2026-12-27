---
type: etude
resume: "Sélectionne par des tests de programmation des agents qui modifient leur propre implémentation."
maj: 2026-12-27
sujets: [évolution]
---
# Darwin Gödel Machine

Darwin Godel Machine: Open-Ended Evolution of Self-Improving Agents, 2025. [arXiv 2505.22954](https://arxiv.org/abs/2505.22954)

**Question :** L’agent peut-il améliorer son propre environnement logiciel en conservant plusieurs lignées de modifications ?

## Fonctionnement

Choisir un agent parent, lui faire proposer un changement de son propre code et évaluer le descendant. Archiver les variantes avec leur filiation, leurs traces et leurs scores. La boucle agit sur le logiciel qui entoure le modèle.

## Protocole

Les auteurs étudient des tâches de SWE-bench et Polyglot et comparent la recherche ouverte à des variantes sans certains mécanismes d’amélioration.

## Résultats des auteurs

Ils annoncent des passages de 20 à 50 % sur leur évaluation SWE-bench et de 14,2 à 30,7 % sur Polyglot. Les changements portent entre autres sur les outils et la gestion du contexte.

## Limites

Un score de tests ne constitue pas une preuve de correction générale. L’évolution peut exploiter les faiblesses d’un validateur.

## Pour un système d'agents

Séparer les variantes proposées du mécanisme qui les évalue et conserve la version stable.

Test possible : Garder le validateur et les tests cachés hors du périmètre modifiable. Exécuter chaque variante isolément, puis exiger une évaluation indépendante avant toute promotion réversible.

## Liens

Logiciel : [[darwin-godel-machine-logiciel]]

À comparer : [[aflow]], [[alphaevolve]], [[automated-design-of-agentic-systems]]
