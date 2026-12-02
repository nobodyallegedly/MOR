# Encoding 3, third stranger: payloads from the text alone

## In plain words

This folder holds the bytes one reader wrote from one text: `docs/agreements-from-scratch/encoding-3.md` at commit `fa209841` (branch `claude/draft-26-outline-vbtvu7`). For each of nine examples it gives the payload of the act, before signing and without the act around it, as hex. It also says what encoding 3 answers for that payload: pass, rejected (and the E-rule), or invalid (and the case). The reader opened only that text and Identity draft 16, Part three, "Encoding and conventions" (deterministic CBOR). No code, vector or earlier stranger's work was read. The point is to compare these bytes with someone else's.

What came out, in short:

- Y1, Z1 and Z4 pass. Z2 is rejected under E28, and Z3 under E14.
- **Y6 and everything built on it (Z5, Z6, Z7) are rejected.** The examples give a counter signature a role position, and encoding 3 allows `role` (key 12) only in an assent. So Z5 does not test `for` on its own. Z6 and Z7 each carry two faults, and encoding 3 does not fix which fault a checker names first.
- **Second round** (the codemeister's answers): Y6 was meant as an assent. Y6, Z5, Z6 and Z7 stay as the record. Three examples are added, each with one fault at most: Z5b passes; Z6b is rejected under E11; Z7b is rejected under E4. Encoding 3 lets an assent be made for an agreement, so all three are assents (kind 0).
- Nothing came out invalid. Each act is checked alone, and nothing here is wrong in a way a single act can show as invalid.

`H(x)` is the SHA-256 of the ASCII label `x`. **It is test data**: these are not real identities, acts or specifications.

Run `python3 encode.py` (standard library only). It writes `payloads.json`. Two runs wrote the same bytes (second round: `sha256sum payloads.json` gave `246e17e3…475952` both times).

## How each payload is written

- Deterministic CBOR (Identity 16, "Encoding and conventions"): shortest heads, definite lengths, map keys in bytewise order of their encodings (here, numeric order: every key is below 24), `null` is `f6`.
- A socket is `[cmip, params]`, with `null` for a cMIP that takes no parameters (E7).
- Sets (E18) are in the bytewise order of their entries' encodings. `parties` keeps the writer's order.
- `SPEC_DRAFT_26` is used exactly as E2 gives it, `07d1fb0455d1fbe307d153f9c8d612cbd7caf584fcd959a72183faa1348f1456`, and is not recomputed ("A writer uses the hash as given here, never one recomputed from a copy of their own").

## The examples

Hex for every example is in `payloads.json`. Below, the CBOR diagnostic form, with test hashes shown by their labels.

**Y1, Terms (type 0): pass.**
```
{2: [[0, H(test:ana)], [0, H(test:ben)]],
 3: [0],
 4: [H(test:words-1), [H(test:cmip-k1), null]],
 8: [H(test:keeper-2), H(test:keeper-1)],
 19: [],
 20: [H(test:cmip-k9), null]}
```
The signer is ana (the codemeister's answer 8). Encoding 3 says "The act's signer … is its first author" (E13), and ana is a party `[0, signer]`, so 5.3.1 is met. The keepers are sorted as E18 asks. The writer's order (keeper-2, then keeper-1) happens to be the sorted order already: `92eb…` comes before `ddda…`. So "as the writer lists them" gives only one reading. Had the order differed, the listed order would be rejected under E18 ("An entry out of order, or twice, is rejected").

**Y6, Statement (type 1): rejected, E20.**
```
{1: H(test:terms-1), 2: 1, 6: [], 12: 1}
```
Kind 1 is `counter_signature`. Key 12 is `role`. E20: "`role` (12) is written only in an assent (kind 0); in a Statement of another kind it is rejected." Section 5: "A Statement of any other kind that carries key 12 is **rejected** under E20."

**Z1, Terms: pass.**
```
{… Y1 …, 7: [[[H(test:spec-other), 7], [H(test:cmip-k3), null]]]}
```
The sort is the pair `layer-type = [spec: hash, type: uint]` (E14). What `spec` names is not held, so E28 gives a note ("unchecked, naming §4.2 (`powers`) and the 32 bytes of `spec`"). See questions 3 and 4.

**Z2, Terms: rejected, E28.**
```
{… Y1 …, 7: [[[SPEC_DRAFT_26, 7], [H(test:cmip-k3), null]]]}
```
E28: "A pair whose `spec` is `SPEC_DRAFT_26` itself, the 32 bytes E2 gives, is **rejected**, under E28."

**Z3, Terms: rejected, E14.**
```
{… Y1 …, 7: [[[H(test:spec-other), 7, 0], [H(test:cmip-k3), null]]]}
```
E14: "**Rejected under E14**: a pair of any length but two".

**Z4, Terms: pass.**
```
{… Y1 …, 7: [[H(test:cmip-k7), [H(test:cmip-k3), null]]]}
```
E14: in a power, a K7 kind is a bare `hash`, a byte string (major type 2). It is not E15's socket `[cmip, params]`. If it were written as `[H(test:cmip-k7), null]`, it would be read as a pair (major type 4), and rejected under E14 because the second item is not an unsigned integer. That is a trap for a writer, not a second reading: E14's CDDL gives `hash`.

**Z5, Statement: rejected, E20.**
```
{1: H(test:terms-1), 2: 1, 4: [2, H(test:root-a)], 6: [], 12: 1}
```
`for` is well formed (E11, `[2, root: hash]`). The fault comes from Y6: key 12 in a counter signature.

**Z6, Statement: rejected, E20 and E11. Which one a checker names is not fixed.**
```
{1: H(test:terms-1), 2: 1, 4: [0, H(test:ben)], 6: [], 12: 1}
```
`[0, signer]` in `for` is retired and rejected under E11. Key 12 is rejected under E20. Section 9: "Where an act is rejected for several faults, the checker names the first it meets and stops; which one is not fixed by this text, so each rejected vector has one fault only."

**Z7, Statement: rejected, E4 and E20. Which one a checker names is not fixed.**
```
{1: H(test:terms-1), 2: 1, 4: [2, H(test:root-a)], 5: H(test:terms-1), 6: [], 12: 1}
```
Key 5 (`under`) is retired and rejected under E4. Key 12 is rejected under E20. Key 5's value is written as a bare 32-byte hash. Encoding 3 no longer gives its form (see question 5). Any value is rejected under E4 alike.

## Second round: Z5b, Z6b, Z7b (the codemeister's examples, one fault at most)

**May an assent be made for an agreement?** Yes, as far as encoding 3 says. Section 5's CDDL gives `? 4 => who` to every Statement, with no kind named. E20 says only "`for` (4) is written alone, or not at all". E20 names the kinds that may not carry `content`, `role`, `resolves` and `continues`, and names no kind that may not carry `for`. Its sentence "A resolve MAY carry `for`" names the resolve and excludes no other kind. So the three are written as assents (kind 0).

**Z5b, Statement: pass.**
```
{1: H(test:terms-1), 2: 0, 4: [2, H(test:root-a)], 6: [], 12: 1}
```
Whether position 1 names a role of those Terms is "the K5 cMIP's, answered **not valid**; it is no case of invalid here, and the checker gives none" (section 5, key 12). The Terms that `terms` names are not held, so if notes are given for a lone act (question 3), E27 gives one: unchecked, naming 5.2.4.

**Z6b, Statement: rejected, E11.**
```
{1: H(test:terms-1), 2: 0, 4: [0, H(test:ben)], 6: [], 12: 1}
```
E11: "`[0, signer: hash]` among it … rejected, under E11".

**Z7b, Statement: rejected, E4.**
```
{1: H(test:terms-1), 2: 0, 4: [2, H(test:root-a)], 5: H(test:terms-1), 6: [], 12: 1}
```
Section 5: "a Statement that carries key 5 is rejected (E4)". `under` is a bare hash under key 5, as the codemeister asked.

## Gaps, and places where encoding 3 seems to say two things

1. *(Answered by the codemeister: an assent was meant; see the second round.)* **Y6's `role` in a counter signature.** The examples give a counter signature "the role position 1", and E20 rejects it. As a result Z5, Z6 and Z7 do not test what they seem to test: Z5 is rejected without reaching `for`, and Z6 and Z7 carry two faults each.
2. *(Answered: Z5b, Z6b and Z7b each carry one fault at most.)* **Two faults, one answer.** Section 9 says which fault is named "is not fixed by this text, so each rejected vector has one fault only". Z6 and Z7 are such two-fault acts, so their single `rule` cannot be compared across two writers.
3. **Notes for a lone act.** Section 9, step 7.1 gives E25's and E28's cases only "with several acts". Step 8 lists E25's note ("the act `body` names not held…") and E28's note with no such qualifier. E7 opens with "A checker handed several acts reads them as the acts a verifier holds." So it is unclear whether Y1, Z1 and Z4, each checked alone, pass with a note (5.2.5 for the words; §4.2 for Z1's pair) or with none. The answer in `payloads.json` is "pass" either way, and the note is described as conditional.
4. **The E28 note's rule.** E28: the note names "§4.2 (`powers`) … whether it names 5.2.6 instead is a question". Encoding 3 itself leaves this open.
5. *(Answered: a bare hash under key 5.)* **`under`'s form.** Z7 asks for `under` "naming H(test:terms-1)". Encoding 3 retires key 5 and gives no form for it any more ("A Statement's key 5 | `under`, the Terms giving the power"). It was written here as a bare `hash`. The verdict (E4) does not depend on the form, but the hex does.
6. **The pair's `spec`: spec hash or Text act id (seems to say two things).** E28's third bullet: "while the stand-in stands, a writer puts that layer's spec hash in the pair's `spec`". E28's second bullet, though, has the checker "look for an act held whose act id is `spec`", and find the Terms invalid under 5.2.6 when that act is not a Text act. E5's table says the same field is "its Text act id; while E28's stand-in stands, its spec hash". Under the stand-in, a spec hash is not an act id, so the second bullet's lookup would almost never find anything. Z1's bytes do not change, but its note's wording does.
7. **Section 11, item 33.** Item 33 reads **Taken**, yet keeps P19's line "the case stays open here until it is written". Presumably this is just the record, but read alone it says both.
8. *(Answered: the signer is ana.)* **Y1's signer.** The examples name the authors but not the act's signer.

Questions 3, 4, 6 and 7 are about the text. The codemeister takes them to the MOR lead and gives no reading.
