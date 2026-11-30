# Money, draft 15: the report

*The scribe's session MO1, 30 November 2026, on branch `claude/money-draft-15-udhm0j` from main at 1499aac. For Nobody, allegedly, and the MOR lead. A record of work: nothing in it is a decision. Draft 14 stays LATEST by `spec/README.md`; nothing is merged until Nobody, allegedly, and the MOR lead have read it. Every reading not quoted from him is the MOR lead's (the ground, `docs/lead/notes/2026-11-29-ground-for-the-money-redraft.md`) or the scribe's, marked so.*

## In plain words

Draft 14 had become a book of debts, sums, routes and collectives. Draft 15 brings Money back to three statements on any payment rail: an **invoice** that says "pay this"; a **receipt**, a payment that happened, brought in from the rail by whoever paid or received; and an **invoice end**, which closes an invoice, naming the receipt that settled it or none. An invoice is settled or not settled; an invoice alone binds nobody, and why anyone should pay it sits in an agreement or in a person's mind. The two pots stay, each changed by its own key, with a new socket, the routing task, for what goes where. Everything else left: to cMIPs for Dubsar (custody, routing, split, conversion), to Agreements, to the companion, or deleted.

## What draft 15 changed

- **Draft 14's 29 rules** (scribe's count, by the companion's table 2.1): **kept** in some form, 15 (rules 1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 20); **moved**, 11 (3, 17, 18, 21, 23, 24, 25, 26, 27, 28, 29); **deleted**, 3 (15, 19, 22). Draft 15 has 17 rules, numbered afresh.
- **Act types:** six become four. Payee pointer kept; obligation turned round into the invoice; receipt and claim become the receipt; creditor's release widened into the invoice end; price tag deleted. The clock declaration goes; a routing declaration comes.
- **Fields of draft 14** (the companion, table 2.3, counted field by field): 43; kept or renamed 22; moved 5 (the vault's limit, the clock, receipt 6 and 7, claim 10); deleted 12; listed 4 (receipt 8, claim 5, claim key 8, release 1).
- **Sizes:** draft 14, `wc -l` 674, `wc -w` 14519; draft 15, `wc -l` 271, `wc -w` 4134.

## What left Money, and where

| What | Where it went |
| --- | --- |
| The price tag (type 5) and the purchase version | deleted; the price is Terms' `amount` (Agreements) |
| Rule 3, vault limits; `limit` in the vault entry | the routing cMIP (task 16), its parameters (Dubsar) |
| Rule 15's states and sums | deleted; settled or not settled (rule 15) |
| Rule 16, the creditor's release | the invoice end (rules 14, 15) |
| Rule 17's walk; its refund limit | the custody cMIP; the routing cMIP (Dubsar) |
| Rule 18's rail kinds and what a proof binds | the definitions, kept |
| Rule 21, payouts net of fees; batches | the split cMIP (Dubsar) |
| Rules 24 to 28, the routes | an agreement a conversion service offers, under the conversion cMIP (task 7); Money keeps the knot (Dubsar) |
| Rule 29 and the clock declaration | the custody cMIP, named in the chain key's slot (Dubsar) |
| Every collective line | deleted (collectives are cMIPs') |
| "Judged both ways" (rules 8, 12) | deleted |
| The referral field (claim 6); rule 20's referrals | deleted |
| Grant keys (rule 7) | `for` and `under` (rule 4), judged by Agreements |
| Rule 22, no fees for specifications | deleted (Development rule 14) |
| Rule 23, attention; the reasoning list | the companion |
| "Debt", "credit", "gift", "tip" as core terms | deleted |

## For the Dubsar Suite

Eight items:

1. **DubPay's stand-ins** (Dubsar's repository, pull request 1, report section 11, at 8971f71): S3, S4, S5 and S14, marked against a Credit act, and S8, S10, S12, S13 and S15, to reread against invoice, receipt and invoice end.
2. **DubLaw's E** (MOR #457), **H** (#477) and **I** (#478): the same reread.
3. **The vow marketplace**, held until this redraft: it can be read against draft 15.
4. **The investigation of how an agreement gives each taker an invoice:** draft 15 leaves room by rule 4 (an invoice made for an agreement, under its Terms); who issues an invoice for each part of a payment in parts is the agreement's (the stranger's fifth sentence).
5. **The custody cMIP:** rule 29's good faith, rule 17's walk, named in the chain key's slot.
6. **The routing cMIP** (task 16): rule 3's limits and fail closed, the refund route's limit; it reads only bytes the payer sees.
7. **The split cMIP:** payouts, each an invoice of its own for the agreement; the knot to what came in; fees; batches.
8. **The conversion cMIP** (task 7): routes as invoices and receipts of their own.

## For Agreements

Five items:

1. Draft 26's 5.9.2, "the payment matches the Terms (Money, §2)", points at a Money rule that does not exist and cannot: Money reads nothing above it. In draft 15 the knot is the receipt's `answers` and the invoice's `serves` (rule 13); the match is Agreements' to state, in Money's form.
2. **The receiver:** an agreement's own pointer, made for it by `for` and `under` (rule 4), once the MICS has the common fields; draft 26's `receiver` key 10 left with no rule.
3. **`settlement`** (§4.3, 5.9.1) names a receipt.
4. **K1's stand-in exception (b)** for payment-side cMIPs ends: the payment cMIP is named by the rail Module in the receiver's pointer or vault (rule 6).
5. Draft 26's §2 cites "Money, draft 14" and names a unit "by fingerprint"; draft 15 names a unit by its Text act's id.

## For the header

1. **M1 `receiver`:** draft 15's fields are the payee pointer's `payee`, the invoice's `payee`, and the receipt's `paid` (the pointer it names); the invoice end names none.
2. **M2 `refund route`:** the receipt's `refund route`, counted only in a receipt the payer brings in (rule 16). The "pipeline's side" field the header asks for is not in draft 15 (the ground does not give it).
3. **A6 `amount`:** the invoice's and the receipt's `amount`.
4. **C5 `chain`:** the chain's fields for Money become the receipt's `answers`, the invoice's `serves`, the invoice end's `closes` and `settled by`; the price tag row goes.
5. **The routes table:** the invoice through `serves`; where absent, none (listed, question 12); the receipt through `answers`; the invoice end through `closes`; the payee pointer, none today, as before.
6. **"No line":** the invoice's `to` is "whom an act is addressed to", which takes no line; the payer and the version a purchase names have no field in draft 15.

**Its eight "must add" rows for Money** (companion, section 4), against draft 15: the payee pointer's text field, not added (question 12); a route for an obligation whose field 4 is absent, now the invoice with no `serves`, not added (question 12); `fulfils` naming the Terms it read, written as rule 13's knot; the field naming who receives for Terms, written as rule 4's agreement pointer; a refund route on the pipeline's side, not added; the price tag's route, gone with the tag; the vault's grammar, given to the routing cMIP (task 16); its acts' routes and how a verifier answers an act that reaches none, not written (question 12).

## For the MICS

Three items:

1. **`for` and `under` as common fields** of every layer, so that an agreement can hold a pointer and issue and close invoices (rule 4); draft 15 writes them as Money's own until then.
2. **The routes:** how a verifier answers a Money act whose fields reach no text.
3. **The core's answer words** draft 15 uses beyond the rail's four (valid, shown, as shown, fork): one place for their meaning.

## What waits on the codemeister

Five items: the keys of the three statements and of the payee pointer; A6's key (DubPay's 6); the routing task's number, 16, the next free in Development's table, to confirm; the routing declaration's kind in the declarations slot, and whether the clock's kind 1 is retired never reused; the vault entry's form without its limit.

## What needs a choice

**For the MOR lead, one batch, each with the scribe's lean.**

1. **Rule 11, the amount.** Draft 14's "the greater amount counts as received until the receiver signs a receipt matching the payment" is replaced by "the amount received is the one the rail Module's answer states", from draft 14's rule 8. *Lean:* keep, since the proof decides.
2. **An invoice end naming a receipt that does not meet** (scenario 3.5): does it close the invoice, not settled? *Lean:* yes, it closes it, not settled: a new act, and "settled or not".
3. **Two invoice ends for one invoice.** *Lean:* a fork, shown, as two pointers naming one predecessor.
4. **One rail payment answering several invoices** (draft 14's batch). *Lean:* one receipt answers one invoice; several from one payment are the split cMIP's, by its own rules.
5. **Claim field 5, the receipt it disagrees with.** *Lean:* deleted; one payment, one count finds the disagreement.
6. **Release field 1, what was taken instead.** *Lean:* deleted; an agreement for it names the invoice end.
7. **The refund route and rule 5's third condition** (the stranger's fourth sentence): a refund route is no entry rule 3 gives. *Lean:* the third condition does not apply to it; any bound on it is the routing cMIP's.
8. **Rule 22, no fees for specifications.** *Lean:* deleted; Development rule 14 holds it.
9. **Fresh rule numbers** in draft 15, draft 14's retired rule 19 not carried. *Lean:* fresh, a new text; the companion maps every old number.
10. **An agreement's pointer** with no vault and no routing declaration (rule 4's last line). *Lean:* as written, the ground's reading.
11. **A Money-only client's answer** on an act made for an agreement: "shown", naming what it is for and under. *Lean:* keep, the core's word.
12. **Text routes:** the payee pointer, and an invoice with no `serves`, find no text (the ledger's "Every act links to a text", the header's routes). *Lean:* a field naming its text, by act id, on both, written with the MICS's common fields.
13. **The unit by its Text act's id** against Development draft 12's unit by spec hash (kind 2). *Lean:* Development's rewrite.
14. **Two of the ground's quotations are not in the ledger word for word:** "In money, what is mine is mine" (the ledger: "In money debt to me is mine and only mine", "The duo, not the trio", 19 November) and "Remember, we provide the sockets used to build solutions atop." (not found). Draft 15 and its companion quote neither. *Lean:* the lead corrects the ground.

**For Nobody, allegedly: none.** His principles answer each question above: "Are you creating rules for exceptions that are covered by logic?" and "It”s often my reply “use the core differently then." (2, 3, 4, 7); "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it" (4, 6, 8); "In agreements, everything is a cMIP. Never to be used bare" (10, 11).

## The check

By script (kept in the scratchpad, outside the repository), on the final files:

1. Every rule of draft 15 it cites exists: **pass** (17 rules, 17 cited).
2. Every rule of other texts cited exists at the version named (Identity 16, Envelopes 12, Text 11, Development 12, Agreements draft 26 at 6e9f0723, the header at 96bd525e): **pass** (46 citations). Every one of draft 14's 29 rules has an entry in the companion: **pass**.
3. Every field of draft 14 kept, moved or listed: **pass**.
4. No "debt", "credit", "gift", "tip", "Owed", "Ended" or "Credit" in draft 15: **pass**, 0 uses. In the companion, 23 uses, every one inside a quotation of him, a ledger entry's title, draft 14's own wording, or the line saying they are no core terms.
5. His words against the ledger, typos included: **pass** for every quotation of him (the typos "adresss", "wathever", "MOr", "It”s", "it’s always a cMIP" kept). Quotations not found anywhere, each the scribe's and no quotation: draft 15's own example "Agreements, §5.6" in "How to read"; the companion's mark "(header to add)"; this report's section title "What needs a choice", named in the companion.
6. Nothing forbidden (no key, signing word, address, port, access detail, URL, email, personal name or nickname; no line ends in a space): **pass**.
7. Only `docs/money-redraft/` touched; `spec/MIR-money-draft-14.md` and `spec/README.md` untouched: **pass**.

**The standing check** (his "please, use my language, it was precise for a reason, to avoid falling in traps..." and "core speaks core"). Read: every bold term, field name and answer word of draft 15. His words, now core terms: invoice, receipt, invoice end, settled, not settled, "pay this". The core's: valid, invalid, pending, unknown (the rail's four), shown, as shown, fork, pointer, flow, vault, rail, rail Module, unit, amount, task, cMIP. **Human words left as core terms**, listed: *payee* and *payer* (draft 14's, the sides of a payment); *refund route* (the header's M2) and "money owed back" in rule 16; *closes* and "a close without a transaction" (his "close the invoice", 06:31, the scribe's noun); the fields `serves`, `answers`, `paid`, `to`. None reads as a human word for what acts amount to; each is listed for the lead.

**The stranger** (a subagent given draft 15 alone, no ledger, no prompt):

1. *What Money is:* three statements the same on every rail; an invoice settled or not settled, as shown; where a payment lands, the flow, the vault and a routing cMIP; rails used through Modules that check the proof and name the payment cMIP; Money does no sums, binds nobody and reads no agreement.
2. *An invoice for 100 paid in two receipts of 50:* not settled; two receipts never add up; parts are several invoices.
3. *Two receipts that disagree:* rule 5 first; then the proof decides what field 13 binds, the payer's receipt the rest, the entry paid an unbound payee, the Module's answer the amount.
4. *Where an agreement's price meets an invoice:* only by reference, `serves` and `answers`; whether the invoice matches the Terms the text does not say, being the agreement layer's.

Its five sentences understood least, and what was done: rule 1's "settled by that rotation", a clash with an invoice settled (reworded, no choice); "purpose" undefined (defined in the rail Module's definition as what the payment answers, its invoice); rule 11's unbound payee (split into two bullets, as draft 14 read it); rule 16 and rule 5's third condition (listed, question 7); who issues part invoices (for the Dubsar Suite, item 4). Its note that "pull rail" is not a term: "a pull rail" added beside the request rail.

## The counts

Draft 14: 29 rules, 6 act types, 43 fields. Draft 15: 17 rules, 4 act types and one declaration, 3 tasks (6, 7, 16). Moved or deleted, 14 rules. Lists: the Dubsar Suite 8, Agreements 5, the header 6 and the eight "must add" rows, the MICS 3, the codemeister 5; questions for the MOR lead 14; for him 0. Commits: 4 before this report.

## The hashes

Of `docs/money-redraft/MIR-money-draft-15.md`, computed last, after every other edit of it:

- **E2's tagged hash**, by the core library's `Spec::mir_file_hash` (`tagged_hash("MOR/spec", content)`), run from a scratch crate on the file: `155a8f84516981f39f87d3ff149a27d4d1d3dbb4360c384095aff0f861ccc267`. No Money encoding names a constant for draft 15 (encoding 3's `SPEC_DRAFT_26` is Agreements'); the library's tag is the one every MIR takes. The same binary gives draft 14 `ba4b3d32832f73a541bccd8a2fe387d95837ecbf2079155f70b715123faa6a2c`.
- **The plain sha256**, `sha256sum MIR-money-draft-15.md`: `1994a93f66961900f325705f6364aa5c5e2b25b1207d7a6e85b6948e811c4452`.
