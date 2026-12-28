# Pass S3: the edits

Every change this pass makes to `docs/mir/next/MIR.md`, one entry each, old block and new block in full. The base is the text on `origin/main` (sha256 `abb30be2d51c710f979208e2d12df102dd463e1f23cb422cbe6f4b01e914d71c`, 1,787 lines); the result's sha256 and the counts are in `report-pass-3.md`. `check-dedup.py` reads this file and checks that the result is the base with exactly these replacements: every block of the base stands in the result or in an entry's Old, and every block of the result stands in the base or in an entry's New, counted as often as it stands. Blocks are cut as S1's guard cuts them: a heading line, a table, a fenced code block and a bullet with the lines under it are each one block; any other run of non-empty lines is one block.

Each entry names its item of the brief, its kind and its place. The kinds: `edited`, a block changed in place; `replaced`, a paragraph turned into a table (item 2.1); `split`, one block into two (item 1.5, the one split); `moved`, a block placed elsewhere, verbatim (item 2.1); `new`, blocks added after the anchor given; `pointer`, one `old → new` string replaced where it stands (once). Where a sentence or words are dropped, `Dropped` gives them and the place that says them; where the required column was read from prose, `Source` quotes the prose. For the three copies of item 1.1 the place that says the dropped words is the frame's new subsection, at result line 159. The one normative sentence in an edited block, rule 5's, is kept whole; no entry drops, adds or rewords a sentence carrying MUST, MUST NOT, SHOULD or MAY.

## E1 · item 1.1 · new · the frame, §3, after Chains (a subsection, Numbered lines)

After:
~~~
- A verifier holding two acts of one chain that name the same predecessor, neither of which the other names, MUST answer fork (§3, Fork; §5). What a fork means for a layer's acts, and what resolves it, is that layer's part.
~~~

New:
~~~
### Numbered lines

- **Numbered line**: a line of acts of one type by which a value is stated and replaced: each act carries a version and, after the first, names the act before it in the field its format gives. Three lines are numbered, each read by its own part: Identity's routes, Envelopes' encryption key and Money's payee pointer; the part says what the line is of, which field names the act before, and what is read of the act that counts.
- A verifier follows a numbered line from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked line counts. Two acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts from there; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation (Identity, rules 33 and 34).
~~~

Note: The construct written once, in the frame's voice. The first bullet is the definition and names the three lines; the second carries the rule, in the words Identity's Which value counts (base line 675) and Envelopes' rule 15 (base line 906) share, with Envelopes' "from there" and its pointer to Identity's rules 33 and 34, and "line" for the copies' "chain" (dedup-comparison.md, 1.1). None of the three copies carries MUST, MUST NOT, SHOULD or MAY, so no normative sentence moves here and none is new.

## E2 · item 1.1 · edited · Identity, §4, Which value counts (base line 675)

Old:
~~~
Which value counts. Routes: a verifier follows the routes chain from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked chain counts. Two routes acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation. Names: a name counts while its act is valid and no valid withdrawal by the same identity names it. Links: rules 14 and 15. Declarations: rule 31.
~~~

New:
~~~
Which value counts. Routes: the routes acts are a numbered line (the frame, §3, Numbered lines), each naming the one before it at field 1 (type 3). Names: a name counts while its act is valid and no valid withdrawal by the same identity names it. Links: rules 14 and 15. Declarations: rule 31.
~~~

Dropped: a verifier follows the routes chain from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked chain counts. → said at the frame, §3, Numbered lines
Dropped: Two routes acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation. → said at the frame, §3, Numbered lines
Note: Identity keeps what the line is of and which field names the act before (field 1 of type 3, from its format table). Identity's copy said "so that none counts" where the frame, with Envelopes, says "so that none counts from there" (dedup-comparison.md, 1.1).

## E3 · item 1.1 · edited · Envelopes, §4, rule 15 (base lines 906 and 907)

Old:
~~~
Rule 15. Forks. Encryption keys: a verifier follows an identity's encryption-key chain from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked chain counts, and the key it carries is the identity's counting encryption key (§2). Two encryption key acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts from there; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation (Identity, rules 33 and 34). An encryption key act a rotation left out or disowned is not valid as Identity says (Identity, rule 34), and never counts. Bakes: two bakes carrying one work hash are two acts and no fork; a verifier MUST show that they carry one work, and MUST NOT pick between them; what a client makes of their order is read from knots (rule 16). Chains in `objects`: two acts, of whatever layer, naming in `objects` one chain with one predecessor, neither of which the other names, are a fork of that chain (the frame, §3, Chains); this part answers fork for it, and what the fork means for those acts is the part of the layer they belong to.
*Stated cost:* a thief holding the signing key can publish an encryption key until the owner rotates (Identity, rule 13); a container sealed to it in that window opens for the thief and not for the owner. The rotation leaves the thief's act not valid (Identity, rule 34), and the sender seals again, to the key that then counts; what was delivered into that window is the business of the layer whose act it served.
~~~

New:
~~~
Rule 15. Forks. Encryption keys: an identity's encryption key acts are a numbered line (the frame, §3, Numbered lines), each naming the one before it at field 1; the key carried by the act that counts is the identity's counting encryption key (§2). An encryption key act a rotation left out or disowned is not valid as Identity says (Identity, rule 34), and never counts. Bakes: two bakes carrying one work hash are two acts and no fork; a verifier MUST show that they carry one work, and MUST NOT pick between them; what a client makes of their order is read from knots (rule 16). Chains in `objects`: two acts, of whatever layer, naming in `objects` one chain with one predecessor, neither of which the other names, are a fork of that chain (the frame, §3, Chains); this part answers fork for it, and what the fork means for those acts is the part of the layer they belong to.
*Stated cost:* a thief holding the signing key can publish an encryption key until the owner rotates (Identity, rule 13); a container sealed to it in that window opens for the thief and not for the owner. The rotation leaves the thief's act not valid (Identity, rule 34), and the sender seals again, to the key that then counts; what was delivered into that window is the business of the layer whose act it served.
~~~

Dropped: a verifier follows an identity's encryption-key chain from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked chain counts → said at the frame, §3, Numbered lines
Dropped: Two encryption key acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts from there; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation (Identity, rules 33 and 34). → said at the frame, §3, Numbered lines
Note: Envelopes keeps what the line is of, which field names the act before (field 1, as its §3 Which chain this part reads says) and what is read of the act that counts. The sentences on left-out acts, bakes and chains in `objects`, and the stated cost, are untouched.

## E4 · item 1.1 · edited · Money, §4, rule 1 (base line 1086)

Old:
~~~
Rule 1. The pointer that counts. A verifier follows a payee's payee pointer chain from version 1, each act naming the one before it in `previous` and carrying its version plus one, all signed for one `payee`; the latest act of an unbroken, unforked chain counts, and its `rails` are the flow. Two payee pointer acts naming one `previous`, or two of version 1, are a fork: a client uses the last act before the fork and displays the fork to the payee, who resolves it by rotating; a fork behind an act the payee's later rotation kept is resolved by that rotation (Identity, rules 33 and 34). A payee pointer act a rotation left out or disowned never counts, its standing being Identity's (Identity, rule 34); a receipt to it is read by rule 5. Which pointer counts is answered as shown.
~~~

New:
~~~
Rule 1. The pointer that counts. A payee's payee pointer acts are a numbered line (the frame, §3, Numbered lines), each naming the one before it in `previous`, all signed for one `payee`; the `rails` of the act that counts are the flow. A client displays a fork of the line to the payee, who resolves it by rotating. A payee pointer act a rotation left out or disowned never counts, its standing being Identity's (Identity, rule 34); a receipt to it is read by rule 5. Which pointer counts is answered as shown.
~~~

Dropped: A verifier follows a payee's payee pointer chain from version 1, each act naming the one before it in `previous` and carrying its version plus one, all signed for one `payee`; the latest act of an unbroken, unforked chain counts, and its `rails` are the flow. → said at the frame, §3, Numbered lines
Dropped: Two payee pointer acts naming one `previous`, or two of version 1, are a fork: a client uses the last act before the fork and displays the fork to the payee, who resolves it by rotating; a fork behind an act the payee's later rotation kept is resolved by that rotation (Identity, rules 33 and 34). → said at the frame, §3, Numbered lines
Note: Money keeps what the line is of, which field names the act before (`previous`), that all acts are signed for one `payee`, what is read of the act that counts (its `rails` are the flow), and its own words on a fork: a client displays it to the payee, who resolves it by rotating. Money's copy had no "from that point ... so that none counts" and said "displays the fork to the payee" where the other two say "warns the owner" (dedup-comparison.md, 1.1).

## E5 · item 1.2 · edited · Text, §3, Text's conventions, One type (base line 716)

Old:
~~~
- **One type.** This part defines one type, the Text act (type 0). It is an everyday act of its signer (Identity, §2), signed with the signing key, and lies in one of the signer's sequences.
~~~

New:
~~~
- **One type.** This part defines one type, the Text act (type 0). It is an everyday act (Identity, §2).
~~~

Dropped: signed with the signing key, and lies in one of the signer's sequences. → said at Identity, §2, Everyday act (base line 325); Identity, rule 7
Note: The words dropped are Identity's §2 definition of the everyday act (base line 325: signed with the signing key, carries `signer`, `binding` and `prev`, lies in one of the identity's sequences) and Identity's rule 7.

## E6 · item 1.2 · edited · Envelopes, §3, Envelopes' conventions, Three types (base line 814)

Old:
~~~
- **Three types.** This part defines the bake (type 0), the key delivery (type 1) and the encryption key (type 4). Each is an everyday act of its signer (Identity, §2), signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences. Types 2, 3 and 5 are not defined, and no such number is reused; bytes that name this part with a type it does not define are not an Envelopes act (the frame, §3, Closed formats).
~~~

New:
~~~
- **Three types.** This part defines the bake (type 0), the key delivery (type 1) and the encryption key (type 4). Each is an everyday act (Identity, §2). Types 2, 3 and 5 are not defined, and no such number is reused; bytes that name this part with a type it does not define are not an Envelopes act (the frame, §3, Closed formats).
~~~

Dropped: signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences. → said at Identity, §2, Everyday act (base line 325); Identity, rule 7
Note: The words dropped are Identity's §2 definition of the everyday act (base line 325: signed with the signing key, carries `signer`, `binding` and `prev`, lies in one of the identity's sequences) and Identity's rule 7.

## E7 · item 1.2 · edited · Money, §3, Money's conventions, Four types (base line 1016)

Old:
~~~
- **Four types.** This part defines the payee pointer, the invoice, the receipt and the invoice end; their type numbers and the keys of their fields are the encoding's (§6). Each is an everyday act of its signer (Identity, §2), signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences. The payee pointer is a public act; the other three are private by default. Bytes that name this part with a type it does not define, or that fall outside the format of the type they name, are not a Money act (the frame, §3, Closed formats).
~~~

New:
~~~
- **Four types.** This part defines the payee pointer, the invoice, the receipt and the invoice end; their type numbers and the keys of their fields are the encoding's (§6). Each is an everyday act (Identity, §2). The payee pointer is a public act; the other three are private by default. Bytes that name this part with a type it does not define, or that fall outside the format of the type they name, are not a Money act (the frame, §3, Closed formats).
~~~

Dropped: signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences. → said at Identity, §2, Everyday act (base line 325); Identity, rule 7
Note: The words dropped are Identity's §2 definition of the everyday act (base line 325: signed with the signing key, carries `signer`, `binding` and `prev`, lies in one of the identity's sequences) and Identity's rule 7.

## E8 · item 1.2 · edited · Agreements, §3, Agreements' conventions, Two types (base line 1207)

Old:
~~~
- **Two types.** This part defines Terms, type 0, and the Statement, type 1; no other type, and no number is reused. Each is an everyday act of its signer (Identity, §2), signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences; each is public or private as its signer chooses (the frame, §3). Bytes that name this part with a type it does not define, or that fall outside the format of the type they name, are not an Agreements act (the frame, §3, Closed formats).
~~~

New:
~~~
- **Two types.** This part defines Terms, type 0, and the Statement, type 1; no other type, and no number is reused. Each is an everyday act (Identity, §2); each is public or private as its signer chooses (the frame, §3). Bytes that name this part with a type it does not define, or that fall outside the format of the type they name, are not an Agreements act (the frame, §3, Closed formats).
~~~

Dropped: signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences → said at Identity, §2, Everyday act (base line 325); Identity, rule 7
Note: The words dropped are Identity's §2 definition of the everyday act (base line 325: signed with the signing key, carries `signer`, `binding` and `prev`, lies in one of the identity's sequences) and Identity's rule 7.

## E9 · item 1.2 · edited · Development, §3, Development's conventions, A single type (base line 1572)

Old:
~~~
- **A single type.** This part defines one type, the specification act (type 0). It is an everyday act of its signer (Identity, §2), signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences. No other type is defined, and no number is reused; bytes that name this part with another type are not a Development act (the frame, §3, Closed formats).
~~~

New:
~~~
- **A single type.** This part defines one type, the specification act (type 0). It is an everyday act (Identity, §2). No other type is defined, and no number is reused; bytes that name this part with another type are not a Development act (the frame, §3, Closed formats).
~~~

Dropped: signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences. → said at Identity, §2, Everyday act (base line 325); Identity, rule 7
Note: The words dropped are Identity's §2 definition of the everyday act (base line 325: signed with the signing key, carries `signer`, `binding` and `prev`, lies in one of the identity's sequences) and Identity's rule 7.

## E10 · item 1.3 · edited · Identity, §3, Identity's conventions, The signature schemes: the paragraph after the table (base line 357)

Old:
~~~
  A signature under scheme 2 is made in FIPS 205's pure mode, with no pre-hash, over the 32 bytes of the act id, with the context string `MOR`. A key or a signature of a founding scheme whose length is not the table's makes the act invalid. The column "used by" is a rule: the signing key is of scheme 1 and the chain key of scheme 2, and a verifier checks it at every chain act (rules 1 and 27). Scheme 3 is named and not given, and its number is never reused (the frame, §9).
~~~

New:
~~~
  A signature under scheme 2 is made in FIPS 205's pure mode, with no pre-hash, over the 32 bytes of the act id, with the context string `MOR`. A key or a signature of a founding scheme whose length is not the table's makes the act invalid. The column "used by" is a rule: the signing key is of scheme 1 and the chain key of scheme 2, and a verifier checks it at every chain act (rules 1 and 27). Scheme 3 is named and not given (the frame, §9).
~~~

Dropped: and its number is never reused → said at the frame, §9, The founding signature schemes (base line 277)
Note: The sentence keeps its first clause as the pointer's seat, as the brief has it.

## E11 · item 1.3 · edited · Identity, §3, Identity's conventions, the form `scheme` (base line 360)

Old:
~~~
- **The forms this part's formats use**, in CDDL:
  - `scheme = 1 / 2 / 3 / hash`: the form is kept as the bytes have it; of its values, 1 is the signing key's founding scheme and 2 the chain key's; 3 is named and not given, and a hash, the fingerprint of a specification, names no scheme of an identity's key, so a signature, a signing key or a chain key commitment whose scheme is 3 or a hash is invalid (the frame, §3; rules 1 and 27); any other value is invalid.
  - `signing-key = [ scheme, key: bstr ]`. This is the form of a key in the human form `mkey` (the frame, Appendix A).
  - `chain-key-commit = [ scheme, commit: hash ]`.
  - `home = [ operator: hash / null, hint: tstr ]`: the operator's identity, `null` for the identity itself; the address hint.
  - `home-rule = [ 0, index: uint ] / [ 1, threshold: uint ]`: form 0 names one home, authoritative, by its index in the home list, counted from 0; form 1 names how many distinct operators' homes must hold a rotation.
  - `audit = [ threshold: uint, auditors: [+ hash] ]`.
  - `declaration = [ spec: hash, kind: uint, value: any / null ]`: `null` removes the kind.
  - `other-side = [ protocol: tstr, identifier: bstr ]`: an account on a protocol, named as that protocol names it. A MOR identity is written with the protocol `mor`, three small letters exactly, and the identity's 32 bytes as the identifier; a `mor` identifier of another length names no MOR identity, and no client follows it.
  - `kept-tip = [ act: hash, position: uint, summary: hash ]`: the summary is the running summary including the act at that position, the one the next act of the sequence would carry.
  - `route = [ scope: hash / null, hints: [+ tstr], ? kind: 0 / 1 ]`: the scope a specification's fingerprint, or `null` for everything else; kind 0, the outbox route, is the default and is written as absent, never as 0; kind 1 is the inbox route.
~~~

New:
~~~
- **The forms this part's formats use**, in CDDL:
  - `scheme = 1 / 2 / 3 / hash`: the form is kept as the bytes have it; of its values, 1 is the signing key's founding scheme and 2 the chain key's; 3 is named and not given (the frame, §9), and a hash, the fingerprint of a specification, names no scheme of an identity's key, so a signature, a signing key or a chain key commitment whose scheme is 3 or a hash is invalid (the frame, §3; rules 1 and 27); any other value is invalid.
  - `signing-key = [ scheme, key: bstr ]`. This is the form of a key in the human form `mkey` (the frame, Appendix A).
  - `chain-key-commit = [ scheme, commit: hash ]`.
  - `home = [ operator: hash / null, hint: tstr ]`: the operator's identity, `null` for the identity itself; the address hint.
  - `home-rule = [ 0, index: uint ] / [ 1, threshold: uint ]`: form 0 names one home, authoritative, by its index in the home list, counted from 0; form 1 names how many distinct operators' homes must hold a rotation.
  - `audit = [ threshold: uint, auditors: [+ hash] ]`.
  - `declaration = [ spec: hash, kind: uint, value: any / null ]`: `null` removes the kind.
  - `other-side = [ protocol: tstr, identifier: bstr ]`: an account on a protocol, named as that protocol names it. A MOR identity is written with the protocol `mor`, three small letters exactly, and the identity's 32 bytes as the identifier; a `mor` identifier of another length names no MOR identity, and no client follows it.
  - `kept-tip = [ act: hash, position: uint, summary: hash ]`: the summary is the running summary including the act at that position, the one the next act of the sequence would carry.
  - `route = [ scope: hash / null, hints: [+ tstr], ? kind: 0 / 1 ]`: the scope a specification's fingerprint, or `null` for everything else; kind 0, the outbox route, is the default and is written as absent, never as 0; kind 1 is the inbox route.
~~~

Note: The form line said of 3 only "named and not given"; it now points to the frame's §9 and loses no word.

## E12 · item 1.3 · edited · Envelopes, §6, The key-exchange scheme (base line 955)

Old:
~~~
- **The key-exchange scheme.** Scheme 4 is X-Wing, the hybrid of ML-KEM-768 (FIPS 203) and X25519, as draft-connolly-cfrg-xwing-kem gives it at revision 11; `XWING`, the SHA-256 of that revision as released, is written in at the freeze. No other sealing scheme is specified. The lengths of its public key, 1216 bytes, of its ciphertext, 1120 bytes, and of its shared secret, 32 bytes, are that revision's. Scheme 4 is named in the number space Identity's schemes use, after scheme 3, which is named and not given.
~~~

New:
~~~
- **The key-exchange scheme.** Scheme 4 is X-Wing, the hybrid of ML-KEM-768 (FIPS 203) and X25519, as draft-connolly-cfrg-xwing-kem gives it at revision 11; `XWING`, the SHA-256 of that revision as released, is written in at the freeze. No other sealing scheme is specified. The lengths of its public key, 1216 bytes, of its ciphertext, 1120 bytes, and of its shared secret, 32 bytes, are that revision's. Scheme 4 is named in the number space Identity's schemes use, after scheme 3 (the frame, §9).
~~~

Dropped: which is named and not given → said at the frame, §9, The founding signature schemes (base line 277)

## E13 · item 1.4 · edited · Text, §6 (base line 781)

Old:
~~~
- **The fingerprint of this part** is fixed at the freeze, by the frame's recipe (§9); an act of Text names it at field 0 of the inside.
~~~

New:
~~~
- **The fingerprint of this part** (the frame, §9); an act of Text names it at field 0 of the inside.
~~~

Dropped: is fixed at the freeze, by the frame's recipe (§9) → said at the frame, §9, The fingerprints of this document (base line 276)
Note: The frame's §9 (base line 276) says once that each chapter has a fingerprint computed by the recipe Development's part gives, that an act names its chapter at field 0 of the inside, and that the values are fixed at the freeze.

## E14 · item 1.4 · edited · Envelopes, §6 (base line 954)

Old:
~~~
- **This part's fingerprint** is fixed at the freeze, by the frame's recipe (§9); an act of Envelopes names it at field 0 of the inside.
~~~

New:
~~~
- **The fingerprint of this part** (the frame, §9); an act of Envelopes names it at field 0 of the inside.
~~~

Dropped: is fixed at the freeze, by the frame's recipe (§9) → said at the frame, §9, The fingerprints of this document (base line 276)
Note: The frame's §9 (base line 276) says once that each chapter has a fingerprint computed by the recipe Development's part gives, that an act names its chapter at field 0 of the inside, and that the values are fixed at the freeze.

## E15 · item 1.4 · edited · Money, §6 (base line 1138)

Old:
~~~
- **The fingerprint `MONEY`** is fixed at the freeze, by the frame's recipe (§9); an act of Money names it at field 0 of the inside, and a declaration of this part names it as its specification.
~~~

New:
~~~
- **The fingerprint of this part**: `MONEY` (the frame, §9); an act of Money names it at field 0 of the inside, and a declaration of this part names it as its specification.
~~~

Dropped: is fixed at the freeze, by the frame's recipe (§9) → said at the frame, §9, The fingerprints of this document (base line 276)
Note: The frame's §9 (base line 276) says once that each chapter has a fingerprint computed by the recipe Development's part gives, that an act names its chapter at field 0 of the inside, and that the values are fixed at the freeze.

## E16 · item 1.4 · edited · Agreements, §6 (base line 1516)

Old:
~~~
- **The fingerprint `AGREEMENTS`** is fixed at the freeze, by the frame's recipe (§9); an act of this part names it at field 0 of the inside.
~~~

New:
~~~
- **The fingerprint of this part**: `AGREEMENTS` (the frame, §9); an act of this part names it at field 0 of the inside.
~~~

Dropped: is fixed at the freeze, by the frame's recipe (§9) → said at the frame, §9, The fingerprints of this document (base line 276)
Note: The frame's §9 (base line 276) says once that each chapter has a fingerprint computed by the recipe Development's part gives, that an act names its chapter at field 0 of the inside, and that the values are fixed at the freeze.

## E17 · item 1.5 · edited · the frame, §4, `text` (base line 182)

Old:
~~~
- **`text`** names, by act id, the **Text act** that carries the act's human form: an act of Text, type 0, whose payload carries one canonical text, which any client can display, with its header (§7). Every act of Envelopes, Money, Agreements and Development MUST reach such a Text act: directly, by `text` in its own format, or indirectly, through the acts it names. The route is each layer's: an act of Money by its own `text`, or through the act it serves, answers or closes; Terms by `body`; a Statement through the Terms it names; an act of Envelopes by the field its format gives; an act of Development by its field 9. The Text act comes first; the acts that need it are made after it and point to it. An act of those four layers whose fields reach no Text act is not valid; one whose route to it runs through an act the verifier does not hold is unchecked. Acts of Identity and of Text carry no `text` and need none; nor does an encryption key (Envelopes, type 4), an act of Identity's kind (Envelopes, rule 8).
~~~

New:
~~~
- **`text`** names, by act id, the **Text act** that carries the act's human form: an act of Text, type 0, whose payload carries one canonical text, which any client can display, with its header (§7). Every act of Envelopes, Money, Agreements and Development MUST reach such a Text act: directly, by `text` in its own format, or indirectly, through the acts it names. The route is each layer's: each part names, in its §3, the field by which its acts reach their Text act. The Text act comes first; the acts that need it are made after it and point to it. An act of those four layers whose fields reach no Text act is not valid; one whose route to it runs through an act the verifier does not hold is unchecked. Acts of Identity and of Text carry no `text` and need none; nor does an encryption key (Envelopes, type 4), an act of Identity's kind (Envelopes, rule 8).
~~~

Dropped: an act of Money by its own `text`, or through the act it serves, answers or closes → said at Money, §3, The route to a text (base line 1025)
Dropped: Terms by `body`; a Statement through the Terms it names → said at Agreements, §3, This part's route to a text (base line 1210)
Dropped: an act of Envelopes by the field its format gives → said at Envelopes, §3, The route to a text (the bullet split from base line 970)
Dropped: an act of Development by its field 9 → said at Development, §3, Development's route to a text (base line 1576)
Note: The frame keeps the rule and replaces the enumeration with one sentence, the brief's one new sentence of this item. Each part's route bullet was read against the words dropped: each says at least what the enumeration said of it (dedup-comparison.md, 1.5), so no words move into a part.

## E18 · item 1.5 · split · Envelopes: §8, the kind-line bullet (base line 970), and §3, Envelopes' conventions, after Which chain this part reads (base line 824)

Old:
~~~
- **In the kind line of a header** (the frame, Appendix B), an act of this part is written `Envelopes, ` and its type's name: `Bake`, `Key delivery` or `Encryption key`. A bake reaches its Text act directly, by `text` at field 9 of its payload; a key delivery reaches it through the act it names at field 0, by that act's own route, and where that act is a Text act, that is the text reached; an encryption key reaches none, and needs none (the frame, §4). This part lists no stand-on field for the chain line.
~~~

New:
~~~
- **In the kind line of a header** (the frame, Appendix B), an act of this part is written `Envelopes, ` and its type's name: `Bake`, `Key delivery` or `Encryption key`. This part lists no stand-on field for the chain line.

- **The route to a text.** A bake reaches its Text act directly, by `text` at field 9 of its payload; a key delivery reaches it through the act it names at field 0, by that act's own route, and where that act is a Text act, that is the text reached; an encryption key reaches none, and needs none (the frame, §4).
~~~

Note: The one split of the structural passes. The kind line stays in §8; the route sentence, verbatim, becomes the bullet The route to a text, the last of §3's conventions. The second block of New stands after the bullet Which chain this part reads.

## E19 · item 2.1 · replaced · Identity, §7 (base line 690)

Old:
~~~
The answers of the frame (§5), as this part gives them. Invalid: an act whose own bytes fail a check of this part, as each check says. Not valid: an act left out or disowned (rule 34); an act signed after an end (rule 31, The end); a rotation that passes its checks and does not count, because another counts at its position or an objection stands; a receipt its operator's rotation did not keep (rule 21). Unchecked: an act named and not held; a rotation whose receipts are lacking (rule 28); an act below a kept tip whose line is not rebuilt; evidence whose signer's chain cannot be resolved. Fork: two chain acts at one position, or two routes acts naming one predecessor. As shown: every answer of which chain act is latest, and every answer that rests on the verifier's own attempt to reach a home. A verifier that cannot tell answers unchecked: not valid under rule 34 needs the line of every kept tip of the rotation rebuilt and the act in none of them; a rotation built on a rotation the verifier does not hold, and every act bound to it, is unchecked; where an objection that would make a homeless rotation not valid is itself unchecked, the position is unchecked.
~~~

New:
~~~
The answers of the frame (§5), as this part gives them.

| answer | of what | rule |
| --- | --- | --- |
| invalid | an act whose own bytes fail a check of this part, as each check says | this part's §4 |
| not valid | an act left out or disowned | rule 34 |
| not valid | an act signed after an end | rule 31, The end |
| not valid | a rotation that passes its checks and does not count, because another counts at its position or an objection stands | none cited |
| not valid | a receipt its operator's rotation did not keep | rule 21 |
| unchecked | an act named and not held | none cited |
| unchecked | a rotation whose receipts are lacking | rule 28 |
| unchecked | an act below a kept tip whose line is not rebuilt | none cited |
| unchecked | evidence whose signer's chain cannot be resolved | none cited |
| fork | two chain acts at one position, or two routes acts naming one predecessor | none cited |
| as shown | every answer of which chain act is latest, and every answer that rests on the verifier's own attempt to reach a home | none cited |
| unchecked | a verifier that cannot tell | none cited |
| unchecked | not valid under rule 34 needs the line of every kept tip of the rotation rebuilt and the act in none of them | rule 34 |
| unchecked | a rotation built on a rotation the verifier does not hold, and every act bound to it | none cited |
| unchecked | the position, where an objection that would make a homeless rotation not valid is itself unchecked | none cited |
~~~

Note: 15 rows. The paragraph's last sentence, "A verifier that cannot tell answers unchecked:", leads its last three statements and is kept as a row of its own, in its words. Statements citing no rule: the rotation that does not count; an act named and not held; an act below a kept tip; evidence whose signer's chain cannot be resolved; the fork statement; the as-shown statement; the lead-in; the rotation built on one not held; the unchecked position. The first statement's rule is this part's §4, where every check is.

## E20 · item 2.1 · moved · Identity: from §4, The checks on every act, after rule 5 (base lines 523 to 525), to §7, after the answers table

After: the answers table of Identity's §7, the New of the entry before this one

Old:
~~~
#### Every verifier gives the same answer from the same inputs

Every verifier gives the same answer from the same inputs: the identity chain, the signer's sequences up to the kept tips, the inclusion proofs and content keys it was handed, the same attempts to reach the homes, and the same acts found at the signer's homes. An answer that rests on the verifier's own failed attempt to reach a home is given as shown, naming the attempt; reading and following the identity MAY rest on such an answer, and nothing else MAY: for every other purpose it is unchecked until it no longer rests on the verifier's own attempt.
~~~

New:
~~~
#### Every verifier gives the same answer from the same inputs

Every verifier gives the same answer from the same inputs: the identity chain, the signer's sequences up to the kept tips, the inclusion proofs and content keys it was handed, the same attempts to reach the homes, and the same acts found at the signer's homes. An answer that rests on the verifier's own failed attempt to reach a home is given as shown, naming the attempt; reading and following the identity MAY rest on such an answer, and nothing else MAY: for every other purpose it is unchecked until it no longer rests on the verifier's own attempt.
~~~

Note: Verbatim, heading and all: the move S1 left to this pass (docs/lead/notes/2026-12-28-after-s1.md). Rule 23 pointed at it as "rule 5"; the pointer edit below follows it.

## E21 · item 2.1 · replaced · Envelopes, §7 (base line 966)

Old:
~~~
The answers of the frame (§5), as this part gives them. Invalid: an act whose own bytes fail a check of this part, as each check says; a hint that is not canonical (rule 5); a private encryption key (rule 8); an encryption key whose version departs from its format's rule (type 4); an X-Wing key of a length other than 1216 bytes (§3). Where a check of this part shows invalid, that is the answer whatever else the verifier cannot read (rule 30). Not valid: an act whose route reaches no Text act (the frame, §4); an encryption key act a rotation left out or disowned (rule 15); whatever Identity's rules 7 and 34 make not valid. Unchecked: a private act not opened; the act or the media a key delivery names, not held, for whether its key opens it (rule 11); the reading of media under a media type the verifier lacks (rule 30); an act naming as its specification an act that is no specification (rule 30); the inner act of a container that failed, which is not held through it (rule 12). Fork: two encryption key acts naming one predecessor, or two of version 1; two acts naming one predecessor of one chain in `objects` (rule 15). Shown: an act carrying `for`, naming the agreement (the frame, §4). As shown: every answer of which encryption key counts, and every answer of whether anything came after an act of this part.
~~~

New:
~~~
The answers of the frame (§5), as this part gives them.

| answer | of what | rule |
| --- | --- | --- |
| invalid | an act whose own bytes fail a check of this part, as each check says | this part's §4 |
| invalid | a hint that is not canonical | rule 5 |
| invalid | a private encryption key | rule 8 |
| invalid | an encryption key whose version departs from its format's rule | type 4 |
| invalid | an X-Wing key of a length other than 1216 bytes | §3 |
| invalid | where a check of this part shows invalid, that is the answer whatever else the verifier cannot read | rule 30 |
| not valid | an act whose route reaches no Text act | the frame, §4 |
| not valid | an encryption key act a rotation left out or disowned | rule 15 |
| not valid | whatever Identity's rules 7 and 34 make not valid | Identity, rules 7 and 34 |
| unchecked | a private act not opened | none cited |
| unchecked | the act or the media a key delivery names, not held, for whether its key opens it | rule 11 |
| unchecked | the reading of media under a media type the verifier lacks | rule 30 |
| unchecked | an act naming as its specification an act that is no specification | rule 30 |
| unchecked | the inner act of a container that failed, which is not held through it | rule 12 |
| fork | two encryption key acts naming one predecessor, or two of version 1 | rule 15 |
| fork | two acts naming one predecessor of one chain in `objects` | rule 15 |
| shown | an act carrying `for`, naming the agreement | the frame, §4 |
| as shown | every answer of which encryption key counts, and every answer of whether anything came after an act of this part | none cited |
~~~

Note: 18 rows. The paragraph's sentence "Where a check of this part shows invalid, that is the answer whatever else the verifier cannot read (rule 30)" governs the invalid answers only, not every row, so it is a row, in its words. Statements citing no rule: a private act not opened; the as-shown statement. The two fork statements share the paragraph's one citation, rule 15. "whatever Identity's rules 7 and 34 make not valid" names its rules in its words.

## E22 · item 2.1 · replaced · Money, §7 (base line 1149)

Old:
~~~
The answers of the frame (§5), as this part gives them. Invalid: an act whose own bytes fail a check of this part, as each check says; a receipt whose `rail` is not the rail Module of the entry its `paid` names, or whose entry is not the one the Module's answer states (rule 5); an invoice whose signer is neither the payee nor acting for a payee agreement (rule 7). Not valid: an act whose route reaches no Text act (the frame, §4); a receipt to an entry that is not the payee's own, or did not count as the chain stood for that payment, or is not the one rule 3 gives (rule 5); a receipt whose `rail` names no rail Module, or whose proof the rail Module answers invalid (rule 9); a receipt that states what the proof, or the payer's receipt, denies (rule 11); a receipt or an invoice end naming as an invoice a held act that is none (rules 13 and 14); whatever Identity's rules 7 and 34 make not valid, a payee pointer act a rotation left out or disowned among them (rule 1). Unchecked: a private act not opened; the rail Module or the payment cMIP not implemented (rule 6); the routing or the custody cMIP not held (rules 3 and 5); the Module's pending or unknown (rule 9); the invoice, the pointer act or the chain act an act of this part names, not held (rules 5, 13 and 14); the act of Agreements an invoice serves, not held (rule 8); a route through an act held and not opened (§3); whatever rests on any of these. Not shown: the order of a payment against a later pointer or a rotation, where the acts held do not give it (rule 5); a payment's purpose where no receipt is the payer's, or the payer's receipts disagree (rule 11). Shown: `for` and `serves`, naming the agreement or the act (the frame, §4; rules 4 and 8); an invoice end, or an invoice, made for an agreement by another signer (rules 7 and 14); a receipt to a pointer that was left out or disowned (rule 5); the payee's contrary receipt beside the payer's (rule 11); a receipt answering no invoice (rule 13); a refund route that counts for nothing (rule 16); whether an act made for an agreement counts in its name (rules 4 and 15). Fork: two payee pointer acts naming one `previous`, or two of version 1 (rule 1); two invoice ends closing one invoice (rule 14). Settled and not settled: of an invoice, as rule 15 says. As shown: every answer of which payee pointer counts, and every answer of settled and not settled.
~~~

New:
~~~
The answers of the frame (§5), as this part gives them.

| answer | of what | rule |
| --- | --- | --- |
| invalid | an act whose own bytes fail a check of this part, as each check says | this part's §4 |
| invalid | a receipt whose `rail` is not the rail Module of the entry its `paid` names, or whose entry is not the one the Module's answer states | rule 5 |
| invalid | an invoice whose signer is neither the payee nor acting for a payee agreement | rule 7 |
| not valid | an act whose route reaches no Text act | the frame, §4 |
| not valid | a receipt to an entry that is not the payee's own, or did not count as the chain stood for that payment, or is not the one rule 3 gives | rule 5 |
| not valid | a receipt whose `rail` names no rail Module, or whose proof the rail Module answers invalid | rule 9 |
| not valid | a receipt that states what the proof, or the payer's receipt, denies | rule 11 |
| not valid | a receipt or an invoice end naming as an invoice a held act that is none | rules 13 and 14 |
| not valid | whatever Identity's rules 7 and 34 make not valid, a payee pointer act a rotation left out or disowned among them | rule 1 |
| unchecked | a private act not opened | none cited |
| unchecked | the rail Module or the payment cMIP not implemented | rule 6 |
| unchecked | the routing or the custody cMIP not held | rules 3 and 5 |
| unchecked | the Module's pending or unknown | rule 9 |
| unchecked | the invoice, the pointer act or the chain act an act of this part names, not held | rules 5, 13 and 14 |
| unchecked | the act of Agreements an invoice serves, not held | rule 8 |
| unchecked | a route through an act held and not opened | §3 |
| unchecked | whatever rests on any of these | none cited |
| not shown | the order of a payment against a later pointer or a rotation, where the acts held do not give it | rule 5 |
| not shown | a payment's purpose where no receipt is the payer's, or the payer's receipts disagree | rule 11 |
| shown | `for` and `serves`, naming the agreement or the act | the frame, §4; rules 4 and 8 |
| shown | an invoice end, or an invoice, made for an agreement by another signer | rules 7 and 14 |
| shown | a receipt to a pointer that was left out or disowned | rule 5 |
| shown | the payee's contrary receipt beside the payer's | rule 11 |
| shown | a receipt answering no invoice | rule 13 |
| shown | a refund route that counts for nothing | rule 16 |
| shown | whether an act made for an agreement counts in its name | rules 4 and 15 |
| fork | two payee pointer acts naming one `previous`, or two of version 1 | rule 1 |
| fork | two invoice ends closing one invoice | rule 14 |
| settled and not settled | of an invoice, as rule 15 says | rule 15 |
| as shown | every answer of which payee pointer counts, and every answer of settled and not settled | none cited |
~~~

Note: 30 rows. Statements citing no rule: a private act not opened; "whatever rests on any of these", which closes the paragraph's unchecked list; the as-shown statement. "a route through an act held and not opened (§3)" cites §3 as the paragraph does, this part's.

## E23 · item 2.1 · replaced · Agreements, §7 (base line 1526)

Old:
~~~
The answers of the frame (§5), as this part gives them. Invalid: as the list of §3 says, in its order: a cMIP or the words not named by fingerprint (rule 5.2.1); a pair naming a held act that is no specification (rule 5.2.6); a role with no spot socket (rule 5.10.1); a signer or an author that is no signer-party (rule 5.3.1); `previous` wrong on Terms or on a Statement (rule 5.7.1); Terms that do not supply what a cMIP they name needs, or whose condition leans on another record by its bytes (rules 5.8.4 and 5.8.6); a `role` naming no role (rule 5.10.2). Not valid: an act whose route reaches no Text act through a held act of the wrong kind (the frame, §4; rules 5.2.2 and 5.2.4); an act carrying `for` whose signer is no known party of the agreement, for which the agreement's Terms give no power of its sort, or whose power's cMIP answers not valid (rules 5.1.2 and 5.6.1); an act made for an agreement shown after its dissolution, or under a power its cMIP answers ended (rule 5.6.4); an act at some but not enough of the keepers (rule 5.8.3); a Statement whose `settlement` names a held act that is no receipt (rule 5.9.1); a filling whose proof names other Terms (rule 5.10.7); an act the spot's cMIP answers not valid as a filling (rule 5.10.2); an act left out or disowned on which no other party's act rests (rule 5.12.10; Identity, rule 34). Unchecked: a private act not opened; the Terms a root names, not held (rule 5.1.2); a cMIP a socket names, not implemented, or its declaration not held (rules 5.1.2, 5.2.2, 5.5.2(g), 5.8.4, 5.10.1, 5.14.1 and the frame, §5); the words, a `previous`, an entry of `relies_on`, a receipt, an act of a filling's proof, or any act an answer rests on, not held (rules 5.2.3, 5.2.5, 5.2.6, 5.7.1, 5.9.1, 5.10.7 and 5.13.3); a keeper that could not be reached (rules 5.8.2 and 5.10.6); an obligation whose answer is unchecked, and the dissolution with it (rule 5.5.3); the anchoring task's silence or two answers that contradict (rule 5.8.5); a cMIP's answer given against a record the Terms do not name (rule 5.8.4). Not shown: an agreement not yet shown to have signed (rule 5.1.2); Terms carrying `for` whose completion socket is empty (rule 5.1.1); Terms not complete, naming the assents lacking, and a counter signature with no order shown against the completing assents (rules 5.4.1 and 5.4.5); the ending condition where a signature is lacking under the default (rule 5.5.2(e)); the dissolution where the body's cMIP gives no part about obligations (rule 5.5.3); an act made for the agreement with no order shown against the dissolution (rule 5.6.4); unanchored Terms, and everything under them (rule 5.8.5); an act at none of the keepers (rule 5.8.3); a kind's answer where the Terms do not supply what its cMIP needs (rule 5.8.4); a resolve with nothing to resolve, or that fails otherwise, and one that no one may make (rules 5.12.4 and 5.12.7); a line fork not shown after the ending, as to the dissolution (rule 5.12.3); a contest without standing, as an act of the agreement (rule 5.14.1); the order of two acts that no knot and no record gives (rule 5.13.3); Terms that do not hold from the baker, naming where the trace stops (rule 5.13.4). Shown: `for`, naming the agreement (the frame, §4); an act of another layer made for the agreement, beside that layer's answer (rule 5.6.1); a closing pointer that does not dissolve (rule 5.5.4); a counter signature after the completion (rule 5.4.5); a copy held from elsewhere than the keepers, as evidence (rule 5.8.2); a filling as shown (rule 5.10.2); an act that would reach a filling and does not (rule 5.10.6); the tips of a fork and what is built on them (rule 5.12.3); a tip set aside, and a resolve that counts (rule 5.12.4); a contest, with or without standing (rule 5.14.1); an order from naming, with no qualifier (rule 5.13.4); whether Terms hold from the baker (rule 5.13.4). Fork: as rule 5.12.2 says. Disputed: as rule 5.12.10 says, and the dissolution where rule 5.5.3 says. Dissolved and not dissolved: as rule 5.5 says; met and not met: as the body's cMIP answers, read by rules 5.5.3 and 5.10.7. As shown: every answer of absence, naming the keepers it rests on (rules 5.5.3 and 5.8.3); as anchored: every answer that rests on the record the Terms name, "not yet anchored" among them (rule 5.8.5); per anchoring: as rule 5.8.5 says; relied on, set aside: as rule 5.12.6 says.
~~~

New:
~~~
The answers of the frame (§5), as this part gives them.

| answer | of what | rule |
| --- | --- | --- |
| invalid | as the list of §3 says, in its order | §3 |
| invalid | a cMIP or the words not named by fingerprint | rule 5.2.1 |
| invalid | a pair naming a held act that is no specification | rule 5.2.6 |
| invalid | a role with no spot socket | rule 5.10.1 |
| invalid | a signer or an author that is no signer-party | rule 5.3.1 |
| invalid | `previous` wrong on Terms or on a Statement | rule 5.7.1 |
| invalid | Terms that do not supply what a cMIP they name needs, or whose condition leans on another record by its bytes | rules 5.8.4 and 5.8.6 |
| invalid | a `role` naming no role | rule 5.10.2 |
| not valid | an act whose route reaches no Text act through a held act of the wrong kind | the frame, §4; rules 5.2.2 and 5.2.4 |
| not valid | an act carrying `for` whose signer is no known party of the agreement, for which the agreement's Terms give no power of its sort, or whose power's cMIP answers not valid | rules 5.1.2 and 5.6.1 |
| not valid | an act made for an agreement shown after its dissolution, or under a power its cMIP answers ended | rule 5.6.4 |
| not valid | an act at some but not enough of the keepers | rule 5.8.3 |
| not valid | a Statement whose `settlement` names a held act that is no receipt | rule 5.9.1 |
| not valid | a filling whose proof names other Terms | rule 5.10.7 |
| not valid | an act the spot's cMIP answers not valid as a filling | rule 5.10.2 |
| not valid | an act left out or disowned on which no other party's act rests | rule 5.12.10; Identity, rule 34 |
| unchecked | a private act not opened | none cited |
| unchecked | the Terms a root names, not held | rule 5.1.2 |
| unchecked | a cMIP a socket names, not implemented, or its declaration not held | rules 5.1.2, 5.2.2, 5.5.2(g), 5.8.4, 5.10.1, 5.14.1 and the frame, §5 |
| unchecked | the words, a `previous`, an entry of `relies_on`, a receipt, an act of a filling's proof, or any act an answer rests on, not held | rules 5.2.3, 5.2.5, 5.2.6, 5.7.1, 5.9.1, 5.10.7 and 5.13.3 |
| unchecked | a keeper that could not be reached | rules 5.8.2 and 5.10.6 |
| unchecked | an obligation whose answer is unchecked, and the dissolution with it | rule 5.5.3 |
| unchecked | the anchoring task's silence or two answers that contradict | rule 5.8.5 |
| unchecked | a cMIP's answer given against a record the Terms do not name | rule 5.8.4 |
| not shown | an agreement not yet shown to have signed | rule 5.1.2 |
| not shown | Terms carrying `for` whose completion socket is empty | rule 5.1.1 |
| not shown | Terms not complete, naming the assents lacking, and a counter signature with no order shown against the completing assents | rules 5.4.1 and 5.4.5 |
| not shown | the ending condition where a signature is lacking under the default | rule 5.5.2(e) |
| not shown | the dissolution where the body's cMIP gives no part about obligations | rule 5.5.3 |
| not shown | an act made for the agreement with no order shown against the dissolution | rule 5.6.4 |
| not shown | unanchored Terms, and everything under them | rule 5.8.5 |
| not shown | an act at none of the keepers | rule 5.8.3 |
| not shown | a kind's answer where the Terms do not supply what its cMIP needs | rule 5.8.4 |
| not shown | a resolve with nothing to resolve, or that fails otherwise, and one that no one may make | rules 5.12.4 and 5.12.7 |
| not shown | a line fork not shown after the ending, as to the dissolution | rule 5.12.3 |
| not shown | a contest without standing, as an act of the agreement | rule 5.14.1 |
| not shown | the order of two acts that no knot and no record gives | rule 5.13.3 |
| not shown | Terms that do not hold from the baker, naming where the trace stops | rule 5.13.4 |
| shown | `for`, naming the agreement | the frame, §4 |
| shown | an act of another layer made for the agreement, beside that layer's answer | rule 5.6.1 |
| shown | a closing pointer that does not dissolve | rule 5.5.4 |
| shown | a counter signature after the completion | rule 5.4.5 |
| shown | a copy held from elsewhere than the keepers, as evidence | rule 5.8.2 |
| shown | a filling as shown | rule 5.10.2 |
| shown | an act that would reach a filling and does not | rule 5.10.6 |
| shown | the tips of a fork and what is built on them | rule 5.12.3 |
| shown | a tip set aside, and a resolve that counts | rule 5.12.4 |
| shown | a contest, with or without standing | rule 5.14.1 |
| shown | an order from naming, with no qualifier | rule 5.13.4 |
| shown | whether Terms hold from the baker | rule 5.13.4 |
| fork | as rule 5.12.2 says | rule 5.12.2 |
| disputed | as rule 5.12.10 says, and the dissolution where rule 5.5.3 says | rules 5.12.10 and 5.5.3 |
| dissolved and not dissolved | as rule 5.5 says | rule 5.5 |
| met and not met | as the body's cMIP answers, read by rules 5.5.3 and 5.10.7 | rules 5.5.3 and 5.10.7 |
| as shown | every answer of absence, naming the keepers it rests on | rules 5.5.3 and 5.8.3 |
| as anchored | every answer that rests on the record the Terms name, "not yet anchored" among them | rule 5.8.5 |
| per anchoring | as rule 5.8.5 says | rule 5.8.5 |
| relied on, set aside | as rule 5.12.6 says | rule 5.12.6 |
~~~

Note: 58 rows. The paragraph's "Invalid: as the list of §3 says, in its order:" governs the seven invalid statements only, so it is the first row, in its words. The one statement citing no rule: a private act not opened. Where a statement names its rule in its own words ("as rule 5.12.2 says"), the rule cell repeats it.

## E24 · item 2.1 · replaced · Development, §7 (base line 1770)

Old:
~~~
The answers of the frame (§5), as this part gives them. Valid: a specification act in this part's format that passes the rules this part applies to it, Envelopes', Text's and Identity's (the frame, §2). Invalid: a Module that lacks fields 11 and 13 whose field 5 names a held act that is a payment cMIP (§3, Kinds); an act naming in a socket a held cMIP that does not declare the socket's task (rule 8); a text field that is not canonical (Text, rule 1); whatever the frame's, Envelopes', Text's and Identity's rules make invalid of any act (the frame, §3 and §5). Not a Development act: bytes that name this part with a type it does not define; a field not written, or one the kind does not carry, or one absent where the kind carries it; `objects`; a kind the format does not give, or one that is never an act (4, 7); a list out of order or with an entry twice; field 11 other than 0 or 1; field 13 with a value outside 0 to 2, or lacking 0 or 1 where field 11 is 0; field 11 without 13, or 13 without 11. Not valid: a specification act whose field 9 names a held act that is no Text act (the frame, §4); a specification act its creator's rotation left out or disowned, as its creator's (rule 3; Identity, rule 34). Unchecked: a private specification act not opened (the frame, §3); a specification named and not held, and every question it answers (rule 1); every question a specification not adopted answers (rule 10); the act a Module's field 5 names, not held, for whether the Module is a rail Module and for the cMIP it works under (rule 9); a verification rule whose bytes are not held or whose machine is not adopted, for what it computes (rule 22); a socket naming a cMIP not held, or an act naming a specification that is none (rules 8 and 10). Shown: `for`, naming the agreement (§1). Fork: none of this part's; a specification act carries no `objects` and belongs to no chain this part defines (§3). Of what this part gives no answer: the output of a verification rule, which is the ground of an answer in the frame's words and never one of them (the frame, §5; rule 22): for a rail Module's rule, the Module's words about the proof (Money, rule 9); for a cMIP in a socket, the words the part whose socket it is takes from it (the frame, §6). An act that is not a Development act, or that is invalid, is no specification: a verifier that holds it reads nothing from it, adopts nothing by it, and answers unchecked for every act that names it as its specification, Module, unit, scheme or machine, naming it (rules 1 and 10; Envelopes, rule 30).
~~~

New:
~~~
The answers of the frame (§5), as this part gives them.

| answer | of what | rule |
| --- | --- | --- |
| valid | a specification act in this part's format that passes the rules this part applies to it, Envelopes', Text's and Identity's | the frame, §2 |
| invalid | a Module that lacks fields 11 and 13 whose field 5 names a held act that is a payment cMIP | §3, Kinds |
| invalid | an act naming in a socket a held cMIP that does not declare the socket's task | rule 8 |
| invalid | a text field that is not canonical | Text, rule 1 |
| invalid | whatever the frame's, Envelopes', Text's and Identity's rules make invalid of any act | the frame, §3 and §5 |
| not a Development act | bytes that name this part with a type it does not define | this part's §3 |
| not a Development act | a field not written, or one the kind does not carry, or one absent where the kind carries it | this part's §3 |
| not a Development act | `objects` | this part's §3 |
| not a Development act | a kind the format does not give, or one that is never an act (4, 7) | this part's §3 |
| not a Development act | a list out of order or with an entry twice | this part's §3 |
| not a Development act | field 11 other than 0 or 1 | this part's §3 |
| not a Development act | field 13 with a value outside 0 to 2, or lacking 0 or 1 where field 11 is 0 | this part's §3 |
| not a Development act | field 11 without 13, or 13 without 11 | this part's §3 |
| not valid | a specification act whose field 9 names a held act that is no Text act | the frame, §4 |
| not valid | a specification act its creator's rotation left out or disowned, as its creator's | rule 3; Identity, rule 34 |
| unchecked | a private specification act not opened | the frame, §3 |
| unchecked | a specification named and not held, and every question it answers | rule 1 |
| unchecked | every question a specification not adopted answers | rule 10 |
| unchecked | the act a Module's field 5 names, not held, for whether the Module is a rail Module and for the cMIP it works under | rule 9 |
| unchecked | a verification rule whose bytes are not held or whose machine is not adopted, for what it computes | rule 22 |
| unchecked | a socket naming a cMIP not held, or an act naming a specification that is none | rules 8 and 10 |
| shown | `for`, naming the agreement | §1 |
| fork | none of this part's; a specification act carries no `objects` and belongs to no chain this part defines | §3 |

Of what this part gives no answer: the output of a verification rule, which is the ground of an answer in the frame's words and never one of them (the frame, §5; rule 22): for a rail Module's rule, the Module's words about the proof (Money, rule 9); for a cMIP in a socket, the words the part whose socket it is takes from it (the frame, §6). An act that is not a Development act, or that is invalid, is no specification: a verifier that holds it reads nothing from it, adopts nothing by it, and answers unchecked for every act that names it as its specification, Module, unit, scheme or machine, naming it (rules 1 and 10; Envelopes, rule 30).
~~~

Note: 23 rows. The eight "Not a Development act" statements cite no rule; their rule is the format, this part's §3, so the cell says so. The paragraph's two closing sentences, "Of what this part gives no answer: ..." and "An act that is not a Development act, or that is invalid, is no specification: ...", are neither a lead-in nor an answer of one word of §5: they stand verbatim as a paragraph after the table, where the paragraph had them.

## E25 · item 2.1 · new · Text, §7, empty in the base (base line 784)

After: Text's heading `## 7. The answers of this part` (base line 784)

New:
~~~
The answers of the frame (§5), as this part gives them.

| answer | of what | rule |
| --- | --- | --- |
| valid | a Text act that passes rule 14; the text format it names, if any, is asked apart, and the Text act's answer does not rest on it | rules 14 and 4; task 4 |
| invalid | an act that carries a text string that is not canonical, a map's key and a tag's content included: the frame's answer, naming the lowest-numbered of rules 7 to 12 the string breaks | rules 1 and 13; the frame, §3, Text in an act |
| invalid | a Text act that carries `objects` | rule 14; the frame, §5 |
| not a Text act | bytes that name this part with another type; a payload that does not carry at field 0 a text string, at field 1, where present, a hash, and no other key | rule 14; the frame, §3, Closed formats |
| unchecked | nothing, for a text format the verifier does not hold: it checks the Text act by rules 1 and 14 all the same | rule 4; task 4 |
| fork | of nothing: two Text acts naming one act in `prev` are a matter of the sequence, which Identity checks | §3, No chain, no tag |
~~~

Note: Text's §7 was empty (S1's report, 5.10). Written from Text's rules: rules 1 to 14 and task 4 read; rows from rules 1, 4, 13 and 14 and from §3's No chain, no tag, which says "this part answers fork of nothing". Text's rules give no answer of not valid, not shown or shown, so no row: the frame's §4 gives shown of `for` for every layer, and rule 14 says this part reads nothing in `for`. Rules 2, 3, 5 and 6 are client conformance and give no verifier's answer; rules 7 to 12 say which strings a verifier refuses, and the answer for the act is rule 1's and rule 13's.

## E26 · item 2.2 · new · Identity, §4, under rule 5 (base line 521)

After:
~~~
Rule 5. The verifier runs the checks. A verifier MUST run this part's checks, in this order: the checks on every act (the frame, §3, Opening; rules 6 and 7); the genesis checks (rule 1); the rotation checks (rule 27); the everyday checks (rules 7 and 33 to 35); the home receipt checks (rules 20, 21 and 52); conflicting home receipts (rules 44 and 45); log summaries and audits (rule 52); the homeless procedure (rules 46 to 49 and 53 to 55); the objection and absence statement checks (rules 48 and 49); resolving an operator (rule 21); which rotation counts (rule 28); which value counts (the paragraph after rule 17; rules 14, 15 and 31). Where a check does not say what its failure means, the act is invalid. A check the verifier cannot run for want of an act it does not hold makes the act unchecked. In particular, a verifier MUST check the signature against the key it names, and, for an everyday act, that the `binding` names a counting chain act that bound that key (rule 7). A verifier MUST itself compute from signed acts which chain act is the tip, which key signs and whether a rotation counts, and MUST NOT take a home's or any relay's word for it (the frame, §7).
~~~

New:
~~~
| step | check | rules |
| --- | --- | --- |
| 1 | the checks on every act | the frame, §3, Opening; rules 6 and 7 |
| 2 | the genesis checks | rule 1 |
| 3 | the rotation checks | rule 27 |
| 4 | the everyday checks | rules 7 and 33 to 35 |
| 5 | the home receipt checks | rules 20, 21 and 52 |
| 6 | conflicting home receipts | rules 44 and 45 |
| 7 | log summaries and audits | rule 52 |
| 8 | the homeless procedure | rules 46 to 49 and 53 to 55 |
| 9 | the objection and absence statement checks | rules 48 and 49 |
| 10 | resolving an operator | rule 21 |
| 11 | which rotation counts | rule 28 |
| 12 | which value counts | the paragraph after rule 17; rules 14, 15 and 31 |
~~~

Note: Rule 5's sentence is kept whole above the table; the table rows its list in its order, each with the rules the sentence names for it.

## E27 · item 2.2 · new · Agreements, §3, under the bullet Invalid, of this part (base line 1345)

After:
~~~
- **Invalid, of this part**: a cMIP in a socket of Terms, or the words, named by anything but a fingerprint (rule 5.2.1); a pair whose `spec` names a held act that is no specification, the powers taken in the order of `powers` (rule 5.2.6); a role with no spot socket (rule 5.10.1); Terms carrying no `for` whose signer is not among the parties they name as signers, and a position in `authors` that names no party, or one not named as a signer (rule 5.3.1); Terms whose `previous` is not `[]`, and a Statement whose `previous` names a held act that is not its signer's, or not within the same agreement (rule 5.7.1); Terms that do not supply what a cMIP they name declares it needs (rule 5.8.4), a condition on a record the Terms do not name among them (rule 5.8.6); a `role` that names no position of the Terms' `parties`, or one that is no role (rule 5.10.2); and whatever the frame makes invalid of any act (§3 and §5). One fault, one rule: a verifier names, with invalid, the first rule above whose check the act fails, in this order, and need look no further. An act whose route reaches no Text act is not valid, as the frame says (§4).
~~~

New:
~~~
| step | check | rule |
| --- | --- | --- |
| 1 | a cMIP in a socket of Terms, or the words, named by anything but a fingerprint | rule 5.2.1 |
| 2 | a pair whose `spec` names a held act that is no specification, the powers taken in the order of `powers` | rule 5.2.6 |
| 3 | a role with no spot socket | rule 5.10.1 |
| 4 | Terms carrying no `for` whose signer is not among the parties they name as signers, and a position in `authors` that names no party, or one not named as a signer | rule 5.3.1 |
| 5 | Terms whose `previous` is not `[]`, and a Statement whose `previous` names a held act that is not its signer's, or not within the same agreement | rule 5.7.1 |
| 6 | Terms that do not supply what a cMIP they name declares it needs, a condition on a record the Terms do not name among them | rule 5.8.4; rule 5.8.6 |
| 7 | a `role` that names no position of the Terms' `parties`, or one that is no role | rule 5.10.2 |
| 8 | whatever the frame makes invalid of any act | §3 and §5 |
~~~

Note: The sentence giving the order, "One fault, one rule: a verifier names, with invalid, the first rule above whose check the act fails, in this order, and need look no further", refers to the bullet's list, which names a rule for each item: rowable without choosing. The bullet is unchanged above the table. The last row repeats the bullet's citation as it stands, "§3 and §5", bare: the bullet means the frame's sections, and the pointer is reported for the lead.

## E28 · item 2.3 · edited · Identity, §3, Type 0, Genesis (base lines 377 to 386)

Old:
~~~
The payload is a map with these fields, 0, 1 and 2 required:

| field | name | value |
| --- | --- | --- |
| 0 | signing key | `signing-key`: the first signing key |
| 1 | chain key | `chain-key-commit`: the commitment of the chain key that signs the first rotation |
| 2 | homes | `[+ home]`: at least one home |
| 3 | home rule | `? home-rule`: only with several homes (rule 2) |
| 4 | declarations | `? [+ declaration]` |
| 5 | audit | `? audit` |
~~~

New:
~~~
The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | signing key | `signing-key`: the first signing key | yes |
| 1 | chain key | `chain-key-commit`: the commitment of the chain key that signs the first rotation | yes |
| 2 | homes | `[+ home]`: at least one home | yes |
| 3 | home rule | `? home-rule`: only with several homes (rule 2) | no |
| 4 | declarations | `? [+ declaration]` | no |
| 5 | audit | `? audit` | no |
~~~

Dropped: , 0, 1 and 2 required → said at the column required
Source: 0, 1 and 2 required
Note: The column is taken from the prose quoted at Source; the words that said only what the column says are dropped, the rest of the prose kept.

## E29 · item 2.3 · edited · Identity, §3, Type 1, Rotation (base lines 392 to 408)

Old:
~~~
The payload is a map with these fields, 0 to 4 required:

| field | name | value |
| --- | --- | --- |
| 0 | prev | a hash: the chain act before this one |
| 1 | position | `uint`, from 1: this act's position in the identity chain |
| 2 | signing key | `signing-key`: the new signing key |
| 3 | chain key | `chain-key-commit`: the commitment of the chain key that signs the next rotation |
| 4 | kept | `[* kept-tip]`: the sequences kept, one tip each |
| 5 | disowned | `? [+ hash]`: the acts disowned |
| 6 | homes | `? [+ home]`: the new home list, replacing the one in effect |
| 7 | home rule | `? home-rule / null`: a new rule, or `null` to remove the declared rule |
| 8 | declarations | `? [+ declaration]` |
| 9 | | not written, and never reused |
| 10 | audit | `? audit / null`: a new audit, or `null` to remove it |
| 11 | homeless | `? true`: the rotation is a homeless rotation (rule 46) |
| 12 | closure | `? true`: the operator's homes close (rule 50) |
~~~

New:
~~~
The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | prev | a hash: the chain act before this one | yes |
| 1 | position | `uint`, from 1: this act's position in the identity chain | yes |
| 2 | signing key | `signing-key`: the new signing key | yes |
| 3 | chain key | `chain-key-commit`: the commitment of the chain key that signs the next rotation | yes |
| 4 | kept | `[* kept-tip]`: the sequences kept, one tip each | yes |
| 5 | disowned | `? [+ hash]`: the acts disowned | no |
| 6 | homes | `? [+ home]`: the new home list, replacing the one in effect | no |
| 7 | home rule | `? home-rule / null`: a new rule, or `null` to remove the declared rule | no |
| 8 | declarations | `? [+ declaration]` | no |
| 9 | | not written, and never reused | no |
| 10 | audit | `? audit / null`: a new audit, or `null` to remove it | no |
| 11 | homeless | `? true`: the rotation is a homeless rotation (rule 46) | no |
| 12 | closure | `? true`: the operator's homes close (rule 50) | no |
~~~

Dropped: , 0 to 4 required → said at the column required
Source: 0 to 4 required
Note: The column is taken from the prose quoted at Source; the words that said only what the column says are dropped, the rest of the prose kept.

## E30 · item 2.3 · edited · Identity, §3, Type 2, Home receipt (base lines 414 to 421)

Old:
~~~
| field | name | value |
| --- | --- | --- |
| 0 | identity | a hash: the identity whose chain act is held |
| 1 | act | a hash: the chain act |
| 2 | position | `uint`: the chain act's position in the identity chain, 0 for the genesis |
| 3 | log position | `uint`: the receipt's position in the home's log |

All four keys are required. The log position is a counter the home keeps, 0 for its first receipt and one more for each receipt it signs, for any identity; it is the receipt's index in the home's Merkle tree (type 9).
~~~

New:
~~~
| field | name | value | required |
| --- | --- | --- | --- |
| 0 | identity | a hash: the identity whose chain act is held | yes |
| 1 | act | a hash: the chain act | yes |
| 2 | position | `uint`: the chain act's position in the identity chain, 0 for the genesis | yes |
| 3 | log position | `uint`: the receipt's position in the home's log | yes |

The log position is a counter the home keeps, 0 for its first receipt and one more for each receipt it signs, for any identity; it is the receipt's index in the home's Merkle tree (type 9).
~~~

Dropped: All four keys are required. → said at the column required
Source: All four keys are required.
Note: The column is taken from the prose quoted at Source; the words that said only what the column says are dropped, the rest of the prose kept.

## E31 · item 2.3 · edited · Identity, §3, Type 3, Routes (base lines 425 to 431)

Old:
~~~
| field | name | value |
| --- | --- | --- |
| 0 | version | `uint`: 1 for the identity's first routes act, then the previous version plus one |
| 1 | previous | `? hash`: the routes act this one replaces; absent only at version 1 |
| 2 | routes | `[* route]` |

Fields 0 and 2 are required. Version 0, version 1 with field 1 written, or a later version without it, is invalid. An identity MAY declare no inbox route.
~~~

New:
~~~
| field | name | value | required |
| --- | --- | --- | --- |
| 0 | version | `uint`: 1 for the identity's first routes act, then the previous version plus one | yes |
| 1 | previous | `? hash`: the routes act this one replaces; absent only at version 1 | no |
| 2 | routes | `[* route]` | yes |

Version 0, version 1 with field 1 written, or a later version without it, is invalid. An identity MAY declare no inbox route.
~~~

Dropped: Fields 0 and 2 are required. → said at the column required
Source: Fields 0 and 2 are required.
Note: The column is taken from the prose quoted at Source; the words that said only what the column says are dropped, the rest of the prose kept.

## E32 · item 2.3 · edited · Identity, §3, Type 4, Name (base lines 435 to 440)

Old:
~~~
| field | name | value |
| --- | --- | --- |
| 0 | name | `tstr`: the text claimed |
| 1 | naming | a hash: the cMIP that answers task 2 for this claim |

Both keys are required; field 1 is the socket of task 2.
~~~

New:
~~~
| field | name | value | required |
| --- | --- | --- | --- |
| 0 | name | `tstr`: the text claimed | yes |
| 1 | naming | a hash: the cMIP that answers task 2 for this claim | yes |

Field 1 is the socket of task 2.
~~~

Dropped: Both keys are required; → said at the column required
Source: Both keys are required
Note: The column is taken from the prose quoted at Source; the words that said only what the column says are dropped, the rest of the prose kept.

## E33 · item 2.3 · edited · Identity, §3, Type 6, Link claim (base lines 448 to 453)

Old:
~~~
| field | name | value |
| --- | --- | --- |
| 0 | other side | `other-side`: the account the identity claims a link to |
| 1 | proof | `? bstr`: a proof, for task 3, that the other side is the claimant's |

Field 0 is required.
~~~

New:
~~~
| field | name | value | required |
| --- | --- | --- | --- |
| 0 | other side | `other-side`: the account the identity claims a link to | yes |
| 1 | proof | `? bstr`: a proof, for task 3, that the other side is the claimant's | no |
~~~

Dropped: Field 0 is required. → said at the column required
Source: Field 0 is required.
Note: The column is taken from the prose quoted at Source; the words that said only what the column says are dropped, the rest of the prose kept.

## E34 · item 2.3 · edited · Identity, §3, Type 9, Log summary (base lines 465 to 471)

Old:
~~~
| field | name | value |
| --- | --- | --- |
| 0 | size | `uint`: the number of receipts in the home's log |
| 1 | root | a hash: the Merkle tree hash over the log |
| 2 | prev | `? hash`: the log summary before this one |

Fields 0 and 1 are required. The root is the Merkle tree hash of RFC 9162, section 2.1, with plain SHA-256, over the act ids of the home's receipts in log order: a leaf is SHA-256 of the byte 0x00 followed by the act id, a node is SHA-256 of the byte 0x01 followed by its left child and its right child, and the root over no receipts is SHA-256 of nothing. A receipt's log position is its index in the tree.
~~~

New:
~~~
| field | name | value | required |
| --- | --- | --- | --- |
| 0 | size | `uint`: the number of receipts in the home's log | yes |
| 1 | root | a hash: the Merkle tree hash over the log | yes |
| 2 | prev | `? hash`: the log summary before this one | no |

The root is the Merkle tree hash of RFC 9162, section 2.1, with plain SHA-256, over the act ids of the home's receipts in log order: a leaf is SHA-256 of the byte 0x00 followed by the act id, a node is SHA-256 of the byte 0x01 followed by its left child and its right child, and the root over no receipts is SHA-256 of nothing. A receipt's log position is its index in the tree.
~~~

Dropped: Fields 0 and 1 are required. → said at the column required
Source: Fields 0 and 1 are required.
Note: The column is taken from the prose quoted at Source; the words that said only what the column says are dropped, the rest of the prose kept.

## E35 · item 2.3 · edited · Identity, §3, Type 12, Objection (base lines 486 to 490)

Old:
~~~
| field | name | value |
| --- | --- | --- |
| 0 | identity | a hash: the identity whose homeless rotation the home objects to |

Field 0 is required.
~~~

New:
~~~
| field | name | value | required |
| --- | --- | --- | --- |
| 0 | identity | a hash: the identity whose homeless rotation the home objects to | yes |
~~~

Dropped: Field 0 is required. → said at the column required
Source: Field 0 is required.
Note: The column is taken from the prose quoted at Source; the words that said only what the column says are dropped, the rest of the prose kept.

## E36 · item 2.3 · edited · Identity, §3, Type 13, Absence statement (base lines 494 to 499)

Old:
~~~
| field | name | value |
| --- | --- | --- |
| 0 | operator | a hash: the operator whose home did not answer |
| 1 | last summary | `? hash`: the last log summary of that home the auditor has seen |

Field 0 is required.
~~~

New:
~~~
| field | name | value | required |
| --- | --- | --- | --- |
| 0 | operator | a hash: the operator whose home did not answer | yes |
| 1 | last summary | `? hash`: the last log summary of that home the auditor has seen | no |
~~~

Dropped: Field 0 is required. → said at the column required
Source: Field 0 is required.
Note: The column is taken from the prose quoted at Source; the words that said only what the column says are dropped, the rest of the prose kept.

## E37 · item 2.3 · edited · Identity, §3, Type 14, Escape endorsement (base lines 503 to 505)

Old:
~~~
| field | name | value |
| --- | --- | --- |
| 0 | abandoned | `? [+ hash]`: earlier rotations at the same position that the owner abandons |
~~~

New:
~~~
| field | name | value | required |
| --- | --- | --- | --- |
| 0 | abandoned | `? [+ hash]`: earlier rotations at the same position that the owner abandons | no |
~~~

Source: `? [+ hash]`
Note: No prose says what is required; the column is read from the one row's `?`, the CDDL mark of an optional field.

## E38 · item 2.3 · edited · Text, §3, Type 0, Text act (base lines 725 to 730)

Old:
~~~
The payload is a map with these fields, 0 required:

| field | name | value |
| --- | --- | --- |
| 0 | text | `tstr`: the text |
| 1 | format | `? hash`: the fingerprint of the text format; the socket of task 4 |
~~~

New:
~~~
The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | text | `tstr`: the text | yes |
| 1 | format | `? hash`: the fingerprint of the text format; the socket of task 4 | no |
~~~

Dropped: , 0 required → said at the column required
Source: 0 required
Note: The column is taken from the prose quoted at Source; the words that said only what the column says are dropped, the rest of the prose kept.

## E39 · item 2.3 · edited · Envelopes, §3, Type 0, Bake (base lines 830 to 842)

Old:
~~~
The payload is a map with these fields, 0 to 4 and 9 required:

| field | name | value |
| --- | --- | --- |
| 0 | media type | a hash: the fingerprint of the media type; the socket of task 5 |
| 1 | work | a hash: the work hash |
| 2 | locked hash | a hash: SHA-256, untagged, of the locked media |
| 3 | size | `uint`: the size of the work, in bytes |
| 4 | nonce | `bstr .size 24`: the nonce the media is locked with |
| 5 | content key | `? bstr .size 32`: the media's content key; present, the media is public |
| 6 | where | `? [+ tstr]`: hints of where the locked media can be fetched |
| 7, 8 | | not written, and never reused |
| 9 | text | a hash: the Text act that is the bake's human form (the frame, §4) |
~~~

New:
~~~
The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | media type | a hash: the fingerprint of the media type; the socket of task 5 | yes |
| 1 | work | a hash: the work hash | yes |
| 2 | locked hash | a hash: SHA-256, untagged, of the locked media | yes |
| 3 | size | `uint`: the size of the work, in bytes | yes |
| 4 | nonce | `bstr .size 24`: the nonce the media is locked with | yes |
| 5 | content key | `? bstr .size 32`: the media's content key; present, the media is public | no |
| 6 | where | `? [+ tstr]`: hints of where the locked media can be fetched | no |
| 7, 8 | | not written, and never reused | no |
| 9 | text | a hash: the Text act that is the bake's human form (the frame, §4) | yes |
~~~

Dropped: , 0 to 4 and 9 required → said at the column required
Source: 0 to 4 and 9 required
Note: The column is taken from the prose quoted at Source; the words that said only what the column says are dropped, the rest of the prose kept.

## E40 · item 2.3 · edited · Envelopes, §3, Type 1, Key delivery (base lines 850 to 856)

Old:
~~~
The payload is a map with these fields, 0 and 1 required:

| field | name | value |
| --- | --- | --- |
| 0 | act | a hash: the act whose content key this is, or the bake whose media's key this is |
| 1 | key | `bstr .size 32`: the content key |
| 2 | media | `? true`: present, the key is the media's, and field 0 names a bake |
~~~

New:
~~~
The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | act | a hash: the act whose content key this is, or the bake whose media's key this is | yes |
| 1 | key | `bstr .size 32`: the content key | yes |
| 2 | media | `? true`: present, the key is the media's, and field 0 names a bake | no |
~~~

Dropped: , 0 and 1 required → said at the column required
Source: 0 and 1 required
Note: The column is taken from the prose quoted at Source; the words that said only what the column says are dropped, the rest of the prose kept.

## E41 · item 2.3 · edited · Envelopes, §3, Type 4, Encryption key (base lines 864 to 870)

Old:
~~~
The payload is a map with these fields, 0 and 2 required:

| field | name | value |
| --- | --- | --- |
| 0 | version | `uint`: 1 for the identity's first encryption key, then the previous version plus one |
| 1 | previous | `? hash`: the encryption key act this one replaces; absent only at version 1 |
| 2 | key | `enc-key`: the key containers for this identity are sealed to |
~~~

New:
~~~
The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | version | `uint`: 1 for the identity's first encryption key, then the previous version plus one | yes |
| 1 | previous | `? hash`: the encryption key act this one replaces; absent only at version 1 | no |
| 2 | key | `enc-key`: the key containers for this identity are sealed to | yes |
~~~

Dropped: , 0 and 2 required → said at the column required
Source: 0 and 2 required
Note: The column is taken from the prose quoted at Source; the words that said only what the column says are dropped, the rest of the prose kept.

## E42 · item pointer · pointer · Identity, §4, rule 23 (base line 594)

Pointer: is read as rule 5 says: as shown, naming the attempt. → is read as §7 says: as shown, naming the attempt.

Note: Rule 23 pointed at the block "Every verifier gives the same answer from the same inputs" by the rule it stood under; the block now stands in §7.
