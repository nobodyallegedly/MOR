# DubLaw wave 4, C: the clock, for endings and deadlines — report

*Session W4-C, 29 November 2026. Author: Nobody, allegedly. Everything here is a proposal; nothing is decided. Marks: TRACED, COUNTED, INFERRED.*

The stint's wish (Nobody, allegedly, 26 November 2026): "We need to change the current wish to updating the core after the findings"

> **⚠ Agreements is not to be used bare.** (draft 26, §0) — "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it's always a cMIP" (Nobody, allegedly, 29 November 2026)

**Ground, checked.** Draft 26 at commit `6b058a9a` (PR 292): the file's SHA-256 is `58ad8a2f…eff3`, as the lead pinned it (13:01), and encoding 3 gives the tagged hash `c60cc43f…` for the same file (TRACED). The header, draft 1, at `96bd525e` (PR 433); v38 at `c894ab4c` (PR 373); the handover, the note of 28 November and the ledger on main at `aefafbd4`; the order and RULES on the Mac. Prior art: `cmips/cmip-anchoring-draft-8.md`, written for an older draft.

## What was written, file by file

All under `reports/dubsar/dublaw/wave-4/C/`:

- `cmip-ending-by-clock-draft-1.md`: K4, `condition`. One cMIP, three shapes as parameters: `notice` (a K7 kind, who may sign it, a period), `minimum_term` (a point, then signatures, k of named parties or every known party), `fixed_point`. Rules EC-1 to EC-9.
- `cmip-milestone-terms-draft-1.md`: met, missed (as shown, naming the keepers), unknown, from the delivery's own anchoring. Rules MT-1 to MT-9. Its section 3 is the finding on where it plugs in.
- `stand-ins/clock-and-anchoring.md`: the clock, its points, an anchoring, "now"; waits for §7's two clock lines.
- `stand-ins/declaration-form.md`: both cMIPs need a clock, no keeper; waits for Development.
- `stand-ins/kinds.md`: the notice, ending and delivery kinds; waits for K7 cMIPs.
- `stand-ins/verifier-inputs.md`: K2, K3, K9, forks, knots, given as inputs; waits for their cMIPs (W4-B, W4-D, W4-F).
- `vectors/ending-by-clock.json`, `vectors/milestone-terms.json`: acts in draft 26's field names, no bytes (encoding 3, open items 14, 15, 21), test names only.

Checkers, no dependency, each saying in its first lines that it is not a verifier of the core: `tools/dublaw/launch-set/ending-by-clock/check.js`, `tools/dublaw/launch-set/milestone-terms/check.js`.

## Vectors and the checkers' result (COUNTED)

```
node tools/dublaw/launch-set/ending-by-clock/check.js   → 33 cases, 33 match, 0 mismatch
node tools/dublaw/launch-set/milestone-terms/check.js   → 20 cases, 20 match, 0 mismatch
```

Ending by clock: rules EC-1 to EC-9 each covered; answer words valid, not valid, not shown, unchecked, invalid, fork. Milestone: MT-1 to MT-9; valid, not valid, not shown, unchecked, invalid. Neither cMIP gives **shown**. A mutated expected answer is caught (3 mismatches on one changed reason).

## Suite steps, pass or fail

| Step | Stand-in | Result |
|---|---|---|
| 1.8 | milestone terms | **pass** (MT-01, MT-04, MT-05); the arbitrator is not this cMIP's |
| 1.9i | ending by clock, notice | **pass**, with v38's "not yet met" read as **not valid**, as shown (F1) |
| 2.7 | ending by clock, fixed point | **pass** for the ending; the payment after the point is words of sale's |
| 3.7p | milestone terms, chained | **fails to fit**: a chain of three condition cMIPs for one question has no socket; "true" is no answer word of §3.6 (F3) |
| 3.9e | ending by clock, fixed point | **pass**, with one misfit: a release Statement cannot name a clock (F2) |
| 7.7b | ending by clock, minimum term | **pass**; the client's required showing of the term has no header line (H1) |
| 7.7c | (without the cMIP) | **pass**: unchecked, never ended, never in force by default |
| 7.7d | ending by clock, minimum term | **pass** for the label's ending; step 7.7's every-party condition is W4-B's |

## Friction and breaking (INFERRED, each with its lean)

1. **K4 produces only valid or not valid** (§6; 5.5.2(c)), while v38's stand-in line wants "met, not yet met, or not shown". *Lean*: not yet met is **not valid**, as shown, per clock; "not shown, not yet anchored" stays the verifier's word for provisional Terms (5.8.5) and for one unanchored act's own line. Another honest reader would answer **not shown** by analogy with 5.5.2(e). Seam with W4-B, which meets it for k of n.
2. **A Statement has no `clock` field** (§4.3), so "an act that names a clock is anchored to it" (5.8.5) cannot hold by a Statement's bytes; a notice or a release is anchored only by the clock's layer naming it. *Lean*: read it against its Terms' clock.
3. **No way to compose cMIPs** (§3.1 Task: "Every field of an act that names a cMIP is a task, and nothing else is"). A minimum term then W4-B's k of n, and v38 3.7p's chain of judgment, would name a cMIP in parameters, in no socket. *Lean*: share parameter shapes, never nest fingerprints; the minimum term is one cMIP.
4. **No task asks "was this deadline met?"** (§6). K1 is nearest (its output already carries time-bound parts on the Terms' clock, and its trust is "none"), but it is "What do these words say?", and its one socket makes the milestone cMIP the deal's whole reader. K7 (definition only), K3 (who may, never the Terms), K4 (only where missing ends the deal) fit worse. *Lean*: a K1 part, recorded as a finding.
5. **Acts made while the Terms are provisional** (5.8.5, "once anchored, they are read from their anchoring"): count from their own anchoring, or the Terms'? *Lean*: the later of the two.
6. **"The answers of the clock"** (§6, opening) are not said to include the clock's current point, which an ending "with no further act" needs. *Lean*: they do.
7. **No case for a cMIP's own unreadable parameters** (§4.4). *Lean*: the cMIP answers not valid every time; a client refuses to sign.
8. **Case 8 is open in encoding 3** (section 9, step 7.7): no checker gives it until a reading is chosen, so EC-1 and MT-1 rest on the grammar verifier reading a declaration whose form does not exist.
9. **Contradicting anchorings** (5.8.5) against the prior art's "earliest anchor" (draft 8, F178): two readers differ. *Lean*: draft 26's words, unchecked.
10. **Who says a kind ends the agreement**: the K7 cMIP (§6 K7) or the condition's parameters? *Lean*: the parameters name the kind they count.
11. **"A deadline missed" is an answer of absence** that 5.5.3's list does not name. *Lean*: read it as one.

**Where the header misleads or is silent** (header draft 1): H1, no line shows the period, the point or the deadline (A3: "Never what the conditions are"; parameters "which no line shows"), yet v38 7.7b has every client show the minimum term and its warning; H2, "anchored" is on the "No line" list, while an unanchored agreement counts for nothing; H3, A4 is "wherever present (proposal)", against his "clock is a must when clock is used in a condition"; H4, a milestone in `body` shows D3 as `Agreements K1`, which says nothing of a deadline.

## Stand-ins used

| Stand-in | Waits for |
|---|---|
| clock and anchoring | draft 26 §7, "How Terms name their clock"; "How an act is anchored to a clock" |
| declaration form | Development (§7, "How a cMIP declares what it needs") |
| notice, ending and delivery kinds | K7 cMIPs; Development's naming by spec hash (§2) |
| other tasks' answers as inputs | K2, K3, K9 cMIPs (W4-B, W4-D, W4-F); the MICS's rules on answering |

None rests on Money. None is folded into a cMIP's text.

## Questions

**For the MOR lead, one batch, each with our lean:**

1. Is a deadline's check a part of K1's output, or does it want a task of its own? *Lean*: K1 for now; a task only if a second case needs it.
2. May a K4 cMIP answer **not shown** (an ending not yet anchored), or only valid and not valid? *Lean*: only the two, "as shown"; v38's stand-in line brought along.
3. How does a Statement name a clock (§4.3 has no field)? *Lean*: through its Terms; no new field.
4. May a cMIP name another cMIP in its parameters (a minimum term composing k of n; v38 3.7p's chain)? *Lean*: no; then 3.7p is rewritten as one cMIP per question.
5. An act made while its Terms are provisional: counted from its own anchoring or from the Terms'? *Lean*: the later.
6. Should the header carry a line for an ending's or a deadline's point and period on the clock, and for "anchored"? *Lean*: yes, for the first, as a statement from the cMIP's parameters; the header's next session to say how.

**For Nobody, allegedly (one):** a clock ending fires with no further act: once the point passes, the agreement has ended, and nobody need sign. Is that what you meant by "anchoring to a clock for example" (28 November, 08:56)? *Lean*: yes, with a client's warning before signing.
