---
type: etude
resume: "Évalue un dialogue entre agents jouant des rôles complémentaires."
maj: 2026-12-27
sujets: [équipe]
---
# CAMEL

CAMEL: Communicative Agents for "Mind" Exploration of Large Language Model Society, 2023. [arXiv 2303.17760](https://arxiv.org/abs/2303.17760)

**Question :** Quel rôle jouent les consignes initiales dans la capacité de deux agents à poursuivre un objectif commun ?

## Fonctionnement

Un agent précise la tâche, puis deux modèles prennent les rôles d’utilisateur et d’assistant. Des instructions initiales organisent les tours. Les dialogues produits servent à analyser la coopération et à constituer des données.

## Protocole

Les auteurs étudient les interactions sur différents métiers et tâches et examinent les comportements indésirables apparus dans les échanges.

## Résultats des auteurs

Ils montrent qu’un dialogue prolongé peut produire des solutions et des corpus d’interactions. Ils relèvent aussi des écarts de rôle et des boucles.

## Limites

L’obéissance aux rôles n’atteste pas que le problème a été résolu. Deux instances d’un même modèle partagent des biais.

## Pour un système d'agents

Définir explicitement qui propose, qui tranche, qui exécute et qui peut vérifier une décision.

Test possible : Comparer consigne commune et rôles complémentaires. Mesurer tours sans action, dérive par rapport au but, fréquence des inversions de rôle et résultat vérifié.

## Liens

Logiciel : [[camel-logiciel]]

À comparer : [[debat-et-factualite-des-modeles-de-langue]], [[metagpt]], [[autogen]]
