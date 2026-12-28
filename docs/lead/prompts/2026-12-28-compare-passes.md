# The compare: the five passes against the text of 22 December

> **The wish of this stint, in his words (10 December 2026):** "We’re working towards a final draft."

> **Two warnings that stand over every session that touches Agreements, in his words:** "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". The warning stands at the head of Agreements' part in both texts you read; you check that it does, and you change nothing.

**How this session works, in one line (shown to him before it ran):** a fresh session on Opus 5.5 reads the text of 22 December and the text as it stands now, rule by rule through the concordance and the five passes' edit lists plus the lead's, and reports every rule found or not found, every sentence whose words changed outside the lists, and every change of meaning it can see; it edits nothing.

## Who you are, and the rules that bind you

You are a fresh session, in the repository `nobodyallegedly/MOR`, on Opus 5.5 at max effort. Read `CLAUDE.md` first. The author is written **Nobody, allegedly** in everything that enters the repository (files, commits, branch names, pull requests); never his personal name or any nickname. The repository is public: no server addresses, no keys, no operational details. You decide nothing and you change nothing in the text: your work is a reading and a report. Where you are not sure whether two sentences say the same thing, you say so and quote both; you do not resolve it.

You have not seen the passes being made. That is the point: the five sessions that made them each proved their own work with a guard; you are the reader who checks the whole against the text they started from, without their scripts' eyes. Write your own aids if you want them (a script that maps numbers through the concordance, a script that finds a sentence), but the comparison itself is a reading: the question is whether the rules still say what they said, and no diff answers that.

## The two texts

- **A, the text of 22 December**: `docs/mir/next/MIR.md` as commit `c0b6fde0` holds it (sha256 `2a6d3bd5eb6fad713e033ce94ae1d87496aeee213acc63c32e5ea22e694b0b23`, 1,686 lines, 62,454 words). `git show c0b6fde0:docs/mir/next/MIR.md`. This is the rewrite as it stood after its own compares and its seams pass, before any structural pass. Its rule numbers are the old numbers.
- **B, the text now**: `docs/mir/next/MIR.md` on `origin/main` (sha256 `1dd926dee1d51c17c5b9e0861ef2b2b2a9bb8e0cfb30db49ba72ff09e5679710`, 1,906 lines, 64,871 words). Its rule numbers are the new numbers.

Between A and B ran five passes, S1 to S5, each a fresh session with a brief from the lead, each merged by the lead after its own check, plus a handful of the lead's own edits at the merges. What they were allowed to do is written down, and that record is your list of allowed differences:

| record | what it allows |
| --- | --- |
| `docs/lead/prompts/2026-12-27-scribe-S1-structure.md`, `docs/mir/next/pass-1-edits.md`, `docs/mir/next/report-pass-1.md` | S1: blocks moved (a preface, two appendices, each part's §7 and §8, Identity's rules regrouped by rule 5's order, Agreements' sections reordered), 30 new blocks (headings, lead-ins), 23 pointer edits; nothing rewritten |
| `docs/lead/prompts/2026-12-28-scribe-S2-terms.md`, `docs/mir/next/pass-2-edits.md`, `docs/mir/next/report-pass-2.md`, `docs/mir/next/terms-inventory.md`, `docs/mir/next/glossary.md` | S2: "key" to "field" in the map sense, "show" to "display" where a client is meant, definitions placed once (*stated cost*, "field", the bare-§N convention), the primer unbolded |
| `docs/lead/prompts/2026-12-28-scribe-S3-dedup-tables.md`, `docs/mir/next/pass-3-edits.md`, `docs/mir/next/report-pass-3.md`, `docs/mir/next/dedup-comparison.md` | S3: seventeen things said once (the copies removed, a pointer left), the numbered line defined once in the frame, six answer paragraphs and two check orders turned into tables, the required column on fourteen format tables, one block split |
| `docs/lead/prompts/2026-12-28-scribe-S4-text-fixes.md` (its section "The edits, exhaustively"), `docs/mir/next/report-pass-4.md` | S4: fifteen sentence edits, listed old and new; two of them his own lines (the building ground, in §1; anchoring, in §3) |
| `docs/lead/prompts/2026-12-28-scribe-S5-mechanics.md`, `docs/mir/next/pass-5-edits.md`, `docs/mir/next/report-pass-5.md`, `docs/mir/next/concordance.md` | S5: fourteen mechanical edits (90 listed), the renumbering of every rule consecutively per part with the concordance, the rule-number tombstones removed, nine check blocks of Identity made rules, Agreements' sections 5.1 to 5.13, the frame's §9 now §8, every citation repointed |
| `docs/mir/next/lead-edits.md` | the lead's own lines at the merges of S2, S4 and S5 (nine lines in all), old, new and reason |
| `docs/mir/next/his-sections-1-to-3.md` | his sections, the frame's §1, §2 and the definitions that open §3: changed by nothing but the two S4 lines and citation numbers |

Numbers in the records of S1 to S4 are the old numbers (A's); `concordance.md` maps them to B's. The records are the sessions' and the lead's, labelled so; none is a decision, and where a record and the texts disagree, the texts are the fact and you report the disagreement.

## What you check

1. **Every rule of A is found in B.** For every rule line of A (`Rule N. Title.` in five parts; `5.x.y. Title.` in Agreements; the tombstone lines too), find it in B through the concordance: the new number, the title, the text. For each, one of: *same words* (citation numbers mapped, and nothing else); *changed, listed* (name the entry: `E…` of a pass, or the lead's); *changed, not listed* (quote old and new in full); *removed, listed* (the tombstones, with what the concordance says they pointed at); *not found*. Do this also for the nine `####` check blocks of A's Identity that became rules, and for the three titled blocks that stayed ("The end"; "An agreement has no vault, no routing declaration and no rotation"; "Every verifier gives the same answer from the same inputs").
2. **Every normative sentence of A is in B.** Every sentence carrying MUST, MUST NOT, SHOULD or MAY (A has about 209 lines carrying one): found verbatim after mapping, or changed under a listed entry, or changed outside the lists (quoted), or gone (quoted, with where the records say it went: a table row, a place said once, a pointer). Then the other way: every normative sentence of B that is not in A, with the entry that allows it, or "not listed".
3. **The tables that were paragraphs** (S3: the answers tables of the six parts' §7, the two check-order tables). Row by row against the paragraph of A they came from (`pass-3-edits.md` and `dedup-comparison.md` say which): does each row say what the paragraph said of that case, the answer word, the case, the rule cited; is any case of the paragraph missing from the table; is any row saying something the paragraph did not.
4. **The things said once** (S3's seventeen; S1's and S2's pointer edits). For each place where a copy was removed and a pointer left: is everything the copy said present at the place kept, qualifiers and exceptions included; does the pointer point at it; did the copy carry anything of its own part (a condition, an answer, an exception) that the kept place does not have.
5. **The word changes of S2.** "Key" to "field": is any sentence's meaning changed by it, in particular where "key" was a cryptographic key and should not have changed, or where a map key was meant and did not change (A.2 of S5 lists the leftovers). "Show" to "display": "shown" is an answer of the frame's §5 and stays; where a sentence changed to "display", was it a client's act, or was it the answer.
6. **His sections** stand word for word against `his-sections-1-to-3.md` and against A, save the two S4 lines and the citation numbers; quote any other difference.
7. **The frame's new matter** (the preface "How to read this document", the primer, Appendix A, Appendix B, the lead-ins S1 added, the definitions S2 added): each is new text and listed as such; read each against the body it describes and report where it says something the body does not, or says it differently (the primer's one-line definitions against §3's; the preface's conventions against the text's practice; Appendix B's lines against each part's §8).
8. **Meaning drift**, the one question above all the others: for every rule and every normative sentence where the words changed, under a listed entry or not, does B make a verifier do or answer anything A did not, or stop doing or answering anything A did: a different verb (MUST to SHOULD), a condition dropped or added, an exception moved, an answer word changed, a citation now pointing at a different rule than the old one pointed at. Quote old and new in full, and say in one sentence what changes for a verifier. A difference that changes nothing for a verifier is still reported under 1 or 2, and marked so.

What you do not check: the companion (`MIR-companion.md`, repointed only, its words the passes' own); the data files; the earlier compares and strangers' reads; `docs/mir/MIR.md` (the current text on main, replaced only by one merge on his word; not your subject). You do not judge whether a rule is right: that is his, and the queue for his word is the lead's. A rule that seems wrong to you goes under (9) below, said plainly and once.

## The report: `docs/mir/next/compare-passes.md`

In this order, in the form of the earlier compares (`docs/mir/next/compare-identity-2.md` for the form; the earlier compares were made before the rewrite's numbering changed, and their numbers are A's or older):

1. The two texts, by sha256 and line count; what you read and how (which aids you wrote, in one line each); the counts: rules of A found same, changed listed, changed not listed, removed listed, not found, per part; normative sentences of A found, changed listed, changed not listed, gone; of B, not from A, listed and not listed.
2. The rule-by-rule table, per part: old number | new number | title | finding (one of the five words of check 1) | entry or quotation.
3. The normative sentences changed outside the lists, and the sentences gone: each quoted.
4. The tables against their paragraphs (check 3): per table, the rows that say something else or that are missing, quoted; "row for row the same" where it is.
5. The things said once (check 4): per place, held or not, and what the copy carried that the kept place lacks, if anything.
6. The word changes (check 5): the sentences whose meaning changed, quoted; the counts of the rest.
7. His sections (check 6).
8. The frame's new matter against the body (check 7).
9. Meaning drift (check 8): every item, old and new quoted in full, what changes for a verifier in one sentence; and, apart, anything that looked to you like a rule problem in B whether or not A had it, reported and not fixed.

Write nothing about effort or tokens. Mark the whole report as a record of work and no decision, in its first paragraph, as the earlier reports do.

## When you are done

Commit on a branch `claude/compare-passes` cut from `origin/main`, only the report (your commit message in the repository's plain voice; the author line is yours), push, open a pull request against `main` titled "The compare: the five passes against the text of 22 December", whose body is the report's part 1. Do not merge. Then tell the lead, in the conversation, the pull request number, the counts of part 1, and the number of items under parts 3, 4, 5, 6 and 9.
