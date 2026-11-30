# Encoding 3, read by a second stranger

30 November 2026. Written by a session that had never seen MOR's code, for the codemeister. It read one text and wrote bytes from it, so that someone else's bytes can be laid beside these. Nothing here is a decision; where the text left a choice, both readings are written and the question is listed at the end.

**What was read, and nothing else:** `docs/agreements-from-scratch/encoding-3.md` at commit df056f6d (branch `claude/draft-26-outline-vbtvu7`), and Identity draft 16, Part three, "Encoding and conventions", for deterministic CBOR. Draft 26 itself was not opened: no sentence of encoding 3 that these examples rest on sent the stranger there. No code, vector, builder, sheet or tool folder was opened.

**Warning, in the words of Nobody, allegedly:** "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it's always a cMIP". These bytes are test data for comparing two readings of a draft. They are not acts of a running system.

## In plain words

An act of Agreements is a small numbered map, written in deterministic CBOR. The files here hold, for nine examples the codemeister gave, the bytes of that map alone: before signing, without the outside of the act, without `prev`, position or running summary. Each fingerprint written `H(x)` is the SHA-256 of the ASCII label `x`, test data standing in for an act id, an identity hash or a spec hash.

For each example the stranger also says what encoding 3's checker answers: **passing**, **rejected** (naming the E-rule), or **invalid** (naming the grammar rule and case). None of the nine is invalid by its own bytes. Five examples could be written two ways, or not as asked; each reading has its own entry (Y2-a, Y2-b, and so on).

- `encode.py` writes the bytes. Python, standard library only. It carries its own CBOR encoder and sorts every set as E18 says.
- `payloads.json` is what it writes: for each example its description, its CBOR diagnostic form, its hex, and the answer read for it.
- Run `python3 encode.py` twice: the file is the same both times (checked: same SHA-256 after two runs).

## The fingerprints (test data)

| Label | SHA-256 of the ASCII label |
| --- | --- |
| `H(test:ana)` | `3d300919d311bae5a1e004bf3f372b510282a66189d429d57e25da77c540e132` |
| `H(test:ben)` | `fda93b89df34f7ac7ef674dcbb874f2af8149af6c318f9ff49c13d2ec0c275a3` |
| `H(test:words-1)` | `a73c9fc38d0b7df75dbc6d786546fb3013845c1daaf6c16c635e4b16e5072355` |
| `H(test:cmip-k1)` | `b0ca6576d110189908dd10c65786e3263fe708459163c550e6391bd9cc65b47d` |
| `H(test:cmip-k9)` | `2fbc63901d5af04a630528a5344c740a45c1ae5e783211134b7c82f12bed664a` |
| `H(test:keeper-1)` | `dddac84b6e1ab73233013f9d6a6f186e55f6f417de200ddc7574aab756293cea` |
| `H(test:keeper-2)` | `92ebad837b7f32a9340656a4e50ba9f99bffc66b3e9d8965783d5f75fb764f7a` |
| `H(test:root-a)` | `ce4df0712b0b53a31628b699e5fa3fa15bb6aa1ba772cdcf453c60a09c0fd8e1` |
| `H(test:root-b)` | `875fe935d4c2ff44531166abf9d1eea848a54f6f21f1cfbba7aad634f66012d5` |
| `H(test:unit-1)` | `01d6460e7ccbd92d683ea2b6aa8b5581785ea6ec317a10afa67f1382ea218787` |
| `H(test:terms-1)` | `c755396de85a8ce4eb3a8d7d5f783280321d681876855a8649b6bce5bd9b02d5` |
| `H(test:operator-1)` | `a0698a309e9a1e308f14ddceebe37e9348c4606dd072ed5287778345a2943ac6` |

## How the bytes were made

**Deterministic CBOR** (Identity draft 16, Part three, "Encoding and conventions"): every integer in its shortest form; definite lengths; map keys "distinct and ordered by the bytewise lexicographic order of their encodings"; one data item. All keys here are below 24, so they are one byte each and sort as numbers. A 32-byte fingerprint is `58 20` then the bytes. `null` is `f6`. 1500 is `19 05 dc`.

**The pieces, as encoding 3 writes them:**

- A socket (E7): `[cmip, params]`, and "a cMIP that takes none is given `null` (its parameters are still written: there is one form)". So every socket here is `[H(...), null]`.
- A party (E9): `[0, signer]` for a signer by identity hash.
- The body (E8): `[words, socket]`, `words` the act id of the Text act.
- Authors (E13): positions in `parties`, counted from 0. "Authors: ana" is `[0]`.
- `previous` (E17): `[]` for none, in Terms (key 19) and in a Statement (key 6).
- Sets (E18): `authors`, `relies_on`, `powers`, `resolves`, the keeper field (key 8) and `closing_pointer` (key 21) are "in the bytewise lexicographic order of their deterministic encodings". Every entry of the sets here is a 34-byte encoding with the same two-byte prefix, so the order is the order of the hashes themselves. The script sorts; it does not copy the writer's order.
- The keepers' socket: Terms key 20. The closing pointer: key 21, `[+ hash]`. The price: key 22, `[unit, value]`. An assent's role: Statement key 12, a bare `uint`.

**A thing to know when comparing.** The labels given happen to sort in the order the writer listed them: `H(test:keeper-2)` (`92eb…`) comes before `H(test:keeper-1)` (`ddda…`), and `H(test:root-b)` (`875f…`) before `H(test:root-a)` (`ce4d…`). So Y1 and Y3 cannot tell a writer who sorts from one who copies the list as given. Labels whose hashes fall the other way would.

## The examples

The hex is in `payloads.json`; here is each in CBOR diagnostic form, with the answer read.

### Y1: a first Terms act. **Passing.**

```
{2: [[0, H(test:ana)], [0, H(test:ben)]],
 3: [0],
 4: [H(test:words-1), [H(test:cmip-k1), null]],
 8: [H(test:keeper-2), H(test:keeper-1)],
 19: [],
 20: [H(test:cmip-k9), null]}
```

Alone, the checker's step 6 finds no fault and step 7 no case: every cMIP and the words are 32 bytes (case 2); there is no role (case 3); the one author, position 0, names a signer (case 5), and the signer, taken to be ana, is a party `[0, signer]`. Checked beside held acts, E25 would give a note (5.2.5, unchecked) where the Text act `H(test:words-1)` names is not held.

### Y2: Y1 without the keepers

Two readings. Encoding 3, section 4, key 20: "It is written only beside key 8. Key 20 without key 8 is **rejected** under E19". So what happens to key 20 decides the answer.

- **Y2-a**, key 8 removed and key 20 kept. **Rejected, E19.**

  ```
  {2: [[0, H(test:ana)], [0, H(test:ben)]], 3: [0],
   4: [H(test:words-1), [H(test:cmip-k1), null]], 19: [], 20: [H(test:cmip-k9), null]}
  ```

- **Y2-b**, keys 8 and 20 both removed. **Passing.** No keeper is the field left out (E18: "A list with nothing in it is left out: absent means none").

  ```
  {2: [[0, H(test:ana)], [0, H(test:ben)]], 3: [0],
   4: [H(test:words-1), [H(test:cmip-k1), null]], 19: []}
  ```

### Y3: Y1 without the keepers' socket, with a closing pointer. **Passing.**

```
{2: [[0, H(test:ana)], [0, H(test:ben)]], 3: [0],
 4: [H(test:words-1), [H(test:cmip-k1), null]],
 8: [H(test:keeper-2), H(test:keeper-1)],
 19: [],
 21: [H(test:root-b), H(test:root-a)]}
```

Key 21 is "`[+ hash]`: the roots of the agreements these Terms attempt to dissolve … sorted, each once (E18)". The keepers stay, with no socket: 5.8.3's default applies (E7: "An **empty socket is the field left out**").

### Y4: Y1 without the keepers' socket, with a price. **Passing.**

```
{2: [[0, H(test:ana)], [0, H(test:ben)]], 3: [0],
 4: [H(test:words-1), [H(test:cmip-k1), null]],
 8: [H(test:keeper-2), H(test:keeper-1)],
 19: [],
 22: [H(test:unit-1), 1500]}
```

Key 22: "`amount = [ unit: hash, value: uint ]`", held once.

### Y5: an assent by ben, within Terms `H(test:terms-1)`, filling the role at position 1. **Passing.**

```
{1: H(test:terms-1), 2: 0, 6: [], 12: 1}
```

Section 5, key 12: "the role's position in the `parties` of the Terms its `terms` names, counted from 0 … It is written bare". Alone, the Statement passes: "A Statement shows no case of invalid by itself". Whether position 1 is a role of those Terms is not the checker's: "A position that names no role of those Terms (beyond the list, or an entry that names a signer or an agreement) is the K5 cMIP's, answered **not valid**; it is no case of invalid here". Beside held acts, E27 gives a note (5.2.4, unchecked) where `H(test:terms-1)` is not held, and case 9 (invalid, 5.2.4) where it is held and is not a Terms act of this encoding.

### Y6: Y5, but a counter signature instead of an assent

Two readings, because Y5 carries the role field, and section 5 says of key 12: "Only in an assent (kind 0). A Statement of any other kind that carries key 12 is **rejected** under E20".

- **Y6-a**, kind 1 with key 12 kept. **Rejected, E20.**

  ```
  {1: H(test:terms-1), 2: 1, 6: [], 12: 1}
  ```

- **Y6-b**, kind 1 with key 12 dropped. **Passing.** The one way a counter signature can be written.

  ```
  {1: H(test:terms-1), 2: 1, 6: []}
  ```

### Y7: Y3, with `relies_on` naming `H(test:root-a)`. **Rejected, E18.**

```
{2: [[0, H(test:ana)], [0, H(test:ben)]], 3: [0],
 4: [H(test:words-1), [H(test:cmip-k1), null]],
 5: [H(test:root-a)],
 8: [H(test:keeper-2), H(test:keeper-1)],
 19: [],
 21: [H(test:root-b), H(test:root-a)]}
```

E18, "Closed and relied on": "One root in both `closing_pointer` (key 21) and `relies_on` (key 5) of the same Terms is rejected under this rule: the act says, in its own bytes, that the agreement is no longer valid and that it still stands". The bytes are written so that a checker can be shown to reject them.

### Y8: Y1 whose two keepers are two relays run by one operator, `H(test:operator-1)`

This cannot be written as asked. E6: "**Until their rewrites give it**, the 32 bytes are the identity hash of the relay's operator … **labelled a stand-in** … Two relays of one operator are two keepers (answer 9 …). *What that means for the stand-in: two relays sharing one operator cannot be told apart by it. Both have the same 32 bytes, so Terms cannot name both as keepers (the same identifier twice is rejected under E18)*". So the text itself says the two readings:

- **Y8-a**, the stand-in written twice, once per relay. **Rejected, E18** ("An entry out of order, or twice, is rejected").

  ```
  {2: [[0, H(test:ana)], [0, H(test:ben)]], 3: [0],
   4: [H(test:words-1), [H(test:cmip-k1), null]],
   8: [H(test:operator-1), H(test:operator-1)],
   19: [], 20: [H(test:cmip-k9), null]}
  ```

- **Y8-b**, the stand-in written once. **Passing**, but it names one keeper, not two: the bytes cannot say what Y8 asks.

  ```
  {2: [[0, H(test:ana)], [0, H(test:ben)]], 3: [0],
   4: [H(test:words-1), [H(test:cmip-k1), null]],
   8: [H(test:operator-1)],
   19: [], 20: [H(test:cmip-k9), null]}
  ```

### Y9: Y1 with a receiver, `H(test:ben)`

A receiver has no field and no form under encoding 3. Section 2, the retired table: "Terms key 10 | `receiver` (E12); the receiver moved to Money … | rejected (E4)". E12: "*Retired* (the receiver's form …). The receiver left draft 26 for Money; Terms key 10 is rejected (E4), and the number E12 is not given again". So whatever is written in key 10, the act is rejected under E4; and a receiver written nowhere is just Y1. Two readings of "with a receiver", both rejected:

- **Y9-a**, key 10 holding ben's identity hash bare. **Rejected, E4.**

  ```
  {2: [[0, H(test:ana)], [0, H(test:ben)]], 3: [0],
   4: [H(test:words-1), [H(test:cmip-k1), null]],
   8: [H(test:keeper-2), H(test:keeper-1)],
   10: H(test:ben),
   19: [], 20: [H(test:cmip-k9), null]}
  ```

- **Y9-b**, key 10 holding the retired E12's form, as section 11's item 18 records it ("The receiver's two forms are `[0, position]` and `[2, root]`"): `[0, 1]`, ben being at position 1. **Rejected, E4.**

  ```
  {2: [[0, H(test:ana)], [0, H(test:ben)]], 3: [0],
   4: [H(test:words-1), [H(test:cmip-k1), null]],
   8: [H(test:keeper-2), H(test:keeper-1)],
   10: [0, 1],
   19: [], 20: [H(test:cmip-k9), null]}
  ```

## The answers in one table

| Example | Act | Answer | Rule |
| --- | --- | --- | --- |
| Y1 | Terms | passing | |
| Y2-a | Terms | rejected | E19 (key 20 without key 8) |
| Y2-b | Terms | passing | |
| Y3 | Terms | passing | |
| Y4 | Terms | passing | |
| Y5 | Statement | passing | |
| Y6-a | Statement | rejected | E20 (key 12 outside an assent) |
| Y6-b | Statement | passing | |
| Y7 | Terms | rejected | E18 (a root closed and relied on) |
| Y8-a | Terms | rejected | E18 (the same identifier twice) |
| Y8-b | Terms | passing | (names one keeper) |
| Y9-a | Terms | rejected | E4 (retired key 10) |
| Y9-b | Terms | rejected | E4 (retired key 10) |

"Passing" is the answer for the payload alone, under the act around it being as E1 asks (signer ana for the Terms, ben for the Statements). The notes a checker gives beside held acts (E25's on the words, E27's on the Terms a Statement names) are listed under each example.

## Gaps and places where the text seems to say two things

1. **A sole author must name the signer.** E13: "No Terms are invalid for leaving their signer out of `authors` (5.3.1)." But E19: "`parties`, `authors` and `body` (2, 3, 4) are required in every Terms act", and E18: "An empty list is rejected." So Terms whose only author is their signer have to write the signer's position in `authors` (Y1's `[0]`): the bytes cannot leave the signer out there. Not a contradiction, but a reader who takes E13 alone would try to write `authors` empty or absent, and be rejected.
2. **"Without the keepers" and the keepers' socket.** Section 4: "Key 20 without key 8 is **rejected** under E19." The codemeister's Y2 does not say what becomes of key 20; Y2-a and Y2-b write both.
3. **A counter signature "instead of" an assent that carries `role`.** Section 5: "A Statement of any other kind that carries key 12 is **rejected** under E20." Y6-a and Y6-b.
4. **Two relays of one operator.** E6 says in one breath "Two relays of one operator are two keepers" and "Terms cannot name both as keepers (the same identifier twice is rejected under E18)". The text knows this and marks it "A note for the Identity and Envelopes rewrites". Y8 cannot be written as asked; Y8-a and Y8-b.
5. **A receiver has no form.** E12 is retired and key 10 "rejected (E4)". Y9's bytes are a guess at what a writer who ignored the retirement would put there; the answer does not depend on the guess.
6. **The order of the sets is not exercised** by the labels given (see "A thing to know when comparing"): the sorted order and the writer's order coincide for Y1 and Y3.
7. **The keeper's identifier is a stand-in.** E6: the 32 bytes "are the identity hash of the relay's operator … **labelled a stand-in**". `H(test:keeper-1)` and `H(test:keeper-2)` in Y1 are read as two such stand-ins, which is to say two operators' identity hashes. Nothing in the bytes labels them a stand-in: the label is the text's, not the act's.
8. **E27's note and Y5.** Y5's `H(test:terms-1)` is a test label, so no held act answers to it. Alone, the Statement passes; beside held acts it would carry E27's note ("unchecked, naming 5.2.4 and the act lacking"). The task asked for payloads alone, so the answer given is "passing".
9. **What "passing" rests on outside the payload.** E1's checks (signer on the outside, signature over the act id, `prev` present) and E2's (spec hash `SPEC_DRAFT_26`, type 0 or 1) are not in these bytes. Every "passing" above assumes them met.

## Questions for the codemeister, in one batch

1. Y2: did you mean key 8 alone removed (Y2-a, rejected E19) or keys 8 and 20 together (Y2-b, passing)?
2. Y6: should the counter signature keep Y5's `role` field (Y6-a, rejected E20) or drop it (Y6-b, passing)?
3. Y8: was the point that the stand-in collides (Y8-a, rejected E18), or did you want two distinct keeper identifiers for two relays, which E6's stand-in cannot give?
4. Y9: was "cannot be written" the expected answer, or did you want a particular value in key 10? Both forms written are rejected under E4 either way.
5. Y1: the Terms act's signer is taken to be ana (the one author). Is that right? `authors` is `[0]` and names no one else.
6. Should these payloads be compared as the bare map (as written here), or as the locked inside around it with `prev`, position and running summary? The task said the payload alone; that is what is here.
7. For "passing", do you want the notes a checker would give beside held acts (E25 on the words, E27 on the Terms a Statement names) listed as part of the answer, or only the verdict for the act alone, as done here?
8. The labels given sort in the writer's order by chance (keeper-2 before keeper-1, root-b before root-a). Do you want a second pair of labels whose hashes fall the other way, so that the sort rule is exercised?
9. Draft 26 was not opened: no sentence relied on sent the stranger there. If a rule cited above (5.2.4, 5.3.1, 5.8.3, 5.10.2) should have been read in draft 26 itself for one of these examples, say which.
