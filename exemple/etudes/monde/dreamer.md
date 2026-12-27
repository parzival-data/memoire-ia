---
type: etude
resume: "Apprend une politique en optimisant des trajectoires imaginées dans un espace latent."
maj: 2026-12-27
sujets: [monde]
---
# Dreamer

Dream to Control: Learning Behaviors by Latent Imagination, 2019. [arXiv 1912.01603](https://arxiv.org/abs/1912.01603)

**Question :** Un agent peut-il apprendre à agir longtemps en explorant les représentations latentes de son environnement ?

## Fonctionnement

Le système apprend la dynamique cachée et les récompenses depuis les images. Il simule alors des séquences dans cet espace, estime leur valeur et propage le signal d’apprentissage vers la politique. Les observations réelles corrigent le modèle.

## Protocole

Vingt tâches de contrôle visuel servent à comparer efficacité en interactions, temps de calcul et performance finale.

## Résultats des auteurs

Les auteurs rapportent un avantage sur les références étudiées dans cet ensemble de tâches et analysent l’apprentissage de comportements par imagination.

## Limites

Les erreurs du modèle peuvent être exploitées par la politique. Des trajectoires imaginées trop longues amplifient les décalages.

## Pour un système d'agents

Séparer observations réelles, transitions prédites, politique d’action et signal de récompense.

Test possible : Mesurer le retour prédit et réalisé pour plusieurs horizons. Interrompre la simulation lorsque l’erreur empirique dépasse un seuil défini sur validation.

## Liens

À comparer : [[planet]], [[muzero]], [[dreamerv3]]
