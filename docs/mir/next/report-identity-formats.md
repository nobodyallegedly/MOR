*The codemeister's report on Identity's formats and own-bytes checks, 31 December 2026: a record of work and no decision.*

# Identity: the formats and the own-bytes checks to the text

## 1. What was read, and where the work is

- **The text**: `docs/mir/next/MIR.md` at commit `ead81281`, main's head when the branch was cut (sha256 `61c8c52a…`, 1,946 lines). It is the same file as at `b1ea9478`. It was not edited.
- **The branch**: `claude/identity-formats`. The code and the vectors are commit `f65e7b33`; this report is the commit after it, the branch's head.
- **The answers contract was on main**, so every answer here is given through it.
- **What passes**: `cargo build`; `cargo test -p mor-core`, 627 pass, 0 fail, 1 ignored (617 before); `check.py`, 1,092 vectors agree (767 before), Identity's 333 among them; `money_check.py`, 198 agree. The WebAssembly crate builds for its target. Every vector file regenerates byte for byte. No warning was added.
- **`cargo fmt`** was run on the new files, on `identity.rs`, which is written anew, and on the files that were formatted before. `chain.rs`, `act.rs`, `envelopes.rs` and most test files were not formatted before, and doing it now would bury this change.
- **No code of Agreements changed.** Its tests did, where they make a chain key (part 2).
- **`docs/state-of-mor.md`** was not touched. Its line on Identity's code is out of date once this is merged.

## 2. The schemes

An identity has two keys, and each now has one scheme and no other: 1 for the signing key, 2 for the chain key. The older draft's scheme 3 (SLH-DSA-SHA2-128f) is out of the code, with the crate feature that carried it.

What is answered of an act's signature (`act.rs` for its shape, `sig.rs` for the rest):

| the fault | the text | the answer |
| --- | --- | --- |
| scheme 3, or a hash | "a signature whose scheme is 3 or a hash is invalid" (the frame, §3) | invalid, under the frame's §3; the reason names scheme 3, or says it is a hash |
| any other number | "The scheme is an unsigned integer, 1, 2 or 3, or a hash" (the frame, §3) | not an act |
| a wrong length | "A key or a signature of a founding scheme whose length is not the table's makes the act invalid." (Identity, §3) | invalid, under Identity's §3 |
| it does not verify | "a verifier MUST check the signature against the key it names", and "Where a check does not say what its failure means, the act is invalid." (rule 5) | invalid, under rule 5 |

- **Here the text and the brief differ.** The brief asks that an act under scheme 3 be answered as one under a scheme the verifier does not implement. The text has no such answer for an act: "no act is unchecked for its scheme" (the frame, §3). The code follows the text.
- **Which key may sign what** is rules 1, 6, 7 and 8, in part 4.
- **One leftover lets a chain key sign where a signing key should**: the older draft's identity with no signing key, whose genesis a chain key signs. The older Agreements module's tests stand on it. It is in `core/src/identity/older.rs`, labelled, with the other leftovers that module needs, and only a verifier made for that module (`with_mirs`) reads it. To any other, the same genesis is not an Identity act.
- **The browser library** makes and reads chain keys of scheme 2 alone. The stop `genesis-unknown` is gone from it: no genesis is unknown for its scheme any more.

**Vectors.** `signatures.json` has the two schemes: Schnorr with nine signatures that must fail, SLH-DSA-SHA2-128s with eight. `sigs.py` verifies those two and nothing else. An identity is its genesis's act id, and a genesis commits a chain key, so every identity and **every act id in `verdicts.json` changed**. Of its 618 cases four changed verdict, one was rewritten and kept its verdict, and one was added:

| case | before | now |
| --- | --- | --- |
| an act signed under a scheme named by a hash | unknown | invalid |
| a rotation to a signing key of such a scheme; the same, its key 31 bytes long | valid | invalid |
| a later act signed under that scheme | unknown | invalid |
| a text act carrying `acks`, signed under such a scheme before, bound to a rotation not held now | invalid | invalid |
| a text act bound to a rotation not held (added) | | unknown |

**Tests.** `core/tests/signatures.rs` has eight: the two schemes against BIP-340's own vectors and against a second implementation of FIPS 205, each fault of the table above, and that nothing verifies under scheme 3. In the other tests, those of Agreements among them, making a chain key no longer takes a scheme. The seller of `vows.rs` and of one vector case has another name, for the reason in item 38.

## 3. The formats

`core/src/identity.rs` holds §3's formats: fourteen types and nine forms. A fault answers **not an Identity act**, saying where it lies: a field, the type, a key that is no number, or `objects`. The library refuses to write such an act too. The inside's field 7 answers **not an act**: the table's row says "not written, and never reused", and "A map that carries a key the shape does not list" is "outside the shape: the bytes are not an act" (the frame, §3, Keys).

**What changed in answer.** The library as it was before was asked about the same 172 acts. It answers 157 alike. The other fifteen:

- **Taken before, refused now** (6): a pair of specification and kind written twice (three acts); a rotation with no signing key; a rotation with the older draft's successor at field 9; an inside with field 7.
- **Invalid before, not an Identity act now** (9): a genesis with no signing key; an objection, an absence statement or an escape endorsement with no entry in `objects`, or with two (six acts); types 15 and 16.

And the other way: a routes act of a wrong version, and a chain act that declares a signing key of a wrong length, were outside the format. They are within it now, and a rule makes them invalid (part 4).

Every type is tried in the same ways: each required field missing; each field holding another kind, or a hash of 31 bytes; each optional field written as `null` where its format does not say `/ null`; a key the format does not list; a key that is a text or a negative number. What else is tried:

| type | within | not an Identity act | beside those ways |
| --- | --- | --- | --- |
| 0, genesis | 2 | 20 | `homes` or `declarations` empty; a home outside its form; one pair twice, with two values, or once as `null` |
| 1, rotation | 3 | 31 | `homeless` or `closure` written as false; `disowned`, `homes` or `declarations` empty; one pair twice; field 9 as the older draft wrote it |
| 2, home receipt | 2 | 13 | two more are not an act: a field written twice, and field 7 of the inside |
| 3, routes | 3 | 13 | the outbox kind written, as 0; a kind 2; a route with no hint |
| 4, name | 1 | 8 | |
| 5, name withdrawal | 1 | 3 | |
| 6, link claim | 2 | 7 | |
| 7 and 8, link confirmation and termination | 1 each | 3 each | |
| 9, log summary | 2 | 11 | |
| 10, cosignature | 1 | 3 | |
| 12, objection | 1 | 8 | no entry in `objects`; two |
| 13, absence statement | 2 | 11 | no entry in `objects`; two |
| 14, escape endorsement | 2 | 8 | no entry in `objects`; two; `abandoned` empty |
| 11, 15 and 16, not written; 17, not defined | 0 | 4 | type 16 as the older draft wrote it |

| in `identity.json` | before | now |
| --- | --- | --- |
| complete acts, by format | none | 172: 24 within, 146 not an Identity act, 2 not an act |
| the nine forms on their own | none | 75: 25 within, 50 outside |
| the checks of part 4 | none | 86 |
| **in all** | **none** | **333** |

`open-act.json` has two cases more, 12 in all: field 7 of the inside, and a field 11 of the wrong kind. The second checker, `identity_check.py`, is written from the text and shares no code with the library. Given fifteen wrong files, each with one thing changed, it refused all fifteen.

## 4. The own-bytes checks

They are in `core/src/identity/rules.rs`. An act gets one answer for each rule that has one against it, never folded into one, and never "valid": no answer means only that these checks find nothing. Of one rule's checks, the first that fails gives the reason.

| of what | the text's sentence | answer | vectors |
| --- | --- | --- | --- |
| genesis | rule 1: no `signer`, `binding`, `prev` or `objects`; signed with the key field 0 declares, "whose scheme is 1"; "the chain key commitment at its field 1 names scheme 2"; "a home rule it declares fits its homes (rule 2)". "A genesis that fails any of these is invalid." | invalid | 16 |
| genesis | rule 14, The end: "a genesis carrying an end is invalid" | invalid | 1 |
| rotation | rule 6: "such an act claiming type 0 or 1 is invalid, the genesis excepted" | invalid | 1 |
| rotation | rule 8: `signer`, and no `binding` or `prev`; "its position is 1 or more"; "the scheme in its signature is 2"; field 2 of scheme 1, field 3 naming scheme 2; the home rule, where the rotation writes the homes too; "where field 11 is written, field 6 is too". "A rotation that fails any of these but the last is invalid" | invalid | 16 |
| rotation | type 1, of an end: "any other value is invalid" | invalid | 3 |
| the end a rotation declares | rule 14, The end: "An end whose protocol is MOR is not valid, naming this paragraph, and the rotation carrying it still counts by its own checks" | not valid, of the end and not of the act | 1 |
| genesis, rotation | rule 37: "a chain act carrying an audit that is not is invalid" | invalid | 4 |
| genesis, rotation | §3, of the signing key declared: a length that "is not the table's makes the act invalid" | invalid | 2 |
| routes | type 3: "Version 0, version 1 with field 1 written, or a later version without it, is invalid." | invalid | 3 |
| every type but 0 and 1 | §3: it "carries `signer`, `binding` and `prev`. An act of these types whose outside or inside departs from this is invalid." | invalid | 3 |
| any act but a rotation, whatever its specification | rule 7: "An act signed with a chain key MUST be a rotation; any other act so signed is invalid." | invalid | 3 |
| every type but a link's three | rule 56: "A verifier that opens a private Identity act of any other type answers invalid." | invalid | 11 |
| any act | its signature: the table of part 2 | invalid | 6 by scheme, 6 by length, 3 altered |

Sixteen of the 86 cases have no answer against them.

**New as an answer from the bytes alone**: the schemes of the two keys (rules 1, 6, 7 and 8); an end on a genesis, and an end of another value; and of a rotation, a home rule that does not fit the homes beside it and an audit that cannot be met, which the chain verifier saw only once it held the chain act before. The older code made the other checks too, two of them under another word (part 3).

**Where it stops.** At each rule that reads another act, which is the chain verifier's:

| act | rule | the act it needs |
| --- | --- | --- |
| rotation | 8 | the chain act field 0 names: its commitment, its position, and the homes or the home rule this rotation leaves in effect |
| rotation | 16 | the sequence of each kept tip |
| everyday act | 7 | the chain act `binding` names |
| home receipt | 21 | the chain act it names |
| cosignature | 38 | the log summary it names |
| objection, absence statement | 44, 45 | the homeless rotation, and the chain before it, which names the old homes and the auditors |
| escape endorsement | 48 | the homeless rotation, and the chain act before it |
| routes | 57 | the routes act field 1 names |
| name withdrawal | 57 | the name act it names |
| link confirmation, link termination | 53, 54 | the claim it names |

The two proofs of type 9 "are not acts" and are checked against acts held. They stay the chain verifier's, as numbers and hashes: nothing reads their forms from bytes.

## 5. What writing the formats and checks found

Thirty-nine items, reported and not fixed. "The code" says what it does meanwhile, and "vectors" whether a vector holds it. Those that weigh most, for an owner or for the next session, are 1, 10, 19, 29 and 31.

### A. A format admits it, and no rule gives it a word

The code gives none of these an answer, and no vector holds one.

1. **`for` on an act of Identity.** "Any act but an act of Identity MAY carry it; an act of Identity MUST NOT." (the frame, §4). What is answered of an act that does is said nowhere. The inside's table lists field 11 for every act. "No format of this part lists `for`" (Identity, §1) points to the format's word. "Where a check does not say what its failure means, the act is invalid" (rule 5) points to another, and is said of "this part's checks".
2. **An act that names nothing, or the wrong thing.** Of a name withdrawal, a link confirmation, a link termination and a cosignature: "For these four kinds one such entry is enough" (§3). Of none, nothing is said; of the other three types it is: "more entries, or none, puts the act outside its format". Nor is it said what an entry with a wrong first item does, save for a link ("a verifier reads any entry whose second item is the claim"); nor an entry that names an act of another type; nor `objects` on the types that are given none (2, 3, 4, 6 and 9).
3. **An act that names two identities.** An objection names the identity "at field 0 and `[ identity, homeless rotation ]` in `objects`" (rule 44). Where the two differ, there is no word, nor for an endorsement whose entry names another identity than its signer. The chain verifier passes over both in silence.
4. **A receipt that contradicts itself.** The genesis is at position 0, and its act id is the identity (rule 1). A receipt that names position 0 and another act, or the identity's own id at another position, agrees with no chain act. By rule 21 it "is ignored for every purpose", which is no word of the frame's list.
5. **A receipt for oneself.** "A self-hosted home signs no home receipts" (rule 4). One that is signed has no word. The chain verifier never counts it.
6. **An empty log with another root.** "the root over no receipts is SHA-256 of nothing" (type 9). A summary of size 0 with any other root is wrong by its own bytes.
7. **Lists that repeat.** "the sequences kept, one tip each" (type 1, field 4), and two tips that name one act or one sequence. A hash twice in `disowned` or `abandoned`. Two routes of one scope and one kind. An endorsement that abandons the rotation it endorses. The pair-once sentence is of declarations alone.
8. **Field 0 at position 1.** At position 1 it must be the signer, since an identity is its genesis's act id; at a later position it cannot be. The rotation's own bytes show both. Rule 8 asks it of "the chain act its field 0 names", so the code stops there.
9. **Another kind under Identity's own name**, `[ IDENTITY, 1, … ]`. The end is "the kind this part defines under its own name" (§2), kind 0. Of any other, nothing.
10. **A chain key committed twice.** "A chain key signs once" (§2), and it "signs that rotation alone" (rule 12). A rotation may commit, at its field 3, the very key that signs it: its own bytes show it, and rule 8 asks of field 3 only that it names scheme 2. The chain verifier counts such a rotation, and the next one, signed with the same key. By rule 12 two rotations signed with one chain key "are competing rotations at one position"; these stand at two.
11. **A signing key that is no key.** A key of scheme 1 is "32 bytes, x-only" (§3), and about half of all strings of 32 bytes are no key at all: the curve has no such point. A genesis that declares one is refused by its own signature. A rotation that declares one counts, though its own bytes show it, and the identity can sign nothing until the next.
12. **Links and names that say nothing.** A claim whose other side is its own signer. A proof beside a MOR other side, where "task 3 is not asked" (§5). A `mor` identifier of another length, which "names no MOR identity, and no client follows it" (§3). A confirmation or a termination by an identity that is no side of the claim. An empty name, protocol or hint.
13. **Fields no rule reads.** `prev` of a log summary, and `last summary` of an absence statement. What they name is checked nowhere.

### B. One fault, two words, or a word that had to be inferred

14. **A required field missing, or no home.** By the tables, outside the format. By rules 1 and 8, invalid: "it declares at least one home", "it carries a signing key at field 2". The code reads the format first. Vectors: yes.
15. **A bound in a format's table.** "`uint`, from 1" (type 1, field 1); "only with several homes (rule 2)" (type 0, field 3). By the tables, outside the format; by rules 8 and 1, invalid. The code: invalid, as type 3 says of a version 0. Vectors: yes. No sentence draws the line between this item and the one before.
16. **A scheme numbered 4.** In a payload, `scheme = 1 / 2 / 3 / hash` puts it outside the form, and the same sentence ends "any other value is invalid" (§3). In an act's signature it is outside the frame's shape. The code: invalid in a payload, not an act in a signature. Vectors: no; a test.
17. **Types 11, 15 and 16** "are not written, and never reused" (§3). What one that is written gets is not said, nor what a type above 14 gets. The code: not an Identity act, since no format is theirs. Vectors: yes.
18. **An end of another value.** "any other value is invalid" (type 1): the declaration, or the rotation that carries it? The code: the rotation. Vectors: yes. Then an end that points to MOR costs only the end (rule 14), and an end whose value is a number costs the rotation.
19. **An end whose value is `null`.** "`null` removes the kind" (§3, `declaration`); "any other value is invalid" (type 1); "An end is one way" (rule 14). And is a genesis with one "a genesis carrying an end"? The code answers nothing. Vectors: no.
20. **Not valid, of an end.** The word is said of a declaration, which is no act, and from the rotation's own bytes, where the frame's word is *invalid*. The code gives it apart from the act's answers. And "whose protocol is MOR": the protocol is `mor`, "three small letters exactly" (§3), so an end that writes `MOR` is, to the code, a transfer to some other protocol.
21. **Private, or signed with a chain key, and outside its format.** "A verifier that opens a private Identity act of any other type answers invalid" (rule 56), and a type 17 is another type; "any other act so signed is invalid" (rule 7). The format says not an Identity act. The code gives the format's word and asks no rule. Vectors: no.
22. **Invalid, before the act named is held.** An everyday act signed under scheme 2 is invalid ("any other act so signed is invalid", rule 7), and "where the `binding` is not held, the act is unchecked" (the same rule). Rule 8 gives an order, and puts two checks that need the chain act before ahead of those on fields 2, 3, 7, 10 and 11, which do not. The code: invalid wherever the act's own bytes show it, since no other act could change that. Vectors: yes.
23. **A signature that does not verify.** Of a genesis and a rotation, rules 1 and 8 give the word. Of every other act only rule 5's default does, and the frame's list of what is invalid (§5) leaves it out. It is also an answer on one copy: the act id does not cover the signature, so a verifier with a spoiled copy answers invalid of an act that another answers valid. The code: invalid, naming rule 5 for every act. Vectors: yes.
24. **One fault, two rules.** A rotation signed with a signing key fails rules 6 and 8; a genesis signed with a chain key, rules 1 and 7; an everyday act with no `prev`, the frame's Sequences and Identity's §3; an audit that cannot be met, rule 1 or 8, and rule 37. The word is the same; which rule the ground names is not said. The code answers under each, and of an audit under rule 37 alone. Vectors: yes.
25. **What §7 and rule 5 leave out.** §7's one row for "not an Identity act" is the pair written twice; the frame gives the word for every fault of a format (§5). Its row for *invalid* points to "this part's §4"; §3 makes invalid a length, an end's value, a routes act's version and an everyday act's missing fields. Rule 5's twelve steps have none of these, nor rule 56.

### C. The frame's inside, and Identity's formats

26. **Row 7.** It stands in the inside's table, "not written, and never reused", so whether it is "a key the shape does not list" can be read either way. The code refuses it. Vectors: yes. A rotation's field 9 has the same words, and "no" under *required*, as an optional field has.
27. **Not read, and a knot.** On a rotation `objects` "is not read", nor are a chain act's `refs` (§3). The frame: "Any act id in a field of an act the verifier holds is a knot, whatever layer either act belongs to" (§3, Order). Whether a rotation's `refs` show an order, and whether its `objects` can fork a chain, is said both ways. The chain verifier follows both for order.
28. **A route's kind.** `? kind: 0 / 1` admits a written 0; the words beside it say "never as 0" (§3), and the frame puts it outside the format (§3, Absent fields). The code refuses it. Vectors: yes.

### D. Met while writing part 6, in rules that read other acts

29. **Invalid, where an act not held can change the answer.** A homeless rotation loses to one that counts under the old homes' rule (rule 49). A rotation built on it names no chain act of the identity, and is invalid (rule 8). Then an endorsement abandons the winner (rule 48), the homeless rotation counts, and the one built on it is valid. The frame, §5: "An act is never invalid where an act the verifier does not hold could change the answer." Rule 45 says of the same place in a chain "not valid, naming the objection, never invalid".
30. **An act that does not fit its place in a kept line** "cannot be proven kept, and is not shown as kept" (the frame, §3). Not valid, or unchecked?
31. **An old act, and a rotation that does not name its sequence.** A kept act "stays valid, however old", "a later rotation changes nothing of it", and "A rotation applies only to acts signed with the key it replaces" (rule 16). But "A sequence whose acts' `binding` names a chain act before a rotation, and for which the rotation names no kept tip, is left out whole: every act of it is not valid" (rule 18; rule 17 says the like of one act). A sequence that ended under an earlier key, that the rotation of that key kept, and that the next rotation does not name, falls under both. Under rule 18 an owner names every finished sequence again at every rotation, or loses it. The chain verifier follows rule 16.
32. **Abandoned, from when?** "an abandoned rotation never counts afterwards" (rule 48). While the homeless rotation still lacks its new homes' receipts, does the abandoned one count? If not, neither does. And "earlier rotations at the same position" (type 14): no order stands between two rotations at one position.
33. **Which fork rule 40 means.** At "a fork of two rotations revealing one chain key" the audit in effect before the position is used. A normal and a homeless rotation at one position reveal one chain key too, and the homeless one's receipts are "checked under the audit requirement it declares or inherits" (rule 42).
34. **A version that skips.** Each act of a numbered line carries "its version plus one", and "Two acts naming one predecessor" are a fork (the frame, §3). An act that names the right predecessor with a wrong version is off the line by the first, and forks it by the second.
35. **Going on from an act left out.** Under a new key a sequence goes on from the kept tip, or begins with an empty `prev` (rule 18). An act whose `prev` names an act the rotation left out does neither.
36. **A receipt outside a cosigned summary.** Under an audit it "does not count" (rule 37). Of two in conflict, the one outside "becomes not valid" (rule 35). A proof that arrives later would change the answer. The chain verifier does not count it, and calls it valid.
37. **Homes and auditors that do what they MUST NOT.** An auditor "MUST NOT cosign two summaries of one home neither of which extends the other" (rule 38). What the second cosignature is worth to a verifier is not said, nor what two receipts of one home at one log position are. And no verifier can check that an auditor asked for a consistency proof first (rule 38), that an old home does not hold a homeless rotation as the identity's (rule 44), or that a home stores its private links (rule 25). Other rules say so of themselves; these do not.

### E. For Agreements' session

38. **The older module reads a vow in the order of act ids.** `vow_unjudged` (`core/src/agreements/view/vows.rs`) reads the payments of a vow in that order, and passes over a record of a payment it has counted already. So an unanswered claim is read only where it sorts before the answered claim of its payment, and once two are read the vow is unknown. The same sales, with other salts, can get another answer. On the code before this change, giving the seller of `vows.rs` another name, and nothing else, makes the same four tests fail under six names of ten. The new identities did the same. The seller has a name under which they pass; the module was not touched.
39. **The newer checker** (`core/src/agreements_new/check.rs`) answers *unknown* of an act signed under scheme 3 or a hash, where the text says invalid. Its rule E3 names the inside's field 7, which the shape of an act now refuses before it; the rule named in one of its vectors changed with that.

## 6. The chain verifier

### What was touched

In `core/src/chain.rs`, each because a function it calls changed:

- An act added is asked `sig::check_act` and `identity::older::read` (which asks `identity::rules`), in place of the older checks one by one. `Held` keeps the reason a signature fails, and Identity's answers in place of `IdError`.
- A signature's verdict is valid or invalid, never unknown. What read the third is gone: `Stop::GenesisUnknown`, and a condition in `standing`.
- An act whose inside carries field 7 is held only by a verifier made for the older Agreements. `acks_allowed` answers yes or no.
- The private-act test is rule 56's, in `identity::rules`; `is_link_type` is gone.
- Two types are named from `identity::older`, and comments say what is so now.

In `core/src/chain/record.rs`, Identity's own-bytes answers and the signature's ground are read, no longer translated. No decision about a rotation, a receipt, a kept tip, an objection or an endorsement was changed.

### The gap, rule by rule

What the verifier answers today was asked of it, in throwaway tests or in those of the repository, save where the table says "read". "Agree" is of what a verifier answers; the duties of owners, clients and homes are not in it.

| rule | the verifier today | the text | |
| --- | --- | --- | --- |
| 1, 2, 6, 32 | the own bytes; homes counted by operator; the default rule | the same | agree |
| 3, 13, 15, 19, 20, 25, 27–29, 43, 47, 51, 52, 55 | nothing of its own | duties, costs, and what a verifier is not to read into an act | agree |
| 4 | a self-hosted rotation counts alone; of two, neither; a homeless one only by an endorsement | the same; of two, *fork* | the word differs (rule 30) |
| 5 | the own bytes when an act is added, the rest when it is asked about | twelve steps | the order shows only at rule 7 |
| 7 | bound to a rotation that lost: invalid | not valid | **differ** |
| | bound to a rotation that waits, and signed with another key: unchecked | invalid: "this failure is read before the others" | **differ** |
| | bound to a homeless rotation an objection undid: unchecked; to one built on it: invalid | not valid, both | **differ** |
| | bound to an act of another specification: unchecked (`Scoped`) | invalid, by rule 5's default | **no longer in the text** |
| | the rotation is named, and not whose receipts are lacking | "naming the rotation and the receipts lacking" | **differ**; rule 9 too |
| | bound to a rotation an endorsement abandoned: not valid, naming the escape | as a left-out act | agree |
| 8 | at position 1, a field 0 that is not the signer: unchecked, though the act it names is held | invalid | **differ** (item 8); the rest agree |
| 9 | counts once the receipts meet the rule before it | the same | agree |
| 10 | the same counting | and nothing after an end | agree, but for the end and rule 36 |
| 11 | six reasons (`Stop`) | seven: the end is the seventh | **differ** |
| | at a fork, a receipt that does not count yet turns the reason to *none counts yet* | the fork stands first | **differ** |
| 12 | two rotations of one key compete at one position | the same | agree; item 10 |
| 14 | the latest value of each pair stands; `null` removes it | the same | agree |
| 14, The end | read nowhere: the rotation counts, so does the one after it, and acts bound to either are valid | the one after it, and the acts bound to either, are not valid, naming the end (rule 7 too) | **not built**; `rules::end` reads its bytes |
| 16 | tips, their fit and what lies below them; an act is judged by the first rotation after its `binding` | the same | agree; item 31 |
| | in a line rebuilt, an act with a wrong `summary` is valid, one with a wrong `position` not valid | item 30 | **no word in the text** |
| 17 | left out or disowned, and relied on by another identity: `Disputed`; `Unknown` or `Pending` while that cannot be told | not valid: "Nothing another identity does keeps a left-out or disowned act valid" | **no longer in the text**; the rest agree |
| 18 | a sequence no tip names is left out whole | the same | agree, but for item 31; of item 35, valid as shown |
| 21, 22 | a receipt that does not agree, or is of no home, counts for nothing | the same | agree |
| 23 | led back to an identity being resolved, takes its chain on its own signatures | the same | agree; an endorsement is not read there (read), and the text does not say |
| 24 | what evidence counts | the same | agree |
| | a receipt that counted, left out by its operator's later rotation: not valid, and the position is marked contested | it "stays valid" | **differ**; the rotation still counts |
| 26 | an answer that rests on the verifier's own attempt is as shown, naming the homes tried | the same | agree |
| 30 | two rotations and neither counts: each unchecked, naming itself | *fork*, naming both | **differ**; the loser, not valid, agrees |
| 31 | the loser names the one that counts | the same | agree; the acts bound to it, rule 7 |
| 33 | bound to a rotation of a fork: unchecked, naming the rotation | unchecked, naming the fork | **differ** in the ground |
| 34 | an outvoted home's receipt counts for nothing there, and is not held against it | the same | agree |
| 35 | neither receipt counts; the position is given (`contested`) | "MUST show both with its answer" | **differ** in what is shown |
| 36 | a home that has no vote under the rule, or a new home at a homeless rotation, and that keeps two receipts, is not proven dishonest: its receipts count later | any operator whose conflict survives | **differ**; the operator and the position are not in the record |
| 37, 39 | an audit's cosignatures and inclusion proofs | the same | agree |
| 38 | two summaries are never compared, and no consistency proof is read (read) | they "carry no verdict on any receipt" | **not built** |
| 40 | the audit the rotation declares or inherits; the one before it, between normal rotations alone | the same | agree; item 33 |
| 41, 42, 44–46 | the homeless procedure, objections, closures | the same | agree |
| 48 | the endorsed homeless rotation counts without the third and fourth steps; an abandoned one stops at once | the same | agree; item 32 |
| 49 | the old homes' rotation wins | the same | agree; the record names rule 30 |
| 50 | finality, and the attempt that never gives it | the same | agree; the acts bound to one undone, rule 7 |
| 53 | an account elsewhere: not linked | unchecked, without task 3's cMIP (§5) | **differ** |
| | one side missing: not linked, naming nothing | "naming what is missing" | **differ** |
| 54 | ends the link for acts that reach the termination by `prev`, `objects`, `refs` or `acks` | "directly or through acts that name it", in any field | **differ** |
| 56 | a private link found at the homes its `binding`'s chain act names | the same | agree |
| 57 | routes: the line and its forks | the same | agree; item 34 |
| | a routes act that cannot be judged is passed over, and the one before it given, with no word | unchecked (the frame, §5) | **differ** |
| | names: no function reads which counts | a name counts while no valid withdrawal names it | **not built** |
| §7 | "which chain act is latest" (`Resolution::latest`) and a counting rotation's *valid* carry no qualifier | as shown | **differ** |

**What else the verifier has, and the text no longer has**: acknowledgements and who relied on an act (`acks`, `acked_by`, `acknowledged`, `keeper_recorded`, `Judged::Disputed`, `Tally::disputed`); witness acts, type 15; chain signatures, type 16 (`candidates`, `key_set_by`, `beyond`, `built_on_voided`); identities with no signing key; succession, a rotation's field 9 (`SuccessionSeen`); scoped keys. The older Agreements module rests on them.

**What the next Identity session needs answered first**: item 29, for the word of a rotation built on one that lost; item 30, for a line rebuilt; item 31, for which rotation judges an old act; items 32 and 33, for a homeless rotation beside a normal one; item 34, for routes; item 19, before the end is built. And from the contract's report (`report-answers-contract.md`), its items 10, 20, 22, 24, 33 and 36.
