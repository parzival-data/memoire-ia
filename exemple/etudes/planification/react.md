---
type: etude
resume: "Alterne raisonnement et interaction avec un environnement qui renvoie de nouvelles observations."
maj: 2026-12-27
sujets: [planification]
---
# ReAct

ReAct: Synergizing Reasoning and Acting in Language Models, 2022. [arXiv 2210.03629](https://arxiv.org/abs/2210.03629)

**Question :** À quel moment une observation externe doit-elle infléchir le raisonnement qui détermine l’action suivante ?

## Fonctionnement

Le modèle choisit une action ou produit une étape de raisonnement à partir de l’état courant. L’environnement exécute les actions admissibles et ajoute le résultat. Cette boucle continue jusqu’à réponse finale ou limite de pas.

## Protocole

Questions multi-sauts sur HotpotQA, vérification de faits sur FEVER et décisions interactives dans ALFWorld et WebShop. Comparaisons avec raisonnement ou action seuls.

## Résultats des auteurs

Les auteurs constatent des bénéfices sur les tâches interactives et montrent que la recherche peut réduire les erreurs factuelles. Les résultats varient selon le succès de la recherche.

## Limites

L’historique d’une trajectoire ne constitue pas une mémoire persistante. Un outil défaillant peut bloquer la boucle.

## Pour un système d'agents

Séparer état observé, plan proposé et action validée. Conserver une trace des révisions du plan.

Test possible : Journaliser l’action, son coût, l’observation et la décision vérifiable suivante. Introduire une observation périmée puis un délai d’outil et compter répétitions, corrections et abandons.

## Liens

À comparer : [[language-agent-tree-search]], [[rewoo]], [[graph-of-thoughts]]
