---
type: etude
resume: "Appuie la critique d’une réponse sur des outils externes."
maj: 2026-12-27
sujets: [réflexion]
---
# CRITIC

CRITIC: Large Language Models Can Self-Correct with Tool-Interactive Critiquing, 2023. [arXiv 2305.11738](https://arxiv.org/abs/2305.11738)

**Question :** Quel effet une vérification par outil a-t-elle sur la qualité des autocorrections ?

## Fonctionnement

Le modèle produit une réponse initiale. Il détermine quelles parties sont vérifiables, interagit avec des outils adaptés et corrige la réponse à partir de leurs retours. Le cycle peut être répété.

## Protocole

Les expériences concernent notamment des questions factuelles et des raisonnements accompagnés de code. Les auteurs comparent correction assistée et autocritique sans retour externe.

## Résultats des auteurs

Les résultats soulignent la contribution du signal externe à la réussite des corrections dans les tâches évaluées.

## Limites

La fiabilité dépend de la source et du choix de vérification. Vérifier une affirmation secondaire peut laisser intacte l’erreur principale.

## Pour un système d'agents

Conserver la tentative originale et une preuve indépendante de l’utilité de la critique.

Test possible : Faire retourner à l’outil des résultats fiables puis ambigus. Compter corrections exactes, modifications injustifiées et cas où l’agent doit conserver son incertitude.

## Liens

À comparer : [[self-refine]], [[self-debugging]], [[chain-of-verification]]
