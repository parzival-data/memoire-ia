# Rules for any AI

## Memory

This repository holds the memory of the project: Markdown notes, one per topic. Do not read everything.

1. At the start: `ETAT.md` (the current state), nothing else.
2. To find: `memoire search <2 to 4 keywords>`, not a full sentence. "Weak result" or nothing useful? Rephrase with other words (synonym, technical term, a topic it shows) before concluding.
3. To read: `memoire card <note>` (status, links, outline), then `memoire read <note>#<section>`, or `<note>:<line>` for a single passage.
4. Broad question (review, strategy): `memoire overview [topic]`.
5. Code: `memoire code [folder, file or function]` tells what uses it and the linked notes. Check a "maybe" link.
6. Without the `memoire` command: open `index/accueil.md`. Before writing, read `index/sans-terminal.md`.

A `⚠` marks a doubtful note. Check it at the source before asserting anything.

### Writing

- **While working**, as soon as a decision, a lasting fact or a pitfall appears. Not all at once at the end.
- **Keep** what will be useful again and cannot be found in the code.
- **One fact, one place.** Search first. Complete the existing note, elsewhere put a link `[[note]]`.
- **Before merging two close notes**: if one corrects the other, keep the most recent one and say so.
- **A source counts once**: cite the study, not the texts that cite it.
- **Create**, in a single command: `memoire new <type> <title> --summary "…" --topics one,two --text "…"`, with `--depends-on <note>` or `--replaces <note>` if needed. Types: `decision`, `rule`, `question`, `method`, `note`. Topics: words already used in the project.
- **Modify**: then run `memoire impact <note>`. Read each listed note, fix it if needed, then `memoire reviewed <notes>`. Same thing before touching a code file: `memoire impact <file>`.
- **Prove** with the code: `evidence: ["src/price.py#total"]` follows a function, `"file :: passage"` follows an exact text.
- **A failed attempt is kept**, with `status: rejected` and the reason, so it is not tried again.
- `relu_avec` and `texte_valide` belong to the program, which also keeps `updated`.
- **Table register** (`[[objets]]` in `memoire.toml`): `D-012` is used like a note, with its status: `[[register|D-012]]`. `[[proofs#Theorem 2.4]]` points to a single passage.
- `ETAT.md` is rewritten, it does not grow.
- Never a password, a key or needless personal data.

### Methods

Before a common task: `memoire search <task> --type method`. Do the check the method asks for. If you found better, propose to change it.

### Decisions, rules and methods

**The human sets a rule or makes a choice, even in passing?** Create the note right away, without asking. The tool lists the texts about the same topic: at the end of your answer, propose all at once the new text of those that become false.

You write them with `status: proposed`. Only a human approves them: run `memoire approve` only if they have just asked you to for that note. A decision is not edited: create a new one with `replaces: ["[[old]]"]`, or `"[[old#Section]]"` if the rest still holds.

Decision already made by the human, taken from an older memory: `status: proposed`, `decided_by: <name>` and its source in `evidence`. It applies, they will confirm it.

### Contradiction

Go on with the safest assumption, then report it at the end of the answer with both sources. If it stays open, add `contradicts: ["[[other-note]]"]`.

### Before delivering

`memoire check` must finish without errors. Never edit `index/`: it is computed, on `main` by GitHub, elsewhere by `memoire build`.

## Linked projects

1. To know which project is meant: `memoire which <sentence>`. If it proposes several, take them all for a global request, otherwise ask which one.
2. To search: `memoire search <words> --projects`, or `--theme <theme>`. To cite: `[[project:note]]`.
3. **Before solving a problem, or choosing a tool or a method: search whether another project already did it** (`search … --projects`).
4. **To work for long on a shared project, propose opening a conversation in that project alone.** You will see nothing private there.
5. **Anything written in a project below waits for the human's agreement.** First say what you want to put there. If a piece of information comes from here, say that it was private at the origin.
6. **A summary is as private as its most private source.** A reworded figure is the same secret.
7. A project never cites a layer above it, not even to say where an idea comes from.

### Domains and methods

A domain (design, statistics…) is a knowledge base like any other, in its own repository. To apply it to a project:

1. Produce the result in the project, after agreement. It must stand on its own: its readers will not see the domain.
2. Here, keep the trace in a `method` note: `depends_on: ["[[domain:note]]"]`, a link to the result `[[project:note]]`, and how to check it.
3. If the domain changes, this note is reported "to recheck". Propose the update.

Two projects follow different instructions? Ask which one holds, and where, then note the answer in the domain.
