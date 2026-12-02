# Money, draft 15: the report of the third pass

*The scribe's session MO3, 2 December 2026, on branch `claude/money-draft-15-udhm0j` (pull request 509) from 50dc49b6. For Nobody, allegedly, and the MOR lead. A record of work: nothing in it is a decision. Draft 14 stays LATEST by `spec/README.md`. The ground is the MOR lead's, to check: `docs/lead/notes/2026-12-02-ground-for-money-third-pass.md` (the third pass's ground, its four items) and `docs/lead/notes/2026-11-30-answers-mo1.md`, its section "MO2's eleven". His words are quoted from `docs/decisions.md`, the entries of 1 December. The second pass's report is in this file's history, at 50dc49b6; the first pass's at d0f77ae1.*

## In plain words

Draft 15 lets a Money act be made for an agreement. Until this pass that took two fields, `for` and `under`. Nobody, allegedly, decided that only an agreement can be acted for ("I’d make it agreement only, with the under still needed?"), so one field is enough: `for`, the agreement's root. He also decided the direction of the relationship ("So the MICS only need to add the direction of the relationship"): a layer judges by its own rules and those below it, and of anything resting on a layer above it answers shown. This pass writes both into Money. Money now decides what its own bytes show, who signed, the amount, the pointer entry, a receipt meeting an amount, and says shown of whatever turns on an agreement, naming it. An invoice a taker signs for a payee agreement is no longer invalid in Money's eyes, and no longer valid either: it is shown, made for that agreement, and whether it counts in the agreement's name is Agreements'. The pass also writes in MO2's eleven answers, held from the second pass. Nothing in it changes what Money asks of Identity.

## What MO3 changed

One row per item. "MIR" and "companion" give where each change landed; the companion's section 0 has every item with its ground.

| Item | What changed | Where |
| --- | --- | --- |
| 1 | the answer given for each invoice end beside the fork, as shown; no end wins | rule 15 |
| 2 | task 17 accepts the custody declaration's parameters, a receipt, and the payee's chain at payment and after the change | the task table |
| 3 | with no custody cMIP declared, the core's good-faith sentence alone | rule 5 |
| 4 | the custody cMIP answers only what the good-faith sentence does not reach, such as a payment made after the change | rule 5 |
| 5 | the payer's routing cMIP bounds the refund route | rule 16 |
| 6 | `text` allowed beside `serves` or `answers`, not required | the invoice's and the receipt's `text` rows |
| 7 | the vault, the routing and the custody declarations link to no text | one sentence after the tables |
| 8 | the receipt's amount an `amount`, its unit named by act id, the value the rail Module's answer states | the receipt's `amount` row |
| 9 | closed is a fact about the acts held, no third answer; an invoice is settled or not settled | the definitions |
| 10 | the entry the rail Module's answer shows paid decides a payee disagreement | rule 11 |
| 11 | nothing in Money; Identity's "keeps" for Identity's rewrite | no change |
| (b) | `under` goes: rule 4, the three rows (now `for` alone), the dependency line, the open parameters' line; the payee pointer's table given the `for` row rule 4 names for it (a mechanical fix, question 1) | rule 4; four tables; Dependencies; Open technical parameters |
| (c) | an invoice whose `payee` is an agreement's root and whose `for` names that agreement is not invalid for its signer: shown, made for it; a signer neither the payee nor so acting for a payee agreement stays invalid | rule 7 |
| (d) | Money stops at what it sees, in rules 5, 7, 14 and 15 (the sentences below); rule 11's "under its Terms" reworded with them | rules 5, 7, 11, 14, 15 |
| (e) | the dependency line, in the words of his decision; said once more in rule 4, where the field is | Dependencies; rule 4 |
| (f) | nothing changes what Money asks of Identity (the Identity line is byte for byte as before); Money names no power (the word is gone from rule 4); an agreement has no rotation: who writes its first pointer and what decides a fork of its pointers are Agreements', Money showing such pointers and deciding nothing between them | rule 4 |
| the check | four wordings after the stranger's read, none a choice: which word rule 15 gives when every fact of Money's holds (settled or not settled, from its own facts alone; shown for the name); whose receipt is made for an agreement (rule 11); "disagree in payee" read from `paid` (rule 11); rule 1's rotation being none for an agreement (rule 4) | rules 4, 11, 15 |

**The sentences of rules 5, 7, 14 and 15, before and after** (the research's 4.2 located them; rule 11's with them):

- **Rule 5, before:** "that pointer or vault is the payee's own, and counts by rules 1 and 2 as the chain stood for that payment;" **After:** "that pointer or vault is the payee's own, the vault declared in the payee's chain or the pointer whose `payee` names the payee, and counts by rules 1 and 2 as the chain stood for that payment; where the payee is an agreement, Money reads that the pointer names it and is made for it (rule 4), and answers shown for whether it is the agreement's own, naming the agreement;"
- **Rule 7, before:** "An invoice is signed by its `payee`, the one asking to be paid; or, for an agreement, under its Terms (rule 4). An invoice signed by anyone else is invalid." **After:** "An invoice is signed by its `payee`, the one asking to be paid. An invoice whose `payee` is an agreement's root and whose `for` names that agreement (rule 4) is not invalid for its signer: Money shows it, made for that agreement, and whether it counts in the agreement's name is Agreements'. An invoice whose signer is neither its `payee` nor so acting for a payee agreement is invalid."
- **Rule 11, before:** "or, for an agreement, under its Terms (rule 4)." **After:** "where either is an agreement, a receipt brought in on its side is made for it (rule 4)."
- **Rule 14, before:** "An invoice end is signed by the invoice's signer; or, for the agreement the invoice was made for, under its Terms (rule 4). An invoice end signed by anyone else closes nothing." **After:** "An invoice end is signed by the invoice's signer. An invoice end made for the agreement its invoice was made for (rule 4), by a signer other than the invoice's, Money shows, made for that agreement; whether it closes the invoice in the agreement's name is Agreements'. An invoice end signed by anyone else closes nothing."
- **Rule 15, before:** "The answer is **as shown**: it rests on the invoice ends and receipts the verifier holds." **After:** that sentence, then: "Where two invoice ends close one invoice (rule 14, a fork), the answer is given for each end, beside the fork, as shown; no end wins. Where the invoice, its end or the pointer paid is made for an agreement (rule 4), Money answers settled or not settled from its own facts alone, who signed each act, that the receipt answers the invoice and that its amount meets the invoice's, and answers shown, naming the agreement, for whether those acts count in its name: settled in an agreement's name is never Money's alone."

Counts: the MIR gained 24 lines and lost 20 against 50dc49b6 (`git diff --numstat`); the companion gained 56 and lost 7. Sizes by `wc -l` and `wc -w`: the MIR goes from 294 lines and 4621 words to 298 and 5099; the companion from 238 and 5472 to 287 and 7681. Rules: 17, unchanged. Act types: 4. Declarations: 2 (routing, custody). Tasks: 4 (6, 7, 16, 17). Fields: `under` gone from three rows; `for` on four.

## For Agreements

What Money's text needs from Agreements' next pass; the research's findings 36 to 38 are behind the first two:

1. **The power that reaches a Money act.** Rule 4 says whether an act made for an agreement counts in its name is Agreements' (§5.6; task K3). Draft 26 at d631e713 gives a power no sort for a Money act: a sort naming another layer's act type (an invoice; a receipt; an invoice end; a payee pointer), whoever may hold it (the lead's list: whoever signs an assent at a spot), and its reach (invoices, not a cancellation: an invoice end without a transaction stays the invoice's signer's by rule 14). Money names no power.
2. **The agreement's pointer.** Who may write its first version, and what decides a fork of its pointers: draft 26's resolve reaches Statements only (§3.3), and an agreement has no rotation. Money shows such pointers and decides nothing between them (rule 4).
3. **One field.** Draft 26's §5.1.2, 5.6.1(b), 5.6.3 and the Statement table read `for` "together with `under`". With `under` gone, each needs the one-field reading: the agreement's root names its one Terms act.
4. **Settled in the agreement's name.** Rule 15 gives settled or not settled from Money's facts, as shown, and shown for the name. How K1 reads the two together, and 5.9.2's "the payment matches the Terms (Money, §2)", which still points to no Money rule (MO2's item 1), are Agreements'.
5. **Closed in the agreement's name.** Rule 14: an invoice end made for the agreement by a signer other than the invoice's is shown; whether it closes the invoice in the agreement's name is Agreements', with the condition for a close without a transaction.
6. **MO2's six stand:** K1 hosting the split; the receiver's key 10 without a rule; `settlement` naming a receipt; the unit by its Text act's id; closed, not settled; 5.9.2's pointer.

## For the header

1. **A2:** one line, `for`, the agreement's root translated; no line for `under`. The header carries the bytes, never "on behalf of".
2. **M1 `receiver`** for an agreement: the pointer's `payee`, an agreement's root, and the invoice's.
3. **The rest as MO2's:** M2, A6, C4's routes (the payee pointer by `text`; the invoice by `serves` or `text`; the receipt by `answers` or `text`; the invoice end through `closes`), C5, and no line for `to`, the payer or the purchase version.
4. **What a client shows beside an act made for an agreement:** Money's shown, naming the agreement, and Agreements' answer beside it where the client reads Agreements (the companion's 3.8). A mismatch between them is the client's call.

## For the MICS

For its rewrite, with the ledger's "The direction of the relationship" and "Only agreements are acted for; one field, `for`":

1. **`for`, one common field,** on any act, naming an agreement by its root; only agreements are acted for; a mandate is an agreement of its own. `under` is not a field. Money writes `for` as its own field until then (the open technical parameters).
2. **The direction sentence,** in his words: a layer judges by its own rules and those below it; of what rests on a layer above it answers shown, the verdict left to the layer that holds the rule. Money's dependency line says it for Money; the MICS says it once for every layer. It starts above Identity ("Delegation's two homes; don't mess with identity").
3. **`text`** as a common field, as MO2 listed.
4. **"Shown"** as the answer word of a layer for what rests above it, beside the core's valid, as shown and fork.

## For the Dubsar Suite

1. **The custody cMIP** (task 17) now has its accepts stated: the declaration's parameters, a receipt, the payee's chain at payment and after the change. It answers only what the good-faith sentence does not reach; with none declared, that sentence alone.
2. **The routing cMIP** (task 16): the payer's bounds the refund route (rule 16).
3. **The mandate cMIP:** acting for a person is an agreement of its own ("Can’t that simply be cooked via agrément cMIP?"); its cMIP passes on what is owed. Nothing of it is in Money.
4. **The open offer** (DubPay's investigation of how an agreement gives each taker an invoice): rule 7 now reads with one field; the taker's invoice is shown, made for the agreement; what makes it count in the agreement's name waits on the power (For Agreements, 1).
5. **As MO2 listed:** the split cMIP in K1; the conversion cMIP; DubPay's stand-ins and DubLaw's E, H and I against draft 15; the vow marketplace, held.

## For Development

1. **Tasks 16 and 17** as MO2 listed, with the two old candidate claims the next table meets.
2. **The unit's kind,** a Text act by its id against Development draft 12's kind 2 (MO2's answer 13).
3. **Rule 22 of draft 14** held by Development rule 14.
4. **The rail Module's answer and the entry paid:** rule 11 now lets the entry the rail Module's answer shows paid decide a payee disagreement (MO2's 10); Development's fields 11 and 13 say what a proof binds, not what the answer states (question 2).

## What waits on the codemeister

1. The keys of the three statements and of the payee pointer, `for` and `text` included; no key for `under`.
2. A6's key.
3. Confirming tasks 16 and 17.
4. The routing declaration's kind and the custody declaration's kind.
5. Whether the clock's kind 1 is retired and never reused.
6. The vault entry's form without its limit.
7. Claim key 8.
8. The payee pointer's `for` row, once question 1 is settled: whether the pointer carries `for` beside `payee`, or `payee` alone.

## What needs a choice

**For the MOR lead, one batch, each with the scribe's lean.**

1. **The payee pointer's `for` row.** Rule 4 named the pointer among the acts made for an agreement and table 2.3 said "`for` and `under` on the four acts", but the pointer's table had no row: a pointer carrying `for` was no Money act by the tables' closing sentence. MO3 added the row as a mechanical fix. *Lean:* keep it: one form for the four acts, "made for" read from `for` on each; the alternative, the pointer made for an agreement by `payee` alone, would make it the one act so made without the field.
2. **Rule 9's answer and the entry paid.** Rule 11 now says "the entry the rail Module's answer shows paid (rule 5) decides" (MO2's lean 10), but rule 9 says the answer states the amount, and nothing of where it reached. *Lean:* one clause in rule 9, "and the entry it reached", in the next pass; not added here, since it changes what every rail Module's rule must state.
3. **Rule 7's test, as Money reads it.** The rule says "whose `payee` is an agreement's root"; what Money reads is that `for` names the same root as `payee`, since a root and an identity are both hashes to it. *Lean:* reword so in the next pass ("whose `for` names the root its `payee` names"); written here in the ground's words.
4. **`serves` names "Terms, or an assent (Agreements)".** The stranger read it against "Money reads nothing above it". *Lean:* no change: Money reads the act id as a fingerprint; the kind is said for the reader, as rule 13 says what the knot reaches.
5. **"The one answer Money gives about an invoice"** (the definitions) beside rule 15's shown for the name (the stranger). *Lean:* no change: settled or not settled stays Money's one answer about the invoice; shown is its answer about the name, not about the invoice.
6. **Rule 1 for an agreement's pointers.** Its chain is "all signed for the same `payee`" with the owner's rotation deciding a fork; an agreement's pointers may have different signers and no rotation. *Lean:* rule 1 reads `payee`, not the signer, so the chain holds; the fork's decider is Agreements' (rule 4; For Agreements, 2). No change.
7. **Rule 16's refund route under rule 5's second condition** (the stranger's fourth sentence, MO2's fourth too). *Lean:* leave; the bound is answered (MO2's 5, 7) and the standing-in is the rule's own words: "as a payment to a rail of the payer's own naming".

**For Nobody, allegedly: none.** His principles answer each question above. "Are you creating rules for exceptions that are covered by logic?" answers 1, 5 and 6. "Agreed. Whatever the verifier can do alone is always best." answers 2 and 3. "please, use my language, it was precise for a reason, to avoid falling in traps..." answers 4. Question 7 was answered in MO2's eleven.

## The check

By script (kept in the scratchpad, outside the repository), on the final files; 35 of 36 lines pass.

1. **Every item of stage 1 written:** **pass**, 19 items found by their wording in the MIR, item 6 on both rows; item 11 is no change, and Identity rule 33's sentence stands as it was. The Identity dependency line is byte for byte as at 50dc49b6: **pass**. No "power" in the MIR: **pass**, 0 uses.
2. **No `under` in the MIR:** **pass**, 0 lines (the field, "under its Terms", "for and under"). In the companion it stands on 7 lines, each in the record of what left (section 0's item (b), section 0a's rows, tables 2.1 and 2.3, scenario 3.6's note, 3.8's note).
3. **Every rule cited exists at the version named:** **pass**, 124 citations: draft 15's own 17 rules; Identity 16 (rules 4, 6, 7, 31, 33), Envelopes 12 (9, 11, 14, 15, 23), Text 11 (14), Development 12 (rules 6, 8, 9, 15; fields 5, 11, 13); Agreements draft 26 at d631e713 (§5.6, 5.9.2; K1, K3; K8 given to no task).
4. **His words against the ledger, typos included:** **pass**, 11 of his lines used, 11 found, "I’d make it agreement only, with the under still needed?", "agrément" and "In money debt to me is mine and only mine" among them. **The wider sweep, every quoted string in the MIR and the companion's sections 0 to 1 against the ledger and the ground: fail, explained.** 93 strings; 43 his, in the ledger; 45 the lead's or the texts'; 5 not found, none his: "Agreements, §5.6" (a citation in quotation marks), "`for` and `under` on the four acts" (the companion quoting its own table 2.3), one regex fragment, and two of MO2's quotations of the lead's note with "..." elisions.
5. **No "debt", "credit", "gift", "tip", "Owed", "Ended" or "Credit" in the MIR:** **pass**, 0 uses. The companion has 11 lines (57, 60, 61, 63, 64, 99, 105, 120, 134, 137, 195), each a quotation of him, a ledger entry's title, draft 14's wording, or the line saying they are no core terms. This report: its lines quoting MO2's check and this one.
6. **Nothing forbidden:** **pass**. No key, signing word, address, port, access detail, URL, email, personal name or nickname (the capitalised words outside the texts' own set read, all section words or test identities); the three long hex strings are this report's hashes; no line ends in a space.
7. **Only `docs/money-redraft/` touched:** **pass**.

**The standing check**, against his "please, use my language, it was precise for a reason, to avoid falling in traps..." and "core speaks core". Read: every bold term, field name and answer word of the MIR.

- **His words, now core terms:** invoice, receipt, invoice end, settled, not settled, "pay this", agreement only ("made for an agreement"). "Shown" for what rests above is the lead's word in his "direction of the relationship", not his.
- **The core's:** valid, invalid, pending, unknown, shown, as shown, fork, pointer, flow, vault, rail, rail Module, unit, amount, task, cMIP, declaration.
- **Human words left as core terms, listed (16):**
  - *payee*, *payer*;
  - *receiver* (rule 3, and rule 5's good-faith sentence);
  - *refund route* and "money owed back" (rule 16);
  - *closes* and *closed* (rule 14; the definitions, now by MO2's 9);
  - *custody* (task 17);
  - the fields `serves`, `answers`, `paid`, `to`;
  - new in this pass: *made for* and *acts for* (rule 4, rules 7 and 11: "whoever acts for it", "so acting for a payee agreement"); *the agreement's own* (rule 5); *on its side* (rule 11).

**The stranger** (a fresh Fable 5.1 subagent given the MIR alone and the three cases):

1. *An invoice a taker signs for a payee agreement:* a Money-only client answers shown, naming the agreement, by rule 7's "not invalid for its signer", and stops at the name: never valid in it, never invalid. A client that reads Agreements adds Agreements' answer under §5.6 and K3; what that is, the MIR does not say.
2. *A receipt answering it, and the taker's invoice end:* every fact of Money's holds (rules 5, 9, 11, 13, 14; the amount meets, the same unit act id), so settled, as shown, with the rail Module's fingerprint; and shown, naming the agreement, for the invoice, the end and the pointer counting in its name. It could not tell whether the word "settled" was uttered at all: fixed, no choice (rule 15 now says "settled or not settled from its own facts alone").
3. *A stranger's invoice for an agreement it has nothing to do with:* treated exactly as the taker's: shown, made for the agreement; binds nobody; no Money rule flags the amount or the stranger. The variant, `payee` an identity and `for` the agreement: invalid, on Money's own fact of who signed.

**Its five sentences understood least:**

1. Rule 5's "only what the sentence before does not reach": what it covers (MO2's 4, the lead's wording; left).
2. Rule 11's "whoever brings it in made for it": whether a payer's receipt carries `for`. Reworded, no choice.
3. Rule 4's "answers shown for the rest": the final word when every fact of Money's holds. Rule 15 reworded, no choice.
4. Rule 16's refund route standing in for a pointer under rule 5 (question 7).
5. Rule 11's "disagree in payee" with no `payee` field on a receipt. Reworded: read from `paid`, no choice.

**Its contradictions:** the definitions' "one answer" against rule 15's shown (question 5); `serves` naming Agreements' kinds against "reads nothing above" (question 4); "disagree in payee" (fixed).

## The counts

- **Items:** 19 written (MO2's eleven, 1 to 11, item 11 as no change; the ground's (b) to (f)); 0 left unwritten; 1 mechanical fix flagged (question 1); 4 wordings after the stranger's read.
- **Commits:** 3 before this report.
- **Lists:** Agreements 6, the header 4, the MICS 4, the Dubsar Suite 5, Development 4, the codemeister 8.
- **Questions:** 7 for the MOR lead; 0 for him.

## The hashes

Of `docs/money-redraft/MIR-money-draft-15.md`, computed last, after every other edit of it:

- **E2's tagged hash**, by the core library's `Spec::mir_file_hash`, run from a scratch crate on the file as MO1 and MO2 computed it (the same binary gives 50dc49b6's draft 15 `4a04c0cb132a7a5bdd1601cd2c51053df5c73ee3eaa5d9d5929832f4f25ee091` and draft 14 `ba4b3d32832f73a541bccd8a2fe387d95837ecbf2079155f70b715123faa6a2c`, as they found): `966bb1feaee728433e265873ef77fd03e73e371f2a370ba96249cb572af6acb7`.
- **The plain sha256**, by `sha256sum MIR-money-draft-15.md`: `36779977bb6a741fd99b8ce068256df5dfab044733fb21af6d105f194605170d`.
