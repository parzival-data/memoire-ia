# Changelog

What changes for users, newest first. Update with [this procedure](docs/guide.md#passer-un-projet-à-une-version-plus-récente) (in French). Versions 0.7.0 and 0.9.0 were never published on their own: they are part of 0.8.0 and 0.10.0.

## 1.0.0 · 2026-12-28

### Added
- Our tests and comparisons are public, with their faults, limits and raw answers: [`mesures/`](mesures/README.md).
- A project can span several repositories.
- `Affects [[rule]]: what changes` now counts in any note or register entry, not only in reports. Reading one line of an entry also shows the links written elsewhere in that entry. The guide has a request to link an existing memory in one pass.
- `memoire examiner` recognises folders of reports or meeting notes kept elsewhere than in `journal/`, and gives the line to put in `memoire.toml`.
- An unknown setting in `memoire.toml` is reported instead of being ignored.
- `jamais_relu` lists the sources a note cites that nobody has compared with it yet.
- A report in the journal can say which rules it affects, with a plain line: `Affects [[rule]]: what changes`, or `No rule found`. The AI that writes the report is shown the rules in force and asked once. The line then appears under the rule in `memoire chercher`, `lire` and `fiche`, and `memoire verifier` asks for the rule to be read again. `memoire a-revoir journal` goes through older reports, ten at a time.
- The rules for AIs are simpler after a decision: write the note, do one broad `grep` search with ten to twenty related words, settle each note found, then name the notes fixed and those in doubt. No command of the tool is needed any more. In our last trial, an AI missed no more notes this way than with plain `grep`, and the progress came from the instruction, not from the tool. A note written by hand gets its date from `memoire fin`.
- `memoire audit` gives an AI a method to read every note again, and `memoire relire` gives it the text page by page, or only what changed since the last audit. `memoire verifier` suggests an audit when enough has changed; the tool never starts one. The thresholds are under `[audit]`, and 0 turns the suggestion off.
- `memoire verifier` says what it cannot see: two notes that contradict each other without a link.
- Search shows up to two lines of code or settings that give a value on the topic, since a note may hold an old one. Keys and passwords are never shown.
- An optional usage log, off by default: searches without result, text read, corrections. It stays on your machine, out of Git, and nothing is sent. `memoire usage` sums it up.
- `memoire vue` says how many notes wait for a human's approval.
- `memoire verifier` reports rules in `AGENTS.md` that were adapted to the project and may date from an older version.
- `memoire verifier` reports a linked project that does not say who can read it, when the layer does.
- The guide says what will not change in 1.x: reserved names, exit codes and `--json` answers.

### Changed
- Search always says how many more recent journal reports it does not show.
- The code map, the overview and short answers are marked on trial: they may change in a 1.x version.
- The rules an AI reads in every conversation are shorter.
- Outside `main`, `index/` is left to GitHub.
- Files keep the line endings of Windows.

### Fixed
- `memoire verifier` shows first what is broken and what appeared since the last commit, so that older warnings no longer hide it.
- Fewer pointless warnings: an identifier defined in a heading or in bold counts as defined, a table without any status takes one line instead of one per row, and so do notes that are too long.
- A short audit also reads the notes that Git saw change, even when nobody updated their date.
- A new page explains how a project can keep its own memory format and stay linked (`docs/memoire-sur-mesure.md`, in French).
- A linked project without any Markdown note is reported, instead of looking free of errors.
- A theme such as `../../x` can no longer make the tool write a page outside `index/`.
- On Windows, two programs changing the same note at the same moment no longer lose one of the changes. The lock never held there, in any version up to 0.13.0.
- A note that is not in UTF-8 is reported and never rewritten: its accents would have been lost.
- A header field written twice is reported, and is no longer half changed by an approval.
- `memoire fin` no longer adds a date to files that are not notes, such as `CHANGELOG.md` or a web page.
- A deleted empty file is no longer taken for a rename.
- A decision replaced by a dictated one no longer blocks when the code follows the new one, `index/` says it is replaced, and `memoire verifier` says when the code still applies it.
- An AI is told to fix plain notes right away when a rule changes, and to wait only for decisions and rules.
- `memoire fin` no longer waits forever when launched by hand.
- `memoire fin` is faster on a large project, also the first time.
- “One note has all the requested words” no longer counts a word of the same family.
- Examples in a template to fill in are no longer reported as errors.
- A file created then moved in the same session is followed.
- A note whose header is not closed is reported, and `memoire revu` no longer adds a second header.
- A table without a title is shown.
- The status of decision records written without the tool is read, also at the end of a numbered record.

## 0.13.0 · 2026-12-28

### Added
- A decision dictated by a person applies at once, with `decide_par`.
- `memoire verifier` says how many notes are tracked, and a renamed note is suggested.
- `memoire mettre-a-jour` shows which rules you had changed.

### Changed
- Conclusions touched by a change are listed for review.
- An older program refuses evidence such as `"dit par Ana le 2026-03-12"`: update every machine.

## 0.12.0 · 2026-12-28

### Changed
- One ranking for all connected projects, with wider passages.
- Words missing from the results are announced, and vanished headings are reported.

## 0.11.0 · 2026-12-28

### Added
- Search with one word or another (`TVA ou taxes`), and by word family.
- README and example projects in English.

### Fixed
- "Nothing to report" is no longer shown wrongly: cut numbers, missing evidence, unreadable projects, drafts ignored by Git.

## 0.10.0 · 2026-12-28

### Added
- `memoire vue`: overview of a project or a subject.
- `memoire code`: what uses a file or function, and the notes behind it.
- `memoire mettre-a-jour`: update a project in one command.
- Projects in English, with `memoire install`.
- Alerts when evidence in another project changes.
- After a new rule, the tool suggests the documents to correct.

## 0.8.0 · 2026-12-28

### Added
- Files renamed in Git are followed in the notes.
- Shorter answers, as a project setting.
- Decision records already written in a project are read as they are.

## 0.6.0 · 2026-12-28

### Added
- Read an existing project without writing anything in it.

### Changed
- The tool moves to AGPL 3. The files it places in a project are CC0.

## 0.5.3 · 2026-12-28

Released under Apache 2.0, and remains so.

### Fixed
- A note without a date is no longer refused when it changes.
- A write that Windows refuses for an instant is tried again.

## 0.5.0 to 0.5.2 · 2026-12-27 and 28

First public versions.
