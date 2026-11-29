# A judge, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

*DubLaw, wave 4, session I, 29 November 2026. Author: Nobody, allegedly. A proposal: nothing in it is chosen. Same ground and marks as `filling-term-draft-1.md`. The report's line 12: "A judge (5.3.2): a cMIP that reads a judge's decision, with `authors` as an input." The rule that left the core (the companion, item 125, quoted): "The authors are the parties who bear the failure of the words to mean one thing. A cMIP that reads a judge's decision, in whichever socket it sits (§6), MUST accept `authors` as an input."*

> **Warning. Agreements is not to be used bare.** (draft 26, §0)
>
> His words (`docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> A judge decides between you. It is a draft, built on a draft. Do not put anything of value before it.

## 1. The task it plugs into

- **Task**: K3, Power (§6). **Socket**: Terms, one entry of `powers`, whose sort is the K7 fingerprint of a decision kind (§4.2: "a power whose sort is a K7 kind is for every Statement whose kind names that cMIP"). TRACED.
- **Its one question** (§6, quoted): "Does this act, of the kind this power's sort names, count in the parties' names: was it made by those who may?"
- **Two tasks, one main.** What a decision states (its outcome, whom it favours, its grounds) is a K7 kind's: the second task. This text is the K3 cMIP and the main one; the kind waits as a stand-in (`stand-ins/kinds.md`, `kind:test-decision`), as wave one's C did for its notices. The companion's item 125 allowed "K3 or K7"; K3 is the one that makes a decision count: "A judge's decision binds only through a power" (the companion's 5.6.5(e), as before the clean pass).
- **How it binds.** A decision is made `for` the agreement, by its root, `under` its own Terms: it is that agreement's signature (5.1.2), and counts in its parties' names as its Terms say.

**In plain words.** Terms name a judge, and a second one behind it, each with a period on the Terms' clock. A party contests. The first judge has its period to decide, or to decline in writing; silent or declining, the matter passes to the next; past the last, **no decision**: nothing follows from the judge, for either side. A judge cannot win a case for anyone by keeping quiet.

## 2. Wave three's award, and its fault

DubLaw's "an arbiter's award", draft 2 (spec `7d42b01c…`, act `c96e1cea…`; `_team/dublaw/wave-3/results/F/catalogue-agreements.json`; F1 in `_team/dublaw/catalogue/found-faults.md`, TRACED): "the clause's default for an arbiter who misses the award window is a refund to the payer (key 4, default 0). An arbiter can therefore decide for the payer by doing nothing and signing nothing", with "no named substitute" and "no signed refusal to act that passes the claim on". This cMIP does not repeat it: silence is no outcome (J-8), a signed decline passes the matter on (J-9), and a chain names who comes next (J-3).

## 3. Parameters

INFERRED, each a proposal.

| Parameter | Type (§4.1's kinds) | Meaning |
|---|---|---|
| `chain` | a list, in order, of `{judge, within}`: a signer's identifier, a length on the Terms' clock above 0 | the judge, then each who takes a matter over, with the period each has |
| `outcomes` | a list of words | the outcomes a decision may give; `declined` is always allowed and is none of them |

Who the judge is comes from these parameters, fixed by fingerprint in the Terms, and from no act made under a power (the companion's 5.6.5(d)). A change of judge is an ending and a new agreement (5.5.1).

## 4. Accepts and produces

**Accepts** (§6's K3 row, TRACED): "the Terms that give the power; the act asked about (a Statement of that kind)". **Needs more, named**: the contest the decision names (in `relies_on`) and the K5 answer for its signer, where it is a filling's holder (5.14.1); the anchorings of the contest and the decision; `authors`, read from the Terms (the rule that left the core).

**Produces**: **valid** or **not valid** for a decision. Beside it, read from those checks and the clock, the verifier gives the state of a matter: **shown** (decided), or **not shown** with its reason (pending with a judge until a point; no decision, the chain silent), **per clock** (friction F1: K3's row has no room for it).

## 5. What it declares it needs

`stand-ins/declaration-form.md` (waits for Development): **a clock**, always (every link has a period). **No keeper.** Beyond §6's row: the K5 answer for a contest by a filling's holder.

## 6. The rules a verifier applies under it

Beneath (the grammar's, first): Terms naming this cMIP and no clock are **invalid** (5.8.6); the clock's answers not held: **unchecked** (5.8.5); the decision kind's K7 cMIP not held: **unchecked** (§3.6); a fork in a judge's line is answered **fork** (5.7.2); a decision shown after the agreement's ending does not count, one with no order against it is **not shown** as counting (5.6.4). Each answer below names "a judge, draft 1".

- **J-0** (MUST) `chain` holds one link or more, each with a judge and a `within` above 0, and `outcomes` one word or more. Otherwise every decision is **not valid**, "parameters out of form" (on the lean of question 11).
- **J-1** (MUST) A decision is a Statement of the decision kind whose `for` names the agreement's root, whose `under` names its Terms, and whose `relies_on` names one act, a contest made within those Terms (a knot, read in a field, 5.13.1). Otherwise **not valid**.
- **J-2** (MUST) The contest counts as an act of the agreement (5.14.1: made in the name of a known party, or of one whose filling the spot's cMIP answers valid). Not held: **unchecked**. Its standing unchecked: **unchecked**. By anyone else: **not valid**, "no matter".
- **J-3** (MUST) Its signer is the judge whose turn it is, and its anchoring falls in that turn. The first link's turn runs from the contest's anchoring for its `within`; each next link's from the end of the one before; a turn ends early at its judge's valid decline. A decision by anyone else, before its turn or at or after its end, or not anchored, or on a contest not anchored: **not valid**, **per clock**. Otherwise **valid**, **per clock**, naming the judge, the outcome and the party it favours.
- **J-4** (MUST) A judge never decides a contest it signed: **not valid**.
- **J-5** (MUST) The outcome is one of `outcomes` or `declined`; an outcome names, by position, a party of the Terms it favours. Otherwise **not valid**.
- **J-6** (MUST) **The authors bear unclear words.** A decision whose grounds are `words_unclear` and that favours an author (the Terms' signer, their first author, or a party `authors` names, 5.3.1) is **not valid**. This is how this cMIP accepts `authors` as an input.
- **J-7** (MUST) One decision per matter: once a matter is decided by a valid decision, a later one on it is **not valid**, naming the first. The matter is then **shown** decided, per clock.
- **J-8** (MUST) **What silence means, and by when.** No valid decision by the end of a judge's turn, per clock, is no decision: no outcome follows from it, and the matter passes to the next link. Past the last link's turn, the matter is **not shown** as decided, "no decision: the chain was silent, per clock", and stays so: a decision after counts for nothing (J-3). Silence never gives an outcome, for either side. While a turn runs, the matter is **not shown** as decided, "pending with that judge until that point, per clock". A contest not anchored starts no turn.
- **J-9** (MUST) A judge declines by a decision whose outcome is `declined`, in its turn: **valid**, per clock, deciding nothing; the next turn starts at its anchoring.
- **J-10** (MUST) A valid decision counts in the agreement's name, toward its known parties, as its Terms say (5.1.2). It never reaches an unknown party's filling: what a filling has changes only by its holder's own acts (5.10.7). A decision against a buyer through a spot leaves what she bought as it was.
- **J-11** (SHOULD) Report every decision with the contest it decides, the judge's place in the chain, and the turn's start and end points.

## 7. What it never does

- **Who signed**: a decision counts only signed by the judge whose turn it is, for the agreement under its own Terms; no one else's signature, and no one's silence, decides.
- **What names what**: a decision decides only the contest it names in `relies_on`; it never names or replaces a judge; the chain is followed in the order the Terms name and never past it.
- **A fork**: two decisions by one judge naming the same `previous` are a fork, answered before this cMIP; it never chooses between them.
- **The stated where**: a decision or contest not at the where is no act of the agreement (5.8.2).
- **An anchoring**: every turn is placed by the contest's and the decision's own anchorings to the Terms' clock (5.8.5); no reader's clock.
- **The unknown party's protection**: J-10; and a holder's contest is a matter like a known party's (5.14.1).

## 8. The header lines a client shows

On the Terms: **A1**, **A4** (`clock`), the power's **D1/D3/D4** group (D1 `in powers`, D3 `Agreements K3`). On a contest: **C2**, **C3** (`contest`), **C4**, **C5** (`terms`). On a decision: **C2** (the judge), **C3** (`under` and the kind's cMIP), **C4**, **C5** (`terms`; `relies_on` written `relied on`, the contest), **A2** (`for` the agreement's root, `under` its Terms).

Lacking (INFERRED), each a line a person needs to decide: who the judges are and each one's period (parameters take no line; question 23, already sent); **who the authors are**: the header's "No line" list names "an agreement's authors (`authors`), which stay in the bytes", yet J-6 turns on them (friction F3); the decision's outcome and whom it favours (content, which no line shows).

## 9. Stand-ins

- `stand-ins/kinds.md`: the decision kind (`kind:test-decision`), waits for a K7 cMIP.
- `stand-ins/declaration-form.md`: waits for Development.
- `stand-ins/clock-and-anchoring.md`: waits for §7's first two lines.
- Nothing rests on Money: what an outcome moves (a refund, a release) is for the cMIP that reads the decision, an escrow's, with DubPay's stand-ins.

## 10. Vectors

`vectors/judge.json`: 48 cases (34 decisions, 11 matters, 3 on whom a decision reaches); `node tools/dublaw/launch-set/judge/check.mjs`: 48 of 48 match (COUNTED). No bytes: encoding 3's open items 14, 15, 21.

## 11. Suite steps

v38 names no stand-in for a judge. The steps that name one (searched: "judge", "arbitrator"; INFERRED, vectors named):

- **Core components, "A chain of judgment"** (a judge answering "unknown", or silent past its period, followed by the next, with no new signature): **passes**: decline (j-decline-passes-on), silence (j-second-in-turn), no new signature. "The split service no judge" is not this cMIP's.
- **3.7u** (the chain's period of 30): **passes**: the period runs from the contest (the signed request by one with standing), an answer after it counts for nothing (j-decide-late), the clock cannot tell: unchecked (j-clock-not-held), a period of zero: out of form (j-params-zero). **Fits in part**: v38 says "invalid in every client"; this cMIP answers not valid, on the lean of question 11.
- **3.7p** (a chain of judgment): **passes** for the two arbitrators and "never past a judge they do not name" (j-stranger-judge); **does not fit** the chain of condition cMIPs (composition, question 12) and which signatures change the chain (`cmip-collective-control`'s, a K4).
- **1.8** (the arbitrator decides a missed deadline): **passes** where the dispute is a contest by a party (j-decide-in-turn); **does not fit** "given the milestone's keys" (Envelopes' key delivery).
- **Core components, "Arbitrator given keys by key delivery to judge content"**: **does not fit**: Envelopes'.
- **3.7s, 3.7au, 3b.7f** (a judge swapped by a new agreement): **pass beneath**: the judge is in the Terms' parameters and changes only by an ending and a new agreement (5.5.1); which signatures close is the K4's.
- **Core components, the judicial tier, the deal's arbitrators** (two lines): withdrawn in v38 on the model; not walked.

## 12. Friction and breaking

INFERRED, each with its rule and lean.

- **F1 (§6 K3's "Produces") — breaking.** K3 answers "yes or no" about one act. What silence means is the state of a matter (pending with whom, until when; decided; no decision), which no task produces: K7 gives meanings, K3 yes or no. Here the verifier reads it from K3's answers and the clock, which §6 does not say it may. *Lean*: K3's row adds "and, for a power whose acts answer a matter, the matter's state, per clock".
- **F2 (5.6.4, 5.14.1) — breaking for contests after an ending.** A contest is shown "whether the agreement has ended or not", but a decision is the agreement's signature (5.1.2), which needs Terms "not ended", and an act under them after the ending does not count (5.6.4). So a contest made after the ending can never be decided under the Terms, and the one made before is cut off by the ending (j-after-ending). A buyer's month runs on after an ending (5.10.6); her judge does not. *Lean*: a power of sort `contest`, or a decision kind, counts after the ending for contests the ending did not reach; the core's word.
- **F3 (header) — misleads.** J-6 makes the authors bear unclear words, and the header gives `authors` no line: a person cannot see who bears them.
- **F4 (5.10.7, J-10).** A judge can bind the known parties toward a buyer, never the buyer: a decision against her reaches nothing (r-holder). That is the principle; an honest reader building an escrow would expect it to move her refund, and it cannot.
- **F5 (5.3.2's first sentence, now the companion's).** Without the core's line, "the authors bear the failure of the words" is this cMIP's own rule; another judge cMIP may drop it. *Lean*: as written: every judge cMIP of the launch set carries J-6.
