---
type: etude
resume: "Évalue la conservation des souvenirs avant de connaître les questions qui seront posées."
maj: 2026-12-27
sujets: [oubli]
---
# Learning What to Remember

Learning What to Remember: A Cognitively Grounded Multi-Factor Value Model for Agentic Memory, 2026. [arXiv 2606.12945](https://arxiv.org/abs/2606.12945)

**Question :** Comment mesurer la capacité d’oubli lorsque les requêtes futures restent inconnues au moment du tri ?

## Fonctionnement

Un calcul de valeur combine plusieurs facteurs et règle leur poids. Les expériences opposent consolidation sans connaissance des requêtes futures et classement guidé par ces requêtes, en traitement hors ligne ou en flux.

## Protocole

Sur LongMemEval-S, l’analyse hors ligne retient 30 % du stock pour 479 cas. L’étude ajoute une évaluation des réponses en flux et un transfert sans adaptation vers 1 527 questions LoCoMo.

## Résultats des auteurs

En flux, l’exactitude appariée atteint 34,9 % contre 32,3 % pour rôle et récence. L’intervalle de l’écart inclut zéro. Le transfert direct sur LoCoMo ne domine pas les témoins simples.

## Limites

Les poids peuvent apprendre la distribution particulière du travail. Une bonne sélection interne n’assure pas une meilleure réponse finale.

## Pour un système d'agents

Spécifier séparément la baisse de priorité, l’invalidation, la compression et la suppression.

Test possible : Décider de l’éviction avant de générer les questions. Geler les poids puis tester sur un autre type de dialogue en fournissant séparément résultats de rétention et de réponse.

## Liens

À comparer : [[memorybank]], [[sleepgate]], [[sleep-consolidated-memory]]
