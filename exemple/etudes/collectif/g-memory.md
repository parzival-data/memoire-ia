---
type: etude
resume: "Relie interactions d’équipe, requêtes antérieures et leçons générales dans trois graphes."
maj: 2026-12-27
sujets: [collectif]
---
# G-Memory

G-Memory: Tracing Hierarchical Memory for Multi-Agent Systems, 2025. [arXiv 2506.07398](https://arxiv.org/abs/2506.07398)

**Question :** À quel niveau de détail une équipe doit-elle relire ses collaborations pour réussir une tâche nouvelle ?

## Fonctionnement

La mémoire relie graphes d’interactions, de requêtes et d’enseignements. Une traversée bidirectionnelle part de la tâche courante pour extraire des leçons et des portions de trajectoires, qui servent à informer les participants.

## Protocole

Les auteurs intègrent cette couche à plusieurs cadres multi-agents et évaluent des tâches d’action incarnée et de questions de connaissances.

## Résultats des auteurs

Ils rapportent des améliorations maximales de 20,89 % et 10,12 % selon ces deux familles. Il s’agit des meilleurs écarts rapportés, sans garantie de gain moyen équivalent.

## Limites

La portée de partage et l’interférence entre rôles requièrent des tests spécifiques. Une trace collective contient parfois des données privées.

## Pour un système d'agents

Rendre explicites l’auteur, la portée, la version et les droits de chaque contribution.

Test possible : Faire changer les rôles entre deux tâches. Comparer archive brute, leçons seules et rappel combiné, puis vérifier quel agent a effectivement utilisé chaque élément.

## Liens

À comparer : [[aecg]], [[aim]], [[beyond-memory-majority]]
