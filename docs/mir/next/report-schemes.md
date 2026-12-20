# The rewrite: two founding schemes, one per key. The writing session's report

*A record of work, the writing session's. Nothing in it is a decision. One pass on `docs/mir/next/MIR.md`, the frame and Identity, placing the decision of Nobody, allegedly, of 18 to 20 December, read from the ledger entry "The chain key is post-quantum: a decision made, written in the paper, and lost on the way to the text" (`docs/decisions.md` on main at 4a8b717b), every "Then" to the last (20 December, 11:35). His words are his; the "Arrived at" and "The lead's" lines are the lead's readings, to check. Nothing else of the MIR was opened: not `docs/mir/MIR.md`, not `spec/`. No byte, no code, no vector was changed.*

## In plain words

An identity has two keys. The signing key signs the everyday acts; the chain key signs only rotations and is committed, by hash, one rotation ahead. Until now the text let either key be of any of three founding schemes, or of any scheme published later as a specification and named by its fingerprint, and a verifier that did not implement a scheme answered "unchecked". Now the keys are fully specified: the signing key is of scheme 1 (Schnorr over secp256k1, BIP-340), the chain key of scheme 2 (SLH-DSA-SHA2-128s, FIPS 205, a hash-based post-quantum scheme). Scheme 3 is named and not given, and its number is never reused. A fingerprint never names the scheme of an identity's key; it remains in the bytes, and for signatures inside payloads as a cMIP or an agreement defines them. Every verifier implements both schemes, so no act is unchecked for its scheme. A post-quantum scheme for the signing key is MOR2's. No byte moves: the CBOR form `scheme = 1 / 2 / 3 / hash` keeps its shape; what a verifier answers changes. A signature whose scheme is 3 or a hash, a signing key not on 1, or a chain key commitment not on 2, makes the act invalid.

## The places changed, each with its old and new sentence

Entries 1 to 18 are the pass as briefed. Entries 19 to 26 are the fixes made after the reviewer's findings (below), each named for its finding.

1. **Frame §3, How an act is signed.**
   - Was: A verifier that does not implement the scheme MUST NOT treat the act as valid: it answers **unchecked** (§5).
   - Now: Every verifier implements both founding schemes (§9); no act is unchecked for its scheme.
2. **Frame §3, The shape of an act, the signature line.**
   - Was: The scheme is an unsigned integer, 1, 2 or 3, naming a founding scheme, or a hash, the fingerprint of a specification that defines a scheme; the key and the signature are byte strings. The founding schemes, and the length of the key and of the signature under each, are Identity's.
   - Now: The scheme is an unsigned integer, 1, 2 or 3, or a hash, the fingerprint of a specification; the key and the signature are byte strings. In an act's signature the scheme is 1 or 2, naming a founding scheme; a signature whose scheme is 3 or a hash is invalid. The founding schemes, which of an identity's keys each is tied to, and the length of the key and of the signature under each, are Identity's.
3. **Frame §3, Opening, the last sentence.**
   - Was: A verifier that does not implement the act's signature scheme answers unchecked only where no other rule that applies to the act fails.
   - Now: (removed)
4. **Frame §5, unchecked.**
   - Was: an act it does not hold or holds in part, a scheme, a cMIP or a Module it does not implement,
   - Now: an act it does not hold or holds in part, a cMIP or a Module it does not implement,
5. **Frame §9, The founding signature schemes.**
   - Was: - **The founding signature schemes** are numbered 1, 2 and 3, and the numbers do not change. No post-quantum signing scheme is specified in this version; a scheme published as a specification is named in the signature by its fingerprint, and an act under a scheme a verifier does not implement is unchecked (§3, How an act is signed).
   - Now: - **The founding signature schemes** are two, each tied to one of an identity's keys: scheme 1 is the signing key's, scheme 2 the chain key's (Identity, §3, Identity's conventions). Scheme 3 is named and not given, and its number is never reused; the numbers do not change. Every verifier implements both. A post-quantum signing scheme is MOR2's; none is specified in this version. A scheme published as a specification is not an identity's: its fingerprint names it only for a signature inside a payload, as a cMIP or an agreement defines it, never for the key that signs an act.
6. **Identity §2, Signing key.**
   - Was: - **Signing key**: the key that signs an identity's acts outside its identity chain. It is declared, with its scheme, by the chain act that binds it, and signs for the identity until the next rotation binds another.
   - Now: - **Signing key**: the key that signs an identity's acts outside its identity chain. It is a key of founding scheme 1, declared by the chain act that binds it, and signs for the identity until the next rotation binds another.
7. **Identity §2, Chain key.**
   - Was: - **Chain key**: the key that signs an identity's rotations, and nothing else. It is committed before it is used:
   - Now: - **Chain key**: the key that signs an identity's rotations, and nothing else. It is a key of founding scheme 2, committed before it is used:
8. **Identity §3, The chain key commitment.**
   - Was: The scheme's bytes are one byte holding the number of a founding scheme, or the 32 bytes of the fingerprint of a specification that defines a scheme. A verifier MUST compute it
   - Now: The scheme's bytes are one byte holding the founding scheme's number, 2, the chain key's (rules 1 and 27). A verifier MUST compute it
9. **Identity §3, The signature schemes, the table.**
   - Was: | scheme | name | public key | signature | used by |
     | --- | --- | --- | --- | --- |
     | 1 | Schnorr over secp256k1 (BIP-340) | 32 bytes, x-only | 64 bytes | signing keys |
     | 2 | SLH-DSA-SHA2-128s (FIPS 205) | 32 bytes | 7,856 bytes | chain keys |
     | 3 | SLH-DSA-SHA2-128f (FIPS 205) | 32 bytes | 17,088 bytes | chain keys |
     | a fingerprint | as the specification defines | as defined | as defined | either, as the specification says |
   - Now: | scheme | name | public key | signature | used by |
     | --- | --- | --- | --- | --- |
     | 1 | Schnorr over secp256k1 (BIP-340) | 32 bytes, x-only | 64 bytes | the signing key |
     | 2 | SLH-DSA-SHA2-128s (FIPS 205) | 32 bytes | 7,856 bytes | the chain key |
10. **Identity §3, The signature schemes, the sentences under the table.**
   - Was: A signature under scheme 2 or 3 is made in FIPS 205's pure mode, with no pre-hash, over the 32 bytes of the act id, with the context string `MOR`. A key or a signature of a founding scheme whose length is not the table's makes the act invalid. No check turns on the column "used by": a rotation's validity never depends on the scheme of the signing key it installs, and either SLH-DSA variant may serve for a chain key, the client choosing.
   - Now: A signature under scheme 2 is made in FIPS 205's pure mode, with no pre-hash, over the 32 bytes of the act id, with the context string `MOR`. A key or a signature of a founding scheme whose length is not the table's makes the act invalid. The column "used by" is a rule: the signing key is of scheme 1 and the chain key of scheme 2, and a verifier checks it at every chain act (rules 1 and 27). Scheme 3 is named and not given, and its number is never reused (the frame, §9).
11. **Identity §3, the forms, scheme.**
   - Was: - `scheme = 1 / 2 / 3 / hash`: a founding scheme, or the fingerprint of a specification that defines a scheme; any other value is invalid.
   - Now: - `scheme = 1 / 2 / 3 / hash`: the form is kept as the bytes have it; of its values, 1 is the signing key's founding scheme and 2 the chain key's; 3 is named and not given, and a hash, the fingerprint of a specification, names no scheme of an identity's key, so a signature or a chain key commitment whose scheme is 3 or a hash is invalid (the frame, §3; rules 1 and 27); any other value is invalid.
12. **Identity rule 1.**
   - Was: the key in its signature is the signing key its key 0 declares, and the signature is valid under that key's scheme; it declares at least one home;
   - Now: the key in its signature is the signing key its key 0 declares, that key's scheme is 1, and the signature is valid under it; the chain key commitment at its key 1 names scheme 2; it declares at least one home;
13. **Identity, the answers paragraph, unchecked.**
   - Was: evidence whose signer's chain cannot be resolved; an act under a scheme the verifier does not implement. Fork:
   - Now: evidence whose signer's chain cannot be resolved. Fork:
14. **Identity rule 9.**
   - Was: Rule 9. A client implements every layer it acts on. Not written here: the frame states it (§2, Client conformance), and that an act under a scheme the verifier does not implement is unchecked, never valid (§3, How an act is signed).
   - Now: Rule 9. A client implements every layer it acts on. Not written here: the frame states it (§2, Client conformance).
15. **Identity rule 27.**
   - Was: that it carries a signing key at key 2 and commits a next chain key at key 3;
   - Now: that it carries a signing key at key 2, whose scheme is 1, and commits a next chain key at key 3, whose commitment names scheme 2;
16. **Identity, What stops a chain, the list.**
   - Was: the reason it stops, one of eight: no genesis held; the genesis unchecked, under a scheme not implemented and nothing else failing; the genesis invalid;
   - Now: the reason it stops, one of seven: no genesis held; the genesis invalid;
17. **Identity, What stops a chain, the precedence.**
   - Was: before position 1, no genesis, the genesis unchecked, the genesis invalid;
   - Now: before position 1, no genesis, the genesis invalid;
18. **Identity §5, the task note on a new signing-key scheme.**
   - Was: - Key storage, backup and recovery are Modules (rule 32), and need no task. A specification of a new signing-key scheme is published as Development says, adopted by the clients that implement it, and installed on an identity by a rotation that declares a key under it.
   - Now: - Key storage, backup and recovery are Modules (rule 32), and need no task.
19. **Frame §9, after review (finding A1): the post-quantum sentence.**
   - Was: A post-quantum signing scheme is MOR2's; none is specified in this version.
   - Now: A post-quantum scheme for the signing key is MOR2's; none is specified in this version, the chain key's scheme being post-quantum already.
20. **Frame §5, invalid, after review (finding B3): the grounds.**
   - Was: its `prev` is missing or has more than one entry (§3, Sequences), or a layer's part says so of one of its checks.
   - Now: its `prev` is missing or has more than one entry (§3, Sequences), its signature's scheme is 3 or a hash (§3, The shape of an act), or a layer's part says so of one of its checks.
21. **Identity rule 27, after review (finding B1): the signature's scheme.**
   - Was: that the scheme and key in its signature hash under `MOR/safety` to the chain key commitment carried by the chain act its key 0 names, and that the signature is valid under them;
   - Now: that the scheme in its signature is 2, that the scheme and key in its signature hash under `MOR/safety` to the chain key commitment carried by the chain act its key 0 names, and that the signature is valid under them;
22. **Identity §3, The chain key commitment, after review (finding B1).**
   - Was: The scheme's bytes are one byte holding the founding scheme's number, 2, the chain key's (rules 1 and 27). A verifier MUST compute it from the scheme and the key as the rotation's signature gives them;
   - Now: The scheme's bytes are one byte holding the number of the chain key's scheme, 2 (rules 1 and 27). A verifier MUST compute it from the scheme and the key as the rotation's signature gives them, the scheme having been checked to be 2;
23. **Identity rule 1, after review (finding B2): the signature's scheme and key.**
   - Was: the key in its signature is the signing key its key 0 declares, that key's scheme is 1, and the signature is valid under it;
   - Now: the scheme and key in its signature are the signing key its key 0 declares, whose scheme is 1, and the signature is valid under it;
24. **Identity rule 7, after review (finding B2): the signature's scheme and key.**
   - Was: where the key in the signature is not the one that chain act set, the act is invalid, and this failure is read before the others.
   - Now: where the scheme or the key in the signature is not what that chain act set as the signing key, the act is invalid, and this failure is read before the others.
25. **Identity rule 5, after review (finding B4): the citation of rule 9.**
   - Was: the checks on every act (the frame, §3, Opening; rules 6, 7 and 9);
   - Now: the checks on every act (the frame, §3, Opening; rules 6 and 7);
26. **Identity §3, the forms, scheme, after review (finding B5).**
   - Was: so a signature or a chain key commitment whose scheme is 3 or a hash is invalid
   - Now: so a signature, a signing key or a chain key commitment whose scheme is 3 or a hash is invalid

The companion, `docs/mir/next/MIR-companion.md`: one entry added in §4.2, after "The schemes, and no post-quantum scheme": "Two founding schemes, one per key; the chain key post-quantum; the door of F54 closed for an identity's keys". It carries finding F54 of round 2 (his "specification hash", the door for the everyday key) and the reason it was reversed, in his words from the ledger; the stated cost of scheme 2 on a microcontroller-class chip, once, with his line of 11:35; scheme 3's origin (finding F14, "128s recommended, 128f permitted") and that no reason was recorded. Two earlier entries that the chapters no longer bear out, "The founding signature schemes are Identity's; the frame gives their numbers and that a fingerprint may name another" (§2, under §3) and "The schemes, and no post-quantum scheme" (§4.2), each gained one sentence marking them superseded by the new entry; their text stands as a record. Beyond the one entry briefed, that is the only change to the companion.

## The check, by script

Every sentence of the two chapters that names a scheme together with "3", a hash or a fingerprint, after the pass, and what was done with each:

| line | sentence | what was done |
| --- | --- | --- |
| 111, the frame, the signature line | "The scheme is an unsigned integer, 1, 2 or 3, or a hash, the fingerprint of a specification" | kept: the shape of the bytes, unchanged |
| 111 | "a signature whose scheme is 3 or a hash is invalid" | written: the verifier's answer |
| 162, the frame, §5 invalid | "its signature's scheme is 3 or a hash (§3, The shape of an act)" | written after the review (finding B3) |
| 255, the frame, §9 | "scheme 1 is the signing key's, scheme 2 the chain key's"; "Scheme 3 is named and not given, and its number is never reused" | written; the old sentence on a fingerprint naming a scheme in the signature replaced by one saying a published scheme is not an identity's |
| 302, Identity, the commitment | "the tagged hash, tag `MOR/safety`, of the scheme's bytes followed by the key's bytes" | kept; the 32-byte fingerprint alternative removed |
| 310, Identity, under the table | "A signature under scheme 2 is made in FIPS 205's pure mode"; "Scheme 3 is named and not given" | written: pure mode for scheme 2 alone; the row for scheme 3 and the row for a fingerprint removed from the table |
| 313, Identity, the `scheme` form | "`scheme = 1 / 2 / 3 / hash`"; "3 is named and not given, and a hash ... names no scheme of an identity's key, so a signature, a signing key or a chain key commitment whose scheme is 3 or a hash is invalid" | the form kept as the bytes have it; the reading written |
| 533, Identity, rule 27 | "that the scheme in its signature is 2"; "commits a next chain key at key 3, whose commitment names scheme 2" | written (the "3" here is key 3 of the rotation, not a scheme) |

Mentions of SLH-DSA-SHA2-128f, "either variant", "used by" as a non-rule, and an unimplemented scheme as a ground of "unchecked": none remain. "What stops a chain" lists seven reasons, and its precedence list matches. §6 of Identity, open parameters, holds nothing on schemes (its one item is the shorter proof of ancestry). No line of either file ends in a space.

## The reviewer's findings

A fresh reviewing session, a separate model instance, was given only the ledger entry, the two diffs, and the chapters after the pass, and asked two questions: does every changed line follow from the entry, and does any line of the two chapters still allow a third scheme or a fingerprint scheme for an identity's key, or an unimplemented scheme. It found every quotation of his words in the companion to match the ledger character for character. Its findings, and what was done with each:

**On whether the changed lines follow from the entry (six):**

- A1. The frame's §9 said "A post-quantum signing scheme is MOR2's; none is specified in this version", which beside scheme 2, itself post-quantum, could read as "no post-quantum signature scheme is specified". Fixed (entry 19): "A post-quantum scheme for the signing key is MOR2's; none is specified in this version, the chain key's scheme being post-quantum already."
- A2. §9's "its fingerprint names it only for a signature inside a payload" says "only" where the entry says "remains for". The reviewer found it implied, since every act's signature is an identity's key's. Left as written.
- A3. The companion stated the lead's findings in the record (the paper's related work, the essay's notes) and his reading that the text described the rule and no verifier checked it as fact, unlabelled. Fixed: labelled as the lead's, to check.
- A4. The stated cost's figures were not marked as the lead's. Fixed: "the figures the lead's from the research of 3 December".
- A5. The closing sentence superseded unnamed lines. Fixed: the two entries are named.
- A6. The companion omitted the entry's "identities move to it by transfer". Fixed: added, labelled the lead's reading, to check. (The MOR2 case study's item is Dubsar's or the case study's own, not this companion's; not added.)

**On whether any line still allows another scheme (six):**

- B1. A rotation's own signature scheme was never checked to be 2: rule 27 checked the commitment's scheme item and the hash match, and a commitment written over scheme byte 1 would have let a scheme-1 chain key reveal and match. The substance is the entry's (the chain key is of scheme 2); where the check goes is placement. Fixed (entries 21 and 22): rule 27 now checks first that the scheme in the rotation's signature is 2; the commitment's text says the scheme has been checked to be 2.
- B2. No rule required an everyday act's signature, or the genesis's, to be under scheme 1: rule 7 checked "the key" and rule 1 "the key", and both schemes have 32-byte keys. Fixed (entries 23 and 24): rule 1 checks "the scheme and key in its signature are the signing key its key 0 declares, whose scheme is 1"; rule 7 makes the act invalid "where the scheme or the key in the signature is not what that chain act set as the signing key".
- B3. The frame's §5 "invalid" listed its grounds and did not list the new one at §3. Fixed (entry 20): the ground added with its cross-reference.
- B4. Rule 5 cited rule 9 among "the checks on every act", and rule 9 now holds only its pointer to the frame's client conformance. Fixed (entry 25): rule 5 cites rules 6 and 7. Rule 5 was not in the brief; the change is the removal of a citation that pointed at nothing.
- B5. The `scheme` form's line named a signature and a chain key commitment and not a signing key. Fixed (entry 26): "a signature, a signing key or a chain key commitment".
- B6. The same as A1.

Nothing was left unfixed; the fixes of B1 and B2 are the two the lead may want to look at for placement (question 2 below).

## Questions for the MOR lead, one batch, with leans

1. **The shape of the signature keeps 3 and a hash.** The frame's §3 keeps "an unsigned integer, 1, 2 or 3, or a hash" as the shape, and makes 3 or a hash in an act's signature invalid, the act readable and counting for nothing, as the brief said ("no byte moves"). The other reading would narrow the shape to 1 or 2 and answer "not an act". Lean: as written; the ledger's "the bytes do not move" and the brief's "3 and a hash are invalid" both point here.
2. **Where the pairing is checked.** After the review, the pairing is checked in four places: rule 1 (the genesis's signature and its commitment), rule 27 (the rotation's signature, its signing key and its commitment), rule 7 (an everyday act's signature against the signing key its binding set) and the frame's §3 (3 or a hash invalid anywhere). The brief named rules 1 and 27. Lean: keep all four; without rule 7 and the rotation's own signature check, a chain key on scheme 1 or an everyday act under scheme 2 with the same 32 key bytes would have passed.
3. **The companion's two superseded entries.** They were marked superseded and left standing as a record, rather than rewritten or removed. Lean: leave them; the companion is a record of work, and the marks say where the current reason is.
4. **The MOR2 case study's first item.** The ledger's "The lead's, to check" line of 18 December says the MOR2 case study gains the migration of identities to a post-quantum signing scheme as its first item. That document was not opened and nothing was written to it. Lean: a note for whoever next touches the case study, not this pass.

## The hash

`sha256sum docs/mir/next/MIR.md`, taken last, after the chapter's final line:

```
c99cf96bff45b7dae83eeef04e38456cb0e7e1737cba380f8874eaad59ec6b3d
```
