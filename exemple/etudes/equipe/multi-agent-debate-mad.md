---
type: etude
resume: "Introduit une contradiction organisée pour sortir d’une première réponse trop stable."
maj: 2026-12-27
sujets: [équipe]
---
# Multi-Agent Debate (MAD)

Encouraging Divergent Thinking in Large Language Models through Multi-Agent Debate, 2023. [arXiv 2305.19118](https://arxiv.org/abs/2305.19118)

**Question :** Quel degré de contradiction et quelle règle d’arrêt rendent le débat plus utile qu’une simple révision ?

## Fonctionnement

Des agents exposent puis contestent leurs arguments. Un juge observe les échanges, détermine si la discussion doit continuer et produit une conclusion. Le niveau d’opposition et le moment d’arrêt sont modulés.

## Protocole

L’étude combine traduction et raisonnement arithmétique contre-intuitif. Elle analyse la durée du débat, l’intensité de l’opposition et le choix du juge.

## Résultats des auteurs

Les auteurs trouvent un intérêt à l’arrêt adaptatif et à une opposition modérée. Le juge peut favoriser certaines réponses lorsque les modèles diffèrent.

## Limites

Une victoire rhétorique n’est pas une preuve indépendante. Un arbitre apparenté à l’un des participants peut biaiser la sélection.

## Pour un système d'agents

Définir explicitement qui propose, qui tranche, qui exécute et qui peut vérifier une décision.

Test possible : Masquer l’identité des modèles et permuter les positions. Utiliser une correction externe de référence pour quantifier la différence entre résultat du débat et solution exacte.

## Liens

Logiciel : [[mad]]

À comparer : [[debat-et-factualite-des-modeles-de-langue]], [[autoagents]], [[metagpt]]
