# Memory audit

To be done only when a human asks for it or agrees. Goal: find notes that have become false and that nothing links to the rule contradicting them. A word search misses some: a false note often says the thing in other words, in the middle of another subject.

- **Full audit**: every note. After several new decisions, or the first time.
- **Short audit**: notes changed since the last audit. It does not compare older notes with new decisions, and may miss two notes that contradict each other when only one has changed.

1. **Let the program start.** `memoire check`: reread every note it reports.
2. **List the rules.** `memoire reread 1` (short audit: `memoire reread --changed 1`) starts with the decisions and rules in force, one line each.
3. **Read everything.** Go on page by page to the last one: the full text, one line per note. Do not filter by words, and do not settle for summaries or titles.
4. **Compare.** For each note: does a rule in force forbid it, or change its figure, day, place, person or calculation? Does another note give a different value for the same thing? Short audit: for a place, number or date used elsewhere, search the older notes by words.
5. **Sort.** A written exception, a past fact or an archive is not an error. When in doubt, report without correcting.
6. **Correct.** If a decision in force settles it, correct the note: text, `summary` and title. Add the decision to its `depends_on`, then `memoire reviewed <notes>`: the program will follow that link. If two notes contradict each other with no decision, or if a decision itself is in question, invent nothing: leave it to be settled.
7. **Check.** Reopen every corrected file in full. The old value must not remain in the text, the `summary` or the title. An automatic replacement often stops at the summary.
8. **Report.** Each corrected note with its rule, what remains to be settled, and what you did not read.
9. **Record the audit.** `memoire audit --finished full` (or `--finished short`), only if everything was read: the tool will know when to suggest the next one.
