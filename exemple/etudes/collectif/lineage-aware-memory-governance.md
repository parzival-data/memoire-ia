---
type: etude
resume: "Contrôle les connaissances dérivées à partir de la provenance de leurs entrées."
maj: 2026-12-27
sujets: [collectif]
---
# Lineage-Aware Memory Governance

Lineage-Aware Memory Governance: A Derivation-Gated Framework for Privacy-Preserving Column-Level Access Control in Enterprise AI Agents, 2026. [arXiv 2610.07258](https://arxiv.org/abs/2610.07258)

Mécanisme contrôlé sur le résumé arXiv le 27/12/2026.

**Question :** Comment empêcher qu’une synthèse reste visible alors que sa source n’est plus autorisée ?

## Fonctionnement

Enregistrer les dépendances des résultats dérivés. À la recherche, confronter leur ascendance documentée aux autorisations du demandeur. Refuser les dérivations qui reposent sur une source exclue selon la règle étudiée.

## Protocole

Six expériences portent sur la circulation d’informations entre services et la dégradation du dispositif en présence d’une filiation incomplète.

## Résultats des auteurs

Les auteurs rapportent une disparition des fuites mesurées lorsque 75 à 90 % de la filiation est renseignée selon les scénarios. Ils distinguent cette observation de la propriété théorique conditionnelle.

## Limites

Ce seuil n’est pas une garantie. Une variable dérivée non reliée à sa source peut transporter une information sensible et échapper au filtre.

## Pour un système d'agents

Rendre explicites l’auteur, la portée, la version et les droits de chaque contribution.

Test possible : Créer une donnée, deux résumés successifs et une agrégation. Retirer aléatoirement des liens de filiation et mesurer la courbe de divulgation ainsi que les refus excessifs.

## Liens

À comparer : [[aecg]], [[sharemem]], [[aim]]
