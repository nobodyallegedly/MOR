# Disclosure, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

*DubLaw, wave 4, session H, 29 November 2026. Author: Nobody, allegedly. A proposal: nothing in it is chosen. Marks: TRACED, COUNTED, INFERRED.*

> **Warning. Agreements is not to be used bare.** (draft 26, §0)
>
> His words (`docs/decisions.md`, 28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> This cMIP answers the report's cMIP question 4 in part: whose consent lets a report be read beyond its leg, and how an outvoted member's consent reads. Whether a reader may in fact read is not its answer: that gate is the MICS's.

## 1. The task it plugs into

- **Main task**: K3, Power (draft 26, §6). TRACED.
- **Socket**: Terms, an entry of `powers` whose sort is this cMIP's fingerprint (a K7 kind, §4.2 `powers`), its socket naming this cMIP.
- **Its one question** (§6, quoted): "Does this act, of the kind this power's sort names, count in the parties' names: was it made by those who may?"
- **Second task, named as such**: K7, Kind: a Statement whose `kind` names this cMIP is a **disclosure**. The same cMIP fills both sockets, "asked each socket's question apart" (§3.1, **cMIP**). K3 is the main one.

**Why a power, and why not a data socket** (INFERRED). K8, the data task, left Agreements (the companion's item 191; his "If it is truly the same thing twice, it is not required."), and the MICS's block that is to hold it is not written. What remains in draft 26 is who signed: a consent is an act, and an act counts in a group's name only under a power (5.6.1(b)). So consent is a Statement of a kind, and the group's rule for it is a power of that kind's sort. The question "may this reader read it" has no socket (`findings.md`, F4).

**In plain words.** The band agrees in its Terms that a majority of its members may let a reader see a report of one of its legs. A disclosure signed by enough members counts in every member's name, the one who voted no included. A buyer's data is different: no majority of others can disclose it; only she can.

## 2. Parameters

The power's socket (proposal):

| Entry | Type | Meaning |
|---|---|---|
| `rule` | `every`, `majority` or `k_of_n` | how many members' disclosures make one count in the group's name |
| `k` | a number | for `k_of_n` |
| `members` | positions among `parties`, from 0; may be left out | the parties counted, each named as a signer; left out: every party named as a signer |

The kind's `content`: `readers`, a list of identities, the readers the disclosure is for. The reports it discloses are named in `relies_on` (DS-1).

## 3. Accepts and produces

**Accepts** (§6's K3 row, TRACED): "the Terms that give the power; the act asked about (a Statement of that kind)". **Needs more, named** (INFERRED): the other disclosures held for the same reports and readers; which signers hold fillings (K5); whether the Terms were complete and not ended when the act was made (5.6.1(b), 5.6.4).

**Produces**: K3's "yes or no", given as **valid** or **not valid**, **as shown** (it counts signatures among the acts held), naming "disclosure, draft 1"; and, for one person and one report, **consent**: **valid**, **not valid** or **unchecked**; and, for one report, **beyond its leg**: valid only where every side asked consents.

## 4. What it declares it needs

In plain words (`stand-ins/declaration-form.md`): **no clock, no keeper.** Beyond §6's K3 row: K5's answers, and the completion's and the ending's answers for the Terms that give the power.

## 5. The rules a verifier applies under it

A fork is answered first, **fork** (5.7.2); a tip counts toward nothing (5.12.3).

- **DS-1** (MUST, K7) A disclosure names each report it discloses in `relies_on` (5.13.1, 5.13.2). One that names none there: **not valid**.
- **DS-2** (MUST, K3) A disclosure made `for` an agreement and `under` its own Terms (5.1.2) counts in its parties' names where disclosures of the same reports to the same readers, `for` and `under` the same, are held from members enough for `rule`: **valid**, as shown; otherwise **not valid**, as shown. No power of this sort in those Terms, Terms not complete, or the act made after they ended: **not valid**, naming 5.6.1(b) or 5.6.4; Terms not held, or this cMIP lacking: **unchecked**.
- **DS-3** (MUST) A member is a party named as a signer. A signer whose only place is a filling is never one, and a disclosure of theirs counts toward no rule: "An assent that fills an unknown party's spot gives no power" (5.6.1(b)).
- **DS-4** (MUST) A known party consents by a disclosure in their own name (5.6.1(a)), or through a disclosure DS-2 answers valid, the outvoted among them: "a verifier reads a member who was outvoted as that rule says, and MUST NOT answer, beyond it, whether that member agreed" (the companion's item 165, 5.11.6, as it left). The answer names the power, and whether the member signed one of the acts; nothing more.
- **DS-5** (MUST) A filling's holder consents only by a disclosure of their own (5.6.1(a)), or one made for them under a power they gave in an act of their own (5.10.7). A disclosure the members' power makes never reaches them: **not valid**, as shown.
- **DS-6** (MUST) A report that carries the data of several sides (the two sides of a leg) is read beyond its leg only where each side asked consents (the companion's item 164, 5.11.5: "only where every one asked answers yes"): **valid**, as shown; one not: **not valid**; one unchecked: **unchecked**.
- **DS-7** (MUST) No act consenting: **not valid**, as shown; a later one may exist (5.5.3, answers of absence).
- **DS-8** (MUST) It never answers whether a reader may read: **unchecked**, naming the MICS (`stand-ins/data-path-gate.md`).
- **DS-9** (MUST) A Statement of another kind is no disclosure: **not valid**.

## 6. What it never does

- **Who signed**: a disclosure counts in a name only through the signer's own act or a power that name gave (DS-4, DS-5).
- **What names what**: it discloses only what `relies_on` names (DS-1).
- **A fork**: answered first; tips count toward no rule.
- **The stated where**: disclosures are acts of the agreement, counted only at the where (5.8.2).
- **An anchoring**: it reads no time; "made after the ending" is 5.6.4's, from knots or the Terms' clock.
- **The unknown party's protection**: no majority of known parties reaches a buyer's data (DS-5).

## 7. The header lines a client shows

On the Terms: the power's **D1** (`in powers`), **D3** (`Agreements K3`, `Agreements K7`), **D4**. On a disclosure: **C2**, **C3** (`under` and this cMIP), **C4**, **C5** (`terms`, `relies_on`), **A2** (`for`). **The header lacks** (INFERRED): a line for the readers; for the power's rule and `k` (parameters, which "no line shows", A7); for whose data a report carries.

## 8. Stand-ins

- `stand-ins/data-path-gate.md` (waits for the MICS's report block, with K8).
- `stand-ins/report-block.md` (the report disclosed: waits for the MICS).
- `stand-ins/declaration-form.md` (waits for Development).

## 9. Vectors

`vectors/disclosure.json`, 30 cases, run by `tools/dublaw/launch-set/disclosure/check.mjs`: every rule DS-1 to DS-9, 5.1.2, 5.6.1(b), 5.6.4 and the fork beneath; every answer word it gives (valid, not valid, unchecked, fork; "as shown"). No bytes. COUNTED.

## 10. Suite steps

No v38 step or stand-in discloses a report beyond its leg (TRACED: no step names a data cMIP, `suite-walk.md`). The one component line, "Legs, calls, data, the buyer's leg, the contest (§5.11)", cites a section that left.

## 11. Friction and breaking

INFERRED, each with its rule and lean.

- **DS-F1 (§4.2 `powers`) — two builders would differ.** "A power whose sort is a K7 kind is for every Statement whose kind names that cMIP, whatever parameters that Statement's kind carries." A builder who puts the leg report and the disclosure in one K7 cMIP with a parameter cannot give a power for one and not the other. *Lean*: one form per K7 cMIP, as here.
- **DS-F2 (5.6.1(b), 5.10.7) — consistent.** The core protects the buyer's data from the members' majority without a word about data. Noted, not a question.
- **DS-F3 (no socket).** Consent can be built; reading cannot: no task asks "may this reader read" (F4). *Lean*: the MICS's block, as the ledger has it.
