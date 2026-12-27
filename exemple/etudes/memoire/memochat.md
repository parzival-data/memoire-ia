---
type: etude
resume: "Entraîne un modèle à produire et consulter des notes structurées pour les dialogues de longue durée."
maj: 2026-12-27
sujets: [mémoire]
---
# MemoChat

MemoChat: Tuning LLMs to Use Memos for Consistent Long-Range Open-Domain Conversation, 2023. [arXiv 2308.08239](https://arxiv.org/abs/2308.08239)

**Question :** Peut-on apprendre à un modèle à produire des mémos suffisamment précis pour réutiliser un dialogue ancien ?

## Fonctionnement

Construire des données d’instruction à partir de dialogues publics. Apprendre à résumer les thèmes, retrouver les mémos utiles et produire une réponse conditionnée par ces informations. Les notes deviennent un support externe manipulable.

## Protocole

Des expériences sur des dialogues prolongés et des comparaisons entre assistants étudient la cohérence après réutilisation de connaissances anciennes.

## Résultats des auteurs

Les auteurs rapportent un bénéfice du traitement structuré des mémos par rapport aux références retenues.

## Limites

La qualité dépend à la fois de l’entraînement à la production de notes et de leur contenu. Une erreur de classement thématique devient un oubli apparent.

## Pour un système d'agents

Séparer les observations originales, les souvenirs produits et le contexte présenté au modèle.

Test possible : Rejouer les dialogues avec notes annotées manuellement puis générées. Comparer erreurs d’écriture, erreurs de recherche et contradictions après correction.

## Liens

À comparer : [[resume-recursif-des-dialogues]], [[theanine-et-teafarm]], [[a-mem]]
