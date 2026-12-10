# The MIR, Identity's part: report of session I1

*The scribe's, 10 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from da52653e (session F2's last commit). Draft 16 stays the record; nothing is merged until both have read it. F2's report is in this file's history at da52653e.*

## In plain words

Identity's part is written after the frame, from draft 16, by three moves and no fourth. What served only things that are gone is removed: the collective, the old grant with its scoped key, the keeper's record, and what draft 16 held only for Agreements as it was, the chain signature first. The reasoning, the advice, the history, the "how to read", the stated costs, the examples and the freeze scenarios leave for the companion or stay in the record. Everything else is said once, in the frame's words: draft 16's own answer words (valid, invalid, void, disputed, pending, unknown, scoped, contested, "not counting", "re-homed without audit") are each given in the frame's closed list. No rule of Identity decides anything other than it did in draft 16; where a word of the list carries a rule's decision only together with the rule it names, the report says so and asks the MOR lead to read it. Nothing was stopped at; thirteen questions are below, one set apart for Nobody, allegedly. The part is 659 lines and 13,768 words against draft 16's 1,114 and 21,933: about three fifths of the words, with every rule but one (rule 8, the scoped key's) and every format but one (type 16, the chain signature's).

## What was removed

Each with his line, counted in draft 16 as whole words (case ignored); the companion's 5.2 has the detail.

| Removed | His line | Count in draft 16 |
| --- | --- | --- |
| The collective: the identity with no signing key and a founding agreement; its genesis signed by a chain key; its rotation installing no key; its homeless rotation as its own escape endorsement; everyday check 4; the one-way door in the format (genesis field 0 and rotation field 2 are now required) | "That is gone. It was replaced by the concept of agreement as a party" (10 December) | "collective" 40 |
| The old grant: the scoped key, the grant key, the answer word "scoped", rule 8 whole, the scoped branches of everyday check 2, rule 5, rule 34 and the private-link list; rule 16's second sentence; the bridges built "on grants" | "Agreed. Grants can be built with safer mechanics elsewhere" (2 December) | "scoped" 21, "grant" 11 |
| The keeper's record: rule 34's second bullet and "save the exception stated there for keeper records"; the paragraph "Agreements' exception for a keeper's record"; the keeper in everyday check 2; "Keepers MUST (see Agreements)" of rule 23; "no keeper record" among what nothing binding may be | "It’s a service people can run to serve agreements, not a must, I’d say" (28 November) | "keeper" 21 |
| Held only for Agreements as it was: the chain signature (type 16, section 7, its checks, its mentions); thirteen Agreements rules cited by old number; "stake transfers", "a seller's sale", "a relied-on version's completeness", `MOR/law/leftover` | the ground for Identity: "removed where nothing else rests on it"; "Nothing is ever updated, it’s new acts." | "chain signature" 32, "Agreements rule" 13, "stake" 3, "transfer" 4 |
| Clock and time | "No such thing as a clock on MOR. There is anchoring." (2 December); "Yes, the core documents should only state the bare minimum." (10 December) | "clock" 3, "time" 6 |
| MICS | "One document, the MIR" (9 December) | "MICS" 3 |

## What was taken out, and where

To the companion's 5.3, or to the record (draft 16 on main): "How to read this MIR"; the glossary "Words used in this MIR" (each word now defined in bold where first used, in §2 of the part); fifteen *In short* summaries; eighteen stated costs (sixteen distinct, listed by rule in the companion so that none is mistaken for an oversight); the thirty-three reasoning bullets, by title; the italic commentary beside each rule; the thirty-one freeze scenarios, walked on the part in the companion's 5.8; every example of use, the example address among them; the "Parameters" section, whose settled items are the part's §3 and whose open items are its §6.

## What was kept because something rests on it

1. **The chain signature, first.** Draft 16 says Agreements uses it; draft 26 names it nowhere (0), Money 15 nowhere (0), no Dubs' stand-in row names it. Within Identity it rests on one thing: the third of three means by which a successor confirms a succession, "by a chain signature of the successor naming the rotation, which a collective signs under its key grammar", whose stated cost and whose scenario (5.8b) tie it to the collective; a person has the two other means. The audit's I12 reads "the collective's confirmation: gone with the collective". So nothing else was found to rest on it, and by the ground's rule it is not written: type 16, section 7, its checks, and its mentions in receipt check 1, "Which rotation counts", everyday check 2 and the escape endorsement's binding. The part says where it fell, each "to check"; the companion's 5.4 keeps its format whole so that it can be put back. Reported, not decided: question 5, and the one set apart for Nobody, allegedly.
2. **The declarations slot** (rule 31): Money 15 rests on it (the vault, the routing and custody declarations "sit in Identity's declarations slot (Identity rule 31)").
3. **The witness act** (rules 10, 11; type 15): draft 26 §2 rests on it; the ledger made reliance a witness act (26 November).
4. **Rule 34's acknowledgement bullet**: draft 26 §2 rests on it ("those kept because another relied on them (rule 34)").
5. **Rules 6 and 7** (the two keys): Money 15 cites them for its two pots; rule 7 now says "a rotation" only.
6. **The `successor` shape**, shared with the link claim; **the proofs** and the Merkle tree (RFC 9162), audit resting on them; **the three tasks**, the frame's table resting on them.
7. **A relay's identifier**, for a home: its operator's identity ("A home's address"), which draft 26 and DubLaw's I2 read; the frame's §9 item stays open for Envelopes' half.

## The frame's twelve

Each line of the frame that waited on Identity, confirmed or corrected in the frame's text (ten lines, twelve markings; the frame otherwise untouched, 162 lines before and after):

| # | Line | Confirmed or corrected |
| --- | --- | --- |
| 1 | §2, one signer: "its keys sign for it" | confirmed; the marking gone |
| 2 | §2, how an act is signed: the scheme by number or fingerprint | confirmed |
| 3 | §2, "the key that signs is bound to the signer's identity chain by the act's `binding`" | **corrected**: a genesis and a rotation carry no `binding`; now "by the act's `binding` for every act but an act of that chain, whose key the chain act before it commits" |
| 4 | §2, the verifier's check of signature and binding | **corrected**: "for an act that carries `binding`, that it names an act of the signer's identity chain that bound that key and counts" (draft 16's everyday check 2 requires that the act counts) |
| 5 | §2, "its word for such an act" (a scheme not implemented) | confirmed with the word: unchecked |
| 6 | §2, the encoding written once in Identity's part | confirmed; it is the part's §3 |
| 7 | §2, the signer's line: `prev` on every act but an identity-chain act | confirmed for Identity's half; the marking now "(Identity; waits on Envelopes)" |
| 8 | §5, the last bullet: Identity's words given in the list's words | confirmed: "Identity's part gives its answers in this list's words"; the three other layers' bullet unchanged |
| 9 to 11 | §6, tasks 1, 2, 3 | confirmed, with draft 16's names; the markings gone |
| 12 | §7, "Written for people" (`mid`, `mact`, `mspec`, `mwork`) | confirmed; `mkey` exists too, which the header does not use |
| 12 | §7, homes as relays in a role | confirmed for Identity: a relay is operated by an identity and has none of its own; the marking now "(Identity; waits on Envelopes)" |

Not touched, though read at the part: §4's "An act of Identity never carries `for` (to check at Identity's part)" is confirmed by the formats (none lists `for`), and the part says so; its marker is the frame's next pass's to change. §4's "Acts of Identity … need none (to check)" is confirmed the same way. §9's "identifier of a relay" is half answered (a home is named by its operator's identity).

## Draft 16's answer words

Each with the frame's word that now says it (the companion's 5.6 has the rule each rests on and why it says the same). Given 11, stopped 0, to check 3.

| Draft 16 | Given as | To check |
| --- | --- | --- |
| valid | valid | |
| invalid, where the act's own bytes and the acts it names fix the failure | invalid | |
| invalid, where the chain's state as held decides (an act bound to a rotation that lost at the home rule, or to a homeless rotation an objection undid) | not valid, naming the rule and the act | yes (question 2): the frame's invalid is never given where an act not held could change the answer |
| a map outside its format ("invalid") | not an Identity act | (the frame's, F1's eight, 2) |
| void | not valid, naming the rotation or the objection | |
| not counting | not valid, naming the rotation that counts | |
| disputed ("valid and shown as disputed") | valid, every answer naming rule 34 ("valid by reliance") | yes (question 1): "relied on, set aside" not used, the frame giving it to Agreements and draft 26 saying it is not Identity's disputed |
| pending | unchecked, naming the home receipts lacking | yes (question 3) |
| unknown, cannot tell | unchecked, naming what is lacking; the reason "evidence that cannot be judged" | (question 3) |
| scoped | not written | gone with the grant |
| contested (a position, a rotation, routes) | fork, which the home rule resolves, or nothing resolves but the escape; a fork of the routes chain | |
| contesting (a receipt voided and acknowledged) | "shown against that chain position, and decides nothing" | |
| re-homed without audit | as shown, naming the attempt; unchecked for every purpose but reading and following | (question 6) |
| the seven reasons a chain stops | kept as reasons, three renamed: "the genesis unchecked", "none counts yet", "evidence that cannot be judged", "a fork" | |
| the cMIPs' words in tasks 1 and 3 (valid, invalid, pending, unknown) | kept as the cMIP's, apart from the core's, as the frame keeps the rail's | yes (question 7) |

## Citations to change

Rules keep draft 16's numbers, so no citation by number moves or renumbers. What changes is wording:

- **Draft 26** (3d887056): §2, "**Identity, draft 16.**" names the part of the MIR; §3.2's "the identifier the Sign layer gives them" names Identity; §3.6, "It is not Identity's 'disputed' (Identity, rule 34)": Identity no longer has "disputed"; its act kept by reliance is valid, naming rule 34; §5.2.5's "(Identity, rule 34)" stands.
- **Money 15** (6fda2ee4): "**Identity, draft 16.**" names the part; "Identity rules 6 and 7", "rule 31" (five times), "rule 4", "rules 7 and 31", "rule 33" stand; "inbox route (Identity; Envelopes)" stands.

## Flaws found

Each with the line it fails on. None stopped the session; each is written at the least and listed.

1. **Two receipts.** The frame defines **receipt** as Money's act (§5, rule 3); draft 16's home receipt (type 2) is a second definition of the same word, which "no word defined twice" forbids. Written as **home receipt**, type 2 named "Home receipt" (question 4). Fails on: "please, use my language, it was precise for a reason, to avoid falling in traps..." (two receipts is a trap).
2. **The frame's binding line** (§2) said every act is bound "by the act's `binding`"; a genesis and a rotation carry none. Corrected (the twelve, 3 and 4).
3. **One "invalid", two words.** Draft 16 gives "invalid" to failures fixed by bytes and to failures the chain's state decides (everyday check 2's "binding naming no act that counts"); the frame's invalid excludes the second. Split by the frame's own criterion (question 2). Fails on: the frame's §5 gloss of invalid.
4. **Identity naming other layers' acts.** Draft 16's "nothing binding may rely on it: no keeper record, payment, discharge of a debt, agreement, fork or closing" names acts of Money and Agreements, which (h) forbids. Written as "reading and following the identity MAY rest on it, and nothing else MAY: for every other purpose the answer is unchecked" (question 6).
5. **`IDENTITY`, the specification an act names** (draft 16: "this MIR's spec hash … holding this MIR's frozen text") has no definition with one document: an open parameter of the part's §6, the frame's §9.
6. **The routes counter is a "version"** (type 3, field 0), the one word of the forbidden list left in the part, twelve times; Money 15's pointer chain uses the same word (question 8).

## For the codemeister

1. The part changes no byte: no code, vector or key was touched; the hashes below are of a document.
2. Formats changed against draft 16: `genesis-payload` field 0 and `rotation-payload` field 2 are required (the collective's door closed); type 16 and `chain-signature-payload` are not written (to check); type 2 is named "Home receipt"; every other CDDL line is draft 16's. Where `core/` or a vector encodes a genesis without field 0, a rotation without field 2, a chain signature, a scoped key or a collective, list it, change nothing, until the part is read.
3. The answer words: where the code answers Identity's "void", "pending", "unknown", "disputed", "scoped" or "contested", the part's words are not valid, unchecked, unchecked, valid naming rule 34, gone, and fork; the stop reasons' three renamings are in "What stops a chain". Change nothing before the part is read.
4. `Spec::mir_file_hash` was run on `docs/mir/MIR.md` from a throwaway crate in the session's scratchpad depending on `core/` by path; it gives F2's tagged hash for F2's text at da52653e (`23411ff0…`), then the hash below for this one. The function hashes the whole file as one MIR (kind 4): whether Identity's part has a fingerprint of its own is the frame's §9.

## For the header

Identity's acts carry no header lines (the frame, §7, "Which acts"): confirmed, no line is added. On a list of acts an act of Identity is written `Identity, ` and its type's name as the part's type table gives it: Genesis, Rotation, Home receipt, Routes, Name, Name withdrawal, Link claim, Link confirmation, Link termination, Log summary, Cosignature, Objection, Absence statement, Escape endorsement, Witness. What a person is shown before signing a rotation, an escape or a witness act is client conformance in the part (rules 11, 25, 29, 32), not a line (DubWeb's 16).

## For the Dubsar Suite

1. **DubLaw I1** (a signer's identifier): the identity is the act id of its genesis; a change of key is judged by rules 33 to 35; Identity's "disputed" is now valid by reliance, naming rule 34, and draft 26's "relied on, set aside" stays its own. **I2** (a keeper's identifier as a relay): in Identity a relay has no identity of its own and a home is named by its operator's identity; a keeper's naming is Agreements' and Envelopes'. **I3** (a service's identity): an operator is an ordinary identity, rotating like anyone's.
2. **DubPay I1**: the rotation format, the kept tips and the kept ancestry are the part's §3 and rotation check 7; what a rotation leaves not valid, and what an acknowledgement keeps valid by reliance, is rule 34; the declarations slot is rule 31.
3. **DubWeb 14**: the types' names above; the slot's form `[ spec, kind, value ]`; how `paid` names a vault entry is Money's. **15**: the order between a change of key and an act is the act's binding against which rotation counts; there is no "pending": the answer is unchecked, naming the home receipts lacking. **16**: the screens are client conformance (rules 11, 25, 29, 32). **17**: a fresh identity costs a genesis with at least one home; nothing in the part forbids one per purchase; what links two identities is a link, which both sides sign and either ends, and which gives no authority; "the same name as" is the naming cMIP's (task 2).
4. The first hop from a bare identity to its home is not the core's ("I’m not trying to build a town square."): shared with a pointer to the home, in a form that is a cMIP's (the answers, outbox 1); "self hosted aggregating relays for the user’s needs" are his to encourage.
5. Grants, bridges that act for someone, and sign-in flows are built on tasks 1 to 3 and on agreements, not in Identity ("Grants can be built with safer mechanics elsewhere").

## What needs a choice

For the MOR lead, one batch, each with the scribe's lean and the principle line it rests on.

1. **"Disputed" as valid, naming rule 34.** Draft 16's "valid and shown as disputed" is written as valid, every answer naming rule 34 ("valid by reliance"), passed over when a latest value is chosen (§4.3). Does the frame's "valid", with the rule named, say it? Lean: yes; "relied on, set aside" is draft 26's own, which says it "is not Identity's 'disputed'", and the frame gives it to Agreements. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
2. **One "invalid", two words.** Draft 16's invalid for an act bound to a rotation that lost at the home rule is written not valid, since a home receipt not yet held could unseat the rotation that counts. Right? Lean: yes, by the frame's own gloss. Principle: "Are you creating rules for exceptions that are covered by logic?"
3. **Pending and unknown, one word.** Both are unchecked, each with its reason (the home receipts lacking; what cannot be judged); the stop reasons keep them apart as reasons. Lean: yes. Principle: F2's seven, 2: "A part that finds no word in the closed list asks; it does not add one."
4. **Home receipt.** Identity's receipt is written "home receipt", type 2 "Home receipt", because the frame's **receipt** is Money's. Lean: the qualified name. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
5. **The chain signature, out.** Nothing was found to rest on it but the collective's means of confirming a succession. Lean: out, its format kept in the companion. Principle: "Are you creating rules for exceptions that are covered by logic?" (A person's successor confirms by a link confirmation or a witness act.) Set apart below for him, since it narrows what an Identity rule allows a person.
6. **"Nothing else MAY rest on it."** The re-homed-without-audit answer, as shown for reading and following and unchecked for every other purpose: Identity's qualification of its own answer, or a power over other layers' acts? Lean: its own answer's, and stays. Principle: "Protect the unknown parties."
7. **The cMIPs' words in tasks 1 and 3** (valid, invalid, pending, unknown) kept apart from the core's, as the frame keeps the rail's four. Lean: kept apart. Principle: "MOR used to specify all this, not anymore. It gives the language for others to chose the specs they operate under."
8. **"Version" for the routes counter** (type 3, field 0), as Money 15's pointer chain has it. Lean: keep the word; it is a counter of new acts, not Agreements' versions. Principle: "Nothing is ever updated, it’s new acts."
9. **A route's stated cost** (the answers, outbox 3: "A cost to state, in Identity's or Envelopes' part"). Not written, since draft 16 does not state it and the prompt writes it only where draft 16 does. Which part? Lean: Envelopes', where relays' propagation and the per-scope route's reading are. Principle: "Should every relay… is rarely a yes."
10. **The tags.** The part lists Identity's two tags (`MOR/act`, `MOR/safety`) and says each other part names its own, where draft 16 listed every layer's. Lean: stays. Principle: "Yes, the core documents should only state the bare minimum."
11. **"Reading and following the identity"** (the stranger's fourth sentence) is draft 16's phrase, undefined. Lean: leave it, adding no definition. Principle: "Are you creating rules for exceptions that are covered by logic?"
12. **The frame's markers** "(to check at Identity's part)" on `for` (§4) and §9's "identifier of a relay": confirmed and half answered by the part, untouched in the frame. Lean: changed at the frame's next pass. Principle: "please, use my language" (the frame's text is touched only at its twelve).
13. **"Recovery"** (the ledger's word, "Delegation's two homes": "Identity, over the identity itself (succession, recovery)"; the stranger's third answer): draft 16 has no rule named recovery; what it has is the homeless rotation and the escape, and "Key storage, backup and recovery are Modules". Lean: nothing to write. Principle: "Are you creating rules for exceptions that are covered by logic?"

**Only Nobody, allegedly, can answer**, set apart, no lean: with the chain signature out, a successor confirms a succession by two means and not three. That narrows what an Identity rule allowed a person, by the bare minimum; "don’t mess with identity" may read against it. Does the chain signature stay out?

## The check

Script: `check.py` in the session's scratchpad, run on `docs/mir/` at c4d07b42, 336 tests, all pass:

- every rule of draft 16, 1 to 56, written by number in the part, rule 8 named where it falls; every one in the companion's table;
- in the part, as whole words, case ignored: "collective", "grant key", "scoped key", "keeper's record", "keeper", "stake", "clock", "time", "MICS", "grant", "scoped" 0; "version" 12, all the routes counter (question 8); "disputed" 1 (the quoted old word in §2), "pending" 1 and "unknown" 2 (the cMIPs' words in tasks 1 and 3), "void", "contested" 0;
- every bold answer word of the part in the frame's §5 list (valid, invalid, not valid, unchecked, fork, not an Identity act, as shown, and "valid by reliance", question 1);
- no word defined in bold in both the frame and the part;
- every quotation of him in the part and the companion's section 5 found word for word in the ledger or the principles, typos and apostrophes kept; every other quotation (draft 16's, the lead's notes', draft 26's, the audit's, the research's) found word for word in its source;
- nothing forbidden in `MIR.md`, the companion or this report: no onion, IP address, URL, port, at-sign, bech32 string; no hash literal in the frame, the part or the companion; no line ends in a space; no tab; the example address of draft 16 not written; "signing words stay words" not written;
- only `docs/mir/` touched since da52653e; the frame changed only on the ten lines of the twelve, its line count 162 before and after; no "waits on Identity" left;
- no stale reference in the part: no "Envelopes rule n", "Development rule n", "Agreements rule", "this MIR", "section n" of draft 16, "Part one" to "four".

**The standing check**: each bold term and answer word of the part read against "please, use my language, it was precise for a reason, to avoid falling in traps..." and "core speaks core". Every bold term is draft 16's in its words save two: **home receipt** (question 4) and **valid by reliance** (question 1). Human words used as core terms, all draft 16's: home, owner, operator, auditor, witness, succession, escape, abandoned, gone, dishonest, conflict, disowned, homeless, closure, objection, absence; "reliance" (the ledger, 26 November); "home" and "witness" are in his words in the ledger. "Thief", "accomplice", "censor" and "journalist" are not written in the part.

**The stranger**, a fresh Opus 5.5 given the frame and the part alone, which had seen neither draft 16, nor the ledger, nor the prompt:

1. An identity and its two keys, five sentences: "the hash of its genesis act, which never changes"; keys "are replaced by rotation"; the signing key "signs an identity's everyday acts" and "never adds to the identity chain"; the chain key is post-quantum, "committed in advance by its hash … revealed and used once, to sign a rotation"; a rotation installs a new signing key, commits the next chain key and "names the acts it keeps". As the part means it.
2. A rotation that leaves an act out: not valid (rule 34), "not the same as invalid"; relied on, "valid by reliance", every answer naming the rule, passed over for the latest value; the three conditions on the acknowledgement; unchecked where the only acknowledgement is bound to a rotation not counting yet. As the part means it.
3. A successor and a recovery: a succession is "a declaration, carried in a rotation", valid only in a rotation that counts, confirmed by a link confirmation or a witness act, followed only confirmed; it does not end the identity; "nobody acts in the identity's name". It noted that the document does not define "recovery" beyond "Key storage, backup and recovery are Modules" (question 13), and does not say how a successor's own acts are judged against the old identity's (the three open edges, not written: (h)).
4. Two competing rotations: fork; the home rule resolves it, the loser not valid naming the winner; if none meets the rule, no rotation counts and the chain stops with "a fork"; at a self-hosted identity, a fork nothing resolves; the owner leaves by the escape listing both as abandoned. As the part means it.
5. Understood least: the "disputed" sentence of §2 (question 1; its wording now says the act "is passed over when the latest … is chosen"); "two routes acts" read as a typo (fixed: "two acts of the Routes type (type 3)"); home receipt check 5's nesting (fixed: written as rule 34's judgement with two exceptions, in four sentences); "reading and following" (question 11); his trailing "and…" in the frame's §1 (his words as he wrote them, "It was room for what I might have forgotten"; the frame's, untouched).

## The counts

| | Draft 16 | The part | `MIR.md` whole |
| --- | --- | --- | --- |
| Lines (`wc -l`) | 1,114 | 659 | 822 |
| Lines (non-empty) | | 398 | |
| Words (`wc -w`) | 21,933 | 13,768 | 19,231 (the frame 5,461, five words more than F2's 5,456) |
| Rules | 56 | 55 written (1 to 56, 8 named where it falls) | |
| Act types | 16 (0 to 16, 11 retired) | 15 (0 to 15, 11 and 16 not defined) | |
| Bold terms (occurrences, this pass's script) | | 201 | 117 in the frame |
| Tasks numbered | 3 | 3 (1 to 3, in the frame's table) | 17 |
| Markings "to check" (lines) | | 7 | |
| Markings "waits on Envelopes" | | 19 | |
| Answer words of draft 16 given / stopped / to check | | 11 / 0 / 3 | |

## The hashes

Of `docs/mir/MIR.md` at this pass's last edit of it (c4d07b42; no later commit changes it), computed last:

- tagged, by `Spec::mir_file_hash`: `7b88cb7ee992805287d3586645bf877bd8db33fb64d038573894e6c0fd5dd026`
- plain, by `sha256sum`: `f526de7f5cea0a3863c3c18b05c7419a5b60f656a36d058c213924155a3c9c1b`
