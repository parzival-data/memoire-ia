---
type: etude
resume: "Étudie quels éléments d’un travail récurrent méritent de survivre entre sessions et entre utilisateurs."
maj: 2026-12-27
sujets: [collectif]
---
# Shared Selective Persistent Memory

Shared Selective Persistent Memory for Agentic LLM Systems, 2026. [arXiv 2607.09493](https://arxiv.org/abs/2607.09493)

**Question :** Quelles parties d’une session peuvent être transmises à un collègue sans lui remettre tout l’historique ?

## Fonctionnement

Enregistrer spécifications, schémas de données, configuration des outils et contraintes de sortie. Écarter les raisonnements propres à la session. Regrouper les invariants en espaces de travail transmissibles sous contrôle des rôles.

## Protocole

Réplication contrôlée sur quatre jeux publics puis évaluation sur 24 tâches récurrentes en entreprise. Les comparaisons portent sur réussite et volume de contexte.

## Résultats des auteurs

La mémoire sélective termine 23 tâches sur 24 contre 19 et 17 pour les deux alternatives. Les différences par paire ne sont pas significatives sur cet échantillon.

## Limites

La sélection suppose des invariants assez stables. Un schéma périmé peut rendre le réemploi incorrect.

## Pour un système d'agents

Rendre explicites l’auteur, la portée, la version et les droits de chaque contribution.

Test possible : Faire évoluer le schéma entre deux lots et ajouter une restriction de rôle. Comparer réussite, coût, violations et réutilisation de champs obsolètes en élargissant l’échantillon.

## Liens

À comparer : [[aim]], [[sharemem]], [[g-memory]]
