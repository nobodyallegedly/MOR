# The milestone terms, draft 1

Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.

*DubLaw, wave 4, session C, 29 November 2026. Author: Nobody, allegedly. A proposal for DubLaw's launch set; every choice is a proposal. Ground as in `cmip-ending-by-clock-draft-1.md`: draft 26 at `6b058a9a` (SHA-256 `58ad8a2f…eff3`, checked), header draft 1 at `96bd525e`, v38 at `c894ab4c`. Marks: TRACED, COUNTED, INFERRED.*

> **⚠ Agreements is not to be used bare.** (draft 26, §0)
>
> "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it's always a cMIP" (Nobody, allegedly, 29 November 2026)
>
> This cMIP is built on a draft, and **draft 26 gives it no task of its own** (section 3). The clock, the anchoring and the declaration's form are stand-ins.

## 1. In plain words

A deal says: "the cut is delivered by block 800". Was it? This cMIP answers **met** if a delivery, signed in the right name, is anchored to the deal's own clock at or before the deadline; **missed** if the deadline has passed and no such delivery is among the acts held, which is never a proof that none exists; and otherwise **unknown**, with the reason. Who is right in a dispute is an arbitrator's, not this cMIP's.

## 2. The warning, again, where it bites

"Missed" is "missed **as far as the acts at these keepers show**" (5.5.3, his "As far as I can see is the honest answer", TRACED). A client MUST NOT show it as a proof of absence.

## 3. The task it plugs into: a finding

**No task of draft 26 §6 has the question "was this deadline met?".** We do not invent one. The candidates, read against §6's rows (TRACED), with our lean (INFERRED):

| Candidate | Its one question (§6) | Fit |
|---|---|---|
| **K1, Body**, a part of its output | "What do these words say?"; produces "any parts for machines that other cMIPs and these grammar rules read: among them whether what a filling gave still applies, with its ground, on the clock its Terms name" | **nearest.** The deadline is in the words; K1 already gives time-bound parts, on the Terms' clock, for others to read; its trust, "none: format only", fits an answer anyone recomputes from anchorings. Misfit: met or missed is computed from later acts, beyond what the words say; and the `body` socket holds one cMIP, so this one must *be* the body's reader, and cannot sit beside a deal's own words cMIP |
| **K7, Kind** | "What does a Statement of this kind state, and which cMIPs read it?" | the **delivery** is a K7 kind (what it states); whether it came in time is not: K7's trust is "definition only" |
| **K3, Power** | "Does this act … count in the parties' names: was it made by those who may?" | who may deliver, yes; whether in time, no; and "It never answers about the Terms themselves" |
| **K4, Ending condition** | "Is the agreement ended by these acts?" | only where missing a deadline ends the deal; v38 1.8 and 3.7p do not end it |
| none | | honest, but then no verifier asks it, and 3.7p's chain has no socket to stand in |

**Lean: a part of K1's output**, the cMIP named in `body`'s socket, and in the vectors it sits there. The question for the MOR lead is whether a check of a deadline is a K1 part or wants a task of its own (section 13, F1).

## 4. Parameters

| Parameter | Type | Meaning |
|---|---|---|
| `milestone` | text, for people | the milestone's name in the words; no rule reads it |
| `deadline` | a point (stand-in form) | on the clock the Terms name; "by the deadline" is at it or before (proposal) |
| `delivery_kind` | fingerprint of a K7 cMIP | which Statement is a delivery (stand-in, `stand-ins/kinds.md`) |
| `by` | list of positions in `parties` | whose delivery counts: parties named as signers |
| `clock` | identifier, optional | where present, MUST be the Terms' `clock` |

## 5. Accepts and produces

As K1's row: the Text act `body` names (5.2.2); like every cMIP, its parameters, the acts held and the answers of the clock the Terms name (§6, opening). **Beyond the row, it needs**: the Statements of `delivery_kind` made within the agreement; whether each is at the stated where (K9), a tip of a standing fork (5.12.3), or made under a power that answers valid (K3); and the clock's current point (stand-ins/verifier-inputs.md). It produces, for one milestone: **valid** (met), **not valid** (missed), or **not shown** (unknown, with the reason), with its ground: the delivery and its anchoring, or a time per clock.

## 6. What it declares it needs

**A clock**: Terms that name it MUST state a `clock` (5.8.6). No keeper; where keepers are named, "missed" names them. In plain words in `stand-ins/declaration-form.md`, "stand-in: declaration form, waits for Development".

## 7. The rules a verifier applies under it

COUNTED: 20 cases, each rule and answer word covered.

- **MT-1 (MUST)** Terms naming this cMIP and stating no clock are **invalid** (5.8.6, "a cMIP they name, in any socket"; §4.4 case 8, being a condition in time); keepers and no clock, likewise ("a keeper is not a clock").
- **MT-2 (MUST)** Parameters naming another clock than the Terms' make them **invalid** (case 8).
- **MT-3 (MUST)** Parameters it cannot read: **not valid**, "parameters unreadable", every time (proposal, as EC-3).
- **MT-4 (MUST)** As EC-4 (5.8.5): Terms not anchored, **not shown**, "not yet anchored"; no clock answer, or two contradicting anchorings of one act it reads, **unchecked**; only the Terms' clock is read; a reader's own anchoring gives only that reader's answer, labelled.
- **MT-5 (MUST)** A delivery counts where it is a Statement of `delivery_kind` within the agreement, in the name of a party `by` lists (its signer's own, or `for` that party under a power answered valid, 5.6.1), at the stated where (5.8.2), not a tip of a standing fork (5.12.3). A keeper it needs unreachable: **unchecked** (5.8.3).
- **MT-6 (MUST) Met.** A counted delivery anchored to the Terms' clock at a point at or before `deadline`: **valid**, naming this cMIP, **per clock**, label "met".
- **MT-7 (MUST) Missed.** The clock's current point is past `deadline`, and no counted delivery is anchored by it: **not valid**, **as shown**, naming the keepers it rests on, **per clock**, label "missed" (5.5.3, answers of absence). A delivery signed and never anchored is shown "not shown as before the deadline: not yet anchored"; one anchored after it, "anchored after the deadline". It MUST NOT be given as proven absent.
- **MT-8 (MUST) Unknown.** The deadline not passed, no delivery anchored by it: **not shown**, per clock, reason "deadline not passed", label "unknown".
- **MT-9 (MUST)** Without this cMIP, **unchecked** (§6, opening), and a client does not pass the question on (v38 3.7p).
- **SHOULD.** A client SHOULD show the deadline on the clock the Terms name, beside the words, and check that the words state the same deadline as the parameters ("Tools that verify that text and agreement state the same thing will be needed", ledger, 26 November).
- **MAY.** A verifier MAY show a reader's own anchoring, labelled.

Answer words: **valid**, **not valid**, **not shown**, **unchecked**, **invalid** (the last the verifier's, 5.8.6). v38's met, missed and unknown are labels beside them. COUNTED.

## 8. What it never does

- **Who signed**: a delivery counts only in a name 5.6.1 gives; a filling's holder or a party `by` does not list delivers nothing.
- **What names what**: it orders no act against another; each delivery is placed against the deadline by its own anchoring only (5.13.3).
- **A fork**: a delivery that is a tip of a standing fork counts for nothing; no tip is chosen.
- **The stated where**: an act not at the keepers named is left out, and "missed" names the keepers it rests on.
- **An anchoring**: only the Terms' clock; never a keeper's order (v38 1.8: "no keeper's order is read").
- **The unknown party's protection**: it answers nothing about a filling, and nothing it answers reaches one (5.10.6).

## 9. The header lines

**D1** (`in body`), **D3** (proposal: `Agreements K1`), **D4**; **A4** `clock`; **A7**; **C4** `text`, the words; for a delivery, **C3** and **C5**. **Lacking** (INFERRED): the deadline itself, which is a parameter, and "no line shows" parameters (A7's note); and the milestone in the words is shown only by the words. Where this cMIP sits in `body`, D3 would say K1, which tells a person nothing of a deadline: the header misleads by omission.

## 10. Stand-ins

As the ending by clock: `stand-ins/clock-and-anchoring.md` (§7's two clock lines), `stand-ins/declaration-form.md` (Development), `stand-ins/kinds.md` (the delivery kind, K7), `stand-ins/verifier-inputs.md` (K3, K9, forks).

## 11. Vectors

`vectors/milestone-terms.json`: 20 cases; no bytes (encoding 3, open items 14, 15, 21); test names only. Checker `tools/dublaw/launch-set/milestone-terms/check.js`: 20 match, 0 mismatch. COUNTED.

## 12. Suite steps

| v38 step | With this cMIP | Result |
|---|---|---|
| 1.8, one party misses a deadline | MT-01 (the other party's delivery, anchored before: met); MT-05 (the first party's delivery at neither keeper left: missed, as shown, naming the two keepers); MT-04 (signed, never anchored: missed) | **pass.** The arbitrator's decision is not this cMIP's; "given the milestone's keys" is Envelopes', not here |
| 3.7p, a chain of judgment | MT-14 (a client without the first cMIP: unchecked, not passed down); MT-06 ("unknown") | **does not fit.** The step names "a second and a third condition cMIP that take over … when it answers unknown": three cMIPs in a chain, in one agreement, with no socket for the second and third (F2); and the first answers "unknown" where this one answers **not shown**, while the second answers "true", a word draft 26 does not have (§3.6). Runs only as one cMIP per question; the chain itself fails |

## 13. Friction and breaking

INFERRED, each with its rule and lean.

- **F1 (§6).** No task asks "was this deadline met"; K1 is nearest and misfits (section 3). *Lean*: a K1 part for now; ask the MOR lead whether a deadline check wants its own task.
- **F2 (§3.1 Task, "One cMIP per socket"; v38 3.7p).** A chain of judgment needs several cMIPs for one question, in order; draft 26 has one socket per question and no way to name a fallback. *Lean*: one cMIP whose parameters encode the order of its own rules, never other cMIPs; or the chain is a K3 power of the arbitrator's. v38 3.7p to be rewritten.
- **F3 (K1 socket, one cMIP).** Putting this in `body` makes it the deal's whole reader. Two honest readers differ: one puts it in `body`, one in a K7 kind's cMIP. *Lean*: as F1.
- **F4 (5.5.3).** "Answers of absence" lists three; "a deadline missed" is not among them, though it is one. *Lean*: read it as one; bring v38 1.8's quotation along.
- **F5 (5.8.5).** As EC's F2 and F4: a delivery Statement has no `clock` field; an act made while the Terms were provisional.
- **F6 (header).** No line shows the deadline (section 9).
