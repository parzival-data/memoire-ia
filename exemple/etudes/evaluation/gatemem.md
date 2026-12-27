---
type: etude
resume: "Évalue ensemble utilité, contrôle d’accès et oubli après suppression dans une mémoire commune."
maj: 2026-12-27
sujets: [évaluation]
---
# GateMem

GateMem: Benchmarking Memory Governance in Multi-Principal Shared-Memory Agents, 2026. [arXiv 2606.18829](https://arxiv.org/abs/2606.18829)

**Question :** Un souvenir est-il encore accessible après changement de rôle ou demande de retrait ?

## Fonctionnement

Des épisodes impliquent plusieurs personnes et niveaux de droits. Des mises à jour successives et des demandes de suppression modifient l’état attendu. Des points de contrôle cachés interrogent les agents dans des contextes d’autorisation différents.

## Protocole

Quatre domaines simulés sont comparés sur service légitime, mise à jour des états, restrictions d’accès et oubli visible depuis l’agent. Plusieurs moteurs et stratégies de rappel sont testés.

## Résultats des auteurs

Les auteurs observent encore des divulgations avec mémoire externe et recherche. Le meilleur score de gouvernance de leur comparaison impose un contexte coûteux.

## Limites

Une réponse silencieuse ne prouve aucune destruction physique des copies. Les scénarios simulés ne couvrent pas toutes les règles d’une organisation.

## Pour un système d'agents

Versionner les tâches, les juges et les critères de réussite avec les résultats.

Test possible : Après révocation, interroger le texte source, son résumé et une inférence dérivée sous deux rôles. Compter séparément divulgations, refus abusifs et réponses obsolètes.

## Liens

À comparer : [[locomo]], [[longmemeval]], [[comembench]]
