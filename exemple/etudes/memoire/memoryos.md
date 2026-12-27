---
type: etude
resume: "Organise le passage des souvenirs conversationnels entre trois niveaux de stockage."
maj: 2026-12-27
sujets: [mémoire]
---
# MemoryOS

Memory OS of AI Agent, 2025. [arXiv 2506.06326](https://arxiv.org/abs/2506.06326)

**Question :** Quand une information de conversation doit-elle quitter la mémoire récente pour rejoindre le profil durable ?

## Fonctionnement

Les échanges récents sont regroupés en segments. La mémoire intermédiaire agrège des éléments liés. Une mesure d’activité oriente leur promotion vers une mémoire personnelle de long terme. La requête assemble ensuite du contexte issu de ces niveaux.

## Protocole

Évaluation sur LoCoMo avec plusieurs références et analyse par métriques de recouvrement lexical, dont F1 et BLEU-1.

## Résultats des auteurs

Avec GPT-4o-mini, les auteurs rapportent des améliorations moyennes relatives de 49,11 % en F1 et de 46,18 % en BLEU-1 sur leurs références.

## Limites

Une réponse lexicalement proche peut se tromper de personne ou de date. L’activité ne signifie pas la permanence.

## Pour un système d'agents

Séparer les observations originales, les souvenirs produits et le contexte présenté au modèle.

Test possible : Répéter plusieurs fois une préférence temporaire puis la corriger une seule fois. Inspecter chaque niveau après la promotion, la correction et le redémarrage.

## Liens

Logiciel : [[memoryos-bai-lab]]

À comparer : [[mem0]], [[memgpt]], [[a-mem]]
