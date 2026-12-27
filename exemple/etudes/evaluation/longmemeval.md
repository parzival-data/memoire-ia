---
type: etude
resume: "Décompose l’évaluation de la mémoire conversationnelle en cinq aptitudes observables."
maj: 2026-12-27
sujets: [évaluation]
---
# LongMemEval

LongMemEval: Benchmarking Chat Assistants on Long-Term Interactive Memory, 2024. [arXiv 2410.10813](https://arxiv.org/abs/2410.10813)

**Question :** Comment reconnaître une mémoire qui retrouve bien des faits isolés mais échoue dès qu’ils évoluent entre sessions ?

## Fonctionnement

Des questions sont associées à des indices répartis dans de longues suites de sessions. Le banc distingue extraction, raisonnement entre sessions, temporalité, mise à jour et abstention. L’analyse sépare indexation, récupération et lecture.

## Protocole

Les auteurs construisent 500 questions et comparent assistants commerciaux, modèles à contexte long et systèmes de mémoire avec plusieurs choix d’indexation et de recherche.

## Résultats des auteurs

Ils rapportent une chute d’environ 30 % de précision pour des systèmes confrontés à des interactions prolongées et identifient plusieurs leviers liés à la granularité et au temps.

## Limites

La bonne réponse ne dit pas si le bon passage a été récupéré. Les distracteurs construits ne couvrent pas les pratiques d’une équipe réelle.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Publier les cinq scores, la présence de la preuve dans les premiers résultats et la réponse conditionnelle à cette présence. Répéter après redémarrage avec les mêmes identifiants.

## Liens

Logiciel : [[longmemeval-logiciel]]

À comparer : [[locomo]], [[gatemem]], [[comembench]]
