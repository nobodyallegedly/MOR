# The legs and calls part, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

*DubLaw, wave 4, session H, 29 November 2026. Author: Nobody, allegedly. A proposal: nothing in it is chosen. Marks: TRACED (to a rule, a line, a step or an act), COUNTED (by the checker, rerunnable), INFERRED (DubLaw's).*

> **Warning. Agreements is not to be used bare.** (draft 26, §0)
>
> His words (`docs/decisions.md`, 28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> This part answers the report's cMIP questions 1, 2, 3 and 5 (legs and sequences; the call for reports; before paying; the buyer's leg) on the side of one agreement. It is a draft, built on a draft. Do not route or account for anything of value by it.

## 1. The task it plugs into

- **Task**: K1, Body (draft 26, §6). TRACED.
- **Socket**: Terms, `body`: the cMIP beside the words (§4.2, `body`; 5.2.2).
- **Its one question** (§6, quoted): "What do these words say?"
- **The part of K1's output it is** (§6, K1's "Produces", quoted): "any parts for machines that other cMIPs and these grammar rules read".

**Why K1, and why a part** (INFERRED, on the lean of question 6). The fields that held this in draft 26 before the clean pass (`receiver`, `control`, `calls`, `data`) left it (the companion's items 91, 95, 96, 97), and a Terms act that carries a field §4 does not give is "not an Agreements act" (§4, §4.4 case 1). No other socket asks what Terms say about who owes what to whom: K2 asks completion, K3 a power, K4 the ending, K5 a spot, K7 a Statement's kind, K9 the keepers. So what a leg is, for one agreement, is something the words say: K1's. And since "never two cMIPs in one socket" (§6) and the body socket already holds the cMIP that reads the words, this is a **part**: written once, here, and quoted whole by every K1 cMIP that carries it, as wave one's open-obligation part is (`claude/dublaw-w4-e-buyer-spot`, `open-obligation-part-draft-1.md`), on the lean of question 6 ("K1 parts, each quoted whole by the K1 cMIPs of the launch set").

**One part for four lines** (INFERRED). Lines 1, 2, 3 and 5 plug into the same task and socket: who does and who receives each leg (1), which legs carry a call and from whom (2), what a buyer reads before paying, for one agreement (3), and the buyer's own leg (5). One part answers them; the walk across a sequence (3) and what access follows (5) are not K1's, and are findings (`findings.md`, F3 and F5).

**In plain words.** The Terms list, for machines, each obligation that is carried out between two sides: who pays or passes on, and to whom, and whether a report is asked of either side. With a price and a spot and no list, the buyer pays the receiver, and the receiver is asked to confirm: this part's default, not the core's.

## 2. Parameters

In the K1 cMIP's `params`, beside DubPay's `receiver` (DubPay's stand-in S6, below), under `legs`: a list, one entry per leg (proposal, INFERRED). Each entry:

| Entry | Type | Meaning |
|---|---|---|
| `what` | one of the words `pay`, `pass_on` | `pay`: paying the agreement; `pass_on`: passing on what one party receives to another. The companion's item 44: "one obligation carried out, between two sides" |
| `doer` | `{party: i}`, a position among the Terms' `parties` (§4.2), from 0 | "The doer carries out the obligation" (the companion's item 45): a party named as a signer, by role (each filling of the spot), or as an agreement (5.1.1) |
| `to` | `{party: i}`; `{agreement: root}`, a root by fingerprint (5.1.1); or the word `receiver` | the receiving side: "The receiving side receives it" (item 45); `receiver` is the receiver DubPay's S6 names in the same parameters |
| `call` | one of `doer`, `receiving`, `both`, `none`; may be left out | from whom a report is expected (the companion's item 161, 5.11.2's words, as it left); left out: `receiving` for `pay`, `none` for `pass_on` |

**The part's default** (LC-7): where `legs` is absent and the Terms carry `amount` (5.9.2), each role among the parties is the doer of a `pay` leg `to` the `receiver`, with `call` `receiving`: the buyer's leg with its confirmation, as the companion's item 166 (5.11.7) had it by the core's default. Where `legs` is present, its entries alone.

## 3. Accepts and produces

**Accepts** (§6's K1 row, TRACED): "the Text act `body` names, by its act id (5.2.2)", with its parameters, the acts held and the clock's answers (§6's opening). **Needs more, named** (INFERRED): for a role, the fillings its K5 cMIP answers (signer, answer); for a receiving side that is an agreement, that agreement's Terms, to read its receiver one level (DubPay S7); `receiver` as DubPay's S6 places it.

**Produces**, for the Terms asked about, three answers, each **valid**, **not valid** or **unchecked**, naming the K1 cMIP "with the legs and calls part, draft 1":

1. **The legs** (question 1, LC-3): each leg, its doer and its receiving side, resolved to signers, holders of fillings, or agreements.
2. **A passing-on task** (question 2, LC-5): whether these Terms hold one.
3. **The calls, before paying** (questions 2 and 3, LC-8): which legs carry a call, from which side, and whether the side called signed these Terms.

## 4. What it declares it needs

In plain words; the form is Development's and not written (`stand-ins/declaration-form.md`, "stand-in: declaration form, waits for Development"): **no clock, no keeper.** Beyond §6's K1 row: the K5 answers for the roles it names; the Terms of an agreement it names as a receiving side.

## 5. The rules a verifier applies under it

- **LC-1** (MUST) Read the Terms asked about, and nothing a later agreement made: their `legs`, `receiver`, `amount` and `parties`. A closing pointer naming them, a new agreement and an ending condition's answer are never read (5.5.1: "A verifier MUST NOT read any act as changing the Terms of an agreement, or as making one agreement go on as another"). Terms not held, or the K1 cMIP not held: **unchecked** (§3.6).
- **LC-2** (MUST) Each entry in form: `what` and `call` one of their words; `doer` a position within `parties`; `to` a position, a root, or `receiver`. An entry out of form: **not valid**, naming LC-2 and the entry, before anything else is read (on the lean of question 11: a client refuses; no §4.4 case).
- **LC-3** (MUST) The doer and a receiving side `{party: i}` resolve as the party is named (§3.2): a signer, that signer; a role, each filling its K5 cMIP answers **valid**, and none other; an agreement, that agreement, acting by its own signature (5.1.2). The K5 answer **unchecked**: **unchecked**, saying how many entries were read. No leg resolved: **not valid**, "no leg is shown under these Terms".
- **LC-4** (MUST) A receiving side that is an agreement is read **one level**: who receives in it is its own Terms' receiver (DubPay S7); this part never walks further. Its Terms not held: **unchecked**. `receiver` with no receiver named (DubPay S6): **not valid**, "the receiving side is not named".
- **LC-5** (MUST) These Terms hold a passing-on task where an entry's `what` is `pass_on`: **valid**, with the entries; otherwise **not valid**. Read from the entries only, never from the words' reading for people.
- **LC-6** (MUST) A call is shown for every side it names; it binds only those who signed these Terms, a holder of their filling among them (the companion's item 161: "The call is made by the signers of those Terms, and binds no one else"). A side called that did not (an agreement named only in `to`) is shown as called and not bound.
- **LC-7** (MUST) The default of §2 is this part's, and its answer says "by this part's default", never "by default", which §3.6 keeps for an empty socket's default (INFERRED).
- **LC-8** (MUST) Before paying (question 3, for one agreement): which legs carry a call and from whom, from these Terms alone, before any payment: **valid**, with the list; **not valid** where none does; **unchecked** as LC-1 and LC-4 say.
- **LC-9** (MUST) Ended Terms keep their legs: an ending changes nothing this part reads, and a filling's leg is read as long as that filling stands (5.4.3, 5.10.6).
- **LC-10** (MUST) A role filled several times gives one leg per filling.

## 6. What it never does

- **Who signed**: it counts no act in any name; a call binds no one who did not sign these Terms (LC-6); a filling's holder is a doer only through a filling its K5 cMIP answers valid.
- **What names what**: it reads the Terms asked about and, one level, an agreement they name; never a later agreement (LC-1).
- **A fork**: it reads Terms, which no fork changes (5.5.1); a fork among the acts it is handed is answered by the verifier first.
- **The stated where**: it is handed only acts at the where (5.8.2).
- **An anchoring**: it reads no time.
- **The unknown party's protection**: an ending never takes a holder's leg away (LC-9); the default gives the buyer a call on the receiver, never a duty beyond her Terms (5.10.7).

## 7. The header lines a client shows

On the Terms: **C4** (`text`, by `body`); the K1 cMIP's **D1** (`in body`), **D3** (`Agreements K1`), **D4**; **A1** (`parties`, positions from 0); **A6** (`amount`); **M1** (`receiver`) translates Terms key 10, "which no rule of draft 26 reads" (the header, M1), and with DubPay's S6 the receiver sits in K1's parameters, so M1 has no byte (DubPay's F4). **The header lacks** (INFERRED): a line for each leg (doer, receiving side, call); "The number itself is in the cMIP's parameters, which no line shows" (A7) holds here too; the header has "No line" for "the payer", the doer of the buyer's leg.

## 8. Stand-ins

- `stand-ins/declaration-form.md` (waits for Development, §7).
- DubPay's S6, `stand-in: receiver named in the words`, and S7, `stand-in: payee of an agreement party` (`reports/dubsar/dubpay/wave-4/A/stand-ins-money.md`, `claude/dubpay-w4-stand-ins`), waits for: the receiver as a payee pointer's cMIP.

## 9. Vectors

`vectors/legs-calls-part.json`, 33 cases, run by `tools/dublaw/launch-set/legs-calls-part/check.mjs`: every rule LC-1 to LC-10, every answer word it gives (valid, not valid, unchecked). No bytes: encoding 3's open items 14, 15, 21 are open, and this part's parameters have no key of their own. COUNTED.

## 10. Suite steps

v38 names no stand-in this part fills: none of its fourteen is about legs, calls or reports (TRACED, "Stand-ins"). The steps that run on legs are walked in `suite-walk.md`: 1.3, 2.4d, 2.4l, 3.9o, 7.8 reach this part.

## 11. Friction and breaking

INFERRED, each with its rule and lean.

- **LC-F1 (§4, §4.4 case 1; encoding 3 open item 19) — two builders would differ.** Encoding 3 keeps Terms keys 10, 14, 15 and 16 (`receiver`, `control`, `calls`, `data`) "in the bytes", and §4 makes Terms that carry a field it does not give "not an Agreements act". One builder writes a call in key 15 and gets acts no verifier reads; another writes it in K1's parameters. *Lean*: K1's parameters (this part, DubPay's S6), and the keys retired.
- **LC-F2 (§3.6, "by default").** The buyer's "confirmation by default" (the companion's item 166) cannot keep the word: §3.6 says "by default" of an empty socket's default. *Lean*: "by this part's default".
- **LC-F3 (§3.6, *A task's output*).** The checks §3.6 lists under K1 are "whether what a filling gave still applies"; a list of legs is not a check. *Lean*: **valid** with the list as its ground (on the lean of question 7).
- **LC-F4 (§6, "never two cMIPs in one socket").** Every K1 cMIP must now carry this part, the open-obligation part and DubPay's S2 and S6 entries, or none of them is read. *Lean*: as question 6's.
- **LC-F5 (5.1.2, 5.1.1).** Draft 26 keeps parties named as agreements and drops the receiver for an act (the companion's item 119), so "who receives in an agreement" has no core answer. *Lean*: Money's payee pointer cMIP; one level until then (DubPay S7).
