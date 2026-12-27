# Scribe, pass S1: the structure of the rewritten MIR

> **The wish of this stint, in his words (10 December 2026):** "We’re working towards a final draft."

> **Two warnings that stand over every pass that touches Agreements, in his words:** "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". The warning stands at the head of Agreements' part, in the MIR's own voice; this pass does not move it, shorten it or copy it anywhere.

**How this pass works, in one line (shown to him before it ran):** S1 moves blocks and adds a preface and two appendices; it rewrites no rule and no sentence of his; what it would change in his own sections comes back to him as a list, not as an edit.

## Who you are, and the rules that bind you

You are the scribe, a fresh session, in the repository `nobodyallegedly/MOR`. Read `CLAUDE.md` first. The author is written **Nobody, allegedly** in everything that enters the repository (files, commits, branch names, pull requests); never his personal name or any nickname. The repository is public: no server addresses, no keys, no operational details. You decide nothing about the protocol: where a rule is silent or unclear, you stop, write it in your report, and leave the text as it was.

Effort: this session runs at max. Use it on checking your own moves, not on prose.

## What you work on

- The text: `docs/mir/next/MIR.md` as it stands on `origin/main` (sha256 of the file `2a6d3bd5eb6fad713e033ce94ae1d87496aeee213acc63c32e5ea22e694b0b23`, 1,686 lines). This is the rewritten MIR. You edit this file in place, on a branch `claude/structure-pass-1` cut from `origin/main`.
- You do not touch `docs/mir/MIR.md` (the current text, replaced only by one merge on his word), the companion `docs/mir/next/MIR-companion.md` (its pointers are repointed in pass S5), the data files, the compares, the strangers' reads or the earlier check scripts in `docs/mir/next/` (they belong to earlier stints and are not run for this pass).
- His own words: the frame's §1, §2 and the definitions that open §3 are his, kept word for word by the rewrite (`docs/mir/next/his-sections-1-to-3.md` is the reference). You move nothing out of them and change nothing in them, with one exception he approved on 26 December: in §2, the sentence "Each stop lives where its act lives: what ends an act of a layer is that layer's part." becomes "What ends an act of a layer, where anything does, is that layer's part: no layer above ends an act below it." Everything else you would change in his sections goes into your report as a proposal, with the sentence as it stands and the sentence you propose.
- The ledger `docs/decisions.md` is the record of what he decided; you need none of it for this pass, because this pass decides nothing. If you find yourself wanting to consult it to settle a wording, that is a sign the change is not yours to make: report it.

## The one rule of this pass: moves, not rewrites

Every paragraph, table, bullet and code block of the text is a **block**. This pass may move a block, give a block a heading, and split a heading-less run of blocks under headings. It may not rewrite a block, merge two blocks, split one block into two, or drop one. The exceptions, all of them, are listed under "New prose" and "Allowed edits" below; every other block of the text as it stands must appear in the result verbatim, exactly once.

Rule numbers do not change in this pass, even where the order of rules changes: renumbering is pass S5's, done once, with a concordance. Where this pass leaves numbers out of order, that is expected, and you list it.

## The structure to produce

### The frame

1. **A preface, unnumbered, before §1: "How to read this document."** New prose, half a page at most, no rule in it. It says: who reads this document (someone implementing a verifier or a client; someone designing a cMIP, a Module or a market above the core; someone reviewing the core), and the reading order for each (the frame, then the parts for the layers they implement; Identity, Text and Envelopes for every client); that the answers a verifier gives are a closed list (§5) and that those words are reserved; the three markings and what each means (*Client conformance*, *Stated cost*, *Included commentary*; take their meaning from the text, which defines them, and point to where); the conventions a reader needs before §3 (bold defines a term once; "key N" in a format table is the number of a map entry; positions the bytes count from 0 are shown counted from 1; rule numbers are stable and a retired number is never given again); and a primer of the words a reader meets before their definition, one line each, each ending with where the word is defined: act, verifier, layer, part, specification, fingerprint, cMIP, Module, socket, task, Text act, chain act, everyday act, sequence, chain, knot, anchoring, home, relay, keeper. Take each line's words from the definition it points to; invent nothing. Where the existing bullets under "Encoding and conventions" state a reading convention (the bold convention is one), move the bullet to the preface rather than writing it twice.
2. **§1 and §2**: his, untouched (the one approved sentence apart).
3. **§3 The act**: his definitions first, as they stand; then the subsections in this order: Encoding (the remaining bullets of "Encoding and conventions"); The shape of an act; Sequences; Chains; Order; Public and private. "Written for people" leaves §3 for Appendix A.
4. **§4 The common fields; §5 The answers; §6 Sockets**: as they stand.
5. **§7 "Relays, and the header's one rule."** Keep in §7, in this order: the bullet that defines **Header**; the bullet "The Text act comes first"; the *Client conformance* bullet (a client writes every line from the fields and checks the two headers against each other); the included commentary "No verifier reads the header"; then the block "The three verbs" and every relay bullet after it, as they stand. Move to Appendix B, verbatim and in their present order: the bullets **Template**, statement and pointer, **The common lines**, **No line**, **The least form** and **Matching**. If a bullet you must move and a bullet you must keep are one block in the text, do not split it: keep the whole block in §7 and say so in the report.
6. **§9 Open technical parameters**: as it stands, number kept. There is no §8 by a decision of 14 December (it was the warning, which stands at Agreements' head); add nothing, and list it for pass S5.
7. **Appendix A. Written for people**, the blocks moved from §3, verbatim. **Appendix B. The header**, the blocks moved from §7, verbatim. Both carry, above their first block, one line in italics: "*Client conformance. No verifier reads this appendix.*" (new prose, allowed, and true of both by the text they hold).

### Each layer's part (Identity, Text, Envelopes, Money, Agreements, Development)

One skeleton, the same headings in the same order:

1. **§1 Purpose**: as it stands, with its list of what the part reads from other layers.
2. **§2 Definitions**: as it stands.
3. **§3 The data each act carries**: as it stands, except that everything about header lines leaves it for §8: the subsection "Header lines of <part>" where there is one (Envelopes, Money, Agreements, Development), and every bullet of the part's conventions that is about the header ("The kind line", "The chain line", "Matched lines", Identity's "On a list in a header", Text's "The header in a text" and its kind-line bullet, and their like), each bullet whole.
4. **§4 The validity rules**: the rules as they stand, regrouped as below.
5. **§5 The tasks** (Development: "No task handed"): as it stands.
6. **§6 Open technical parameters**: as it stands.
7. **§7 The answers of this part**: new heading; under it, verbatim, the closing block of §4 that begins "The answers of the frame (§5), as this part gives them." (Development's begins differently; find it by its sense). Its table form is pass S3's, not yours.
8. **§8 Header lines**: new heading; under it, verbatim and in their present order, the blocks moved from §3.

**Regrouping §4.** Identity's rule 5 states the order in which a verifier runs the checks; regroup Identity's §4 subsections to follow it: the genesis; the checks on every act; rotations and what they keep; homes and receipts; competing rotations; the audit; the escape and the way out with both keys; and last, as peripheral to the chain, finding, links and routes, which today sit in the middle. Keep every rule's text and number; move rules only together with the subsection they are in, except where rule 5's order plainly puts a rule in another group, and list each such move. Agreements' §4: reorder its sections to lead with the common case: the words and what the Terms use (5.2); authors (5.3); the completion (5.4); the ending condition and the closing pointer (5.5); in whose name an act counts (5.6); a signer's own line (5.7); forks (5.12); knots (5.13); the keeper and anchoring (5.8); the settlement and the price (5.9); spots and the unknown party (5.10); an agreement as a party (5.1); the contest (5.14); 5.11 stays a one-line tombstone where it falls. Keep 5.12.10 where it is, after 5.12.6: it was placed there on purpose (11 December). The other four parts keep their §4 order.

**Heading-less blocks.** Inside §4 of Identity and elsewhere, several blocks stand without a rule number and without a heading, opening with a phrase such as "Which value counts.", "Resolving an operator.", "Evidence counts only while its signer's chain keeps it.", "Which rotation counts, at a position.", "What stops a chain.", "The homeless procedure.". Give each such block a heading of its own (a `####` line carrying the block's opening phrase, without its full stop), so that a reader can tell it is not part of the rule above it. The block's text stays verbatim, opening phrase included. List every one for pass S5, which numbers them.

### What stays exactly where it is

The warning at Agreements' head, before its §1. The "open: the lead" and "the scribe's" markers (they are the lead's markers for his running list, and go in a later pass). The two "Not written" tombstones of the frame's sections and every "Rule N. Not written" line of the parts, each where it falls.

## New prose, exhaustively

The preface; the two appendix headings and their italic line; the two new section headings per part (§7, §8) and the `####` headings over heading-less blocks. Nothing else is new. No sentence of yours enters a rule, a definition, a format or a stated cost.

## Allowed edits, exhaustively

1. His §2 sentence, as approved above.
2. **Pointers.** Where a block moved and another block points at it by section ("§3, Written for people"; "the frame, §7"; "§3, Encoding and conventions"), repoint the citation to the new place, changing only the words inside the parentheses, or the bare "§N" where no parentheses stand. Keep a list of every pointer you changed, old and new. Change no pointer whose target did not move. Rule-number pointers never change in this pass.
3. Nothing else. Where a move leaves a sentence reading wrongly ("as this section says" when the section is now another), do not mend it: list it in the report under "Sentences a move left wrong", with the sentence, for the lead.

## The guard: `docs/mir/next/check-structure.py`

Write and run it; the pass is not done until it passes. It:

1. Reads the base text from git (`git show origin/main:docs/mir/next/MIR.md`, asserting its sha256 is `2a6d3bd5eb6fad713e033ce94ae1d87496aeee213acc63c32e5ea22e694b0b23`; if main has moved on by then, use the commit whose file has that hash) and the working text from disk.
2. Splits each into blocks: a block is a maximal run of non-empty lines; a heading line (`#`, `##`, `###`, `####`) is its own block; a table is one block; a fenced code block is one block.
3. Normalizes every block for comparison by applying the allowed pointer edits only, from a list the script holds (`docs/mir/next/pass-1-edits.md`, which you write: one line per edit, `old → new`, exact strings); his approved §2 sentence is one entry of that list.
4. Asserts: every non-heading block of the base appears in the working text exactly once after normalization (report every miss and every duplicate, with the block's first 80 characters); every non-heading block of the working text is either a base block or on the exhaustive list of new prose (the preface's blocks and the two italic lines), which the script holds as a list of the new blocks' first lines; no line ends in a space; the warning at Agreements' head is the first block after `# Agreements`; "5.12.10." still follows "5.12.6." in order of appearance; every `Rule N.` line and every `5.x.y.` line of the base is present with the same number.
5. Prints the counts: blocks in the base, blocks in the result, blocks moved (a block whose preceding heading changed), new blocks, pointers changed, words before and after (the words should differ only by the new prose).

## The report: `docs/mir/next/report-pass-1.md`

Short, in this order: (1) the sha256 of the result and the counts the guard printed; (2) the map of moves: for every block that moved, where from and where to, by heading (a table; blocks that moved together under one heading may be one row); (3) the heading-less blocks you gave headings, for S5 to number; (4) the pointers changed (or a pointer to `pass-1-edits.md`); (5) sentences a move left wrong, for the lead; (6) proposals for his sections, if you have any, each as the sentence standing and the sentence proposed, with one line of reason, applied nowhere; (7) anything that looked to you like a rule problem, a contradiction or a gap you met while moving, reported and not fixed; (8) whether §7, as it now stands, states the header's rule in one place, and if a block had to stay whole against the list above, which. Write nothing about effort or tokens.

## When you are done

Commit on `claude/structure-pass-1` (your commit message in the repository's plain voice; the author line is yours), push, open a pull request against `main` titled "S1: the structure of the rewritten MIR", whose body is the report's first two parts. Do not merge. Then tell the lead, in the conversation, the pull request number, the counts, and the number of items under (5), (6) and (7).
