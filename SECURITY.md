# Security · Sécurité

## English

**Do not open a public issue for a security problem.** [Report it privately on GitHub](https://github.com/parzival-data/memoire-ia/security/advisories/new). Only the maintainer sees it. Say which version you use, how to reproduce the problem and what it allows. One person maintains this project: expect a best effort, not a deadline.

Only the latest version receives fixes.

**What counts**

- a command that writes, or shows content, outside the project and the projects connected to it;
- a note that makes the program run something;
- an installer that accepts a program whose checksum does not match;
- private content from one project copied into another by the tool.

**What to know before you use it**

- An AI reads the notes. A note written by someone else can contain instructions meant for your AI: connect only repositories you trust, and review changes to them.
- `memoire installer` places a check that runs `memoire fin` after each AI answer. Read `.claude/` and `.codex/` before accepting them in a project you did not create.
- The program itself does not go online. It calls `git` on your machine. Only the installers download anything.
- The tool recognizes a few known forms of access keys. It is not a secret scanner.

## Français

**N'ouvre pas de ticket public pour un problème de sécurité.** [Signale-le en privé sur GitHub](https://github.com/parzival-data/memoire-ia/security/advisories/new). Seul le responsable du projet le voit. Donne ta version, la façon de reproduire et ce que le problème permet. Une seule personne tient ce projet : elle fait au mieux, sans délai garanti.

Seule la dernière version reçoit des corrections.

**Ce qui compte**

- une commande qui écrit, ou montre un contenu, hors du projet et des projets reliés ;
- une note qui fait exécuter quelque chose au programme ;
- un installeur qui accepte un programme dont la somme de contrôle ne correspond pas ;
- un contenu privé d'un projet que l'outil recopie dans un autre.

**À savoir avant de s'en servir**

- Une IA lit les notes. Une note écrite par quelqu'un d'autre peut contenir des consignes destinées à ton IA : ne relie que des dépôts de confiance, et relis ce qui y change.
- `memoire installer` pose un contrôle qui lance `memoire fin` après chaque réponse de l'IA. Lis `.claude/` et `.codex/` avant de les accepter dans un projet que tu n'as pas créé.
- Le programme ne va pas sur internet. Il appelle `git` sur ta machine. Seuls les installeurs téléchargent.
- L'outil reconnaît quelques formes connues de clés d'accès. Ce n'est pas un détecteur de secrets.
