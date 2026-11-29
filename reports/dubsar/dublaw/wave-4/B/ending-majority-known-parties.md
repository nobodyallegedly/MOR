# Ending by a majority of the known parties, draft 1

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
- It is the launch set's "a majority" (the MOR lead's handover, §3, item 1). No v38 step names a majority; none is filled by it.

## 2. Parameters

**None.** The socket holds this cMIP with `params` `null` (encoding 3, E7: "a cMIP that takes none is given `null`"). Anything else is **out of form** (MJ-R3). PROPOSAL: a majority of a subset is the k-of-n cMIP's (`ending-k-of-n-named`), with `k` written out.

## 3. Accepts and produces

As §6's K4 row (TRACED; quoted in `ending-k-of-n-named.md`, §3): it accepts the Terms that name it and the acts that would end the agreement, with the signatures counted on them (5.5.2(a)), never a filling (5.10.6); it produces valid or not valid with its ground, the same output for the same inputs, for anyone. What more it needs, named (INFERRED): the answers of K2 (completion of the Terms carrying a pointer), K7 (whether a kind ends), K3 (an act under a power), K9 and 5.8.2 (the stated where), and a party agreement's own Terms (5.1.2), each taken as given.

## 4. What it declares it needs

**Nothing**: no clock, no keeper (5.8.6). See `stand-ins/declaration-form.md`, "stand-in: declaration form, waits for Development".

## 5. The rules a verifier applies under it

Every answer names `ending-majority-known-parties` (a working name: `stand-ins/spec-hash.md`). Where a rule says "as KN-R*n*", it is the same words as that rule of `ending-k-of-n-named`, draft 1, with this cMIP's name and `m` for `k`; a published text carries them in full, since a cMIP may not rest on a text no fingerprint fixes (PROPOSAL: the three cMIPs of this session share their counting rules word for word, so that no two readers count them two ways).

- **MJ-R1. Of whom.** The parties counted are **the known parties** of these Terms, as 5.5.2(e) lists them: every party named as a signer (the author among them) and every party named as an agreement (§3.2); never a party named by role, never one whose only place is a filling. A known party who also fills a spot is counted once, as a known party (§3.2). `n` is their number, read from the Terms' bytes: it never shrinks for a party that cannot sign (an ended agreement, a lost key) and never grows (PROPOSAL; §11, F2). A signature in any other name is not counted.
- **MJ-R2. The majority.** A majority is **more than half of `n`**: `m = ⌊n/2⌋ + 1`. Nothing is rounded: half is not a majority. So `n = 1` asks 1; `n = 2` asks 2; `n = 3`, 2; `n = 4`, 3; `n = 5`, 3. **A tie** is exactly half (`n` even, `n/2` signatures on one ending): no majority; the ending is not met, and is answered under MJ-R9, since the others may still sign. Two endings each signed by a majority share at least one party (two majorities of one `n` always overlap) and are answered under MJ-R8. Each party counts once per ending.
- **MJ-R3. Parameters out of form.** Where `params` is not `null`, a verifier MUST answer **not valid** for every ending, naming this rule, with the ground "parameters out of form" (PROPOSAL; §11, F3).
- **MJ-R4. Which acts end the agreement.** As `ending-k-of-n-named`, KN-R4, with this cMIP's name: (a) each closing pointer, its own Terms complete (5.4.1), judged by its own signatures (5.5.4); (b) all Statements made within the agreement of a kind whose K7 cMIP answers that it ends it, counted together (a kind is another cMIP's; this cMIP defines none). Never a pointer's signatures with Statements, nor two pointers' together. PROPOSAL.
- **MJ-R5. In whose name a signature counts.** As KN-R5: the name 5.6.1 gives; an agreement party by 5.1.2 (a power of its Terms whose K3 answers valid, or every one of its signers, one signing; its Terms held and not ended); on a pointer, only in the name of a party the pointer's own Terms name as a signer or an agreement.
- **MJ-R6. What is never counted.** As KN-R6: a filling's holder (5.6.1(c), 5.10.6); an act not at its stated where (5.8.2; a pointer's where is its own Terms', 5.5.4); a tip of a forked line while the fork stands (5.7.2, 5.12.3), unless the fork is made after the ending (5.12.3); an assent a counter signature cancels (5.4.5), and a pointer whose completion is in a fork with a counter signature.
- **MJ-R7. Valid.** One ending signed by at least `m` of the known parties, with no rival: **valid**, naming this cMIP, **as shown** (the keepers it rests on), with its ground: the act carrying the ending and who signed (5.5.2(d)).
- **MJ-R8. Two endings.** As KN-R8: the later closes nothing; neither after the other: **fork**, never a choice (5.5.5); the order through an act not held: **unchecked** (5.13.3).
- **MJ-R9. Not shown.** No ending met, and a missing act could meet one (a tie among them): **not shown**, as shown, with the reason; never **not valid** (5.5.2(e)'s reasoning).
- **MJ-R10. Not valid.** For a closing pointer whose own Terms name fewer than `m` of the known parties: **not valid**, no qualifier, the bytes showing it can never be met (PROPOSAL; `ending-k-of-n-named.md`, §11, F3). And under MJ-R3. In no other case.
- **MJ-R11. Unchecked.** As KN-R11; and **unchecked** where the verifier lacks this cMIP (5.5.2(g)).
- **MJ-R12. No ending reaches a filling.** As KN-R12 (5.10.6, 5.5.3).

**Which acts it counts**, in short: assents to complete Terms that carry a closing pointer naming this agreement (5.5.4), and Statements within it of a kind that ends it (a K7 kind, another cMIP's), each signature counted once in the name 5.6.1 gives.

**Answer words**: valid, not valid, not shown, unchecked, fork; **as shown**. Never invalid, shown, per clock or disputed. COUNTED: each given by a vector.

## 6. What it never does

The six guarantees of §6 stay whole, as in `ending-k-of-n-named.md`, §6: it counts only who signed, in the name 5.6.1 gives; reads order only from knots; answers fork and never chooses; counts nothing off its stated where; reads no time; never counts or reaches a filling. **One more, this cMIP's**: a known party who did not sign is bound by a majority's ending only as the scheme it agreed to says, and by nothing in the new agreement (5.6.1(c); the ledger, 28 November, 08:58).

## 7. The header lines a client shows for it

**A3 `ending`**: `conditions exist under` and this cMIP's `mspec`; **D1** `mspec … in condition`; **D3** `Agreements K4`; **D4** its fee, if stated; **A1** `parties`, from which a person counts `n`; on the acts that end: **C5** (`no longer valid`), **C3** (the ending kind). TRACED to header draft 1.

**What a person lacks** (INFERRED): none of the parameters (there are none), but the **number** a majority is: A1 lists the parties, roles among them; the person must count the known ones and halve. A line, or a client label beside A3 (as the header allows for `empty`: "A client may label `empty` with the default"), saying *more than half of n known parties: m* would let them decide. The header gives that label only to an empty socket.

## 8. Stand-ins

None on Money. `stand-ins/declaration-form.md` (waits for Development); `stand-ins/spec-hash.md` (waits for Development); `stand-ins/test-identities.md` (waits for Identity).

## 9. Vectors

`vectors/ending-majority-known-parties.json`: 22 cases (COUNTED): `n` = 1, 2, 3, 4 (the tie at 2 of 4), an agreement party counted in `n`, a filling outside `n`, a known party who fills a spot, two overlapping majorities (fork, and ordered), a counter signature, an agent, a fork after the ending, each word. No bytes (encoding 3, open items 14, 15, 21). Test names only. Checker: `tools/dublaw/launch-set/ending-majority-known-parties/check.mjs`.

## 10. Suite steps

No v38 step names a majority; none is filled. Where v38 runs on the default and a majority would change the answer: step 1.9b (two of three contributors sign; the pointer closes nothing under the default) would close the deal under a majority, which is why the deal keeps the default there. The report's line 13, the band and the venue (MJ-09): under a majority, an ended band among three parties no longer blocks the deal's end.

## 11. Friction and breaking

INFERRED, each with our lean.

- **F1, 5.5.2(e) and the ledger, 28 November, 15:31.** His words: "That agreement cannot come to an end unless all parties agree. (Unknown parties excluded, they remain covered by terms)". Draft 26 lets any condition end an agreement (5.5.2), and 08:58 protects a known party by "the signature scheme they agreed to". A majority ending an agreement that acts as a party, without the party it owes, reads against 15:31. *Lean*: 15:31 states the default; a majority is a scheme the outvoted party signed. Our one question to him.
- **F2, §3.2: `n` from the bytes.** A party that can no longer sign (an ended agreement, 5.1.2) stays in `n`: with `n = 2`, an ended party blocks for ever, as under the default. Another reader could count "present" parties; the core gives no way to tell who is present. *Lean*: bytes only.
- **F3, §4.4**: parameters out of form make no case (as `ending-k-of-n-named.md`, F2).
- **F4**: the reading of which acts end (F1 there), "not valid" (F3), "counted in their signers' names" (F4), a filling as a signature on a pointer (F5), and the order of two endings (F6) are this cMIP's too, answered alike.
- **H1, header A3**: the majority's number has no line; a client may label only `empty` (above, §7).
