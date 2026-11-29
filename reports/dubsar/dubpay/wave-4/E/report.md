# DubPay W4-E: the referrer's cut, report

> **Agreements is not to be used bare.** (Agreements, draft 26, §0) His warning (28 November, 14:06, `docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

*DubPay's session W4-E, 29 November 2026, for the Dubsar Suite lead. A record of work and a proposal, DubPay's, not a decision. Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core. Marks: TRACED, COUNTED (by the checker), INFERRED (DubPay's).*

**The wish** (Nobody, allegedly, 26 November, 16:46): "We need to change the current wish to updating the core after the findings"

**His condition for this wave** (29 November, 12:58, as the Dubsar Suite lead's order quotes it): "All three is fine, keeping in mind that work continues on money, development, …."

**His ask** (29 November, 01:26): "Let”s clean it, finish it and compile the scenarios and the cMIP questions for the Dubsar team, they’ll build on it and tell us the friction and the breaking."

**Both starting conditions held** (checked 29 November): `claude/dubpay-w4-stand-ins` holds `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md`, read whole; `claude/dubweb-w4-C-referral-repost` (commit 0aa441b…) holds `reports/dubsar/dubweb/wave-4/referral-repost/` with the draft spot cMIP and its questions for DubPay. **DubPay's W4-C (the contest) is not pushed**: the refund is read through `stand-in: words of sale` only.

**The branch.** This session's harness requires the branch `claude/dubpay-w4-referral-giahaa`, cut from main at deff1ff…; the order named `claude/dubpay-w4-referral`. Same work, a suffix the session adds.

## What was written

- `E/answers-to-dubweb.md`: DubWeb's eight questions (its §6, with `repost.md`'s P1 to P7 paired to them), one by one, each with the rule and the case that shows it; and a lean on its key 11, `money`: drop it.
- `E/referral-cut/stand-in-referral-cut.md`: **stand-in: referrer's cut, waits for: Money's redraft (no referral field; the cut paid through the pipeline the Terms point to)**. Not a cMIP. It reads DubWeb's spot's answer and never decides it (R1); says from which payment the cut is paid (the one the buyer's yes names in `settlement`, R3), by whom (the seller, or the split service the Terms name; never the buyer, R2), how much (a share, a fixed sum, a cap, R4), once per payment or per buyer (R5), what a refund does (R7, R8), when it is paid (R9, R10) and when it stops holding the agreement open (R11); each cut its own result, an unpaid cut owed toward the referrer (R12); and, in a table, what the referrer can check from bytes and what is the seller's word.
- `E/referral-cut/vectors.json`: 42 cases.
- `E/stand-ins/declaration-form.md`: `stand-in: declaration form, waits for Development`: a clock, only where the cut asks whether the payment came before the referrer's assent.
- `E/friction.md`: F-E1 to F-E10, and what Money's redraft must give.
- `tools/dubpay/wave-4/referral-cut/check.mjs`: the checker, Node, no dependency; its first lines say it checks text against vectors and is no verifier of the core.

## Vectors and checker

COUNTED: 42 cases; `node tools/dubpay/wave-4/referral-cut/check.mjs` gives **42 of 42 match, 0 differ**. Every rule R1 to R13 has at least one case (R4 and R9 five each; R13 one), and R0's answer (5.8.6) one. Every answer word is given: valid, not valid, shown, not shown, unchecked, invalid, fork; every qualifier: as shown, per clock, disputed. Questions asked: whether a cut is owed 27, whether paid 8, whether it still applies 3, owed back 2, payable 2. No bytes: encoding 3's open items 14, 15 and 21 are open, and the K1 parameters have none; said so in the file.

## Suite steps

v38 names no `stand-in: referrer's cut`. The steps that name a referral, all under `stand-in: waterfall split` (COUNTED, 3):

- **2.4**: the split service pays the referrer from the buyer's evidence: **pass** (E29); a referral the service names alone earns nothing: **pass** (E06); a referrer with no pointer, an open obligation: **pass** (E37, E27). "a referral signed in the buyer's claim": **does not fit** (field 6 goes).
- **2.4d**: a share below the rail's minimum, held, paid later net of fee: **pass**, each cut its own obligation, payouts in a batch (E29); one payout against two obligations counts for neither (rule 12).
- **2.4l**: the referral in the claim of the first hop: **does not fit**; one the conversion service names fills nothing: **pass**. On a route, the yes's `settlement` names the last hop's receipt (INFERRED).

## Friction and breaking

Where the core cannot be built on as written:
- **F-E3**: Money draft 14's rule 17 counts a payout to the flow of a payee with no act on the agreement only once she acknowledges it. A referrer who only reposted is owed, but paid only at her vault or after one more act of hers.

Where two Dubs would build differently:
- **F-E1**: no task asks what a filling is owed; DubPay puts the cut in K1's parameters (5.10.7), DubWeb reserved a place in K5's.
- **F-E2**: "by the assent its proof holds" when the proof holds none of the holder's (DubWeb's L1).
- **F-E4**: a refund is a later act, yet "Nothing changes what a filling has except an assent its holder signs".
- **F-E8**: nothing ties a payout to the yes it pays (DubPay uses `refs`).

Where the header misleads:
- **F-E7**: the cut's obligation and payout are compared with the Terms' price and seller and shown not matching; no line shows the cut.

Where the core lacked something:
- **F-E5**: an owed sum that cannot be paid holds the agreement open for good; no lapse.
- **F-E6**: the referrer is no party to the payment her cut rests on, so for her it is unchecked.
- **F-E9**: four stand-ins A's file lacks (rules 15, 16 and 17; a refund naming its payment).

## Stand-ins used

From `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md`:
- `stand-in: price in Money's amount form` (S1): waits for: not named.
- `stand-in: payment cMIP named in the words` (S2): waits for: not named.
- `stand-in: price matched with payment` (S3): waits for: not named.
- `stand-in: settlement as a receipt or claim` (S4): waits for: not named.
- `stand-in: payment naming the Terms` (S5): waits for: a payment names the Terms it pays under (Money); the purchase version goes.
- `stand-in: receiver named in the words` (S6): waits for: the receiver as a payee pointer's cMIP.
- `stand-in: no Control, receipts only` (S11): waits for: the Control socket.
- `stand-in: referral by the buyer's knot` (S12): waits for: the referral field goes.
- `stand-in: words of sale` (S14): waits for: not named.
- `stand-in: waterfall split` (S15): waits for: not named.

This session's own:
- `stand-in: referrer's cut`: waits for: Money's redraft.
- `stand-in: declaration form, waits for Development`: waits for: Development's form (draft 26, §7).

Read directly, labelled, for lack of a stand-in in A's file: Money draft 14's rules 15, 16 and 17 (F-E9). DubWeb's S-T1, S-E2 and S-I1 come in through its spot's answer only.

## Questions

**For the MOR lead, one batch, each with DubPay's lean (INFERRED):**

1. Where what a filling is owed is written (F-E1). *Lean*: K1's parameters; K1's row in §6 to name "what a filling has" among its parts for machines; DubWeb drops K5's key 11.
2. Whether a refund may lower an unknown party's cut (F-E4). *Lean*: yes, where the words wrote the condition from the start; 5.10.7 to say that such a condition reads later acts as evidence and is no later act reaching the filling.
3. Rule 17 for a referrer who signed nothing (F-E3). *Lean*: for Money's redraft; keep vault-or-acknowledge, a repost is not the payee's act on the agreement.
4. The header's matching for Money acts that do not pay the price (F-E7). *Lean*: their A6 and M1 shown, not compared.
5. Who must be shown the payment a cut rests on (F-E6). *Lean*: client conformance in Money's redraft: the payer of a cut shows it to the holder.

**For Nobody, allegedly, one:**

Should a referrer's cut that can never be paid (she has no wallet pointer) keep the seller's agreement open forever? *DubPay's lean*: no; the Terms' words should be able to say when an unclaimed cut lapses, on the agreement's clock; the core still sets no lapse of its own.
