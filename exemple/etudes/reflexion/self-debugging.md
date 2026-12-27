---
type: etude
resume: "Demande à un modèle d’expliquer et de corriger les programmes qu’il vient de produire."
maj: 2026-12-27
sujets: [réflexion]
---
# Self-Debugging

Teaching Large Language Models to Self-Debug, 2023. [arXiv 2304.05128](https://arxiv.org/abs/2304.05128)

**Question :** Dans quels cas expliquer un programme permet-il de réparer une erreur avant de produire un nouvel essai ?

## Fonctionnement

Produire une solution, la faire expliquer par le modèle, exploiter si possible les résultats d’exécution ou de tests, puis réviser le programme. Plusieurs variantes évaluent les informations disponibles à chaque étape.

## Protocole

L’étude examine Spider pour la génération SQL, TransCoder pour la traduction de programmes et MBPP pour le code vérifié par tests.

## Résultats des auteurs

Les auteurs rapportent pour Spider des gains de 2 à 3 % grâce à l’explication et des effets plus marqués sur les cas difficiles. Les tests contribuent au réemploi des candidats échoués.

## Limites

L’explication peut décrire l’intention sans correspondre au comportement réel. Des tests incomplets laissent passer des correctifs fragiles.

## Pour un système d'agents

Conserver la tentative originale et une preuve indépendante de l’utilité de la critique.

Test possible : Séparer tests visibles et tests cachés. Comparer répétition indépendante, explication seule et révision avec retour d’exécution sous un même nombre de générations.

## Liens

À comparer : [[self-refine]], [[reflexion-article]], [[critic]]
