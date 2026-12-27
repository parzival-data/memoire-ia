---
type: etude
resume: "Entraîne un mécanisme de sélection et de compression des entrées périmées du cache d’attention."
maj: 2026-12-27
sujets: [oubli]
---
# SleepGate

Learning to Forget: Sleep-Inspired Memory Consolidation for Resolving Proactive Interference in Large Language Models, 2026. [arXiv 2603.14517](https://arxiv.org/abs/2603.14517)

**Question :** Peut-on empêcher une association ancienne d’éclipser la dernière valeur d’une clé dans le cache d’attention ?

## Fonctionnement

Un détecteur repère les conflits. Une porte apprise choisit les entrées du cache clés-valeurs à évincer ou compresser. Une consolidation regroupe les survivantes pendant de courts cycles intercalés dans l’inférence.

## Protocole

Transformer de quatre couches et 793 000 paramètres sur une tâche contrôlée d’interférence proactive. Comparaison au cache complet, à une fenêtre glissante et à d’autres politiques d’éviction.

## Résultats des auteurs

Le rappel atteint 99,5 % à une profondeur d’interférence de 5 et 97,0 % à 10. Les cinq références restent sous 18 % dans ces conditions.

## Limites

Le résultat concerne un cache interne et un petit modèle expérimental. Il ne démontre ni persistance après redémarrage ni efficacité sur un modèle de production.

## Pour un système d'agents

Spécifier séparément la baisse de priorité, l’invalidation, la compression et la suppression.

Test possible : Mesurer le rappel de la dernière valeur et la capacité à restituer les anciennes sur demande historique. Répéter en augmentant taille du modèle et diversité des séquences.

## Liens

À comparer : [[sleep-consolidated-memory]], [[do-agents-need-to-sleep]], [[learning-what-to-remember]]
