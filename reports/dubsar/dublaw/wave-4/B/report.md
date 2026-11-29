# DubLaw, wave 4, B: the endings by signatures (K4): report

*29 November 2026. Author: Nobody, allegedly. For DubLaw, then the Dubsar Suite lead. The stint's wish (Nobody, allegedly, 26 November 2026): "We need to change the current wish to updating the core after the findings".*

> **"Agreements is not to be used bare."** (draft 26, §0). His words: "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". Everything here is a proposal on a draft, not a frozen core.

**Ground** (TRACED): draft 26 at `6b058a9a` (PR 292), its SHA-256 `58ad8a2f…` checked against the lead's pin (tagged hash `c60cc43f…`); header draft 1 at `96bd525e` (PR 433); v38 at `c894ab4c` (PR 373); the handover, the note and the ledger on main. Each branch's head is still its pinned commit.

## What I wrote, file by file

Under `reports/dubsar/dublaw/wave-4/B/`:

- `ending-every-known-party.md`: cMIP 1, 5.5.2(e)'s default written out, compared with it case by case (§10).
- `ending-majority-known-parties.md`: cMIP 2: of the known parties (signers and agreements, never a role or filling); more than half, `⌊n/2⌋ + 1`, nothing rounded; a tie (exactly half) is no majority: not shown.
- `ending-k-of-n-named.md`: cMIP 3, parameters `named` (positions in `parties`, from 0) and `k`. With `k = 2` and three named, it fills `stand-in: ending by two of three signatures`.
- `stand-ins/`: three files (below).
- `vectors/`: one JSON file per cMIP.

Each has the wave's thirteen parts. They share their counting rules word for word (R4 to R6, R8, R11, R12) and differ in who is counted (R1), how many (R2), parameters (R3) and when "not valid" is said (R10).

Under `tools/dublaw/launch-set/`: a `check.mjs` per cMIP, the shared rules in `_shared/endings-by-signatures.mjs`; Node, no dependency; its first lines say it is no verifier of the core.

## The vectors and the checker (COUNTED)

`node tools/dublaw/launch-set/<cmip>/check.mjs`, from the repository root:

| cMIP | Cases | Match | Words given |
|---|---|---|---|
| every known party | 24 (each also run with the socket empty, against `expect_default`) | 24 | valid 10, not shown 9, unchecked 3, fork 1, not valid 1 |
| majority | 22 | 22 | valid 9, not shown 7, unchecked 3, not valid 2, fork 1 |
| k of n named | 37 | 37 | valid 15, not shown 11, unchecked 5, not valid 4, fork 2 |

83 cases, 83 matches. Every rule R1 to R12 of each cMIP is applied at least once (the coverage line). Three expectations flipped by hand were each caught. Expectations are hand-written from the texts. No bytes (encoding 3, open items 14, 15, 21); test names only.

**cMIP 1 against the default** (COUNTED): 22 of 24 cases answer alike but for the name. Two must differ. With parameters given, cMIP 1 answers not valid; the default has none. A verifier that lacks cMIP 1 answers unchecked; the default is never lacking.

## Suite steps

| Step | cMIP in the socket | Result |
|---|---|---|
| v38 1.10, all six variants (two of three; Ana alone; old keeper dead; no pointer; several pointers; an agent) | k of n, `k = 2` | **pass** (KN-01 to KN-08). "Ana alone" is **not valid** where her Terms name her alone, and **not shown** where they name Ben too. v38's "stays in force" is human speech: the core says not ended, as shown |
| v38 1.1, 1.9b (the exact words "the deal's ending condition, the default (no cMIP)") | every known party | **pass** both; 1.1 changes only header line A3 |
| v38 1.7, 1.9d, 1.10's fourth film, 2.6, 9.6 (the default, other words) | every known party | **pass** |
| v38 3.9am | every known party | **fails, not on the cMIP's account**: a "we use" agreement whose only party is "we are" has no signer to be its author, so it is invalid under 5.3.1. With a member named as author it passes (EK-09) |

Companion scenarios 8.3, 8.4, 8.7, 8.8, 8.11 and the report's line 13 (the band and the venue) are vectors too: under k-of-n (KN-29) or a majority (MJ-09) an ended band no longer blocks the venue's deal; under cMIP 1, as by default, it does (EK-08).

## Friction and breaking (INFERRED, each with its lean)

1. **Breaking, 5.5.4 and 5.4.3: a filling signs a pointer.** Literally, an assent filling a spot of the new Terms counts in its signer's name, so signs their pointer: an old party buying through the new deal closes the old one. *Lean*: only parties the pointer's Terms name as signers or agreements sign it (KN-R5); the core says so in 5.5.4.
2. **Breaking, §4.4: parameters out of form make no case.** Such Terms are not invalid, and under R3 never end. *Lean*: a client refuses to sign them; or the core adds a case for parameters the cMIP's own text declares out of form.
3. **Two builders differ, 5.5.2(c) and (e): "not valid".** The default says "never not valid: the missing act may exist". Where the pointer's own Terms name too few of the parties, no missing act can exist. Our k-of-n and majority answer not valid there, with no "as shown"; cMIP 1 keeps the default's not shown. k-of-n with `k = n` is therefore not cMIP 1.
4. **Unclear, 5.5.2(a), 5.5.2(e) and 5.5.4: what is one ending.** The core does not say whether Statements of two ending kinds, or a Statement and a pointer's assent, add up. *Lean*: each pointer alone, and Statements all together.
5. **Unclear, 5.5.4: "counted in their signers' names".** An agent's assent (v38 1.10) never counts in the agent's name (5.6.3). *Lean*: read "in the name 5.6.1 gives". This is the report's line 11, unanswered since 5.6.2 left the core.
6. **Unclear, 5.5.5: which acts of a later ending must be "shown after".** *Lean*: the later ending cannot be met by its signatures not shown after the earlier (R8).
7. **v38 3.9am against 5.3.1** (above): breaking for the collective templates. And an ended party agreement signs no more (5.1.2): by default such a deal never ends.
8. **The header misleads.** (a) A3 shows no parameters: `k = 1` and `k = 3` carry the same header, and words saying "every party" over `k = 1` match every line. (b) Named, cMIP 1 says less than `empty`, which a client may label "by default". (c) The bytes count positions from 0 (encoding 3, E13); the header companion's examples count from 1, so `named` and A1 can be one off.

## Stand-ins used

Each is in its own file under `stand-ins/` and labelled; none is folded into a cMIP's text. None rests on Money.

- `declaration-form.md`: **stand-in: declaration form, waits for Development** (5.8.6, §7). All three declare that they need no clock and no keeper.
- `spec-hash.md`: **stand-in: a cMIP's name, waits for Development** (§3.1, 5.2.1; encoding 3's spec hash). These are working names, which would be invalid in a Terms act.
- `test-identities.md`: **stand-in: identities as test names, waits for Identity** (§3.2, E9).

## Questions

**For the MOR lead, one batch, each with our lean:**

1. Does a filling of the new Terms' spot sign their closing pointer (5.5.4, 5.4.3)? *Lean*: no; 5.5.4 should name the parties the Terms name as signers or agreements.
2. May a signature-counting cMIP answer **not valid**, with no "as shown", where the pointer's own bytes rule the ending out (5.5.2(c), (e))? If so, should the default do the same? *Lean*: yes for cMIPs. The default stays as written until the core aligns it.
3. What is one ending: each pointer alone, and Statements of every ending kind together (5.5.2(a), 5.5.4)? *Lean*: so; the core should say it in 5.5.2(a).
4. In 5.5.4, should "counted in their signers' names" read "in the name 5.6.1 counts it in"? *Lean*: yes.
5. Parameters out of form: a §4.4 case, or a client's refusal? *Lean*: refusal now, a case later.
6. In 5.5.5, which acts of a later ending must be shown after? *Lean*: R8's.
7. For the header's next session: should there be a line for a socket's parameters (K4, and K9's count), shown as the cMIP's text declares; should a client be allowed to label a named cMIP as it labels `empty`; and do positions count from 0? *Lean*: yes, yes, from 0.
8. For v38's next edition: should 3.9am's "we use" name a member as author (5.3.1)? *Lean*: yes; its ending then wants k-of-n naming "we are" alone, `k = 1`.

**For Nobody, allegedly (one):** your words of 28 November, 15:31, "That agreement cannot come to an end unless all parties agree": do they bind every agreement, even where its Terms name a majority or k-of-n ending condition that its parties signed? *Lean*: no. 15:31 is the default; at 08:58 you said "The known parties are protected by their signatures, or the signature scheme they agreed to", and a majority is such a scheme.
