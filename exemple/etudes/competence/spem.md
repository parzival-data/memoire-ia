---
type: etude
resume: "Mémorise des compositions de compétences sous forme de graphes de dépendances."
maj: 2026-12-27
sujets: [compétence]
---
# SPEM

SPEM: Structure-Aware Procedural Memory for Efficient Skill Use in LLM Agents, 2026. [arXiv 2610.26995](https://arxiv.org/abs/2610.26995)

**Question :** Faut-il réutiliser une composition de compétences déjà connue ou reconstruire un plan à partir d’actions élémentaires ?

## Fonctionnement

Les actions simples et les graphes de compétences sont indexés séparément. Un graphe fiable est réutilisé directement. À défaut, un réseau sur graphe choisit les compétences selon l’état et leur structure. Les réussites enrichissent la bibliothèque.

## Protocole

Les auteurs évaluent ALFWorld et SkillsBench en suivant score, coût en jetons et durée d’exécution.

## Résultats des auteurs

Ils annoncent 87,1 % de réussite sur ALFWorld et 38,38 % sur la mesure de récompense de SkillsBench. Ces indicateurs ne sont pas interchangeables.

## Limites

Une structure qui a réussi peut figer des dépendances accidentelles. Une compétence périmée affecte tous ses graphes parents.

## Pour un système d'agents

Donner à chaque procédure une version, des préconditions, des effets attendus et un test de retrait.

Test possible : Changer les préconditions d’une compétence commune. Mesurer la détection des graphes devenus invalides et le coût de reconstruction par rapport à une sélection intégralement dynamique.

## Liens

À comparer : [[lifemem]], [[memcryst]], [[proactrl]]
