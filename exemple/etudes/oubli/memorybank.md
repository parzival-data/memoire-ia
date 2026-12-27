---
type: etude
resume: "Modélise les souvenirs et les traits d’un interlocuteur avec renforcement au rappel et déclin temporel."
maj: 2026-12-27
sujets: [oubli]
---
# MemoryBank

MemoryBank: Enhancing Large Language Models with Long-Term Memory, 2023. [arXiv 2305.10250](https://arxiv.org/abs/2305.10250)

**Question :** Comment sélectionner les souvenirs qui méritent de rester accessibles à un interlocuteur régulier ?

## Fonctionnement

Le système archive les échanges et construit des résumés à différentes échelles ainsi qu’un portrait de l’interlocuteur. La rétention dépend du délai et de la force de la trace selon une règle inspirée de la courbe d’Ebbinghaus.

## Protocole

Les auteurs étudient SiliconFriend en conversation prolongée, dont la restitution d’événements, la compréhension du profil et les réponses empathiques.

## Résultats des auteurs

Ils rapportent des réponses personnalisées et le rappel d’éléments d’échanges passés. La contribution fournit un exemple explicite de politique de rétention.

## Limites

L’analogie avec la mémoire humaine ne valide pas les constantes de décroissance. Un fait rarement évoqué peut rester essentiel.

## Pour un système d'agents

Spécifier séparément la baisse de priorité, l’invalidation, la compression et la suppression.

Test possible : Créer deux faits aussi anciens, dont un critique et peu consulté. Comparer oubli temporel, épinglage et conservation intégrale sur rappel différé et faux souvenirs.

## Liens

Logiciel : [[memorybank-et-siliconfriend]]

À comparer : [[learning-what-to-remember]], [[memoria]], [[do-agents-need-to-sleep]]
