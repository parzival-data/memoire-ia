---
type: etude
resume: "Découple la rédaction d’une réponse et le contrôle indépendant de ses affirmations."
maj: 2026-12-27
sujets: [réflexion]
---
# Chain-of-Verification

Chain-of-Verification Reduces Hallucination in Large Language Models, 2023. [arXiv 2309.11495](https://arxiv.org/abs/2309.11495)

**Question :** Les questions de contrôle restent-elles plus fiables lorsque le vérificateur n’a pas accès au brouillon ?

## Fonctionnement

Produire une réponse, en extraire des questions vérifiables puis y répondre indépendamment. Utiliser ces réponses pour établir une version finale et corriger les incohérences détectées.

## Protocole

Les expériences incluent listes issues de Wikidata, MultiSpanQA sans consultation des documents et génération longue. Des variantes font varier l’indépendance des vérifications.

## Résultats des auteurs

Les auteurs observent une diminution des hallucinations dans plusieurs tâches comparativement au premier jet.

## Limites

Le vérificateur peut partager le même déficit de connaissances. L’indépendance des contextes ne crée pas une preuve externe.

## Pour un système d'agents

Conserver la tentative originale et une preuve indépendante de l’utilité de la critique.

Test possible : Répéter la vérification avec accès ou non au brouillon et à une source de référence. Mesurer les fausses corrections en plus des erreurs supprimées.

## Liens

À comparer : [[self-refine]], [[critic]], [[reasoningbank]]
