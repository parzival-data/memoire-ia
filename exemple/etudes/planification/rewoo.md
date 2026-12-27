---
type: etude
resume: "Dissocie préparation du plan, collecte de preuves par outils et synthèse finale."
maj: 2026-12-27
sujets: [planification]
---
# ReWOO

ReWOO: Decoupling Reasoning from Observations for Efficient Augmented Language Models, 2023. [arXiv 2305.18323](https://arxiv.org/abs/2305.18323)

**Question :** Jusqu’où peut-on préparer les appels d’outils avant même de recevoir leurs résultats ?

## Fonctionnement

Le planificateur décrit les opérations et nomme leurs sorties. Un exécutant résout les dépendances et rassemble les éléments de réponse. Un module final combine plan et observations pour produire la conclusion.

## Protocole

L’étude compare consommation de jetons et réussite sur des questions exigeant des outils et examine le transfert de la planification à un modèle plus petit.

## Résultats des auteurs

Les auteurs rapportent une économie de contexte et illustrent le transfert de la composante de raisonnement vers un modèle LLaMA de sept milliards de paramètres.

## Limites

Un plan produit avant les observations peut devenir inadapté après une découverte imprévue. La récupération en cas d’erreur doit être mesurée séparément.

## Pour un système d'agents

Séparer état observé, plan proposé et action validée. Conserver une trace des révisions du plan.

Test possible : Comparer plan fixe et boucle réactive avec un outil dont la première sortie annule une hypothèse. Mesurer appels évités, travaux inutiles et coût d’une replanification partielle.

## Liens

À comparer : [[react]], [[language-agent-tree-search]], [[toolformer]]
