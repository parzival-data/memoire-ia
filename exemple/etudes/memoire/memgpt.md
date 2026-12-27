---
type: etude
resume: "Organise le contexte limité d’un modèle comme une mémoire à plusieurs niveaux."
maj: 2026-12-27
sujets: [mémoire]
---
# MemGPT

MemGPT: Towards LLMs as Operating Systems, 2023. [arXiv 2310.08560](https://arxiv.org/abs/2310.08560)

**Question :** Quelles informations le modèle doit-il conserver dans sa fenêtre et lesquelles peut-il rappeler à la demande ?

## Fonctionnement

Le contexte actif contient instructions, mémoire éditable et file récente. Le système signale la pression de contexte. Des appels de fonctions déplacent ou recherchent des contenus dans l’historique et les archives, puis relancent éventuellement le modèle.

## Protocole

Les auteurs étudient des conversations entre sessions et l’analyse de documents dépassant la fenêtre disponible. Ils examinent aussi la recherche en plusieurs étapes.

## Résultats des auteurs

L’agent récupère des informations sorties de la fenêtre et peut modifier son profil persistant. La performance dépend de la capacité du modèle à enchaîner les bons appels.

## Limites

Le système ne garantit ni le rappel de chaque fait ni la résolution automatique des contradictions. Les API actuelles de Letta ont évolué.

## Pour un système d'agents

Séparer les observations originales, les souvenirs produits et le contexte présenté au modèle.

Test possible : Fixer une petite fenêtre, introduire une correction après éviction puis redémarrer. Inspecter la requête de rappel, le bloc modifié, les appels supplémentaires et la version citée.

## Liens

Logiciel : [[letta-code-letta-anciennement-memgpt]]

À comparer : [[memoryos]], [[evermemos]], [[mirix]]
