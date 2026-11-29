# Refund after a contest, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

*DubPay, wave 4, session C, 29 November 2026. Author: Nobody, allegedly. A proposal: nothing in it is chosen. Read at draft 26 commit `6b058a9a` (pull request 292), header draft 1 on `claude/header-section-mics-draft-kvusge` (pull request 433), the freeze test suite v38 on `claude/freeze-suite-v38-rewrite-n7xipv` (pull request 373), Money's stand-ins at `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` on `claude/dubpay-w4-stand-ins` (pull request 456). Marks: TRACED (to a rule, a line, a step or an act), COUNTED (by the checker, rerunnable), INFERRED (DubPay's).*

> **Warning. Agreements is not to be used bare.** (draft 26, §0)
>
> His words (28 November, 14:06, `docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> This cMIP is a draft, built on a draft, and every Money answer it gives rests on stand-ins. Do not hold, release or refund anything of value under it.

**In plain words.** A buyer who paid and got nothing contests; a baker contests a copy. Draft 26 shows the contest and decides nothing on it (5.14.1). This cMIP says what a contest then asks of Money, and nothing else: whether anything is owed back, how much, to whom, by whom, through which route, and what shows that it was paid. It never decides the contest: it reads the answer of the contest's own cMIP, which is DubLaw's. And the one who decides is never the one who holds the money, unless the Terms say so before anyone signs.

## 1. The task it plugs into

- **Main task: K7, Kind** (draft 26, §6). **Socket**: Statement, `kind`, where it is a fingerprint: this cMIP's. **Its one question** (§6, quoted): "What does a Statement of this kind state, and which cMIPs read it?" A Statement of this kind is a **release**: its signer, the holder, states what becomes of a payment it holds after a contest, naming the contest in `relies_on` and the payment's settlement in `settlement`. TRACED.
- **Second socket, the same cMIP: K3, Power** (§6), an entry of `powers` whose sort is this cMIP's fingerprint (§4.2: "A power whose sort is a K7 kind is for every Statement whose kind names that cMIP"). Its question (§6, quoted): "Does this act, of the kind this power's sort names, count in the parties' names: was it made by those who may?" It is asked apart (§3.1, **cMIP**). The K7 socket is the main one: it is what the release says; the K3 socket carries the Terms' own settings (section 2), since a Statement's `kind` parameters are set by the release's signer, not by the parties (friction F4). TRACED (the rows); the split, INFERRED.
- **Money's pipeline** (holding, paying out, refunding) is not a task of §6 and not ready: every answer about money rests on stand-ins (section 10). Where no task fits (who holds, what is owed back), it is a finding (F3), not worked around.

## 2. Parameters

On the K3 power's socket in the Terms, `[this cMIP's fingerprint, params]`, which only this cMIP reads (§4). Each a proposal, INFERRED; types in draft 26's kinds (§4.1).

| Parameter | Type | Meaning |
|---|---|---|
| `reads` | one of the words `buyer`, `baker` | which contest this power answers: the buyer's (paid, not delivered) or the baker's (a copy) |
| `decided_by` | a fingerprint | the contest's cMIP (DubLaw's) whose answer this cMIP reads |
| `holder` | a position among the parties, a party named as a signer | who holds the money: the receiver the payment goes to (`stand-in: receiver named in the words`); where it is the same party as `release_to`, there is no holder apart from the payee |
| `release_to` | a position among the parties, a party named as a signer | to whom held money goes when a contest is rejected |
| `judge` | an identifier of a signer; optional | the signer the contest's cMIP names as deciding, where it names one |
| `holder_decides` | the word `stated`; optional | the Terms say, before anyone signs, that the holder also decides |
| `decide_by` | a point on the clock the Terms name; with `on_silence` | past it, with no decision, the outcome is `on_silence`, per clock |
| `on_silence` | one of the words `refund`, `release`; with `decide_by` | the outcome when the decider is silent |
| `release_by` | a point on the clock the Terms name; optional | past it, a refund owed and not shown paid is shown overdue, per clock, its holder named |

No parameter names the price: it is the Terms' `amount` (5.9.2), and what was paid is the payment's own amount, as `stand-in: price matched with payment` answers.

## 3. Accepts and produces

**Accepts.** K7's row (TRACED): "the `kind` fingerprint, the Statement's `content`". K3's row: "the Terms that give the power; the act asked about (a Statement of that kind)". With, as every cMIP, its parameters, the acts held and the clock's answers (§6's opening). **Needs more, named** (INFERRED; each a friction): (1) the answer of the contest's cMIP (`stand-ins/contest-answer.md`), and who signed it; (2) whether the contest's signer has standing: the spot's K5 answer (5.14.1); (3) Money's answers on the settlement: held, valid, what it moved (Money stand-ins, section 10); (4) for the baker's contest, who holds the baker's rights at the act the contest relies on (`stand-ins/baker-holder.md`); (5) whether the agreement is ended, and the release's place against the ending (5.6.4).

**Produces.** K7: the meaning of a release's `content`: `outcome` (`refund` or `release`), `amount` (Money's form, `stand-in: price in Money's amount form`) and `to` (the payer, or `release_to`). K3: valid or not valid for a release (section 7). And one reading for people and other cMIPs, used by no grammar rule (F3): **what is owed back**, and **whether it is shown paid**.

## 4. The two contests, answered

**The buyer's contest** (the companion's "For the Dubsar Suite (P12)": "paid, not delivered, its `settlement` naming the settlement the payment names").

- *What is owed back*: what the payment moved, whole, or the decision's amount where it gives one, never more (RC-9).
- *To whom*: the payer the payment names (`stand-in: payment naming the Terms`), at the refund rail the payer's claim names, else the payer's payee pointer (`stand-in: refund route shown`), counted at a refund rail only up to the payer's vault limit (`stand-in: flow or vault by Money's rule 3`).
- *What stays the payer's word*: "not delivered", the contest's `content`, which this cMIP never reads (5.14.1: "its signer's word"); and the payment itself where only the payer's claim shows it (`stand-in: settlement as a receipt or claim`).
- *Who holds*: the `holder`, the receiver the payment went to. *Who decides the release*: the contest's cMIP, `decided_by`, and the judge it names; the holder only signs the release that follows it. *From what evidence*: the contest; its signer's filling and the settlement its proof names; the decision; the release; Money's refund naming the settlement.
- *The way out if the holder stops*: none in the bytes. The refund owed stays shown, owed by the holder, past `release_by` shown overdue, per clock (RC-11); an ending does not discharge it (RC-13). The core cannot make a stopped holder pay: a stated cost, as his words leave it ("An offer whose author is gone", `docs/decisions.md`, quoted whole: "That’s something payment services can build on. We escrow the payment and you get the peace of mind in exchange of a fee. That’s how the deep web black market works"), leaving it to the holder's own service. With no holder apart from the payee, the refund is the payee's own word.

**The baker's contest** (the same: "a holder of the baker's rights contesting Terms for another envelope of the same work").

- *Standing first*: under 5.14.1 the baker counts only as a known party of the contested Terms, or as the holder of a filling of one of their spots. Otherwise the contest is shown as its signer's act, and asks nothing of Money (RC-6; friction F1, breaking).
- *What is owed back*, where the contested Terms carry this cMIP's power with `reads: baker` and the decision upholds it: each payment the holder holds under those Terms, back to its own payer, as for the buyer. *To the baker*: nothing, by this cMIP (RC-12): a refund goes to the payer, and no stand-in pays money held under another's Terms to the baker (finding P4). *What stays the baker's word*: that the work is theirs; "That its signer is the one who made the work is not shown by any act" (5.11.9 as before the clean pass). *Who holds, who decides, the way out*: as for the buyer.

## 5. It never decides the contest

This cMIP reads a contest a DubLaw cMIP answers; it never decides one, and reads no `content` (RC-12). The judge is not the vault: where the one who decides is the holder, the Terms say so in `holder_decides`, or no release under the power counts (RC-2), and a client says so before anyone signs (RC-13's SHOULD).

## 6. What it declares it needs

In plain words; **the form is Development's and not written** (§7): `stand-ins/declaration-form.md`, labelled "stand-in: declaration form, waits for Development". **A clock**, where `decide_by` or `release_by` is set: Terms that set one and state no `clock` are **invalid** (5.8.6). **No keeper.** **Beyond §6's rows**: the five inputs of section 3.

## 7. The rules a verifier applies under it

Beneath (the grammar's, first, not this cMIP's): a cMIP not named by fingerprint, **invalid** (5.2.1); a release whose `previous` names another signer's act, **invalid** (5.7.1); two releases of the holder naming the same `previous`, **fork** (5.7.2), and neither counts; a release made through `for` after the agreement's ending counts for nothing (5.6.4); a contest without standing is **not shown** as an act of the agreement (5.14.1). Under this cMIP, each answer naming "Refund after a contest, draft 1" (its fingerprint), or the grammar rule beneath:

- **RC-1** (MUST) The power's parameters are as section 2 gives them, and the payment goes to the holder: the receiver the Terms' K1 parameters name (`stand-in: receiver named in the words`) is the party at `holder`. Otherwise the power is **not valid**.
- **RC-2** (MUST) The judge is not the vault. Where `judge` is the holder, or `decided_by` is this cMIP, or the decision's signer is the holder, and `holder_decides` is not `stated`: **not valid**, "the holder decides, and the Terms do not say so".
- **RC-3** (MUST) Where `decide_by` or `release_by` is set, the Terms state a clock; without one they are **invalid**, naming 5.8.6.
- **RC-4** (MUST) A release names exactly one contest made within the same Terms in `relies_on`; for the buyer's, its `settlement` is the contest's; its `outcome` is `refund` or `release`. Otherwise **not valid**.
- **RC-5** (MUST) A release is signed by the holder: for the party at `release_to`, under these Terms (5.6.1(b)), where they differ; in its own name where they are one (5.6.1(a)). Then, with RC-4 and RC-6 to RC-10 met, it is **valid**, naming this cMIP, **as shown** (**per clock** where the outcome came by silence). Otherwise **not valid**.
- **RC-6** (MUST) The contest counts (5.14.1: a known party, or a filling the spot's cMIP answers valid; without it, **unchecked**). The buyer's names the settlement its signer's own payment names, and that settlement is **valid** (`stand-in: settlement as a receipt or claim`); not held, **unchecked**. The baker's signer holds the baker's rights at the act the contest relies on (`stand-ins/baker-holder.md`); not read, **unchecked**.
- **RC-7** (MUST) A refund follows a decision upholding the contest; a release to `release_to`, one rejecting it; with none, past `decide_by`, `on_silence`, **per clock**; with none and not past, **not shown**, "no decision yet", **as shown**. The contest's cMIP not held, or its answer unchecked: **unchecked**.
- **RC-8** (MUST) A release's `amount` is what is owed back (RC-9) for a refund, and what the payment moved for a release; in the payment's unit.
- **RC-9** (MUST) **What is owed back**, where the outcome is a refund: the decision's amount, or what the payment moved, never more than it moved (a decision asking more: **not valid**); in its unit; to its payer; by the holder; through the route the payer's claim names. Answered **shown**, **as shown**, with those five. Rejected, or released by silence: **not shown**, "nothing owed back". What the payment moved not known (`stand-in: price matched with payment` answers unknown): **unchecked**.
- **RC-10** (MUST) A release is final: a later release of the same contest, shown after it in the holder's line with another outcome, is **not valid**.
- **RC-11** (MUST) **Paid**: **shown**, **as shown**, where Money refunds held, each naming the settlement it refunds (finding P1), count to what is owed, a refund rail only up to the payer's vault limit. Otherwise **not shown**, **as shown**; past `release_by`, **not shown**, **per clock**, "owed and overdue", the holder named. Never a yes for a refund not held, never a proof that none exists (5.5.3).
- **RC-12** (MUST NOT) Decide a contest, read its `content`, or pay the baker. What is owed to a baker is **not shown**, naming this rule.
- **RC-13** (MUST NOT) Read an ending, a closing pointer or a new agreement as discharging a refund owed: once shown, it stays (5.10.6, toward a filling's holder; 5.5.3). (SHOULD) A client shows, before an assent under Terms carrying this power, who holds, who decides, whether they are one, the two dates, and the refund route (section 9).

## 8. What it never does

The six guarantees §6 keeps beneath every cMIP (TRACED), and how this one leaves each whole (INFERRED):

- **Who signed** (§5.1, §5.4, §5.6, §5.7): a release counts only in the name of the party at `release_to`, through a power that party gave in Terms it signed (5.6.1(b)); never in the buyer's name, whose assent gives no power (5.10.7).
- **What names what** (§5.13): it reads the contest by `relies_on`, the payment by `settlement`, a refund by what it fulfils; never a reliance not named.
- **A fork** (§5.12): two releases from one `previous` are the grammar's fork; it answers **fork** for what is owed, and never chooses.
- **The stated where** (§5.8): a release or a contest not at the where is not among the acts it is given.
- **An anchoring** (§5.8): `decide_by` and `release_by` are read on the Terms' clock only, **per clock**; no reader's anchoring.
- **The unknown party's protection** (§5.10, 5.5.3): a refund owed to a filling's holder outlives the agreement's ending (RC-13); nothing here takes from a filling what its Terms give.

## 9. The header lines a client shows

By header draft 1's line ids (TRACED): on the Terms, **A1** (the holder's and `release_to`'s positions), **A6** (`amount`), **A4** (`clock`, where a date is set), **A3**, and the **D1/D3/D4** group of the power's socket (D3: `Agreements K3`, `Agreements K7`); **M2** (`refund route`) on the payer's claim. On a contest: **C2**, **C3** (`contest`), **C4** (through `terms`), **C5** (`terms`, `settlement`). On a release: **C2**, **C3** (`under` and this cMIP), **C4**, **C5** (`terms`, `relies_on` as `relied on`, `settlement`), **A2** (`for`, `under`), and its D group.

**Lines a person needs, which the header lacks** (INFERRED; F6): who holds the money (A1 shows parties, not which one holds); who decides, and whether it is the holder (parameters take no line, as A7's number takes none); `decide_by`, `release_by` and `on_silence`; on a release, its outcome and amount (its `content`: "what the words mean" takes no line). **Where the header misleads**: a partial refund, matched against A6 through the settlement it refunds, is shown "not matching" though right (Client conformance: matching).

## 10. Stand-ins

**Money**, by name from `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` (branch `claude/dubpay-w4-stand-ins`, pull request 456), never restated:

- `stand-in: price in Money's amount form`, waits for: not named.
- `stand-in: payment cMIP named in the words`, waits for: not named.
- `stand-in: price matched with payment`, waits for: not named.
- `stand-in: settlement as a receipt or claim`, waits for: not named.
- `stand-in: payment naming the Terms`, waits for: a payment names the Terms it read; the purchase version goes.
- `stand-in: receiver named in the words`, waits for: the receiver as a payee pointer's cMIP.
- `stand-in: refund route shown`, waits for: not named.
- `stand-in: flow or vault by Money's rule 3`, waits for: the two pots and their keys stay, what goes where becomes grammar for a cMIP.
- `stand-in: no Control, receipts only`, waits for: the Control socket.

**Money stand-ins the file lacks**, findings for DubPay, not invented (each INFERRED): **P1** a refund's own act, naming the settlement it refunds (Money draft 14's "a receipt or claim of a payment it repays or refunds (rule 17…)"); **P2** money held and released to another party (a holder's payout to `release_to`); **P3** a refund along a route, hop by hop (Money draft 14's route paragraph); **P4** a payment to the baker from money held under another's Terms; **P5** a refund owed as an open, visible debt of the holder (rule 19, retired: "Until claimed and discharged, a refund owed stays open and visible").

**Other layers**, each in its own file under `stand-ins/`: `declaration-form.md` (Development, §7); `contest-answer.md` (DubLaw's contest cMIPs, not yet written); `baker-holder.md` (Envelopes); `clock-and-anchoring.md` (§7's first two lines).

## 11. Vectors

`vectors/refund-after-contest.json`, 47 cases (COUNTED), run by `tools/dubpay/wave-4/refund-after-contest/check.mjs`: at least one for every rule RC-1 to RC-13 and for each of the seven answer words. No bytes: encoding 3's keys for the keepers' cMIP, the closing pointer and the price are open (its open items 15, 14 and 21). Identities are test names.

## 12. Suite steps

v38 names **no contest stand-in**; this cMIP fills the contest's part of `stand-in: words of sale` ("owed back, a refund"). Of v38's steps, 3 name both `stand-in: words of sale` and a contest (COUNTED, by `grep`, the report gives the line):

- **2.1** (the musician's contest of the co-writer's own publication): the musician is no party of those Terms and holds no filling: shown as her act, asks nothing of Money (case baker-no-standing). **Passes**: "the musician's contest is visible; nothing is prevented".
- **2.4l** (a buyer through a route): the buyer's contest is shown; the conversion service's "shows nothing", no standing (owed-no-standing). **Passes** for the contest; **does not fit** for the refund: the payment held at A is the last hop, owed back hop by hop, with no stand-in (P3).
- **9.6** (a purchase contested after an ending): with no power of this cMIP, "shown beside it, changing nothing" (owed-no-power): **passes**. With one, the refund owed stands after the ending (owed-after-ending); v38's "past that by each party in the share it received" is a split's (`stand-in: waterfall split`), not this cMIP's: **does not fit**.

## 13. Friction and breaking

Each with the rule and DubPay's lean, INFERRED.

- **F1 (5.14.1; the companion's P12 hand-off) — breaking.** The baker is, in the copier's Terms, no known party and holds no filling. His "Who may contest" (29 November, 12:24–12:26, `docs/decisions.md`), whole: "Initially, it was agreed that only a buyer could make one. So, that means that an unknown party that has signed and fulfilled its end can, a partner can, but a nobody cannot." So the baker's contest the companion hands to a cMIP cannot count. *Lean*: only where the contested Terms give a spot to the holder of the baker's rights; otherwise a word on the record. For Nobody, allegedly.
- **F2 (5.6.4, 5.5.3) — breaking.** A release made `for` the seller after the agreement ends counts for nothing; a seller who ends the Terms freezes held money (release-after-ending). The refund owed stays shown, but no release counts. *Lean*: the core says that a power's acts toward a filling's holder count after the ending, as 5.4.3 reads the Terms toward that signer.
- **F3 (§6).** No task asks "what is owed back, by whom", and none holds money (K6 is gone). The owed answer is used by no grammar rule. *Lean*: Money's redraft gives held money a socket; until then, `stand-in: no Control, receipts only`.
- **F4 (§4.3 `kind`, §6 K7).** A K7 kind's parameters are the signer's; the Terms' settings must go elsewhere. Another reader puts them in K1's parameters, as A's S2 does for the payment cMIP. *Lean*: the K3 power's socket.
- **F5 (5.14.1).** Nothing ties a contest's `settlement` to its signer's own payment; RC-6 checks it against the filling's proof. *Lean*: the buyer's spot's proof exposes its settlement (DubLaw's).
- **F6 (header).** The lines of section 9's last paragraph.
- **F7 (5.7.2, §5.12).** Two releases one after another, contradicting: RC-10 keeps the first; another reader keeps the latest. The grammar sees no fork there.
