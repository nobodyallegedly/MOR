# The MIR: report of the third closing pass, session C3

*The scribe's, 12 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from 6068b32a (C2's last commit; C2's report is in this file's history there). Commits: 6e48d9a (stage 1, his two), da653e3 (stage 2, from the Fable window), 3b9c957 (stage 3, from the Dubs), d891869 (stage 4, the sentences least understood, and the media type), and the commit that carries this report (stage 5, the check). Only `docs/mir/` was touched, and in it only `MIR.md` and this file; the companion was not.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

His two warnings, quoted, kept where they stand, at the head of Agreements' part and in the frame's §8: "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

His words for this pass, quoted from the ledger at 7f286294: "It is fine." ("Three traps on the way out are stated as costs, not fixed by rules", 12 December); "Agreed. It need a Mor identity tied to it" ("The payer is a MOR identity tied to the payment", 12 December); "That’s all that MOR1 sees, plus a pointer to the other protocol." (11 December); "MOR stops at what it can compute."; "The key was not kept safe, the vendor did everything right."; "Trying to make MOR1 perfect will slow MOR down."; "It’s not a tutorial on how to use Mor. It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it". What is placed is the MOR lead's note, `docs/lead/notes/2026-12-12-answers-reactions.md` on main, every line of it the lead's, to check.

The four readings were read where they are: `docs/reactions/2026-12-12-simulation-fable-reactions-to-the-mir.md` on main, and the three Dubs' `reactions-to-the-mir-2026-12-12.md` in Dubsar's repository at 0ff41ca (`reports/dublaw/`, `reports/dubpay/`, `reports/dubweb/`), cloned read-only outside this repository. All four were reachable.

## In plain words

Four readers took the whole draft cold, and none found a thing the old texts did that cannot be rebuilt above the core. What they found were places where the text was silent about a cost, said something the bytes do not show, or was worded so as to mislead. This pass wrote, where each rule stands, the sentence the lead gave for each. Seven costs are now said plainly, each once, each marked for him to read: someone robbed of both keys has no act left; Terms whose keepers vanish become unreadable for good; the default way to end an agreement needs every party; the payment to an invoice addressed to nobody shows only that money arrived; an agreement as payee has one pointer and nothing more; anchored Terms count nothing before they are anchored; and a lost signing key with a vanished single home and no auditors leaves an identity that can be read and never bound. Two answers change, as given: the payer is the identity the invoice names in `to`; and a body's cMIP must always say what obligations there are, "none" included. Four sentences that two readers each could not follow are said again plainly. A media type is now a cMIP like any other, and kind 3 is retired. No byte of any act moved but that retired kind, no rule was added or removed, and nothing was written for the items set aside for Dubsar and the codemeister.

## THE TABLE

Every item of the note's five sections. "Line" is the line of `MIR.md` after the pass.

### Section 1, his

| Item | Placed | Where | The sentence written |
| --- | --- | --- | --- |
| The robbed | yes | Identity, §2, beside **Owner** (line 189), where a newcomer reads first | "*Stated cost:* whoever holds both keys is the owner: an identity taken with both keys can be ended, rotated or linked only by whoever took it, and the core has no act by which the one robbed says so (the MOR lead's wording; to check: Nobody, allegedly's to read)." |
| One keeper | yes | Agreements, 5.8.1, the rule that names a keeper (line 1882) | "*Stated cost:* where the keepers the Terms name can no longer be reached, every answer that needs them is unchecked for good (5.8.3), a filling's standing (5.10.6) and the dissolution (5.5.3) with it; naming one keeper is naming that risk (the mark)." |
| The default ending condition | yes | Agreements, 5.5.2(e) (line 1860) | "*Stated cost:* the default needs every known party's signature, so it can never be met once one of them can no longer sign (the mark)." |
| The payer | yes, **changes an answer** | Money, §2's answers, the invoice table's `to`, rules 11, 12 and 16; Agreements, task 18's row | below, "His two" |

### Section 2, the lead's, from the Fable window

| Item | Placed | Where | The sentence written |
| --- | --- | --- | --- |
| The end's pointer | yes | Identity, §4.7, after "An end gives no authority, and moves nothing." | "Its pointer is the holder's own claim, made by the chain key, and shows nothing of the other side: a link confirmed while the identity was alive is what shows both sides (rule 14). In his words: "That’s all that MOR1 sees, plus a pointer to the other protocol."" Development's rule 27 read with it: it says only that an identity leaves "by its end", nothing of the pointer; not edited. |
| Nothing counts before anchored | yes | Agreements, 5.8.5, at its end | "*Stated cost:* under Terms that name an anchoring, nothing counts before it is anchored; the parties choose that by naming an anchoring. An act's anchoring shows that it existed by a point: a verifier can show that an act was anchored at a point, never that it was made after one (the mark)." DubLaw's case 4 is the second sentence; "anchored at" is written as a verb, not as an answer word (a question, below). |
| Chain key kept, signing key lost, single home gone, no auditors | yes | Identity, rule 52 (line 755); rule 52 stays a SHOULD | "*Stated cost:* an owner who kept the chain key, lost the signing key, and whose only home vanished without a closure, with no auditors declared, can re-home, and nothing binding may rest on the result, for good (§4.11, "Re-homed without audit") (the mark)." |
| A client keeps its owner's own chain acts | yes, **client conformance widened by a clause** | Identity, rule 32 | "…and both seeds, with the owner's own identity-chain acts from the genesis on, which a new home needs to check a rotation (rule 18), SHOULD be backed up." (was "and both seeds SHOULD be backed up"); no SHOULD added |
| What an ended identity is owed | yes | Identity, §4.7's included commentary, beside "what the identity owes in agreements stays standing after its end." | "What it is owed stays owed, and is met only as the agreement's words say." |
| T6, T2, Part 2 item 1, the rest of Part 2 | no | — | for Dubsar (below) |

### Section 3, the lead's, from the Dubs

| Item | Placed | Where | The sentence written |
| --- | --- | --- | --- |
| DubLaw 1, DubPay part 1 | yes | Agreements, task 18's row and §6's bullet; Development, §5 and §6's bullet | "A cMIP that reads parts names them in its own parameters; the core gives no form" (each was "not given") |
| DubLaw 2, the silent body | yes, **changes an answer** | Agreements, task 18's row, Produces; 5.5.3 | below, "The two that change an answer" |
| DubLaw 3 | yes | Agreements, task 23's row, Produces | "A kind's cMIP declares what it needs as every cMIP does (Development, §3, field 14; 5.8.4); where the Terms the Statement is made within do not supply it, the kind's answer is **not shown**, naming the need" |
| DubLaw 5, DubLaw 6 | no | — | nothing in the core (the note) |
| DubPay 3, DubWeb (2, item 6 of its list) | yes | Envelopes, rule 23 | "Said through the fields Money has: money that lands on the uploader's own pointer or vault (Money, rule 5), where Money's routing gives the uploader's payments to land (Money, rule 3), and answers no invoice serving an agreement (Money, §3, the invoice's `serves`), is the uploader's, unsplit; a bake decides nothing of money." (was "(a payment naming the bake, Money) … What a payment names decides: one naming the bake is a bare bake's, whatever agreement also sells that bake;") |
| DubPay 4 | yes | Money, rule 4, second paragraph | "*Stated cost:* a payee that is an agreement has one pointer, no vault and no routing by amount (the mark)." |
| DubPay 5 | yes | Money, rule 17 | "in a unit that no rail of its pointer carries, as the rail Module's specification states in its words, and no entry of its vault carries" |
| DubWeb 2.1 | the line only; the proof **not written** | Identity, §6 | "…not in this draft, and to be written before the freeze: without it, a rotation makes earlier acts unchecked to a reader who cannot rebuild the line. … (to check: the codemeister's to write, in a session of its own)." |
| DubWeb 2.3 | yes | Identity, rule 14 | "clients MUST NOT display it as a link, wherever they show it" (was "next to the identity it names") |
| DubWeb 2.4 | yes | Identity, rule 12 | "anyone can query the home, where its client speaks the home's transport (§6, "How a home is queried")," |
| DubWeb 2.5 | yes, **client conformance widened by a clause** | Identity, rule 29's paragraph, after the escape's sentence | "*Client conformance:* so it does for a rotation that carries an end (§4.7), a closure (rule 50) or a change of homes." |

### Section 4, the sentences least understood

Four rewritten, the rest listed: below, "The sentences least understood".

### Section 5

| Item | Placed | Where | The sentence written |
| --- | --- | --- | --- |
| A media type is a cMIP of kind 0, field 2 declaring task 5; kind 3 not given again, never reused | yes | Development, §2 ("a cMIP (a media type among them)"), the CDDL comment of field 0 ("0 a cMIP, a media type among them … 3, 6 and 8 are not given, and never reused"), "Numbers never reused" ("kinds 3, 6 and 8"), the kinds table's row 3 ("not given | no | draft 12's media type; a media type is a cMIP, kind 0, whose field 2 declares task 5; the number is never reused"), the paragraph after it, "A media type" ("A media type is a cMIP, kind 0, whose field 2 declares task 5: …"; "Draft 12 gave it a kind of its own, 3, which is not given again, and never reused."); Envelopes, §2's **Media type**, read with it ("a cMIP, kind 0, whose field 2 declares task 5 (Development, §3)") | C2's mark at Development's §6 cleared: the bullet "Which tasks a media type of kind 3 declares" removed |

**Totals.** Section 1: 4 placed, 0 not placed. Section 2: 5 placed, 4 not placed (T6, T2, Part 2 item 1, the rest of Part 2). Section 3: 10 placed (DubWeb 2.1 as its line only), 3 not placed (DubLaw 5, DubLaw 6, DubWeb 2.1's proof). Section 4: 4 rewritten, 37 listed and not touched. Section 5: 1 placed. In all: 24 placed, 7 not placed, 37 listed.

## His two

**The three costs, as written** ("It is fine."), each once, each marked "the MOR lead's wording; to check: Nobody, allegedly's to read":

1. Identity, §2, at **Owner**: "whoever holds both keys is the owner: an identity taken with both keys can be ended, rotated or linked only by whoever took it, and the core has no act by which the one robbed says so".
2. Agreements, 5.8.1: "where the keepers the Terms name can no longer be reached, every answer that needs them is unchecked for good (5.8.3), a filling's standing (5.10.6) and the dissolution (5.5.3) with it; naming one keeper is naming that risk".
3. Agreements, 5.5.2(e): "the default needs every known party's signature, so it can never be met once one of them can no longer sign".

No rule changed for them.

**The payer** ("Agreed. It need a Mor identity tied to it"). **It changes an answer**: who decides a payment's purpose where the rail's proof does not bind it, and whose refund route counts.

Before (Money, rule 11): "for the purpose, where field 13 does not hold it, the payer's receipt decides, and the payee's contrary receipt is **not valid**, naming this rule, and stays shown beside it;" with nothing saying who the payer is, so a stranger holding a public proof counted as the payer.

After (Money, rule 11): "**The payer** is the MOR identity tied to the payment: the identity the invoice a receipt answers names in `to` (rule 8); a receipt the payer brings in is one that identity signs. In his words: "Agreed. It need a Mor identity tied to it"" and "for the purpose, where field 13 does not hold it, the payer's receipt decides, and the payee's contrary receipt is **not valid**, naming this rule, and stays shown beside it; where the invoice names none in `to`, no receipt decides the purpose: the purpose is **not shown**, naming this rule, and no refund route counts (rule 16); where two payers' receipts of one payment name different purposes, the same answer;", then, once: "*Stated cost:* a payment on a rail whose proof does not bind the purpose, to an invoice addressed to nobody, shows that money arrived, and not what it was for (the mark)."

Every place "the payer" or "payer" stands in Money, read against the invoice's `to` (lines after the pass):

- 1316 (§2, the rail Module: "on which the payer pays"): the role, unchanged.
- §2's answers, **Not shown**: "and of a payment's purpose, where no receipt decides it (rule 11)", added (the line names the purpose, not the payer).
- 1401 (the invoice's `to`): "the payer it is addressed to"; its "Read by" now "rules 8, 11, 16".
- 1415 (the receipt's `refund route`: "counted only in a receipt the payer brings in"): true by rule 11; unchanged.
- 1431 (header line M2: "only in a receipt the payer brings in"): the header's own text, not edited; true by rule 11.
- 1455, 1457 (rule 3: "the bytes the payer sees", "a payer's client"): the role, unchanged.
- 1469 (rule 5: "A payer whose rail the payee does not accept"): the role, unchanged.
- 1483 (rule 8: "naming no payer, or name in `to` the payer it is addressed to"): the source of the tie; unchanged.
- 1495 (rule 11: who brings a receipt in; **The payer**): the definition, added.
- 1502 (rule 11, the purpose): as above.
- 1506 (rule 11: "Where a payer holds a valid proof … the payer's receipt alone shows the money arrived"): unchanged; with no `to` there is no payer, and this sentence then says nothing (a question, below).
- 1510 (rule 12: "nothing more of the payer"; now "The payer is read from the invoice's `to` (rule 11); any other link to the payer's MOR identity is the payer's to add, by an act of the payer's own; a payee adds none beyond that `to`.", was "A link to the payer's MOR identity is the payer's to add, by an act of the payer's own; a payee adds none.").
- 1512 (rule 12's stated cost: "where it names no payer, it names nobody"): unchanged.
- 1536 (rule 16): "A receipt the payer (rule 11) brings in MAY name a `refund route`"; "A refund route in any other receipt, the payee's among them, is shown, and counts for nothing." (was "in a receipt the payee brings in").
- 1543, 1552 (rule 17, the payer's wallet; task 16's row, "the bytes the payer sees"): the role, unchanged.

Agreements, task 18's row, where it reads met from a receipt: "…and a cMIP that waits for the invoice end states that cost; there, the payer is the identity the invoice names in `to` (Money, rule 11), and where Money answers the purpose not shown, met is not shown from that receipt." No other place in the MIR speaks of the payer but the header's list of what a template never carries (the frame, §7), untouched.

## The two that change an answer

1. **The payer**, above. A receipt to an invoice that names no `to`, on a rail whose proof does not bind the purpose, decides no purpose: **not shown**, and no refund route counts; two payers' receipts of one payment naming different purposes, the same. Placed as given and no further.
2. **The silent body** (DubLaw 2). Task 18's row, Produces: "among them, in every case, the part about obligations, which a body's cMIP MUST give, "none" being an answer, and, for each obligation, met or not met, …". 5.5.3, read with it: "where it gives no part about obligations, which task 18 asks of every body's cMIP, "none" being an answer, a verifier answers **not shown** for the dissolution, with the reason that the body gives no such part;". A body whose cMIP answers "none" leaves no open obligation, so its agreement is shown dissolved once its ending condition is met; a cMIP that gives no such part keeps "not shown". One requirement on what a cMIP produces: MUST 70 → 71.

## The sentences least understood

Read from the four files' lists (DubLaw's ten, DubPay's eight, DubWeb's nine; the Fable window's file has no such list, its Part 2 being for Dubsar) and the two strangers' before them (C1's ten and its runners-up, in this file's history at 3d195b40; D1's ten, at e1791376).

**Named by two readers, rewritten, sense unchanged:**

1. The frame, §6 (DubLaw 1, DubWeb 1, C1's runner-up). Before: "that a record which decides status or money counts only alongside something the party who benefits cannot produce alone;". After: "that a record which decides someone's status or money counts only together with something that the party it benefits could not have produced alone;". What a "record" is, which readers also asked, is not answered: that would change the sense.
2. Money, rule 16 (DubPay 6, C1's runner-up). Before: "A payment to the refund route a payer's receipt names meets rule 5's first two conditions as a payment to a rail of the payer's own naming; the third does not apply to it, and any bound on it is the payer's routing cMIP's (task 16)." After: "A payment to the refund route a payer's receipt names is read by rule 5 as if the payer had named that route as its own pointer entry: the first two conditions are met by that route, as the payer's own; the third, the routing, does not apply to it, and any bound on it is the payer's routing cMIP's (task 16)."
3. Agreements, 5.5.5 (C1 9, D1 9, the same test in its earlier wording). Before: "Where they name none, knots alone order them (5.13): one attempt is shown after the other where it meets the ending condition only by counting signatures shown after the other's acts." After: "Where they name none, knots alone order them (5.13): one attempt, B, is shown after the other, A, where B meets the ending condition only when signatures shown after A's acts are counted, and does not meet it without them."
4. Agreements, 5.9.1 (DubLaw 7, DubPay 8). Before: "A payment out is placed as a payment in: by a Statement made for the agreement, naming the payout's receipt in `settlement`, anchored." After: "A payment the agreement makes is placed in order the same way as one it receives: by an anchored Statement, made for the agreement, that names the payout's receipt in `settlement`." Which power that Statement needs, which both asked, is not answered (a question, below).

**Named by two, already met before this pass, not touched:** the task's definition (C1 2, D1 3: rewritten by C2, item 8); the anchoring of a commitment (C1 7, D1 7: removed by C2, item 3). **Named by two as one passage, different sentences, not touched:** Identity, §4.5, "What stops a chain" (C1 6, the reason "evidence that cannot be checked"; D1 6, the order of reasons).

**Listed, not touched (37):** DubLaw 2 (5.5.3, "the later of"), 3 (E24's two key 11s), 4 (task 20, "the acts its fields name"), 5 (5.8.3, "alone could hold"), 6 (5.1.1 and 5.6.3), 8 (task 18, task 20's answers), 9 (5.14.1), 10 (the frame, §5, **Disputed**); DubPay 1 (5.9.2), 2 (Money, rule 4), 3 (Money, rule 11, "made for it"), 4 (Money, rule 5's second condition), 5 (task 18, the ground), 7 (5.8.2, "held anywhere else"); DubWeb 2 (the frame, §6, "that party"), 3 (Identity, §4.6, "following"), 4 (Identity, rule 17), 5 (Identity, "Which value counts", 2), 6 (Envelopes, rule 23: met by section 3's item), 7 (the frame, §3, "acts on"), 8 (the frame, §7, field 0), 9 (Development, rule 10); C1 1 (met by C2), 3 (the frame, §7, Matching), 4 (Identity, §3, an entry's chain), 5 (home receipt check 4, "alone"), 6 (above), 8 (5.2.6: met by C2, item 5), 10 (5.10.6, "toward the holder"), and its remark on "§5" (met by C2, item 5); D1 1 ("taken"), 2 (the direction rule), 4 ("universal on the protocol"), 5 (home receipt check 5), 6 (above), 8 (the custody cMIP), 10 ("It is not shown as after them": no longer in the text).

## What was removed

| What | Where | Why |
| --- | --- | --- |
| The bullet "Which tasks a media type of kind 3 declares", with its mark | Development, §6 | answered: section 5 |
| "3 a media type" in field 0's CDDL comment; "media type | yes | MAY carry 4" in the kinds table; "a media type" in §2's list of kinds; "(kind 3)" in the media type's heading; "Draft 12 gives it a kind of its own, kept here (§6)." | Development | section 5: kind 3 not given again |
| "(a payment naming the bake, Money)"; "What a payment names decides: one naming the bake is a bare bake's, whatever agreement also sells that bake;" | Envelopes, rule 23 | DubPay 3, DubWeb: said through Money's fields |
| "not given", four times, of how a cMIP names a part | Agreements, task 18 and §6; Development, §5 and §6 | DubLaw 1, DubPay part 1 |
| "next to the identity it names" | Identity, rule 14 | DubWeb 2.3 |

## For Dubsar

Not placed, by the note: the Fable window's T6 (Text acts and private deliveries carry no header), T2 (a relay's answer cut short), Part 2, item 1 (the redundant assent that forks), and every other item of its Part 2; DubLaw's cases 5 (a pair power for Money's types) and 6 (one keeper's identifier is its operator): nothing in the core.

## For the codemeister

- **DubWeb 2.1**: the shorter proof that an act lies within a kept ancestry (the running summary's peaks and a path), not written; Identity, §6's line now says it is to be written before the freeze, and why, marked "to check: the codemeister's to write, in a session of its own".
- **Kind 3**: no longer given, never reused; a media type is a kind-0 cMIP whose field 2 holds 5. A vector or a decoder that writes kind 3 moves with it.
- Rule 14's wording ("as a link, wherever they show it") and task 18's requirement (the obligations part, "none" an answer) are what a vector of a body cMIP or a client would now test.

## For the adversarial review

C2's five, carried, untouched, each of which would move bytes or remove a field ("Trying to make MOR1 perfect will slow MOR down."): a home's log beside the operator's sequence; `objects` chains no part defines; 5.7.1's `previous` beside `prev`; the invoice's `to` beside the outside's key 6 (now also the payer's tie); the refund route beside the payer's own pointer.

## The marks remaining

By script, after the pass, 21 marks (14 before):

- **Nobody, allegedly's to read** (the lead's wording), 17: old, 10: the frame, §6 (line 80); Text, rule 6 (919); Envelopes, the anchoring Module (1283); Money, M1's comparison (1430), M4 (1433), the trust column (1547); Agreements, `for` is one field (1775), 5.6.4 (1873), 5.8.5's three things (1886), 5.12.10 (1910, his reading of the lead's wording). New, 7, the stated costs: Identity, Owner (189), rule 52 (755); Money, rule 4 (1461), rule 11 (1508); Agreements, 5.5.2(e) (1860), 5.8.1 (1882), 5.8.5 (1886).
- **The codemeister's**, 4: old, 3: the bake's field 9 (1292); fields 14 to 16 and kinds 9 and 10 (2171); C5's word `implements` (2175). New, 1: Identity, §6, the shorter proof (821).
- **The MOR lead's to say**, 0: the kind-3 mark (C2's) cleared.

Not marks, as C2 counted: the head's description of the marks (line 3), "waits on" (39), "to check" as a verb (466, 651, 1968).

## Flaws found

- **A receipt with no payer** (Money, rule 11). The stated cost says a payment to an invoice addressed to nobody "shows that money arrived"; rule 11's sentence "Where a payer holds a valid proof and the payee has brought in no receipt, the payer's receipt alone shows the money arrived" gives that showing to the payer's receipt, and with no `to` there is no payer. What shows it then is the rail Module's answer on the proof (rule 9: "The answer states the amount the payment moved … and the entry it reached"). Not edited; a question, below.
- **Who brings a receipt in** (Money, rule 11, first sentence): "the payee that received, or the payer that paid"; rule 12's stated cost has anyone holding a push rail's proof bring one in. With the payer now an identity named in `to`, a third signer, neither, is plain. Not edited: it was so before, and the stated cost says it.

## What needs a choice

For the MOR lead, one batch, each with a lean and the principle line it rests on:

1. **"Two receipts of one payment name different purposes."** Written "two payers' receipts": read bare, it would make every disagreement between the payer's receipt and the payee's "not shown", against the same bullet's "the payer's receipt decides". Lean: keep "two payers' receipts". Principle: "Are you creating rules for exceptions that are covered by logic?"
2. **The refund route with no `to`.** With the payer the identity in `to`, a receipt to an invoice naming none has no payer, so no refund route counts whatever field 13 holds; your note names the case beside a proof that binds no purpose. Nothing more was written; rule 16's last sentence now reads "any other receipt, the payee's among them". Lean: keep. Principle: "Agreed. Whatever the verifier can do alone is always best."
3. **A receipt with no payer shows money arrived by rule 9** (the flaw above). Lean: nothing written; rule 9 already says it. Principle: "Are you creating rules for exceptions that are covered by logic?"
4. **Rule 23 without "whatever agreement also sells that bake".** Money landing on the uploader's own pointer that answers an invoice serving an agreement is no longer the uploader's by this rule. No computed answer changes, since no field named a bake. Lean: keep, as given. Principle: "It”s often my reply “use the core differently then."
5. **"Anchored at" as a verb.** Your item reads 'a verifier answers "anchored at", never "made after"'; written "a verifier can show that an act was anchored at a point, never that it was made after one", so that §5's closed list gains no word. Lean: keep. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
6. **5.9.1's power** (DubLaw 7, DubPay 8: which power the payout's Statement needs; one Statement per payout). Rewritten plainly, the question not answered. Lean: nothing in the core: 5.6 and task 20 answer it as for any Statement made for the agreement, and `settlement` holding one receipt says one per payout. Principle: "Are you creating rules for exceptions that are covered by logic?"
7. **Where the one-keeper cost stands.** Your note says "at `keeper` and 5.8"; said once, at 5.8.1, not in §2's definition or §3's row. Lean: keep. Principle: "It’s not a tutorial on how to use Mor. It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it" (his line on commentary, in the ledger).

**His alone, set apart, no lean:** none new. The seven new stated costs are his to read, as listed under "The marks remaining".

## The check

By script (in the scribe's scratch, not the repository), on `MIR.md` after the pass against the file at 6068b32a:

- Every new stated cost carries the mark "the MOR lead's wording; to check: Nobody, allegedly's to read": 7 new stated costs (14 in all, 7 before), 7 marked. The mark's exact string: 2 → 9. Pass.
- "The payer" in Money read against the invoice's `to`: every place listed above. Pass.
- The forbidden words: clock, time, MICS, MIP, collective, succession, xtype, void, "disputed by", "judge" (of anything), `envelope` as a field, `envelope_at`: 0 each, before and after. Pass.
- Every answer word is in the frame's §5: the words used by this pass's sentences (not shown, unchecked, valid, not valid) are the frame's; "anchored at" is not used as an answer (question 5). Pass.
- His quotations: the two added ("That’s all that MOR1 sees, plus a pointer to the other protocol."; "Agreed. It need a Mor identity tied to it", the typo kept) and every earlier one introduced "In his words" or "In the words of Nobody, allegedly" are word for word in the ledger at 7f286294. Pass.
- No word defined twice: **The payer** is defined once (Money, rule 11); the bold words defined in more than one list (the answers each part lists, "Length bounds" in two §6s) are the same before and after. Pass.
- Citations across chapters ("Chapter, rule n", "Chapter, §n", "Chapter, task n", "Agreements, 5.n.m"), by this session's script: 551 before, 556 after, all resolving to a rule, a rule named as not written, a numbered rule of Agreements or one named as not given, a section heading or a task row of the chapter named. Pass. (C2's script counted differently: 611 on the file before.) The citations inside a chapter that this pass added (Identity: rules 14, 18, 50, §4.7, §4.11 "Re-homed without audit", §6 "How a home is queried"; Money: rules 3, 5, 8, 11, 16, §3; Agreements: 5.5.3, 5.8.3, 5.8.4, 5.10.6; Development, §3, field 14) each name what is there. Pass.
- The seven chapters' cuts are canonical by `text::check` after the edits: all seven, and the whole text. Pass.
- Rules: every rule (Identity 49, Text 14, Envelopes 27, Money 17, Development 22), numbered rule of Agreements (49), numbered table row (tasks, types and kinds: 58 by this script, kind 3's row kept, its text changed) and header line (25) present before is present after; none added. Pass.
- MUST 70 → 71: task 18's requirement (DubLaw 2). MUST NOT 37 → 37: rule 14's MUST NOT reworded (DubWeb 2.3), not added. SHOULD 22 → 22: rule 52 still a SHOULD; rule 32's clause adds none (its one SHOULD now covers the chain acts). MAY 63 → 62: kind 3's row, "MAY carry 4", gone with the kind (section 5). The two client-conformance clauses (rule 32; the end, a closure or a change of homes at rule 29) add no MUST, SHOULD or MAY. Pass.
- Nothing forbidden: no key, signing word, address, onion address, port, access detail, personal name or nickname; no line ends in a space. Pass.
- Only `docs/mir/` touched (`MIR.md` and this report). Pass.

## The counts

The whole MIR: 334,576 bytes, 2,177 lines, 60,402 words (`wc`) before; 339,103 bytes, 2,178 lines, 61,207 words after.

| Chapter | Bytes before | Bytes after |
| --- | --- | --- |
| The frame | 33,421 | 33,448 |
| Identity | 75,408 | 76,831 |
| Text | 14,223 | 14,223 |
| Envelopes | 43,886 | 43,980 |
| Money | 35,954 | 37,136 |
| Agreements | 93,265 | 94,839 |
| Development | 38,406 | 38,633 |

## The hashes

Computed last, after every other edit of `MIR.md`, by a scratch crate calling `Spec::mir_file_hash`, which gives C2's `9ac53033…fd0e` on the file at 6068b32a:

- Tagged, by `Spec::mir_file_hash`: `3c15953cb3d9395947d2f585f1c99941fda7c0bd0817d0cdad8e2e34cee1ccc7` (before: `9ac530333c01ee76641c4928fe8e63d1c62833400ce0bc57462961e42062fd0e`).
- Plain sha256 of `docs/mir/MIR.md`: `c578914cc787e147e4aef60c2a02450ae679551c200484c892e1293c69c73d34` (before: `bb1140be383e3c56ca54bc0e487c1318ff80049338c4ac7afd84df176e0d38f9`).
