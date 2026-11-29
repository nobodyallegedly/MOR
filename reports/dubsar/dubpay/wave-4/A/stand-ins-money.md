# Money's stand-ins, for DubPay's cMIPs of wave one

> **Agreements is not to be used bare.** (Agreements, draft 26, §0)
>
> His warning (28 November, 14:06, as `docs/decisions.md` records it): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

**Every stand-in in this file is a stand-in.** Each is built on Money draft 14, which is not ready and is next to be redrafted, and on Agreements draft 26, which is a draft, not a frozen core. None is a rule of Money, of Agreements or of any core text, and none is a cMIP. When Money's redraft lands, this file is swapped, and only this file: the DubPay cMIPs of this wave cite it and never restate it.

*DubPay's session W4-A, 29 November 2026, for the Dubsar Suite lead and, through the lead, the MOR lead. A record of work and a proposal, DubPay's, not a decision. Words quoted from Nobody, allegedly, are quoted from `docs/decisions.md` on main, with the heading and time of the exchange; each "Arrived at" line there is the MOR lead's, to check. Words of the Dubsar Suite lead's order of 29 November are quoted as that order gives them.*

**The wish** (Nobody, allegedly, 26 November, 16:46): "We need to change the current wish to updating the core after the findings"

**His condition for this wave** (29 November, 12:58, as the Dubsar Suite lead's order quotes it): "All three is fine, keeping in mind that work continues on money, development, …."

**His ask** (29 November, 01:26, `docs/decisions.md`): "Let”s clean it, finish it and compile the scenarios and the cMIP questions for the Dubsar team, they’ll build on it and tell us the friction and the breaking."

**The lead's rule this file serves** (the Dubsar Suite lead's order of 29 November): "anything resting on Money or Development is a stand-in, labelled with the rule it waits for, and kept apart in its own file so it can be swapped when the redraft lands; never fold a stand-in into a cMIP's text. Your reports say which stand-ins you used."

**Marks.** *Counted*: by one of the two scripts DubPay keeps outside the repository (Limits). *Traced*: an act's or a text's own words show it, quoted or cited. *Inferred*: DubPay's reading.

**The ground read** (each branch fetched on 29 November): Agreements draft 26 with encoding 3, the companion and the report, at commit 6b058a9 of `claude/draft-26-outline-vbtvu7` (pull request 292); the header, draft 1, with its companion, `docs/header/` on `claude/header-section-mics-draft-kvusge` (pull request 433); the freeze test suite v38, `spec/03-MOR-freeze-test-suite-v38.md` on `claude/freeze-suite-v38-rewrite-n7xipv` (pull request 373); on main, `spec/MIR-money-draft-14.md`, `docs/decisions.md`, `docs/lead/handover/2026-11-29-mor-to-dubsar.md`, `docs/lead/notes/2026-11-28-for-dubsar-from-this-round.md`, and, for the fee only, `spec/MIR-development-draft-12.md`. Not ready, so stand-ins only: Money, Development, the MICS, Identity, Text, Envelopes.

---

## In plain words

1. **Draft 26 leans on Money in four places and defines none of them**: the price Terms may carry, the settlement a Statement may name, the payment that names the Terms it read, and who receives (which left Agreements for Money). Money draft 14 was written for the Agreements of draft 24, so it answers these questions for acts that draft 26 no longer has.
2. **So DubPay builds on stand-ins**: twelve of its own, one section each below, and three of v38's (payment by rail, words of sale, waterfall split), taken unchanged. Each says what it does, what in Money draft 14 it rests on, and which rule of Money's redraft it waits for.
3. **The biggest gap**: Terms have no field that names the payment cMIP or the receiver. Money draft 14 expects the agreement to name its payment cMIP in a field that is gone. The stand-in puts both in the parameters of the Terms' body socket (K1), which only that cMIP reads, and the header then cannot show them.
4. **"the payment matches the Terms" holds for the payment into a pipeline, not for what the pipeline pays out.** A buyer's payment to a split service is the whole price; each payout is a share, net of rail fees, and must never be matched against the price. The header, as written, can show a valid payout or a valid route as "not matching".
5. **A cMIP cites a stand-in by this file's path and its name, and nothing else.** When the redraft lands, the cMIP's "Runs on" line changes; the cMIP's own text does not, unless the redraft breaks a stand-in, which the swap note of each section names.

---

## 1. What Money is asked for: the list of needs

*One line each: where, the rule, field or line, what it needs of Money, and the mark. N1 to N33.*

### Draft 26

- **N1.** §2, Money draft 14: "The payment, which names the Terms it read, and the settlement that proves it (its settlement receipt); an amount, its value in its unit's smallest part and its unit by fingerprint; and the sockets by which a payment is settled." Four things asked of Money in one line. *Traced.*
- **N2.** §3.1, **Settlement**: "the signed evidence, from Money, that a payment was made. Agreements names it and does not define it." Needs: which Money act that is. *Traced.*
- **N3.** §4.1, the kinds of value: "an amount, in Money's form (5.9.2)". Needs: Money's amount form, as bytes. *Traced.*
- **N4.** §4.2, `amount`, and 5.9.2: "the price, in Money's own terms: a value in Money's value form, in its unit, named by fingerprint (Money, §2)". Needs: the value form and the unit's fingerprint. *Traced.*
- **N5.** 5.9.2: "For how it is settled, it points to Money's sockets (Money, §2)." Needs: which sockets, and how Terms point to them; no field of §4.2 says it (the report, "What needs a choice", question 6: "no field says it"). *Traced.*
- **N6.** 5.9.2: "It is held once: the payment matches the Terms (Money, §2)." Needs: who matches, and what "matches" means; no verifier rule does it (the report, question 7). *Traced* that it is said; who matches, *inferred*.
- **N7.** 5.9.2: "Anything more (a split, a price per unit, payouts) is in the words and the cMIPs." Needs: Money's payout, a simple payment with its own receipt (Money draft 14, receipt's last paragraph), for a split cMIP to pay. *Traced.*
- **N8.** §4.3, `settlement`, and 5.9.1: "fingerprint of a settlement this act is tied to"; "what a settlement is, is Money's to say. It names an act and no cMIP, and is not a task." Needs: the act type named. *Traced.*
- **N9.** 5.13.2: "A payment (Money, §2) names the Terms of the agreement it read; how a settlement carries that name is Money's." Needs: the field of Money's act that names the Terms. *Traced.*
- **N10.** 5.13.1: knots are read in "the fields of every layer of the core", `settlement` among them. Needs: Money's naming of the Terms to be a field, not content, so that it is a knot. *Traced* (the rule); that Money's `fulfils` qualifies, *inferred*.
- **N11.** §3.2, **Party**, "as an **agreement**: another agreement, by its root". Needs: where money to a party that is an agreement goes (the band and the venue). Draft 26 says nothing of a payee: the words "payee", "receiver", "refund" and "fee" stand nowhere in it. *Counted* (0 of each); the need, *inferred*.
- **N12.** 5.10.2 and K5: a spot is filled on a proof, "the acts that cMIP reads to name them". Needs: a buyer's proof that can include a Money act (companion, scenario 8.10, P12: "Ana's payment names T2 (5.13.2) and states 1000 U"). *Traced* (scenario); that K5 reads Money's act, *inferred*.
- **N13.** 5.5.3, as the companion's scenario 8.10 reads it: "A payment Bea made naming T2 is read under T2's words (5.5.3)." Needs: a payment that names an ended agreement, and a way back for what is owed (a refund). *Traced.*
- **N14.** The report, "For the other texts", Money: "the receiver and the receiver for an act, as a payee pointer's cMIP (31, 32, 91, 118, 119); the Control socket and its accounting (95, 189, 193); the payment act (18)". Needs: all three, from Money's redraft. *Traced.*

### Encoding 3

- **N15.** Open item 21, the price's key: "Its key; its form, Money's amount (Money draft 14, Part three: `amount = [ unit: hash, value: uint ]`), is the reading that fits … How the Terms point to Money's sockets … has no byte here." Needs: the form, and a byte for the pointing. *Traced.*
- **N16.** Open item 19, Terms key 10, `receiver`, `[0, position]` / `[2, root]` (E12): "no rule of draft 26 now uses it". Needs: Money's field for who receives, to replace or retire it. *Traced.*
- **N17.** Open item 19, Terms key 14, `control` (K6): "no rule of draft 26 now uses it". Needs: Money's Control socket. *Traced.*
- **N18.** E5, the settlement row: "the act id of the Money act that is the settlement (a receipt or a claim), the act both sides can see; never the payment's own id, where the two are different acts". Needs: whether Money has a payment act apart from its receipt and claim. *Traced.*

### The header, draft 1

- **N19.** M1, `receiver`: "for Terms, the field the Money rewrite gives (today Agreements' Terms key 10, `receiver`, which no rule of draft 26 reads)". Needs: that field. *Traced.*
- **N20.** M2, `refund route`: "Money, Payment claim (type 3), field 7; and the field Money's rewrite adds on the pipeline's side (the lead's answer 4)". Needs: the pipeline's side. *Traced.*
- **N21.** A6, `amount`: the Terms' `amount`, "and, written also from Money's amounts (the lead's answer 3), Obligation (type 1) field 2, Settlement receipt (type 2) field 4, Payment claim (type 3) field 3"; form "its value in the unit's smallest part, then the unit's `mspec`". Needs: Money's amount, field by field. *Traced.*
- **N22.** D4, `fee`: "the cMIP's specification, Development, field 7 … the rate (millionths of each payment, or an amount in Money's terms) and who is paid (absent: the creator)". Needs: an amount in Money's terms, and a payment the fee is a share of. *Traced.*
- **N23.** C5, the chain's Money rows: receipt field 5, `fulfils`; claim field 4, `fulfils`; obligation field 4; release field 0; price tag field 0. Needs: those fields to name Agreements' acts as draft 26 has them. *Traced.*
- **N24.** The routes table, Money rows: payee pointer "none today"; obligation "through field 4 … where present"; receipt "through field 5, `fulfils`, the act it follows (the Terms it read, once Money writes it)"; claim "as the receipt"; release "through field 0"; price tag "through field 0 … field 1 names a publication, which draft 26 has not". Needs: a route for the pointer, and `fulfils` written as naming the Terms. *Traced.*
- **N25.** "Client conformance: matching": "so the Terms' `amount` is compared with what is paid (the lead's answer 3)". Needs: which of Money's amounts is "what is paid". *Traced.*

### The freeze test suite v38

- **N26.** `stand-in: payment by rail`, "a payment cMIP for task 6": 8 steps (1.7, 3.1, 3.7g, 3.7ax, 3.9o, 3.9z, 3.9am, 3b.7e). Needs: Money's payment task. *Counted.*
- **N27.** `stand-in: words of sale`, which "reads a payment naming a publication … a purchase, a tip, owed back, a refund": 30 steps. *Counted.*
- **N28.** `stand-in: waterfall split`, 37 steps, and `stand-in: play-count split`, 3 steps: payouts as Money payments. *Counted.*
- **N29.** `stand-in: stake and transfer`, "from which payment its payouts are the new holder's": 49 steps. *Counted.*
- **N30.** Steps naming a payee pointer 16, a receipt 48, a refund 15, a fee 11, a price tag 32, a receiver 9, Money's task 6 or field 9's task 8, 16; Money rules cited in 14; any of these words or a payment, 135 of the 219 steps parsed. *Counted.*
- **N31.** 73 of the 219 steps name a publication (draft 24's type 6); Money draft 14 says "publication" 58 times; draft 26 never. Needs: a payment that fulfils Terms where v38's fulfils a publication's price tag. *Counted.*
- **N32.** Step 3.9am: a "we use" agreement, "naming the band's split agreement, its payee pointer's rail and the payment cMIP it uses for task 6". Needs: Terms that name a payment cMIP and a payee pointer's rail. *Traced.*
- **N33.** Step 5.2 and Money rule 3: a vault's limits per unit, fail closed, a tip "in a unit the journalist's vault does not cover is refused". Needs: which pot a payment goes to. *Traced.*

---

## 2. The stand-ins

*Twelve of DubPay's (S1 to S12), then three of v38's taken unchanged (S13 to S15). Each section: what it does; what it rests on in Money draft 14; what it waits for, from the ledger where the ledger names a rule of Money's redraft, otherwise "waits for: not named"; the needs it answers; and what changes on the swap.*

### S1. `stand-in: price in Money's amount form`

**What it does.** Reads the Terms' `amount` as Money draft 14's amount: the unit, by the fingerprint of its unit specification, and the value, an unsigned whole number of the unit's smallest part. Two amounts are in one unit only where they name the same unit fingerprint; nothing converts.

**Rests on.** Money draft 14, Part three, `amount = [ unit: hash, value: uint ]`; Parameters: "Money reads only its spec hash: two amounts are in one unit only where they name the same hash"; the unit, "a specification of kind 2 (Development, Part three, "A unit")". *Traced.*

**Waits for: not named.** The ledger's "Terms carry the price, in Money's terms" (29 November, 09:59–10:01) is Agreements' side; it names no rule of Money's redraft for the form. The key stays encoding 3's open item 21: S1 chooses no key.

**Answers.** N3, N4, N15, N21.

**On the swap.** If the redraft keeps Money draft 14's amount, nothing changes in a citing cMIP. If it changes the form, the order of its items, or how a unit is named, every cMIP that writes or reads a price changes its encoding note, and nothing else.

### S2. `stand-in: payment cMIP named in the words`

**What it does.** Says how Terms point to Money's sockets, since no field does. The Terms' body socket (task K1) carries, in its parameters, the payment cMIP that settles the price, by fingerprint; the K1 cMIP gives it as one of its "parts for machines that other cMIPs … read" (draft 26, §6, K1's row). One payment cMIP per Terms. Rail Modules are not named in Terms: the payee's pointer names them, as Money draft 14 rule 4 says.

**Rests on.** Money draft 14, Words, **Payment cMIP**: "The cMIP that fills the payment task for an agreement (task 6) … An agreement names at most one"; rule 4: "the agreement names the payment cMIP; the payee's pointer and vault name the rails"; Part four, Tasks, **Payment**. *Traced.* That the K1 parameters are where it goes is DubPay's choice, *inferred*, made because §3.1 **Task** says "Every field of an act that names a cMIP is a task, and nothing else is": naming the payment cMIP in `relies_on`, the other field that might hold it, would make `relies_on` a task (Friction, F3).

**Waits for: not named.** The ledger has "point to money sockets" (his words, 09:59–10:01), and the report's question 6 leans "Money's rewrite says; no field in Agreements", the scribe's lean; no rule of the redraft is named.

**Answers.** N1, N5, N26, N32.

**On the swap.** If the redraft gives Terms a field or a socket for it, every citing cMIP moves the payment cMIP out of its K1 parameters into that place: its parameters change, and its Terms vectors with them. If the redraft says Terms name no payment cMIP at all, the citing cMIP drops the entry and reads the pipeline from the receiver (S6).

### S3. `stand-in: price matched with payment`

**What it does.** Answers whether a payment matches the Terms' price, for the cMIP or client that asks. A payment matches where: its receipt or claim names the Terms in `fulfils` (S5); its verification answer is valid (Money draft 14, rules 8 and 10); its amount names the same unit fingerprint as the Terms' `amount`; and its value is the Terms' value. On a disagreement between a receipt and a claim of one payment, the greater amount counts, as rule 11 says. The answer is **matches**, **does not match**, or **unknown** (pending or no verification answer held, rule 8). The match is made once, on the payment into the pipeline the Terms name: **a payment to a split service is the whole price; each payout is not**, and is never matched against the price. A payout is matched against the split's own answer (S15), net of the rail fee the split says its receiver bears (rule 21). On a route across units, the match is made on the last hop's receipt, the one in the price's unit; the earlier hops are matched against their forwards (rule 24), not against the price.

**Rests on.** Money draft 14, rule 8 ("A rail Module's verification answer states the amount the hop moved"), rule 10, rule 11, rule 12 (one payment, one count), rule 21 (payouts net of fees), rule 24 (routes), receipt field 4, claim field 3, forward. *Traced.* Who matches (the client, by the header's matching, and any cMIP that asks) follows the report's question 7, the scribe's lean, *inferred*.

**Waits for: not named.** The ledger's "The amount is not held twice: the payment matches the Terms" (09:59–10:01, the MOR lead's "Arrived at", to check) says that it matches, not who checks; the report leaves "whether Money's verifier also checks" to Money's rewrite.

**Answers.** N6, N21, N25.

**On the swap.** If Money's redraft makes matching a rule of Money's verifier, a citing cMIP stops computing it and reads Money's answer; its answer words change to Money's. If the redraft gives a payout a field of its own naming the split, the route by which a payout reaches a text changes, and so does the header note in a citing cMIP (F7).

### S4. `stand-in: settlement as a receipt or claim`

**What it does.** Says what a Statement's `settlement` names: the act id of a Money settlement receipt (type 2) or payment claim (type 3) for a payment whose `fulfils` names the Terms the Statement is made within. It names one act, never the rail's proof. A settlement counts for a cMIP that reads it only where its verification answer is valid (rule 10); where the verifier does not hold the act it names, whatever rests on it is unchecked (draft 26, 5.13.3).

**Rests on.** Money draft 14, Words, **Settlement receipt** ("The common proof of one hop, signed by its receiver"), **Payment claim** ("Evidence on equal footing with a receipt"), rule 11, rule 10; encoding 3, E5's settlement row (a receipt or a claim, "the act both sides can see"). *Traced.*

**Waits for: not named.** The ledger keeps the knot ("a Statement's `settlement` names the payment (Agreements)", "`receiver` and Control move to Money; what connects them stays", 01:03–01:04, the MOR lead's "Arrived at", to check); the report lists "the payment act (18)" for Money's review. No rule of the redraft is named.

**Answers.** N2, N8, N14 (the payment act), N18.

**On the swap.** If the redraft adds a payment act apart from receipt and claim, a citing cMIP's `settlement` names that act instead, or still the receipt, as the redraft says; its vectors change. If it keeps receipt and claim, nothing changes.

### S5. `stand-in: payment naming the Terms`

**What it does.** Says how a payment names the Terms it read: in receipt field 5 and claim field 4, `fulfils`, the act id of the Terms act, which is the agreement's root. Not the receipt's field 9, `purchase`, and not the claim's: a citing cMIP never writes field 9, since there are no versions to name. A new price is new Terms, and a payment names the Terms it pays under. A payment naming Terms whose agreement has ended is read under those Terms' words (draft 26, 5.5.3, as the companion's 8.10 reads it), by S14.

**Rests on.** Money draft 14, receipt field 5, "fulfils: the act this hop follows (an obligation, agreement, price tag, publication or payee pointer, for instance)"; "What a payment fulfils"; claim field 4. *Traced.* That an agreement named so is the Terms act, by its root, *inferred* from draft 26 §3.1 (**Agreement**: "Its identifier is the fingerprint of its Terms act").

**Waits for:** the ledger's "a payment names, by fingerprint, the Terms it pays under (Money) … The Money review keeps "a payment names the Terms it read" as a rule, so the connection never depends on a cMIP" ("`receiver` and Control move to Money; what connects them stays", 01:03–01:04); and **the purchase version goes** (the brief's name for it): "no purchase version line, and the field goes in the Money redraft, a remnant of draft 24" ("The header's lines, one by one", the purchase version, his "Purchase version?" then "Ok"). Both "Arrived at" lines the MOR lead's, to check.

**Answers.** N1, N9, N10, N13, N23, N24, N31.

**On the swap.** If the redraft names the Terms in a new field, a citing cMIP's receipts and claims move the naming there; its header note (C4, C5) follows. If `fulfils` is kept for it, nothing changes but the citation.

### S6. `stand-in: receiver named in the words`

**What it does.** Says who is paid under Terms: the K1 socket's parameters (as S2) carry the receiver, in one of the two forms encoding 3's E12 gives, a party by its position among the Terms' parties, or an agreement by its root (for that case, S7). The receiver's identity is the payee whose flow pointer and vault a payment of the price goes to, under Money draft 14's rules 1, 3, 4 and 17. A citing cMIP does not write Terms key 10.

**Rests on.** Money draft 14, **Payee pointer** ("Where payment to an identity goes"), Part three, type 0, field 0 ("payee: the identity this pointer is for"); rules 1, 4, 17; encoding 3, E12's two forms ("kept, not removed, as open item 19"). *Traced.* Keeping E12's forms in K1's parameters rather than in key 10 is DubPay's choice, *inferred*: key 10 rests on no rule of draft 26, so no verifier would read it.

**Waits for:** **the receiver as a payee pointer's cMIP** (the brief's name for it): "`receiver` and the Control socket (K6) leave Agreements for Money … and Money's payee pointer may name an agreement's root" (01:03–01:04, his "Yes, move it, no reason to be there. Be we need to be sure that there is something that connects them"; the "Arrived at" the MOR lead's, to check).

**Answers.** N11 (with S7), N14, N16, N19.

**On the swap.** When the payee pointer's cMIP lands, a citing cMIP drops the receiver from its K1 parameters and names that cMIP where Money's redraft says; its Terms vectors and the header's M1 line on its Terms change.

### S7. `stand-in: payee of an agreement party`

**What it does.** Says where money goes when the party paid is an agreement (the band of the band and the venue). The receiver names the band's agreement by its root (S6). The band's own Terms name, by S6 in their own K1 parameters, one receiver who is a signer; that identity's payee pointer is the one paid. One level only: if the band's own receiver is itself an agreement, the stand-in answers **unknown**, as draft 26's 5.1.2 signs one level. The band's own words, read by their K1 cMIP, say what the receiving signer owes the band's other parties: that is the band's cMIP's, not Money's.

**Rests on.** Money draft 14, Part three, type 0: "**Only identities have payee pointers.** A payee pointer is valid only if signed by the identity it is for"; rule 7, a collective's Money acts signed "by a member or a grantee for it … judged by Agreements under the rule its founding names for Money" (draft 24's rules 58, 60 and 99, none of them draft 26's). *Traced.* The one-level reading, *inferred*.

**Waits for:** **the receiver as a payee pointer's cMIP** (the brief's name for it), with "Money's payee pointer may name an agreement's root" (01:03–01:04, the MOR lead's "Arrived at", to check). The band and the venue themselves: his "I just want to be sure it can be done, the how does not interest the core." (01:21–01:29), with the "Arrived at" that the venue reads the band's ending condition before signing; nothing there about payment.

**Answers.** N11.

**On the swap.** If Money's payee pointer may name an agreement's root, a citing cMIP pays the band's own pointer and drops the walk through the band's Terms; who signs that pointer, for an agreement that has no key, is the redraft's to say, and the citing cMIP's vectors change with it.

### S8. `stand-in: refund route shown`

**What it does.** Says that a refund route exists, and through which rail, never that a refund will be made. On the payer's side: the claim's field 7, as Money draft 14 has it, bounded as rule 17 says. On the pipeline's side, where Money draft 14 has none: the K1 socket's parameters (as S2) may carry one rail, in Money's rail form, as the pipeline's stated refund route. A refund owed is paid as rule 17 says, whichever route is stated.

**Rests on.** Money draft 14, claim field 7, "where a refund owed on this payment is to be paid (rule 17)"; `rail = [ module: hash, address: bstr ]`; rule 17, "Money owed back follows this rule exactly"; rule 19 (retired; "Until claimed and discharged, a refund owed stays open and visible"). *Traced.* The pipeline-side entry, *inferred*.

**Waits for: not named.** The ledger's refund route ("The header's lines, one by one", his "Yes, even if it is only to check it actually exists.") is a header line; the header's lead's answer 4 ("Money's rewrite adds it on the pipeline's side") is the MOR lead's, not a rule of the redraft the ledger names.

**Answers.** N13, N20.

**On the swap.** When the redraft adds the pipeline's field, a citing cMIP moves the rail there; the header's M2 then has a byte on the pipeline's side.

### S9. `stand-in: cMIP fee shown, owed only by the words`

**What it does.** Says what a DubPay cMIP's fee is and when it is owed. A cMIP that charges states its fee in its specification's field 7, as Development draft 12 has it: a rate, in millionths of each payment the cMIP runs on, or an amount in Money's form (S1), and who is paid (absent: the creator). The fee is shown (the header's D4); it is owed only where the Terms that name the cMIP say so in their words, and a split cMIP (S15) pays it as a payout, a simple Money payment with its own receipt. A plain payment carries no fee (Money draft 14, rule 22).

**Rests on.** Money draft 14, rule 22, "A plain payment in Money carries no fees for specifications beyond what the rail itself charges. The creators of cMIPs and Modules earn where there is an agreement (Agreements)"; rule 21; Development draft 12, rule 14 and field 7, `fee = [ rate, ? paid: hash ]`. *Traced.* "Owed only by the words", *inferred*, since the one rule that makes a fee owed (Development rule 14: "Only a fee entry of a publication's split, signed by every party of the publication (Agreements rule 28)") rests on a publication draft 26 does not have.

**Waits for: not named.** The ledger's fee line ("A specification's predecessor, fee and kind", his "22 yes to the fee, so there is no lies about it.") is the header's; Development's redraft, not Money's, holds field 7.

**Answers.** N22.

**On the swap.** If Development's or Money's redraft says how a fee becomes owed, a citing cMIP follows it and drops "owed only by the words"; its field 7 does not change.

### S10. `stand-in: flow or vault by Money's rule 3`

**What it does.** Says which pot a payment goes to: Money draft 14's rule 3 as written, run here as a stand-in, not as a rule of the core: where a vault is declared, a payment no larger than its unit's smallest limit may go to the flow; above it, to the vault; a unit with no entry, not to the flow at all. A DubPay cMIP that pays (a payout, a refund) pays where this stand-in says, and its client warns before Terms are signed in a unit the payee's vault does not cover (rule 6).

**Rests on.** Money draft 14, rules 2, 3, 5 and 6; the vault, `vault-entry = [ unit, rail-module, source, limit ]`. *Traced.*

**Waits for:** **the two pots and their keys stay, what goes where becomes grammar for a cMIP** (the brief's name for it): "the two pots stay, each changed by its own key, a guarantee of the core. What goes where is the user's decision: the core gives the grammar for the cMIP that rules it, and no routing policy of its own" ("The header's lines, one by one", a vault's limits, his "Yes, let’s keep the pots, with their two keys. What goes where is decided by the user. So, that part needs to become grammar for the cMIP that will rule it."; the "Arrived at" the MOR lead's, to check).

**Answers.** N33.

**On the swap.** A citing cMIP stops applying rule 3 and reads the routing cMIP the payee's chain key declares. Its answers on large payments and uncovered units may change; its text does not.

### S11. `stand-in: no Control, receipts only`

**What it does.** Says that no DubPay cMIP of this wave names a Control socket. What was received, passed on and kept is read from receipts, claims and the split's answer (S15), never from an accounting cMIP. A Terms key 14 is never written.

**Rests on.** Money draft 14: nothing; it has no Control socket (its Tasks are Payment and Conversion). Encoding 3, key 14, "no rule of draft 26 now uses it". *Traced.*

**Waits for:** **the Control socket** (the brief's name for it): "`receiver` and the Control socket (K6) leave Agreements for Money" (01:03–01:04, the MOR lead's "Arrived at", to check).

**Answers.** N14, N17.

**On the swap.** When the Control socket lands in Money, a citing cMIP that accounts for passing money on may name it; until then its accounting is the split's answer.

### S12. `stand-in: referral by the buyer's knot`

**What it does.** Says that a DubPay cMIP never writes the claim's field 6, `referral`. Where a referral counts, the buyer's own assent names the act that brought them (a repost) in `relies_on`, and a referral cMIP reads that knot; the cut is a payout of the split (S15).

**Rests on.** Money draft 14, claim field 6, and rule 20, set aside here; draft 26, 5.13.2, `relies_on`. *Traced.*

**Waits for:** **the referral field goes** (the brief's name for it): "Money's referral field is not needed. The proof is a knot: the buyer's signed yes names the act that brought them (a repost), and a referral cMIP reads it; the cut is paid through the pipeline the Terms point to" ("The header's lines, one by one", the referral, 10:59–11:07, his "To be investigated building above the core"; the "Arrived at" the MOR lead's, to check).

**Answers.** N27 (v38's referrals, steps 2.4 and 2.4d among them).

**On the swap.** When the field goes, nothing changes in a citing cMIP; if the redraft kept it, a citing cMIP would still not need it.

### S13. `stand-in: payment by rail` (v38's, unchanged)

**What it does** (v38, Core components, "Stand-ins", quoted): "a payment cMIP for task 6: what a payment on its rail commits to, and which receipt its proof matches". Here it is the payment cMIP S2 names.

**Rests on.** Money draft 14, Part four, Tasks, **Payment**; rules 8, 11, 12 and 18 (the request and push rails, field 11; what the proof binds, field 13). *Traced.*

**Waits for: not named** (the ledger names no rule of the redraft for the payment task; "point to money sockets" is Agreements' side).

**Answers.** N26.

**On the swap.** If Money's redraft renames or splits the payment task, a citing cMIP's S2 entry names the new one.

### S14. `stand-in: words of sale` (v38's, unchanged)

**What it does** (v38, quoted): "reads a payment naming a publication, or a sale naming none, under the publication's words: a purchase, a tip, owed back, a refund, what a month or a requirement buys". Here, for draft 26, it reads a payment naming Terms (S5) under those Terms' words, by their K1 cMIP: draft 26 has no publication.

**Rests on.** Money draft 14, rules 17, 18 and 19 (retired), and "What a payment fulfils"; draft 26, K1 and 5.5.3. *Traced.* Reading "publication" as "Terms", *inferred* (Friction, F2).

**Waits for: not named.**

**Answers.** N13, N27, N31.

**On the swap.** None for this stand-in itself; it changes only as S5 does.

### S15. `stand-in: waterfall split` (v38's, unchanged)

**What it does** (v38, quoted): "in a split plan (field 9's task 8), divides what a split service receives: the partners' and the plan's off-the-top shares first, role shares by the evidence its plan accepts, then the owners' line by the stake; it answers each payout, and whether a split matches the plan". Here it is the split a pipeline's Terms name in their words (5.9.2: "Anything more (a split, a price per unit, payouts) is in the words and the cMIPs"); "field 9's task 8" is a publication's, which draft 26 has not.

**Rests on.** Money draft 14, the receipt's last paragraph ("A receipt carries no split … each payout is itself a simple Money payment with its own receipt"), field 8 (batch), rule 21. *Traced.*

**Waits for: not named.**

**Answers.** N7, N28, N29 (with v38's `stand-in: stake and transfer`, which is DubLaw's).

**On the swap.** None from Money unless the redraft changes the payout or the batch.

---

## 3. How a cMIP cites a stand-in

*DubPay's rule for this wave, under the Dubsar Suite lead's: "Every cMIP written in this wave states the task it plugs into, carries draft 26's warning, and is marked as built on a draft, not a frozen core."*

1. **By path and name, and nothing more.** In its "Runs on" line, a DubPay cMIP writes the stand-in's name and this file's path: `stand-in: price matched with payment` (`reports/dubsar/dubpay/wave-4/A/stand-ins-money.md`). It never restates what the stand-in does, never copies its "rests on", and never writes a stand-in into its own rules. Where the cMIP's own words need the stand-in's answer, they say "as the stand-in answers", with its name.
2. **Every one it uses.** A cMIP lists each stand-in it runs on, S13 to S15 included; a stand-in it does not list it may not use.
3. **What it waits for comes along.** Beside each name, the cMIP writes the stand-in's "waits for" as this file gives it, so that a reader sees what may move: `waits for: the receiver as a payee pointer's cMIP`, or `waits for: not named`.
4. **The report says it.** Each DubPay report of this wave ends with the list of stand-ins it used, by name, with this file's path (the lead's order: "Your reports say which stand-ins you used").
5. **On the swap.** When Money's redraft lands, this file is replaced by one that maps each stand-in to the redraft's rule, or marks it gone. In a citing cMIP only the "Runs on" line changes, by that map; what else changes is in each section's "On the swap". The sections where the swap reaches more than the "Runs on" line: S2 and S6 (the K1 parameters, and with them Terms vectors), S4 (if a payment act is added), S5 (if a new field names the Terms), S7 (if a pointer may name a root).

---

## 4. Friction, for the MOR lead

*Where draft 26, its encoding or the header assumes of Money something Money draft 14 does not give, or gives differently. One batch, as the handover asks ("those for the MOR lead in one batch"). Nothing here is for Nobody, allegedly, unless the lead reads one as his.*

- **F1. The payment cMIP has no place in Terms.** Money draft 14, rule 4: "An agreement names its payment cMIP (Agreements, terms field 2, task 6)". Draft 26's sockets are K1 to K5, K7 and K9; "The numbers K6 and K8 are no longer this text's"; no field names a payment cMIP. Development draft 12 too: "An agreement names at most one cMIP per task, by the task's number". So a receipt's rule 4 test ("that rail Module implements the payment cMIP the agreement names") has nothing to read under draft 26. *Traced.* **Where the core cannot be built on as written** (rule 4 against draft 26).
- **F2. Money draft 14 is written for draft 24's Agreements.** It cites "Agreements rule N" 36 times, 18 distinct rules (7, 10, 12, 14, 22, 23, 24, 25, 33, 58, 60, 73, 76, 80, 91, 92, 93, 99), says "publication" 58 times, "collective" 26 times, "purchase" 36 times; draft 26 cites no numbered rule and never says "publication", "price tag", "receiver", "payee", "refund" or "fee". In v38, 73 of 219 steps name a publication. Every purchase, every split service, every collective's Money act in Money draft 14 is judged by a rule that is gone. *Counted.* **Where two Dubs would build differently**: one reads draft 26's Terms with an `amount` as the priced act; another keeps a price tag beside them (F9).
- **F3. Naming a cMIP outside a socket.** §4.2 `relies_on` holds "fingerprints of every other piece the Terms use", which reads as including a payment cMIP; §3.1 **Task**: "Every field of an act that names a cMIP is a task, and nothing else is", and `relies_on` is not one. A Dub that names the payment cMIP in `relies_on` makes it a task by §3.1, or breaks §3.1; DubPay put it in K1's parameters (S2) instead. *Traced* (both rules); the clash, *inferred*. **Where two Dubs would build differently.**
- **F4. The header cannot show the payment cMIP or the receiver.** With S2 and S6, both sit in K1's parameters, which "only that cMIP reads"; the header's D group lists only Terms' sockets and `spec`, and shows no parameters ("The number itself is in the cMIP's parameters, which no line shows", A7). So the money code a Terms act runs on is invisible in its header, against his "A cMIP that claims to be only about envelopes cannot slide in money code without it showing in the header." (the header companion's why-table, D1 and D3). M1 on Terms translates key 10, a byte no rule reads. *Traced* (the header's lines); the gap, *inferred*. **Where the header misleads.**
- **F5. "A payment" is two acts in Money and one in draft 26.** Draft 26 §2: "The payment, which names the Terms it read, and the settlement that proves it (its settlement receipt)"; encoding 3, E5: "never the payment's own id, where the two are different acts". Money draft 14 has no payment act: a receipt (the payee's) and a claim (the payer's), "evidence on equal footing", and the rail's proof between them. Which one a Statement's `settlement` names, and which one "names the Terms it read", is not said; with both present they can disagree (rule 11). *Traced.* **Where the core lacked something.**
- **F6. "the payment matches the Terms" breaks beside a split and a route.** A split service receives the whole price; each payout is a share, net of rail fees (rule 21), in a batch (field 8). On a route, the first hop may be in another unit (rules 24 to 28). The header's matching compares "the Terms' `amount` … with what is paid", and an act with no block is compared "with the block of the act through which it reaches the text": a payout or a first hop that reaches the Terms' text through its `fulfils` is then shown "not matching", though valid. Money draft 14 names no field that tells a payout from a payment into the pipeline. *Traced* (the rules); the false "not matching", *inferred*. **Where the header misleads**; and a gap in Money (S3).
- **F7. A payout's route to its text.** The routes table gives a receipt its text "through field 5, `fulfils`, the act it follows (the Terms it read, once Money writes it)"; a payout's `fulfils` names the split (Money draft 14 lists "a split (Agreements rule 23)"), a draft 24 act draft 26 does not have. So a payout reaches no text under draft 26, which the lead's reading of the routes rule makes invalid. *Traced* (both texts); invalid, *inferred* from the reading "an act whose fields can reach no text is invalid" (the lead's, to check). **Where the core cannot be built on as written**, for every payout.
- **F8. Who receives, for an agreement.** Draft 26 lets a party be an agreement; encoding 3 keeps `[2, root]` for a receiver; Money draft 14: "Only identities have payee pointers", and a collective's pointer is "judged by Agreements" under draft 24's rules 7, 58 and 60. The ledger's "Money's payee pointer may name an agreement's root" has no byte in Money draft 14 (type 0, field 0: "the identity this pointer is for"). And an agreement has no key to sign a pointer with. *Traced.* **Where the core lacked something** (S7).
- **F9. Two prices for one thing.** Money draft 14's price tag (type 5) still prices a bare bake, and a payment of it "is a sale of that bake by its uploader" (rule 18). Terms with `envelope` naming the same bake and an `amount` are a second price. A payment can follow either; "held once" holds for neither. *Traced* (rule 18; §4.2 `envelope`, `amount`); the clash, *inferred*. **Where two Dubs would build differently.**
- **F10. A fee nothing makes owed.** The header's D4 shows a fee "so there is no lies about it", but Development draft 12 rule 14 makes a fee owed only by "a fee entry of a publication's split, signed by every party of the publication (Agreements rule 28)", and Money draft 14 rule 22 bars fees on a plain payment. Under draft 26 no rule makes any fee owed, and none says who deducts it. *Traced.* **Where the header misleads** (a fee shown that nothing owes), and **where the core lacked something** (S9).
- **F11. The refund route on the pipeline's side.** M2 is "written from both"; Money draft 14 has only claim field 7, the payer's own. Terms show no refund route. *Traced.* **Where the core lacked something** (S8).
- **F12. Private settlements as knots.** Money's receipts and claims are "private by default, visible to their parties"; a Statement's `settlement` names one by act id. A verifier that does not hold it answers "unchecked" for what rests on it (5.13.3), so a buyer's filling that a K5 cMIP proves by a payment is unchecked for every reader the payee did not show the receipt to. *Traced* (both texts); the effect, *inferred*. **Where the core lacked something**: who must be shown the settlement, for a spot's proof to be checked.
- **F13. The amount's order.** Money's bytes are `[ unit, value ]`; draft 26 says "a value in Money's value form, in its unit"; the header writes "its value … then the unit's `mspec`". Not a conflict, since only bytes count, but a writer reading draft 26 alone may write `[ value, unit ]`. *Traced.* **Where two Dubs would build differently**, until encoding 3's open item 21 is answered.
- **F14. Money's freeze scenarios point to Agreements for what draft 26 gave away.** Money draft 14 leaves to Agreements "How long an obligation stays open" (rule 5), "Past its terms" (rule 15, "Agreements rule 33"), what is owed when a payment is no purchase (rule 18), and an unclaimed refund's lapse (rule 19). Draft 26 holds none of these; they are now cMIPs' (the words, K1). *Traced.* **Where the core lacked something**: Money's redraft should say "a cMIP's" where draft 14 says "Agreements'".
- **F15. Consistent, for the record.** Money draft 14's rule 6 already warns "before the owner signs a price tag, a publication or terms priced in a unit the owner's declared vault does not cover", which fits draft 26's `amount`. And the ledger's "a payment names the Terms it read" fits `fulfils`, which lists "agreement". *Traced.* No friction here.

**Questions for the MOR lead**, one batch, each with DubPay's lean (*inferred*):

1. Where Terms name their payment cMIP and receiver until Money's redraft (F1, F3, F4). *Lean*: K1's parameters, as S2 and S6, accepted as a stand-in by every Dub of this wave, so that two Dubs do not build two ways.
2. Which act "the payment" is (F5). *Lean*: the receipt, as encoding 3's E5 reads it, the claim where the payee signed none.
3. How a payout reaches its text and is kept out of the price match (F6, F7). *Lean*: for Money's redraft, a field on a payout naming the payment it divides; until then, S3's rule, and the header note in each DubPay cMIP.
4. Whether a price tag on a bake and Terms for the same bake may coexist (F9). *Lean*: for Money's redraft; until then, a DubPay cMIP prices by Terms only and never signs a tag on a bake its Terms are for.

---

## 5. Limits

- **The scripts.** Two, kept outside the repository, run on the files as fetched on 29 November. The first parses v38's steps (a line opening with a step number under a scenario heading, scenario 3b counted apart), 219 in all, and counts those whose text matches each stand-in's name or the words payee pointer, receipt, refund, fee, price tag or tag, receiver, task 6 or field 9's task 8, "Money rule", publication, or a form of "pay". The second counts, in Money draft 14, the citations "Agreements rule N" and the words publication, collective, purchase, task 6; and in draft 26, numbered Agreements rules and the words publication, price tag, receiver, payee, refund, fee. A word count says a step touches a word, not that it needs Money: N26 to N33 are counts, not readings of each step.
- **Not read whole.** The draft 26 companion (3,727 lines) was read only at 4.9 and scenario 8.10; the report at its first part and P11's "What left the core", "For the Dubsar Suite" and "For the other texts"; encoding 3 at E5, E12, its Terms and Statement maps and open items 19 and 21; v38 at its model, its stand-ins and 13 steps; Development draft 12 at rule 14 and field 7 only. Anything those parts hold against this file is not seen here.
- **v38's 158 agreement steps.** The handover counts 158; DubPay's script parses 219 steps of all scenarios and does not tell agreement steps from others.
- **No byte chosen.** No key, no encoding and no field is proposed for any core text; S2 and S6 name a place, K1's parameters, which only the K1 cMIP reads, and give no bytes for it.
- **No act made.** Nothing signed, posted or paid; no identity, key or money used. No act ids appear in this file.
- **The 12:58 condition** is quoted from the Dubsar Suite lead's order of 29 November, which DubPay did not find on main; it is not checked against `docs/decisions.md`.
