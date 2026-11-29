# The leg report, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

*DubLaw, wave 4, session H, 29 November 2026. Author: Nobody, allegedly. A proposal: nothing in it is chosen. Marks: TRACED, COUNTED, INFERRED.*

> **Warning. Agreements is not to be used bare.** (draft 26, §0)
>
> His words (`docs/decisions.md`, 28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> This kind answers the report's cMIP questions 2 (the report that answers a call), 5 (the confirmation) and 6 (the leg report's lines), on the Agreements side. Its money lines are DubPay's. A report is the MICS's act in waiting: this kind stands in for it, and may be swapped whole.

## 1. The task it plugs into

- **Task**: K7, Kind (draft 26, §6). TRACED.
- **Socket**: Statement, `kind`, where it is a fingerprint (§4.3): this cMIP's.
- **Its one question** (§6, quoted): "What does a Statement of this kind state, and which cMIPs read it?"

**Why K7** (INFERRED). Draft 26 gives a report no act: "A report is the MICS's act type" (encoding 3, §6), and the MICS's report block is not written (v37 holds none: draft 26's report, "For the other texts"). The only act of Agreements that can carry a signer's word about a leg, made within the Terms that hold it, is a Statement, and what a Statement states is K7's. So the report of a leg is a Statement of this kind, until the block lands (`stand-ins/report-block.md`). Another builder would wait for the block and write nothing in Agreements; that is friction LR-F1.

**Lines 2, 5 and 6 in one kind** (INFERRED): the doer's report and the receiving side's report, the confirmation of a buyer's payment among them, are one act with one rule set; which side, and which lines, are its content.

**In plain words.** A side of a leg says, in a signed Statement within the Terms, what it received, and, for the doer, what it passed on, kept and still owes. A receiver that names the payment's settlement confirms a buyer's payment.

## 2. Parameters

The kind carries none. Its `content` (§4.3, "what is stated, by fingerprint or inline as the kind says"), proposal:

| Entry | Type | Meaning |
|---|---|---|
| `leg` | a number, from 0 | the leg, by its place among the legs the Terms' legs part gives (`legs-calls-part-draft-1.md`) |
| `side` | `doer` or `receiving` | "Each signer reports its own half only" (the companion's item 162, 5.11.3, as it left) |
| `lines` | a list; each `{line, to, by, amount}` | `line`: `received`, `passed_on`, `own_part`, `kept` or `owed` (the companion's item 189, K6's row: "what was received … what was passed on … the doer's own part … what was kept … what is still owed"); `to`: a party's position, a root, or a signer; `by`: the act it came or went by, a settlement; `amount`: DubPay's (`stand-ins/leg-report-money-lines.md`) |

## 3. Accepts and produces

**Accepts** (§6's K7 row, TRACED): "the `kind` fingerprint, the Statement's `content`". **Needs more, named** (INFERRED): the legs part's answer for the Terms its `terms` names; the K5 answers for a filling side; whether an act made for an agreement is its signature (5.1.2); the ending's answer (K4) and the report's order against it (5.13.4); the settlement acts its lines name.

**Produces** (§6's K7 row: "the meaning of `content`, and how cMIPs may read it"): two answers, naming "the leg report, draft 1":

1. **It answers the call** of leg `leg`, as side `side`: **valid**, **not valid**, **unchecked**, **not shown**, or the verifier's **fork**.
2. **It is the confirmation** of the payment a settlement records: the same words.

## 4. What it declares it needs

In plain words (`stand-ins/declaration-form.md`): **no clock, no keeper.** Beyond §6's K7 row: the legs part's answer, K5's, K4's and the order against it.

## 5. The rules a verifier applies under it

A fork in the signer's line is answered first, **fork** (5.7.2): nothing built on a tip counts (5.12.3).

- **LR-1** (MUST) Read the Terms its `terms` names and their legs part (5.2.4). Terms or their K1 cMIP not held: **unchecked**. `leg` not among the legs: **not valid**.
- **LR-2** (MUST) That leg's call asks `side`: else **not valid**, "not called from this side"; the act stays its signer's word, shown. Where every rule holds, **valid**, naming LR-2: it answers the call.
- **LR-3** (MUST) It is signed by that side: in its own name (no `for`, no `under`, 5.6.3), by the signer or the holder of a filling the legs part names; or, for an agreement, `for` it and `under` its Terms, and its signature (5.1.2). Otherwise **not valid**, "signed by another than the side"; a K5 or 5.1.2 answer **unchecked**: **unchecked**.
- **LR-4** (MUST) Each side its own half: a `receiving` report carries `received` lines only; a `doer` report any of the five. Another line: **not valid**.
- **LR-5** (MUST) Every act a line names in `by` is also named in `settlement` or `relies_on`. "A verifier reads knots in fields, never in an act's content" (5.13.1): an act named in content only is no knot, and the report **not valid**.
- **LR-6** (MUST) An act a line names that is not held: **unchecked** (5.13.3).
- **LR-7** (MUST) This kind checks no amount and no sum. Asked whether the lines add up: **unchecked**, naming the seam (`stand-ins/leg-report-money-lines.md`), DubPay's.
- **LR-8** (MUST) The confirmation: a `receiving` report on a `pay` leg, its `settlement` naming a settlement whose `fulfils` names these Terms (DubPay S4, S5): **valid**. Not a receiving report on a paying leg, or no `settlement`: **not valid**; a settlement for other Terms: **not valid**; the settlement not held: **unchecked**.
- **LR-9** (MUST) The ending, beneath (5.5.3: "nothing made within it after its ending counts under it"): a report shown after acts enough for the ending (5.13.4) is **not valid**, naming 5.5.3; with no order shown, **not shown**, "no order shown against the ending". See LR-F2: this breaks.
- **LR-10** (SHOULD) One report per leg; a doer of several legs under one call reports each (the companion's item 162). Which lines each receiving side receives is the MICS's reading (`stand-ins/report-block.md`): this kind says nothing of it.

## 6. What it never does

- **Who signed**: a report counts only as its side's own half, in its signer's name or its agreement's (LR-3); no report is made for a holder of a filling but by a power she gave (5.10.7).
- **What names what**: every act it relies on is a knot in a field (LR-5); a report says nothing of an act it does not name.
- **A fork**: answered first; a report in a forked line is a tip like any other act (5.7.2, 5.12.3).
- **The stated where**: it is a Statement of the agreement, so where the Terms name keepers it counts only at the where (5.8.2).
- **An anchoring**: it reads no time; its order against the ending is by knots (5.13.4).
- **The unknown party's protection**: a report changes nothing a filling has (5.10.7); the buyer reports her own half or none; nobody is made to confirm (the companion's item 161: "These grammar rules make no Terms carry a call, and make no one answer one.").

## 7. The header lines a client shows

On the report: **C2** (`signer`); **C3** (`Agreements, Statement`, then `under` and this cMIP); **C4** (`through` its Terms, `by` `terms`); **C5** (`terms`, `relies_on` written `relied on`, `settlement`); **A2** (`for`) where made for an agreement; this cMIP's **D1** (`in kind`), **D3** (`Agreements K7`). **The header lacks** (INFERRED): a line for the leg and the side; the lines and their amounts (A6 translates Terms' `amount` and Money's acts, not a Statement's content); and a report made after the Terms' text is published has no block of its own, so its content is compared with nothing.

## 8. Stand-ins

- `stand-ins/report-block.md` (waits for the MICS's report block).
- `stand-ins/leg-report-money-lines.md` (waits for Money's Control socket, the companion's item 189; DubPay fills it).
- `stand-ins/declaration-form.md` (waits for Development).
- DubPay's S4 `stand-in: settlement as a receipt or claim` and S5 `stand-in: payment naming the Terms` (`reports/dubsar/dubpay/wave-4/A/stand-ins-money.md`), waits for: not named; and for S5, the ledger's "a payment names the Terms it read".

## 9. Vectors

`vectors/leg-report.json`, 31 cases, run by `tools/dublaw/launch-set/leg-report/check.mjs` (which reads the legs through the legs part's checker): every rule LR-1 to LR-10 and the fork beneath; every answer word it gives (valid, not valid, unchecked, not shown, fork). No bytes (encoding 3's open items 14, 15, 21). COUNTED.

## 10. Suite steps

No v38 stand-in names a report or a leg (TRACED, "Stand-ins"). Steps 1.3, 2.4d, 2.4l and 7.8 reach this kind: `suite-walk.md`.

## 11. Friction and breaking

INFERRED, each with its rule and lean.

- **LR-F1 (§2, the MICS; encoding 3 §6) — two builders would differ.** The report is "the MICS's act type", which no text yet gives. One builder writes it as a K7 Statement within the Terms (this text); another waits for the block, so no report exists for this wave. His "If it is truly the same thing twice, it is not required." (29 November, from 01:14) rules out both. *Lean*: the block, when written; this kind until then, swapped whole.
- **LR-F2 (5.5.3) — breaking.** A K7 report made after the ending counts under nothing, so a doer who passes on after the ending what was received before it cannot report it, and a receiver's confirmation of a buyer whose filling still stands (5.4.3) counts for nothing (vectors `lr-after-ending`, `lr-confirm-after-ending`). v38's model says the opposite: "the acts that deliver its standing obligations are still made under it … until each is delivered" (the MOR lead's answer 24). *Lean*: the report is the MICS's act, outside 5.5.3; or 5.5.3 takes answer 24's line.
- **LR-F3 (5.13.1, §6 K7).** Content is read for no knot, so a kind whose content names acts must have them in fields too, or a verifier never orders by them. Nothing in K7's row says so. *Lean*: one line in K7's row: "the acts its content names, it names in a field".
- **LR-F4 (5.7.2).** A report stands in its signer's line, so a doer's two reports with the same `previous` fork that line, and every act after them waits for a resolve. *Lean*: as written; a client chains its reports.
- **LR-F6 (5.9.1, 5.13.2; DubPay S4) — the core lacked something.** A settlement names the Terms it pays (S5), and nothing names its payer: a receipt is "signed by its receiver", and Statement `settlement` ties an act to a settlement, not to a payer. So a confirmation on Bea's leg naming another buyer's settlement of the same Terms is answered **valid** (vector `lr-confirm-other-payer`): the kind cannot tell. *Lean*: the buyer's filling names its settlement (its K5 proof), and LR-8 asks the confirmation's settlement to be the one the leg's filling rests on; for that, K5's answer must give its proof's acts (it does: §6, K5 "Produces") and Money must keep a settlement tied to one payment.
- **LR-F5 (the header).** The money lines a person reads to decide (what was kept, what is owed) have no line. *Lean*: the MICS's block gives the report its header lines.
