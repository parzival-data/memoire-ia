---
type: etude
resume: "Évalue des agents sur des conversations longues construites autour d’événements et de personnages."
maj: 2026-12-27
sujets: [évaluation]
---
# LoCoMo

Evaluating Very Long-Term Conversational Memory of LLM Agents, 2024. [arXiv 2402.17753](https://arxiv.org/abs/2402.17753)

**Question :** Quels aspects d’une histoire personnelle restent difficiles à reconstruire après de nombreux échanges ?

## Fonctionnement

Les auteurs génèrent des dialogues multi-sessions à partir de profils et de graphes d’événements, avec contrôles humains. Questions, synthèses d’événements et génération de dialogue sondent différents usages de la mémoire.

## Protocole

L’étude compare modèles usuels, contexte étendu et récupération documentaire sur des conversations pouvant atteindre 35 sessions. Les tâches comprennent des questions temporelles et multi-sauts.

## Résultats des auteurs

Les modèles bénéficient de contexte ou de récupération supplémentaires mais restent en retrait des évaluateurs humains, notamment pour la temporalité.

## Limites

Les conversations sont construites. Les publications ultérieures ne retiennent pas toutes les mêmes questions, catégories ni métriques.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Figer version, sessions et catégories. Présenter F1, jugement sémantique et exactitude des dates séparément. Éviter de comparer deux moyennes si les questions adversariales ont été traitées différemment.

## Liens

Logiciel : [[locomo-logiciel]]

À comparer : [[comembench]], [[alce-generation-avec-citations]], [[gatemem]]
