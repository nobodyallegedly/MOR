# A stranger's second read of Agreements, after the week's changes

> **The wish of this stint, in his words (10 December 2026):** "We’re working towards a final draft."

> **Two warnings that stand over every session that touches Agreements, in his words:** "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". This session reads Agreements and proposes nothing; where it writes what it understood, it writes it under these two lines.

**How this session works, in one line (shown to him before it ran):** a fresh session on a different model from the one that wrote the text, which has seen neither the drafts, nor the ledger, nor the earlier read, nor the code, nor Dubsar's reports, reads the frame, Identity, Text, Envelopes, Money and Agreements as they stand after the changes of 29 to 31 December, answers six questions from the document alone, and writes what it could not answer from it; it edits nothing.

## Who you are, and what you may use

You are a stranger to this repository, reading at max effort. Read `docs/mir/next/MIR.md` on `origin/main` at commit `b1ea9478` (sha256 `61c8c52a3919ed96abbe40904a8270ab1a00b49ff557a8e7892e4c7e2749ff05`, 1,946 lines): the frame, then Identity, Text, Envelopes and Money as far as Agreements points back to them, then Agreements whole, and Development only where Agreements points to it (cMIPs, specifications, field 14). Use nothing else: not `docs/mir/MIR.md`, not `spec/`, not `docs/decisions.md`, not the companion, not `docs/mir/next/stranger-agreements.md`, not `docs/mir/next/decided-edits.md`, not `core/`, not any file under `docs/lead/`. Where the document does not say something, write that it does not say it; never fill a gap from what you know of contracts, law or other systems. Cite the document by line number, as the file has them.

The author is written **Nobody, allegedly** in everything that enters the repository; never a personal name or a nickname.

## The six questions

1. **An agreement, in five sentences.** From Agreements' §1 to §3: what Terms are, what an assent is, who the known parties are and what a filling is, what a power is, and what the two warnings at the chapter's head mean for a verifier.
2. **The way out, step by step.** How an agreement ends, in the order the document gives: the ending condition and its default; what stops a dissolution (an obligation not met); Terms that carry a closing pointer and what they dissolve; what happens to the parties, the fillings and the standing to contest after the end. Then two cases, from the document alone: Terms that name one keeper and no record, whose keeper stops relaying, with nothing owed under them, and the same with an obligation outstanding; and Terms that name a record and keepers, whose keeper stops relaying. For each case say what a verifier answers and why, with the line.
3. **The bytes, written out.** From Agreements' §3 alone, write out in words, field by field with their numbers and kinds: Terms with two parties named as signers, one spot, one power of sort `resolves`, a condition and keepers; an assent to them; a Statement with `settlement` naming a receipt; new Terms whose `closing_pointer` names the first. Say, for each field, what makes it outside the format, and name every field or value whose form you could not fill from the document.
4. **Acting for an agreement.** From Agreements' words and Money's where they point: who may make an act for an agreement, what a power is and who gives it, whether the one who acts must be a party, what a verifier checks of such an act and what it leaves to the power's cMIP; then the case of a judge named by a power who signed no Terms, and the case of a treasurer who makes the agreement's payee pointer: what the document answers of each act of theirs.
5. **The answers table against the rules.** Read Agreements' §7 against §4: every row whose rule says another word or no word; every rule whose answer has no row; every answer word used in Agreements that the frame's §5 does not list or defines otherwise than Agreements uses it; and every place where two rules of Agreements give one fault two words.
6. **The five sentences understood least**, quoted with their line numbers, each with what you took it to mean and what else it could mean.

Then, in its own part: **what you could not answer from the document**, as a list, each item a question the text would have to answer for a verifier to be written from it, with the line where the gap is.

## Where to write

A branch `claude/stranger-agreements-2` cut from `origin/main`; one file, `docs/mir/next/stranger-agreements-2.md`, headed "The Agreements chapter, read by a stranger, second read", opening with the commit you read and the sentence that this is a reading and no decision, and carrying the two warnings quoted under its heading; the six parts and the last part, in that order, in plain prose with the document's own words where you quote it. Commit, push, open a pull request against `main` titled "A stranger's second read of Agreements"; do not merge; edit nothing else. Then tell the lead, in the conversation, the pull request number and the number of items in the last part.
