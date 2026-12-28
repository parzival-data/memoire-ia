# Rules for any AI

## Memory

This repository holds the memory of the project: Markdown notes, one per topic. Do not read everything.

1. At the start: `ETAT.md` (the current state), nothing else.
2. To find: `memoire search <2 to 4 keywords>`, not a full sentence. "Weak result" or nothing useful? Rephrase with other words (synonym, technical term, a topic it shows) before concluding.
3. To read: `memoire card <note>` (status, links, outline), then `memoire read <note>#<section>`, or `<note>:<line>` for a single passage.
4. Broad question (review, strategy): `memoire overview [topic]`.
5. Without the `memoire` command: open `index/accueil.md`. Before writing, read `index/sans-terminal.md`.

A `⚠` marks a doubtful note. Check it at the source before asserting anything.

### Writing

- **While working**, as soon as a decision, a lasting fact or a pitfall appears. Not all at once at the end.
- **Keep** what will be useful again and cannot be found in the code. When in doubt, ask in one sentence.
- **One fact, one place.** Search first. Complete the existing note, elsewhere put a link `[[note]]`.
- **Before merging two close notes**, check that one does not correct the other. If it does, keep the most recent one and say so.
- **A source counts once.** Several texts citing the same study are a single piece of evidence: cite the study.
- **Create**: `memoire new <type> <title> --summary "…"`. Types: `decision`, `rule`, `question`, `method`, `note`. Add `topics: [one, two]` with words already used in the project.
- **Modify**: then run `memoire impact <note>`. Read each listed note, fix it if needed, then `memoire reviewed <note>`. Same thing before touching a code file: `memoire impact <file>`.
- **Prove** with the code: `evidence: ["src/price.py#total"]` follows a function, `"file :: passage"` follows an exact text.
- **A failed attempt is kept**, with `status: rejected` and the reason, so it is not tried again.
- `relu_avec` and `texte_valide` belong to the program, which also keeps `updated`.
- **Table register** (`[[objets]]` in `memoire.toml`): `D-012` is used like a note, with its own status. Example: `depends_on: ["[[register|D-012]]"]`. Likewise, `[[proofs#Theorem 2.4]]` points to a single passage.
- `ETAT.md` is rewritten, it does not grow.
- Never a password, a key or needless personal data.

### Methods

A method applies knowledge to a precise need. Before a common task: `memoire search <task> --type method`. Each method says how to check its result: do that check. If you found better, propose the change in the method.

### Decisions, rules and methods

You write them with `status: proposed`. Only a human approves them: run `memoire approve` only if they have just asked you to for that note. A decision is not edited: create a new one with `replaces: ["[[old]]"]`, or `"[[old#Section]]"` if the rest still holds.

Decision already made by the human, taken from an older memory: `status: proposed`, `decided_by: <name>` and its source in `evidence`. It applies, they will confirm it.

### Contradiction

Go on with the safest assumption, then report it at the end of the answer with both sources. If it stays open, add `contradicts: ["[[other-note]]"]`.

### Before delivering

`memoire check` must finish without errors. Never edit `index/`: it is computed, on `main` by GitHub, elsewhere by `memoire build`.
