# DubPay W4-B: the waterfall split and the play-count split, the report

> **Agreements is not to be used bare.** (Agreements, draft 26, §0) His warning (28 November, as `docs/decisions.md` records it): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

*DubPay's session W4-B, 29 November 2026, for the Dubsar Suite lead and the MOR lead: a record of work and a proposal, DubPay's, not a decision. Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

**The wish** (Nobody, allegedly, 26 November): "We need to change the current wish to updating the core after the findings"
**His ask** (29 November, 01:26, `docs/decisions.md`): "Let”s clean it, finish it and compile the scenarios and the cMIP questions for the Dubsar team, they’ll build on it and tell us the friction and the breaking."

**Ground.** The precondition held: `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` is on `claude/dubpay-w4-stand-ins` (pull request 456), read whole first. Draft 26 read at 6b058a9; its plain sha256 matches P14's (`58ad8a2f…`). TRACED.

## What I wrote

Under `reports/dubsar/dubpay/wave-4/B/`:

- `waterfall-split/waterfall-split-draft-1.md`: the cMIP text in DubLaw's 13-part form, rules W1 to W14: every remainder an integer rule with a worked example, each line its own result, an unpaid line owed in its payee's name until a payout closes it, never matched against the price. With `vectors.json` and `stand-ins/` (`declaration-form.md`, `stake-as-given.md`, `role-evidence.md`).
- `play-count-split/play-count-split-draft-1.md`: rules P1 to P12: pro rata or user-centric, the month per clock. With `vectors.json` and `stand-ins/` (`declaration-form.md`, `use-record.md`).
- This report.

Under `tools/dubpay/wave-4/`: `waterfall-split/check.mjs` and `play-count-split/check.mjs`, one dependency-free Node script each: text against vectors, not a verifier of the core.

## Vectors and the checkers

COUNTED (`node check.mjs` in each folder): **waterfall split, 26 cases, 26 match, 0 mismatch**, every rule W1 to W14 and every answer word it gives (valid, not valid, unchecked, not shown, invalid, fork, *as shown*, *disputed*) with a case; **play-count split, 20 cases, 20 match, 0 mismatch**, every rule P1 to P12 and every word (those, less *disputed*, plus shown and *per clock*). Changing three expectations in one file and two in the other gave 3 and 2 mismatches: the checkers can fail. No bytes: encoding 3's open items 14, 15 and 21, and every Money act's form, are open.

## Suite steps

COUNTED by the checkers, from the tables in each text. The readings are INFERRED.

- **Waterfall split: 37 steps.** Pass 17, pass in part 12, does not fit 3, open 5, **fail 0**.
  - *Pass:* 1.7a, 1.9d, 1.9f, 2.1, 2.2, 2.5b, 3.7q, 3.7x, 3.9b, 3.9h, 3.9v, 3.9z, 3.9ag, 3.9am, 3b.7aj, 7.7d, 7.8.
  - *Pass in part:* 1.3, 2.4, 2.4d, 2.4f, 2.4k, 2.4l, 3.7t, 3.7ai, 3.9t, 3.9u, 7.8a, 7.8b.
  - *Does not fit:* 1.9g (the receipt's field 9), 2.3 (no header line for a plan), 2.4e (a rail Module's evidence).
  - *Open, for wave two:* 1.4, 3.6, 3.9o, 3.9ad, 9.1 (from which payment a moved share pays).
- **Play-count split: 3 steps,** 7.1, 7.4 and 7.7, each pass in part. The parts that do not fit: an "invalid" ownership agreement, the batched payout proof, and a split made after the closing.
- **The reading.** v38 writes these steps on draft 24's publication (fields 1, 3, 9's task 8, 11, 12; split key 8). Each is read onto draft 26: the publication as the pipeline's Terms, the plan in K1's parameters. The verdicts hold only under that reading.

## Friction and breaking

INFERRED, each with its rule; the leans are in the texts.

**Where it cannot be built as written:** **no socket** (§3.1 **Task**; §6, "K6 and K8 are no longer this text's"): K7 covers only the split act, "definition only", K1 only "format"; both texts stand in K1's parameters as a working placement (WF1, PF1). **Money that arrives after the end** (5.5.3, "nothing made within it after its ending counts under it"): a split of a late payment under ended Terms counts for nothing, against v38's model that delivering acts "are still made under it" (the MOR lead's answer 24, to check); only a filling has an exception (5.4.3) (WF5, PF7).

**Where the core lacked something:** a cMIP in parameters is no task, so 5.8.6 ("in any socket") does not reach it, and Terms naming the play-count split with no clock stand (WF2, PF2); a Money receipt names no clock, and nothing places it on the Terms' clock (PF6).

**Where two Dubs would build the same thing differently:** the split as a K7 Statement, a part of K1's reading or a Money act (WF3); a month of receipts in `relies_on`, in `content` or one split per receipt (PF3); the stake's agreement in the plan or in the receipt's field 9 (WF9); where an unfilled role share goes (WF10) and a silent listener's money (PF5); v38's "invalid" for a split that does not sum (3.7t), Terms with no vault (3.7ai) and ownership Terms naming a split cMIP (3.9t), where §3.6 lets only §5's cases be invalid, so a cMIP answers not valid (WF4).

**Where the header misleads:** a plan in K1's parameters gets no D group, so the money code a Terms act runs on does not show, and no line shows a split's lines or the play-count model (WF8). With `fulfils` naming the split, a payout now reaches its text (the route the stand-ins file's F7 lacked), but the header's matching then compares its A6 with the Terms' price: a valid 340 reads "not matching" 1,000 (WF7).

**Findings for DubPay** (Money stand-ins the file lacks, not invented): FD1, one payout closing several owed lines; FD2, a holder's release closing an owed line; FD3, a payout in another unit than its line's; FD4, the payer of a receipt, which user-centric needs; FD5, a backup service and its failed attempt (v38's fields 11 and 12).

## Stand-ins used

**Money's**, by name from `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md`, with what each waits for: `price in Money's amount form` (not named); `payment cMIP named in the words` (not named; its placement copied for the plan); `price matched with payment` (not named); `settlement as a receipt or claim` (not named); `payment naming the Terms` (the ledger's "a payment names, by fingerprint, the Terms it pays under (Money)", and the purchase version goes); `payee of an agreement party` (the receiver as a payee pointer's cMIP); `flow or vault by Money's rule 3` (the two pots and their keys stay, what goes where becomes grammar for a cMIP); `no Control, receipts only` (the Control socket); `referral by the buyer's knot` (the referral field goes); `cMIP fee shown, owed only by the words` (not named); `waterfall split`, S15, the one filled here (not named).

**This session's**, each in its own file under `stand-ins/`: `declaration form`, twice (waits for Development, draft 26 §7); `stake as given` (waits for DubLaw's `stand-in: stake and transfer`, wave two); `role evidence` (waits for Development's modules and the relay transport cMIP); `use record` (waits for Development's modules).

**Open, listed only:** from which payment a moved share pays its new holder (wave two, DubLaw's).

## Questions

**For the MOR lead, one batch, each with DubPay's lean (INFERRED):**

1. Where do the splits plug in until Money gives a socket? *Lean:* the K1 parameters' `split` entry, beside `stand-in: payment cMIP named in the words`, taken by every Dub of the wave so two do not build it two ways; then one Money split socket, bringing 5.8.6 and a D group (WF1, WF2, WF8).
2. Is a split an act? *Lean:* a Statement of a K7 kind, so payouts name it in `fulfils` and reach their text (WF3, WF7).
3. What does the header's matching compare for a payout? *Lean:* A6 against the price only for the payment into the pipeline; a payout against its split (WF7).
4. v38's "invalid" where a cMIP can say only "not valid"? *Lean:* reword 3.7t, 3.7ai, 3.9t and 7.1 (WF4).
5. How is a Money receipt placed on the clock of the Terms it names? *Lean:* Money's redraft or the clock's layer says (PF6).

**For Nobody, allegedly (one question, in plain words):** When a split agreement has ended, money can still arrive under it (an old wallet pays the old price). As written, nothing the service signs under the ended agreement counts, so that money can never be passed on by its rules. Should the service still divide it by the old agreement's rules? *DubPay's lean:* yes, in the same way that what an unknown party was given still holds after the end; otherwise the money stays owed with no rule to pay it out (WF5).

## Limits

v38's 40 split steps were read by the sentences naming a split, payout, share or stake, with each step's opening; the draft 26 companion only where the stand-ins file cites it. DubLaw's `_team/dublaw/wave-4/` was not found on main: the form is applied as this session's order quotes it. Pushed to `claude/dubpay-w4-splits-6qv2ej`, the branch the environment assigns, not `claude/dubpay-w4-splits`. Nothing signed, posted or paid.
