---
type: etude
resume: "Distingue les souvenirs personnels et les souvenirs transmissibles entre utilisateurs et agents."
maj: 2026-12-27
sujets: [collectif]
---
# AIM

AIM: A Privacy-Aware Interoperable Memory Framework for Multi-Agent Multi-User LLM Systems, 2026. [arXiv 2609.12320](https://arxiv.org/abs/2609.12320)

**Question :** Comment distinguer une erreur de visibilité d’une mauvaise opération sur le contenu d’une mémoire ?

## Fonctionnement

Classer la visibilité d’une entrée, conserver ses métadonnées et limiter l’index accessible au demandeur. Une opération de mémoire inclut aussi l’action attendue et son effet sur l’état déjà stocké.

## Protocole

L’étude sépare classification de la visibilité, exactitude stricte d’une opération et acceptation tenant compte de l’état final.

## Résultats des auteurs

Les scores annoncés sont respectivement de 96,0 %, 58,8 % et 70,5 %. Le bon classement de visibilité ne garantit donc pas la bonne mise à jour.

## Limites

Les classes prévues simplifient les politiques d’une équipe où des droits peuvent varier par projet, source et durée.

## Pour un système d'agents

Rendre explicites l’auteur, la portée, la version et les droits de chaque contribution.

Test possible : Construire une matrice utilisateur × groupe × opération. Vérifier que les résultats intermédiaires de la recherche respectent aussi les droits avant toute génération de texte.

## Liens

À comparer : [[g-memory]], [[shared-selective-persistent-memory]], [[sharemem]]
