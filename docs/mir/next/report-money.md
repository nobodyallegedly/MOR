# The rewrite: Money. The writing session's report

*A record of work, the writing session's. Nothing in it is a decision; what it marks open is for the MOR lead, and what it sets apart is for Nobody, allegedly.*

## In plain words

Money is the chapter of the MIR that says how someone gets paid on MOR. It has four acts. A payee pointer says "pay me here", on which rails, and a payee can change it with its everyday signing key. An invoice asks for an amount, and names the agreement that makes the money due; by itself it binds nobody. A receipt says "this payment happened", with the rail's own proof, and anyone holding the proof may bring it in. An invoice end is the payee closing the invoice, naming the receipt that settled it, or closing it with no payment. Beside the pointer there is the vault: receiving entries that only the chain key can change, so that a stolen signing key cannot reach them. Where a payment lands, the pointer or the vault, is the payee's to say, through a routing cMIP; nothing declared means the pointer. A verifier never says that money moved except on a receipt whose proof the rail's Module confirms, and it never adds anything up: an invoice is settled when the payee's invoice end names a receipt that answers it and meets its amount, and otherwise it is not settled; there is nothing between. When a payment went to a pointer the owner later disowned, Money states the two facts, the payment and the disowning, and decides nothing between them: that is a dispute for people.

The chapter was written without reading the current one, from the frame, the four chapters before it, the ledger and the current chapter's field tables as data. Two fresh readers then compared it with the current chapter, describing and never quoting; what the current chapter held and no decision had dropped went back in, written fresh; what a decision dropped stayed out. A third fresh reader, given only the new document, answered five questions. A script checked the text.

## What the chapter holds

- **§1 Purpose**: what the part gives, that it holds no state and passes nothing to anyone new, what it reads of each other part, and that of what rests on an agreement it answers shown.
- **§2 Definitions**: payee, payer, rail, rail Module, request rail and push rail, proof, purpose, payment cMIP, the rail's four words, payment, unit, amount, entry, payee pointer and flow, vault and two pots, routing declaration, custody declaration, invoice, receipt, invoice end, closes, closed, refund route, trusted party; settled and not settled left to the frame.
- **§3 The data**: the conventions (four types, three declarations, no tag, the forms `amount` and `rail` in CDDL with the vault entry and `paid` described, the chain this part reads, the kind line, the route to a text, the chain line, matched lines); the four field tables from the data; the header lines M1 to M4 and the comparison a client shows beside who is paid.
- **§4 The validity rules**: seventeen, under the current chapter's numbers and headings, in four groups (who is paid, the payment, the close, the client), then the answers paragraph listing every answer word by case.
- **§5 The tasks**: 6 Payment through the rail Module's field 5; 16 Routing through the routing declaration, the flow by default; 17 Custody through the custody declaration.
- **§6 Open technical parameters**: the fingerprint, type numbers, keys and kinds, the two forms left to the encoding, the payment commitment, proof and source formats, the unit's name, the custody default, no bound.

## Rules by number

| rule | heading | what it decides |
| --- | --- | --- |
| 1 | The pointer that counts | the latest of an unbroken, unforked chain, as shown; a fork and its resolution by rotation; a left-out or disowned pointer never counts |
| 2 | The two pots change with different keys | flow by signing key, vault and declarations by chain key; one pot where no vault; the bare bake; stated cost of a stolen signing key; included commentary |
| 3 | Which pot: the receiver's to say | the routing answer, the flow by default; client conformance on paying where it says |
| 4 | For an agreement | the four acts may carry `for`; Agreements decides whether it counts, this part shows; an agreement's landing is its own rules' |
| 5 | The payee accepts its rails | the three conditions, invalid for (a), not valid for (b) and (c); not shown where the order is not held; two facts for a disowned pointer or entry; custody through task 17 |
| 6 | The payment cMIP is the rail Module's | field 5; unchecked where not implemented |
| 7 | Who signs an invoice | the payee; invalid otherwise; for an agreement, shown |
| 8 | An invoice binds nobody | MUST NOT read as owed; shown of `serves`; client shows M3 |
| 9 | Checked by the rail Module's rule | the four words and their reading; the amount is the Module's; no amount or no entry, no rail Module; client treats none valid but on valid |
| 10 | A trusted party, named | a rail with no checkable proof may rest on one; named with the answer |
| 11 | Who brings a receipt in | payee or payer; one payment, one count; disagreements decided element by element; stated cost |
| 12 | What a receipt carries of the payer | nothing; the payer is `to`; sealing where the proof needs identifying data; stated cost on push rails |
| 13 | A payment names what it answers | `answers` only; one invoice at most; two knots and no cMIP |
| 14 | Who closes an invoice | the invoice's signer; closes whole; closed and not settled; two ends a fork |
| 15 | Settled or not settled | the one condition; no sums; one answer per end; computed, never written |
| 16 | The refund route | counted in the payer's receipt only; read as the payer's own entry; owed back is Agreements' |
| 17 | Client conformance | the two SHOULDs of the current chapter |

## Where the ledger is silent

Each marked "(open: the lead)" in the text; the chapter writes the least.

1. **No custody declaration, and a receipt to a vault entry the chain has since replaced** (rule 5, task 17, §6): the socket asks nothing, both facts are stated, nothing is decided.
2. **The Module's word invalid** (rule 9): the proof does not hold and the receipt counts for nothing; the answer word for the receipt is not given. The current chapter, as described, gave none either.

## Stops

Where the bare minimum would have changed what a rule decides with no decision, the first draft was put back to the current chapter's decision at the restore. Named, so the lead sees them:

1. **The forms.** The first draft fixed `amount` as value then unit, `rail`'s address as any, and gave CDDL forms to the vault entry and to `paid`; the current chapter has unit then value, a byte string, and leaves the entry's form to the encoding. All four are the current chapter's again; `paid` is described and left to the encoding as the entry is.
2. **Answer words.** A rail mismatch is invalid, a wrong invoice signer invalid, a receipt to an entry other than the routing answer's not valid, an invoice end naming a receipt not held leaves the invoice not settled, two invoice ends give one answer each beside the fork: all as the current chapter has them, the first draft's not valid, shown or not shown, unchecked and "settled where either settles" undone.
3. **The pointer's signer.** The first draft had a verifier check that a payee pointer's `payee` is its signer, not valid otherwise; the current chapter has no such check. Removed; asked below.
4. **Client conformance in rules 3 and 8** had no strength word in the current chapter; the three kinds of sentence want one, so both are MUST. Asked below.
5. **Rule 8** reads "MUST NOT read an invoice as owed", where the current chapter said it is never Money's; the dry form, the same decision.
6. **The included commentary of rule 2** is kept, as the current chapter had it, with "compromised" for the key and no term.
7. **Fields 5, 11 and 13** of a rail Module's specification are named as the current chapter names them, so Development's citations land; Development's rewrite must keep the numbers or change Money's.
8. **Anchoring** is out of rule 5 and of task 17's inputs, by the decision of 17 December; the stranger reads the frame's line on anchoring as if it forbade a rail's proof to order a payment. Named below.

## The two compares

**The first** (`docs/mir/next/compare-money.md`): rules by number, 1 SAME, 2 STRONGER, 14 CHANGED, none missing as a row, none added as a row; about 60 checks of the current chapter not found in the first draft, about 30 checks in the draft not in the current chapter; 40 citations, 26 landing, 1 on another number, 9 not landing, 4 in part. The restore put back every check it listed except what a decision dropped: anchoring (17 December), and the trust table's column (14 December, item 11, now in the companion).

**The second** (`docs/mir/next/compare-money-2.md`): 4 SAME, 8 STRONGER, 5 CHANGED, none weaker, missing or added as a row; 24 items of the current chapter not found, 22 of the new not in the current, 9 differences of answer word or strength, 11 internal inconsistencies; 39 citations, 37 landing in full, 1 not landing, 2 in part. After it, what needed no choice was put right: the purpose defined, the request rail disqualified where either bound element is missing, the unit named by Development's act, "not a Money act" as the current chapter had it, the pull rail, "signed for one `payee`", the commentary labelled and whole, the vault read from the declaration in effect, a disowned entry beside a disowned pointer, condition (b) reading the payee from the pointer, the not shown case naming the rotation's change, "a person's mind", the Module's invalid, the amount the Module's, rule 11 element by element, rule 12's trigger, rule 13's closing note, rule 14 "closes nothing" without an added answer, settled as shown, the not-held receipt leaving the invoice not settled, rule 16's MAY, the M2, M3 and M4 rows, the §5 closing sentence on fresh addresses and the party's signature, the unchecked of tasks 16 and 17 in the rules and the answers paragraph, and the answers paragraph itself.

**What remains different from the current chapter, each with why:**

- Anchoring as an input to task 17 and as what would show a payment's order (rule 5): dropped by the decision of 17 December, Money reads the rail's proof only.
- The trust column of the task table: to the companion, by the 14 December reading, item 11.
- STRONGER verdicts: the current chapter's checks written with MUST, MUST NOT or MAY where it had none, as the three kinds of sentence require; the decisions are the same.
- The current chapter's §4.1 to §4.5 numbering: the groups are headed and not numbered, as Identity, Text and Envelopes have them; Identity's citation of Money §4.1 in the current MIR lands on rule 2, and the new Identity cites "the flow (Money)".
- The answers paragraph and the unchecked cases of tasks 16 and 17, the chain-act form of `paid`'s vault case, "no payer in MOR", the knot reading of the tie to Agreements, the fields with no line: additions of form, no new decision.
- The two items asked below (the pointer's signer; the strength of client conformance in rules 3 and 8).

## Citations from other chapters

- In the new MIR (`docs/mir/next/MIR.md`): the frame's §5 (settled and not settled; value moved only on a receipt), §6 (task 6 through the rail Module's field 5), §7 (an amount in Money's terms), §9 (the key of `text`); Identity's rule 13 (the flow); Envelopes' §2 (the bare bake, Money rule 2), rule 23 (not written: Money, rule 2) and its "where a payment lands is Money's". All land: 7 of 7.
- In the current MIR, by the compare's count: 39 rows, 37 landing in full, 1 not landing by section number (Identity's §4.1, content in rule 2), 2 in part (Development's line on the purpose, now defined in §2; Development's "no conversion" cited to §1, found in rule 15).

## The stranger's five answers

The file: `docs/mir/next/stranger-money.md`.

1. An invoice asks for an amount and is signed by the payee or one acting for the payee agreement; a receipt states a payment with the rail's proof and is signed by whoever brings the proof in; an invoice end closes one invoice, naming the receipt that settled it or none, signed by the invoice's signer. Right.
2. The latest of an unbroken, unforked chain counts; a left-out or disowned pointer never counts; the two pots are the flow, by the signing key, and the vault, by the chain key. Right. It could not tell whether, after a disowning, the previous version counts again: Identity's rotation keeps or leaves out, and the chapter does not restate it.
3. Settled where the payee's invoice end names a receipt valid under rules 5, 9 and 11, answering the invoice and meeting its amount in its unit; otherwise not settled; computed by every verifier, carried by no act. Right.
4. Both facts stated, the receipt not answered not valid for the disowning, the invoice not settled without the payee's end, the dispute left to people; it noted that "disputed" is Agreements' and that chapter is not in the document. Right.
5. Least understood, as of the chapter before the second fixes: the custody sentence of rule 5 ("count", "both facts"); the disowned-pointer sentence of rule 5 against rule 1; "the payer's routing cMIP" in rule 16 where task 16 is the payee's; "purpose" undefined in rule 11; the Module's invalid unread in rule 9. The last two are fixed; the first three stand as the current chapter had them, and are asked below.

Its section 6, apparent contradictions: a rail's proof ordering a payment against the frame's line that order against outside records is read through an anchoring (asked below); invalid for condition (a) from a Module's answer, where the frame allows a layer's check to say invalid (no contradiction; named); rule 1 against rule 5 on a disowned pointer (reworded: rule 1 now says the pointer never counts and sends the receipt to rule 5); the document ending after Money (the chapters to come).

## The check

`docs/mir/next/check-money.py`, from the Envelopes check with Money's words: all PASS. No line ends in a space; no "clock", "time", "MICS", "MIP", "Control", "obligation", "anchoring" or "anchored" in Money; no key, onion address, port, URL, at-sign or bech32 word; no git author token; only `docs/mir/next/` touched; no bold term of Money defined twice across the five chapters (six convention labels were renamed so as not to repeat Envelopes'; "Included commentary" is the frame's label, excepted); the 901 lines before Money unchanged against main.

## For the codemeister

Left open in the text, each named:

- **Numbers**: the type numbers of the four types; the keys of their fields, `text` among them; the kinds of the vault, the routing declaration and the custody declaration in the declarations slot.
- **Keys**: the fingerprint `MONEY`, fixed at the freeze.
- **Forms**: the vault entry's form and the form of `paid`, described in §3 and left to the encoding; the payment commitment, the payment cMIP's; rail proof formats and vault source formats, each rail Module's.
- **Read from Development**: a rail Module's specification's fields 5, 11 and 13; the unit's specification as the act of Development that publishes it.
- **The default with no custody declaration**: both facts stated (open: the lead).
- **The Module's word invalid**: the receipt counts for nothing; its answer word open (open: the lead).

## Questions for the MOR lead

One batch. Each with the session's lean and the principle line that settles it.

1. **A payee pointer whose `payee` is not its signer, and carries no `for`.** The current chapter checks nothing; the field table says the signer. Lean: a check, invalid, as rule 7 has it for an invoice. "Whatever the verifier can do alone is always best."
2. **Client conformance in rules 3 and 8** had no strength word; the chapter writes MUST. Lean: MUST, since a payer's client that pays elsewhere defeats rule 5 (c). "Are you creating rules for exceptions that are covered by logic?" settles it the other way if the lead reads rule 5 as enough.
3. **No custody declaration.** Lean: both facts stated and nothing decided, as rule 5 does for a disowned pointer, the identity having declared no cMIP. "MOR stops at what it can compute" (11 December).
4. **The Module's invalid.** Lean: not valid, the proof being the rail's and not the receipt's own bytes, and the receipt shown with the Module's word. The frame's §5 on invalid.
5. **Rule 16's "the payer's routing cMIP"**: the current chapter's words; task 16 is asked through the payee's declaration, and a refund reverses the roles. Lean: keep, saying once that for a refund the payer stands as payee of the refund. "Protect the unknown parties."
6. **A rail's proof ordering a payment against a rotation** (rule 5, task 17) beside the frame's line that order against a record outside MOR is read through an anchoring, Agreements' alone. Lean: the frame's line names anchoring; a rail's proof is a Module's answer under task 6, not an anchoring, and the decision of 17 December has Money read it; one clause in the frame or in rule 5 saying so would close the stranger's reading. "simple rulebook becomes complicated if cMIP ends up in it" argues for saying it once in the frame.
7. **Fields 5, 11 and 13** named in Money: keep the numbers, or have Development's rewrite name them and Money cite Development without numbers. Lean: keep until Development is rewritten, then settle in one place.

Set apart, for Nobody, allegedly, no lean:

- Whether the two included commentaries of rule 2 stay in a dry MIR, or go to the companion with the reasons.
- Whether "closes nothing" for an invoice end by a stranger to the invoice is enough, or every such act needs one of the frame's answer words.

## The counts

| what | count |
| --- | --- |
| lines of the chapter | 181 |
| words | 7436 |
| rules | 17 |
| MUST | 20 |
| MUST NOT | 5 |
| SHOULD | 2 |
| MAY | 7 |
| client conformance labels | 5 |
| open: the lead | 4 places, 2 items |
| bold terms in Money | 51 |
| bold terms across the five chapters | 289 distinct |

## The hash

`sha256sum docs/mir/next/MIR.md`, run last:

```
eabfc3a5cdb8a977fc42a5598931087b6b2e1a5b5fa4f5a9dfc4f3a6a8ee7587
```
