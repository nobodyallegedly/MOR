*A comparison reader's record of work, not a decision. It compares the current Money chapter (`docs/mir/MIR.md`, lines 1340 to 1615) with the new one (`docs/mir/next/MIR.md`, from `# Money` to the end), and the data file `docs/mir/next/money-data.md`. The current chapter is described here in the reader's own words, never quoted. It proposes no remedy and ranks neither text.*

# Money: current chapter against new chapter

## 1. Rules by number

Both chapters use the numbers 1 to 17 and no higher number. In the verdict column the first word is the row's verdict; what follows it names further differences.

| # | current chapter | new chapter | verdict |
| --- | --- | --- | --- |
| 1 | The counting pointer is the latest of an unbroken chain from version 1, each naming its predecessor in `previous`, all for one `payee`; the answer is as shown. Two pointers naming one predecessor, or two naming none, are a fork: a client uses the last pointer before it and shows the fork to the owner; a later rotation keeping one side decides it (Identity 33). No MUST; no check of the signer. | A verifier follows the chain from version 1 (each naming the one before and carrying version plus one); the latest of an unbroken, unforked chain counts and its `rails` are the flow. A fork means none counts from that point; a client uses the last act before it and warns the payee, who resolves it by rotating; a fork behind an act a later rotation kept is resolved by it (Identity 33, 34). A pointer left out or disowned is not valid and never counts. A verifier MUST check `payee` is the signer, or an agreement root with `for` naming it; otherwise not valid. As shown. | CHANGED: adds the MUST signer check with answer not valid; adds that nothing counts past a fork; adds that a disowned or left-out pointer is not valid; client "shows the fork to the owner" becomes "warns the payee". |
| 2 | Pointer changed with the signing key; vault, routing and custody declarations only with the chain key, in genesis or a counting rotation (Identity 7, 31). No vault means one pot. A bare bake has no pointer: money to it lands where its uploader's payments land, and money landing on the uploader's own entries by routing, answering no invoice that serves an agreement, is the uploader's unsplit; a bake decides nothing of money. Payment through an agreement goes as its Terms and cMIP say. Stated cost: a signing-key thief can point the flow elsewhere until rotation; payment to a later-disowned pointer is a dispute for people, Money stating facts. Two included commentaries (vault plus chain-key routing as the protection; bake uploader receives payments). | Flow written with the signing key; vault with the chain key alone, in genesis or rotation. A verifier MUST read the vault only from the counting identity chain (latest vault declaration), MUST NOT count as a vault entry anything stated outside that chain, MUST NOT count as a flow entry anything but the counting pointer's `rails`. No cMIP answer moves an entry between pots. Stated cost: thief can publish a pointer until rotation; rotation makes it not valid; receipts to it read as rule 5. Vault is beyond the signing key. | CHANGED: three verifier MUST / MUST NOT checks added; bake sentences, one-pot sentence, agreement sentence, both commentaries and the "dispute for people" half of the cost are missing (see list below). |
| 3 | Where a payment lands is the receiver's to say: the routing cMIP's answer (task 16) from the bytes the payer sees; none declared, the flow. Client conformance (no MUST word): a payer's client works out the entry before paying, on request and push rails alike, from pointer, vault and routing as the chain stands, and pays only there; a client that cannot run the declared routing cMIP says so before paying. | A verifier MUST take the routing answer from task 16; empty socket gives the flow by default, the counting pointer's `rails` in preference order. Of a receipt, a verifier answers shown where `paid` names the routing entry, not shown where it names another entry of the payee's, naming both; neither settles the invoice (open). Client conformance: payer's client MUST pay to the routing entry and MUST NOT choose by itself; no verifier can check it. | CHANGED: the receipt-against-routing check is new here and gives shown / not shown (in the current chapter it is rule 5's third condition, giving not valid); client conformance strengthened to MUST; the "say so before paying when the routing cMIP cannot run" clause and "request and push rails alike" are missing. |
| 4 | An invoice, receipt, invoice end or payee pointer MAY be made for an agreement: carries `for`, nothing more, signed by whoever acts for it; whether it counts is Agreements' (5.6.1(b), task 20). Money answers from its own facts (signer, amount, entry, receipt meeting amount) and answers shown naming the agreement for the rest; settled, closed or invalid in an agreement's name never Money's alone. An agreement holds a pointer only through acts made for it; where its money lands is Agreements' (5.1); who writes its first pointer and what resolves a fork of its pointers are Agreements', Money showing them and deciding nothing. | A payee pointer and an invoice MAY be made for an agreement: carries `for` and `payee` is the root; who may sign is the Terms' power, Agreements' answer; Money answers shown naming the agreement. An invoice end closing such an invoice, and a receipt the payee agreement brings in, carry `for` likewise. The three declarations are an identity's; for an agreement its Terms stand in. Where money to an agreement lands is set by its own Terms and cMIPs; no single way. | CHANGED: the MAY covers two acts, the invoice end and receipt being described as following; a receipt made for a payer-side agreement is not covered; adds that declarations are an identity's; missing: Money's own-facts list, "never Money's alone", first-pointer and agreement-pointer-fork resolution as Agreements'. |
| 5 | A receipt counts only if: (a) `rail` is the Module of the entry `paid` names and the entry stated in the Module's answer is that entry; (b) the pointer or vault is the payee's own and counts by rules 1 and 2 as the chain stood for that payment (agreement payee: Money reads that the pointer names and is made for it, answers shown for whether it is the agreement's own); (c) the entry is the one rule 3 gives. Fail (a): invalid; fail (b) or (c): not valid; either counts for nothing. A payer whose rail is not accepted cannot pay on it. Where acts held do not order the payment against a later pointer or a rotation, (b) is not shown, the order named as reason; the proof or an anchoring (task 11) would show it. A custody cMIP answers which receipt counts after a chain-key change (task 17). For a left-out or disowned entry Money states both facts and no more, neither counting the receipt toward anything nor calling it not valid. Invoice settled only by an invoice end, the payee's to sign; met / not met / disputed is Agreements', shown. | A payee is paid only on a rail it declared. A verifier MUST check `rail` is the Module of the entry `paid` names, and that the entry is the payee's (a pointer whose `payee` is the invoice's payee, or a vault declaration in that identity's chain). Rail mismatch: not valid. Entry of another payee than the answered invoice's: does not answer it, MUST NOT count toward it, shows both. `paid` act not held: unchecked. `paid` naming a pointer that no longer counts (left out, disowned, or replaced): two facts, nothing decided, receipt checked by its own rules, invoice stays not settled without the payee's end, rest is Agreements', order not this part's. Vault declaration since replaced: task 17; no custody declaration: both facts stated (open). | CHANGED: rail mismatch goes from invalid to not valid; another payee's entry goes from not valid to "does not answer the invoice"; the check that the Module's stated entry equals `paid` is gone; the routing condition (c) moved to rule 3 with a different answer; "as the chain stood for that payment", its not shown answer and the anchoring as evidence are gone; a replaced pointer is treated like a disowned one; unchecked when `paid` not held is added. |
| 6 | The payment cMIP is the one named in field 5 of the rail Module the receipt's rail names; nothing else names it, no field of any Money act nor of the Terms an invoice serves. | Task 6 is asked through no socket of a Money act; a verifier MUST ask it through the rail Module `rail` names, under the payment cMIP its specification names. A verifier lacking the Module or the cMIP MUST answer unchecked for the proof and all resting on it. | SAME: same decision; adds the unchecked MUST; field 5 and the Terms are not named. |
| 7 | An invoice is signed by its payee. One whose `for` names the root its `payee` names is not invalid for its signer: Money shows it, Agreements decides (5.6.1(b)). Signer neither payee nor acting for a payee agreement: invalid. | A verifier MUST check `payee` is the signer, or an agreement root with `for` naming that agreement; otherwise not valid. Nobody signs an invoice in a person's name. | CHANGED: answer goes from invalid to not valid; becomes an explicit verifier MUST. |
| 8 | An invoice alone binds nobody, addressed or not; it may roam with no payer or name one in `to`. Whether anyone owes it is never Money's: read from the served act by Agreements (task 18), or in a person's mind. Client conformance: beside an invoice addressed to its user, a client shows whether it serves an act the user signed, and which; one serving nothing signed is shown so. | A verifier MUST NOT read an invoice as owed by anyone. Due-ness is the served act's, Agreements' answer; Money answers shown of `serves`, naming the act, unchecked when it is not held. No `serves`: serves nothing this part reads. `to` names the payer and nothing else rests on it; no `to`: addressed to no one. | STRONGER: becomes MUST NOT; shown / unchecked of `serves` added; the client conformance moves out of the rule (to M3 and rule 17, where it becomes a MUST before paying); task 18 and "a person's mind" not named. |
| 9 | The proof is checked by running the named Module's rule, as its specification gives it; the answer is valid, invalid, pending or unknown, with the Module's fingerprint and any trusted party. Anyone can run it. The answer states the amount moved and the entry reached; a Module whose proof shows no amount or no entry is no rail Module. `rail` naming no rail Module: not valid. Pending or unknown: unchecked. A client MUST NOT treat a receipt as valid unless the proof's answer is valid. | A verifier MUST check `proof` by the Module's rule under its payment cMIP and MUST keep the Module's own words apart. Module valid: proof holds, and `amount` MUST equal the value the answer states, in the unit the receipt names, else not valid. Module invalid: receipt not valid. Pending or unknown: unchecked, naming the word (open). A verifier MUST NOT report value moved except on a receipt whose proof holds, as the answer states. | CHANGED: adds the amount-equality check (not valid) and the Module-invalid answer (not valid, unstated in current); adds the MUST NOT on reporting value; missing: entry reached in the answer, "no amount or no entry, no rail Module", `rail` naming no rail Module as not valid, anyone can run the rule, the client MUST NOT. |
| 10 | Where a rail cannot give a proof anyone can check (card, bank), the Module's rule MAY rest on a named trusted party's signed confirmation; the answer MUST name that party. | A verifier MUST name, with every answer resting on a proof, the rail Module and the trusted party, as the payment cMIP names it. What the receipt proves is what that party states. | CHANGED: the MUST moves from the Module's answer to the verifier and widens to every answer resting on a proof, Module named too; the MAY permitting a trusted party for unprovable rails and "signed confirmation" are missing. |
| 11 | Signed by whoever brings it in, payee or payer (a side that is an agreement makes it for it); equal footing; a specification never signs one. The payer is the identity in the answered invoice's `to`. One payment, one count: the Module says which payment; two proofs of one payment count once; receipts are records, not shares. On disagreement in payee, invoice or amount: what field 13 binds, the proof decides, the other not valid; purpose outside field 13, the payer's receipt decides, the payee's contrary one not valid and still shown; no `to`, no receipt decides, purpose not shown, no refund route counts; two payers differing, the same; payee outside field 13, the entry the Module shows paid decides; amount is the Module's. A payer's valid proof alone shows arrival where the payee brought none. Stated cost: field 13 without purpose and no payer: core decides nothing. | Anyone holding a proof MAY sign a receipt. Payee's receipt: signer is the answered invoice's payee, or made for the payee agreement; payer's: signer is the invoice's `to`. A verifier holding two receipts the Module reads as one payment, disagreeing on the invoice, MUST: proof binds purpose (as the payment cMIP has the rail carry it), proof decides, other not valid; binds none, payer's decides; no payer's receipt, purpose not shown, no refund route counts. Stated cost: invoice to no one, rail binding no purpose: arrival shown, purpose not. | CHANGED: signers widened to anyone (MAY); disagreement covers the invoice only, payee and amount disagreements dropped; field 13 not named; adds a verifier MUST; missing: counted once, records not shares, equal footing, no specification signs, payee's contrary receipt explicitly not valid and still shown, payer's receipt alone showing arrival. |
| 12 | A receipt carries the proof and nothing more of the payer; the payer is read from `to`; any other link is the payer's own act; the payee adds none. Where a proof needs payer-identifying data, that is the rail's stated cost in its specification and the signer may seal it (Envelopes 11). Stated cost: anyone with a push rail's public proof can bring it in; with no payer it names nobody. | A receipt carries no payer field and a proof names no MOR identity. A verifier MUST read the payer from the answered invoice's `to` and nothing in receipt or proof; which receipt is the payer's is told by its signer. No `to` or no invoice: no payer in MOR, and no payer-reading rule applies. | STRONGER: becomes a verifier MUST; adds "no payer in MOR"; missing: payer's own linking act, the rail stated cost and sealing, the push-rail stated cost. |
| 13 | A receipt answering an invoice names it in `answers`, and through it the served act and the Terms (Agreements 5.13.2). One answering none is shown, answering nothing. A receipt answers one invoice at most; several invoices is a cMIP's within task 18. | A receipt answers only the invoice `answers` names: a verifier MUST NOT count it toward another, nor infer from amount, payee or order. `answers` naming a held non-invoice: not valid; invoice not held: unchecked for what rests on it. No `answers`: states a payment, answers nothing. The tie to Agreements is two knots, no cMIP. | CHANGED: adds MUST NOT, not valid and unchecked; the shown answer for an unattached receipt, "one invoice at most" and task 18 for several invoices are missing. |
| 14 | An invoice end is signed by the invoice's signer; one made for the invoice's agreement by another signer is shown, Agreements decides (5.6.1(b)); one by anyone else closes nothing. It closes one invoice whole. Whether a close without transaction is allowed is the agreement's; Money checks only who signed. It closes whatever receipt it names; if that receipt does not settle, closed and not settled. Two ends closing one invoice: fork, shown. | A verifier MUST check the end's signer is the payee of the closed invoice, or the end is made for the payee agreement; otherwise not valid. `closes` naming a held non-invoice: not valid; invoice not held: unchecked. No receipt and no act of another layer closes an invoice. | CHANGED: "closes nothing" becomes not valid under a MUST; adds the non-invoice and not-held checks; missing: closes whole, the agreement's condition on a close without transaction, closed-but-not-settled, two ends as a fork. |
| 15 | Settled where an end closing the invoice names in `settled by` a receipt that is valid (5, 9, 11), answers the invoice, and moved in the invoice's unit at least its amount. Otherwise not settled (no end, no receipt named, a condition failed). A receipt never settles alone. No sums; parts are several invoices; excess answers nothing. As shown. Two ends: an answer per end beside the fork, no end wins. For an agreement: settled from Money's facts, shown naming the agreement for counting in its name. | A verifier MUST answer settled where it holds an end valid by 14 closing it and naming a receipt valid by 5 and 9 to 13 that answers it and meets it (same unit, not below: open). Otherwise MUST answer not settled, as shown, naming what lacks. Different units never meet. End naming a receipt not held or with unchecked proof: unchecked. No `settled by`: not settled. Nothing added up. Two ends by the payee: settled if either settles, the other shown (open). No act carries the answer; every verifier computes alike. | CHANGED: two ends go from one answer per end to "either settles"; validity set widens from 5, 9, 11 to 5, 9 to 13 plus 14; unchecked added; missing: parts as several invoices, excess answers nothing, the agreement case. |
| 16 | A receipt the payer brings in MAY name a refund route. Owed back is never Money's. A payment to it is read by rule 5 as if the payer named it as its own entry: first two conditions met by the route, routing does not apply, any bound is the payer's routing cMIP's (task 16). Such a receipt MAY name the refunded receipt in `paid`. A refund route in any other receipt is shown and counts for nothing. | Any receipt MAY name a refund route; a verifier MUST count one only in the payer's receipt, none elsewhere, none where there is no payer in MOR. Owed back is Agreements', through the served act. A payment to it is stated by a receipt whose `paid` names the refunded receipt and whose `rail` is the route's Module (rule 5); it MAY answer an invoice serving the refund. Read from no declaration of the payer; rule 3 does not bound it; whether anything bounds it is task 16's. | CHANGED: the MAY moves to any receipt with a verifier MUST on counting; the "as if the payer's own entry" reading by rule 5 is gone; the bound is task 16's without naming whose routing cMIP; the shown answer for a non-counting route is gone (now "counts for nothing" only); MAY answer an invoice added. |
| 17 | Client conformance, two SHOULDs: the payee's client SHOULD warn before signing an invoice in a unit no pointer rail (per the Module's specification) and no vault entry carries; a payer's wallet finding nowhere to pay by rules 3 and 5 SHOULD send the payee an ordinary message to its inbox route, saying what, which unit and why, a Text act and not a Money act. | Client conformance: MUST show the reached text with header before signing (Text 6); payer's client MUST show M1 with its comparison, M3 and M4 before paying and MUST pay the routing entry; MUST show settled / not settled and refund-route counting beside M4 and M2 marked as the verifier's and MUST NOT write them in a header; MUST NOT pay on a rail whose Module it lacks, nor sign a receipt for a proof it did not check; SHOULD make invoice, receipt and end private unless the signer chooses otherwise; MUST make a pointer public. No verifier can check any. | CHANGED: both current SHOULDs are missing; every new clause is added. |

Count of verdicts: SAME 1 (rule 6); STRONGER 2 (rules 8, 12); CHANGED 14 (rules 1 to 5, 7, 9 to 11, 13 to 17); WEAKER 0; MISSING IN NEW 0 rows; ADDED IN NEW 0 rows; DIFFERENT NUMBER 0 rows (the routing check moves from 5 to 3 inside existing rows).

### In the current chapter, not found anywhere in the new chapter

- §1: Money holds no state between settled and not settled and passes nothing to anyone new (what is paid to someone stays theirs; what moves, moves through agreements).
- §1: of what rests on an agreement Money answers shown (stated as a general line; the new chapter says it rule by rule).
- §2: the definitions of request rail (pull) and push rail, and that a rail Module's specification states its kind and which of payee, purpose and previous hop its proof binds (fields 11 and 13).
- §2: that the payment cMIP reads fields 11 and 13 from the specification, never the Module's code.
- §2: that a request rail Module whose field 13 lacks payee or purpose is no specification.
- §2: that a rail Module's field 5 names the payment cMIP (the new chapter says "as Development says" and does not name the field).
- §2: "closed" as a fact about the acts held that is no third answer (the new chapter bolds "closes" only).
- §2 answers list: a receipt that is not valid because `rail` names no rail Module (rule 9).
- §2 answers list: shown of a refund route that counts for nothing (rule 16); shown of a receipt answering no invoice (rule 13).
- §2 answers list: fork of two invoice ends closing one invoice (rule 14).
- §2: the rail's four words come with the Module's fingerprint and the trusted party (rule 9 attaches the fingerprint; in the new chapter the naming is a verifier duty under rule 10).
- §3: the `for` paragraph stating that a pointer made for an agreement carries in `for` the root its `payee` names, and that the three declarations carry no `for` (Identity, §1). The new rule 4 has the root requirement; the declarations' lack of `for` is not stated.
- §3 route to a text: a route through an act held but not openable (the frame, rule 8) is unchecked (the new chapter says only "does not hold").
- §3 matching: a receipt with no block of its own compared with the nearest block's M1 by the identity or agreement shown, the part after `, through` shown and not compared.
- §3 no line: the payer, or a gift, takes no line.
- Rule 2: an identity with no vault has one pot, the flow.
- Rule 2: the bare bake: no pointer of its own; money sent to it lands where its uploader's payments land; money landing on the uploader's entries by routing and answering no invoice serving an agreement is the uploader's, unsplit; a bake decides nothing of money.
- Rule 2: a payment made through an agreement goes as its Terms and cMIP say (the new rule 4 has a near equivalent for payments to an agreement only).
- Rule 2 stated cost, second half: a payment to a pointer the owner later disowned is a dispute for people to settle, Money stating the facts.
- Rule 2, included commentary on the vault and the chain-key routing declaration as the protocol's answer to a compromised signing key (the new chapter keeps only that the vault is beyond the signing key).
- Rule 2, included commentary that whoever uploads a bake receives payments sent to it, others' claims showing only through Agreements.
- Rule 3 client conformance: a payer's client that cannot run the declared routing cMIP says so before paying; the entry is worked out on request and push rails alike.
- Rule 4: an act made for an agreement carries nothing more of it than `for`, and is signed by whoever acts for it.
- Rule 4: Money answers from its own facts (who signed, the amount, the entry, a receipt meeting an amount); settled, closed or invalid in an agreement's name is never Money's alone.
- Rule 4: who writes an agreement's first pointer, and what resolves a fork of its pointers where no rotation applies, are Agreements'; Money shows such pointers and decides nothing.
- Rule 4: a receipt made for an agreement on the payer's side.
- Rule 5: the check that the entry stated in the rail Module's answer is the entry `paid` names.
- Rule 5: invalid as the answer for a rail mismatch.
- Rule 5: not valid for a receipt to an entry that is not the payee's own or did not count as the chain stood for that payment.
- Rule 5: the phrase "as the chain stood for that payment" and its not shown answer, with the order as the reason, when the acts held do not order the payment against a later pointer or rotation; the rail's proof or an anchoring (task 11) as what would show the order.
- Rule 5: for an agreement payee, Money reads that the pointer names it and is made for it, and answers shown on whether it is the agreement's own.
- Rule 5: for a disowned or left-out entry, the explicit statement that Money neither counts the receipt toward anything nor calls it not valid for the disowning (the new rule 1 makes the pointer itself not valid).
- Rule 5: met, not met or disputed of the underlying obligation is Agreements' (5.5.3, 5.12.10), shown.
- Rule 6: no field of the Terms an invoice serves names the payment cMIP.
- Rule 8: whether a payer owes an invoice may sit in a person's mind; task 18 named.
- Rule 8 client conformance: beside an invoice addressed to its user, show whether it serves an act the user signed and which (the new rule 17 requires M3 before paying, not beside every addressed invoice).
- Rule 9: anyone can run the same rule.
- Rule 9: the Module's answer states the entry reached; a Module whose proof shows no amount or no entry is no rail Module.
- Rule 9: a receipt whose `rail` names no rail Module is not valid.
- Rule 9: a client MUST NOT treat a receipt as valid unless its proof's answer is valid.
- Rule 10: the MAY by which a rail Module's rule rests on a trusted party's signed confirmation, for rails such as card and bank rails.
- Rule 11: both sides' receipts are evidence on equal footing; a specification never signs a receipt.
- Rule 11: one payment, one count: two proofs of one payment are one payment counted once; receipts are records, not shares.
- Rule 11: disagreement in payee (proof decides where field 13 binds it; otherwise the entry the Module shows paid decides) and in amount (the Module's answer decides).
- Rule 11: the payee's contrary receipt is not valid and stays shown beside the payer's.
- Rule 11: two payers' receipts naming different purposes give not shown.
- Rule 11: where the payer holds a valid proof and the payee brought in none, the payer's receipt alone shows the money arrived.
- Rule 12: any further link to the payer's identity is the payer's own act; the payee adds none beyond `to`.
- Rule 12: where a rail's proof needs payer-identifying data, that is a stated cost in the rail Module's specification, and the signer may seal the receipt (Envelopes, rule 11).
- Rule 12 stated cost: anyone holding a push rail's public proof can bring it in; with no payer named it names nobody.
- Rule 13: a receipt answering no invoice is answered shown.
- Rule 13: a receipt answers one invoice at most; one payment for several invoices is a cMIP's within task 18; the chain through the served act to the Terms (Agreements 5.13.2).
- Rule 14: an invoice end closes one invoice whole.
- Rule 14: whether its signer may close without a transaction is the agreement's condition; Money checks only who signed.
- Rule 14: an end closes its invoice whatever receipt it names; a receipt that does not settle leaves the invoice closed and not settled.
- Rule 14: two ends closing one invoice are a fork, shown.
- Rule 15: an invoice paid in parts is several invoices; what a receipt moved beyond the amount answers nothing.
- Rule 15: with two ends, the answer given for each end beside the fork, no end winning.
- Rule 15: for an act made for an agreement, settled or not from Money's facts, and shown naming the agreement for whether it counts in its name.
- Rule 16: a payment to a refund route read by rule 5 as if the route were the payer's own entry (first two conditions met by it, routing not applying); the bound named as the payer's routing cMIP's.
- Rule 16: a refund route in a non-payer receipt is shown.
- Rule 17: the SHOULD to warn before signing an invoice in a unit nobody could pay.
- Rule 17: the SHOULD for a wallet that finds nowhere to pay to message the payee's inbox route, the message being a Text act and no Money act.
- §5 task 17: an anchoring as an accepted input ordering the payment against the change.

### In the new chapter, not found in the current chapter

- §2: bold definitions of payee, payer (as a definition), proof, payment, entry, refund route and trusted party.
- §3: all four types are everyday acts signed with the signing key, carrying `signer`, `binding`, `prev`, in one of the signer's sequences.
- §3: a `null` declaration value removes the declaration.
- §3: Money defines no hash and no tag.
- §3: the forms `entry` and `paid` written out; the declarations' values as `[+ entry]` and `[ cmip, parameters ]`.
- §3: Money defines no chain in `objects` and reads `objects` only for a fork; the namings between invoice, receipt and invoice end are knots.
- §3: `previous` written in the chain line.
- §3: each table closes with "no other field is written"; version 0, version 1 with `previous`, or later without it, is invalid.
- §3 header: M1 for a `paid` naming a receipt is written as a refund of that receipt; positions shown counted from 1.
- §3 header: no line for `rail`, `proof`, `rails` or a vault entry.
- Rule 1: verifier MUST check a pointer's signer against `payee` (not valid otherwise); a left-out or disowned pointer never counts; nothing counts past a fork.
- Rule 2: MUST read the vault from the counting chain only; MUST NOT count outside entries in either pot; no cMIP answer moves an entry between pots.
- Rule 3: verifier MUST take the routing answer; receipt shown / not shown against the routing answer, settling nothing; client MUST pay the routing entry and MUST NOT choose alone.
- Rule 4: the three declarations are an identity's; for an agreement the Terms stand in.
- Rule 5: a receipt to another payee's entry does not answer the invoice, MUST NOT count toward it, and both are shown; `paid` not held gives unchecked; a replaced pointer treated as a non-counting one.
- Rule 6: a verifier lacking the Module or the payment cMIP MUST answer unchecked.
- Rule 7: nobody signs an invoice in a person's name.
- Rule 8: shown of `serves`, naming the act; unchecked where not held; an invoice with no `to` is addressed to no one.
- Rule 9: receipt `amount` MUST equal the Module's stated value, else not valid; a Module answer of invalid makes the receipt not valid; pending and unknown named in the unchecked answer; MUST NOT report value moved except on a receipt whose proof holds.
- Rule 10: the verifier names the rail Module as well as the trusted party with every answer resting on a proof; what a receipt proves is what that party states.
- Rule 11: anyone holding a proof MAY sign a receipt; a receipt is the payer's where no payer's receipt exists because the invoice names another than the signers.
- Rule 12: a proof names no MOR identity; no payer in MOR where `to` or the invoice is missing, and payer-reading rules do not apply.
- Rule 13: MUST NOT infer the answered invoice from amount, payee or order; `answers` naming a held non-invoice is not valid; invoice not held is unchecked; the tie as two knots and no cMIP.
- Rule 14: no receipt and no act of another layer closes an invoice; `closes` naming a held non-invoice is not valid; not held, unchecked.
- Rule 15: unchecked where the named receipt is not held or its proof unchecked; no act carries settled; every verifier computes alike; two ends: settled where either settles.
- Rule 16: a refund route counts nowhere when there is no payer in MOR; a refund payment MAY answer an invoice serving the refund act; it is read from no declaration of the payer's chain.
- Rule 17: every MUST and the SHOULD listed in the table row above.
- The closing answers paragraph after rule 17, which also makes invalid a payee pointer whose version departs from its format, and makes not valid whatever Identity's rules 7 and 34 make not valid.
- §5: "by default" for task 16 named; task 17's socket asks nothing when empty; unchecked for tasks 16 and 17 when the cMIP is not held.
- §6: the no-bound item and the five items marked open for the lead.

## 2. Formats field by field

Common points. Type names are the same four in both (Payee pointer, Invoice, Receipt, Invoice end) and in the data file. Neither chapter fixes type numbers or field keys: both leave them to the encoding, as does the data file. Public / private: pointer public, the other three private by default, in all three sources; the new chapter adds in rule 17 that a client SHOULD make the three private unless the signer chooses otherwise and MUST make the pointer public. Signing key: the current chapter names the signing key only for the pointer (rule 2) and says nothing for the other three; the new chapter says all four are signed with the signing key. `for`: the current chapter places it at inside key 11 and lists which acts may carry it in rule 4 (all four); the new chapter lets every act carry it as the frame gives it, and rule 4 names pointer and invoice (MAY) and end and payee-side receipt (carry). The current tables carry a "read by" column; the new tables do not, and the data file keeps the current column.

### Form: amount

| field | current chapter | data file | new chapter | verdict |
| --- | --- | --- | --- | --- |
| order | an array whose first item is the unit and second the value | not given (the data file carries no CDDL for the forms) | an array whose first item is the value and second the unit | DIFFERENT: item order reversed. |
| unit | `hash`, the act id of the unit's specification | named in field rows only | `hash`, the unit's act id | SAME |
| value | `uint`, in the smallest part | named in field rows only | `uint`, in the smallest parts | SAME |
| scope | Money's form | not given | stated as the one form wherever the core carries an amount, Terms included | DIFFERENT: the new chapter adds the reach to other formats. |

### Form: rail

| field | current chapter | data file | new chapter | verdict |
| --- | --- | --- | --- | --- |
| module | `hash`, a rail Module | not given | `hash`, the rail Module by fingerprint | SAME |
| address | `bstr`, rail-specific data only that Module reads | not given | `any`, what the Module's specification says a payer needs; form is the Module's | DIFFERENT: kind goes from byte string to any. |

### Form: entry (vault entry)

| field | current chapter | data file | new chapter | verdict |
| --- | --- | --- | --- | --- |
| form | described in words (a unit, a rail Module, a source); its form left open to the encoding (§6) | as the current chapter | `[ unit: hash, module: hash, source: any ]` | DIFFERENT: the new chapter fixes the item order and kinds; the open item is dropped. |
| unit | its act id | same | `hash`, act id | SAME |
| module | a rail Module | same | `hash`, by fingerprint | SAME |
| source | what the Module needs for a fresh address (descriptor or extended key, a node's key, or a fixed address) | same | same, `any`, form the Module's | SAME |

### Form: paid

| field | current chapter | data file | new chapter | verdict |
| --- | --- | --- | --- | --- |
| form | no form given: described as the pointer act and the rail in it, the vault declaration and the entry in it, or the refunded receipt | as the current chapter | `[ act: hash, ? position: uint ]` | DIFFERENT: new fixes a form. |
| act | the payee pointer act, or the vault declaration, or the refunded receipt | same | a pointer act, a chain act carrying a vault declaration, or the refunded receipt | DIFFERENT: the vault case names the chain act carrying the declaration. |
| position | "the rail in it", "the entry in it", unspecified counting | same | `uint`, counted from 0, absent for a refund | DIFFERENT: counting fixed; absence for refund fixed. |

### Type: payee pointer

| field | current chapter | data file | new chapter | verdict |
| --- | --- | --- | --- | --- |
| `payee` | required; the signer's identity, or the agreement root when made for one | same | required; `hash`, same meaning | SAME (new checks it in rule 1) |
| `version` | required; 1, then previous plus one | same | required; `uint`, 1 for the first, then previous plus one; version 0 and mismatches with `previous` invalid | SAME value; DIFFERENT: new adds the invalid answer. |
| `previous` | from version 2; the previous pointer for this payee | same | from version 2; `hash`, the pointer replaced; absent only at version 1 | SAME |
| `rails` | required; one or more `rail`, in order of preference | same | required; `[+ rail]`, in preference order | SAME |
| `text` | required; Text act by act id | same | required; `hash`, the Text act | SAME |

### Type: invoice

| field | current chapter | data file | new chapter | verdict |
| --- | --- | --- | --- | --- |
| `payee` | required; identity to be paid, or agreement root | same | required; `hash`, same | SAME |
| `amount` | required; an `amount` | same | required; an `amount` | SAME |
| `to` | optional; the payer addressed, an identity | same | optional; `hash`, same | SAME |
| `serves` | optional; the act of Agreements that makes it due | same | optional; `hash`, same | SAME |
| `text` | required where `serves` is absent, allowed beside it | same | same | SAME |

### Type: receipt

| field | current chapter | data file | new chapter | verdict |
| --- | --- | --- | --- | --- |
| `rail` | required; the rail Module that carried it | same | required; `hash`, same | SAME |
| `proof` | required; as the payment cMIP and Module define | same | required; same | SAME |
| `amount` | required; how much was received, value as the Module states | same | required; same | SAME |
| `paid` | required; the entry paid, or the refunded receipt (described) | same | required; a `paid` | DIFFERENT only in that the form is fixed (see paid). |
| `answers` | optional; the invoice answered | same | optional; `hash`, same | SAME |
| `text` | required where `answers` is absent, allowed beside it | same | same | SAME |
| `refund route` | optional; a `rail`, counted only in a payer's receipt | same | same | SAME |

### Type: invoice end

| field | current chapter | data file | new chapter | verdict |
| --- | --- | --- | --- | --- |
| `closes` | required; the invoice closed | same | required; `hash`, same | SAME |
| `settled by` | optional; the settling receipt; absent, a close without transaction | same | same | SAME |

### Declarations: vault, routing, custody

| item | current chapter | data file | new chapter | verdict |
| --- | --- | --- | --- | --- |
| where | declarations slot, under `MONEY` (Identity, rule 31); kinds the encoding's | same | declarations carried by a genesis or rotation, under `MONEY` and a kind the encoding gives | SAME |
| vault value | a member named `entries`: one or more entries | same | `[+ entry]` | DIFFERENT: the named member `entries` is gone; the value is the array itself. |
| routing value | a member named `routing`: the cMIP by fingerprint and its parameters | same | `[ cmip: hash, parameters: any ]` | DIFFERENT: named member gone; an array of two items. |
| custody value | a member named `custody`: the cMIP by fingerprint and its parameters | same | `[ cmip: hash, parameters: any ]` | DIFFERENT: as routing. |
| removal | not stated | not stated | a `null` value removes it | DIFFERENT: added in new. |
| key | chain key only (rule 2) | not stated | chain key alone (Identity, rule 31) | SAME |
| several entries per unit | allowed, on different rails | not stated | not stated | DIFFERENT: the permission is not in the new chapter. |
| fresh address per payment | obtained from a source as the Module defines | not stated | in the definition of `source` only | SAME in substance. |

## 3. Header lines

| line | current chapter | data file | new chapter | verdict |
| --- | --- | --- | --- | --- |
| M1 `receiver` | pointer; translates pointer's and invoice's `payee` and receipt's `paid`, the end naming none; wherever present; the identity's `mid` or `agreement` and root; for `paid`, the pointer's `payee` or the vault's identity, then `, through`, the act, and `rail` or `entry` with its position | same | pointer; same translations and form; adds: position counted from 1, and a `paid` naming a receipt written as a refund of that receipt | DIFFERENT: the refund form and the counting from 1 are added. |
| M1 comparison | held inside M1's row; on an invoice serving Terms or an act within them, read through as line C4's route reads it, a showing client writes after the value one of three phrases (signer the Terms name; the agreement's own pointer; neither); shown, not compared, never in a text's header, no verifier reads it; no strength word | same | a separate paragraph marked client conformance; same three phrases, read as the `text` line's route reads it; shown, not compared, never in a header, no verifier reads it | SAME decision; DIFFERENT placement and label (now client conformance); rule 17 adds a MUST to show it before paying. |
| M2 `refund route` | statement with a pointer; receipt's `refund route`; wherever present; `exists, through` and the Module's `mspec`, never a promise of refund; whether it counts is Money's answer, a client MAY show it beside, never in a header; rule 3 does not bound it, any bound the routing cMIP's, never a line | same | statement with a pointer; same form; the MAY moves to the paragraph below the table, rule 17 adds a MUST to show the answer beside it; the bound sentence moves to rule 16 | SAME form; DIFFERENT: client showing becomes a MUST; bound attributed to task 16 rather than the routing cMIP. |
| M3 `your signature` | statement; invoice's `serves`, with the served act's signer and `for`, against the reader's assents and their `terms`; only on an invoice shown to its reader, never in a text's header; shown, not compared; four phrases (an act you signed, with the parenthetical that Terms one published are one's assent; Terms you assented to; an act made for an agreement, with the reason that such an act is made in no one's name and shows a claim, the client showing the two answers beside; nothing you signed, including no `serves`); the words never say the reader agreed; `to` takes no line | same | same kind, carriage and four phrases; the parenthetical on published Terms and the "made in no one's name" reason are absent; the two answers beside the third form and the "never agreed" sentence kept in the paragraph below; rule 17 makes showing it before paying a MUST | SAME decision; DIFFERENT: two explanatory clauses dropped; client duty strengthened. |
| M4 `amount` | statement: the amount; invoice's and receipt's `amount`; wherever present; value in smallest parts, a space, unit's `mact`; on a receipt shown, not compared; settled is Money's answer a client MAY show beside, never in a header | same | statement; same form; on a receipt shown, not compared; the MAY moves below the table and rule 17 makes it a MUST | SAME form; DIFFERENT: client showing becomes a MUST. |
| route to a text | pointer by `text`; invoice through `serves`, otherwise by `text`; receipt through `answers`, otherwise by `text`; end through `closes`; declarations find none; none reached: not valid; route through an act not held, or held and not openable: unchecked | not given | pointer by `text`; invoice by `text` or through `serves`; receipt by `text` or through `answers`; end through `closes`; none reached: not valid; not held: unchecked | DIFFERENT: the new chapter states the two invoice and receipt routes as alternatives without the "otherwise" order; the not-openable case and the declarations sentence are absent. |
| line C5 / chain line | C5 names `serves`, `answers`, `closes`, `settled by`; a pointer's `previous` is not in C5 but its signer's own line; `paid` is M1's | not given | chain line names `previous` on a pointer, `serves`, `answers`, `closes`, `settled by`, each as name, space, `mact`; `paid` is M1's | DIFFERENT: `previous` moves into the chain line. |
| matching | a receipt with no block compared with the nearest block on its route, its M1 by identity or agreement, the part after `, through` shown not compared; M3, the comparison and a receipt's M4 shown, not compared | not given | compared as the frame says, exceptions: the comparison, M3 and a receipt's M4 shown, not compared, never in a text's header | DIFFERENT: the `, through` rule for a receipt without a block is absent. |
| no line | beyond the frame's list (which holds `to` and the declarations): the payer, or a gift | not given | `to` takes no line; no line for `rail`, `proof`, `rails` or a vault entry | DIFFERENT: the payer / gift item is absent; the four named fields are added. |
| kind line | `Money, ` and the type's name (C3) | not given | same, the four names listed | SAME |

## 4. Tasks

| task | current chapter | new chapter | verdict |
| --- | --- | --- | --- |
| 6 Payment, socket | through the rail Module the receipt's `rail` names, its field 5 (rule 6) | through the rail Module the receipt's `rail` names, whose specification names the payment cMIP; through no socket of a Money act | SAME (field 5 not named in new). |
| 6 accepts | the invoice answered, if any; an amount; the entry paid | the invoice answered, if any, with its `payee` and `amount`; the receipt's `amount`; the entry paid as `paid` names it; the receipt's `proof` | DIFFERENT: new adds the invoice's payee and amount and the proof. |
| 6 produces | how Modules plug in, one per rail; how a payment carries what its receipt will say; how a receipt carries a proof; how a verifier checks it by the Module's rule in the four words, with the trusted party | the same, plus the payment commitment among what a payment carries, the words kept apart and translated by rule 9 | DIFFERENT: payment commitment and translation added. |
| 6 empty / missing | no default; not stated | no default (no socket); unchecked when the Module or cMIP is lacking | DIFFERENT: unchecked added. |
| 16 Routing, socket | the routing declaration | the routing declaration of the payee's identity chain | SAME |
| 16 accepts | the declaration's parameters; the bytes the payer sees: amount, unit, rail, invoice and what it serves | same, adding: nothing a payer cannot see | SAME |
| 16 produces | one entry of the pointer or vault | same | SAME |
| 16 default | none declared: the flow, by default | none declared: socket empty, the flow, by default (rule 3: the counting pointer's rails in preference order) | SAME; new specifies the order. |
| 16 missing cMIP | not stated | unchecked for the entry | DIFFERENT: added. |
| 17 Custody, socket | the custody declaration | the custody declaration of the payee's identity chain | SAME |
| 17 accepts | parameters; a receipt; the chain before and after as held; the rail's proof or an anchoring that orders the payment against the change | parameters; a receipt; the chain before and after; the rail's proof where it orders the payment | DIFFERENT: anchoring dropped. |
| 17 produces | which receipt counts after a chain-key change, for a vault | same | SAME |
| 17 default | not stated | the socket asks nothing (open: the lead) | DIFFERENT: added. |
| 17 missing cMIP | not stated | unchecked for the receipt | DIFFERENT: added. |

## 5. Citations from other chapters

Self-references of the current Money chapter (line 1342) and the citation-style notes in other chapters' italic headers (lines 1618 and 2006 of the current file) are left out: they state a form of citation, not a citation. The new file has no Agreements or Development chapter, so its citations are few. One further citation in the new frame (its §5 rules: value moved only on a receipt, as Money says) does not match the search patterns; it lands on new rule 9.

| file and line | what it expects | new chapter's rule or section of that number | verdict |
| --- | --- | --- | --- |
| MIR.md 229 | rule 15: when an invoice is settled or not | rule 15 is settled or not settled | LANDS |
| MIR.md 232 | §2 and rule 9: the rail's four words, the Module's own | rule 9 takes the Module's words; §2 does not define them | LANDS on rule 9; the §2 half DOES NOT LAND |
| MIR.md 239 | §2 receipt; rules 5, 9, 11: value moved only on a checked receipt | §2 defines receipt and payment; rule 9 holds the MUST NOT on value; rules 5 and 11 check receipts | LANDS |
| MIR.md 274 | rule 6: task 6 through the rail Module, field 5 | rule 6 is that task | LANDS |
| MIR.md 286 | §2: an amount in Money's terms | §2 defines amount (form in §3, as in current) | LANDS |
| MIR.md 331 | §6: the key of `text` the encoding's | §6 lists the keys, `text` among them | LANDS |
| MIR.md 697 | §4.1: the flow's stolen-key cost | no §4.1 number in new; the cost is in rule 2 under the heading for who is paid | LANDS ON ANOTHER NUMBER (rule 2) |
| MIR.md 1089 | rule 2: a bare bake paid itself, not through an agreement | rule 2 says nothing of bakes; no Money rule does | DOES NOT LAND |
| MIR.md 1268 | rule 2: where a payment for a bake lands | rule 2 is about the two pots only; where a payment lands is rule 3, with no bake | DOES NOT LAND |
| MIR.md 1286 | rule 2 holds what Envelopes' rule 23 would have (bake payment) | no bake content | DOES NOT LAND |
| MIR.md 1628 | rule 13: what a receipt names; rule 4: every Money act made for an agreement; §2: amount | rule 13 is the receipt naming its invoice; rule 4 is for an agreement (covers pointer, invoice, end, payee-side receipt); §2 amount | LANDS (rule 4 covers no payer-side receipt) |
| MIR.md 1632 | §2: receipt, amount, unit | defined in §2 | LANDS |
| MIR.md 1685 | §2: a unit named by its specification's act id | §2 unit | LANDS |
| MIR.md 1757 | §2: Money's form of an amount | §2 defines amount; the form is in §3, item order reversed | LANDS |
| MIR.md 1856 | rule 4: a Money act shown, naming the agreement | rule 4 answers shown naming the agreement | LANDS |
| MIR.md 1881 | rule 4: an agreement has no vault, routing declaration or rotation | rule 4: the declarations are an identity's, the Terms stand in (rotation not mentioned) | LANDS |
| MIR.md 1946 | rule 11: the receipt a Statement names | rule 11 is who brings a receipt in | LANDS |
| MIR.md 1947 | §2: amount form; §5: Money's sockets | §2 amount; §5 tasks | LANDS |
| MIR.md 1965 | rules 4 and 5: a pointer a party's receipt paid for an agreement, disowned; §3: `paid` | rule 4 for an agreement; rule 5 covers a pointer left out or disowned; §3 holds `paid` | LANDS |
| MIR.md 1972 | rule 13: receipt names invoice, invoice the served act, that act the Terms | rule 13 names the two knots; the step to the Terms is not stated | LANDS |
| MIR.md 1986 | rule 11: the payer is the invoice's `to`, purpose not shown | rules 11 and 12 | LANDS |
| MIR.md 1986 | rule 13: one payment answering several invoices is task 18's | rule 13 does not say it | DOES NOT LAND |
| MIR.md 2012 | §2: the form of an amount | §2 and §3 | LANDS |
| MIR.md 2016 | §2: rail Module, payment cMIP, unit, amount defined | §2 defines rail Module, unit, amount; payment cMIP is used, not defined in bold | LANDS for three; payment cMIP DOES NOT LAND |
| MIR.md 2039 | §2 and rule 9: the rail's four words | rule 9 yes; §2 no | LANDS on rule 9; §2 DOES NOT LAND |
| MIR.md 2069 | §2: a rail Module's kind, request rail or push rail | not in §2 nor anywhere in new Money | DOES NOT LAND |
| MIR.md 2105 | §2 and rule 9: the payment cMIP reads fields 11 and 13 from the specification | neither §2 nor rule 9 mentions fields 11 and 13 | DOES NOT LAND |
| MIR.md 2105 | rule 6: a Module whose field 5 names a payment cMIP | rule 6 | LANDS |
| MIR.md 2105 | rule 11: field 13 read element by element | rule 11 reads whether the proof binds the purpose, as the payment cMIP has the rail carry it; no field 13, no payee element | DOES NOT LAND (the purpose case alone is near) |
| MIR.md 2105 | §2: a proof binding the purpose binds the answered invoice | not in §2 | DOES NOT LAND |
| MIR.md 2107 | §2: a unit's smallest part; §1: no conversion between units | §2 yes; §1 says nothing of conversion (rule 15: different units never meet) | LANDS for §2; §1 LANDS ON ANOTHER NUMBER (rule 15) |
| MIR.md 2161 | §2: several rail Modules under one payment cMIP, one per rail | §2 a Module speaks for one rail; task 6 one per rail | LANDS |
| MIR.md 2219 | §3: Money's declaration kinds | §3 three declarations, kinds the encoding's | LANDS |
| next/MIR.md 170 | settled and not settled are Money's | rule 15 | LANDS |
| next/MIR.md 227 | task 6 through the rail Module, field 5 names the payment cMIP | rule 6 (field 5 not named) | LANDS |
| next/MIR.md 233 | an amount written in Money's terms | M4 and §3 | LANDS |
| next/MIR.md 258 | the key of `text` the encoding's | §6 | LANDS |
| next/MIR.md 495 | the flow, stolen-key cost | rule 2 stated cost | LANDS |
| next/MIR.md 745 | where a payment lands is Money's | rule 3 | LANDS |
| next/MIR.md 857 | Envelopes' rule 23 not written: Money, rule 2 (the bake's payment) | rule 2 holds no bake content | DOES NOT LAND |

Count: 40 rows. LANDS 26; LANDS ON ANOTHER NUMBER 1 (MIR.md 697); DOES NOT LAND 9 (MIR.md 1089, 1268, 1286, 1986 on rule 13, 2069, and three rows of 2105; next/MIR.md 857); split 4, each landing in part and not in part (MIR.md 232 and 2039, rule 9 landing and §2 not; 2016, payment cMIP not defined; 2107, §2 landing and §1 landing on rule 15).

## 6. Terms

**Bold in the current chapter, not defined in the new and not used under another name:** request rail; push rail; payment cMIP (used in the new chapter, never defined in bold); closed (as a noun-like fact about acts held, no third answer; the new chapter bolds only the verb "closes"); pending and unknown (used in the new chapter, never bolded); not a Money act (the new chapter relies on the frame's wording); "the payer" as bolded inside rule 11 (the new chapter defines payer in §2, so this one is used under the same name); "one payment, one count" (a bolded heading in rule 11, absent in new).

**Bold in the new chapter, not in the current:** payee; payer (as a §2 definition); proof; payment; entry; refund route; trusted party; closes; the §3 convention headings (four types, three declarations, no tag, the forms, the chain this part reads, the kind line, the route to a text, the chain line, matched lines).

**Same thing, different words:**

- The flow: the current chapter uses "payee pointer, or flow" as one name for the act; the new chapter keeps the pointer as the act and calls the flow the entries the counting pointer holds.
- "Pointer entry" (current) and "entry" (new).
- Line C5 (current) and the chain line (new); C4's route (current) and the `text` line's route (new); C2 and C3 (current) and the signer and kind lines (new).
- "The rail's four words" (current) and "the Module's own words" (new).
- "A close without a transaction" (current) and "a close with no transaction" (new).
- "Statement: the amount" (current M4 kind) and "statement" (new).
- "Statement or pointer" column (current) and "kind" column (new).
- The answers list: the current chapter keeps it in §2, keyed to rules; the new chapter places it as a closing paragraph after rule 17, keyed differently (several items move between invalid and not valid, see section 1).
- The current chapter refers to its sections as 4.1 to 4.5; the new chapter uses unnumbered headings (who is paid, the payment, the close, the client).

## 7. Open items

| item | current chapter | new chapter |
| --- | --- | --- |
| keys and type numbers | open, the encoding's | open, the encoding's, `text` key named among them, "fixed with the chapter" |
| declaration kinds | open, the encoding's | open, the encoding's |
| the vault entry's form | open, the encoding's | form written (`entry`); only its encoding open, with `amount`, `rail`, `paid` and the declarations' values |
| the specification name `MONEY` | the chapter's name, computed from its text (Development, rule 26; the frame, §9), waiting for the frozen text | fixed at the freeze by the frame's recipe; named at inside key 0 and by declarations |
| payment commitment | the payment cMIP's and its Modules' | same, with task 6 named |
| rail proof and vault-source formats | each Module's | same |
| the unit's name | the act id of its specification; text is Development's | same |
| no custody declaration and a replaced vault entry | not listed | open: both facts stated, nothing decided (the lead) |
| pending and unknown | not listed (rule 9 gives unchecked) | open: translated as unchecked (the lead) |
| "meets" | not listed (rule 15 gives at least the amount, in the unit) | open: same unit, not below (the lead) |
| two invoice ends | not listed (rule 14 gives a fork, rule 15 one answer per end) | open: settled where either settles (the lead) |
| entry paid against the routing answer | not listed (rule 5 gives not valid) | open: shown or not shown, settling nothing (the lead) |
| bounds | not listed | no bound on amount, rails, entries or proof length |
