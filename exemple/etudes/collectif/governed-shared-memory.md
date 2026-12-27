---
type: etude
resume: "Teste les propriétés d’un service de mémoire commune au-delà de la seule recherche documentaire."
maj: 2026-12-27
sujets: [collectif]
---
# Governed Shared Memory

Governed Shared Memory for Multi-Agent LLM Systems, 2026. [arXiv 2606.24535](https://arxiv.org/abs/2606.24535)

Mécanisme contrôlé sur le résumé arXiv le 27/12/2026.

**Question :** L’ordre des opérations de filtrage, déduplication et contrôle des accès change-t-il les garanties de la mémoire ?

## Fonctionnement

Le dispositif représente portée, auteur, succession temporelle et contradictions. Il instrumente la propagation des changements et compare des chemins de consultation différents dans des groupes d’agents.

## Protocole

Les expériences mesurent visibilité, délai entre écriture et lecture, identité de l’auteur et séparation de groupes. Elles examinent aussi le traitement des informations quasi identiques.

## Résultats des auteurs

Les auteurs identifient un cas où une déduplication précoce écarte une correction avant son examen comme contradiction. Ils relèvent aussi un écart de portée entre chemins de consultation.

## Limites

Une campagne sans fuite observée sur un chemin ne prouve pas la cohérence de tous les modes d’accès.

## Pour un système d'agents

Rendre explicites l’auteur, la portée, la version et les droits de chaque contribution.

Test possible : Soumettre successivement deux phrases qui ne diffèrent que par la négation. Vérifier l’historique, la contradiction et les mêmes règles de visibilité sur recherche, lecture directe et export.

## Liens

À comparer : [[g-memory]], [[statefuse]], [[beyond-memory-majority]]
