# The ending by clock, draft 1

Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.

*DubLaw, wave 4, session C, 29 November 2026. Author: Nobody, allegedly. A proposal for DubLaw's launch set: every choice here is a proposal, marked so where draft 26 does not make it. Ground: draft 26 at commit `6b058a9a` (PR 292; the file's SHA-256 `58ad8a2f…eff3`, checked), encoding 3 and the companion at the same commit; the header, draft 1, at `96bd525e` (PR 433); the freeze test suite v38 at `c894ab4c` (PR 373). Marks: TRACED (to a rule, a line, a step), COUNTED (by the checker), INFERRED (ours).*

> **⚠ Agreements is not to be used bare.** (draft 26, §0)
>
> "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it's always a cMIP" (Nobody, allegedly, 29 November 2026)
>
> This cMIP is built on a draft. Money and Development keep moving; the clock, the anchoring and the form of a declaration are stand-ins (section 10).

## 1. In plain words

Some agreements end by time, not by a fresh round of signatures: three months after one side gives notice; not before a set date, and after it whenever one side says so; or on a fixed date, full stop. This cMIP is the one ending condition for those three shapes. It reads time only from the clock the Terms themselves name, and only from each act's own anchoring to that clock. Where an act is not anchored, it says so, and counts nothing from it.

## 2. The warning, again, where it bites

A clock ending fires **with no further act**: once the clock passes the point, the agreement is ended, whether or not anyone remembers (v38 1.9i, the MOR lead's reading B15, TRACED). A party who signs Terms naming this cMIP agrees to that in advance.

## 3. The task it plugs into

- **Task K4, Ending condition.** Socket: Terms, `condition`. Its one question (§6): **"Is the agreement ended by these acts?"** One cMIP, one task, one socket. TRACED.
- The minimum term counts signatures after its point. It does so itself, with parameters shaped like W4-B's "k of n" and "every known party" (prompt W4-B), and **does not name W4-B's cMIP inside its parameters**: a cMIP named in a parameter would be a cMIP in no socket, and §3.1 says "Every field of an act that names a cMIP is a task, and nothing else is". So the minimum term is one cMIP, not two, and composes with W4-B's by sharing its parameter shapes, not by nesting. (proposal; INFERRED; friction F3)

## 4. Parameters

Written `[cmip, params]` (encoding 3, E7); `params` is read by this cMIP only (§4). The words "point", "period" and "clock" are draft 26's (§3.4, 5.8.5); a **point** is a place on the clock the Terms name, in the stand-in's form (stand-ins/clock-and-anchoring.md).

| Parameter | Type | Meaning |
|---|---|---|
| `shape` | one of `notice`, `minimum_term`, `fixed_point` | which of the three endings |
| `clock` | identifier (of a clock), optional | the clock it reads; where present it MUST be the Terms' `clock` (EC-2). Absent: the Terms' `clock` |
| **notice** `notice_kind` | fingerprint of a K7 cMIP | which act is the notice: a Statement made within the agreement whose `kind` names this K7 cMIP (stand-in, section 10) |
| **notice** `notice_by` | `known_parties`, or a list of positions in `parties` | who may sign it, in whose name it must count: any known party named as a signer, or those at the positions listed |
| **notice** `period` | a count of the clock's points | how long, on the clock, after the notice's anchoring |
| **minimum_term** `point` | a point | the point before which no ending is met |
| **minimum_term** `ending_kind` | fingerprint of a K7 cMIP | the Statement kind that ends it after the point (a closing pointer's assents also count, 5.5.4) |
| **minimum_term** `after.who` | `known_parties`, or a list of positions | whose signatures end it after the point |
| **minimum_term** `after.k` | a whole number, optional | how many of `after.who`; absent: all of them |
| **fixed_point** `point` | a point | the point at which it ends |

"Before the point" is a point lower than it; "from the point on" is at it or after (proposal; the prior-art anchoring cMIP, draft 8, read two anchors in one block as "before or at", INFERRED).

## 5. Accepts and produces

As §6's K4 row (TRACED): it accepts the Terms that name it and the acts that would end the agreement, with the signatures counted on them (5.5.2(a)); like every cMIP, its parameters, the acts held and **the answers of the clock the Terms name** (§6, opening). It produces **valid** or **not valid**, with its ground: an act, or a time per the clock the Terms name (5.5.2(c)). It is never asked about a filling (5.10.6).

**More it needs, named** (stand-ins/verifier-inputs.md): whether each act is at the stated where (K9's output, 5.8.2–5.8.3); which acts are tips of a standing fork (5.12.3); whether a power's K3 answers valid for an act made `for` a party (5.6.1(b)); whether Terms carrying a closing pointer are complete (K2, 5.4.1, 5.5.4); and, from the clock's layer, the clock's **current point** ("now"), which §6 gives as "the answers of the clock" without saying they include one. INFERRED; friction F5.

## 6. What it declares it needs

**A clock**: the Terms that name it MUST state a `clock` (5.8.6). It needs no keeper; where keepers are named, its "as shown" answers name them. The form of the declaration is Development's and not written (§7): stated in plain words in stand-ins/declaration-form.md, labelled "stand-in: declaration form, waits for Development".

## 7. The rules a verifier applies under it

Every answer below names this cMIP (`cmip:test-ending-by-clock-draft-1` in the vectors) or the grammar rule, with its reason. COUNTED: 33 cases, each rule and each answer word covered.

- **EC-1 (MUST) A clock is needed.** Terms that name this cMIP in `condition` and state no `clock` are **invalid** (5.8.6; §4.4, case 8), reason "no clock stated"; Terms naming keepers and no clock likewise, reason "a keeper is not a clock" (5.8.6). TRACED.
- **EC-2 (MUST) Only their clock.** Parameters that name a clock other than the Terms' make the Terms **invalid** (§4.4, case 8: "or another clock than theirs"). TRACED.
- **EC-3 (MUST) Parameters it cannot read.** Where `params` is not one of the three shapes, well formed, the answer is **not valid**, naming this cMIP, ground "parameters unreadable": never valid, every time (proposal: draft 26 has no case for a cMIP's own unreadable parameters; friction F6). A client MUST NOT sign such Terms (client conformance, proposal).
- **EC-4 (MUST) The clock's answers, and anchoring** (5.8.5). (a) Terms that state a clock and whose own anchoring is not shown are provisional: the verifier answers **not shown**, reason "not yet anchored", and asks this cMIP nothing, since nothing counts under them. (b) Where the verifier holds no answer of the clock, **unchecked**. (c) Where it holds two anchorings of one act on the clock that give different points, **unchecked**, reason "anchorings contradict" (5.8.5: "holds two that contradict each other"). (d) Only anchorings to the Terms' clock are read. An anchoring of the reader's own choosing MAY give an answer, labelled "per anchoring X, the reader's, not the Terms'", and never the Terms' own (5.8.5, 5.8.6). TRACED.
- **EC-5 (MUST) Which acts it reads.** Statements made within the agreement (`terms` naming its root) of the kind its parameters name, and Terms carrying a closing pointer naming it with their assents (5.5.4). It leaves out, and says so: an act not at the stated where (5.8.2); a tip of a standing fork and what is built on it (5.12.3). Where a keeper an act needs cannot be reached, **unchecked** (5.8.3). TRACED.
- **EC-6 (MUST) The notice.** A notice counts where it is a Statement of `notice_kind`, counting in the name of a party `notice_by` allows (in its signer's own name, or `for` a party under a power whose K3 answers valid, 5.6.1), and is anchored to the Terms' clock. A notice from a filling's holder, or from anyone else who is no known party, counts for nothing (5.10.6, 5.6.1(c)). (b) The period runs from the notice's anchoring, or from the Terms' anchoring where that is later (proposal: nothing counts under provisional Terms; friction F4). With several notices, the earliest start counts. **Valid** where the clock's current point is at or after start plus `period`, ground "period passed", **as shown, per clock**. **Not valid**, as shown, per clock, naming the keepers, where the period has not passed, or no notice is anchored; a notice signed and not anchored is shown "not shown as anchored: not yet anchored". TRACED to v38 1.9i; the form INFERRED.
- **EC-7 (MUST) The fixed point.** **Valid**, **per clock**, ground "point reached", where the clock's current point is at or after `point`; otherwise **not valid**, per clock, "point not reached". It reads no act but the Terms' anchoring. TRACED to v38 2.7 and 3.9e.
- **EC-8 (MUST) The minimum term.** No ending is met by acts anchored before `point`. After it, the agreement is ended where the signatures `after` asks are counted on a set of acts that would end it: Statements of `ending_kind`, or one Terms act carrying a closing pointer, complete, with its assents (5.5.4); each signature counted in its party's name (5.6.1) and anchored to the Terms' clock from the point on. **Valid**, as shown, per clock. **Not valid**, as shown, per clock, naming the keepers, with the reason: "ending anchored before the point", "ending not yet anchored" (the act shown "not shown as after the point: not yet anchored"), or "signatures lacking". A known party's lacking signature may exist: the answer is "as shown" and may change (5.5.2(c)). Two sets that each meet it, neither shown after the other, are a **fork** (5.5.5), answered by the verifier and not chosen between. TRACED to v38 7.7b, 7.7d.
- **EC-9 (MUST) Without this cMIP**, whether the agreement is ended is **unchecked**, and every answer resting on it (5.5.2(g)); never ended, never "not ended by default". TRACED to v38 7.7c.
- **SHOULD.** A client SHOULD show, before signing, the shape, its period or point **on the clock the Terms name**, and that a clock ending fires with no further act (v38 7.7b, conformance). The header has no line for it (section 9).
- **MAY.** A verifier MAY show a reader's own anchoring beside the Terms' answer, labelled as EC-4(d) says.

Answer words it gives: **valid**, **not valid**, **not shown**, **unchecked**, **invalid**, and **fork** (the last two the verifier's, under 5.8.6 and 5.5.5). It never gives **shown**. Qualifiers: **per clock** always; **as shown** wherever it counts signed acts. COUNTED.

## 8. What it never does

- **Who signed** (§5.1, §5.4, §5.6, §5.7): it counts a notice or an ending only in a name 5.6.1 gives; it never counts a filling's holder or a stranger.
- **What names what** (§5.13): it orders no act against another by time; time places acts only against the point, by each act's own anchoring (5.13.3).
- **A fork** (§5.12): a tip of a standing fork is left out; two endings are a fork, never chosen.
- **The stated where** (§5.8): an act not at the keepers named counts for nothing; "not valid" names the keepers it rests on.
- **An anchoring** (§5.8): it reads only the Terms' clock and each act's own anchoring; a reader's anchoring is only that reader's.
- **The unknown party's protection** (§5.10, 5.5.3): it is never asked about a filling; an ending by clock ends the agreement, not a filling, and the agreement is not dissolved while a filling still applies (K1's answer, W4-E's open-obligation check).

## 9. The header lines a client shows for it

By header draft 1's line ids (TRACED): **A3** `ending: conditions exist under` and this cMIP's `mspec`; **A4** `clock` (its form the clock's layer's); **D1, D3, D4** for this cMIP (D3 `Agreements K4`); **A7** where keepers are named; for a notice or an ending Statement, **C3** (`under` and the K7 cMIP) and **C5** (`terms`).

**Lines a person needs that the header lacks** (INFERRED): (H1) the shape and its **period or point**: A3 says "Never what the conditions are", yet v38 7.7b has every client show "the minimum term on the clock, and a warning that no ending is met before it", and no line carries the bytes for it; (H2) whether the Terms are **anchored**: the header's "No line" list excludes "anchored", while 5.8.5 makes an unanchored agreement count for nothing; (H3) A4 is "wherever present (proposal)", while his line (header ledger, "The clock") is "clock is a must when clock is used in a condition".

## 10. Stand-ins

Each in its own file under `stand-ins/`, never folded into this text:

- `clock-and-anchoring.md` — **stand-in: clock and anchoring**, waits for draft 26 §7, "How Terms name their clock" and "How an act is anchored to a clock".
- `declaration-form.md` — **stand-in: declaration form, waits for Development** (§7, "How a cMIP declares what it needs").
- `kinds.md` — **stand-in: notice, ending and delivery kinds (K7)**, waits for K7 cMIPs and for Development's naming by spec hash (§2).
- `verifier-inputs.md` — **stand-in: other tasks' answers given as inputs** (K2, K3, K9, forks), waits for their cMIPs (W4-B, W4-D, W4-F) and the MICS's rules on how a reader answers.

## 11. Vectors

`vectors/ending-by-clock.json`: 33 cases, acts in draft 26's field names, the question K4's, the expected answer with its words, qualifiers, keepers and rule. No bytes (encoding 3, open items 14, 15, 21; the clock's identifier the layer's). Test names only. Checker: `tools/dublaw/launch-set/ending-by-clock/check.js`: 33 match, 0 mismatch. COUNTED.

## 12. Suite steps

| v38 step | With this cMIP in `condition` | Result |
|---|---|---|
| 1.9i, a deal that ends by notice | shape `notice`; EC-12 (passed), EC-13 (not passed, as shown naming the keepers), EC-14 (notice not anchored, waits), EC-08 (Terms provisional), EC-04 (no clock: refused) | **pass**, with two misfits: v38's "not yet met" is draft 26's **not valid**, as shown, and its "waits, not shown" for an unanchored notice is the notice's own line, the ending being **not valid** (F1); "refused in every client" is **invalid** for the verifier (5.8.6), a client's refusal being conformance |
| 2.7, a release to the public domain at a point | shape `fixed_point`; EC-01, EC-02 | **pass** for the ending; the payment after the point is `stand-in: words of sale`'s, not this cMIP's |
| 3.9e, a timed release | shape `fixed_point` in the ownership agreement's `condition`; EC-01, EC-02, EC-04, EC-08 | **pass**, with one misfit: the step anchors the *release*, but the point is the ownership agreement's; where the release is a Statement, draft 26 gives it no `clock` field (§4.3), so "the release names the clock" can only mean its Terms do (F2) |
| 7.7b, a minimum term not yet met | shape `minimum_term`, `after.who` [group, label], k 1; EC-24, EC-25, EC-26, EC-08 | **pass**; the client's showing of the term fails for want of a header line (H1) |
| 7.7c, a reader without the cMIP | EC-11 | **pass**: unchecked, never ended, never in force by default |
| 7.7d, a partner leaving | EC-27, EC-28 | **pass**; the third sentence (step 7.7's every-party condition) is W4-B's, not this cMIP's |

## 13. Friction and breaking

Each INFERRED, with its rule and our lean.

- **F1 (§6 K4, 5.5.2(c), v38's stand-in line).** K4 produces only valid or not valid; v38 has the stand-in answer "met, not yet met, or not shown". *Lean*: "not yet met" is **not valid**, as shown, per clock; "not shown, not yet anchored" is the verifier's word for provisional Terms (5.8.5) or the line of one act; v38 brought along. Another honest reader would answer **not shown** for an unanchored ending by analogy with 5.5.2(e) ("never not valid: the missing act may exist"). W4-B meets the same question for k-of-n.
- **F2 (§4.3, 5.8.5, the ledger's "An act that names a clock is anchored to it").** A Statement has no `clock` field, so no Statement "names a clock" by its bytes; "anchored" must then come from the clock's layer naming the act. *Lean*: a Statement is read against its Terms' clock; ask whether a Statement may name one.
- **F3 (§3.1, Task; v38 3.7p).** A cMIP composing another (a minimum term then W4-B's k of n; v38's chain of three condition cMIPs) has nowhere to name it: one socket, one cMIP, and a cMIP in parameters is no task. *Lean*: share shapes, not fingerprints; a question for the lead.
- **F4 (5.8.5, "once anchored, they are read from their anchoring").** Unclear whether an act made while its Terms were provisional counts from its own anchoring or from theirs. *Lean*: from the later.
- **F5 (§6, opening).** "the answers of the clock" is not said to include the clock's current point, which a clock ending needs with no further act. *Lean*: it does; the clock's layer gives it.
- **F6 (§4.4).** No case for a cMIP's own parameters it cannot read. *Lean*: the cMIP's answer, not valid; a client refuses to sign.
- **F7 (encoding 3, section 9, step 7.7).** Case 8 is "open": the checker gives no case 8 until (a) or (b) is chosen, so EC-1 and EC-2 rest on the grammar verifier reading this cMIP's declaration.
- **F8 (5.5.2, K7).** Who says a Statement kind ends the agreement: the K7 cMIP (§6, K7 "whether a Statement of this kind ends the agreement") or the condition's parameters? *Lean*: the parameters name the kind they count; a K7 cMIP that says otherwise is a client's warning.
