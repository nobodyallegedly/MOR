# A stranger's second read of Money, with its bytes

> **The wish of this stint, in his words (10 December 2026):** "We’re working towards a final draft."

> **Two warnings that stand over every session that touches Agreements, in his words:** "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". This session reads Money; where Money touches Agreements (an invoice's `serves`, an act made for an agreement, an agreement as payer or payee), it reads Agreements only as far as Money points there, and proposes nothing of Agreements.

**How this session works, in one line (shown to him before it ran):** a fresh session on a different model from the one that wrote the text, which has seen neither the drafts, nor the ledger, nor the earlier read, nor the code, reads the frame, Identity, Text, Envelopes and Money as they stand, answers six questions from the document alone, and writes what it could not answer from it; it edits nothing.

## Who you are, and what you may use

You are a stranger to this repository, reading at max effort. Read `docs/mir/next/MIR.md` on `origin/main` at commit `dcde58a7` (sha256 `f2360d9632eebc0d248657861a5296f1a95ee023f18f2a11169678932efec74d`, 1,946 lines): the frame, then Identity, Text, Envelopes and Money, in that order, and Agreements only where Money points to it. Use nothing else: not `docs/mir/MIR.md`, not `spec/`, not `docs/decisions.md`, not the companion, not `docs/mir/next/stranger-money.md`, not `core/`. Where the document does not say something, write that it does not say it; never fill a gap from what you know of other systems. Cite the document by line number, as the file has them.

The author is written **Nobody, allegedly** in everything that enters the repository; never a personal name or a nickname.

## The six questions

1. **The pointer and the two pots.** In five sentences, from Money's §2 to §4: what a payee pointer is, how a payer finds where to pay, what the vault is, and what a stolen signing key can and cannot do to a payee's money.
2. **A receipt, checked.** Step by step, in the order the document gives, what a verifier does with a receipt from the bytes to the answer: which rules it runs, what each reads (the receipt's own bytes; the payee pointer act or the chain act `paid` names; the rail Module's answer; the invoice `answers` names), and which of the frame's answer words each step can produce and why that word. Mark each step where the document says what the verifier needs but not where it comes from.
3. **The bytes, written out.** From §3 alone, write out in words, field by field with their numbers and kinds, four acts: a payee pointer with two rails; a receipt that pays its first rail; an invoice to a named payer, served by an act of Agreements; and a refund receipt for that payment. Then two declarations: a vault with one entry, and a routing declaration. Say, for each field, what makes it outside the format, and name every field or value whose form you could not fill from the document.
4. **Agreements at Money's edge.** From Money's words and the sentences of Agreements they point to: what an act of Money made for an agreement is, who signs it, what Money answers of it and what it leaves to Agreements; what changes when the payer named in `payer` is an agreement; and what happens to a payee pointer made for an agreement when it forks.
5. **The answers table against the rules.** Read Money's §7 against §4: every row whose rule says another word or no word; every rule whose answer has no row; every answer word used in Money that the frame's §5 does not list or defines otherwise than Money uses it.
6. **The five sentences understood least**, quoted with their line numbers, each with what you took it to mean and what else it could mean.

Then, in its own part: **what you could not answer from the document**, as a list, each item a question the text would have to answer for a verifier to be written from it, with the line where the gap is.

## Where to write

A branch `claude/stranger-money-2` cut from `origin/main`; one file, `docs/mir/next/stranger-money-2.md`, headed "The Money chapter, read by a stranger, second read", opening with the commit you read and the sentence that this is a reading and no decision; the six parts and the last part, in that order, in plain prose with the document's own words where you quote it. Commit, push, open a pull request against `main` titled "A stranger's second read of Money"; do not merge; edit nothing else. Then tell the lead, in the conversation, the pull request number and the number of items in the last part.
