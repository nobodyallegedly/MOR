# DubLaw wave 4, session D: the keepers (K9) and the ordered record

*29 November 2026. Author: Nobody, allegedly. For DubLaw, leading wave 4. Proposals, not decisions.*

The stint's wish (Nobody, allegedly, 26 November 2026): "We need to change the current wish to updating the core after the findings"

> **"Agreements is not to be used bare."** (draft 26, §0) — **"This version of agreements is not to be used bare. Big warning needs to be placed on it."** and **"If agreements it’s always a cMIP"** (the ledger, 28 November, 14:06 and 13:58; the prompt dates them 29 November)

**Ground, read at the exact commits:** draft 26, encoding 3, companion, report at `6b058a9a` (draft 26's SHA-256 `58ad8a2f…` checked, COUNTED; tagged hash `c60cc43f…` taken from encoding 3's E2, not recomputed); header draft 1 and companion at `96bd525e`; v38 at `c894ab4c`; on main the handover, the note of 28 November, the ledger, and the MOR lead's answers to S1 (for answer 13); on the Mac the order and RULES.md.

## What I wrote, file by file

Under `reports/dubsar/dublaw/wave-4/D/`:

- `keepers-every-named.md`: **Keepers: every one named (cross verification), draft 1.** K9, no parameters; 5.8.3's default as a cMIP Terms can name. Rules EV-R1 to EV-R11.
- `keepers-k-of-n.md`: **Keepers: k of n, draft 1.** K9, exactly one of `k` (a count) or `set` (a set of the keepers named), never an order. With `k` = 2 of three keepers it fills `stand-in: two of three keepers`. Rules KN-R1 to KN-R13.
- `keeper-service-ordered-record.md`: **Keeper service: the ordered record, draft 1.** No §6 task fits it as an orderer (finding F4). It is a keeper, named in `keeper`, counted by K9 like any. Its signed record is evidence shown beside the acts, "labelled as that service's". Where it must weigh in an answer, the lean is a **K3** power whose cMIP names the service in its parameters; **never K9**. Rules OR-R1 to OR-R13.
- `stand-ins/`: five files (below).
- `vectors/`: one JSON per text.

Under `tools/dublaw/launch-set/`: `keepers-every-named/check.mjs`, `keepers-k-of-n/check.mjs`, `keeper-service-ordered-record/check.mjs`. Each is Node, with no dependency. Each says in its first lines that it checks the text against its vectors and is not a verifier of the core.

Each uses the wave's thirteen-part form, warning first, and covers an unreachable keeper, a relay not named, absence naming its keepers, a filling with a keeper down (5.10.6), K9's input as §6 gives it, and K9's open key (encoding 3, item 15).

## Vectors and checker (COUNTED)

| Vectors | Cases | Matched | Answer words covered |
|---|---|---|---|
| keepers-k-of-n.json | 29 | 29 | valid, not valid, unchecked, invalid, not shown, fork (and one "not an Agreements act", E18) |
| keepers-every-named.json | 17 | 17 | valid, not valid, unchecked, invalid, not shown, fork |
| keeper-service-ordered-record.json | 16 | 16 | shown, not shown, valid, not valid, unchecked, fork; qualifier disputed |

62 cases in all; every rule has at least one case. To rerun: `node tools/dublaw/launch-set/<name>/check.mjs`. As a mutation check, I flipped one expected answer per file, and each checker reported a MISMATCH (COUNTED). There are no bytes in any file: encoding 3's open items 14, 15 and 21 are open, and each file says so. Identities are made-up test names.

## Suite steps

- **1.1** (`two of three keepers`), with k of n, `k` = 2:
  - The deal runs on two keepers: **pass** (KN-02).
  - Absence names those two: **pass** (KN-17).
  - "An act held only in a party's copy, at no keeper, is unchecked": **fails as written** (KN-05). The two keepers reached answer "not held", so the answer is *not valid* and the copy is evidence (5.8.2, 5.8.3). It is unchecked only where too few keepers can be reached (KN-04).
  - The default: **pass** (KN-25).
- **1.5**: record shown as evidence: **pass**. A record naming an act nobody holds confers nothing: **pass** (OR-01, OR-08).
- **1.5b**: evidence, labelled: **pass** (OR-01, OR-03).
- **3.4**: evidence, labelled, and the fork stays a fork: **pass** (OR-04).
- **3.7o**: "places the receipt for the label": **fails** through the keepers' socket (OR-15). It **passes** where the label's control cMIP (K3) names the service (OR-06). The concurrent fork: **pass** (OR-04).
- **3.9r**: "keeps the act valid against the revocation": **fails** through the keepers' socket. It **passes** only through a K3 reading (OR-06), and **fails** where the revocation is the ending of the agreement the act is made under (5.6.4, from knots: OR-07).
- The **"Runs on … in the keepers' socket"** line of 1.5, 1.5b, 3.4, 3.7o and 3.9r does not fit in any of them (5.8.3). No v38 step names cross verification as a stand-in: it is the suite's default.

## Friction and breaking

- **F1 (5.8.1, 5.8.3, §3.6).** Every K9 answer turns on "does not hold" against "cannot be reached"; the core defines neither, and the MICS is not written for draft 26. A false "not held" brings back the sixth attack's omission at the fetch. *Lean:* the MICS defines three fetch answers. INFERRED.
- **F2 (5.10.6 against 5.8.3).** Literally, 5.10.6 makes a filling unchecked whenever any named keeper is down, even under two of three with two holding it. *Lean:* only where that keeper's answer is needed (KN-23 records both). INFERRED.
- **F3 (5.5.3, §3.6).** When absence becomes unchecked is not written. *Lean:* where the unreached keepers could alone hold an act that counts (*u* ≥ `k`). INFERRED.
- **F4 (the finding).** v38 puts `ordered keeper record` "in the keepers' socket" and, in 3.7o and 3.9r, lets it place an act, on the MOR lead's answer 13 ("Yes, as that service's answer, labelled so, only where the agreement names it"). Draft 26: K9 gives "a count or a set, never an order" (5.8.3); a keeper "gives no order and vouches for nothing" (5.8.1); 5.13.3's "or a cMIP's output where it is one (5.8.3)" points to the one socket that cannot give it. TRACED. *Lean:* the service is named in a K3 (or K4) cMIP's parameters; 5.13.3 would point to K3. Neither text changed. INFERRED.
- **F5 (5.8.3, §3.6, 5.5.2(c)).** A K9 *not valid* rests on keepers' "not held", an absence. *Lean:* given **as shown**. INFERRED.
- **F6 (§4.4, 5.8.6).** The keeper-need invalid has no case number (case 8 is the clock's). TRACED.
- **F7 (§6, 5.8.6).** No core answer for unreadable parameters (`k` = 0), nor whether a need may depend on parameters. *Lean:* *not valid*, naming the cMIP; yes. INFERRED.
- **F8 (5.8.3).** `k` of a set is neither a count nor a set; left out. INFERRED.
- **F9 (encoding 3, items 7, 15).** K9 key and keeper identifier open; inside key 8, a K9 cMIP without keepers cannot be written. TRACED.
- **F10 (header A7).** No line shows the parameters (two of three, a set), which keeper is a service, or whose record a power weighs; until the key exists A7 reads `empty` over a named cMIP. TRACED.
- **F11.** Cross verification three ways (empty socket, every-named, `k` = *n*). INFERRED.
- **F12.** v38 1.5, 1.5b, 3.4 cite "draft 26's 5.8.4", absent at `6b058a9a`. TRACED.
- **F13 (header routes).** A service's record has no route to a text. TRACED.
- **F14.** Step 1.1's party copy (above). COUNTED.

## Stand-ins used

- `declaration-form-keepers-every-named.md` and `declaration-form-keepers-k-of-n.md`: "stand-in: declaration form, waits for Development" (draft 26, 5.8.6, §7).
- `keeper-identifier.md`: waits for Identity and Envelopes (§4.2 `keeper`; encoding 3, E6).
- `reaching-a-keeper.md`: waits for the MICS (5.8.1, the three verbs; §3.6 **Unchecked**).
- `record-act-type.md`: waits for Development (a cMIP's act type) and Identity (the service's identity), with its declaration form.

None rests on Money.

## Questions

**For the MOR lead, in one batch (through the lead):**

1. F1: will the MICS define "does not hold" against "cannot be reached"? *Lean:* yes, three fetch answers.
2. F2: is a filling unchecked only where the unreached keeper's answer is needed? *Lean:* yes.
3. F3 and F5: should absence and a K9 *not valid* both be given as shown, and absence be unchecked where *u* ≥ `k`? *Lean:* yes.
4. F6 and F7: should 5.8.6's keeper case get a number in §4.4, and may a declared need depend on parameters? *Lean:* yes to both.
5. F11: keep a written-out cross verification, or only the default and k of n? *Lean:* keep it, for A7's sake.
6. F12 and F14: should v38's next pass fix "5.8.4" and step 1.1's party copy? *Lean:* yes, as *not valid* with the copy as evidence.

**For Nobody, allegedly (one):** does a keeper service's ordered record ever weigh in an answer, through a power the Terms name, or is it only ever shown beside the acts? *Lean:* it weighs only through a K3 (or K4) cMIP that names it, never through K9 or the grammar, and is labelled as the service's every time.
