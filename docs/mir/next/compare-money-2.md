*A comparison reader's record of work, not a decision. Second comparison of the current Money chapter (`docs/mir/MIR.md`, lines 1340 to 1615) with the revised new one (`docs/mir/next/MIR.md`, line 902 to the end), with the data file `docs/mir/next/money-data.md` and the new frame (lines 1 to 290). The current chapter is described in the reader's own words and never quoted. Nothing here proposes wording or ranks the two texts. Line numbers of the new chapter are those of `docs/mir/next/MIR.md`.*

# Money: second comparison

## 1. Rules by number

Both chapters write every number from 1 to 17 and no other. Where the current chapter gives an answer word to a verifier's check without a strength word, and the new one adds MUST to the same check with the same answer, the row counts it as SAME. STRONGER means the new chapter adds checks, answers or strength words to the same decision; CHANGED means some case now gets a different decision or answer.

| # | current rule, described | new rule, described (lines) | verdict |
| --- | --- | --- | --- |
| 1 | The counting pointer is the latest of an unbroken line from version 1, each naming its predecessor in `previous`, all signed for one `payee`. Two pointers with one predecessor, or two with none, are a fork: a client falls back to the last pointer before it and shows the fork to the owner; a later rotation that keeps one side settles it (Identity, rule 33). Which pointer is latest is answered as shown (stated in §2). No strength word. | A verifier walks the chain from version 1, each act naming the one before and carrying its version plus one, all for one `payee`; the latest act of an unbroken, unforked chain counts and its `rails` are the flow. Fork defined the same way; a client falls back to the last act before it and shows it to the payee, who resolves it by rotating; a fork behind an act a later rotation kept is resolved by that rotation (Identity, rules 33 and 34). Adds: a pointer act a rotation left out or disowned is not valid as Identity says and never counts. As shown. (1020) | CHANGED: adds the version-plus-one check; adds not valid, never counting, for a left-out or disowned pointer, where the current chapter (rule 5) answers nothing beyond the two facts; "signed" dropped from "all for one payee". |
| 2 | Pointer changed with the signing key; vault, routing and custody declarations only with the chain key, in genesis or a counting rotation (Identity, rules 7 and 31). No vault means one pot. A bare bake has no pointer: money sent to it lands where its uploader's payments land; money that reaches the uploader's own entries by routing and answers no invoice serving an agreement is the uploader's, unsplit; a bake decides nothing of money. A payment through an agreement goes as its Terms and cMIP say. Stated cost: a signing-key thief can redirect the flow until rotation (like the inbox, Identity, rule 13); paying a pointer later disowned is a dispute for people, Money stating facts. Two included commentaries: the vault and chain-key routing are the protection against a stolen signing key; the uploader of a bake, even of another's work, receives its payments, others' claims showing only through Agreements. | Same split of keys and same one-pot case. Adds a verifier MUST: read the vault from the payee's counting identity chain, the latest vault declaration held, and the flow from the counting pointer. Same bake reading, with "baker" for uploader. Agreement payments go as Terms and the cMIPs they name say (rule 4). Stated cost kept and extended (payments in the window went where the thief pointed; the vault is beyond the signing key). Both commentaries kept in one italic paragraph, not labelled as included commentary. (1022 to 1024) | STRONGER: one verifier MUST added; the rest the same decision. |
| 3 | Where a payment lands is the receiver's to say: with a routing cMIP declared, the entry is its task 16 answer, from the bytes the payer sees; with none, the flow. Client conformance without strength words: a payer's client works out the entry before paying, on both rail kinds, from pointer, vault and routing as the chain stands, pays only there, and says so before paying if it cannot run the declared routing cMIP. | Same decision. A verifier MUST take the routing answer as task 16 gives it; empty socket gives the flow by default, the counting pointer's `rails` in preference order. Client conformance now in MUST: work out the entry, pay there and nowhere else, say so if the cMIP cannot be run. Adds: no verifier can check where a client meant to pay; a receipt to another entry is read by rule 5. (1026) | STRONGER: client rule gains MUST; verifier MUST and "by default" added. |
| 4 | Any of the four acts MAY be made for an agreement: it carries `for` and nothing more of the agreement, signed by whoever acts for it. Counting in the agreement's name is Agreements' (5.6.1(b), task 20). Money answers from its own facts (signer, amount, entry, a receipt meeting an amount) and shown, naming the agreement, for the rest; settled, closed or invalid in the agreement's name is never Money's alone. An agreement holds a pointer only through acts made for it; what it lacks and where money owed to it lands are Agreements' (5.1); who writes its first pointer and what settles a fork with no rotation are Agreements'; Money shows and decides nothing. | Same MAY, same carrying of `for`, same signer, same split of answers, same never-alone sentence. Adds that a pointer or invoice so made names the root in `payee` (the current chapter says this in its format tables and §3), that the three declarations are an identity's and the agreement's equivalent is its Terms', and that this part specifies no single way for where an agreement's money lands. No Agreements rule numbers cited. (1028) | SAME |
| 5 | A receipt counts only where three conditions hold: (1) the Module in `rail` is the one of the entry `paid` names, and the entry the Module's answer states is that entry; (2) that pointer or vault is the payee's own (vault in the payee's chain, or pointer whose `payee` names the payee) and counts by rules 1 and 2 as the chain stood for the payment; for an agreement payee, Money reads that the pointer names it and is made for it, and answers shown on whether it is the agreement's own; (3) the entry is rule 3's. Failing (1): invalid; failing (2) or (3): not valid; each naming the rule; either counts for nothing. A payer cannot pay on a rail the payee does not accept. Where the acts held do not order the payment against a later pointer or a rotation that changed the vault or left the pointer out, (2) is not shown, the order being the reason; the rail's proof or an anchoring (task 11) would show it. A declared custody cMIP answers which receipt counts after a chain-key change, for a vault. Where the pointer or vault entry paid was left out or disowned by a rotation, Money states both facts and nothing more: neither that the receipt goes toward anything nor that it is not valid for the disowning. An invoice is settled only by an invoice end, the payee's to sign; met, not met or disputed is Agreements', shown naming the agreement. | Same three conditions (a), (b), (c), with a verifier MUST answering invalid for (a) and not valid for (b) or (c). In (b) the payee is taken as the invoice's `payee`. Same agreement reading. Same not shown on order, but only the rail's proof is named as what would show it; anchoring is gone. Custody: task 17's answer through the custody declaration; with none, the socket asks nothing and this part states both facts (open). The left-out or disowned case is limited to a payee pointer act; same two-facts answer, adding that the invoice stays not settled without the payee's invoice end. Adds: where `paid` names an act not held, unchecked. (1030) | CHANGED: (b)'s payee now read from the invoice; anchoring dropped from what orders a payment; disowned case narrowed from pointer or vault entry to pointer acts; new unchecked case; empty custody socket given a reading. |
| 6 | The payment cMIP is the one named in field 5 of the rail Module of the rail paid; no field of the three payment acts, and no field of the Terms an invoice serves, names it. | Same decision, with a verifier MUST ask task 6 through that Module. Adds: a verifier that does not implement the Module or its payment cMIP MUST answer unchecked for the proof and all that rests on it. (1034) | STRONGER |
| 7 | An invoice is signed by its `payee`. One whose `for` names the root its `payee` names is not invalid for its signer: shown, made for that agreement, Agreements deciding (5.6.1(b)). A signer who is neither the payee nor acting for a payee agreement makes it invalid. | Same, with a verifier MUST check signer against `payee`. Adds that nobody signs an invoice in a person's name (frame, §4). (1036) | SAME |
| 8 | An invoice alone binds nobody, addressed or not; it may roam or name a payer in `to`. Whether a payer owes it is never Money's: Agreements reads it from the served act (task 18), or it lives in a person's mind. Client conformance without strength word: beside an invoice addressed to its user, a client shows whether it serves an act the user signed, and which; one serving nothing the user signed is shown so. | A verifier MUST NOT read an invoice as owed by anyone. What makes it due is the served act; owing is Agreements' (task 18). Adds: this part answers shown of `serves`, naming the act, and unchecked where that act is not held; an invoice without `serves` serves nothing this part reads; `to` names the payer and nothing else here rests on it. Client rule now MUST (M3). The person's-mind alternative is gone. (1038) | STRONGER |
| 9 | The proof is checked by the rule of the Module `rail` names, as its specification gives it. The answer is valid, invalid, pending or unknown, with the Module's fingerprint and any trusted party. Anyone can run the rule. The answer states amount moved and entry reached; a Module whose proof shows neither is no rail Module. `rail` naming no rail Module: not valid; pending or unknown: unchecked; each naming the rule. A client MUST NOT treat a receipt as valid unless the proof's answer is valid. | Verifier MUST check by that rule, under the payment cMIP (rule 6). Same four words, fingerprint, trusted party; a verifier MUST keep them apart from the frame's answers. Module valid means the proof holds; pending or unknown gives unchecked, naming the Module's word. The receipt's `amount` is the Module's amount (citing rule 11). Same no-amount, no-entry and no-rail-Module cases. Adds a verifier MUST NOT report value moved except on a receipt whose proof holds. Client MUST NOT kept. (1040) | STRONGER |
| 10 | Where a rail offers no proof anyone can check (card, bank), the Module's rule MAY rest on a named trusted party's signed confirmation; the answer MUST name that party. | Same MAY and MUST; the party is one the specification names. Adds: a verifier MUST carry the name with every answer that rests on the proof; such a receipt proves what that party states and no more. (1042) | STRONGER |
| 11 | A receipt is signed by whoever brings it in, payee or payer; an agreement side's receipt is made for it. Both are evidence on equal footing. No specification signs one. The payer is the identity the answered invoice names in `to`; the payer's receipt is one that identity signs. One payment, one count: the Module says which payment a proof shows; two proofs of one payment count once; receipts are records, not shares. On disagreement in payee (from `paid`), invoice or amount: what field 13 binds, the proof decides and the other is not valid; purpose not bound, the payer's receipt decides and the payee's contrary one is not valid, shown beside it; no `to` on the invoice, purpose not shown and no refund route counts; two payer receipts with different purposes, the same; payee not bound, the entry the Module shows paid decides; amount, the Module's answer. A payer with a valid proof and no payee receipt shows arrival alone. Stated cost: on a rail not binding purpose, with no payer named, the core decides nothing between disagreeing receipts. | Same decisions in the same order, with a verifier MUST. Adds a definition of the payee's receipt (signer is the answered invoice's `payee`, or made for the payee agreement). Same stated cost, worded as arrival shown and purpose not. (1044, 1045) | SAME |
| 12 | A receipt carries the proof and nothing more of the payer. The payer is read from the invoice's `to`; any further link is the payer's own act; the payee adds none beyond `to`. Where the proof cannot be checked without payer-identifying data, that is a stated cost in the Module's specification, and the signer may seal the receipt (Envelopes, rule 11). Stated cost: anyone with a push rail's public proof can bring it in; with no payer named it names nobody. | Same, with a verifier MUST read the payer only from the `to` of the answered invoice, never from receipt or proof. Adds: a rail's proof names no MOR identity; which receipt is the payer's is told by its signer; with no `to`, or no answered invoice, there is no payer in MOR and no payer-reading rule applies. The stated-cost condition is now a proof that carries identifying data (not one that cannot be checked without it); signer MAY seal. Push-rail stated cost kept. (1047, 1048) | STRONGER |
| 13 | A receipt answering an invoice names it in `answers`; through it the served act and that act's Terms (5.13.2): how a payment names the Terms it read. A receipt answering none is shown, answering nothing. One invoice at most; several is a cMIP's under task 18. | Same. Adds a verifier MUST NOT count a receipt toward an invoice it does not name, nor infer answering from amount, payee or order; `answers` naming a held non-invoice: not valid; invoice not held: unchecked for what rests on it; the tie to Agreements is two knots, no cMIP answer. (1050) | STRONGER |
| 14 | An invoice end is signed by the invoice's signer. One made for the invoice's agreement by another signer is shown, Agreements deciding (5.6.1(b)). One by anyone else closes nothing (no answer word). It closes one invoice, whole. Closing with no transaction is the agreement's condition; Money checks only the signer. It closes whatever receipt it names; a non-settling receipt leaves the invoice closed and not settled. Two ends of one invoice are a fork, shown. | Same, with a verifier MUST check the signer. The wrong-signer end now also is not valid. Adds: `closes` naming a held non-invoice: not valid; invoice not held: unchecked; no receipt and no act of another layer closes an invoice. (1054) | CHANGED: wrong-signer end gains the answer not valid. |
| 15 | Settled where an end closing the invoice names in `settled by` a receipt that is valid (rules 5, 9, 11), answers that invoice, and moved at least its amount in its unit. Otherwise not settled (no end, end with no receipt, receipt failing a condition). A receipt never settles alone; no sums; parts are several invoices; excess answers nothing. The answer, settled or not, is as shown. Two ends: an answer per end beside the fork, none winning. For an agreement: computed from Money's facts, shown naming the agreement for counting in its name. | Verifier MUST answer settled on the same three conditions (citing rule 13 for answering), and MUST answer not settled, as shown, naming what lacks. Adds: an amount in one unit meets none in another; an end naming a receipt not held, or one whose proof is unchecked, gives unchecked; no act carries settled, every verifier computes it alike. Same per-end fork answer, same agreement reading. As shown is attached to not settled only. (1056) | CHANGED: new unchecked case where the current gives not settled; as shown no longer attached to settled. |
| 16 | The payer's receipt MAY name a `refund route`. Owing back is never Money's. A payment to it is read by rule 5 as if the payer had named the route as its own entry: (1) and (2) met by the route, (3) not applying; any bound is the payer's routing cMIP's (task 16). The refund payment's receipt MAY name the receipt refunded in `paid`. A refund route in any other receipt is shown and counts for nothing. | Same MAY. A verifier MUST count a refund route only in the payer's receipt; others shown, counting nothing; with no payer in MOR none counts. Owing back is Agreements', through the served act. Same rule 5 reading and same payer's-routing bound. The refund payment's receipt names the receipt refunded in `paid` (no MAY), and MAY answer an invoice serving the act that makes the refund due. (1058) | CHANGED: naming the refunded receipt in `paid` moves from MAY to plain statement; no-payer clause and invoice answering added. |
| 17 | Client conformance, two SHOULDs: the payee's client warns before signing an invoice in a unit no rail of the pointer (by its Module's specification) and no vault entry carries; a payer's wallet finding nowhere to pay under rules 3 and 5 sends an ordinary message to the payee's inbox route (Identity §3, Envelopes §4.7) saying what, in which unit and why; that message is a text act, no Money act. | Same two SHOULDs, same content. Adds that no verifier can check either. (1062) | SAME |

Verdict counts: SAME 4 (rules 4, 7, 11, 17); STRONGER 8 (rules 2, 3, 6, 8, 9, 10, 12, 13); CHANGED 5 (rules 1, 5, 14, 15, 16); WEAKER 0; MISSING IN NEW 0; ADDED IN NEW 0; DIFFERENT NUMBER 0.

### (a) In the current chapter, not found in the new one

1. §1: the current chapter lists what Money reads of each other part (Identity §2 and rules 6, 7, 31, 33, 34; the frame §3 and rule 5; Envelopes rule 15, §4.2, §4.3, §2; Text rule 14; Development §3 fields 5, 11, 13). The new §1 (906) says only by which parts an act of Money is checked.
2. §2: the current chapter defines the purpose a proof can bind as what the payment answers, namely its invoice. The new chapter uses "purpose" in §2 (912) and rule 11 (1044) without saying what it is.
3. §2: the current chapter calls a request rail a pull rail as well; the new chapter does not.
4. §2 and rail Module definition: a request rail Module whose field 13 lacks either the payee or the purpose is no specification in the current chapter; the new chapter (912) disqualifies it only when field 13 binds neither (see (c)).
5. §2: the current chapter states that two amounts are in one unit only where they name the same act id, as a definition; the new chapter says it only as a consequence inside rule 15 (an amount in one unit meets none in another).
6. §2: a unit's specification is, in the current chapter, the act of Development that publishes it; the new chapter (916) names it as the act id of a Text act that is the unit's specification.
7. §2, not a Money act: the current chapter gives it for bytes claiming a Money type and falling outside its formats; the new conventions (932) give it for a type this part does not define, leaving the outside-format case to the frame's closed formats (frame, §5).
8. Rule 1: the current chapter says all pointers in the line are signed for the same `payee`; the new rule says "for one `payee`" without "signed".
9. Rule 2, commentary: the current chapter marks its two commentaries as included commentary; the new one (1024) is an italic paragraph without that label, and the "someone else's work included" part of the second commentary is reduced to a claim of another's on that work.
10. Rule 5: an anchoring (task 11) as something that would show the order of a payment against a later pointer or rotation. The new rule 5 names only the rail's proof, and task 17's accepts list drops the anchoring too.
11. Rule 5: the current chapter's not shown case names a rotation that changed the vault or left the pointer out; the new one says only "a rotation".
12. Rule 5: the left-out or disowned case covers, in the current chapter, a pointer or a vault entry; the new rule covers only a payee pointer act.
13. Rule 5, second condition: the current chapter reads the payee's own pointer as one whose `payee` names the payee; the new one ties it to the invoice's `payee`, which leaves a receipt that answers no invoice without a payee to check against.
14. Rule 5 and rule 9: the current chapter says each answer names the rule; the new chapter does not repeat this (the frame's §5 ground covers it).
15. Rule 8: the alternative that whether a payer owes an invoice may sit only in a person's mind.
16. Rule 12: the stated cost's trigger in the current chapter is a proof that cannot be checked without payer-identifying data; the new one is a proof that carries such data.
17. Rule 13: the closing note that Money keeps only the receipt naming its invoice when one payment answers several (the new rule keeps the cMIP-under-task-18 half).
18. Rule 15: as shown on the answer settled.
19. Rule 16: the MAY on naming the refunded receipt in `paid`.
20. M2 row: the current row itself says that rule 3's entry does not bound the refund route and any bound is the routing cMIP's, never a line; the new chapter carries the bound only in rule 16, not at the header.
21. M3 row: the translated field includes the reader's assents and their `terms` field (Agreements §3); the new row says only the reader's own acts.
22. M4 row: the unit's `mact` is glossed as its specification; the new row does not gloss it.
23. §5 closing paragraph: each rail Module defines how a fresh address is obtained from a source, and the evidence that a Module carried a payment is a receipt naming it in `rail`, signed by a party (frame, §6). The new chapter has the source in the vault entry form (938) and that no specification signs a receipt (rule 11), but not the sentence that the evidence is a receipt signed by a party.
24. Task 17 accepts: an anchoring that orders the payment against the change.

### (b) In the new chapter, not found in the current one

1. Rule 1: the check that each pointer carries the previous version plus one; not valid and never counting for a pointer act a rotation left out or disowned.
2. Rule 2: verifier MUST read the vault from the counting chain's latest held vault declaration, and the flow from the counting pointer.
3. Rule 3: verifier MUST take task 16's answer; the default named "by default" as the pointer's `rails` in order of preference; no verifier can check a client's intent; client conformance in MUST.
4. Rule 4: the declarations are an identity's, the Terms standing in their place for an agreement; this part specifies no single way for an agreement's landing.
5. Rule 5: unchecked where `paid` names an act not held; with no custody declaration the socket asks nothing and both facts are stated (open); the answered invoice stays not settled without the payee's end.
6. Rule 6: unchecked, MUST, where the rail Module or the payment cMIP is not implemented.
7. Rule 7: nobody signs an invoice in a person's name.
8. Rule 8: verifier MUST NOT read an invoice as owed; shown of `serves`, naming the act; unchecked where the served act is not held; an invoice without `serves` serves nothing read here; client conformance in MUST.
9. Rule 9: verifier MUST keep the four words apart; verifier MUST NOT report value moved except on a receipt whose proof holds; the receipt's `amount` is the Module's.
10. Rule 10: verifier MUST carry the party's name with every answer resting on the proof; the receipt proves only what the party states.
11. Rule 11: a definition of which receipt is the payee's.
12. Rule 12: verifier MUST read the payer only from `to`; a proof names no MOR identity; no payer in MOR where no invoice names one, and payer-reading rules do not apply.
13. Rule 13: MUST NOT count toward an unnamed invoice or infer answering from amount, payee or order; `answers` naming a held non-invoice is not valid; invoice not held gives unchecked.
14. Rule 14: wrong signer not valid; `closes` naming a held non-invoice not valid; invoice not held unchecked; no receipt and no other layer's act closes an invoice.
15. Rule 15: unchecked where the named receipt is not held or its proof is unchecked; amounts in different units never meet; not settled names what lacks; no act carries the answer.
16. Rule 16: verifier MUST count a refund route only in the payer's receipt; none counts with no payer in MOR; owing back is Agreements' through the served act; a refund payment's receipt MAY answer an invoice serving the act that makes the refund due.
17. Rule 17: no verifier can check either SHOULD.
18. §3 conventions: no tag of this part; each act an everyday act signed with the signing key, carrying `signer`, `binding`, `prev`, in a sequence; `objects` read only for a fork; the amount form is the one every core format uses, Terms included.
19. §3 header: M1 form for a `paid` that names a refunded receipt; an explicit list of fields with no line (`rail`, `proof`, `rails`, vault entry).
20. §5: unchecked for task 16 and task 17 where the cMIP named is not held; task 16 accepts nothing a payer cannot see.
21. §6: the form of `paid` as an open value; no custody declaration as an open question; no bound on amount, rails, entries or proof length.
22. The closing answers paragraph (1064), which gathers every answer word by case.

### (c) Different answer word or strength for the same case

1. Invoice end by a signer who is neither the invoice's nor acting for its agreement: current, closes nothing with no word; new, closes nothing and not valid (rule 14).
2. Invoice settled: current, as shown; new, settled without qualifier, only not settled as shown (rule 15, 1064).
3. Invoice end naming a receipt the verifier does not hold, or whose proof is pending or unknown: current, not settled (the receipt fails a condition); new, unchecked (rule 15).
4. Payee pointer act left out or disowned by a rotation: current, Money states the facts and gives no not valid; new rule 1, not valid and never counts (new rule 5 still declines not valid for the receipt).
5. Request rail Module whose field 13 holds only one of payee and purpose: current, no specification; new, not disqualified (912).
6. Refund payment's receipt naming the refunded receipt in `paid`: current MAY; new plain statement.
7. Payer's client working out the entry and paying only there, and saying so when it cannot run the routing cMIP (rule 3): current no strength word; new MUST.
8. Client showing whether an addressed invoice serves an act the user signed (rule 8): current no strength word; new MUST.
9. Vault entry left out by a rotation and then paid: current, the two-facts answer of rule 5; new, outside the two-facts case, read by (b) and custody (rule 5).

## 2. Formats field by field

The data file matches the current chapter field by field for every format; the data column says so where nothing else is to note.

### Forms

| form | item | current | data file | new | verdict |
| --- | --- | --- | --- | --- | --- |
| amount | order | unit, then value | not given as a form (field tables only) | unit, then value | SAME |
| amount | unit | hash, act id of the unit's specification | via fields: unit by act id | hash, the unit's act id | SAME |
| amount | value | uint, in the smallest part | as current | uint, in smallest parts | SAME |
| amount | scope | Money's form | | also every core format's amount, Terms included | DIFFERENT: scope stated |
| rail | order | module, then address | not given as a form | module, then address | SAME |
| rail | module | hash, a rail Module | | hash, by fingerprint | SAME |
| rail | address | bstr, rail data only that Module reads | | bstr, what a payer needs to pay the payee there, only the Module reads | SAME |
| vault entry | items and order | unit (act id), rail Module, source | as current | unit (act id), rail Module (fingerprint), source | SAME |
| vault entry | kinds | not given; form the encoding's | as current | not given; source's form the Module's, entry's the encoding's | SAME |
| vault entry | source | descriptor or extended key, key of a node that issues one, or fixed address | as current | same three | SAME |
| paid | content | pointer act and rail in it; or vault declaration and entry in it; or the refunded receipt | as current | pointer act and rail; or a chain act carrying a vault declaration and the entry in it; or the refunded receipt | DIFFERENT: names the chain act, not the declaration |
| paid | form | not stated, not in open list | as current | the encoding's, in the open list | DIFFERENT |

### Types

| type | field | current | data file | new | verdict |
| --- | --- | --- | --- | --- | --- |
| payee pointer | `payee` | required; signer's identity or agreement root; kind not stated | as current | required; hash | SAME (kind made explicit) |
| payee pointer | `version` | required; 1 then previous plus one | as current | required; uint; same counting | SAME |
| payee pointer | `previous` | from version 2; previous pointer | as current | from version 2; hash; absent only at version 1 | SAME |
| payee pointer | `rails` | required; one or more `rail`, preference order | as current | required; `[+ rail]` | SAME |
| payee pointer | `text` | required; Text act by act id | as current | required; hash | SAME |
| payee pointer | public or private, key | public; changed with signing key (rule 2) | public | public; signed with signing key, adds to sequence | SAME |
| invoice | `payee` | required; identity or agreement root | as current | required; hash | SAME |
| invoice | `amount` | required; `amount` | as current | required; `amount` | SAME |
| invoice | `to` | optional; payer, an identity | as current | optional; hash | SAME |
| invoice | `serves` | optional; act of Agreements making it due | as current | optional; hash | SAME |
| invoice | `text` | required where `serves` absent, allowed beside | as current | same | SAME |
| invoice | public or private, key | private by default; key not stated | private by default | private by default; signing key | SAME (key made explicit) |
| receipt | `rail` | required; the rail Module | as current | required; hash | SAME |
| receipt | `proof` | required; as payment cMIP and Module define; kind not stated | as current | required; same; kind not stated | SAME |
| receipt | `amount` | required; `amount`, value the Module's | as current | same | SAME |
| receipt | `paid` | required; entry paid or refunded receipt | as current | required; a `paid` | SAME (form see above) |
| receipt | `answers` | optional; invoice by act id | as current | optional; hash | SAME |
| receipt | `text` | required where `answers` absent, allowed beside | as current | same | SAME |
| receipt | `refund route` | optional; `rail`; counts only in payer's receipt | as current | same | SAME |
| receipt | public or private, key | private by default | private by default | private by default; signing key | SAME |
| invoice end | `closes` | required; invoice by act id | as current | required; hash | SAME |
| invoice end | `settled by` | optional; receipt; absent means close without transaction | as current | same | SAME |
| invoice end | public or private, key | private by default | private by default | private by default; signing key | SAME |
| all four | read-by column | each field lists the rules that read it | as current | column absent | DIFFERENT: no read-by column |
| all four | other fields | closed format; outside means not a Money act | | no other field written | SAME |
| all four | `for` | MAY carry at inside key 11; pointer for an agreement carries the root in `for` | | carried as the frame gives; same pointer sentence | SAME |

### Declarations

| declaration | item | current | data file | new | verdict |
| --- | --- | --- | --- | --- | --- |
| vault | value | `entries`, one or more; several per unit on different rails | as current | same | SAME |
| routing | value | `routing`: cMIP by fingerprint and its parameters | as current | same | SAME |
| custody | value | `custody`: cMIP by fingerprint and its parameters | as current | same | SAME |
| all three | where, key | declarations slot, specification `MONEY`; chain key only | as current | same, kind the encoding's; chain key alone | SAME |
| all three | `for` | none | | none | SAME |

## 3. Header lines

| item | current | new | verdict |
| --- | --- | --- | --- |
| M1 translates | pointer `payee`, invoice `payee`, receipt `paid`; invoice end none | same | SAME |
| M1 kind | pointer: identity paid or agreement | pointer | SAME |
| M1 form | `mid`, or agreement and root `mact`; for `paid`, the payee of the pointer or the vault's identity, then through the act, `rail` or `entry` and position | same, plus a form for `paid` naming a refunded receipt (that receipt's payer, then through the receipt) | DIFFERENT: refund form added |
| the comparison | inside M1's row; client shows it after the value, three endings, read through to the Terms; never in a text's header; shown, not compared; no verifier reads it | separate paragraph (1012), marked client conformance; same three endings, same exclusions | SAME (moved, now labelled client conformance) |
| M2 | refund route; statement with pointer; `exists, through` the Module's `mspec`, never that a refund will be made; whether it counts is Money's answer a client MAY show beside; rule 3's entry does not bound it | same row; the MAY-show sentence after the table (1014); the bound only in rule 16 | SAME (bound sentence moved to rule 16) |
| M3 | translates `serves`, the served act's signer and `for`, against the reader's assents; shown only to a reader; never in a header; four forms | translates the same against the reader's own acts; same four forms; served act's two answers shown beside the third form (1014) | SAME |
| M4 | invoice and receipt `amount`; value, a space, the unit's `mact`; on a receipt shown, not compared; settledness MAY be shown beside | same | SAME |
| order | M1 to M4 after common lines | same, stated as an order | SAME |
| kind line | `Money, ` and type name | same | SAME |
| route to a text | pointer by `text`; invoice via served act, else `text`; receipt via answered invoice, else `text`; end via closed invoice; declarations none; no text: not valid; through unheld or unopened act: unchecked | same | SAME |
| chain line (current: line C5) | `serves`, `answers`, `closes`, `settled by`; `previous` excluded, `paid` is M1's | same, with the entry form named | SAME |
| matching | receipt without block compared with nearest block on its route, M1 by identity or agreement, the rest after "through" shown; M3, the comparison and receipt M4 shown, not compared | same, adding never written in a text's header | SAME |
| no line | payer or gift, beyond the frame's list (which already holds `to` and the declarations) | payer or gift; `to`; also `rail`, `proof`, `rails` and a vault entry named as having no line | DIFFERENT: explicit list added |

## 4. Tasks

| task | item | current | new | verdict |
| --- | --- | --- | --- | --- |
| 6 | socket | none; through the Module in `rail`, its field 5 | same | SAME |
| 6 | accepts | answered invoice if any, an amount, entry paid | same, entry as `paid` names it | SAME |
| 6 | produces | how Modules plug in, one per rail; how a payment carries what its receipt will say; how a receipt carries a proof; how a verifier checks it in the four words with trusted party | same, plus the payment commitment among them and the reading into the frame's answers by rule 9 | SAME (two mentions added) |
| 6 | default | none | none; lacking Module or cMIP gives unchecked | DIFFERENT: unchecked stated |
| 16 | socket | routing declaration | same | SAME |
| 16 | accepts | parameters; amount, unit, rail, invoice, what it serves | same, plus nothing a payer cannot see | SAME |
| 16 | produces | one entry of pointer or vault | same | SAME |
| 16 | default | flow, by default | flow, by default; cMIP not held gives unchecked for the entry | DIFFERENT: unchecked stated |
| 17 | socket | custody declaration | same | SAME |
| 17 | accepts | parameters; a receipt; the chain before and after; rail proof or anchoring that orders the payment | same, without the anchoring | DIFFERENT: anchoring dropped |
| 17 | produces | which receipt counts after a chain-key change, for a vault | same | SAME |
| 17 | default | not stated | the socket asks nothing; both facts stated (open); cMIP not held gives unchecked | DIFFERENT |

## 5. Citations from other chapters

| file and line | what it expects | new chapter | verdict |
| --- | --- | --- | --- |
| MIR.md 229 | rule 15: when settled and not settled | rule 15 is settled or not settled | LANDS |
| MIR.md 232 | §2 and rule 9: the rail's four words | §2 defines them (914); rule 9 reads them | LANDS |
| MIR.md 239 | §2: a receipt; rules 5, 9, 11: how it is checked | §2 defines receipt; 5, 9, 11 are those checks | LANDS |
| MIR.md 274 | rule 6: task 6 through the rail Module | rule 6 | LANDS |
| MIR.md 331 | §6: the key of `text` is the encoding's | §6 lists the keys, `text` among them | LANDS |
| MIR.md 697 | §4.1: the flow's stolen-key cost | no §4.1: §4's groups are unnumbered; the cost is in rule 2 under "Who is paid" | DOES NOT LAND (by section number) |
| MIR.md 1089 | rule 2: bare bake | rule 2 has it | LANDS |
| MIR.md 1268 | rule 2: where a payment lands | rule 2 (with rule 3) | LANDS |
| MIR.md 1286 | rule 2 holds what Envelopes' rule 23 would | rule 2 has the bake reading | LANDS |
| MIR.md 1618 | the citation form "Money, rule n" | numbers kept | LANDS |
| MIR.md 1628 | rule 13: what a receipt names; rule 4: Money acts for an agreement; §2: an amount | rules 13 and 4 are those; §2 defines amount | LANDS |
| MIR.md 1632 | §2: receipt, amount, unit | all three defined in §2 | LANDS |
| MIR.md 1685 | §2: a unit named by the act id of its specification | §2 (916) names it by the act id of a Text act that is its specification | LANDS (wording differs, see §6) |
| MIR.md 1757 | §2: Money's form of an amount | §2 defines the term; the form is in §3 conventions (936), as in the current chapter | LANDS |
| MIR.md 1856 | rule 4: Money's answer shown, naming the agreement | rule 4 | LANDS |
| MIR.md 1881 | rule 4: an agreement has no vault, routing or rotation | rule 4 says the declarations are an identity's | LANDS |
| MIR.md 1946 | rule 11: the receipt | rule 11 is about receipts | LANDS |
| MIR.md 1947 | §2: amount form; §5: Money's sockets | §2 term (form in §3); §5 the tasks | LANDS |
| MIR.md 1965 | rules 4 and 5: a pointer paid for an agreement, disowned; §3: `paid` | rules 4 and 5; `paid` in §3 conventions | LANDS |
| MIR.md 1972 | rule 13: a payment names the Terms through the invoice | rule 13 | LANDS |
| MIR.md 1986 | rule 11: the payer is the invoice's `to`; rule 13: several invoices are task 18's | rule 11 (payer's receipt), §2 and rule 12 (payer); rule 13 | LANDS |
| MIR.md 2006 | citation form "Money, rule n" | numbers kept | LANDS |
| MIR.md 2012 | §2: the form of an amount | as for 1757 | LANDS |
| MIR.md 2016 | §2: rail Module, payment cMIP, unit, amount | all four in §2 | LANDS |
| MIR.md 2039 | §2 and rule 9: the rail's four words | §2 and rule 9 | LANDS |
| MIR.md 2069 | §2: request rail and push rail | §2 (912) | LANDS |
| MIR.md 2105 | §2 and rule 6: payment cMIP of a Module; §2 and rule 9: read from specification not code; rule 11: field 13 read element by element; §2: a proof binding the purpose binds the invoice answered | rules 6, 9, 11 land; §2 says read from the specification; §2 does not say what the purpose is, and its request-rail sentence disagrees with Development's both-required reading | LANDS for rules 6, 9, 11; DOES NOT LAND for §2 on the purpose |
| MIR.md 2107 | §1: no rule of the core converts between units; §2: a unit's naming | new §1 does not say it (nor does the current §1 in so many words; new rule 15 does); §2 names the unit | DOES NOT LAND for §1 (LANDS ON ANOTHER NUMBER: rule 15); LANDS for §2 |
| MIR.md 2161 | §2: several rail Modules under the payment cMIP, one per rail | §2 one Module per rail; one per rail stated in §5, task 6 | LANDS |
| MIR.md 2219 | §3: Money's declaration kinds under its own name | §3 conventions (933) | LANDS |
| next 154 | route of a Money act: own `text`, or the served, answered or closed act | §3 route to a text | LANDS |
| next 164 | "not a Money act" | §3 conventions (932) | LANDS |
| next 170 | settled and not settled are Money's | rule 15 | LANDS |
| next 187 | value moved only on a receipt, as Money says | rule 9 | LANDS |
| next 227 | task 6 through the rail Module (Money) | rule 6, §5 | LANDS |
| next 233 | amounts written in Money's terms | M4 | LANDS |
| next 258 | Money's key of `text` is the encoding's | §6 | LANDS |
| next 495 | the flow's stolen-key cost (Money) | rule 2 | LANDS |
| next 723 | rule 2: bare bake | rule 2 | LANDS |
| next 745 | where a payment lands is Money's | rules 2 and 3 | LANDS |
| next 857 | rule 2 holds Envelopes' rule 23 | rule 2 | LANDS |

Count: 39 rows; 37 land in full; 1 does not land (697, §4.1); 2 land in part (2105, §2 on the purpose; 2107, §1 lands on rule 15 instead). Self-references (MIR.md 1342, next 930) are left out.

## 6. Terms

Bold in the current chapter, not defined in the new one under any name: **pending** and **unknown** as bold terms (the new chapter uses them inside the rail's four words); **not a Money act** as a bold answer (used unbolded in the new conventions); the bold sub-headings **One payment, one count**, **Where two receipts of one payment disagree**, **Before signing**, **Nowhere to pay**, **Line C5**, **Matching**, **No line** (the new chapter has these as plain text or under other names). The purpose, defined in the current chapter inside the rail Module definition, has no definition in the new one.

Bold in the new chapter, not defined in the current one: **Payee**; **Payer** as a §2 term (the current chapter bolds the payer in rule 11); **Entry**; **Payment**; **proof**; **The rail's four words** as a term; **Refund route** as a term; **Trusted party** as a term; **closes** (the current chapter bolds **Closed** instead).

Same thing, different words: uploader (current) and baker (new); pointer entry and entry; line C5 and the chain line; matching and matched lines; the owner shown a fork and the payee shown a fork; payment system outside MOR and network outside MOR on which value moves; request rail as the payee asking first (current) and the payer paying what an invoice asks (new); push rail as paying with no request and paying unasked; the act of Development that publishes a unit and the Text act that is the unit's specification (these may not be one thing).

## 7. Open items

| current | new | verdict |
| --- | --- | --- |
| keys and type numbers of the four types | type numbers, keys (with `text`), and the three declaration kinds | SAME (two current items merged) |
| routing and custody declaration kinds | merged into the item above, with the vault's kind added | SAME |
| the vault entry's form | the vault entry's form and the form of `paid` | DIFFERENT: `paid` added |
| `MONEY`, computed from the chapter's text, waiting for the freeze | `MONEY` fixed at the freeze by the frame's recipe; at inside key 0 and as a declaration's specification | SAME |
| the payment commitment | same, citing task 6 | SAME |
| rail proof and vault-source formats | same | SAME |
| the unit's name | same | SAME |
| none | no custody declaration: what a verifier answers of a receipt to a replaced vault entry (open: the lead) | ADDED IN NEW |
| none | no bound on amounts, rails, entries or proof length | ADDED IN NEW |

## 8. Internal consistency of the new chapter

1. §2 (914) says rule 9 says how each of the rail's four words is read; rule 9 (1040) reads valid, pending and unknown and gives no reading of the Module's invalid.
2. §2 (912) uses "the purpose" as something field 13 can bind, and rule 11 (1044) and the answers paragraph (1064) rest answers on it, but no place in the chapter says what the purpose is.
3. §3 conventions (940) say this part reads an entry of `objects` only for a fork (rule 1); rule 1 (1020) finds a fork by two acts naming one `previous` or two of version 1, a payload field, not `objects`.
4. Rule 1 (1020) says a left-out or disowned pointer act is not valid and never counts; rule 5 (b) (1030) requires the pointer to have counted by rule 1 as the chain stood for the payment, and rule 5 later declines to answer not valid for the disowning and the answers paragraph (1064) lists that receipt as shown; whether (b) fails for such a receipt is not settled by the text.
5. Rule 5 (b) (1030) checks the pointer against the invoice's `payee`; rule 13 (1050) allows a receipt that answers no invoice, and rule 11 (1044) defines the payee's receipt only through the answered invoice, so neither has a payee to check for such a receipt.
6. Rule 2 (1022) has a verifier read the vault from the latest vault declaration it holds; rule 5 (b) (1030) reads the vault as the chain stood for the payment; the two can name different declarations after a rotation.
7. Rule 9 (1040) says the receipt's `amount` is the Module's amount, citing rule 11; rule 11 (1044) speaks of the amount only where two receipts disagree, and no rule gives an answer for a single receipt whose `amount` differs from the Module's.
8. Rule 11 (1044) first lets field 13 decide element by element (payee, purpose or both), then gives the payer's receipt the purpose where the proof binds none and the entry the payee where the proof binds none; a proof binding only one of the two leaves the other element's case worded for a proof binding nothing.
9. Task 16 (1069) and task 17 (1070) give unchecked where the cMIP named is not held; the answers paragraph (1064) lists under unchecked only the rail Module or payment cMIP not implemented (rule 6), and rules 3 and 5 do not state these two cases.
10. The italic paragraph after rule 2 (1024) is commentary in form but is not marked as included commentary, which the frame (line 13) requires for a passage to be read as such.
11. §3 conventions (936) and §6 (1079) name a unit by the act id of the unit's specification, while §2 (916) names it by the act id of a Text act that is the unit's specification; the chapter does not say these are the same act.
