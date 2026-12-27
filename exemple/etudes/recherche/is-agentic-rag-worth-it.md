---
type: etude
resume: "Compare une chaîne RAG enrichie mais prédéfinie et un agent libre de choisir les opérations de recherche."
maj: 2026-12-27
sujets: [recherche]
---
# Is Agentic RAG worth it?

Is Agentic RAG worth it? An experimental comparison of RAG approaches, 2026. [arXiv 2601.07711](https://arxiv.org/abs/2601.07711)

**Question :** Dans quelles tâches le coût d’un contrôle adaptatif de la recherche apporte-t-il un bénéfice mesurable ?

## Fonctionnement

Les deux stratégies disposent d’opérations d’enrichissement de la recherche. La première fixe leur ordre. La seconde délègue au modèle la sélection, la répétition et l’arrêt. Les auteurs comparent aussi les effets de reformulation.

## Protocole

Plusieurs scénarios d’extraction et de questions-réponses sont évalués, notamment dans un domaine spécialisé avec FIQA. Qualité, coût et durée sont distingués.

## Résultats des auteurs

Des gains apparaissent dans certaines opérations, mais les performances se rejoignent dans certains cas comme FIQA. Les réglages agentiques sont globalement plus lents et coûteux dans cette étude.

## Limites

Les prix, les modèles et les opérations disponibles conditionnent le compromis. Une moyenne globale masque les requêtes qui n’exigent qu’une seule consultation.

## Pour un système d'agents

Rendre le classement des sources observable indépendamment du générateur.

Test possible : Répartir le corpus d’essai entre question directe, ambiguë et multi-saut. N’activer le contrôleur adaptatif qu’en cas d’incertitude et comparer coût par réponse correcte.

## Liens

À comparer : [[corrective-rag]], [[docling-rapport-technique]], [[replug]]
