---
type: decision
statut: valide
resume: Trois barrières empêchent une information privée de descendre ; la relecture finale reste humaine.
maj: 2026-12-27
depend_de: ["[[governed-shared-memory]]", "[[lineage-aware-memory-governance]]"]
valide_par: Timo
---
# Confidentialité

1. Le travail sur un projet partagé s'ouvre dans ce projet seul : l'IA n'a rien lu de privé.
2. Depuis une couche privée, tout écrit plus bas attend un accord, et ce qui est privé à l'origine est annoncé comme tel. L'outil le rappelle en fin de réponse.
3. Un résumé est aussi privé que sa source la plus privée. Un lien vers une couche située au-dessus est une erreur.

Écarté : chercher automatiquement des termes privés avant l'envoi. Une information reformulée passerait quand même.
