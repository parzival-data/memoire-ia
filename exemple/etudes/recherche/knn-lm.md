---
type: etude
resume: "Mélange la distribution d’un modèle de langue et celle des continuations de contextes voisins."
maj: 2026-12-27
sujets: [recherche]
---
# kNN-LM

Generalization through Memorization: Nearest Neighbor Language Models, 2019. [arXiv 1911.00172](https://arxiv.org/abs/1911.00172)

**Question :** Un précédent contexte proche aide-t-il à prédire les mots rares mieux que les seuls poids du modèle ?

## Fonctionnement

Construire un magasin de représentations de contextes avec leur jeton suivant. À la prédiction, retrouver les représentations les plus proches, agréger leurs votes selon la distance et interpoler avec la distribution du modèle.

## Protocole

Les auteurs mesurent la perplexité et étudient notamment l’intérêt de magasins externes adaptés au domaine sans nouvel entraînement du modèle de base.

## Résultats des auteurs

Les gains observés concernent notamment des suites rares où un exemple pertinent existe dans le magasin.

## Limites

Les coûts de lecture et les recouvrements entre corpus influencent le résultat. Une continuation probable n’est pas un fait vérifié.

## Pour un système d'agents

Rendre le classement des sources observable indépendamment du générateur.

Test possible : Séparer les ensembles avec déduplication documentaire, puis mesurer l’apport du magasin sur termes rares et fréquents ainsi que la latence par jeton.

## Liens

À comparer : [[retro]], [[replug]], [[corrective-rag]]
