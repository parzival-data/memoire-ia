---
type: etude
resume: "Formalise la coordination décentralisée par validation locale des changements d’un état sémantique partagé."
maj: 2026-12-27
sujets: [collectif]
---
# Semantic Fusion

Semantic Fusion: Verifiable Alignment in Decentralized Multi-Agent Systems, 2026. [arXiv 2601.12580](https://arxiv.org/abs/2601.12580)

**Question :** Sous quelles hypothèses une propriété vérifiée dans la vue locale d’un agent reste-t-elle valide pour le système global ?

## Fonctionnement

Chaque agent travaille sur une projection de la mémoire, propose des mises à jour puis les soumet à une validation fondée sur une ontologie. La vue est rafraîchie suivant les règles du système. La production de propositions peut être variable.

## Protocole

L’article développe un résultat de bisimulation entre exécution locale et projection de la sémantique globale, en cadres déterministe et probabiliste. Il examine les conditions nécessaires au transfert de propriétés.

## Résultats des auteurs

La contribution est une garantie formelle conditionnelle, qui s’applique aux opérations satisfaisant le contrat du modèle étudié.

## Limites

Une ontologie incomplète peut admettre une proposition factuellement fausse. Un service ordinaire de stockage partagé ne remplit pas automatiquement les hypothèses du théorème.

## Pour un système d'agents

Rendre explicites l’auteur, la portée, la version et les droits de chaque contribution.

Test possible : Décrire un domaine à trois agents et deux invariants. Pour chaque changement, comparer les vues projetées et l’état global avant et après rafraîchissement et noter toute opération hors contrat.

## Liens

À comparer : [[lineage-aware-memory-governance]], [[aecg]], [[sharemem]]
