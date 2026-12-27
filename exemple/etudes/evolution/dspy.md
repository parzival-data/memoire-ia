---
type: etude
resume: "Exprime les appels de modèles par des modules déclaratifs optimisables selon une mesure de tâche."
maj: 2026-12-27
sujets: [évolution]
---
# DSPy

DSPy: Compiling Declarative Language Model Calls into Self-Improving Pipelines, 2023. [arXiv 2310.03714](https://arxiv.org/abs/2310.03714)

**Question :** Jusqu’où un programme de langue peut-il être adapté à partir de sa structure, d’exemples et d’une métrique ?

## Fonctionnement

Définir les entrées et sorties attendues, composer les modules, puis compiler le programme en sélectionnant notamment des démonstrations tirées de traces réussies. La métrique oriente la sélection. Les effets dépendent de l’optimiseur utilisé.

## Protocole

Deux études de cas évaluent des programmes de raisonnement et de questions-réponses avec plusieurs modèles de base.

## Résultats des auteurs

Les auteurs décrivent des programmes compacts dont les variantes compilées peuvent concurrencer des chaînes conçues à la main dans les configurations étudiées.

## Limites

La compilation de démonstrations modifie le contexte. Un ajustement des poids requiert une procédure distincte. La métrique peut récompenser une mauvaise approximation de l’objectif.

## Pour un système d'agents

Séparer les variantes proposées du mécanisme qui les évalue et conserve la version stable.

Test possible : Geler le programme puis changer de modèle. Mesurer les scores avant et après recompilation sur données de validation séparées et comptabiliser le coût de compilation.

## Liens

Logiciel : [[dspy-logiciel]]

À comparer : [[darwin-godel-machine]], [[automated-design-of-agentic-systems]], [[gepa]]
