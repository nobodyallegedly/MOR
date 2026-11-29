# stand-in: referrer's cut, draft 1

**stand-in: referrer's cut, waits for: Money's redraft (no referral field; the cut paid through the pipeline the Terms point to)**

Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core. Built on Money draft 14, which is not ready and is next to be redrafted, only through DubPay's stand-ins.

> **Agreements is not to be used bare.** (Agreements, draft 26, §0)
>
> His warning (28 November, 14:06, as `docs/decisions.md` records it): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

**This is a stand-in, not a cMIP.** It is the money side of DubWeb's referral spot, kept apart from it (the seam DubWeb proposed and DubPay agreed: one spot cMIP, its repost side DubWeb's, its money side this file; neither folds the other in). When Money's redraft lands, this file is swapped, and only this file. Nothing here is a rule of Money, of Agreements or of any core text.

*DubPay's session W4-E, 29 November 2026. A record of work and a proposal, DubPay's, not a decision. Author: Nobody, allegedly. Words of Nobody, allegedly, are quoted from `docs/decisions.md` on main, entry "The header's lines, one by one", the referral (10:59–11:07), read whole; its "Arrived at" lines are the MOR lead's, to check.*

**The wish** (Nobody, allegedly, 26 November, 16:46): "We need to change the current wish to updating the core after the findings"

**His words on the referral** (29 November, 10:59–11:07): "The agreement states, bring me a customer, prove it and you get this cut from this payment pipeline. Correct?"; "Is the field truly needed?"; "Offer on my feed, I hit repost and now the people I broadcast to can see it. That was enough to get the share"; "To be investigated building above the core"

**Marks.** TRACED: to a rule, a line, a step or an act. COUNTED: by the checker, rerunnable (`node tools/dubpay/wave-4/referral-cut/check.mjs`). INFERRED: DubPay's.

---

## In plain words

1. **The spot says who; this file says what she is owed.** DubWeb's spot cMIP answers whether Lea fills the referrer's spot, by which proof. This file never asks that again: it takes the spot's answer as it comes, and from it says whether a cut is owed, how much, by whom, and whether it is paid.
2. **The cut is paid from the buyer's own payment, the one her yes names.** Her signed yes names the payment in `settlement`; if that payment matches the price, a cut is owed. No other payment counts.
3. **By default the seller pays it; the Terms may say a split service does.** The buyer never pays it apart: the price is held once.
4. **Each sale gives its own cut,** a share of the price or a fixed sum, under a cap if the words set one; once per payment by default, or once per buyer.
5. **A refund takes away what is not yet paid.** What was already paid stays with her, unless the Terms say it comes back; and it can come back only from a referrer who signed the Terms herself. One who only reposted signed nothing, so nothing can be asked of her.
6. **An unpaid cut stays owed to her, and keeps the seller's agreement from dissolving** until it is paid or she lets it go. If she has no wallet pointer, it cannot be paid, and it stays owed.
7. **What she can check herself is thin.** She sees the Terms, her own payouts and the debt the seller signs to her. The buyer's payment and any refund are private to the buyer and the seller: for her they are the seller's word unless they show them to her.

---

## 1. Where it sits

**No task of draft 26's §6 is "what a filling is owed".** That is a finding (friction.md, F-E1). What draft 26 gives:

- 5.10.7: "An unknown party's filling (§3.2) has exactly what the Terms its proof names give, as their K1 cMIP reads them (task K1), with every condition they put on it." TRACED.
- K1's row, Produces: "any parts for machines that other cMIPs and these grammar rules read: among them whether what a filling gave still applies, with its ground, on the clock its Terms name (5.10.6, 5.5.3)". TRACED.

So this stand-in is **read by the Terms' K1 cMIP** (the body's socket), as part of what the words give a filling of the referrer's spot. Its entry, `cut`, stands in that socket's parameters, beside the payment cMIP (`stand-in: payment cMIP named in the words`) and the receiver (`stand-in: receiver named in the words`), which only that cMIP reads (§4). INFERRED: the only place draft 26 leaves.

**Not in the spot's parameters.** DubWeb's draft reserves its key 11, `money`, and says "This cMIP does not read it". DubPay does not use it (answers-to-dubweb.md, on key 11).

## 2. Runs on

Each by name, from `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` (branch `claude/dubpay-w4-stand-ins`, pull request 456), with what it waits for as that file gives it. Not restated.

| Stand-in | Waits for |
|---|---|
| `stand-in: price in Money's amount form` (S1) | not named |
| `stand-in: payment cMIP named in the words` (S2) | not named |
| `stand-in: price matched with payment` (S3) | not named |
| `stand-in: settlement as a receipt or claim` (S4) | not named |
| `stand-in: payment naming the Terms` (S5) | "a payment names, by fingerprint, the Terms it pays under (Money)"; the purchase version goes |
| `stand-in: receiver named in the words` (S6) | the receiver as a payee pointer's cMIP |
| `stand-in: no Control, receipts only` (S11) | the Control socket |
| `stand-in: referral by the buyer's knot` (S12) | the referral field goes |
| `stand-in: words of sale` (S14, v38's) | not named |
| `stand-in: waterfall split` (S15, v38's) | not named |

**Read directly from Money draft 14, which A's file has no stand-in for** (a finding for DubPay, listed in friction.md, F-E9, not invented here as a stand-in of A's): the obligation (type 1) and its discharge (rule 15), the creditor's release (rule 16), and which pointer a debt is paid to (rule 17). TRACED.

**Development:** `stand-in: declaration form, waits for Development` (`../stand-ins/declaration-form.md`).

**DubWeb's:** the spot's answer, from its draft `cmip-repost-spot-draft.md` (branch `claude/dubweb-w4-C-referral-repost`), and its stand-ins S-T1, S-E2, S-I1 as that branch has them.

**DubPay's W4-C** (the buyer's contest and its refund) **is not pushed**: no branch of DubPay's holds it (checked 29 November). The refund is read here only through `stand-in: words of sale`, as an answer that the buyer's payment was refunded, whatever brought the refund about.

## 3. Parameters: the entry `cut`

In the K1 socket's parameters, one entry per referrer's spot. Types are draft 26's kinds of value (§4.1) where it has one; otherwise "one of the words".

| Name | Type | Default | Meaning |
|---|---|---|---|
| `role` | a position among `parties` | required | The referrer's spot this cut is for. |
| `payer` | one of the words `seller`, `split` | `seller` | Who pays the cut. `seller`: the Terms' signer, by a payment of their own. `split`: the receiver the Terms name (`stand-in: receiver named in the words`), a split service, as a payout of `stand-in: waterfall split`. The buyer is never the payer (R2). |
| `share` | a whole number, millionths | one of `share` and `fixed` | A share of the Terms' `amount`, rounded down to the unit's smallest part. Needs `amount`. |
| `fixed` | an amount, in Money's form (`stand-in: price in Money's amount form`) | one of `share` and `fixed` | A fixed sum, in the price's unit. |
| `cap` | an amount | absent | The most one cut is. |
| `per` | one of the words `payment`, `buyer` | `payment` | `payment`: a cut for each filling, each with its own payment. `buyer`: one cut per buyer, at the first of her yeses in her line within the Terms that names a matching payment. |
| `several` | one of the words `full`, `split` | `full` | Where the spot gives a filling to several referrers for one yes (DubWeb's `per_buyer = each`): each gets the whole cut, or it is divided equally, rounded down, the rest staying with the payer of the cut. |
| `before_assent` | one of the words `owed`, `not_owed` | `owed` | Under DubWeb's `mode = after_buyer`: whether a cut is owed for a payment made before the referrer's assent. `not_owed` asks an order in time between a Money act and an Agreements act, which no knot gives, so it needs the Terms' clock (R6). |
| `on_refund` | one of the words `withheld`, `returned` | `withheld` | What a refund of the buyer's payment does (R7, R8). |
| `max_fee` | an amount | absent: none | Under `payer = split` only: the most rail fee the referrer bears per payout (Money draft 14, rule 21). Absent: she bears none. INFERRED: rule 21 reads an absent maximum as no cap; this stand-in reads it as none borne, so that the words must say it. |

## 4. The questions it answers

Each answer is one of draft 26's words (§3.6), names this stand-in (or the grammar rule where the answer is the grammar's), and gives its reason. Each cut is its own result: one per filling.

- **Q1, `cut_owed`.** Is a cut owed for this filling, and how much? **valid** with the amount; **not valid**; **not shown**; **unchecked**; **fork**; or, before it is asked, **invalid** (the Terms).
- **Q2, `cut_paid`.** Is the cut owed paid? **shown**, or **not shown** *as shown*.
- **Q3, `still_applies`.** Does what this filling gave still apply (K1's output; 5.5.3, 5.10.6)? **valid** (it applies, so the agreement is not dissolved), **not valid**, or the answer of Q1 where Q1 is neither.
- **Q4, `owed_back`.** Is a paid cut owed back by the referrer? **valid** with the amount, or **not valid**.
- **Q5, `payable`.** Can she be paid at all? **shown**, or **not shown** *as shown*.

## 5. The rules

In the order a verifier applies them to Q1; the first that fails gives the answer.

- **R0 (the grammar's, before it).** Where `before_assent = not_owed` and the Terms state no clock, the Terms are **invalid** under 5.8.6: the K1 cMIP that runs this stand-in declares it needs a clock (`stand-in: declaration form, waits for Development`). Named 5.8.6, not this stand-in.
- **R1. The spot's answer is read, never decided.** The answer of DubWeb's spot cMIP for the filling (its triple `Y`, `R`, `A_r`) is taken as it comes. Where it is not **valid**, Q1 MUST give the same word (**not valid**, **not shown**, **unchecked**), naming R1. Where it carries a qualifier, Q1 carries it (R13). This stand-in MUST NOT read the repost, the naming or the referrer's assent for itself.
- **R2. The cut as written.** The entry `cut` MUST be read as §3 gives it. A `payer` other than `seller` or `split`, both or neither of `share` and `fixed`, a `share` with no `amount` or outside 0 to 1,000,000, a `fixed` or `cap` in another unit than the price: **not valid**, naming R2. A cut paid by the buyer is not read: "It is held once: the payment matches the Terms" (5.9.2), and a price split at the source matches nothing.
- **R3. From which payment.** The cut is paid from the payment the buyer's yes `Y` names in `settlement` (5.9.1; `stand-in: settlement as a receipt or claim`), and from no other. `Y` names none: **not valid**. The act it names is not held: **unchecked** (5.13.3, "A missing act"). Held: as `stand-in: price matched with payment` answers, with `stand-in: payment naming the Terms`, and its payer the buyer: "does not match" gives **not valid**; "unknown" gives **not shown**, the reason "verification pending".
- **R4. How much.** `share` × the price's value ÷ 1,000,000, rounded down; or `fixed`; then no more than `cap`. Under `several = split`, divided by the number of valid fillings of this spot for the same `Y`, rounded down. **valid**, with the amount, in the price's unit.
- **R5. Once per payment, or once per buyer.** Under `per = buyer`, the buyer's line within the Terms (5.7.1) is read: an earlier yes of hers that a valid filling of this spot names, and whose payment matches, gives **not valid** for this one, *as shown*. Her line forked (5.7.2): **fork**, naming R5; MUST NOT choose. Her line not held before `Y`: **unchecked**.
- **R6. A payment made before her assent.** Under `before_assent = not_owed`, with `A_r` in the proof: the payment's anchoring and `A_r`'s are read *per clock* (5.8.5). Either not anchored: **not shown**, "not yet anchored". The payment anchored before `A_r`: **not valid**. Otherwise R4.
- **R7. A refund.** As `stand-in: words of sale` answers whether the buyer's payment was refunded. No answer: **unchecked**. Refunded, under `withheld`: what of the cut is unpaid is no longer owed; what was paid stays paid: **valid** for the amount paid, or **not valid** where none was. Under `returned`: the cut is no longer owed (**not valid**), and what was paid is asked under R8. A refund is a condition the words put on the filling from the start (5.10.7, "with every condition they put on it"), not a later act reaching it (5.10.6). INFERRED (friction.md, F-E4).
- **R8. Owed back only in her own name.** Under `returned`, a paid cut is owed back by the referrer only where her own assent `A_r` is in the proof: **valid**, with the amount. Where it is not (DubWeb's `mode = none`): **not valid**, naming 5.10.3, "What counts in their name is their own assent": she signed nothing within the Terms, so nothing is owed in her name.
- **R9. Paid.** A cut is paid by a payout whose receipt names in `fulfils` an obligation (Money draft 14, type 1) for this cut: signed by the payer R2 names (the seller, or the receiver as split service); its creditor the referrer; its amount the cut; its field 4 the Terms' root; its Envelopes `refs` naming `Y`, the yes the cut is for (a knot, 5.13.1; Money has no field for it). It is **shown** paid where the receipts naming it, each valid (rule 10), sum to the cut (rule 15), each counted with the rail fee R2's `max_fee` lets her bear (rule 21); or where a creditor's release she signed names it (rule 16). Otherwise **not shown**, *as shown*: no obligation held, one for less than the cut (the debtor's word against the Terms), not paid in full, or a payout pending. A batch (receipt field 8) may carry several payouts, each naming its own obligation; one payout naming several obligations counts for none (rule 12).
- **R10. Where she is paid.** A payout to her vault counts. A payout to her flow counts only where she has an act on the Terms (her assent `A_r`) or acknowledges the obligation by an act of her own that holds a pointer (Money draft 14, rule 17: "An obligation with no such act … counts only if paid to the vault, unless the payee acknowledges it"). Otherwise **not shown**, naming R10.
- **R11. Still applies.** Q3 is **valid** while Q1 is **valid** and Q2 is **not shown**: the filling still applies, and the agreement is not dissolved (5.5.3). **not valid** once paid, released, or nothing owed. Otherwise Q1's word.
- **R12. Each cut its own result; owed in her name.** An unpaid cut is owed toward the referrer: the Terms "count in the known parties' names toward the holder" (5.10.6), and the obligation names her as creditor. It MUST NOT be netted against another cut, and no other filling's payment or refund reaches it. Where no payee pointer or vault of hers is held, Q5 is **not shown**, *as shown*, and the cut stays owed and open (as v38's 2.4 has it: "their share stays as an open obligation").
- **R13. Qualifiers carried.** A qualifier on the spot's answer (*disputed*, 5.12.6) is carried on Q1 and what rests on it; R5's answers are *as shown*; R6's *per clock*.

## 6. What a referrer can check from bytes, and what is the seller's word

| What | From bytes, by her | The seller's word, unless shown |
|---|---|---|
| The cut the Terms give | yes, where she holds the Terms, their words and the K1 cMIP | |
| That she fills the spot | the spot's answer, where she holds `Y`; `Y` at the keepers | |
| That `Y` names a payment | yes: `Y`'s `settlement` | |
| That the payment matches the price | | **yes**: the receipt is private, "visible to their parties" (Money draft 14, Part three); she is no party to it: **unchecked** for her (R3) |
| A refund | | **yes**: private to the buyer and the seller; she is told "withheld" on their word, or **unchecked** |
| The debt to her | yes: the obligation names her as creditor, so it is hers to see | its amount is the debtor's word, checked against the Terms (R9) |
| Her payouts | yes: she is the payee and signs the receipts | |
| Her pointer, her vault | yes | |

INFERRED: the cut's whole base is private to two people she is not. Friction F-E6.

## 7. What it never does

Each of §6's guarantees, and how this stand-in leaves it whole:

- **Who signed.** It counts the obligation only from the payer R2 names, the release only from the referrer, an owed-back cut only in the name of a referrer who signed (R8). No cut counts in anyone's name by the seller's naming alone.
- **What names what.** It reads `settlement`, `previous`, `fulfils`, field 4 and `refs` as knots (5.13.1), never content. It never reads a repost.
- **A fork.** The buyer's forked line gives **fork** (R5); it never picks a tip.
- **The stated where.** It takes `Y` and `A_r` only as the spot answers them, at the where (5.8.2). Money acts are not agreement acts: they need no keeper.
- **An anchoring.** Order in time only *per clock*, from the acts' own anchoring (R6); never a reader's.
- **The unknown party's protection.** No ending reaches the cut (5.10.6). No later act changes it but a condition the words wrote from the start (R7). Nothing is owed in her name she did not sign (R8). It gives no power (5.10.7).

## 8. The header

Header draft 1's lines, for the acts this stand-in reads:

- **Terms**: A6 `amount` shows the price. **No line shows the cut**: it stands in the K1 parameters, and no line shows parameters (A7's note). D1, D3, D4 for the K1 cMIP show its fingerprint, its tasks and its fee; not that it pays a referrer. INFERRED: the cut has a byte and no line.
- **The obligation** (Money, type 1): C1 to C5 (C5: field 4, the Terms); M1 `receiver` from field 1, the referrer; A6 from field 2, the cut. It reaches the Terms' text through field 4, so its A6 and M1 are compared with the Terms' block: the cut against the price, the referrer against the seller: **not matching**, though valid. Friction F-E7.
- **The payout's receipt**: C5 `fulfils` the obligation; M1 the referrer; A6 the amount, net of fee. Compared through the obligation with the same block: **not matching** again.
- **Lines a person needs and the header lacks**: for the referrer, "the cut, and who pays it"; for the buyer, nothing (her price does not change).

## 9. Suite steps

v38 names no `stand-in: referrer's cut`. The steps that name a referral (COUNTED: 3 of the 226 lines under "Scenarios" that open with a step number, by `grep`; A's script, by its own reading, parsed 219): 2.4, 2.4d and 2.4l, each under `stand-in: waterfall split`. How they run with this stand-in beside DubWeb's spot:

- **2.4.** "a referral signed in the buyer's claim": **does not fit**: field 6 goes (S12); the buyer's yes names the repost instead. "The split service resolves the referral as a role share with the buyer's signed evidence and pays the referrer's pointer": **pass**, under `payer = split` (E29). "a referral the service names on its own earns nothing": **pass**: no yes of the buyer's, no filling (R1; E06). "A second referrer has declared no payee pointer; their share stays as an open obligation": **pass** (R12; E37, E27).
- **2.4d.** "A referral share is below the rail's minimum: the split service holds it as an open obligation and pays it once enough has accumulated": **pass**, with a note: each cut is its own obligation (R12); paid later in a batch, each payout naming its own; one payout for several obligations counts for none (rule 12, the step's own last sentence). "Each payout arrives net of the rail fee its receiver bears": **pass** (`max_fee`; E29).
- **2.4l.** "a referral the buyer signs in the claim of the first hop fills A's role share … one the conversion service names fills nothing": **does not fit** the first half (field 6); **pass** the second (R1). On a route, `Y`'s `settlement` must name the last hop's receipt, the one in the price's unit, as S3 matches it. INFERRED.

## 10. Vectors and checker

`vectors.json`, beside this file: 42 cases, at least one per rule (R1 4, R2 2, R3 4, R4 5, R5 3, R6 4, R7 3, R8 2, R9 5, R10 3, R11 3, R12 3, R13 1), every answer word (valid, not valid, shown, not shown, unchecked, invalid, fork) and every qualifier (as shown, per clock, disputed). No bytes: encoding 3's open items 14, 15 and 21 are open, and the K1 parameters have none. The checker, `tools/dubpay/wave-4/referral-cut/check.mjs`: 42 of 42 match. COUNTED.

## 11. Limits

- No bytes, no keys, nothing signed or paid; test names only.
- The spot's answers are inputs, as DubWeb's draft would give them; DubWeb wrote no vectors (its §7, "none written yet").
- Partial refunds are not read: `stand-in: words of sale` answers refunded or not.
- A cut in another unit than the price, and a cut through a route across units, are not read.
