<!-- Page computed by memoire: do not edit by hand. -->
# Writing without the program

1. First look for the note that already exists: [home](accueil.md), [glossary](lexique.md). A `⚠` marks a doubtful note.
2. Read the file again just before changing it: another AI may have touched it. Change only your passage.
3. Set `updated` to today's date. Never mark a note as approved, and do not touch `relu_avec`, `texte_valide` or `index/`.
4. Open the notes that cite the one you changed, and fix them or tell the human they need a review.
5. Tell the human that the checks did not run: “memoire check” will do it.

A new note is called `<folder>/<short-name>.md` and starts like this:

```
---
type: note
summary: "One sentence."
updated: YYYY-MM-DD
topics: [one, two]
---
# Title
```

Types of this project:

- `decision` in `decisions/`, with `status: proposed`: a human approves
- `question` in `questions/`
- `note` in `notes/`
- `rule` in `rules/`, with `status: proposed`: a human approves
- `method` in `methods/`, with `status: proposed`: a human approves
