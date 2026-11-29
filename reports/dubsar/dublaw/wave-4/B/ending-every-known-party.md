# Ending by every known party, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

*DubLaw, wave 4, session B, 29 November 2026. Author: Nobody, allegedly. A proposal: every choice below is marked PROPOSAL and decides nothing. Ground as in `ending-k-of-n-named.md` (draft 26 at `6b058a9a`, PR 292; header draft 1 at `96bd525e`, PR 433; v38 at `c894ab4c`, PR 373). Marks: TRACED, COUNTED, INFERRED.*

> **WARNING.** **"Agreements is not to be used bare."** (draft 26, §0)
>
> His words (the ledger, `docs/decisions.md`): **"This version of agreements is not to be used bare. Big warning needs to be placed on it."** and **"If agreements it’s always a cMIP"**
>
> This cMIP is itself a draft, written on a draft. Nothing here is a rule of the core.

## 1. The task it plugs into

- **Task**: K4, the ending condition (draft 26, §6). **Socket**: the Terms field `condition` (§4.2). One cMIP, one task, one socket. TRACED.
- **Its one question** (§6, K4): *"Is the agreement ended by these acts?"*
- **Why write out the default.** "If agreements it’s always a cMIP" (the ledger, 28 November, 13:58). An empty socket gives 5.5.2(e)'s default, answered "by default". This cMIP lets Terms **name** the same rule rather than rely on the default, so that every answer names a cMIP. It is meant to answer as the default does, case by case (§10 below); where it does not, it says why.

## 2. Parameters

**None**: `params` is `null` (encoding 3, E7). Anything else is out of form (EK-R3).

## 3. Accepts and produces

As §6's K4 row (TRACED; quoted in `ending-k-of-n-named.md`, §3). What more it needs, named (INFERRED): K2's, K7's, K3's and K9's answers, and a party agreement's own Terms (5.1.2), each taken as given.

## 4. What it declares it needs

**Nothing**: no clock, no keeper (5.8.6). See `stand-ins/declaration-form.md`, "stand-in: declaration form, waits for Development".

## 5. The rules a verifier applies under it

Every answer names `ending-every-known-party` (a working name: `stand-ins/spec-hash.md`). "As KN-R*n*" means the same words as that rule of `ending-k-of-n-named`, draft 1, with this cMIP's name and "every known party" for `k` (PROPOSAL, as in `ending-majority-known-parties.md`, §5).

- **EK-R1. Who is counted.** The known parties of these Terms, as 5.5.2(e) names them: "the author among them, and every party named as a signer or as an agreement; never a party named by role, and never one whose only place is a filling. A known party who also fills a spot stays among them (§3.2). A party named as an agreement is among them whether or not it has ever signed". TRACED, word for word. A signature in any other name is not counted.
- **EK-R2. How many.** Every one of them, on one ending.
- **EK-R3. Parameters out of form.** `params` not `null`: **not valid** for every ending, naming this rule. *This is where it differs from the default*, which has no socket and so no parameters (§10, EK-13).
- **EK-R4** to **EK-R6**: as KN-R4 to KN-R6 (which acts end it: each pointer by its own signatures, its Terms complete; the Statements of a kind that ends it, a K7 kind, another cMIP's, together; in whose name: 5.6.1 and 5.1.2, on a pointer only the parties its own Terms name; never a filling, an act off its where, a stopped tip, a cancelled assent).
- **EK-R7. Valid.** An act in the name of each of them is held on one ending: **valid**, naming this cMIP, **as shown**, with its ground (5.5.2(d)).
- **EK-R8. Two endings.** As KN-R8 (5.5.5).
- **EK-R9. Not shown.** "Where one is lacking it answers **not shown** for the ending … and never **not valid**: the missing act may exist" (5.5.2(e), TRACED), as shown, with its reason.
- **EK-R10. Never not valid on the acts.** Even where the pointer's own Terms name too few of the known parties to ever meet it (where `ending-k-of-n-named` answers not valid, KN-R10), this cMIP answers **not shown**, as the default does (PROPOSAL; §12, F1). It answers not valid only under EK-R3.
- **EK-R11. Unchecked.** As KN-R11; and **unchecked** where the verifier lacks this cMIP (5.5.2(g)). *This is the other place it differs from the default*, which a verifier never lacks (§10, EK-14).
- **EK-R12. No ending reaches a filling.** As KN-R12 (5.10.6, 5.5.3).

**Answer words**: valid, not valid (EK-R3 only), not shown, unchecked, fork; **as shown**. COUNTED.

## 6. What it never does

The six guarantees of §6 stay whole, as `ending-k-of-n-named.md`, §6 lists them. Under it, as under the default, no known party is bound by an ending it did not sign.

## 7. The header lines a client shows for it

**A3 `ending`**: `conditions exist under` and this cMIP's `mspec`; **D1**, **D3** (`Agreements K4`), **D4**; on the ending acts, **C5** and **C3**. TRACED.

**Where the header misleads** (INFERRED; §12, H1): with the socket empty, A3 reads `empty`, and "A client may label `empty` with the default, marked "by default", beside the line"; the person reads *every known party*. With this cMIP named, A3 reads only `conditions exist under` a fingerprint, "Never what the conditions are": the header says **less** for the same rule written out. A person sees the default's meaning only where the rule is left unnamed.

## 8. Stand-ins

None on Money. `stand-ins/declaration-form.md`, `stand-ins/spec-hash.md` (Development); `stand-ins/test-identities.md` (Identity).

## 9. Vectors

`vectors/ending-every-known-party.json`: 24 cases (COUNTED), each with `expect` (this cMIP) and `expect_default` (the default of 5.5.2(e), "by default", as we read it). The checker runs each case twice, once with this cMIP in the socket and once with the socket emptied, and compares both (COUNTED). No bytes (encoding 3, open items 14, 15, 21). Test names only. Checker: `tools/dublaw/launch-set/ending-every-known-party/check.mjs`.

## 10. Its answers against the default, case by case

COUNTED by the checker; the default's answers are our reading of 5.5.2(e), INFERRED.

| Case | What happens | This cMIP | The default |
|---|---|---|---|
| EK-01 | all three sign the pointer's Terms | valid, as shown | valid, by default, as shown |
| EK-02, EK-24 | two of three; one alone (v38 1.9b, 1.7) | not shown | not shown |
| EK-03 | the pointer's Terms name two of three | not shown | not shown |
| EK-04 | every party's ending Statement | valid | valid |
| EK-05 | an offer by one known party, a buyer's filling | valid; filling not reached | the same |
| EK-06, EK-07 | a party agreement by both its signers; by one (v38 2.6) | valid; not shown | the same |
| EK-08 | the party agreement has ended | not shown | not shown |
| EK-09 | "we use" signed by "we are" under its power (v38 3.9am) | valid | valid |
| EK-10, EK-22, EK-21 | two endings: unordered; ordered; order through a missing act | fork; valid; unchecked | the same |
| EK-11, EK-12, EK-20 | a forked line; an act off its where; a fork after the ending | not shown; not shown; valid | the same |
| EK-15, EK-16 | counter signature after the completion; unordered | valid; not shown | the same |
| EK-17, EK-23 | an agent under a power valid; not valid | valid; not shown | the same |
| EK-18 | a K7 kind lacking | unchecked | unchecked |
| EK-19 | a stranger signs too | valid | valid |
| **EK-13** | parameters given | **not valid** (EK-R3) | valid: the default has no parameters |
| **EK-14** | the verifier lacks this cMIP | **unchecked** (5.5.2(g)) | valid: the default is never lacking |

**22 of 24 answer alike but for the name** ("ending-every-known-party" against "the default, by default"). **They must differ in two**, and why: naming a cMIP puts a fingerprint and parameters in the socket, so a verifier can lack it, or find it given parameters; an empty socket can do neither. A client that wants the default's safety and a named cMIP has to hold this cMIP.

## 11. Suite steps

The v38 steps that run on "the deal's ending condition, the default (no cMIP)" (searched: steps 1.1 and 1.9b), and those that run on the default in other words (1.7, 1.9d, 1.10's fourth film, 2.6, 3.9am, 9.6), with this cMIP named in the socket:

| Step | How it runs | Pass |
|---|---|---|
| 1.1 | the ownership deal names it; nothing in the step ends the deal | **pass**; only A3 changes (`conditions exist under` for `empty`) |
| 1.9b | two of three sign: not shown (EK-02, EK-03) | **pass**: "The pointer closes nothing" |
| 1.7 | every party signs: valid; "one party's pointer closes nothing": not shown (EK-01, EK-24) | **pass** |
| 1.9d | each pointer closes only with its parties'; the investor, no party, is not counted | **pass** (as EK-19) |
| 1.10, the fourth film | Dee does not sign: not shown | **pass** (KN-07 runs it by default; named, the same answer) |
| 2.6 | every party, the ownership agreement by its co-owners: valid; one co-owner: not shown (EK-06, EK-07) | **pass** |
| 3.9am | "we use" whose party is "we are" alone | **fails, not on this cMIP's account**: Terms whose only party is an agreement have no signer for their author, invalid under 5.3.1. Written with a member as author beside "we are" (EK-09), it passes; the old "we use"'s default then asks that member too |
| 9.6 | the parties end it by Statements, no new publication | **pass** (as EK-04); the payment's place is Money's, a stand-in |

## 12. Friction and breaking

INFERRED, each with our lean.

- **F1, 5.5.2(e): "the missing act may exist" is not always true.** Where the pointer's own Terms name too few of the known parties, no act can supply the missing signature; the default still says not shown, and so does this cMIP (EK-R10). `ending-k-of-n-named` with every position and `k = n` answers **not valid** there: two honest builders already differ. *Lean*: the core says which; until then this cMIP keeps the default's word.
- **F2, 5.5.2(e) and 5.5.2(a): one ending, or many acts.** "every known party has signed an act that ends it": one act, or any acts? We read pointers apart and Statements together (as KN-R4). Under another reading the default would add a Statement to a pointer, and this cMIP, as written, would not. *Lean*: the core says it in 5.5.2(a).
- **F3, v38 3.9am against 5.3.1**: an agreement whose only party is an agreement cannot be signed (no signer to be its author). Breaking for the collective templates ("we use"); for the W4 templates session and v38's next edition.
- **F4, the report's line 13, the band and the venue**: under this cMIP as under the default, an ended party agreement leaves the other unable to end (EK-08). The venue foresees it with `ending-k-of-n-named` or a majority (KN-29, MJ-09).
- **H1, header A3**: named, the default says less than empty (§7). *Lean*: let a client label a named cMIP as it labels `empty`, from the cMIP's own text, marked as the client's.
