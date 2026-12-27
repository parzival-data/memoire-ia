---
type: decision
statut: valide
resume: Chaque projet garde sa mémoire ; l'arbre mère est un catalogue privé qui pointe vers elles sans rien recopier.
maj: 2026-12-27
depend_de: ["[[gbrain]]", "[[storybloq-federation]]"]
valide_par: Timo
---
# Blocs autonomes et catalogue

Des couches privées peuvent s'empiler entre un projet partagé et l'arbre mère. La frontière d'un dépôt suit les personnes qui y ont accès, pas le sujet. Un projet partagé ne cite jamais les autres. Une brique s'insère entre deux autres sans toucher aux notes : un lien `projet:note` suit le nom du projet, pas son emplacement.

Écarté : un cerveau unique. Il mélangerait les accès et obligerait chaque IA à trier des sujets sans rapport.
