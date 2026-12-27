---
type: etude
resume: "Préserve les contradictions entre écritures concurrentes au lieu de choisir silencieusement la dernière."
maj: 2026-12-27
sujets: [collectif]
---
# StateFuse

StateFuse: Deterministic Conflict-Preserving Memory for Multi-Agent Systems, 2026. [arXiv 2607.05844](https://arxiv.org/abs/2607.05844)

**Question :** Quel bénéfice apporte la conservation explicite d’une contradiction quand plusieurs systèmes donnent la même réponse finale ?

## Fonctionnement

Les assertions ont un identifiant et des références sémantiques. Les conflits sont représentés comme objets. Les règles propres au prédicat s’appliquent à la lecture et la résolution ne réécrit pas les données répliquées.

## Protocole

L’étude compare plusieurs stockages à politique de résolution comparable, notamment sur 282 questions conflictuelles de MemoryAgentBench. Des essais ciblent correction et abstention.

## Résultats des auteurs

Sur la tranche officielle, plusieurs références atteignent la même exactitude de 97,5 %. Le bénéfice revendiqué concerne la visibilité des conflits et la correction traçable.

## Limites

La distinction entre une mise à jour normale et une contradiction dépend du contrat du prédicat. La conservation intégrale nécessite une politique de retrait distincte.

## Pour un système d'agents

Rendre explicites l’auteur, la portée, la version et les droits de chaque contribution.

Test possible : Rejouer les mêmes mises à jour dans trois ordres. Comparer projection finale, conflits visibles et trace d’une correction donnée sans identifiant exact.

## Liens

À comparer : [[governed-shared-memory]], [[beyond-memory-majority]], [[lineage-aware-memory-governance]]
