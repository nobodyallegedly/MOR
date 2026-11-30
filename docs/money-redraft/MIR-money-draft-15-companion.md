# Money, draft 15: the companion

*The scribe's session MO1, 30 November 2026. Beside `MIR-money-draft-15.md`, which holds the rules; this file holds the reasoning that left the MIR, where each rule and field of draft 14 went, and seven scenarios walked on draft 15. A record of work and a proposal, the scribe's: nothing in it is decided. Words quoted from Nobody, allegedly, are quoted from `docs/decisions.md`; every reading not quoted from him is the MOR lead's (from `docs/lead/notes/2026-11-29-ground-for-the-money-redraft.md`, "the ground"), to check, or the scribe's, marked so. No verifier reads this file.*

## 1. The reasoning that left the MIR

Each entry: the reasoning, then its source.

- **Three statements, on any rail.** A pull rail makes a request for a transaction; a push rail makes a confirmed transaction. MOR still asks "pay this" on both, and brings the rail's confirmation back in. So: an invoice, a receipt, an invoice end. *Source:* "Invoices and receipts" (30 November, 06:03–06:31): "So, we have acts that request transactions, no matter the rail. MOR still asks: pay this even to the push rails. Then we have the confirmation of a transaction translated from the rail back into MOR." and "It still has three statements, invoice, invoice end, receipt."
- **A receipt never closes an invoice by itself.** A receipt does not always match an invoice; where it does, the invoice end closes it, and an invoice may also be closed with no transaction. *Source:* the same entry, 06:28–06:31: "I think it should. Receipt is not always matching an invoice, so the case where it does we need the Ended act to close the invoice. Also, the invoice could end without a transaction, a cancellation for example". (His "Ended act" is read as the invoice end, the ground's decision 1.)
- **An invoice binds nobody.** Owing comes from what the payer agreed to; a client can show what the payer agreed to and what not, by whether the invoice serves an act the payer signed (rule 8). *Source:* the same entry: "Exactly, the obligation sits in the agreement layer."; "I mean someone could adresss me an invoice for 1M USD, I have no reason to pay it if it sits alone"; "True, it can track what I agreed to and what I did not agree to. Nice".
- **The Terms' price is not the invoice.** An open offer is an agreement offered to unknown parties; Money sees invoices only; how an agreement gives each taker an invoice is Dubsar's investigation, and draft 15 leaves room for it (an invoice made for an agreement, rule 4). *Source:* the same entry, 06:38–07:02: "From a money layer point of view, no it is not the invoice. It is a condition that points to or creates one I believe".
- **Money does no sums.** An invoice is settled or not settled whole; parts are several invoices; a payment below its invoice settles nothing; a good rail refuses it before money moves. *Source:* "Parts of a debt are several debts" (29 November, 20:29–20:47): "It really means multiple debts masquerading as one"; "Yes, a good rail would simply refuse the transaction."; "I think it is best, the module contributes to it, but so does what happens outside of Mor". Read in his labels of 30 November (the ground's decision 4).
- **What is paid to someone stays theirs.** Nothing passes inside Money; anything that moves, moves through agreements. *Source:* "The duo, not the trio" (19 November): "Yea, the duo. MOR can still find ways for debt to move around, but via agreements. In money debt to me is mine and only mine". (The ground's decision 9 gives it as "In money, what is mine is mine", the lead's wording; the ledger's is above.)
- **The two pots, and the user's grammar.** The flow changes with the signing key, the vault with the chain key; what goes where is the user's, by a cMIP: the routing task (rule 3, task 16). *Source:* "The header's lines, one by one" (29 November): "Yes, let’s keep the pots, with their two keys. What goes where is decided by the user. So, that part needs to become grammar for the cMIP that will rule it."
- **Where a payment lands is the receiver's.** The payer's client works the entry out before paying, from the receiver's declared routing, on push and pull rails alike. *Source:* "Credit and debt: Money forgot credit" (29 November, 21:13–21:14), the MOR lead agreeing with DubWeb; he: "Agreed. Those Dubs are handy, their bias is that they were born on MOR living it".
- **Giving without being named skips MOR.** The payer reads the receiver's pointer on MOR and pays on the rail, signing nothing; a receipt answering no invoice is shown (rule 13). *Source:* "A credit shows; an unnamed giving skips MOR" (29 November, 21:16–21:21): "The best way to give it without signing: skip MOR, straight to wathever payment rail. Only use MOr to fetch the info for the payment". The ledger's "I think that the credit should show, with nothing attached to it." is read, in his labels of 30 November, as a receipt answering no invoice (the lead's reading, "Invoices and receipts", to check).
- **One receipt, every rail.** *Rails come and go; the core must outlive them. Only the rail's proof differs, checked by its Module's rule.* *Source:* draft 14, "Reasoning", "One receipt, every rail".
- **Rails are Modules under one payment cMIP, named by the Module.** *If each rail were a cMIP, every agreement would be confined to one rail. The rail Module in the receiver's pointer or vault names its payment cMIP (its field 5), so no Terms and no invoice name one.* *Source:* draft 14, "Rails are Modules under one payment cMIP"; the ground, "The form": "The payment cMIP is named by the rail Module in the receiver's pointer or vault, the Module's specification naming it; no new field."
- **Honest about fiat.** *Card and bank rails cannot give proofs anyone can check; the answer names the trusted party.* *Source:* draft 14, "Honest about fiat".
- **Double entry, now two receipts.** *The receiver benefits from silence; a payer's receipt is the other half, on equal footing. Hiding income needs the payer's silence or collusion.* *Source:* draft 14, "Double entry"; the ground, "Receipt": "signed by whoever brings it in, the receiver or the payer; either is evidence on equal footing, and where two disagree, the proof decides what its Module says it binds."
- **What a receipt carries of the payer.** *The proof, and nothing more; a link to the payer's identity is the payer's own act.* *Source:* the ground, "What a receipt carries of the payer". Draft 14's "anonymity on MOR is a fresh identity" (its "A refund goes to the payer named") stays as a way, the payer's choice: a fresh identity hosted by itself (Identity rule 4).
- **A refund route is the payer's.** *On Lightning the payee and every node learn the preimage, so "whoever presents the proof" could be anyone; only a receipt the payer brings in says where money owed back goes.* *Source:* draft 14, "A refund goes to the payer named, not to a proof"; claim key 7.
- **One name per unit.** *A satoshi is a satoshi on every rail; a regtest satoshi is not a satoshi.* Now named by its Text act's id. *Source:* draft 14, "One name per unit"; "A specification is a Text act, named by its id" (27 November, 14:47–14:52); the ground, "The form".
- **The owner is told what cannot arrive.** *A failed payment leaves no act; the owner's client and the payer's wallet tell the owner through the inbox.* *Source:* draft 14, "The owner is told what the vault refuses".
- **Private by default; payments, not attention.** *Receipts are acts like any other, locked, disclosed as far as their signer chooses. Rewards attach to settlements, never to attention.* *Source:* draft 14, "Private by default", "Payments, not attention", and its rule 23.
- **A rail's costs, stated.** *A Lightning rail Module names the payee's node: a public node exposes its channels, may expose its network address, and links identities that share it.* *Source:* draft 14, "A rail's costs, stated".

## 2. What left Money on 30 November, and where it went

Each entry: draft 14's rule or line; where it went (draft 15's rule, a cMIP for Dubsar, Agreements, the MICS, this companion, or deleted); the source. Entries marked **listed** wait on a choice, in the report's "What needs a choice".

### 2.1 Rules

| Draft 14 | Where it went | Source |
| --- | --- | --- |
| Rule 1, the pointer that counts | kept: rule 1; "contested" read as **fork** | the ground, "Words" |
| Rule 2, two keys | kept: rule 2 | the ground, decision 8 |
| Rule 3, vault limits per unit, fail closed | a cMIP for Dubsar: the routing cMIP (task 16), its parameters; `limit` leaves the vault entry | the ground, "The form" |
| Rule 4, the payee decides its rails | kept: rules 5 and 6; its collective exception deleted (every collective line); "An agreement names its payment cMIP" replaced by rule 6; its refund paragraph: rule 16; its italic: this companion | the ground, "The form", "What goes" |
| Rule 5, undeliverable payments | kept as rule 17's third bullet; how long, and any redirection: Agreements | the ground's test |
| Rule 6, the owner informed | "No clock": the custody cMIP; "Before signing" and "Spontaneous payers": rule 17; "Debts": deleted | the ground, "What goes" |
| Rule 7, signed by the parties | kept: rule 11 (own key; a specification never signs); grant keys: rule 4 (`for` and `under`), Agreements; the collective paragraph: deleted; a revoked grant's receipt: Agreements | the ground, "What goes"; Agreements draft 26, §5.6 |
| Rule 8, the rail Module's rule | kept: rule 9; "counts toward no purchase and no sale" deleted; "judged both ways": deleted | the ground, "What goes" |
| Rule 9, a trusted party | kept: rule 10 | |
| Rule 10, valid only when valid | kept: rule 9, its last sentence | |
| Rule 11, double entry | kept: rule 11, a claim now a receipt the payer brings in; "the greater amount counts" replaced by the amount the Module's answer states (**listed**); the gift sentence: deleted, read as rule 13; the fresh identity: this companion | the ground, "Receipt"; decision 5 |
| Rule 12, one payment, one count | kept: rule 11's "One payment, one count"; "Where the rail's answer is not held." (judged both ways): deleted; batches and shares of one payment: the split cMIP (**listed**); one push payment to several holders: Agreements | the ground, "What goes" |
| Rule 13, a receiver is public | kept: rule 17's italic | |
| Rule 14, a sender is never required | kept: rule 12 | the ground, "What a receipt carries of the payer" |
| Rule 15, discharge and the states | deleted; settled or not settled: rule 15; whatever an agreement makes of an invoice: Agreements | the ground, "What goes"; decision 4 |
| Rule 16, the creditor's release | widened into the invoice end: rule 14; "To forgive part": this companion, as several invoices; a collective creditor: deleted | the ground, "Invoice end" |
| Rule 17, which pointer a debt is paid to | the walk: the custody cMIP; the refund rail's limit: the routing cMIP; its client conformance on citing the latest pointer: the custody cMIP | the ground, "What goes" |
| Rule 18, the price tag and a purchase | the tag and the purchase version: deleted, the price being Terms' `amount` (Agreements); the rail's kind and what its proof binds: the definitions; a stake transfer: Agreements; the re-uploader's stated cost: Envelopes rule 23, unchanged | decisions 3, 6, 8 |
| Rule 19, retired | stays retired; draft 15 numbers its rules afresh (**listed**) | |
| Rule 20, referrals; a Module's use | referrals: deleted; a Module's use: the tasks section (Development rule 15) | decision 8 |
| Rule 21, payouts net of fees | the split cMIP | DubPay's 4; the ground |
| Rule 22, no fees for specifications | deleted: Development rule 14 states fees (**listed**) | the ground's test |
| Rule 23, attention | this companion, section 1 | the ground's test |
| Rules 24 to 28, routes | an agreement a conversion service offers, under the conversion cMIP (task 7, kept); Money keeps the knot: each hop an invoice and a receipt answering it | the ground, "What goes" |
| Rule 29, good faith, and the clock declaration | the custody cMIP, named in the chain key's slot; a payer who paid the entry the receiver's chain showed has done right | the ground, "What goes" |

### 2.2 Words and other lines

| Draft 14 | Where it went |
| --- | --- |
| Purpose: "how a simple payment moves"; the conversion chain; "who owes whom" | rewritten on the three statements; routes to the conversion cMIP; "who owes whom" deleted |
| Purpose: "A payment to a work or a person, such as a tip" | deleted ("tip" no core term) |
| Dependencies: "Money never depends on Agreements"; a Money-only client | kept: "Agreements, read by nothing in this MIR" |
| Dependencies: a purchase judged by Agreements; an obligation's states unknown | deleted |
| Definitions: rail, payment cMIP, rail Module, unit, payee pointer, flow, vault | kept |
| Definitions: hop; route; conversion service; first payer | the conversion cMIP |
| Definitions: settlement receipt; payment claim | the receipt |
| Definitions: verification answer | the rail's four words |
| Definitions: batch | the split cMIP (**listed**) |
| Definitions: obligation | the invoice, turned round: signed by the one asking to be paid |
| Definitions: discharge | deleted |
| Definitions: creditor's release | the invoice end |
| Definitions: price tag; purchase | deleted; Agreements' `amount` |
| "On a push rail, a claim makes its signer the payer" and its stated cost | rule 12's stated cost |
| "A proof binding the purpose binds the payer the commitment names" | deleted: a receipt carries nothing more of the payer (rule 12) |
| Every collective line (rules 4, 7, 16, the pointer's format, "A Money-only wallet refuses to tip a bake naming a collective") | deleted; collectives are cMIPs' (Agreements draft 26, "Gone to cMIPs", what stands now) |
| "Judged both ways" (rules 8, 12) | deleted |
| The referral field | deleted |
| "Debt", "credit", "gift", "tip" as core terms | deleted |
| The reasoning list | this companion, section 1, where kept |
| The parameters: the payment commitment | kept, without the payer |
| The freeze scenarios (suite v37) | this companion, section 3; the suite's next version |

### 2.3 Fields

| Draft 14 | Where it went |
| --- | --- |
| Payee pointer 0, 1, 2, 3 | kept: `payee`, `version`, `previous`, `rails` |
| Vault entry: unit, rail-module, source | kept |
| Vault entry: limit | the routing cMIP's parameters |
| The clock (declaration kind 1) | the custody cMIP |
| Obligation 0, debtor | deleted: the invoice is signed by the payee; the payer, optional, in `to` |
| Obligation 1, creditor | `payee` |
| Obligation 2, amount | `amount` |
| Obligation 3, the creditor's pointer act | deleted (the ground, "Invoice") |
| Obligation 4, the agreement it arises from | `serves`: Terms or an assent |
| Receipt 0, rail; 1, proof; 4, amount | kept |
| Receipt 2, payer | deleted (rule 12) |
| Receipt 3, payee | `paid`, the entry paid, whose pointer names the payee |
| Receipt 5, fulfils | `answers`, an invoice only; every other act it could name: deleted, or Agreements |
| Receipt 6, previous hop; 7, forward | the conversion cMIP |
| Receipt 8, batch | the split cMIP (**listed**) |
| Receipt 9, purchase | deleted |
| Claim 0, 1, 3 | the receipt's `rail`, `proof`, `amount` |
| Claim 2, payee | `paid` |
| Claim 4, fulfils | `answers` |
| Claim 5, the receipt it disagrees with | not carried (**listed**) |
| Claim 6, referral | deleted |
| Claim 7, refund rail | `refund route` |
| Claim key 8, reserved | not carried; keys are the encoding's (**listed**) |
| Claim 9, purchase | deleted |
| Claim 10, previous hop | the conversion cMIP |
| Release 0, the obligation | `closes` |
| Release 1, what the creditor took instead | not carried; a deal for it is an agreement (**listed**) |
| Price tag 0 to 5 | deleted |

## 3. Scenarios walked on draft 15

Ids are letters in brackets; no hash, key or address. The header lines are the header section's (draft 1, `docs/header/header-section-draft-1.md` at 96bd525e): M1 `receiver`, M2 `refund route`, A6 `amount`, C4 `text`, C5 `chain`. Where a line rests on a field draft 15 gives and the header does not yet name, it is marked "(header to add)". All the scribe's.

### 3.1 A pull-rail invoice, settled

Ana sells Ben a file under Terms [T] with `amount` 5000 sat; Ben assents [S].

- **Statements.** Ana signs the invoice [I]: `payee` Ana, `amount` 5000 sat, `to` Ben, `serves` [S]. Ben pays on Lightning, the request carrying [I]. Ana brings in receipt [R]: `rail` the Lightning Module, `proof`, `amount` 5000 sat, `paid` Ana's flow pointer [P] and its rail, `answers` [I]. Ana signs the invoice end [E]: `closes` [I], `settled by` [R].
- **Rules.** Rule 7 (Ana signs [I]); rule 3 (no routing declared: the flow); rules 5 and 6 (the Module is the one [P] names; its field 5 names the payment cMIP); rule 9 (valid, 5000 sat moved); rule 13 ([R] names [I], [I] names [S], so the payment names the Terms it read); rule 15: settled, as shown.
- **What a client shows.** On [I]: M1 `receiver` Ana's `mid`; A6 `amount` 5000 and the unit's `mspec`; C4 `text` through [S] (header to add: `serves` as [I]'s route); Ben's client, by rule 8, shows [I] serves [S], an act Ben signed. On [R]: A6 5000; M1 from `paid` (header to add); C5 `chain` [I] (header to add: `answers`). On [E]: C5 [I] and [R] (header to add: `closes`, `settled by`).

### 3.2 A push-rail payment with no invoice: a receipt standing alone

Cy sends 2000 sat on-chain to the address Dee's vault entry gives.

- **Statements.** Cy brings in receipt [R]: `rail` the on-chain Module, `proof`, `amount` 2000 sat, `paid` Dee's vault declaration and entry. No `answers`.
- **Rules.** Rule 3 (Dee's routing cMIP gave the vault entry; Cy's client worked it out before paying); rule 5; rule 9; rule 11 (Cy's receipt alone shows the money arrived, Dee having brought in none); rule 12 (the on-chain proof shows its inputs: the rail's stated cost, said in its Module's specification); rule 13: shown, answering nothing.
- **What a client shows.** A6 2000; M1 Dee, from `paid` (header to add); no C5 line. No line says what it was for: nothing in the bytes says. Had Cy wished not to be named, Cy would have read Dee's pointer and paid, bringing nothing in.

### 3.3 An invoice closed without a transaction

Ana's invoice [I] to Ben, serving [S]; the agreement's words let Ana let it go.

- **Statements.** Ana signs the invoice end [E]: `closes` [I], no `settled by`.
- **Rules.** Rule 14 (Ana is [I]'s signer; whether she may close it without a transaction is the agreement's condition, read by its K1 cMIP, not Money's); rule 15: not settled. The invoice is closed and not settled.
- **What a client shows.** On [E]: C5 [I] (header to add). Nothing says "cancelled": that would be a human word for what acts amount to, which the header never carries.

### 3.4 Parts, as several invoices

Ben owes Ana 9000 sat in three months under Terms [T] whose words say so.

- **Statements.** Three invoices [I1], [I2], [I3], each 3000 sat, each `serves` [S]. Three receipts, each answering one; three invoice ends, each `settled by` its receipt.
- **Rules.** Rule 15 for each: settled or not settled whole. Money adds nothing: that three months are paid is a reading of the three answers, the K1 cMIP's or a client's.
- **What a client shows.** Each invoice, receipt and end as in 3.1. A client may show the three beside one another under [S]; no line of the header sums them.

### 3.5 A payment below its invoice, settling nothing

Invoice [I] for 5000 sat; Ben pays 3000 on a push rail, which does not refuse it.

- **Statements.** Ben brings in receipt [R]: `amount` 3000, `answers` [I]. Ana signs [E], `closes` [I], `settled by` [R].
- **Rules.** Rule 9 (the Module's answer states 3000 moved); rule 15: [R] does not meet 5000, so [I] is not settled, though [E] names [R]. Whether [E] still closes [I] is **listed** (the report, "What needs a choice"). What the parties do next is the agreement's.
- **What a client shows.** A6 5000 on [I] and 3000 on [R], side by side: the mismatch is the client's call.

### 3.6 A payout, an invoice of its own, for an agreement

A film's agreement [F] receives at its own pointer [PF], made for it (rule 4); its words give Ana 30% of each sale.

- **Statements.** A buyer's receipt [R1] answers [I1], an invoice made for [F] (`for` [F], `under` [F]'s Terms), paid to [PF]. The payout: Ana signs invoice [I2] for her 30%, `serves` [F]'s Terms; whoever acts for [F] pays it, and Ana brings in [R2] answering [I2]; Ana signs [E2]. The link from [R1] to [I2] is the split cMIP's, by a knot (DubPay's 4). Money adds no field.
- **Rules.** Rule 4 ([I1], [PF] counted in [F]'s name only where Agreements answers valid under K3; a Money-only client shows them as shown, naming [F]); rules 5, 6, 9, 13, 15.
- **What a client shows.** On [I1]: M1 [F]'s root (header: M1's form for an agreement); A2 for `for` and `under` (the header's Agreements line, if the MICS's common fields carry it). On [I2], [R2], [E2]: as 3.1.

### 3.7 An invoice for 1M addressed to someone who agreed to nothing

Zed signs invoice [I] for 1,000,000 USD, `to` Ben, no `serves`.

- **Statements.** [I] alone.
- **Rules.** Rule 7 (valid: Zed is its payee and signer); rule 8: it binds nobody; nothing in Money makes Ben owe it.
- **What a client shows.** Ben's client, by rule 8, shows [I] serves nothing Ben signed. A6 1000000 and the unit's `mspec`; M1 Zed. No line says "owed". In his words: "I have no reason to pay it if it sits alone".

## 4. Not in this pass

The MICS's common fields; Development's task table and its unit as a Text act; the custody, routing, split and conversion cMIPs (Dubsar); the freeze test suite's Money steps; Dubsar's investigation of how an agreement gives each taker an invoice. As the ground says.
