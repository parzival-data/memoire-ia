---
type: etude
resume: "Fait évoluer l’architecture de la mémoire en plus du contenu retenu."
maj: 2026-12-27
sujets: [évolution]
---
# MemEvolve

MemEvolve: Meta-Evolution of Agent Memory Systems, 2025. [arXiv 2512.18746](https://arxiv.org/abs/2512.18746)

**Question :** Peut-on apprendre une meilleure manière d’organiser les souvenirs en faisant varier le logiciel de mémoire lui-même ?

## Fonctionnement

EvolveLab décompose des systèmes existants en quatre fonctions, encoder, stocker, retrouver et gérer. Une boucle de recherche évalue des modifications de ces fonctions et réutilise les variantes prometteuses.

## Protocole

Douze systèmes servent à construire l’espace modulaire. Les auteurs comparent les architectures sélectionnées puis les transfèrent entre tâches et entre modèles de langue.

## Résultats des auteurs

Des variantes découvertes se transfèrent dans les expériences rapportées. L’objet de l’optimisation est le fonctionnement de la mémoire elle-même.

## Limites

Chercher et retenir la meilleure configuration sur des évaluations proches peut surestimer sa généralité. Les migrations peuvent détériorer les souvenirs déjà écrits.

## Pour un système d'agents

Séparer les variantes proposées du mécanisme qui les évalue et conserve la version stable.

Test possible : Réserver un corpus inaccessible à l’optimiseur. Migrer une mémoire existante puis comparer coût de migration, rappel des anciennes traces et gain sur un modèle inédit.

## Liens

À comparer : [[darwin-godel-machine]], [[aflow]], [[alphaevolve]]
