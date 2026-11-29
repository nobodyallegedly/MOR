# Ending by k of n named parties, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

*DubLaw, wave 4, session B, 29 November 2026. Author: Nobody, allegedly. A proposal: every choice below is marked PROPOSAL and decides nothing. Ground: draft 26 at commit `6b058a9a` (PR 292; tagged hash `c60cc43f559f675b24413ae6d6be08b32248c5218878af71a8522fbb8ef32a7d`, SHA-256 `58ad8a2f…` checked); encoding 3, the companion and the report at the same commit; the header, draft 1, at `96bd525e` (PR 433); the freeze test suite v38 at `c894ab4c` (PR 373). Marks: TRACED (to a rule, a line, a step or an act), COUNTED (by the checker, rerunnable), INFERRED (ours).*

> **WARNING.** **"Agreements is not to be used bare."** (draft 26, §0)
>
> His words (the ledger, `docs/decisions.md`): **"This version of agreements is not to be used bare. Big warning needs to be placed on it."** and **"If agreements it’s always a cMIP"**
>
> This cMIP is itself a draft, written on a draft. Nothing here is a rule of the core.

## 1. The task it plugs into

- **Task**: K4, the ending condition (draft 26, §6). TRACED.
- **Socket**: the Terms field `condition` (§4.2). One cMIP, one task, one socket.
- **Its one question** (§6, K4's row): *"Is the agreement ended by these acts?"*
- This cMIP fills v38's `stand-in: ending by two of three signatures` with `k = 2` and three parties named (v38, Stand-ins; section 1, step 10). TRACED.

## 2. Parameters

The socket is `[cmip, params]` (encoding 3, E7); `params` is read by this cMIP alone (§4: "Every socket holds a cMIP by fingerprint, with its parameters, which only that cMIP reads"). PROPOSAL, its form:

| Parameter | Type | Meaning |
|---|---|---|
| `named` | a list of one or more positions in the Terms' `parties`, each an unsigned integer counting from 0, as encoding 3 counts `authors` (E13) | the parties whose signatures count: each a party named **as a signer** or **as an agreement** (§3.2), never one named by role; no position twice |
| `k` | an unsigned integer, `1 ≤ k ≤` the number of positions in `named` | how many of the named parties must sign one ending |

`params` is a map of exactly these two keys. Anything else is **out of form** (KN-R3).

## 3. Accepts and produces

As §6's K4 row: it **accepts** the Terms that name it, and "the acts that would end it, with the signatures counted on them (5.5.2(a)). It is never asked about a filling (5.10.6)"; with every socket, its own parameters, the acts held and the clock's answers (§6, opening). It **produces** "valid or not valid, with its ground: an act, or a time per the clock the Terms name; which acts end the agreement, and whose signatures they need, is part of that one answer (5.5.2); the same output for the same inputs, for anyone". TRACED.

**What more it needs, named** (INFERRED): to count a signature it needs answers other sockets give, and takes them as given, never computing them (§3.1, **Task**: "These grammar rules take a task's output and use it where they need it"): the completion of the Terms that carry a pointer (K2, or 5.4.1's default); the K7 cMIP of a Statement's kind, which says whether that kind ends the agreement; the K3 answer for an act made for another under a power; whether each act is at its stated where (5.8.2, K9); and, for a party named as an agreement, that agreement's own Terms (5.1.2). Its ground is always acts and who signed them; it never gives a time.

## 4. What it declares it needs

**Nothing**: no clock and no keeper (5.8.6). Its answers turn on signatures and knots, never on a time. Terms that name it are never invalid under 5.8.6 on its account. The form of the declaration is Development's and not yet written (§7): see `stand-ins/declaration-form.md`, labelled "stand-in: declaration form, waits for Development".

## 5. The rules a verifier applies under it

Every answer names this cMIP, `ending-k-of-n-named`, as what it was checked under (§3.6, **Valid**). The cMIP's name is a working name until Development gives it a spec hash (`stand-ins/spec-hash.md`).

- **KN-R1. Who is counted.** A verifier MUST count only the parties at the positions `named`: each a signer, or an agreement by its root. A signature in any other name (a known party not named, one who is no party, a filling's holder) MUST NOT be counted. A known party who also fills a spot is counted once, as a known party (§3.2).
- **KN-R2. How many.** An ending is met where at least `k` distinct named parties have a signature counted on it (KN-R5, KN-R6). Each party counts once per ending, however many of its acts are on it.
- **KN-R3. Parameters out of form.** Where `params` is not as §2 says (a position out of range, naming a role, or named twice; `k` outside `1..n`; another key), a verifier MUST answer **not valid** for every ending, naming this rule, with the ground "parameters out of form". PROPOSAL; see §11, F2.
- **KN-R4. Which acts end the agreement.** Two kinds, each counted apart (PROPOSAL, INFERRED from 5.5.2(a) and 5.5.4):
  - (a) **A closing pointer**: Terms whose `closing_pointer` names this agreement's root. Each pointer is one ending, judged by its own signatures: the assents to the Terms that carry it, the Terms act being its signer's (5.5.4, §4.3). It counts only once those Terms are complete (5.4.1; K2 answers valid), and not before. Signatures on two pointers never add up (5.5.4: "Each pointer meets its own agreement's ending condition").
  - (b) **Statements of a kind that ends it**: Statements made within the agreement (`terms` naming its root) whose `kind` is a K7 cMIP that answers that a Statement of its kind ends the agreement. This cMIP defines no such kind: **a kind is another cMIP's** (5.5.2(e), last sentence; §6, K7). All such Statements held, whatever kind among those that end, are counted together as one ending (PROPOSAL, INFERRED from 5.5.2(e)'s "every known party has signed an act that ends it"). A Statement of a kind whose K7 cMIP answers that it does not end is not counted; one whose K7 cMIP the verifier lacks is counted as **unchecked** (KN-R11).
  - A pointer's signatures and Statements are never added together.
- **KN-R5. In whose name a signature counts.** A signature counts in the name 5.6.1 gives it: its signer's own, where it has no `for` and no `under`; the name its `for` names, where the power's cMIP (K3) answers valid, and then never its signer's own (5.6.3); where the K3 answer is not held, **unchecked**; where it answers not valid, in no name. A named party that is an agreement x has signed where 5.1.2 says: an act for x under x's Terms, by a power of x's Terms (sort `assent` for a pointer, the kind's sort for a Statement) whose K3 cMIP answers valid; or, with no such power, one act by every signer x's Terms name, the same act but for signer and line (5.1.2, **Which acts are one signing**). x's Terms must be held (else **unchecked**) and not ended (5.1.2): an ended x signs no more. On a pointer, a signature counts only in the name of a party **the pointer's own Terms name** as a signer or an agreement (PROPOSAL, from §3.2 "Signers … are the parties in whose name acts may count" and 5.6.1(c) "Terms that carry a closing pointer count only in their own signers' names"): an assent that fills a spot of the new Terms is no signature on their pointer (§11, F5).
- **KN-R6. What is never counted.** A verifier MUST NOT count: (a) a filling's holder, as such (5.6.1(c), 5.10.6); (b) an act that is not at its stated where (5.8.2): for a pointer, the where of the Terms that carry it (5.5.4, "the where the closed agreement states is not asked for the pointer"); for a Statement, the where of this agreement; (c) a tip of a signer's forked line (5.7.2), nor anything built on it (5.12.3), while the fork stands; but a fork made after the ending does not reach back (5.12.3): where the rival tip is shown after acts enough for the ending, the ending stands; (d) an assent cancelled by a counter signature (5.4.5): one whose counter signature is not shown after the assents that complete the Terms. A counter signature shown after them cancels nothing; one unordered against the completion makes the completion a **fork** (5.4.5), and the pointer does not count while it stands.
- **KN-R7. Valid.** Where one ending is met (KN-R2) and no other ending competes with it, a verifier MUST answer **valid**, naming this cMIP, **as shown** (naming the keepers it rests on, or "the acts held" where the Terms name none), with its ground: the act that carries the ending (the pointer's Terms, or the Statements) and who signed (5.5.2(d)).
- **KN-R8. Two endings.** Where two endings are each met with the other left out, a verifier MUST read their order from knots alone (5.5.5, 5.13.4): ending B comes after ending A where B cannot meet the condition counting only those of its signatures not shown after acts of A enough to meet it (PROPOSAL, our reading of 5.5.5 and 5.13.4; §11, F6). Then A ends the agreement and B closes nothing: **valid**, naming A. Where neither comes after the other: **fork**, both shown, neither chosen (5.5.5, 5.12.1); the agreement is not ended until a resolve under a power to resolve settles it (5.12.4; W4-F's resolver, not this cMIP's). Where the order needs an act named and not held: **unchecked** (5.13.3).
- **KN-R9. Not shown.** Where no ending is met by the acts held, and an act not held could still meet it, a verifier MUST answer **not shown**, **as shown**, with its reason (signatures lacking; a pointer's Terms not complete; a line forked, no order shown, 5.12.3), and MUST NOT answer **not valid**: the missing act may exist (5.5.2(e)'s reasoning, 5.5.2(c)).
- **KN-R10. Not valid.** A verifier answers **not valid** for a closing pointer where the bytes of the Terms that carry it show that it can never meet the condition: they name, as signers or agreements, fewer than `k` of the named parties (KN-R5). No act not held can add a name, so the answer rests on no missing act, and carries no "as shown" (PROPOSAL; §11, F3). It answers not valid also under KN-R3. In no other case.
- **KN-R11. Unchecked.** Where a count needs something the verifier lacks (a K7 cMIP, a K3 answer, a party agreement's Terms, a keeper's answer, an act on the way of an order) and the signatures counted without it do not settle the answer, a verifier MUST answer **unchecked**, saying what it lacks (§3.6). Where the verifier lacks this cMIP itself: **unchecked** (5.5.2(g)).
- **KN-R12. No ending reaches a filling.** This cMIP is never asked about a filling (§6, K4), and no answer it gives reaches one: an unknown party's filling stays under the Terms its proof names (5.10.6). A verifier MUST NOT read its **valid** as ending a filling, and an agreement it ends is not dissolved while a filling still applies (5.5.3; W4-E's open-obligation check).

**Answer words it gives** (§3.6): valid, not valid, not shown, unchecked, fork; the qualifier **as shown**. It never gives **invalid** (no case of §4.4 is its), **shown**, **per clock** or **disputed** (an answer resting on a set-aside branch is the grammar's, 5.12.6). COUNTED: each word is given by at least one vector.

## 6. What it never does

Draft 26 keeps, beneath every cMIP (§6): who signed, what names what, a fork, the stated where, an anchoring, the unknown party's protection. This cMIP leaves each whole:

- **Who signed.** It counts signatures only in the names 5.6.1 and 5.1.2 give; it never counts an act for another in its signer's name (5.6.3); a party that did not sign is bound by the ending only as the scheme it agreed to says (5.6.1(c); the ledger, 28 November, 08:58: "The known parties are protected by their signatures, or the signature scheme they agreed to.").
- **What names what.** It reads order only from knots in fields (5.13.1, 5.13.3); a missing act stays unchecked.
- **A fork.** It answers fork and never chooses (KN-R8); it never counts a stopped tip (KN-R6(c)).
- **The stated where.** It counts no act that is not at its where (KN-R6(b)); a pointer's where is its own Terms'.
- **An anchoring.** It reads no time and answers nothing per clock.
- **The unknown party's protection.** Fillings are never counted and never reached (KN-R6(a), KN-R12).

## 7. The header lines a client shows for it

Header draft 1 (TRACED to its template):

- **A3 `ending`**: `conditions exist under` and this cMIP's `mspec`. "Never what the conditions are."
- **D1 `cmip`**, `mspec … in condition`; **D3 `tasks`**: `Agreements K4`; **D4 `fee`**, wherever its specification states one.
- **A1 `parties`**, each `party` and its position: the positions `named` points into.
- On the acts that end it: **C5 `chain`**, an entry of `closing_pointer` written `no longer valid`; **C3 `kind`**, `under` and the K7 cMIP, for a Statement of a kind that ends.

**Lines a person needs to decide, which the header lacks** (INFERRED; §11, H1 and H2): the parameters `named` and `k`. A3 shows that conditions exist, D1 which cMIP; no line shows *two of which three*. Two deals naming this cMIP with `k = 1` and with `k = 3` carry the same header, and words saying "every party must sign" over `k = 1` match every line.

## 8. Stand-ins

Nothing in this cMIP rests on Money. What rests on another layer not ready, each in its own file:

- `stand-ins/declaration-form.md`: **stand-in: declaration form, waits for Development** (draft 26, 5.8.6, §7).
- `stand-ins/spec-hash.md`: **stand-in: a cMIP's name, waits for Development** (encoding 3, "A cMIP's spec hash (Development)"; Development rule 26).
- `stand-ins/test-identities.md`: **stand-in: identities as test names, waits for Identity** (§3.2, **Party**: "by the identifier the Sign layer gives them").

## 9. Vectors

`vectors/ending-k-of-n-named.json`: 37 cases (COUNTED), each a set of acts in draft 26's field names, what the cMIP is given (other sockets' answers), the question, and the answer expected with its word, qualifier and rule. Every rule KN-R1 to KN-R12 is applied in at least one case, and every answer word it gives is expected at least once (COUNTED by the checker's coverage line). **No bytes**: encoding 3 leaves open the keys of the closing pointer (open item 14), of the keepers' cMIP (15) and of the price (21); no case depends on a key. Identities are made-up test names. The checker: `tools/dublaw/launch-set/ending-k-of-n-named/check.mjs`.

## 10. Suite steps

**v38, section 1, step 10**, *"A closing pointer under two of three"*, with this cMIP in the deal's `condition`, `named = [0, 1, 2]`, `k = 2`. Each variant is a vector:

| Variant | Vector | Answer | Pass |
|---|---|---|---|
| Ana and Ben sign a new agreement pointing to the deal, at another keeper | KN-01 | valid, as shown, ending T2, Ana and Ben | **pass** |
| "Ana alone signs such a pointer: it closes nothing" | KN-02 (her Terms name her alone): **not valid**; KN-03 (her Terms name Ben too, unsigned): **not shown** | **pass**: it closes nothing. v38's "the deal stays in force" is human speech: the core says not ended, as shown |
| The old keeper dead | KN-04 | valid: the pointer is at its own Terms' where (5.5.4) | **pass**; the deal's own acts in copies are unchecked, the grammar's, not this cMIP's |
| Without the pointer | KN-05 | not shown | **pass**; "that act binds them" when the keeper returns is the grammar's (5.6.1), not K4's |
| Several pointers | KN-06, KN-07 | the third film's deal: valid; the fourth's, the default: not shown, by default | **pass** |
| An agent signs for the giver | KN-08 | valid: Eve's assent counts in Ben's name | **pass**, on our reading of 5.5.4 (§11, F4) |

"Cy was protected by the scheme of signatures Cy agreed to": translated, as the report's line 12 does, to "that agreement's ending condition"; Cy is bound by the ending and by nothing in the new agreement (5.6.1(c)). **Pass.**

Companion scenarios that run on the same stand-in, written as vectors: 8.3 (KN-23), 8.4 (KN-22), 8.7 (KN-33), 8.8 (KN-24); 8.15 and 8.28 are told the same way and need no more. The report's line 13, the band and the venue (KN-29): a deal naming the venue alone among `named`, `k = 1`, can still end after the band has ended, where the default cannot.

## 11. Friction and breaking

Each with the rule's number and our lean, INFERRED.

- **F1, 5.5.2(a) and 5.5.4: do Statements and pointers add up, and do Statements of different ending kinds?** The core gives the cMIP "the acts that would end the agreement and the signatures counted on them" and says each pointer meets the condition "by its own"; it does not say whether two parties' Statements of two different ending kinds, or a Statement and a pointer's assent, make one ending. *Lean*: pointers alone; Statements together (KN-R4). Another honest reader could group Statements by kind and content, and then find forks we do not.
- **F2, §4.4: parameters out of form make no case.** Terms whose K4 socket holds parameters this cMIP cannot read are not invalid (no case of §4.4 names a socket's parameters); under KN-R3 they can never end, and no closing pointer can close them. *Lean*: a client refuses to sign Terms whose socket's parameters its cMIP's text declares out of form (conformance); or the core adds a case. Breaking for a careless deal.
- **F3, 5.5.2(c) and (e): "not valid" and "the missing act may exist".** 5.5.2(c) has a signature-counting cMIP answer "as shown"; 5.5.2(e) answers not shown "where one is lacking" because "the missing act may exist". Where the pointer's own Terms name too few of the parties, no missing act can exist. *Lean*: **not valid** without "as shown" (KN-R10). Two honest builders differ here: our every-known-party cMIP keeps the default's "not shown" in the same case.
- **F4, 5.5.4: "counted in their signers' names".** An agent's assent for the giver (v38 1.10) is signed by the agent and counts, by 5.6.3, never in the agent's name. *Lean*: read "the name 5.6.1 counts it in" (KN-R5). The report's line 11 asks the same and is unanswered since 5.6.2 left.
- **F5, 5.5.4 and §3.2: a filling as a signature on a pointer.** Read literally, an assent that fills a spot of the new Terms "counts in that signer's name" (5.4.3) and so signs their pointer: a known party of the old deal buying through the new deal's spot would close the old one. *Lean*: breaking; only parties the pointer's Terms name as signers or agreements sign it (KN-R5). The core should say so in 5.5.4.
- **F6, 5.5.5: which act of an ending must be "shown after".** 5.5.5 says the later act is after the ending where it is shown after "at least one act of every such set"; for a pointer, the later "act" is several (its Terms and assents). *Lean*: KN-R8's reading (the later ending cannot be met by its signatures not shown after the earlier). Another reader may ask only the Terms act to be after.
- **F7, 5.7.2: a line forked by a Statement of a kind that does not end.** Ben's unrelated Statement, naming the same `previous`, stops his ending Statement (KN-17). That is the core's, and right; a client should warn before a second act from the same `previous`.
- **F8, 5.1.2 and 5.5.3: an ended party agreement stops signing for ever.** k-of-n lets the other named parties end without it (KN-29), which is the report's line 13. The ledger's "That agreement cannot come to an end unless all parties agree" (28 November, 15:31) reads against a deal of which an agreement is a party and whose `k` leaves it out: our question to him.
- **H1, header A3: the parameters have no line.** The header never shows `named` or `k`: it misleads where the words state a number the parameters do not. *Lean*: a line for a socket's parameters as its cMIP's text declares them shown (the MICS's).
- **H2, header A1 and encoding 3: positions count from 0 in the bytes (E13), from 1 in the header companion's examples** ("parties 1 [S], 2 [P]"). A person reading A1 and a client writing `named` can be one off. *Lean*: the header says from 0, or shows `named` translated as A1 lines.
