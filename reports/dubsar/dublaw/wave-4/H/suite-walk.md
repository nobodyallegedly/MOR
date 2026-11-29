# The suite walk: v38's steps and the companion's scenarios on legs, sequences and reports

*DubLaw, wave 4, session H, 29 November 2026. Author: Nobody, allegedly. Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core; v38 at c894ab4c (`claude/freeze-suite-v38-rewrite-n7xipv`); the companion at 6b058a9a. Each verdict is with this wave's three cMIPs in their sockets: the legs part (LC), the leg report (LR), disclosure (DS). INFERRED unless marked.*

## How the steps were found

v38 searched (from "## Scenarios" on, and its components) for "leg", "sequence", "report", "passing-on", with "passed on", "pays on", "onward", "confirm", "payout", "receiver" and "split service" added, since no step uses "leg" (COUNTED: "leg" occurs once in v38, in the component line below; "passing-on" never). The companion's section 8 searched for the same words: no scenario cites §5.11 (TRACED: the clean pass's note, "A scenario whose case was the pin's, or §5.11's, keeps its acts").

**v38 names no stand-in for legs, calls, data or reports** (TRACED, "Stand-ins"): the steps that pass money along run on DubPay's `stand-in: waterfall split`, `stand-in: payment by rail` and `stand-in: words of sale`, and on Money's draft 14 (receipts, claims, routes). So "every step that names the stand-in this cMIP fills" is the empty list for all three; the walk below is of the steps that run on legs in substance.

## The component line

- **"Legs, calls, data, the buyer's leg, the contest (§5.11)"** (Core components, Agreements). §5.11 left (the companion's items 160 to 168). **Passes** for legs (LC-3), calls (LC-8) and the buyer's leg (LC-7, LR-8); **fails** for data, which has a consent (DS) and no reading socket (findings F4); the contest is lines 7, 8 and 14, not this session's. *Lean*: v39 cites the three cMIPs and 5.14.1.

## The steps

| Step | What it runs on | With the cMIPs | Verdict |
|---|---|---|---|
| **1.3** (film sold; the split service pays each payout; "Each payout's receipt is signed by its receiver with its own key") | `stand-in: waterfall split`; Money's receipts | a `pass_on` leg per contributor, the split service the doer (LC-3); a contributor's confirmation signed by the service is "signed by another than the side" (LR-3, vector `lr-wrong-signer`) | **passes** on who signed; **does not fit** the publication's fields 1 to 9, draft 24's, nor Money's receipts, which are not leg reports |
| **2.4d** (a referral share below the rail's minimum, "the shortfall shows as the service's open obligation") | `stand-in: waterfall split` | the doer's `owed` line, to whom (LR-4), its amount DubPay's (LR-7) | **passes** on who signed; the amount unchecked, DubPay's seam |
| **2.4g** (a conversion service pays on; "the route is valid and the forward passed on") | Money rules 24 to 28 | no Terms hold the hop: a route is Money's, not a leg of an agreement | **does not fit**: no socket of Agreements reaches a route |
| **2.4l** (the buyer through a route; "a buyer who signed no claim has no standing") | `stand-in: words of sale`, `stand-in: waterfall split`; Money's claims | the buyer is the doer only through a filling (LC-3); with no claim, no proof, no filling, no leg; the split service's receipt as the confirmation (LR-8) | **passes** on who signed; the refund through two services is further legs, each its own Terms', Money's for the route |
| **2.6** (a payment naming ended publication A, "read under its words"; "the late payment is placed after the ending by the split service's own line") | the default ending; `stand-in: words of sale` | A's legs still read after the ending (LC-9, `lc-ended-terms`); a confirmation by the split service shown after the ending counts under nothing (LR-9) | **passes** for the legs; **fails** for a report after the ending (LR-F2): breaking, 5.5.3 |
| **3.9o** (a stale wallet's receipt "names the old ownership agreement while its history holds the new one … the owners' line is divided 60/40, by the new agreement") | `stand-in: waterfall split`, `stand-in: stake and transfer` | the legs of the agreement the receipt names are its own (LC-1); reading the closing agreement's 60/40 for a payment naming the old one is "making one agreement go on as another" (5.5.1) | **fails**, against draft 26 itself as much as the part; the first sale (50/50) **passes**. *Lean*: v39 reads the stale payment under the old Terms' words, and the owners settle the difference as a leg of the new agreement |
| **7.4** ("A play-count module reports listening, with its own signed use record") | `stand-in: play-count split` | a module's record, not a leg report; each payout's receipt as 1.3 | **does not fit** for the record (Development's, Money's); **passes** for the payouts as 1.3 |
| **7.8** (the pool layer: the pool pays each publication's part; "A holder that is a collective is paid at the collective's pointer, which leads to the split service its split agreement names, which receipts in its own name and splits again") | `stand-in: words of sale`, `stand-in: waterfall split`, `stand-in: stake and transfer` | each layer is one agreement's legs, asked one at a time (LC-8); the collective is reached one level (LC-4, DubPay S7); its own split is its own Terms' legs | **passes** per agreement; the walk as a whole has no socket (F3); a receiving side two levels down **unchecked** past one level (LC-4) until Money's payee pointer cMIP |

**The words in other senses** (no leg, COUNTED by the search): "sequence" in 1.5, 3.9g, 3.9m, 5.7c and 8.5, an identity's or a keeper's line, Identity's and Envelopes'; "reports" in 1.7a, a verifier reporting an answer; "report" in 5.7g, the online side's report to an air-gapped Module; the freeze procedure's "freeze report"; "confirm" in 3.8c, 5.1, 5.8 and 5.8b, Identity's succession and link confirmations. None runs on legs; no verdict.

## The companion's scenario

- **8.10** (Line 7: "a buyer's assent to an agreement since ended", with the price, P12). Ana's filling stands under T2 after T3 closes it (5.4.3): her leg is read (LC-9, `lc-filling-after-end`); her payment confirmed before the ending **passes** (LR-8); confirmed after it, counts under nothing (LR-9, `lr-confirm-after-ending`): **fails**, LR-F2. Bea's assent after the ending makes no filling (5.5.3; question 2 of the batch), so no leg (LC-3); yet a receiver's confirmation on Ana's leg naming Bea's settlement of T2 is answered **valid** (`lr-confirm-other-payer`): **fails**, LR-F6.

No other scenario of section 8 runs on legs, calls, data or reports (8.2, 8.17, 8.19 and 8.36 name a buyer, and no payment or report).

## The count

Steps walked on legs: 8 (1.3, 2.4d, 2.4g, 2.4l, 2.6, 3.9o, 7.4, 7.8); passing in whole or for their Agreements side: 5 (1.3, 2.4d, 2.4l, 7.4's payouts, 7.8 per agreement); failing in part: 2 (2.6, 3.9o); not fitting: 2.4g, and parts of 1.3 and 7.4. The component line: passes in part. Scenario 8.10: passes in part, fails twice (LR-F2, LR-F6).
