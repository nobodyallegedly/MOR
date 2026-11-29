# DubLaw wave 4, F: the resolver for forks: report

*Session W4-F, 29 November 2026, for the DubLaw window. Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core. "Agreements is not to be used bare." Marks: TRACED, COUNTED (by the checker, rerunnable), INFERRED. Every choice here is a proposal.*

**Ground read at the pinned commits**: draft 26, encoding 3, companion and report at `6b058a9a` (PR 292); the file's SHA-256 `58ad8a2f…eff3` matches the lead's pin and encoding 3's E2 line, beside `SPEC_DRAFT_26` `c60cc43f…` (not recomputed here: no core library run) (COUNTED, `shasum`). Header draft 1 and companion at `96bd525e` (PR 433). v38 at `c894ab4c` (PR 373). On main: the handover, the note of 28 November, the ledger. On the Mac: the lead's order and RULES.

## What I wrote

- `fork-resolver-draft-1.md`: the cMIP, in the wave's form (title, warning box, then items 3 to 13). **One cMIP, three shapes** (`named`, `k_of_n`, `computed`), for K3, an entry of `powers` of sort `resolves`; nine rules FR-1 to FR-9; how a verifier answers around it; what it never does; header lines; the four v38 steps; the settling act of 1.7a against 5.12.4; friction and breaking.
- `vectors/fork-resolver-vectors.json`: 67 cases on 11 bases, in draft 26's field names, no bytes (encoding 3's open items 14, 15, 21 said in the file), made-up test names.
- `stand-ins/`: ten files, one per stand-in (below).
- `tools/dublaw/launch-set/fork-resolver/check.mjs`: one Node script, no dependency; its first lines say it is not a verifier of the core. It applies FR-1 to FR-9 inside a small frame of draft 26's fork rules and prints each case.

## The vectors and the checker (COUNTED)

`node tools/dublaw/launch-set/fork-resolver/check.mjs`: **67 of 67 cases match**. Answer words given: fork 14, not shown 16, not valid 11, valid 11, shown 9, unchecked 4, invalid 2. Qualifiers: as shown 18, by default 5, per clock 3, disputed 1. cMIP rules reached: FR-1 to FR-9, each at least once (FR-5 eight times). Draft 26 rules the cases name: 25, among them 5.4.5, 5.5.5, 5.6.1(b), 5.6.4, 5.7.1, 5.7.2, 5.12.2 to 5.12.9 (5.12.7 is no longer draft 26's), 5.13.3, 5.8.2, 5.8.5, 5.8.6. A deliberately wrong copy of the vectors (two answers flipped) gives 65 of 67, so the checker does catch a mismatch.

## Suite steps (reasoned, the fork part also as vectors)

| Step | Result |
|---|---|
| 1.7a | **Pass** for the fork and its settling (F01–F08, F12, F60). **Does not fit**: "the ownership agreement's own rule" as a second route to settle; "reports it in force". The purchase and split parts wait for `stand-in: waterfall split` and Money: not run. |
| 3.3 | **Pass** (F01, F05–F06; ordered by a knot, F64–F65). "That signer's own line" is read as knots, the layer below's `prev` among them, since an Agreements line starts afresh in each agreement (5.7.1). |
| 3.7o | **Pass with a difference**: "an act after both stands" holds only for an act naming neither tip (F67); one naming both counts for nothing while the fork stands (5.12.3, F66). |
| 3.9 | **Reasoned, pass for the fork** if each fork act is read as an ending (a K7 ending kind, or Terms with a closing pointer). **Does not fit**: the fork act is `cmip-collective-control`'s, on draft 24's model; no vector. |

**The settling act of 1.7a and 5.12.4's resolve**: the same act where the step names "the resolver its terms name" (a Statement of kind `resolve`, every tip in `resolves`, one in `continues`, under a power of sort `resolves`). They differ: draft 26 has no "own rule" route for two endings ("with none, the fork stands", 5.12.4); the step's "an act" is a Statement within the forked agreement; naming both tips plus an unheld hash *does* resolve (F13); "final against a later act" is not in 5.12.8 (lean in F22); the stand-in's line covers endings only, this cMIP all three forks.

## Friction and breaking (each INFERRED; detail in the text, §13)

- **B1, breaking.** The completion against a counter signature (5.4.5) can never be resolved: 5.12.4 asks a power its Terms give, and a power counts only through Terms "complete … and not ended" (5.6.1(b), 5.1.2), which they are not while the fork stands. F50–F51: the cMIP's check passes, the resolve is not shown.
- **B2.** A power cannot resolve a fork of the very assent it rests on (5.6.1(b), 5.7.2; F46). Only the signer can.
- **F2.** A resolve of two endings: `for` and `under` are unclear (5.12.4, §4.3, 5.6.3). Two readers will build it two ways. Lean: `for` the agreement's root, `under` its Terms (5.1.2).
- **F3.** A power resolve's `previous`: 5.12.4 (the shared act) against 5.12.5 (the signer's own) and encoding 3 (the shared act for every line resolve). Read the first way it is invalid under 5.7.1 (F41).
- **F4.** 5.12.8 says nothing of two resolves in order.
- **F5, F6.** K3 lacks "the same output for the same inputs" and lacks the fork's tips as input. A computed resolver needs both.
- **F7.** Which acts are the tips of the completion fork.
- **F8.** An agreement as the arbiter cannot sign: its act's one `for` must name both itself and the forked party.
- **F9.** Companion 8.20 names 5.12.5 for "shown", where 5.12.4 names itself.
- **F10.** "The acts of a branch" for two endings (5.12.6): do the ending's assents count?
- **H1.** The header shows neither a power's sort nor who resolves (D1 says only `in powers`).
- **H2.** The header misleads: a resolve has no block, so its A2 is compared with T1's block, which has none; a valid resolve shows "not in the header".
- **H3.** C5 lists the tips a resolve sets aside as its "chain", the acts it stands on.

## Stand-ins used (each in `stand-ins/`, never in the cMIP's text)

| Stand-in | Waits for |
|---|---|
| declaration form | Development (draft 26 §7; 5.8.6) |
| the cMIP's fingerprint | Development (§2, spec hash) |
| anchoring | the clock's layer (§7; 5.8.5) |
| ending by k of the known parties | the launch set's K4 (5.5.2) |
| a buyer's spot | the launch set's K5 (5.10.2) |
| the stated where | the launch set's K9 (5.8.3), encoding 3 item 15 |
| the signer | Identity (rule 34) |
| `prev` as a knot | Envelopes |
| the words | Text (5.2.2) |
| the report of a resolve | the MICS (5.12.5) |

Money: nothing in this cMIP rests on it. Only v38 1.7a's purchase part would, and it is not run.

## Questions

**For the MOR lead, one batch:**
1. B1: how is the completion against a counter signature resolved, given 5.6.1(b)? *Lean*: 5.12.5 reads a resolve's power for this fork on the Terms as signed, not completed, in the names of those whose assents are in no tip.
2. F2: the `for` and `under` of a resolve of two endings or of a completion. *Lean*: the agreement's root and its own Terms, said in 5.12.4.
3. F3: the `previous` of a resolve made under a power. *Lean*: the signer's own (5.12.5); 5.12.4 and encoding 3 say the shared act only for the signer's own resolve.
4. F4: a resolve shown after another of the same fork, continuing the other tip. *Lean*: "nothing to resolve", one sentence in 5.12.8.
5. F5 and F6: K3's row. *Lean*: add, for sort `resolves`, "the fork's tips, as the verifier found them" to Accepts, and "the same output for the same inputs" where the cMIP only computes.
6. F10: are the assents to a Terms act carrying a set-aside pointer "acts of the branch" (5.12.6)? *Lean*: yes.
7. H1 to H3: a header line for a power's sort and the positions its parameters name; A2 shown, not compared, on an act with no block; C5 writing `resolves` apart from the chain. *Lean*: all three.
8. v38: drop "the agreement's own rule, or" from 1.7a, 3.3, 3.7o and 3.9, and write "an act naming neither" in 3.7o. *Lean*: yes, at v39.

**For Nobody, allegedly (one):** one resolver cMIP whose shape is a parameter, or three cMIPs so that the fingerprint alone tells a person whether an arbiter or a rule settles the fork? *Lean*: one cMIP, with the header line of H1.
