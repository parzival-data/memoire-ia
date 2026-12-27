---
type: etude
resume: "Décompose le contrôle en représentation visuelle, prédiction séquentielle et décision compacte."
maj: 2026-12-27
sujets: [monde]
---
# World Models

World Models, 2018. [arXiv 1803.10122](https://arxiv.org/abs/1803.10122)

**Question :** Dans quelle mesure une politique apprise en simulation générée se transfère-t-elle au véritable environnement de référence ?

## Fonctionnement

Un autoencodeur variationnel comprime les images. Un modèle récurrent prédit la distribution de la prochaine représentation. Un petit contrôleur utilise état latent et mémoire récurrente. Des essais se déroulent entièrement dans le monde généré.

## Protocole

Les expériences illustrent notamment la conduite et l’évitement dans un contexte de jeu, avec transfert depuis des trajectoires simulées vers l’environnement d’origine.

## Résultats des auteurs

Les auteurs montrent qu’une politique entraînée dans certaines simulations apprises peut fonctionner dans le monde de référence.

## Limites

Le contrôleur peut apprendre à exploiter des imperfections du simulateur. La diversité des transitions de départ conditionne le transfert.

## Pour un système d'agents

Séparer observations réelles, transitions prédites, politique d’action et signal de récompense.

Test possible : Comparer le même contrôleur dans le simulateur appris et celui qui a produit les observations. Classer les divergences par événement rare ou transition mal modélisée.

## Liens

À comparer : [[dreamerv3]], [[dreamer]], [[muzero]]
