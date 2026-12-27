---
type: etude
resume: "Transmet les états d’un segment de texte au suivant pour allonger les dépendances exploitables."
maj: 2026-12-27
sujets: [neuronal]
---
# Transformer-XL

Transformer-XL: Attentive Language Models Beyond a Fixed-Length Context, 2019. [arXiv 1901.02860](https://arxiv.org/abs/1901.02860)

**Question :** Comment maintenir l’information utile lorsque le traitement du texte doit changer de segment ?

## Fonctionnement

Les états cachés des segments précédents sont mis en cache et réutilisés comme contexte. Le gradient est arrêté vers le passé mis en cache. Les positions relatives distinguent les distances malgré le changement de segment.

## Protocole

Les auteurs étudient la modélisation de langue à l’échelle des mots et caractères sur plusieurs corpus et analysent la longueur effective des dépendances.

## Résultats des auteurs

Ils observent une meilleure exploitation d’informations éloignées et une réutilisation de calculs pendant l’évaluation.

## Limites

Un cache de segments reste borné et transitoire. Il ne rend pas les faits individuellement modifiables ni persistants entre utilisateurs.

## Pour un système d'agents

Distinguer les activations transitoires, l’état externe adressable et les paramètres appris.

Test possible : Déplacer un fait avant une frontière de segment et mesurer son influence en faisant varier la taille du cache. Refaire le test après réinitialisation.

## Liens

À comparer : [[compressive-transformer]], [[titans]], [[memorizing-transformers]]
