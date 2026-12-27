---
type: etude
resume: "Évalue les capacités de décision des modèles dans huit environnements interactifs."
maj: 2026-12-27
sujets: [évaluation]
---
# AgentBench

AgentBench: Evaluating LLMs as Agents, 2023. [arXiv 2308.03688](https://arxiv.org/abs/2308.03688)

**Question :** Quelles erreurs de décision apparaissent lorsqu’un modèle doit agir pendant plusieurs tours dans des environnements différents ?

## Fonctionnement

Chaque environnement définit les observations disponibles, la syntaxe des actions et le critère final. Le modèle prend une décision, reçoit un retour et poursuit jusqu’à une issue terminale ou l’épuisement du budget.

## Protocole

Les auteurs comparent des modèles commerciaux et ouverts dans huit environnements couvrant divers types de raisonnement et d’utilisation d’outils.

## Résultats des auteurs

Ils relèvent des difficultés de suivi d’instructions et de décision sur des séquences prolongées. L’effet de l’entraînement sur du code diffère selon les tâches.

## Limites

Les moyennes agrégées donnent beaucoup de poids aux environnements sélectionnés. Les versions et formats d’action ont une incidence directe.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Réutiliser le même ensemble d’outils. Distinguer réponse mal formée, action admissible mais inefficace et incapacité à finir avant la limite.

## Liens

Logiciel : [[agentbench-logiciel]]

À comparer : [[swe-bench]], [[comembench]], [[arc-ai2-reasoning-challenge]]
