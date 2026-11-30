# Money, draft 15: the report of the second pass

*The scribe's session MO2, 30 November 2026, on branch `claude/money-draft-15-udhm0j` (pull request 509) from d0f77ae1. For Nobody, allegedly, and the MOR lead. A record of work: nothing in it is a decision. Draft 14 stays LATEST by `spec/README.md`. The answers written are the MOR lead's, to check: `docs/lead/notes/2026-11-30-answers-mo1.md` (answers 1 to 14, and "Two for the task table", here T1 and T2) and `docs/lead/notes/2026-11-30-answers-h3.md`, its answer 14 (here H14). The first pass's report is in this file's history, at d0f77ae1.*

## In plain words

Draft 15 brought Money back to three statements: the invoice, the receipt and the invoice end. Its first pass left fourteen questions. The MOR lead answered them, added two for the task table and one from the header's review. This pass writes those answers in and nothing else. In short: an invoice end closes its invoice even when the receipt it names falls short, so the invoice is closed, not settled. Two invoice ends for one invoice are a fork, shown. A receipt answers one invoice at most. The payee pointer, an invoice that serves nothing, and a receipt that answers nothing each name their text. Custody becomes task 17. The split stays out of Money's tasks: it plugs into Agreements' K1.

## What MO2 changed

By answer. "MIR" and "companion" give where each change landed; section 0 of the companion has every answer with its note.

- **1:** no change; rule 11's last bullet stands.
- **2:** rule 14, one sentence (closed, not settled); scenario 3.5 walked again.
- **3:** rule 14, one sentence (a fork, shown), worded after the stranger's read to name the predecessor (`closes`).
- **4:** rule 13, one paragraph (one invoice at most; several, the split cMIP's).
- **5, 6:** the companion's table 2.3, two rows (claim 5 and release 1 deleted, each with its destination).
- **7:** rule 16, one clause.
- **8:** the companion's table 2.1, one row (rule 22 deleted; Development rule 14 holds it).
- **9:** the companion's new table 2.4, 17 rows (each new rule with the old ones it comes from). Table 2.1 already gave each of the 29 old rules a place.
- **10, 11:** no change.
- **12 and H14:** the `text` field. It is required on the payee pointer, on the invoice where `serves` is absent, and on the receipt where `answers` is absent (3 table rows). Also: one italic line on each act's route to a text, Dependencies' Text line, and the open technical parameters (`for`, `under` and `text`). Scenario 3.2 walked again; 3.1 and 3.7 given the field.
- **13:** no change in the MIR; listed for Development.
- **14:** his two lines quoted in the companion, section 1, each as the ledger has it.
- **T1:** task 17, custody, in the task table. The custody declaration is added: a definition, its table, rule 2, and the open technical parameters. Rule 5 gains two sentences: the payer's good faith as the note words it, and the custody cMIP's answer. Purpose names both sockets.
- **T2:** the tasks section, one paragraph: the split is no task of Money's; it plugs into K1; Money keeps only what rule 13 links; K8 is not reused.
- **The check's fixes**, none a choice: rule 17's third bullet reworded against rule 14; "knot" replaced by what it names (3 places).

Counts: the MIR gained 31 lines and lost 8 (`git diff --numstat`); the companion gained 79 and lost 26. Sizes by `wc -l` and `wc -w`: the MIR goes from 271 lines and 4134 words to 294 and 4621; the companion from 185 and 3914 to 238 and 5472. Rules: 17, unchanged. Act types: 4. Declarations: 2 (routing, custody). Tasks: 4 (6, 7, 16, 17).

## For the Dubsar Suite

Six items:

1. **The custody cMIP** is now task 17. It produces which receipt counts after a change of the chain key and is named by the custody declaration. What it accepts is not stated (question 2 below).
2. **The split cMIP** plugs into Agreements' K1, not a Money task. One payment answering several invoices is its job (rule 13).
3. **The routing cMIP** (task 16) holds any bound on the refund route (rule 16).
4. **The conversion cMIP** (task 7): unchanged since the first pass.
5. **DubPay's stand-ins and DubLaw's E, H and I**, to reread against draft 15. **The vow marketplace**, held. Both as the first pass listed them.
6. **The investigation of how an agreement gives each taker an invoice:** unchanged.

## For Agreements

Six items:

1. Draft 26's 5.9.2 ("the payment matches the Terms (Money, §2)") points at a Money rule that does not exist. The link is Money's rule 13; the match is Agreements' to state.
2. **K1** now hosts the split cMIP (T2). The stand-in exception (b) in K1's parameters ends: the payment cMIP is named by the rail Module.
3. **The receiver:** an agreement's own pointer (rule 4); draft 26's `receiver` key 10 has no rule.
4. **`settlement`** names a receipt.
5. **The unit:** draft 26 names a unit "by fingerprint"; draft 15 by its Text act's id.
6. **Closed, not settled** (rule 14). Whether an invoice end may name a receipt that falls short, or name none, is the agreement's condition.

## For the header

Against the text as it now stands:

1. **M1 `receiver`:** the payee pointer's `payee`, the invoice's `payee`, the receipt's `paid`; the invoice end names none.
2. **M2 `refund route`:** the receipt's `refund route`, counted only when the payer brings the receipt in. It is bounded by no entry rule 3 gives (rule 16).
3. **A6 `amount`:** the invoice's and the receipt's.
4. **C4 `text`:** Money's routes are now complete:
   - the payee pointer, by `text`;
   - the invoice, by `serves`, or by `text`;
   - the receipt, by `answers`, or by `text`;
   - the invoice end, through `closes`.
5. **C5 `chain`:** `answers`, `serves`, `closes`, `settled by`. Two invoice ends for one invoice are a fork, shown.
6. **No line:** `to`; the payer; the purchase version.

**Its eight "must add" rows for Money:**

- **Added:** the payee pointer's text field (`text`); a route for the invoice with no `serves` (`text`).
- **Written:** `fulfils` naming the Terms read (rule 13); who receives for Terms (rule 4).
- **Not added:** the refund route on the pipeline's side.
- **Gone:** the price tag's route, with the tag.
- **Given to the routing cMIP:** the vault's grammar (task 16).
- **No longer reached:** how a verifier answers an act that reaches no text. Every Money act now has a route to its text; a declaration's route is question 7.

## For the MICS

Three items:

1. **The common fields:** `for`, `under` and now `text`. They are written as Money's own until the MICS gives them; nothing is written in the MICS.
2. **The core's answer words** beyond the rail's four (valid, shown, as shown, fork). "Fork" now also covers two invoice ends naming one invoice in `closes`.
3. **The routes:** each Money act's route to a text, as in "For the header", 4.

## For Development

Three items:

1. **Custody takes task 17** and routing task 16: the next free numbers after Development draft 12's fifteen. Other records name candidates for these numbers: task 16 for terms reading (F441.1) and task 17 for delivery (pull request 137), both in `docs/agreements-inventory/`. Neither is in Development's table; whoever writes the table's next version meets both claims.
2. **The unit's kind:** Development draft 12 names a unit as a specification of kind 2, by spec hash. Draft 15 names it by its Text act's id. This is for Development's rewrite (answer 13).
3. **Rule 22 of draft 14** is held by Development rule 14 (answer 8).

## What waits on the codemeister

Seven items:

1. The keys of the three statements and of the payee pointer, `text` included.
2. A6's key.
3. Confirming tasks 16 and 17.
4. The routing declaration's kind and the custody declaration's kind.
5. Whether the clock's kind 1 is retired and never reused.
6. The vault entry's form without its limit.
7. Claim key 8, which the fourteen did not cover.

## What needs a choice

**For the MOR lead, one batch, each with the scribe's lean.**

1. **Rule 15 under a fork of invoice ends.** Rule 15 reads "an invoice end that closes it", as if there were one; with two, nothing says which counts (the stranger's second answer). *Lean:* no end wins. Rule 15's answer is given for each end, beside the fork, as shown.
2. **What task 17 accepts.** The note says what it produces, not what it accepts; the table says "not stated in this draft". *Lean:* the custody declaration's parameters, a receipt, and the payee's chain as it stood at payment and after the change.
3. **Custody with none declared.** Routing defaults to the flow; custody has no default. *Lean:* the core's good-faith sentence alone.
4. **The good-faith sentence and the custody cMIP's answer.** Rule 5 sets them side by side, and the stranger read them as a contradiction. *Lean:* the core's sentence stands. The cMIP answers only what that sentence does not reach, such as a payment made after the change.
5. **Whose routing cMIP bounds the refund route** (rule 16). *Lean:* the payer's, since the refund route is of the payer's naming.
6. **`text` beside `serves` or `answers`.** As written it is allowed there, not required. *Lean:* keep it so, the least.
7. **The vault, routing and custody declarations' text link.** They sit in Identity's declarations slot. *Lean:* none, by "Identity and Text need no text link".
8. **The receipt's amount "in the rail's unit"** against rule 15's "the invoice's unit", a Text act id (the stranger). *Lean:* the rail Module's answer states the amount in a unit named by act id; worded so in the receipt's row.
9. **Closed as a state.** Purpose says "nothing between" settled and not settled, and rule 14 now says "closed, not settled" (the stranger). *Lean:* closed is a fact about the acts held, not a third answer. One sentence in the definitions could say so.
10. **Rule 11's payee disagreement where the two receipts' `paid` differ**, field 13 not holding the payee (the stranger's third sentence). *Lean:* the entry the rail Module's answer shows paid decides.
11. **Identity rule 33's "keeps"** in rule 1 (the stranger's first sentence). *Lean:* Identity's wording, for Identity's rewrite; no change in Money.

**For Nobody, allegedly: none.** His principles answer each question above. "Are you creating rules for exceptions that are covered by logic?" answers 1, 3, 4 and 9. "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it" answers 2 and 5. "Agreed. Whatever the verifier can do alone is always best." answers 6, 8 and 10. "Nothing is ever updated, it’s new acts." answers 1 and 9. Question 7 rests on his "Identity does not need it, as it is universal on the protocol. Text does not need a text companion either." in the ledger, "Identity and Text need no text link", and question 11 is Identity's.

## The check

By script (kept in the scratchpad, outside the repository), on the final files; 24 of 25 lines pass.

1. **Every answer written**, all seventeen (1 to 14, T1, T2, H14): **pass**, each found by its wording in the MIR or the companion. The good-faith sentence matches the note's: **pass**.
2. **Every rule cited exists at the version named:** **pass**. That is 113 citations: draft 15's own 17 rules; Identity 16, Envelopes 12, Text 11 and Development 12; Agreements draft 26 at 6e9f0723, including K1 and K3. K8 is no task in draft 26: **pass**.
3. **Quotations against the ledger, the lead's notes, draft 26, draft 14 and the header**, typos included: **fail, explained**. Two strings are not found, and neither is his: "For Development", this report's section title, named in the companion; and "Gone to cMIPs", the heading in `docs/lead/what-stands-now.md`, which the script did not read. His lines all match, "In money debt to me is mine and only mine" and "Remember, we provide the sockets used to build solutions atop." among them.
4. **No "debt", "credit", "gift", "tip", "Owed", "Ended" or "Credit" in the MIR:** **pass**, 0 uses. The companion has 21 uses, at lines 34, 37, 38, 40, 41, 74, 80, 95, 109, 112 and 170. Each sits inside a quotation of him, a ledger entry's title, draft 14's wording, or the line saying they are no core terms.
5. **Nothing forbidden:** **pass**. That means no key, signing word, address, port, access detail, URL, email, personal name or nickname, and no line ending in a space.
6. **Only `docs/money-redraft/` touched:** **pass**.

**The standing check**, against his "please, use my language, it was precise for a reason, to avoid falling in traps..." and "core speaks core". Read: every bold term, field name and answer word of the MIR.

- **His words, now core terms:** invoice, receipt, invoice end, settled, not settled, "pay this".
- **The core's:** valid, invalid, pending, unknown, shown, as shown, fork, pointer, flow, vault, rail, rail Module, unit, amount, task, cMIP, declaration.
- **Human words left as core terms, listed (12):**
  - *payee*, *payer*;
  - *receiver* (rule 3, and rule 5's good-faith sentence, as the note words it);
  - *refund route* and "money owed back" (rule 16);
  - *closes* and *closed* (rule 14);
  - *custody* (task 17, the custody declaration);
  - the fields `serves`, `answers`, `paid`, `to`.

**The stranger** (a subagent given the MIR alone):

1. *Receipt for 60 against an invoice of 100, then an invoice end naming it:* closed (rule 14), not settled (rule 15's third condition); as shown. It found the client's display silent, and the units unclear (question 8).
2. *Two invoice ends:* a fork, shown (rule 14). Settled or not: unclear (question 1). It also noted that "fork" was defined by a predecessor; fixed by naming the predecessor in `closes`.
3. *A chain key changed between invoice and payment:* the receipt probably counts, by rule 5's good-faith sentence. The custody cMIP's answer sits beside it unreconciled, with no default and no inputs stated (questions 2 to 4).
4. *A receipt with no `answers`:* a Money act only if it carries `text`. Its text is the Text act `text` names, directly.

**Its five sentences understood least:**

1. Rule 1's "keeps" (question 11).
2. Rule 5's custody sentence (questions 2 to 4).
3. Rule 11's "the entry paid decides" (question 10).
4. Rule 16's bound (question 5).
5. Rule 17's "or closes it": reworded, no choice.

Its two runners-up: "knot", replaced; and "no state between", question 9.

## The counts

- **Answers:** 17 written, 0 left.
- **Commits:** 3 before this report.
- **Lists:** the Dubsar Suite 6, Agreements 6, the header 6 and the eight "must add" rows, the MICS 3, Development 3, the codemeister 7.
- **Questions:** 11 for the MOR lead; 0 for him.

## The hashes

Of `docs/money-redraft/MIR-money-draft-15.md`, computed last, after every other edit of it:

- **E2's tagged hash**, by the core library's `Spec::mir_file_hash`, run from a scratch crate on the file as MO1 computed it: `4a04c0cb132a7a5bdd1601cd2c51053df5c73ee3eaa5d9d5929832f4f25ee091`. The same binary gives draft 14 `ba4b3d32832f73a541bccd8a2fe387d95837ecbf2079155f70b715123faa6a2c`, as MO1 found.
- **The plain sha256**, by `sha256sum MIR-money-draft-15.md`: `4f324c59efac43cc9d77650bce91d04b3233578c21df1af58e7ba6e5e80b88f8`.
