# Play-count split, draft 1

**Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.**

> **Agreements is not to be used bare.** (Agreements, draft 26, §0)
>
> His warning (28 November, as `docs/decisions.md` records it): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> **This text is a stand-in's filling, built on stand-ins.** It fills v38's `stand-in: play-count split`. What it reads of Money rests on Money's stand-ins, cited by name; the use record it divides by is Development's (modules), a stand-in of its own. It is no rule of any core text.

*DubPay's session W4-B, 29 November 2026. A proposal and a record of work, DubPay's, not a decision. Ground as in the waterfall split's text (this wave's folder `B/waterfall-split/`). Marks: TRACED, COUNTED (by the checker, rerunnable), INFERRED (DubPay's).*

**The wish** (Nobody, allegedly, 26 November): "We need to change the current wish to updating the core after the findings"

---

## In plain words

A music service collects a month of payments for a group of creators. A play-count module (a piece of software that counts listening) signs a record of who listened to whom. This text divides the month's money among the creators from that record, in one of two ways the group chooses in advance: **pro rata** (all the month's money in one pool, shared by each creator's part of all plays) or **user-centric** (each listener's own payment shared only among the creators that listener played). The service takes its cut first. Anyone holding the payments, the record and the split can recompute every line.

As with the waterfall split, **draft 26 has no socket for this**, and a month is a time: the cMIP needs the agreement's clock, and draft 26's rule that makes Terms supply what a cMIP needs does not reach a cMIP named where this one must stand (Friction, PF2).

---

## 1. The task it plugs into

**Today: none.** The same as the waterfall split (`B/waterfall-split/`, §1): K6 and K8 left; no task of K1 to K5, K7 and K9 asks this question. *TRACED.*

- The question it answers: **"How are one month's receipts divided among this group's creators, by this use record, and does the split the service signed match the plan?"** (DubPay's wording, from v38's line: "divides a month's receipts among its creators from a play-count module's use record, pro-rata or user-centric as its parameters say").
- **Working placement until the socket exists** (INFERRED): as the waterfall split's, the plan in the K1 parameters' `split` entry of the group's pipeline Terms; the monthly split a Statement of a K7 kind naming this cMIP, made by the service within those Terms.
- **The socket it would need:** Money's split socket, the same one the waterfall split needs (finding PF1); the use record's form, Development's.
- **One cMIP, one task.** Where a group's Terms also take partners off the top, that is the waterfall split's work, not this one's: a group names one or the other. This draft takes only the service's cut off the top (v38 step 7.1: "the service … as a partner for its cut").

## 2. Parameters

| Parameter | Type | Meaning |
|---|---|---|
| `service` | an identifier (of a signer), one of the parties | the service: payee of the month's receipts, signer of the split |
| `cut` | (`to`, `share`) | the service's cut, off the top of each receipt, `share` in millionths |
| `model` | one of the words `pro_rata`, `user_centric` | how the month is divided |
| `creators` | list of identifiers | the creators, in order: the order breaks ties (P4) |
| `module` | a fingerprint | the play-count module whose signed use record is read (`stand-ins/use-record.md`) |
| `hold_below`, `rail_fee` | as the waterfall split's | a line held owed below an amount; who bears a payout's rail fee |

The month is no parameter: it is the split's own (`content.month`), placed on the clock the Terms name (`clock`, draft 26 §4.2).

## 3. Accepts and produces

| | |
|---|---|
| **Accepts** | the group's pipeline Terms, their `clock`; one split Statement; every receipt it names in `relies_on` (`stand-in: settlement as a receipt or claim`), with each receipt's anchoring on the Terms' clock; the use record it names in `relies_on`; for user-centric, each receipt's payer (finding FD4); the payouts that name the split. |
| **Produces** | for the split: **valid** or **not valid**, *per clock*, naming "play-count split, draft 1" and the first rule it fails; for each line: its amount and its own result (as the waterfall split's W10, W11); for a receipt of the month: whether a split names it. |
| **Needs beyond §6's "Accepts"** | the anchorings of Money's receipts on the Terms' clock (draft 26 gives "the answers of the clock the Terms name", but a receipt names no clock: PF6); the use record (Development's); the payer. *INFERRED.* |

## 4. What it declares it needs

**A clock: the one the Terms name.** No keeper. Stated in plain words in `stand-ins/declaration-form.md` ("stand-in: declaration form, waits for Development"). Draft 26's 5.8.6 would make Terms that name it and state no clock **invalid**, but only for "a cMIP they name, in any socket"; named in K1's parameters, it is in none, so P2 makes such a split **not valid** instead, and the Terms stand (PF2). *TRACED* (5.8.6); the gap, *INFERRED*.

## 5. The rules a verifier applies under it

- **P1. The month, per clock.** A receipt counts for month m only where its own anchoring to the clock the Terms name places it in m (draft 26, 5.8.5). A split that names a receipt placed in another month is **not valid**, *per clock*, naming P1. Where the verifier holds no anchoring of a named receipt to that clock (none, or only one of a reader's own choosing), the split is **unchecked**, *per clock*, naming P1: a reader's anchoring "gives an answer only as that reader's" (5.8.5). Where a receipt it names is not held, **unchecked**, naming P1.
- **P2. No clock, no month.** Where the Terms state no `clock`, every split under this cMIP is **not valid**, naming P2.
- **P3. The cut.** For each receipt of value v, the cut is `floor(v × share / 1,000,000)`; the cut line is their sum. What the floors leave stays in the creators' pool.
- **P4. Pro rata.** The pool is the month's receipts less the cut. Each creator is paid `floor(pool × plays / all plays)`, the units left one each to the largest remainders, ties broken by the order of `creators`. A month with no plays at all is divided equally, by the same rule. *Worked* (vector p01): receipts 600 (listener 1) and 400 (listener 2), cut 100,000: cut 60 + 40 = 100, pool 900. Plays: listener 1, creator a 30 and b 10; listener 2, b 60. All plays 100: a 270, b 630. *Remainder* (p03): pool 100 among three creators with one play each: 33 each, one unit left, the remainders tie, creator a, first in order: 34, 33, 33.
- **P5. User-centric.** Each listener's own receipts, less their cut, are divided among the creators that listener played, by P4's integer rule, listeners taken in ascending order of their identifier. The receipts of a listener with no plays form one pool, divided pro rata by all the month's plays (P4). *Worked* (p02): listener 1's 540 by 30 and 10: a 405, b 135; listener 2's 360 all to b. a 405, b 495. With a third listener paying 100 and playing nothing (p04): 90 to the pool, by 30 and 70: a 27, b 63; a 432, b 558. *INFERRED*: v38 says neither where a silent listener's money goes nor the order (PF5).
- **P6. The use record.** The split MUST name in `relies_on` exactly one use record, signed by `module`, for its month (`stand-ins/use-record.md`); otherwise it is **not valid**, naming P6. Where the record it names is not held, **unchecked**, naming P6.
- **P7. Two records.** Where the verifier holds two records signed by `module` for one month that disagree, the split is **unchecked**, naming P7, as draft 26 treats two anchorings that contradict each other (5.8.5: "every answer that rests on it is **unchecked**"). *INFERRED* by analogy.
- **P8. Sum.** The split's lines MUST sum exactly to the month's receipts it names; otherwise **not valid**, naming P8.
- **P9. The match.** A split is **valid**, *per clock*, naming this cMIP, where its signer is `service`, P1, P2, P6, P7 and P8 hold, and every line it states is the line P3 and P4 or P5 compute. Otherwise **not valid**, naming the first rule it fails, in the order P2; a named act not held (P1 or P6); P6; P7; the anchorings (P1); the signer (P9); P8; then the cut (P3) and the creators' lines (P4 or P5).
- **P10. What no split names.** A receipt of the month (held, placed in it per clock, its `fulfils` naming the Terms, `stand-in: payment naming the Terms`) that no split of the Terms names is **not shown** divided, *as shown*: it stays owed whole by the service (v38 step 7.7: "the unmatched receipts and claims show as its open obligations").
- **P11. Each line its own result.** As the waterfall split's W10 and W11: paid (**valid**), paid wrong (**not valid**) or owed in the creator's name (**not shown**, *as shown*) until a later payout closes it.
- **P12. Beneath.** As the waterfall split's W14: an **invalid** split (5.7.1) and a **fork** of the service's line (5.7.2) are not asked of this cMIP; a split made after the Terms' ending counts for nothing under them (5.5.3).

**Answers it gives:** valid, not valid, unchecked, not shown (and shown, for P10), naming "play-count split, draft 1"; invalid and fork beneath. Qualifiers: *per clock* (P1, P9), *as shown* (P10, P11).

## 6. What it never does

| Guarantee (§6) | How this cMIP leaves it whole |
|---|---|
| who signed | a split counts only signed by `service`; a record only signed by `module`; a payout only receipted by its payee |
| what names what | receipts and the record are read by `relies_on`, a field, never from `content` (5.13.1) |
| a fork | not asked of either tip (P12) |
| the stated where | counts only acts at the where the Terms state (5.8.2) |
| an anchoring | a receipt's month is its own anchoring to the Terms' clock and nothing else; a reader's own anchoring answers nothing (P1) |
| the unknown party's protection | a listener who joins through a spot is paid nothing and owes nothing by this cMIP; a creator's line owed stays owed whatever ends (P11) |

## 7. The header lines a client shows

- **The group's Terms:** A1, A4 (the clock), A6, C4, D1, D3, D4 for the K1 socket's cMIP. **No D group for this cMIP**, and no line for `model`: a creator choosing pro rata or user-centric sees neither (PF2, and the waterfall split's WF8).
- **A split:** C1, C2, C3 (`under` this cMIP), C4, C5 (`terms`, `relies_on`: each receipt and the record, `relied on`), D1, D3, D4.
- **A payout:** M1, A6, C5.
- **Lacking:** the model; the month (a time, which no line of a Statement carries); the lines.

## 8. Stand-ins

*Money's, cited by name from `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` on branch `claude/dubpay-w4-stand-ins` (pull request 456):* `stand-in: price in Money's amount form` (waits for: not named); `stand-in: settlement as a receipt or claim` (waits for: not named); `stand-in: payment naming the Terms` (waits for: the ledger's "a payment names, by fingerprint, the Terms it pays under (Money)", and the purchase version goes); `stand-in: no Control, receipts only` (waits for: the Control socket); `stand-in: cMIP fee shown, owed only by the words` (waits for: not named).

*Others, in this folder's `stand-ins/`:* `stand-in: use record` (waits for Development's modules); `stand-in: declaration form` (waits for Development, draft 26 §7).

*Money stand-ins the file lacks (findings for DubPay):* **FD4**, the payer of a receipt (user-centric needs to know whose payment it is; the file has the receipt or the claim, not who paid); and, as the waterfall split's, **FD1** (one payout closing several owed lines; v38 step 7.4's batched payout proof).

## 9. Vectors

`vectors.json`, in this folder: 20 cases, every rule P1 to P12 and every answer word above at least once (COUNTED by the checker). No bytes: encoding 3's open items 14, 15 and 21, and every Money and Development act's bytes. Labels, not fingerprints; made-up test names. Checker: `tools/dubpay/wave-4/play-count-split/check.mjs`.

## 10. Suite steps

v38 names `stand-in: play-count split` in 3 steps (COUNTED by line search; the stand-ins file's N28 agrees).

| Step | Verdict | Why (INFERRED reading; vector where one runs it) |
|---|---|---|
| 7.1 | pass in part | pro rata and user-centric by the plan, monthly on the Terms' clock (p01, p02); "an ownership agreement carrying a split service … is invalid" does not fit: no cMIP makes Terms invalid (the waterfall split's WF4) |
| 7.4 | pass in part | the module's signed record, each month's receipts covered by one split (p01, p14); "one batched payout proof" covering several payouts is Money's and lacks a stand-in here (FD1) |
| 7.7 | pass in part | a receipt no split names stays owed whole (p13); "a payment naming its tags … after the closing is read under the old publication's words" does not fit: a split of it, made after the ending, counts for nothing (5.5.3; WF5) |

## 11. Friction and breaking

- **PF1. No socket** (§3.1, §6). As WF1. *Where it cannot be built as written.* *Lean:* one Money split socket for both splits.
- **PF2. The clock it needs is not enforced** (5.8.6: "Terms that do not supply what a cMIP they name, in any socket, declares it needs … are **invalid**"). In K1's parameters this cMIP is in no socket, so Terms naming it with no clock stand; only this cMIP's P2 catches it, and only if a verifier runs it. *Where the core lacked something.* *Lean:* the split socket (PF1) brings 5.8.6 with it.
- **PF3. Many payments, one `settlement`** (§4.3: `settlement`, "fingerprint of a settlement"). A month's split rests on many receipts; this draft names them in `relies_on`. *Two honest readers would build it differently:* one in `relies_on` (knots), one in `content` (no knots, 5.13.1), one as one split per receipt (`settlement`, as the waterfall). *Lean:* `relies_on`, as here.
- **PF4. The use record is another layer's** (Development's modules; v38 step 7.4, "its own signed use record"). Its form, its signer and how a module is named are not written. Stand-in.
- **PF5. A listener with no plays; a month with none.** No text says. *Two readers differ. Lean:* P4 and P5 as written.
- **PF6. A receipt's month** (5.8.5: "An act that names a clock is anchored to it"). A Money receipt names no Agreements clock; draft 26 gives a cMIP "the answers of the clock the Terms name" but not how a Money act is placed on it. *Where the core lacked something. Lean:* Money's redraft or the clock's layer says how a payment is anchored to the clock of the Terms it names.
- **PF7. After the closing** (5.5.3). As WF5: a late payment's split under ended Terms counts for nothing.
