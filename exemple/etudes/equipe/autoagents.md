---
type: etude
resume: "Propose de composer une équipe d’experts en fonction de chaque tâche."
maj: 2026-12-27
sujets: [équipe]
---
# AutoAgents

AutoAgents: A Framework for Automatic Agent Generation, 2023. [arXiv 2309.17288](https://arxiv.org/abs/2309.17288)

**Question :** Quel est l’intérêt de générer une équipe d’experts différente pour chaque demande ?

## Fonctionnement

Identifier les expertises utiles, produire les profils des agents et établir un plan commun. Des participants spécialisés coopèrent pour proposer et réviser une solution à la demande initiale.

## Protocole

L’étude compare les solutions générées sur plusieurs bancs d’essai à celles d’équipes multi-agents de référence.

## Résultats des auteurs

Les auteurs rapportent des réponses plus cohérentes et plus précises sur les tâches mesurées et discutent l’intérêt de spécialiser les agents selon la demande.

## Limites

Former une équipe à chaque tâche consomme des appels. Des rôles portant des noms différents peuvent donner des réponses presque identiques.

## Pour un système d'agents

Définir explicitement qui propose, qui tranche, qui exécute et qui peut vérifier une décision.

Test possible : Comparer une équipe fixe et une équipe créée à la demande à budget de jetons identique. Mesurer la contribution marginale de chaque expert en retirant successivement sa sortie.

## Liens

À comparer : [[multi-agent-debate-mad]], [[debat-et-factualite-des-modeles-de-langue]], [[autogen]]
