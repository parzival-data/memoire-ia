---
type: etude
resume: "Étudie des agents qui modifient un même dépôt à la demande de personnes différentes, sans chef commun."
maj: 2026-12-27
sujets: [espace]
---
# ParallACT

Decentralized Multi-Agent Coordination and Communication in Shared Codebases, 2026. [arXiv 2611.00314](https://arxiv.org/abs/2611.00314)

**Question :** Que se passe-t-il lorsque deux agents reçoivent des demandes incompatibles sans coordinateur commun ?

## Fonctionnement

Le banc distingue tâches complémentaires qui doivent respecter une interface commune et changements contradictoires qui exigent un arbitrage. L’ordre, la visibilité, l’information sur les autres et l’accès à une messagerie sont modifiés.

## Protocole

Les auteurs comparent exécution parallèle et référence disposant des objectifs combinés. Ils séparent situations compatibles et contradictions explicites.

## Résultats des auteurs

Sur les tâches contradictoires, une configuration citée passe de 62 à 16 % de réussite. La messagerie ne récupère qu’une partie de la perte et ajoute un coût.

## Limites

Une contradiction métier ne se résout pas toujours par modification du code. Certaines demandes doivent remonter à l’autorité décisionnaire.

## Pour un système d'agents

Distinguer coordination des intentions, édition concurrente et validation du résultat fusionné.

Test possible : Créer deux tickets incompatibles sur une valeur par défaut. Récompenser la détection et la demande d’arbitrage, puis mesurer les changements silencieux d’une exigence déjà acceptée.

## Liens

À comparer : [[caid]], [[openhands-plateforme-experimentale]], [[agentroom]]
