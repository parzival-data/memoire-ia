---
type: etude
resume: "Modélise une application complexe comme une conversation programmable entre agents."
maj: 2026-12-27
sujets: [équipe]
---
# AutoGen

AutoGen: Enabling Next-Gen LLM Applications via Multi-Agent Conversation, 2023. [arXiv 2308.08155](https://arxiv.org/abs/2308.08155)

**Question :** Comment représenter dans le même protocole conversation, exécution de code et intervention d’un humain ?

## Fonctionnement

Configurer des agents capables de produire et traiter des messages. Associer à chacun modèle, fonctions, exécution de code ou intervention humaine. Le programme détermine les interlocuteurs et les conditions de terminaison.

## Protocole

Les auteurs illustrent l’approche sur mathématiques, code, questions-réponses et décisions interactives, avec plusieurs formes de conversation.

## Résultats des auteurs

Les exemples montrent que le même cadre peut orchestrer des circuits très différents en modifiant les rôles et les règles d’échange.

## Limites

Les démonstrations du papier précèdent l’archivage du dépôt Microsoft. Les coûts et la terminaison dépendent du protocole concret.

## Pour un système d'agents

Définir explicitement qui propose, qui tranche, qui exécute et qui peut vérifier une décision.

Test possible : Rejouer les messages d’une même tâche avec un exécuteur qui échoue deux fois. Vérifier reprise, compteur de tours et passage à l’humain sans double exécution.

## Liens

Logiciel : [[autogen-microsoft]]

À comparer : [[debat-et-factualite-des-modeles-de-langue]], [[multi-agent-debate-mad]], [[autoagents]]
