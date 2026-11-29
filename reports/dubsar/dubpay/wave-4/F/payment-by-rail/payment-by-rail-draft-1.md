# Payment by rail, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

*DubPay, wave 4, session F, 29 November 2026. Author: Nobody, allegedly. A proposal and a record of work, DubPay's: nothing in it is chosen, and none of it is a rule of Money, of Agreements or of any core text. It fills v38's `stand-in: payment by rail` (A's S13). Read at draft 26 commit `6b058a9` (pull request 292), header draft 1 on pull request 433, the freeze test suite v38 on pull request 373, Money draft 14 on main, and DubPay's stand-ins file on pull request 456. Marks: TRACED (to a rule, a line, a step or an act), COUNTED (by the checker, rerunnable), INFERRED (DubPay's).*

> **Warning. Agreements is not to be used bare.** (draft 26, §0)
>
> His words (28 November, 14:06, `docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> This cMIP is a draft, built on a draft, and on stand-ins for Money and Development, which are not ready. Do not pay, sign or settle under it with anything of value. Test identities only; regtest or signet only.

**In plain words.** A payment cMIP is the rule book for one family of rails. It says when a receipt or a claim proves that money moved on a rail: the rail Module must be one built for this cMIP, one the payee accepts, and the rail itself must say the proof is good. It also says which of several records of one payment is the true one: the one whose details are what the payment itself committed to. It never says whether the payment bought anything: that is the words' (`words-of-sale/`).

## 1. The task it plugs into

- **Task**: none of draft 26's. §6 lists K1 to K5, K7 and K9, and "The numbers K6 and K8 are no longer this text's"; no field of §4 names a payment cMIP. TRACED. **That is a finding** (section 13, PR-F1), not something worked around.
- **Where it is reached today**: through the Terms' body socket (K1), whose parameters name it by fingerprint, as `stand-in: payment cMIP named in the words` (`reports/dubsar/dubpay/wave-4/A/stand-ins-money.md`, waits for: not named) says; the K1 cMIP that carries that entry is `words-of-sale/`. That is a parameter of K1, not a socket of its own. TRACED (§4: "Every socket holds a cMIP by fingerprint, with its parameters, which only that cMIP reads").
- **Its one question**: no §6 row gives it. Money draft 14 gives the task (Part four, Tasks, **Payment**, quoted): "One payment cMIP per agreement or publication fills this task. It accepts an act it follows (an obligation, a price tag or payee pointer, for instance; "What a payment fulfils"), an amount, and the payee's flow pointer or vault entry the payment goes to." v38's line for it (Core components, "Stand-ins", quoted): "a payment cMIP for task 6: what a payment on its rail commits to, and which receipt its proof matches". DubPay writes the question so (INFERRED): *Does this receipt or claim prove a payment on its rail, under this payment cMIP, and is it the record its proof commits to?*
- One cMIP, one question. Whether the payment matches a price, buys anything, or is owed back is not asked here (PR-10).

## 2. Parameters

None (INFERRED). Money draft 14 names a payment cMIP by fingerprint and nothing more (rule 4: "the agreement names the payment cMIP; the payee's pointer and vault name the rails"); what differs from rail to rail is in each rail Module's specification, which names this cMIP (Development, field 5), and states its kind (field 11) and what its proof binds (field 13): `stand-ins/rail-module-specification.md`, waits for Development.

## 3. Accepts and produces

**Accepts** (Money's task row, quoted in section 1): the act the payment follows, the amount, the payee's pointer or vault entry. **Needs more, named** (INFERRED):

1. The receipt or claim asked about (Money draft 14, types 2 and 3), and every other record held of the same rail proof.
2. The rail Module's specification (fields 5, 11, 13): the stand-in above.
3. The rail Module's verification answer (Money draft 14, rule 8: valid, invalid, pending or unknown, with the amount the hop moved and any trusted party, rule 9), and what the proof commits to (payee, purpose, payer, previous hop); and the rail Module's answer on which payment a record is (rule 12). **No stand-in in DubPay's file A gives these** (section 10): a finding for DubPay.
4. The payee's flow pointer and vault (rules 1, 3, 4), as `stand-in: receiver named in the words` reads them.

**Produces**, for one record: **valid**, **not valid** or **unchecked**, naming this cMIP and the rule (section 7), with its ground; and, where valid, what the payment commits to (payer, or none: a gift; purpose, the act it fulfils; payee), the amount the hop moved, and any trusted party relied on.

## 4. How it reads Agreements

- A payment under Terms names them in receipt field 5 or claim field 4, `fulfils`, by the Terms act's id, the agreement's root: `stand-in: payment naming the Terms` (file A, waits for: the ledger's "a payment names, by fingerprint, the Terms it pays under (Money)", and "the purchase version goes"). This cMIP reads that id as the payment's purpose, and nothing else of the Terms.
- A Statement's `settlement` (5.9.1) names one such record: `stand-in: settlement as a receipt or claim` (file A, waits for: not named). This cMIP answers that record like any other; which act the settlement should be, the receipt or the claim, it does not choose (A's F5).

## 5. Encoding

No bytes. The vectors write Money acts in Money draft 14's field names and Agreements acts in draft 26's (§4); encoding 3's keys for the keepers' cMIP, the closing pointer and the price are open (its open items 14, 15, 21).

## 6. What it declares it needs

In plain words; **the form is Development's and not written** (draft 26, §7, third line): `stand-ins/declaration-form.md`, labelled "stand-in: declaration form, waits for Development".

- **No clock**, **no keeper** (5.8.6). Money's time (rule 29's "as the chain stood") is Money's.
- **Beyond any §6 row**: the rail Module's answers (section 3, item 3), and the payee's pointer and vault (item 4). A declaration of a need for another layer's answers has no form anywhere (DubLaw's W4-E, `stand-ins/declaration-form.md`, question 2).

## 7. The rules a verifier applies under it

Beneath (not this cMIP's): the record is Money's act, judged by Money's own rules for its format and signer (rule 7); this cMIP is asked only of a record that is one. Each answer below names "payment by rail, draft 1" (its fingerprint) and the rule. There is no default: no socket is empty or full of it, so the words "by default" never appear (PR-F1).

- **PR-1** (MUST) The rail Module named in the record's field 0 has its specification held. Not held: **unchecked**, "the rail Module's specification is not held".
- **PR-2** (MUST) That specification names this cMIP (Development, field 5). It names another: **not valid**, "the rail Module implements another payment cMIP" (v38 3.7g; Money rule 4, last condition).
- **PR-3** (MUST) It states the rail's kind (field 11) and what its proof binds (field 13); a request rail binds payee and purpose. Lacking: **unchecked**, "no specification" (Money draft 14, Rail Module: "a receipt or claim naming it is unknown to every client"; PR-F3 on the word).
- **PR-4** (MUST) The rail is one the payee's flow pointer or vault names for that payment (Money rule 4, first condition; `stand-in: receiver named in the words`). It is not: **not valid**, "a rail the payee's pointer and vault do not name" (v38 3.7g). The pointer and vault not held: **unchecked**.
- **PR-5** (MUST) The rail Module's verification answer (rule 8): none held: **unchecked**, "no verification answer held"; pending: **unchecked**, "pending: the rail has not answered"; unknown: **unchecked**, "unknown: the rail Module could not answer"; invalid: **not valid**, "the rail's proof does not pass its rail Module's rule". Valid: go on; a trusted party it rests on (rule 9) is named with the answer.
- **PR-6** (MUST) **Which record the proof matches.** The record's payee is the one the payment commits to (the proof, or, where the rail does not bind the payee, the address paid). For each of purpose and previous hop that field 13 holds, the record's value is what the proof commits to; otherwise **not valid**, "wrong receipt: its … is not what the proof commits to" (Money rule 18, "The payment decides"; v38 3.9z). Where field 13 does not hold the purpose, the payer's claim of the same payment decides what it fulfils (rule 11): a receipt naming another purpose is **not valid**, as shown, "the payer's claim decides what the payment fulfils (Money rule 11); shown as a dispute on the receiver". Otherwise **valid**, naming the rule, as shown where a claim was read.
- **PR-7** (MUST) Where the rail Module's answer on which payment a record is is not held, and PR-6 would read another record as the same payment, the answer is judged both ways, as one payment and as two (rule 12): where both agree it stands, **valid**, as shown; where they differ, **unchecked**, "whether the receipt and the claim are one payment is not held (Money rule 12), and the two readings differ".
- **PR-8** (MUST) **Whom it commits to as payer**: where the proof binds the purpose, the payer the commitment names; on a rail that does not, the signer of the payer's claim (Money draft 14, Rail Module: "On a push rail, a claim makes its signer the payer"); otherwise the receipt's field 2. None: the payer is none, "a gift: no payer named (Money rule 11)", and the answer is still **valid**.
- **PR-9** (MUST) The amount is the one the rail's answer states the hop moved (rule 8); a record's own amount that differs is named in the ground, and the answer does not change.
- **PR-10** (MUST NOT) Match the payment against any Terms' price, or read what it buys: a hop of 900 under Terms priced 1000 is a **valid** hop here. The match is `stand-in: price matched with payment` (file A, waits for: not named), read by the words (`words-of-sale/`, WS-5).

## 8. What it never does

The six guarantees §6 keeps beneath every cMIP (TRACED), and how this one leaves each whole (INFERRED):

- **Who signed** (§5.1, §5.4, §5.6, §5.7): it reads Money's signer of a record and never counts a record in another's name; it never makes a payer of anyone but the commitment's payer or the claim's signer (PR-8).
- **What names what** (§5.13): it reads the purpose from `fulfils` as the proof decides it, and never adds a naming; a wrong receipt stays an act, shown, counting for nothing (PR-6).
- **A fork** (§5.12): a fork of Agreements acts is answered beneath, before any record is read against Terms; it never chooses a tip. Two records of one payment that disagree are no fork of draft 26's: Money's rule 11 decides them (PR-F4).
- **The stated where** (§5.8): it reads no keeper; a Money record is not an act of the agreement (§3.1, **Agreement**), so the stated where does not reach it.
- **An anchoring** (§5.8): it reads none; Money's "as the chain stood" (rule 29) is Money's.
- **The unknown party's protection** (§5.10, 5.5.3): it says nothing of what a payment buys, so nothing it answers reaches a filling.

## 9. The header lines a client shows for it

By header draft 1's line ids (TRACED): on a receipt or a claim, **C2** (`signer`), **C3** (`kind`: `Money, Settlement receipt` or `Money, Payment claim`), **C4** (`text`: through field 5 or field 4, `fulfils`, the Terms, then their `body`), **C5** (`chain`: field 5 or field 4), **M1** (`receiver`: receipt field 3, claim field 2), **A6** (`amount`: receipt field 4, claim field 3), **M2** (`refund route`: claim field 7).

Lines a person needs to decide, which the header lacks (INFERRED; PR-F7): the payment cMIP and the rail Module (a receipt's field 0 is no `spec`, so no D group is written for it, and on Terms the payment cMIP sits in K1's parameters, which no line shows: A's F4); the rail's kind (request or push), which decides which Terms a late payment pays (v38 3.9o); what the proof binds; the payer (the template's "No line" has "the payer, or a gift"), on whom a refund and a buyer's spot both turn; and that A6 on a receipt is field 4, not what the rail says moved (PR-9).

## 10. Stand-ins

**Money**, cited by name only from `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` (pull request 456), never restated:

- `stand-in: payment by rail` (S13), the one this cMIP fills; waits for: not named.
- `stand-in: payment cMIP named in the words` (S2); waits for: not named.
- `stand-in: settlement as a receipt or claim` (S4); waits for: not named.
- `stand-in: payment naming the Terms` (S5); waits for: the ledger's "a payment names, by fingerprint, the Terms it pays under (Money)", and "the purchase version goes".
- `stand-in: receiver named in the words` (S6), for PR-4's pointer; waits for: the receiver as a payee pointer's cMIP.
- `stand-in: price matched with payment` (S3), cited by PR-10 as what this cMIP does not do; waits for: not named.

**A Money stand-in file A lacks** (a finding for DubPay, not invented here): the rail Module's verification answer and commitment (Money draft 14, rule 8), and its answer on which payment a record is (rule 12). S13 "rests on" rules 8, 11, 12 and 18, but no stand-in names the answers this cMIP is given; the vectors give them in `env` as `rail_answers` and `sameness_held`, labelled as Money draft 14's rules, not as a stand-in.

**Development**, in this folder's `stand-ins/`:

- `stand-ins/declaration-form.md`: stand-in: declaration form, waits for Development (draft 26, §7; 5.8.6).
- `stand-ins/rail-module-specification.md`: stand-in: rail Module specification, waits for Development (Development draft 12, fields 5, 11, 13; Money draft 14, Rail Module).

## 11. Vectors

`vectors/payment-by-rail.json`: 22 cases, run by `tools/dubpay/wave-4/payment-by-rail/check.mjs` (COUNTED: 22 match, 0 mismatch). Every rule PR-1 to PR-10 has at least one case; the answers it can give, **valid** (9), **not valid** (5) and **unchecked** (8), and the qualifier **as shown** (3) each appear (COUNTED). It never gives **shown**, **not shown**, **invalid** or **fork** (those are the grammar's, or the words'), nor **per clock** or **disputed** (it reads no clock and no branch). No bytes: encoding 3's keys for the keepers' cMIP, the closing pointer and the price are open (its open items 14, 15, 21). Identities are test names.

## 12. Suite steps

v38's eight steps that name `stand-in: payment by rail` (COUNTED, as A's N26), with this cMIP in the place S2 gives it (INFERRED):

| Step | How it runs | Result |
|---|---|---|
| 1.7 | New Terms, closing the old by `closing_pointer`, name a new payment cMIP in their K1 parameters; a payment under each is read by the cMIP its own Terms name (pr-other-cmip shows a rail of the other cMIP refused). | **Passes** for the move. **Does not fit**: "field 6's cMIP also as its payment cMIP (field 9's task 6) is invalid in every client": neither field exists, and no rule can compare a parameter with a socket (PR-F8). |
| 3.1 | The label's Terms name a payment cMIP: in the K1 parameters of its words (S2). | **Passes** for the naming; the rest is `cmip-collective-control`'s. |
| 3.7g | A receipt on a rail Module of another payment cMIP: **not valid**, PR-2; on a rail the pointer never named: **not valid**, PR-4; a new pointer naming both: **valid** (pr-other-cmip, pr-rail-not-in-pointer, pr-pointer-added). | **Passes**. Who may draw the label's receipts is `cmip-collective-control`'s. |
| 3.7ax | A new agreement names a second payment cMIP: the naming is S2's, the closing the grammar's. | **Passes** for the naming; who must sign is `cmip-collective-control`'s. |
| 3.9o | On a request rail, the commitment names the Terms bought, whatever came after (PR-6, pr-right-receipt). On a push rail, the receipt names the Terms (S5). | **Passes** for the request rail. **Does not fit**: "divided 60/40, by the new agreement that history holds": no versions, no field 9; the division is `stand-in: waterfall split`'s. |
| 3.9z | Two receipts of one proof, one naming the old Terms: **not valid**, wrong receipt; the other **valid** (pr-wrong-receipt, pr-right-receipt). Without the rail's answer: **unchecked**, pending (pr-pending). | **Passes**; v38's "pending" is this cMIP's **unchecked** with the ground "pending" (PR-F3). |
| 3.9am | The "we use" agreement names the band's payment cMIP and a new one replaces it. | **Passes** only if "we use" names a K1 cMIP that carries S2's entry (WS-F9): a Terms act with no money words cannot name a payment cMIP at all. |
| 3b.7e | A new agreement names a second payment cMIP. | **Passes** for the naming; the powers are `cmip-collective-control`'s. |

## 13. Friction and breaking

Each with the rule, DubPay's lean, INFERRED.

- **PR-F1 (§3.1 Task, §6; A's F1) — breaking.** No socket of draft 26 takes a payment cMIP, and Money draft 14 rule 4 expects one ("Agreements, terms field 2, task 6"). Today it is reached only through K1's parameters. *Lean*: Money's redraft gives the socket (a Money field, or an Agreements socket the redraft asks for); until then S2.
- **PR-F2 (§3.1 Task; §4; 5.2.1; 5.8.6) — two Dubs would build it differently.** Is a cMIP named inside a socket's parameters a task? "Every field of an act that names a cMIP is a task, and nothing else is" and "A socket holds at most one cMIP" say no, or K1 holds two; but 5.2.1 ("every cMIP named anywhere in a Terms act MUST be named by fingerprint") and 5.8.6 ("a cMIP they name, in any socket") reach any cMIP named. A verifier that reads no parameters cannot apply either. *Lean*: as written, the words' cMIP applies 5.2.1 to its own parameters (WS-2); the core says which.
- **PR-F3 (§3.6; Money rules 8, 18) — two Dubs would build it differently.** Money answers valid, invalid, pending, unknown; draft 26 has valid, not valid, unchecked, and keeps **invalid** for an act that cannot count. DubPay maps invalid to **not valid** (a check under a cMIP) and pending and unknown to **unchecked**, keeping "pending" in the ground; and keeps Money's "unknown" for a specification without fields 11 and 13, though the bytes show the fault, where draft 26's model would answer not valid. *Lean*: Money's redraft speaks draft 26's words.
- **PR-F4 (§3.6 Disputed; Money rule 11).** Money's "shown as a dispute on the receiver" is a third meaning beside 5.12.6's and Identity rule 34's "disputed". Written in the ground, never as the qualifier. *Lean*: Money's redraft names it otherwise.
- **PR-F5 (5.13.1, 5.13.2; Money rule 11).** On a rail that binds no purpose, the receipt's `fulfils` and the claim's may name two different Terms: two knots, and 5.13.1 reads both. Which one is "the payment … names the Terms of the agreement it read" (5.13.2)? *Lean*: the record PR-6 answers valid; a verifier of Agreements reads the losing record's knot as an act's, counting for nothing.
- **PR-F6 (Money rule 4, last condition).** "that rail Module implements the payment cMIP the agreement names": under draft 26 only the words' cMIP can read the name (S2), so this test leaves Money's verifier for a cMIP's. *Lean*: for Money's redraft.
- **PR-F7 (header) — the header misleads.** The lines missing in section 9; and A6 on a receipt shows field 4, which may differ from what moved (rule 8).
- **PR-F8 (v38 1.7).** "a judge never handles what it judges" compared field 6's cMIP with task 6's; no rule of draft 26 compares a cMIP in parameters with one in a socket. *Lean*: a cMIP's own rule (the words' cMIP refuses a payment cMIP that is also its Terms' clock's), or dropped; the lead's.
- **PR-F9 (file A) — a Money stand-in lacking.** Section 10: the rail's answers. *Lean*: S16 in DubPay's file, "the rail's answer, by Money draft 14 rules 8 and 12".
