# DubLaw wave 4, H: legs, sequences and reports (cMIP questions 1 to 6)

*DubLaw's session W4-H, 29 November 2026, for DubLaw and, through the Dubsar Suite lead, the MOR lead. Author: Nobody, allegedly. A record of work and a proposal: nothing chosen. Marks: TRACED, COUNTED (by the checkers, rerunnable), INFERRED.*

The stint's wish (Nobody, allegedly, 26 November 2026): "We need to change the current wish to updating the core after the findings"

> **Agreements is not to be used bare** (draft 26, §0). His words (`docs/decisions.md`, 28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

**Ground** (each read at its commit): draft 26 at 6b058a9a (PR 292), `sha256sum draft-26.md` = 58ad8a2f… as required (TRACED; the tagged hash c60cc43f… taken from the report, not recomputed); encoding 3, the companion, the report; header draft 1 at 96bd525e (PR 433); v38 at c894ab4c (PR 373); on main the handover, the lead's note of 28 November and the ledger; on the Mac the order, RULES, his six answers and the 25 questions; wave one's B to F and DubPay's stand-ins at their commits. The ledger dates his warning 28 November, 14:06, not 29 November: quoted from the ledger.

## What I wrote

Under `reports/dubsar/dublaw/wave-4/H/`:

- `findings.md`: the six lines mapped to tasks and sockets; finding pages F1 (beyond one level), F3 (the walk across a sequence: no socket), F4 (reading beyond the leg: no socket), F5 (access: no socket).
- `legs-calls-part-draft-1.md`: **K1, `body`, a part** (on the lean of question 6), lines 1, 2, 3 and 5: each leg's doer and receiving side, the passing-on task, the calls before paying, the buyer's leg by this part's default. Rules LC-1 to LC-10.
- `leg-report-draft-1.md`: **K7, `kind`**, lines 2, 5 and 6: a side's report of its own half, the confirmation of a buyer's payment, the five lines (amounts DubPay's). Rules LR-1 to LR-10.
- `disclosure-draft-1.md`: **K3 (main) and K7**, line 4: consent by a power of a kind; the outvoted member; the buyer's data reached only by her own act. Rules DS-1 to DS-9.
- `suite-walk.md`: v38's steps and the companion's scenario on legs.
- `stand-ins/`: `declaration-form.md`, `report-block.md`, `data-path-gate.md`, `leg-report-money-lines.md`.
- `vectors/`: one JSON per cMIP.

Under `tools/dublaw/launch-set/`: `legs-calls-part/check.mjs`, `leg-report/check.mjs` (reads legs through the first), `disclosure/check.mjs`. Node, no dependency; each says it checks text against vectors and is not a verifier of the core.

## Vectors and checkers (COUNTED)

| cMIP | Cases | Rules covered | Answer words | Result |
|---|---|---|---|---|
| legs and calls part | 33 | LC-1 to LC-10 | valid, not valid, unchecked | 33 of 33 match |
| leg report | 31 | LR-1 to LR-10, 5.7.2 | valid, not valid, unchecked, not shown, fork | 31 of 31 match |
| disclosure | 30 | DS-1 to DS-9, 5.1.2, 5.6.1(b), 5.6.4, 5.7.2 | valid, not valid, unchecked, fork | 30 of 30 match |

94 cases, all match. A flipped expectation was tried once and the checker reported the mismatch. Run from the repository root: `node tools/dublaw/launch-set/<cmip>/check.mjs`. No bytes: encoding 3's open items 14, 15, 21; every identity a made-up test name.

## The suite

v38 names **no stand-in** for legs, calls, data or reports (TRACED), so no step "names the stand-in" these cMIPs fill; "leg" occurs once in v38, "passing-on" never (COUNTED). Walked in substance (`suite-walk.md`):

- **Component** "Legs, calls, data, the buyer's leg, the contest (§5.11)": passes for legs, calls, the buyer's leg; fails for data (no reading socket); cites a section that left.
- **1.3** passes on who signed (a confirmation the service signs in a contributor's name is not valid); does not fit draft 24's publication fields.
- **2.4d** passes (the doer's `owed` line); amounts DubPay's.
- **2.4g** does not fit: a route is Money's, no Terms hold the hop.
- **2.4l** passes on who signed (no claim, no filling, no leg).
- **2.6** passes for the legs; **fails** for a report after the ending (LR-F2).
- **3.9o** **fails**: dividing a payment that names the old agreement by the new one's 60/40 is "making one agreement go on as another" (5.5.1).
- **7.4** does not fit for the module's record; passes for payouts.
- **7.8** passes per agreement; the walk has no socket; two levels down unchecked.
- **Scenario 8.10** passes in part; fails twice (LR-F2, LR-F6).

## Friction and breaking (INFERRED, with rule and lean)

**Breaking**

- **LR-F2 (5.5.3).** A leg report made after the ending counts under nothing, so what is passed on, or a buyer confirmed, after the ending cannot be reported, though her filling stands (5.4.3). v38's model (the MOR lead's answer 24) says delivery acts "are still made under it". *Lean*: the report is the MICS's act, outside 5.5.3.
- **3.9o against 5.5.1.** *Lean*: v39 reads the stale payment under the old Terms' words.

**The core lacked something**

- **LR-F6 (5.9.1; DubPay S4).** Nothing ties a settlement to its payer: a confirmation on Bea's leg naming another buyer's settlement of the same Terms is valid. *Lean*: the confirmation's settlement must be the one the leg's filling rests on (K5's proof); Money keeps a settlement tied to one payment.
- **LR-F3 (5.13.1, K7).** Content is no knot; a kind whose content names acts must also name them in fields. *Lean*: one line in K7's row.
- **F1, F3, F4, F5.** No socket for the receiver beyond one level, the walk of a sequence, reading beyond the leg, or access. *Lean*: Money's payee pointer cMIP; a client's composition; the MICS's block; the K1 words.
- **Beyond §6's rows** (adds to question 13): K7 needs the legs part's, K5's and K4's answers; K3 for disclosure needs K5's.

**Two builders would differ**

- **LR-F1 (§2, encoding 3 §6).** A report as a K7 Statement (here) or nothing until the MICS's block.
- **LC-F1 (§4 case 1; encoding 3 open item 19).** Calls and receiver in Terms keys 10, 14, 15, 16, which §4 makes "not an Agreements act", or in K1's parameters (here, DubPay's S6).
- **DS-F1 (§4.2 `powers`).** A power of a K7 sort covers every parameter of that kind: one K7 cMIP for report and disclosure could not be powered apart. *Lean*: one form per K7 cMIP.
- **LC-F2 (§3.6).** "By default" belongs to an empty socket: the buyer's confirmation is "by this part's default".

**The header misleads or lacks**: no line for a leg, its doer, receiving side or call; none for a report's leg, side or lines; none for a disclosure's readers or rule; "No line" for the payer, the doer of the buyer's leg; M1 translates a key no rule reads.

## Stand-ins used

- `stand-ins/declaration-form.md`: waits for Development (§7, how a cMIP declares what it needs).
- `stand-ins/report-block.md`: waits for the MICS's report block.
- `stand-ins/data-path-gate.md`: waits for the MICS's report block with K8.
- `stand-ins/leg-report-money-lines.md`: waits for Money's Control socket (K6); amounts DubPay's.
- DubPay's (`reports/dubsar/dubpay/wave-4/A/stand-ins-money.md`): **S4** settlement as a receipt or claim (waits for: not named); **S5** payment naming the Terms (waits for "a payment names the Terms it read"); **S6** receiver named in the words and **S7** payee of an agreement party (wait for the receiver as a payee pointer's cMIP).

## Questions

**For the MOR lead, one batch** (none in `questions-mor-lead.md`; each with its lean, INFERRED):

1. **Where a leg report lives** (LR-F1, LR-F2; 5.5.3; v38's answer 24). *Lean*: the MICS's act, outside the ended agreement's 5.5.3; this K7 kind a stand-in until then.
2. **A settlement and its payer** (LR-F6). *Lean*: a confirmation names the settlement the leg's filling rests on; for Money's redraft, a settlement tied to one payment.
3. **Acts named in a K7 content** (LR-F3; 5.13.1). *Lean*: K7's row says they are named in a field too.
4. **Encoding 3's keys 10, 14, 15, 16** (LC-F1; §4 case 1). *Lean*: retired; K1's parameters meanwhile.
5. **A cMIP's own default** (LC-F2; §3.6). *Lean*: named "by this cMIP's default", never "by default".
6. **One form per K7 cMIP** (DS-F1; §4.2 `powers`). *Lean*: as written; the companion says why.
7. **For v39**: the component line cites §5.11; 3.9o reads a closed agreement through the one that closed it. *Lean*: rewrite both.

**For Nobody, allegedly, one question:** When an agreement has ended, does a report of what is still owed under it (a payout passed on late, a buyer's payment confirmed) still count? *Lean*: yes, as a report of MOR's shared language, made about the ended agreement and not within it.
