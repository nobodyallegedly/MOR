# DubPay W4-C: refund after a contest, the report

*DubPay, wave 4, session C, 29 November 2026, for the Dubsar Suite lead and, through the lead, the MOR lead. A record of work and a proposal, DubPay's, not a decision. Author: Nobody, allegedly. Marks: TRACED, COUNTED (rerunnable), INFERRED.*

**The wish** (Nobody, allegedly, 26 November): "We need to change the current wish to updating the core after the findings"

> **Agreements is not to be used bare.** (draft 26, §0) His words (28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

**Ground** (each branch fetched 29 November): draft 26 at `6b058a9` (pull request 292), its companion and report; header draft 1 (pull request 433); v38 (pull request 373); Money's stand-ins, `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` (pull request 456), read whole first; catalogue v2's M8 and M6 (`claude/dubpay-w3-catalogue-v2`), as ground only; on main, `docs/decisions.md`, the handover, Money draft 14. The text was built on draft 26 as written; its form follows DubLaw's buyer's spot (`claude/dublaw-w4-e-buyer-spot`).

## What I wrote

Under `reports/dubsar/dubpay/wave-4/C/refund-after-contest/`:

- `refund-after-contest-draft-1.md`: the cMIP. What a contest asks of Money, and nothing else. Main task K7 (a **release**: the holder's Statement naming the contest in `relies_on` and the payment's settlement in `settlement`); second socket K3 (a power of that kind, carrying the Terms' settings: `reads`, `decided_by`, `holder`, `release_to`, `judge`, `holder_decides`, `decide_by`, `on_silence`, `release_by`). Rules RC-1 to RC-13. For the buyer's contest and the baker's: what is owed back, to whom, through which route (`stand-in: refund route shown`), what stays the payer's word, who holds, who decides, from what evidence, and the way out if the holder stops (section 4). It never decides a contest (RC-12); the judge is not the vault unless the Terms say so (RC-2).
- `stand-ins/declaration-form.md`: "stand-in: declaration form, waits for Development".
- `stand-ins/contest-answer.md`: the contest's answer, waits for DubLaw's contest cMIPs (none written yet).
- `stand-ins/baker-holder.md`: the holder of the baker's rights, waits for Envelopes.
- `stand-ins/clock-and-anchoring.md`: waits for draft 26 §7's first two lines.
- `vectors/refund-after-contest.json`: the cases.

Under `tools/dubpay/wave-4/refund-after-contest/`: `check.mjs`, the checker (Node, no dependency; its first lines say it is not a verifier of the core).

## The vectors and the checker

`node tools/dubpay/wave-4/refund-after-contest/check.mjs`: **47 cases, 47 match, 0 do not** (COUNTED). Answer words given: shown, not shown, unchecked, invalid, valid, not valid, fork, **7 of 7** (COUNTED); qualifiers **as shown** and **per clock**. Every rule RC-1 to RC-13 names at least one case, and the grammar rules beneath (5.2.1, 5.6.4, 5.7.1, 5.7.2, 5.8.6, 5.14.1) are reached (COUNTED). No bytes: encoding 3's open items 14, 15 and 21.

## Suite steps

v38 names no contest stand-in; this cMIP fills the contest's part of `stand-in: words of sale`. Steps naming both that stand-in and a contest: **3** (COUNTED: `grep -c` over v38's 226 numbered step lines; the command: the step lines are those opening with a number and a dot under a `###` scenario heading, filtered for "stand-in: words of sale" and "contest", case-insensitive). TRACED each:

- **2.1**, the musician's contest: **pass** (no standing, shown, nothing owed).
- **2.4l**, the buyer through a route: **pass** for the contest (the conversion service has no standing, "shows nothing"); **does not fit** for the refund, owed hop by hop with no stand-in (P3).
- **9.6**, a purchase contested after an ending: **pass** with no power ("changing nothing"); with a power, the owed refund stands after the ending; v38's "past that by each party in the share it received" is the split's, **does not fit** here.

## Friction and breaking

Each with its rule and DubPay's lean, INFERRED; the text's section 13 holds them whole.

- **F1, breaking (5.14.1 against the companion's P12 hand-off).** The baker, in the copier's Terms, is neither a known party nor a filling's holder: under his "Who may contest" the baker's contest cannot count. *Lean*: it counts only where the contested Terms give the holder of the baker's rights a spot; otherwise it is a word on the record and asks nothing of Money. His question, below.
- **F2, breaking (5.6.4, 5.5.3).** A release made `for` the seller after the agreement ends counts for nothing: a seller can end the Terms and freeze held money. The refund owed stays shown (RC-13); no release can count. *Lean*: the core says a power's acts toward a filling's holder count after the ending, as 5.4.3 reads the Terms toward that signer.
- **F3, the core lacked it (§6).** No task asks what is owed back or who holds money (K6 gone); the owed answer is used by no grammar rule. *Lean*: a socket in Money's redraft.
- **F4, two Dubs differ (§4.3 `kind`, K7).** A kind's parameters are the release's signer's, so the Terms' settings must sit elsewhere: K3's socket here, K1's parameters by A's S2's pattern. *Lean*: K3.
- **F5, two Dubs differ (5.14.1).** Nothing ties a contest's `settlement` to its signer's own payment; RC-6 checks it against the filling's proof.
- **F6, the header misleads.** No line shows who holds, who decides, whether they are one, the dates, or a release's outcome and amount; a partial refund matched against A6 shows "not matching".
- **F7, two Dubs differ (5.7.2).** Two contradicting releases one after another: RC-10 keeps the first; another reader the latest.

**Money stand-ins the file lacks**, findings for DubPay's A (not invented): P1, a refund naming the settlement it refunds; P2, held money released to another party; P3, a refund along a route; P4, a payment to the baker; P5, a refund owed as the holder's open, visible debt.

## Stand-ins used

From `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md`, by name, each with what it waits for:

- `stand-in: price in Money's amount form`: not named.
- `stand-in: payment cMIP named in the words`: not named.
- `stand-in: price matched with payment`: not named.
- `stand-in: settlement as a receipt or claim`: not named.
- `stand-in: payment naming the Terms`: a payment names the Terms it read; the purchase version goes.
- `stand-in: receiver named in the words`: the receiver as a payee pointer's cMIP.
- `stand-in: refund route shown`: not named.
- `stand-in: flow or vault by Money's rule 3`: the two pots and their keys stay, what goes where becomes grammar for a cMIP.
- `stand-in: no Control, receipts only`: the Control socket.

Under `stand-ins/`: the declaration form (Development, §7); the contest's answer (DubLaw's contest cMIPs); the holder of the baker's rights (Envelopes); the clock and anchoring (§7's first two lines). Cited, not used: `stand-in: words of sale` and `stand-in: waterfall split`, in the suite steps only.

## The seam with DubLaw: questions only

As the report's line 14 leaves them (whom a contest reaches, who answers it), and his "fulfilled its end":

1. **Whom a contest reaches.** Does the buyer's contest reach the holder as well as the seller, so that a holder may act on it?
2. **Who answers it.** Is the answer an act (a Statement of a K7 kind, signed by a judge, that a release can name in `relies_on`), or only a computed answer? Is it final? May it give a part of the amount?
3. **What shows "fulfilled its end".** Does the buyer's spot's proof expose the settlement it rests on, so that a contest's `settlement` can be checked against it (F5)? Does a payment shown only by the payer's claim, or still pending, fulfil it?
4. **The baker.** Will DubLaw's baker's contest come with a spot for the holder of the baker's rights (F1), or wait for his answer?

## Questions

**For the MOR lead**, one batch, each with DubPay's lean (INFERRED):

1. **F2**: may a power's act toward a filling's holder (a release, a refund) count after the agreement's ending? *Lean*: yes, under 5.4.3, one sentence in 5.6.4.
2. **F4**: where do a K7 kind's Terms-side settings go: K3's socket or K1's parameters? *Lean*: K3's socket, one place for every Dub of this wave.
3. **F3**: should Money's redraft give held money (a holder, its release and refund) a socket and the stand-ins P1, P2 and P5? *Lean*: yes, for the Money review.
4. **F6**: may the header gain lines from a power's parameters (who holds, who decides)? *Lean*: one line, "holds", and one, "decides", or a client warning where they are one.

**For Nobody, allegedly** (one): **May a baker contest Terms they never signed?** His "Who may contest" (29 November, 12:24–12:26), whole: "Initially, it was agreed that only a buyer could make one. So, that means that an unknown party that has signed and fulfilled its end can, a partner can, but a nobody cannot." In the copier's Terms, the holder of the baker's rights is neither a buyer nor a partner. *DubPay's lean*: no, unless the contested Terms give the baker a place (a spot); otherwise the baker's contest stays a word on the record, and the copy stays legible, not forbidden.
