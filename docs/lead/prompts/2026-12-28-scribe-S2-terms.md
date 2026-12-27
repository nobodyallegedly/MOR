# Scribe, pass S2: the terms of the rewritten MIR

> **The wish of this stint, in his words (10 December 2026):** "We’re working towards a final draft."

> **Two warnings that stand over every pass that touches Agreements, in his words:** "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". The warning stands at the head of Agreements' part, in the MIR's own voice; this pass does not touch it.

**How this pass works, in one line (shown to him before it ran):** S2 changes words, not rules: every term defined once and before it is used, "field N" for a map entry and "key" for a cryptographic key only, the answer words kept for answers and "display" for what a client shows; every word it changes is listed and guarded, every sentence it adds is a definition that restates what the text already says, and the overloads it cannot settle come back as a table for him.

## Who you are, and the rules that bind you

You are the scribe, a fresh session, in the repository `nobodyallegedly/MOR`. Read `CLAUDE.md` first. The author is written **Nobody, allegedly** in everything that enters the repository (files, commits, branch names, pull requests); never his personal name or any nickname. The repository is public: no server addresses, no keys, no operational details. You decide nothing about the protocol: where a word's meaning is unclear and the text does not settle it, you stop, write it in your report, and leave the text as it was.

Effort: this session runs at max. Spend it on the inventories and on checking your own replacements one by one, not on prose.

## What you work on

- The text: `docs/mir/next/MIR.md` as it stands on `origin/main` after pass S1 (sha256 `81b67b4fb680740c9110da64254daa3c749e2835e7ca53387872761249e0684e`, 1,784 lines). You edit it in place on a branch `claude/terms-pass-2` cut from `origin/main`.
- Read first, whole: the frame (the preface through Appendix B). Then each part's §2 Definitions. Then the rest as the work below takes you there. Read `docs/mir/next/report-pass-1.md` §5 and §7 and `docs/lead/notes/2026-12-28-after-s1.md` for what S1 left to this pass; do only what that note routes to S2.
- You do not touch `docs/mir/MIR.md`, the companion, the data files, the compares, the strangers' reads, or the check scripts of earlier passes (S1's `check-structure.py` stays as the record of S1 and is not run for this pass).
- His own words: the frame's §1, §2 and the definitions that open §3 are his (`docs/mir/next/his-sections-1-to-3.md`, with the one sentence of §2 he reworded on 26 December). You change no word of them, not even under the replacements below. Where a replacement below would reach one of his sentences, you leave the sentence and list it under "His sentences the convention would touch", for the lead.
- The ledger `docs/decisions.md` records what he decided; this pass needs none of it. The words it keeps are decided words: "chain key", "signing key", "identity chain", "chain" for a line of acts under `objects`, "kind" (of a Statement, a declaration, a specification), "knot", "anchoring", "as anchored", "shown after", "relied on, set aside", "mandate", "verdict", "pair", "act type", "the keepers' socket", "delegate", "delegating", "checks" (what a cMIP does), and the answer words of the frame's §5. None of these is renamed or reworded.

## The one rule of this pass: words, not rules

No rule changes meaning. No sentence carrying MUST, MUST NOT, SHOULD or MAY is added, dropped, merged or split; such a sentence changes only where a replacement class below reaches a word in it, and then only that word. No format table changes but its "key" column header and the words "key N" in its cells, as class A says. No block moves (that was S1; the one move S3 owns is not yours). Every change you make is one of the four classes below, and every instance is listed in `docs/mir/next/pass-2-edits.md`; the guard reads that file and refuses anything outside it.

## The work

### 1. The inventories first, before any edit

Write `docs/mir/next/terms-inventory.md`, three parts:

- **Bold terms.** Every term written in bold (`**term**`), with the line of each occurrence. Mark each term: defined once (one bold occurrence, which is its definition); defined twice or more (the same term bold in two places); used before defined (a plain occurrence earlier in the document than its bold one; the preface's primer counts as a use, not a definition); bold but no definition (bold used for emphasis or for a heading-like phrase, not to define). The preface's primer bolds its twenty words: that breaks the Bold convention it states; the primer's words are written plain in this pass (class D), so that each term's one bold occurrence is its definition.
- **"show", "shows", "shown", "showing".** Every occurrence, classified: (a) the answer **shown**, in any of its forms ("shown", "not shown", "as shown", "is shown", "answers shown", "shown so"); (b) the defined relation **shown after** (the frame, §3, Order) and its negation; (c) what a client displays to a person ("a client shows an act", "shown to the owner", "the client shows", "show a warning"); (d) what evidence or a proof makes visible ("the receipt shows", "the bytes show it", "what the acts held show"); (e) anything else. Only class (c) is replaced in this pass (class B below); (d) stays, and you say in the report whether you think (d) should go the same way, with three examples.
- **The overloads**, for him, a table and no edit: "chain" (the identity chain; a chain under `objects`; the numbered lines of the routes, the encryption keys and the payee pointer; the header's `chain` line; the chain key), "kind", "key", "counts", "line", "sort": for each word, its senses, the count of each sense, and where the senses collide within one sentence or one paragraph. For "counts", the central verb, give every sense you find (an act counts for a verifier once held; a chain act counts at its position under the home rule; a receipt counts toward the home rule; a home counts as an operator; evidence counts while its signer's chain keeps it; a link counts once both halves are published; and the rest) with one example each. Propose, for the lead and not in the text, one definition of "counts" that would cover the senses, or say that it needs two words.

### 2. The four classes of edit

**Class A, "field N".** A map entry is called a field: "key N", "keys N and M", "key N of the outside", "key N of the inside", "at key N", "the key of `text`" where it means the number of a map entry, and the column header "key" of a format table, become "field N", "fields N and M", "field N of the outside", "the field of `text`", "field". "Key" stays wherever it means a cryptographic key (signing key, chain key, content key, container key, encryption key, bare key, public key, a key Module, "whoever holds both keys", "the key it names", the signature's `key`), and wherever it is CBOR's word for a map key in the frame's Encoding (the sentence "Every map the shape of an act defines has small unsigned integers as keys" stays, and gains, as class C, one sentence after it: "This document calls such an entry a field, and writes it field N."). Inside a fenced code block or a CDDL line nothing changes. His sections: not touched (see above). List every line changed.

**Class B, "display".** Class (c) of the inventory: where the text says that a client shows something to a person, the verb becomes "display" (a client displays an act; displayed to the owner; display a warning). The answer word and "shown after" never change; where a sentence uses "shows" for a client and "shown" for the answer in one breath, change only the client's verb and list the sentence in the report as one to reread. "Shown so by the client" and its like, where "so" points at an answer, are the answer's: unchanged. List every line changed.

**Class C, definitions, each one sentence, each restating what the text already says.** Exactly these, placed where named, and no other new sentence:

1. **Stated cost**, in the frame's §2, after the sentence that defines *client conformance* ("A rule that only the signer's (§3) own client can honour is marked *client conformance*…"): a sentence in the same shape defining *stated cost* as a consequence a rule has that the core accepts and does not mend, written beside the rule so that nobody builds as if it were not there. The preface's description of *stated cost* then points to §2 like the other two markings (class D).
2. **Predecessor**, generally, in the frame's §3 under Chains, where **predecessor** is now defined for chains alone: the one bold definition widens to the act a field names as the one followed: `prev` in a sequence, an entry of `objects` in a chain, `previous` in a signer's line within an agreement (Agreements); and one sentence beside it saying that two acts naming the same `prev` are not a fork but competing acts of a sequence, of which the signer's identity chain keeps at most one (Identity). Both sentences restate §3 Sequences, §3 Chains and Agreements 5.7; check them against those places and quote the places in your report. Where you find they would say more than those places say, do not write them and report instead.
3. **Field**, the sentence of class A, in Encoding.
4. **The bare "§N" convention**, in the preface's conventions list: in a part, a bare "§N" names that part's own section, and "the frame, §N" the frame's; the frame cites its own sections bare. (S5 enforces it; you state it.)
5. **Counts**: no sentence in this pass. The proposal goes in the inventory for the lead.

No other definition is added. A term used before it is defined is not fixed by moving its definition (no moves) nor by defining it twice: it is listed, with the line of the first use and of the definition, for S5, which may add a pointer at the first use.

**Class D, the preface.** The primer's twenty words written plain instead of bold (the colon and the pointer stay); the *stated cost* description pointing to §2 once class C.1 stands; the sentence on reserved words tightened to what §5 and §6 say (a Module's words are kept apart from the answers; a cMIP answers in the frame's words and what else it says is its own); the "Key N" convention rewritten as "Field N"; the bare-§N convention added (C.4). Nothing else of the preface changes.

### 3. The glossary, a by-product

`docs/mir/next/glossary.md`: every bold-defined term in alphabetical order, with the section where it is defined and the parts that use it. Generated from the inventory; no definitions copied into it, pointers only.

## Allowed edits, exhaustively

Classes A, B, C and D above, each instance a line of `docs/mir/next/pass-2-edits.md` in the form `line N: old → new` (exact strings; for a class A or B line, the whole old line and the whole new line). Nothing else. Where a change seems needed and fits no class, it goes in the report, not the text.

## The guard: `docs/mir/next/check-terms.py`

Write and run it; the pass is not done until it passes. It:

1. Reads the base, `docs/mir/next/MIR.md` with sha256 `81b67b4f…`, from git history (walk `origin/main`'s history of the file to the commit whose file has that hash), and the working text from disk.
2. Checks, line by line, that every line of the working text is either a line of the base or the `new` side of one listed edit whose `old` side is a line of the base at that place, and that every line of the base is present or listed as edited; no line dropped, none moved (S2 moves nothing), and one line added at most: the preface's bullet of C.4, listed as an edit with an empty `old` side. A class C sentence placed after an existing sentence is an edit of that line, old line to new line.
3. Checks each class A edit mechanically: the old and new lines differ only by the replacements `key N`→`field N`, `keys`→`fields` before numbers, `key`→`field` in a table's header cell, `the key of`→`the field of`, and nothing else; no edit touches a line inside a fenced code block; no edit touches the lines of his sections (the frame from "## 1. Purpose" to the line before "### Encoding").
4. Checks each class B edit: the old and new lines differ only by one of `show`/`shows`/`shown`/`showing` becoming `display`/`displays`/`displayed`/`displaying`, and the line does not contain "shown after" at the changed place.
5. Checks that no line containing MUST, MUST NOT, SHOULD or MAY was added or removed, and that an edit of any class inside such a line keeps the line's count of those words (the definitional sentences of class C carry none).
6. Checks that every `Rule N.` and `5.x.y.` line is present with the same number; that every bold term is bold exactly once after the pass, printing the exceptions (the ones you could not fix without a move, which you list for S5); that no line ends in a space; that the warning is the first block after `# Agreements`.
7. Prints the counts: lines in the base and in the result (equal); edits by class; bold terms defined once, twice, used before defined, bold without definition, before and after; "show" by class before and after; words before and after.

## The report: `docs/mir/next/report-pass-2.md`

Short, in this order: (1) the sha256 of the result and the guard's counts; (2) class A, how many lines, and the cases you left as "key" on purpose with a reason each (a sentence or a list); (3) class B, how many lines, the sentences to reread, and your view on class (d) with three examples; (4) class C, the four sentences as written, each with the places it restates quoted; (5) class D, the preface as it now reads (quote it whole, it is short); (6) his sentences the convention would touch, if any, old and what the convention would make them, applied nowhere; (7) terms used before defined, for S5; terms bold without a definition, with your reading of each (emphasis to unbold in S5, or a definition the text lacks, for the lead); (8) the overload table (or a pointer to the inventory) and the "counts" proposal; (9) anything that looked to you like a rule problem, a contradiction or a gap, reported and not fixed. Write nothing about effort or tokens.

## When you are done

Commit on `claude/terms-pass-2` (your commit message in the repository's plain voice; the author line is yours), push, open a pull request against `main` titled "S2: the terms of the rewritten MIR", whose body is the report's parts (1), (4) and (5). Do not merge. Then tell the lead, in the conversation, the pull request number, the counts by class, and the number of items under (6), (7) and (9).
