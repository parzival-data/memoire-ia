---
type: etude
resume: "Compresse les activations anciennes avant leur éviction du contexte détaillé."
maj: 2026-12-27
sujets: [neuronal]
---
# Compressive Transformer

Compressive Transformers for Long-Range Sequence Modelling, 2019. [arXiv 1911.05507](https://arxiv.org/abs/1911.05507)

**Question :** Quel niveau de détail peut-on conserver en comprimant les activations les plus anciennes ?

## Fonctionnement

Les représentations récentes sont gardées dans une première mémoire. Les plus anciennes sont transformées par un opérateur de compression et rejoignent une seconde mémoire. Des objectifs auxiliaires cherchent à conserver l’information utile à l’attention.

## Protocole

Les auteurs comparent des opérateurs et des objectifs sur modélisation de langue et autres séquences. Ils introduisent aussi le corpus de livres PG-19.

## Résultats des auteurs

Les expériences indiquent que les éléments compressés peuvent encore contribuer aux prédictions à grande distance.

## Limites

La compression est irréversible pour certains détails. Une bonne perplexité n’établit pas le rappel exact d’une instruction ancienne.

## Pour un système d'agents

Distinguer les activations transitoires, l’état externe adressable et les paramètres appris.

Test possible : Placer alternativement un thème récurrent et un identifiant unique dans la zone compressée. Comparer rappel précis et compréhension générale à mémoire matérielle égale.

## Liens

À comparer : [[transformer-xl]], [[memorizing-transformers]], [[neural-turing-machines]]
