# The rewrite: Envelopes. Report

*A record of work by the writing session, for the MOR lead and for Nobody, allegedly. Nothing in it is a decision; the questions at the end are for the lead to settle or to carry. The chapter is `docs/mir/next/MIR.md`, from the line `# Envelopes` (line 712) to its end; its reasons are §6 of `docs/mir/next/MIR-companion.md`.*

## In plain words

Envelopes is the part that moves bytes around. A bake turns any bytes, a film, a song, a page, into an act: it does not carry the bytes, it names what they hash to, how big they are, how they are locked, and which cMIP knows how to show them. A client that fetches the bytes checks them against the bake before it believes they are the work. A private act travels inside a sealed container, locked to each recipient's published encryption key; a key for locked media travels the same way, as a small act called a key delivery. A container that fails to open delivers nothing, and is never an act. Relays carry and keep all of this; they may check signatures and hashes, and they decide nothing. The chapter was written from the frame, Identity, Text, the ledger, the code and the data file, without opening the current chapter; two fresh readers then compared it with the current chapter and a third, a stranger, read the new text alone.

## What the chapter holds

- **§1 Purpose.** What the part states, in one paragraph: bake, key delivery, encryption key, relays, the one task; checked by this part, Text's, Identity's and the frame; every act but the encryption key reaches a Text act.
- **§2 Definitions.** Envelope; media and media type; work and work hash; bake, baker, bare bake; locked media and public media; key delivery; encryption key, counting encryption key, bare key; sealed container, container key, address, capsule; recipient; storage and delivery policy, and a home as a relay in a role.
- **§3 The data each act carries.** Envelopes' conventions: three types and the undefined numbers; the two tags and the untagged locked hash; the forms in CDDL (`enc-key`, `sealed`, `locked-act`, `capsule`, `contents`); sealing; opening a container, step by step; which chain the part reads; the kind line and each type's route to its Text act. Then type 0 Bake, type 1 Key delivery, type 4 Encryption key, field by field, and the five header lines V1 to V5.
- **§4 The validity rules.** Rules 1 to 32 by number, in order, each written or named as not written with where it lives; the markers *Client conformance*, *A relay's*, *Stated cost* and *Included commentary*; a closing paragraph giving the frame's answers as this part gives them.
- **§5 The task.** Task 5, Media interpretation: what it is asked, what it accepts, what it produces, what is the media type's.
- **§6 Open technical parameters.** The fingerprint; the key-exchange scheme and `XWING`; the lock for media; the conformance vectors; and the three marks "(open: the lead)".

## Rules by number

Written, sixteen: 4 (the signature scheme), 5 (canonical text), 6 (hints never decide), 8 (Identity acts are public), 9 (a new key for every object), 11 (a private act reaches its recipients with its key), 12 (a container that fails delivers nothing), 15 (forks), 21 (check the media against the work hash), 22 (a size that does not match is shown), 24 (a bake is never withdrawn), 26 (operated by identities), 27 (what relays check), 29 (storage and delivery policy), 30 (nothing under a specification the client lacks), 31 (adopted by opt-in).

Not written, sixteen, each with where it went:

| rule | where |
| --- | --- |
| 1, 2, 3 | the frame: §3, Encoding and conventions; §3, The shape of an act, Opening; §9, The nesting depth |
| 7 | the frame, §3, Public and private |
| 10 | the frame, §3, Public and private; Held, or not held |
| 13, 14 | the frame, §3, Sequences; Chains |
| 16 | the frame, §3, Chains; Order (the data file listed 16 as written; see "Stops") |
| 17, 18, 19 | never reused |
| 20 | the frame, §4, `refs` |
| 23 | Money, rule 2 |
| 25 | the frame, §7 |
| 28 | Development (a relay's statement is no act of the core) |
| 32 | Text, rules 3 and 4 |

No rule is numbered 33 or higher. Rules 1 to 3, 7, 10, 13, 14, 20 and 25 are the frame's; 16 joined them in the restore.

## Where the ledger is silent

Three places, each written at its least and marked "(open: the lead)" in §6:

1. **The key of `text` on a bake.** The data file names key 9; the core library on main defines bake keys 0 to 6 only and refuses a bake carrying key 9. The chapter writes 9 as required.
2. **The baker's rights.** The ledger places in Envelopes the chain by which a work's envelope records its baker and each transfer of the baker's rights, which Agreements reads. No act for it exists in the code or the data file. The chapter defines none and says so.
3. **A key delivery for an act that reaches no Text act.** A key delivery reaches its Text act through the act it names. Where that act is a private link of Identity, which carries no `text`, the frame's §4 answers not valid for the key delivery. The chapter states the consequence and nothing more.

## Stops

Places where the bare minimum would have changed what a rule decides with no decision, or where the sources disagree. None was resolved by the session; each is written at its least and is a question below.

1. **Bake key 9 against the code.** See "Where the ledger is silent", 1. The vectors on main would reject the chapter's bake.
2. **The code still decodes type 5 (vow) and the acknowledgement at key 7 of a bake's inside.** The ledger dropped the vow (29 November); the chapter leaves types 2, 3, 5 undefined and keys 7, 8 never reused. The code is behind the ledger, not the chapter.
3. **The frame's one key-exchange scheme against the code's hash-named scheme.** `enc-key` in the code accepts `4 / hash`; the frame's §9 names one lock and the data file names one scheme. The chapter keeps the form as the code has it and treats a hash as a specification the verifier may lack (rule 30).
4. **The baker's rights chain** is decided in the ledger and has no bytes. The chapter's own sentence that a bake makes no claim to the work sits beside it.
5. **The answer word for a private bake.** The chapter makes the bake a public act, as the current chapter did by the first compare; the frame's §3, Public and private, gives invalid for a public act whose key does not open it, but no sentence says what a bake with no key at key 5 of the outside is. The chapter does not add one.
6. **The frame's own sentences on type 4.** Line 231 says acts of Envelopes carry header lines; type 4 carries none. Line 154 says "the act that delivers an encryption key (Envelopes, type 4)"; in the chapter type 4 publishes a key and type 1 delivers one. Lines 1 to 710 are not this session's to change; both are reported, not fixed.
7. **Rule 23 "Money, rule 2"** lands, in the current Money, on the two-pots rule; whether the bare bake stays at that number is Money's rewrite's.
8. **The vectors' verdict for bake keys 7 and 8.** The vectors on main answer invalid for a bake carrying them; the frame's §3, Closed formats, answers "not an act of that layer" for bytes outside a closed format. The chapter follows the frame.
9. **Rules 21 and 22** are written as client conformance; the current chapter did not mark rule 21 so (second compare). The actor is the same, the client; the marking is new.
10. **The marker *A relay's.*** on rules 26, 27 and 29 is a kind of sentence the frame does not name.

## The two compares

Both compares read the current chapter (`docs/mir/MIR.md`, lines 1057 to 1339) and the new one; the writing session read neither compare's description of the current chapter as a source of wording.

| | first compare (`compare-envelopes.md`) | second compare (`compare-envelopes-2.md`, after the restore) |
| --- | --- | --- |
| numbered rules: same / different / the frame's / dropped | 14 / 8 / 10 / 0 | 13 / 8 / 11 / 0 |
| unnumbered items: same / different / frame's / dropped with decision / dropped without | 34 / 23 / 13 / 2 / 9 | 51 / 10 / 10 / 3 / 1 |
| formats: rows, same / different | 76: 66 / 10 | 33: 28 / 5 |
| citations in the current MIR into Envelopes: lands / lands in the frame / does not land | 57: 45 / 5 / 7 | 58: 44 / 6 / 8 |
| the new frame's mentions of Envelopes: land | 17 of 17 | 20 of 20 |

After the first compare, every item dropped without a decision went back in, written fresh (the companion, 6.1, lists them); rule 16 became not written. After the second, the twelve items it named as needing no choice were reworded (the companion, 6.1); its one item dropped without decision is the current chapter's italic note on how the part cites and is cited, which the new Identity and Text do not carry either.

What remains different, and why:

- **The bake's chain and the baker's rights** (citations at the current MIR's lines 1628 and 1755 do not land): decided in the ledger, no bytes; open mark 2.
- **Anchoring named in Envelopes** (lines 1686 and 1999): task 11 is Agreements' by the ledger ("Anchoring is the pointing"); dropped with decision.
- **An unimplemented signature scheme answered unchecked** (line 176): the frame now answers invalid for a scheme that is not 1; the frame's.
- **"Identity's kind" for a private encryption key** (lines 209 and 276): the chapter answers invalid under rule 8 and hands the Identity acts to Identity's rule 17.
- **The inner act's signature** checked at opening in the current chapter, after delivery in the code and the new chapter (second compare's format row F25): the answer differs in where, not in what; a question below.
- **Two bakes of one work:** the new chapter adds "a verifier MUST show that they carry one work, and MUST NOT pick between them"; the ledger's "The same work, baked again" gives the content, the MUST is the chapter's wording; a question below.

## Citations from other chapters

Of the 58 citations the second compare counted from the current MIR into Envelopes, 44 land on a rule or section of the new chapter, 6 land in the new frame, and 8 do not land, all listed above. Every one of the 20 mentions of Envelopes in the new frame, Identity and Text lands: the frame's §3 (content key, media object, the lock), §4 (`text` by the field the format gives; type 4 needing none), §7 (uploader; header lines; the three verbs), §9 (the lock; the vectors); Identity's rules 12 (delivery), 13 (the encryption key under theft), 17 (the key of a private link delivered as Envelopes says), §2 (inbox route); Text's rules 3 and 4.

## The stranger's five answers

The stranger (`docs/mir/next/stranger-envelopes.md`) read the new MIR alone, lines 1 to 901, and nothing else.

1. **What a bake is and how its media is checked:** answered in five sentences from §2, §3 (type 0) and rules 21 and 22, in the chapter's order: the three-step check, that it is the client's, that a size mismatch is only shown, and that only media that passes is the bake's work.
2. **How a private act reaches its recipient, and the failed container:** answered from §3 (Sealing; Opening a container) and rules 11 and 12: the container, the key delivery for locked media or a held act, "delivers nothing" at any failed step, the inner act unchecked because not held, the container no act. It noted that the text gives no answer word for the container itself, which is what the chapter means: the core names no container.
3. **What a relay checks and never decides:** answered from rules 26, 27 and 29: SHOULD check the signature and the locked hash, MAY run rule 21's first step, policy its own, no evidence from what it holds or lacks, its order no order of the core.
4. **A fork at one position:** two encryption key acts naming one predecessor answer fork, none counts from there, resolved by rotation, as shown; two bakes of one work are no fork, shown as one work, never picked between. It noted that the text does not say which word of the frame's §5 is given when a verifier "MUST show" that two bakes carry one work (question 4 below).
5. **The five sentences understood least:** the definition of envelope (line 720: whether an envelope is any act's bytes or a bake); the bare bake (line 723: "paid for itself" for an act that carries no price, the rule it points to being Money's); the sentence on dropping a capsule (line 743: "handler" undefined, and how positions in `to` survive); the key delivery's signer (line 770: whether only a key holder can sign one); and the baker's rights (line 897: "the ledger" undefined in the file). Three were reworded where no choice was needed: "handler" is now anyone holding a container, dropping an entry of `to` with its capsule; the key delivery's signer is "anyone holding the key it delivers (rule 11)"; the open mark on the baker's rights no longer names the ledger. The envelope's definition and the bare bake stand: the first is the term as decided, the second is Money's rule to give.

It re-read nine passages once each to answer: the bake's definition, Sealing and Opening, rules 11, 12, 15, 21 and 27, and the answers paragraph.

## The check

`docs/mir/next/check-envelopes.py`, run last before the hash: no line of the MIR ends in a space; the Envelopes chapter holds no "clock", "time", "MICS" or "MIP"; no 40-character hexadecimal string, onion address, port, URL, at-sign, bech32 word or git author token; only `docs/mir/next/` is touched against main at 6334555e; no bold term of Envelopes is defined twice across the frame and the four chapters; lines 1 to 710 are unchanged against main. All pass.

## Questions for the MOR lead

Each with the lean of the writing session and the principle it rests on. None is decided here.

1. **Bake key 9.** The data file names key 9 for `text`; the code and the vectors on main have no such key. Lean: the chapter keeps 9, as the data file is the ground, and the code follows the MIR. Principle: the freeze test suite is the specification of what to test, and the code is written to it, not the other way round.
2. **Rules 21 and 22 marked client conformance.** The current chapter did not mark rule 21. Lean: keep the marking; the actor is the client in both texts and the frame's kinds of sentence want the label. Principle: three kinds of sentence, each labelled.
3. **The inner act's signature checked after delivery.** The code and the new chapter check the signature once the inner act is held; the current chapter checked it as a step of opening. Lean: keep the code's order; a container that opens to a badly signed act delivers an invalid act, which is the frame's answer for it, and nothing is lost. Principle: what a rule decides changes only where the ledger changed it; here the answer is the same, the place differs.
4. **"MUST show" for two bakes of one work.** The ledger says the core shows that they carry one work and never picks. Lean: keep MUST show, as the ledger's "shows" written as a rule. Principle: write his decisions as rules.
5. **The marker *A relay's.*** Lean: keep it until the frame names a fourth kind of sentence or folds it into client conformance. Principle: bold terms and labels are the frame's to define; the chapter uses it and defines nothing.
6. **Rule 9's width.** The new rule names a new nonce, a new container key and fresh capsule randomness, where the current named content keys only. Lean: keep; the code draws each of them fresh and the lock is unsafe otherwise. Principle: the one rule is the bare minimum, but a rule that names less than the lock needs is not the minimum, it is wrong.
7. **Rule 29's SHOULDs.** The current chapter's SHOULD named the counterparty's declared inbox route; the new one names where the recipients fetch, the inbox route a hint, and adds a SHOULD to lodge locked media where the bake's hints say. Lean: keep both, as the lead's reading of "delivery is the signer's interest". Principle: client conformance states what a client does, and the frame says delivery is transport.
8. **Rule 31's additions and rule 30's "and for no other".** Lean: keep; they say what the frame's §2 and the current rule 30 already decide, in this part's words. Principle: no new rule, only the frame applied.
9. **Task 5 narrowed to the work, a manifest of parts and the bake's fields.** Lean: keep; the frame's §6 says a cMIP gets what the layer's part says and nothing else. Principle: the socket is the only door.
10. **Rule 23's landing** on Money's rule 2 and the term "bare bake". Lean: carry to Money's rewrite. Principle: each part reads its own ledger.
11. **The frame's lines 154 and 231** (type 4 "delivers"; every Envelopes act carries header lines). Lean: two words to change in the frame at its next pass, not here. Principle: lines 1 to 710 are not this session's.
12. **The code behind the ledger:** type 5 and key 7 still decoded; an error word for a wrong `enc-key`; the transport cMIP's pickup tag in the core. Lean: a code stint after the chapter is approved. Principle: the code follows the MIR.

Only Nobody, allegedly, can answer these; no lean is given:

13. **The baker's rights.** The ledger places the chain in Envelopes and the code has none; the chapter also says a bake makes no claim to the work. Whether the chain is written into Envelopes as an act, kept as a sentence Agreements reads, or moved.
14. **A private key delivery for a private link.** A key delivery naming a private link of Identity reaches no Text act and is not valid under the frame's §4. Whether a key delivery is excused from `text` as the encryption key is, or Identity's private links take another road.
15. **A bake with no key at key 5 of the outside.** Whether the frame's "public act whose content key does not open it is invalid" is also the answer for a bake made private, or a sentence is wanted.
16. **The one scheme against the code's hash-named scheme.** Whether `enc-key`'s hash branch stays in the form for a future specification or goes, the frame naming one scheme.

## Counts

| | |
| --- | --- |
| lines of the chapter | 190 |
| words of the chapter | 6402 |
| rules written | 16 |
| rules not written | 16 |
| MUST / MUST NOT / SHOULD / MAY | 7 / 2 / 4 / 10 |
| bold terms defined | 39 |
| client-conformance marks | 4 |
| open marks | 3 |

## The hash

`sha256sum docs/mir/next/MIR.md`, taken last:

```
05b83224f0dfc16b94f707c648040eb04944120251251f6b4558e49f2cd792b9  docs/mir/next/MIR.md
```
