# Waterfall split, draft 1

**Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.**

> **Agreements is not to be used bare.** (Agreements, draft 26, §0)
>
> His warning (28 November, as `docs/decisions.md` records it): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> **This text is a stand-in's filling, built on stand-ins.** It fills v38's `stand-in: waterfall split`. Everything in it that rests on Money or Development rests on a stand-in, cited by name, and moves when Money's redraft and Development's land. It is no rule of any core text.

*DubPay's session W4-B, 29 November 2026. A proposal and a record of work, DubPay's, not a decision. Draft 26 is read at commit 6b058a9 of `claude/draft-26-outline-vbtvu7` (pull request 292); its plain sha256 checked here, `58ad8a2f…`, is the one the report gives for P14. Marks: TRACED (to a rule, a line, a step or an act), COUNTED (by the checker, rerunnable), INFERRED (DubPay's).*

**The wish** (Nobody, allegedly, 26 November): "We need to change the current wish to updating the core after the findings"

---

## In plain words

When a buyer pays a split service for a work, the service must pass the money on: first to those paid "off the top" (a distributor, a publisher, the service's own fee), then to those whose share depends on proof (whoever brought the buyer), then what is left to the owners, each by their part of the stake. This text says how that division is computed to the last unit, how anyone can check a split the service signs, and what happens to a share that is not paid: it stays owed, in its owner's name, until a later act pays it.

It also says plainly that **draft 26 has no socket for this question.** The text is written for the socket Money would need to give it; until then it stands in the words' parameters, where no verifier is obliged to read it and no header line shows it (Friction).

---

## 1. The task it plugs into

**Today: none.** Draft 26's tasks are K1 to K5, K7 and K9 (§6: "The numbers K6 and K8 are no longer this text's"). None asks this cMIP's one question. *TRACED.*

- The question it answers: **"How is what this split service received divided, line by line, and does a split the service signed match the plan?"** (DubPay's wording, from v38's line: "divides what a split service receives … it answers each payout, and whether a split matches the plan").
- v38 names its socket "field 9's task 8": a publication's split plan, a draft 24 act draft 26 does not have. The split plan's task and K6 left Agreements (the report, "What left the core, and where": Money takes "K6 (189)"). *TRACED.*
- **Nearest sockets, and why neither is it.** K7 ("What does a Statement of this kind state, and which cMIPs read it?") gives the meaning of a split Statement's `content`, but its trust is "none: definition only": it computes nothing. K1 ("What do these words say?") gives "any parts for machines that other cMIPs and these grammar rules read", but its trust is "none: format only", and only the K1 cMIP reads its parameters. *TRACED* (§6's rows); "neither is it", *INFERRED*.
- **What this draft does until the socket exists** (INFERRED, a working placement, not a socket): the **plan** (this cMIP's fingerprint and parameters) stands in the parameters of the pipeline Terms' `body` socket (K1), under an entry `split`, as `stand-in: payment cMIP named in the words` places the payment cMIP; each **split** the service signs is a Statement within those Terms whose `kind` is a socket naming this cMIP (K7). So the main socket it touches is **K7**, for the split act alone; the division and the match have none.
- **The socket it would need:** Money's split socket on the pipeline's Terms, one cMIP, one plan, its parameters signed by the Terms' parties (finding WF1). Not ready.

## 2. Parameters

Each socket's parameters are read only by that cMIP (§4: "Every socket holds a cMIP by fingerprint, with its parameters, which only that cMIP reads"). The plan's, in the K1 parameters' `split` entry:

| Parameter | Type | Meaning |
|---|---|---|
| `service` | an identifier (of a signer), one of the parties | the split service: the payee of the payment into the pipeline and the only signer of a split |
| `top` | list of (`line`, `to`, `share`) | off-the-top lines, in order: `line` a label, `to` an identifier (a signer, or an agreement by its root), `share` in millionths of what was received |
| `fee` | (`to`, `max`) | the service's fee line: `to` the identifier paid, `max` in millionths; the split states what it takes, at most `max` |
| `roles` | list of (`line`, `share`, `evidence`) | role shares, in order: `share` in millionths; `evidence` the form of proof the plan accepts (§5, W4) |
| `owners` | (`of`) | the owners' line: `of` the root of the agreement whose stake divides it |
| `hold_below` | an amount, in Money's form (`stand-in: price in Money's amount form`) | a line smaller than this is held owed, not paid, until a later payout closes it |
| `rail_fee` | one of the words `receiver`, `service` | who bears a payout's rail fee |

Every amount is in the unit of the payment into the pipeline; nothing converts (`stand-in: price in Money's amount form`). The stake (who holds what part of `owners.of`) is no parameter: it is read as given (§4).

## 3. Accepts and produces

| | |
|---|---|
| **Accepts** | the pipeline Terms (the plan in their K1 parameters); one split Statement; the payment into the pipeline it names in `settlement` (`stand-in: settlement as a receipt or claim`); the stake of `owners.of` as given at that split (`stand-in: stake as given`, this folder); for each role share, the evidence acts; the payouts that name the split. |
| **Produces** | for the split: **valid** or **not valid**, naming "waterfall split, draft 1", with the first rule it fails; for each line: its computed amount, and **valid** (paid), **not shown** (owed, *as shown*), **not valid** (paid wrong) or **unchecked**, each its own result. |
| **Needs beyond §6's "Accepts"** | the stake's answer, which is another cMIP's (DubLaw's, wave two); the role evidence; Money's receipts and payouts (stand-ins). None of these is given to a cMIP by draft 26: §6 gives every cMIP "its own parameters, the acts held, and the answers of the clock". *INFERRED.* |

## 4. What it declares it needs

**No clock and no keeper.** It needs the stake's answer, which no declaration of draft 26 can name (5.8.6 lists "a clock, a keeper"). Stated in plain words in `stand-ins/declaration-form.md` ("stand-in: declaration form, waits for Development"). Because the plan sits in K1's parameters, not in a socket, 5.8.6 ("a cMIP they name, in any socket") does not reach this cMIP at all (finding WF2). *TRACED* (5.8.6); the gap, *INFERRED*.

## 5. The rules a verifier applies under it

*R is the value of the payment into the pipeline that the split's `settlement` names, in its unit. Every division is of whole units of the unit's smallest part. Where the draft follows a lean of DubPay's catalogue v2 (problem M1), it says so; a lean is not a rule.*

- **W1. Order.** A verifier MUST compute the lines in this order: each `top` line, in the plan's order; the `fee` line; each role share, in the plan's order; the owners' line, last.
- **W2. The integer rule, off the top and for roles.** Each `top` line and each filled role line MUST be `floor(R × share / 1,000,000)`. The fee line is what the split states, and MUST NOT exceed `floor(R × max / 1,000,000)`. What these floors leave falls to the owners' line. *Worked:* R = 1,001, a publisher at 150,000: `floor(150.15)` = 150; the 0.15 goes to the owners' line.
- **W3. An unfilled role share.** A role share no evidence fills (W4) MUST fall to the owners' line. *INFERRED*: v38 says a share may be "unfilled" (step 2.4f) and not where it goes; the catalogue's agreed point, "the service keeps no remainder" (M1, "They agree on"), rules out keeping it.
- **W4. Evidence: the buyer's knot.** In this draft the plan accepts one form of evidence, `knot`: a role line is filled, for X, where the verifier holds an assent whose `settlement` names the payment into the pipeline and whose `relies_on` names an act held whose signer is X (`stand-in: referral by the buyer's knot`). Where an act that assent names is not held, the role line, and the owners' line after it, are **unchecked**. Other forms (a rail Module, a relay's delivery record) wait for Development (`stand-ins/role-evidence.md`).
- **W5. The owners' line.** O = R − the `top` lines − the fee − the filled role lines. Each holder of the stake as given MUST be paid `floor(O × part / total parts)`; the units left, k of them, go one each to the k holders with the largest remainders `(O × part) mod total`, ties broken by the order in which the stake's answer lists the holders. *Worked* (v38 step 7.8b): R = 1,000, publisher 150,000; O = 850; Ana 600,000 and Ben 400,000 of the stake: 510 and 340, nothing left. With R = 1,001: O = 851; floors 510 and 340; one unit left; remainders Ana 0.6, Ben 0.4: Ana 511. Sum 150 + 511 + 340 = 1,001. *This rule follows the remainder of Hop's split as catalogue v2 describes it ("one sat each to the largest fractions dropped"), the base of M1's lean ("merge two"); the lean is not a rule.*
- **W6. Sum.** The split's stated lines and fee MUST sum to R exactly; otherwise the split is **not valid**, naming W6.
- **W7. The match.** A split is **valid**, naming this cMIP, where: its signer is `service`; W8 and W9 hold; W6 holds; the fee is within `max`; and every line it states names the plan's line, its payee, and the amount W1 to W5 compute. Otherwise it is **not valid**, naming the first rule it fails, in the order W7 (signer), W8, W9, W6, W2 (fee), then the lines in W1's order. Where something it needs is lacking, it is **unchecked** (W13).
- **W8. One numbering.** Each split MUST carry a `number` in its `content`. A number that two splits of the same Terms carry, or a split that carries none, makes **each** split carrying it (or lacking one) **not valid**, naming W8. A gap is no fault: a holder may hold 1, 2 and 4 (v38 step 1.7a).
- **W9. One split per payment in.** Two splits whose `settlement` names the same payment are each **not valid**, naming W9 (one payment, one count, as `stand-in: price matched with payment` rests on).
- **W10. Each line its own result.** A line is **valid** (paid) where the verifier holds a payout (`stand-in: waterfall split`'s payouts, a simple Money payment with its own receipt, as v38 and the stand-ins file have it) whose receipt is signed by the line's payee, whose `fulfils` names the split, in the line's unit, and whose value plus the rail fee its receiver bears (`rail_fee`) is the line's amount. A payout naming the split to anyone not on one of its lines, or for another amount, is **not valid**, naming W10. A receipt for a payout signed by anyone but its payee is no payout here (`stand-in: settlement as a receipt or claim`: a receipt is "signed by its receiver").
- **W11. Owed until closed.** A line with no payout held (W10), or one below `hold_below`, is **not shown** paid, with the reason "owed by the service, in the payee's name", *as shown*, naming the keepers it rests on (draft 26, 5.5.3, **Answers of absence**). It stays owed in that name, never spread to another line and never kept, until a later payout per W10 closes it. *Follows the catalogue's agreed point "a share that cannot be paid stays owed in its owner's name" (M1); TRACED there.*
- **W12. Never the price.** A verifier MUST NOT compare a payout, or a line, with the Terms' `amount`. Whether the payment into the pipeline matches the price is `stand-in: price matched with payment`'s answer; the split shows it beside its own and does not change for it.
- **W13. Unchecked.** Where the verifier does not hold the payment the split's `settlement` names, or holds no stake answer, the split and every line are **unchecked**, with the reason. Where only role evidence is lacking (W4), the `top` and fee lines are still answered; the role lines and the owners' line are **unchecked**.
- **W14. Beneath.** This cMIP is asked of a split only where draft 26 lets it count. An **invalid** split (draft 26, 5.7.1: its `previous` names another signer's act) counts for nothing, and this cMIP gives no answer. Two splits by the service naming the same `previous` are a **fork** (5.7.2): neither is asked of this cMIP until a resolve. A split shown after the Terms' ending counts for nothing under them (5.5.3): every line of that payment stays owed (W11), and the split is **not shown** as a split of these Terms, naming 5.5.3 (finding WF5). A payout signed by a payee who signed none of the branch of a tip set aside, resting on a split in it, stands, **disputed** (5.12.6).

**Answers it gives:** valid, not valid, unchecked, not shown, each naming "waterfall split, draft 1" or the rule beneath; and the grammar's invalid and fork, beneath, where it is not asked. Qualifiers: *as shown* (W11), *disputed* (W14). Never *per clock*: it reads no clock.

## 6. What it never does

| Guarantee (§6) | How this cMIP leaves it whole |
|---|---|
| who signed | a split counts only signed by `service` (W7); a payout only receipted by its payee (W10); it never reads a split as signed in anyone else's name |
| what names what | it reads the payment in by `settlement`, the payouts by their `fulfils`, the evidence by `relies_on`: knots in fields, never content (5.13.1) |
| a fork | it is not asked of either tip (W14) and never chooses |
| the stated where | it counts only acts at the where the Terms state (5.8.2); every *as shown* names its keepers |
| an anchoring | it reads none and gives no answer in time |
| the unknown party's protection | it reads the stake as given; it never reads an ending as reaching a filling holder's line, and a line owed stays owed (W11) whatever ends |

## 7. The header lines a client shows

By header draft 1's line ids (`docs/header/header-section-draft-1.md`, pull request 433):

- **The pipeline Terms:** A1 (parties), C4 (text, directly by `body`), D1, D3, D4 for the K1 socket's cMIP, A3, A6 (the price), A7. **This cMIP gets no D group on the Terms**: it is named inside K1's parameters, and D groups are given only for the fields the header lists ("the socket of `body` (task K1), `completion` (K2), …"). *TRACED*; the gap, finding WF8.
- **A split:** C1, C2 (the service), C3 (`Agreements, Statement`, then `under` and this cMIP), C4 (through `terms`), C5 (`terms`, `settlement`, `relies_on`), D1, D3, D4 for the K7 kind (this cMIP).
- **A payout:** Money's lines, M1 (receiver) and A6 (amount), C5 (its `fulfils`, the split).
- **Lines a person needs that the header lacks:** the plan's lines (who is off the top, at what share, what the owners' line divides by) on the Terms they sign; a split's lines (received, each line, owed). "What the words mean" takes no line, and `content` has none. Finding WF8.

## 8. Stand-ins

*Money's, cited only by name from `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` on branch `claude/dubpay-w4-stand-ins` (pull request 456), with each one's "waits for" as that file gives it:*

- `stand-in: price in Money's amount form`: waits for: not named.
- `stand-in: payment cMIP named in the words`: waits for: not named (its placement, copied for the plan).
- `stand-in: price matched with payment`: waits for: not named.
- `stand-in: settlement as a receipt or claim`: waits for: not named.
- `stand-in: payment naming the Terms`: waits for: the ledger's "a payment names, by fingerprint, the Terms it pays under (Money)", and the purchase version goes.
- `stand-in: payee of an agreement party`: waits for: the receiver as a payee pointer's cMIP (an owner that is an agreement, v38 step 7.8a).
- `stand-in: flow or vault by Money's rule 3`: waits for: the two pots and their keys stay, what goes where becomes grammar for a cMIP.
- `stand-in: no Control, receipts only`: waits for: the Control socket.
- `stand-in: referral by the buyer's knot`: waits for: the referral field goes.
- `stand-in: cMIP fee shown, owed only by the words`: waits for: not named.
- `stand-in: waterfall split` (S15, v38's, which this text fills): waits for: not named.

*Others, in this folder's `stand-ins/`:* `stand-in: declaration form` (waits for Development, §7 of draft 26); `stand-in: stake as given` (waits for DubLaw's `stand-in: stake and transfer`, wave two); `stand-in: role evidence` (waits for Development's modules and the relay transport cMIP).

*Money stand-ins the file lacks (findings for DubPay, not invented here):* **FD1**, a payout that closes several owed lines in one payment (v38 step 2.4d, "pays it once enough has accumulated"); **FD2**, a holder's release closing an owed line (Money's creditor's release); **FD3**, a payout in another unit than its line's (a route on the payout side); **FD5**, a backup service and what counts as a failed attempt (v38's fields 11 and 12, steps 3.9u, 7.8a, 7.8b).

## 9. Vectors

`vectors.json`, in this folder: 26 cases, every rule W1 to W14 and every answer word above at least once (COUNTED by the checker, which prints the coverage). No bytes: encoding 3's keys for the keepers' cMIP, the closing pointer and the price are open (its open items 15, 14 and 21), and so are the bytes of every Money act. Act ids are labels, not fingerprints; identities are made-up test names.

The checker: `tools/dubpay/wave-4/waterfall-split/check.mjs` (`node check.mjs`). It checks that this text and its vectors agree; it is not a verifier of the core.

## 10. Suite steps

v38 names `stand-in: waterfall split` in 37 steps (COUNTED by DubPay's line search of v38, pull request 373; the stand-ins file's N28 gives the same count). Each is run here as read onto draft 26: a publication becomes the pipeline's Terms; "field 9's task 8" becomes the plan in K1's parameters (§1). Verdicts: **pass** (the step's split answer is this cMIP's, as written), **pass in part** (one part does not fit, named), **does not fit** (the step cannot run on this draft), **open** (waits for wave two), **fail** (this cMIP answers otherwise). The verdict list, with its reasons, is in `vectors.json` under `suite_steps`; the checker counts it.

| Step | Verdict | Why (INFERRED reading; vector where one runs it) |
|---|---|---|
| 1.3 | pass in part | division and owed payout pass (w01, w12); the receipt's field 9 naming the stake's agreement does not fit: the plan names it (`owners.of`), and `stand-in: payment naming the Terms` never writes field 9 |
| 1.4 | open | the split pays by the stake as given; "from the next payment" is wave two's (§12) |
| 1.7a | pass | one numbering, a repeated number not valid on each (w08) |
| 1.9d | pass | partners off the top, the owners' line by the stake, a holder who is no party paid as given (w02) |
| 1.9f | pass | a partner's 100,000 off the top, the rest hers |
| 1.9g | does not fit | the split is "by" an agreement the receipt names in field 9; no such field under the stand-ins |
| 2.1 | pass | a partner "publisher" off the top, then the owners' line |
| 2.2 | pass | two pipeline Terms, each its own plan, both `owners.of` the same agreement |
| 2.3 | does not fit | a fee "split among its module stack", "shown with its computed payouts before signing": no header line shows a plan (WF8) |
| 2.4 | pass in part | the referral as a role share by the buyer's knot (w04); "a referral signed in the buyer's claim" does not fit (`stand-in: referral by the buyer's knot`) |
| 2.4d | pass in part | a share below the minimum held owed (w11), payouts net of the receiver's rail fee (w10b); paying it "once enough has accumulated" lacks a stand-in (FD1) |
| 2.4e | does not fit | a rail Module's role share by the receipt as evidence: waits for `stand-in: role evidence` |
| 2.4f | pass in part | an unfilled share falls to the owners' line (w03); a named service is a top line; the relay's delivery record waits for `stand-in: role evidence` |
| 2.4k | pass in part | a tip through the pipeline divided as a sale; the bypassing tag's "what every other share would have been" is no split the service signed |
| 2.4l | pass in part | the split divides what the service received from the route's last hop; the referral in the first hop's claim does not fit (as 2.4) |
| 2.5b | pass | a module's fee is a top line; a split omitting it is not valid, the missing line named (w07c) |
| 3.6 | open | payouts the buyer's "from the next payment": wave two's |
| 3.7q | pass | the fee off the top before the owners' line, falling on every share alike; a line owed until its holder can receive (w11) |
| 3.7t | pass in part | 400,000/300,000/300,000 of 1,000 (w05); 200 and 430 not valid (w07b); a split not summing is **not valid**, not "invalid" as the step says (WF4) |
| 3.7x | pass | the plan in force divides; who signs to pay Cy less is the stake's |
| 3.7ai | pass in part | the reserve a top line; "with no vault declared, the split agreement is invalid": no cMIP can make Terms invalid (WF4) |
| 3.9b | pass | an abandoned collective's works still divided by the plan |
| 3.9h | pass | the lender paid by the stake as given |
| 3.9o | open | which stake at each receipt: the stake's answer and the receipt's field 9 (does not fit); wave two |
| 3.9t | pass in part | 50/50 on the owners' line; "ownership terms naming a split cMIP are invalid" does not fit (WF4) |
| 3.9u | pass in part | a payout to a service the plan does not name is not valid (w10c); the backup and its failed attempt lack a stand-in (FD5) |
| 3.9v | pass | the label's 40 received and divided by its stake, read as given |
| 3.9z | pass | the 33/67 division by the stake as given; which receipt the rail matches is `stand-in: payment by rail`'s |
| 3.9ad | open | what each transfer confers and from which split: wave two's |
| 3.9ag | pass | the successor's plan divides once in force; the consent is not this cMIP's |
| 3.9am | pass | the band's split agreement is a pipeline's Terms |
| 3b.7aj | pass | the studio's 5% off the top; every holder paid alike less |
| 7.7d | pass | the label's part to the owners' line under the new Terms |
| 7.8 | pass | the publisher off the top, the owners' line by the stake; a payout of the owners' line to no holder not valid (w10c); a holder that is an agreement paid through it (`stand-in: payee of an agreement party`) |
| 7.8a | pass in part | a lone owner her own service; the backups lack a stand-in (FD5) |
| 7.8b | pass in part | 150, 510 and 340 of 1,000, exactly (w01); the backup T does not fit (FD5) |
| 9.1 | open | 400,000 of every million to Cy once the stake says so; "from the first split citing the transfer" is wave two's |

## 11. Friction and breaking

*Each with the rule, DubPay's lean, and the mark INFERRED unless said.*

- **WF1. No socket** (§3.1 **Task**, §6). *Where it cannot be built as written.* The split's question has no task; K6 and K8 left. *Lean:* Money's redraft gives the pipeline's Terms a split socket, one cMIP with its plan; until then, the plan in K1's parameters, accepted by every Dub of the wave.
- **WF2. A cMIP inside parameters is not a task** (§3.1: "Every field of an act that names a cMIP is a task, and nothing else is"; 5.8.6, "in any socket"). The plan's cMIP is named inside K1's parameters: by §3.1 it is no task, so 5.8.6 does not reach what it declares, and no verifier is obliged to run it. *Where the core lacked something.* *Lean:* as WF1.
- **WF3. K7 or K1, or Money.** *Two honest readers would build it differently:* one writes the split as a Statement of a K7 kind (this draft); another as a part of K1's reading, with no act; a third as a Money act. *Lean:* the split an act (it must be signed and named by payouts), a Statement of a K7 kind.
- **WF4. "Invalid" from a cMIP** (§3.6, **Invalid**: "The cases are those the grammar rules of §5 name invalid"). v38 says "invalid" of a split that does not sum (3.7t), of Terms with no vault (3.7ai) and of ownership Terms naming a split cMIP (3.9t); a cMIP can answer only not valid. *Two readers differ. Lean:* not valid, and v38's three steps reworded.
- **WF5. Money that arrives after the end** (5.5.3: "nothing made within it after its ending counts under it"). A split of a payment that arrives after the pipeline's Terms ended counts for nothing, yet v38's model says the acts that deliver standing obligations "are still made under it" (the MOR lead's answer 24, to check). Only a filling's assent has an exception (5.4.3). *Where it cannot be built as written.* *Lean:* the core says whether a Statement that delivers what a payment made before the ending owes still counts; this is the one question for Nobody, allegedly (report).
- **WF6. One numbering is not the core's.** W8's number is in `content`, which no verifier reads as a knot (5.13.1); a fork of the service's line is the core's (5.7.2), but two splits with one number in an ordered line are only this cMIP's fault. Consistent; noted.
- **WF7. A payout's route, and the header's match.** With `fulfils` naming the split, a payout reaches the text (receipt → split → Terms → `body`): the route the stand-ins file's F7 lacked. But the header's matching compares the act's A6 "with the block of the act through which it reaches the text", "so the Terms' `amount` is compared with what is paid": a payout of 340 is shown "not matching" a price of 1,000. *Where the header misleads.* *Lean:* the matching compares A6 only for the payment into the pipeline.
- **WF8. The header shows neither the plan nor a split's lines** (header draft 1, "Development's lines": D groups only for the listed fields; "No line": "what the words mean"). *Where the header misleads:* "A cMIP that claims to be only about envelopes cannot slide in money code without it showing in the header" fails for a plan in K1's parameters. *Lean:* a socket of its own (WF1) brings a D group; a line for a split's lines is the header's to weigh.
- **WF9. Which stake.** v38's receipts name "in field 9 the ownership agreement whose stake it pays"; the stand-ins never write field 9. Here the plan names it (`owners.of`). *Two readers differ. Lean:* the plan names it; a new stake is new Terms.
- **WF10. An unfilled role share.** No text says where it goes. *Two readers differ* (to the owners' line, here; kept as owed; to the top lines). *Lean:* the owners' line (W3).

## 12. Open, for wave two

- From which payment a moved share pays its new holder (v38's `stand-in: stake and transfer`, "from which payment its payouts are the new holder's"): DubLaw's, by seam act. Listed, nothing more.
