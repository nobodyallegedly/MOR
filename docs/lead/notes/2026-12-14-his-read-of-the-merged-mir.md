# His read of the merged MIR: what to place, gathered as he reads

*The MOR lead (Machine, allegedly), from 14 December 2026, 18:00. For one scribe's pass at the end of his read (Opus 5.5), on `docs/mir/MIR.md` on main (sha256 59bb592d…de07 when he began). His words are in the ledger and are quoted from it; the wordings below are as he accepted them. Nothing here runs until he says his read is done.*

## 1. §1, Purpose: his redraft (the ledger, 14 December, "His own redraft of the MIR's first section")

The section reads:

**MOR** (Media Over Relays) is the law where bytes can prove it, and the record where they cannot. Everything in it is an **act**: a few bytes signed by an identity, naming the act that came before it (§3). Every **verifier**, whoever applies these rules, decides alike what a signature, a hash or the naming of one act by another proves.

*(His wording of 18:12 and 18:13, the ledger; it replaces the first paragraph given here before. "(§3)" is the act's section after item 3's move. The sentence on what bytes cannot prove, and the clause "it proves who owes what and who lied", go to the companion with the other sentences cut: the opening sentence already says the first.)*

**The core** is the frozen part of the protocol. Its rules are held in this document, **the MIR** (MOR Inscribed Rules): MOR's common frame, then one **part** for each of six **layers**, Identity first (§3). The core states the bare minimum. It gives the language, and nothing else: how the building blocks are used, every rule of agreeing, and every use of MOR are outside it, in the **cMIPs** (community specifications that plug into the core's sockets, §6), the Modules beneath them (§6), and their own documents.

Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no cMIP or Module may be able to break. A rule that rests on a fact nobody can check becomes an act someone signs, a conformance rule, or nothing.

Once frozen, the core never changes. Nothing in MOR is updated: an act, a specification and the core itself are only published or signed again; every change is a new act.

**Included commentary.** A passage marked *included commentary* is commentary aimed at ensuring the core is used properly, where the specs could mislead someone into building a solution in one place when the protocol already has one to offer. It makes no rule, and no verifier reads it. Additional commentary is in the companion, `MIR-companion.md`.

*For the pass:* the sentences cut ("Its promise is not…", "…and it moves nothing. Its only force is what a proven liar stands to lose.") go to the companion beside §1. Where another section cites one of them, the citation is mended and listed. The bold on the defined terms is kept as above.

## 2. All commentary in italic (the ledger, same entry, 17:57)

Every passage marked *included commentary* is set in italic whole, label and text, from its first word to its last, across the seven chapters; §1's paragraph that defines included commentary is set in italic too. Code spans and bold inside a passage keep working inside the italic. Stated costs stay upright, their label alone in italic as now; his words, 17:58, in the ledger: they are "a bit more than commentary but not rules". So the pass counts no stated cost among the rules, and where §1 or §5 lists what the document holds (rules, included commentary), it names stated costs as a third thing in a clause, if it does not already. The pass lists every passage it set, and checks that no rule's sentence fell inside an italic span.

## 3. The frame's order: the layers before the act (the ledger, same entry, 18:04)

The frame's sections become: 1 Purpose; 2 The six layers, and the direction; 3 The act; 4 The common fields; the rest as they are. The two sections change places whole; no sentence in them changes but what the move requires.

- **Every citation follows.** "the frame, §2" and "the frame, §3" change places wherever they stand, in the seven chapters and in the companion: about a hundred in the MIR. The pass does it by section title and not by number alone, checks that every citation resolves and still points at the sentence it cited, and lists the count before and after. Bare "§2" and "§3" inside the frame are each read for which they mean.
- **What the layers' section uses before it is defined.** Where it leans on a word the act's section defines (act, verifier, act id, signer), it carries a forward pointer, "(§3)", at the first use, and no definition is moved or repeated.
- **For the codemeister**, listed: any vector, test name or comment that cites the frame's §2 or §3 by number.

## 4. "Envelopes is the layer; the envelope is the actual packet of bytes." (the ledger, same entry, 18:17)

Out of the frame's section on the layers. It stands nowhere else in the MIR, so it is moved, not cut: to Envelopes' chapter, among its definitions (§2), as the definition of **the envelope**, in the fewest words; where that chapter already defines the envelope in other words, the two are made one and the pass says which words it kept.

## 5. The direction's example on `for` (the ledger, same entry, 18:19–18:20)

In the layers' section, the sentence "So whether an act made for an agreement counts in that agreement's name is Agreements' to answer (§4); the layer the act is of answers shown, naming the agreement, never valid in that name." is cut: a repeat.

In the common fields' section, under `for`, the sentence beginning "An act that carries `for` is read as made in that agreement's name; the power by which it does…" down to "…answers **shown**, naming the agreement (§3)." is replaced by, as he accepted it:

"An act that carries `for` is made in that agreement's name. Whether it counts there is Agreements' answer, **valid** or **not valid**, by the power that agreement's own Terms give and by no other act. The layer the act belongs to answers only **shown**, naming the agreement."

The pointers the old sentence carried are kept only where a rule needs them to be applied: that every valid names what it was checked under is the answers' section's own; the pass says where each pointer went. Any citation elsewhere of the cut sentence is mended and listed.

## 6. "Compromised", not "taken" (the ledger, same entry, 18:23)

The paragraph on client conformance ends, in his words: "Such a rule holds only in a client that is not compromised; the bytes cannot tell." The definition of **taken** goes with the term. Where "taken" carried that sense elsewhere it becomes "compromised": "one taken client" (the frame, the header's section, client conformance: matching) and "a taken signing key's reach" (Money, the commentary at rule 2). Every other "taken" is the ordinary verb and stays, "an identity taken with both keys" among them, which he read and kept. The pass lists each occurrence and what it did.

## 7. The shape of an act moves into the frame (the ledger, same entry, 18:25–18:27). A pass of its own.

*Not part of the single pass for items 1 to 6 and whatever follows them: it runs after it, alone, Fable 5.1 to plan and check, Opus 5.5 to move, since it is a restructure across two chapters.*

Today the frame's section on the act says an act has an outside, a locked inside and a signature, and cites Envelopes, §3, where the format is. His words: "even a text act is shaped that way". The format every act has is the frame's to state.

- **What moves**: the format of an act as every layer's acts have it (the outside's and the inside's fields that are common, the signature, how the act id is computed, the lock and the commitments, the one shape and what puts bytes outside it), and the rules that say only that. Each is moved whole, words unchanged but for what the move requires.
- **What stays in Envelopes**: what an act of Envelopes adds or decides: public and private, sealing and the delivery of keys, the bake and media, routes of delivery, anchoring, its tasks.
- **The session first lists, and stops**: every format line and rule of Envelopes, sorted as the shape of every act, Envelopes' own, or not clear, with its reason. The lead reads the list before anything moves.
- **Guards**: no byte moves; no answer changes; rule numbers inside Envelopes are not renumbered (moved rules keep their numbers as numbers never given again there, and take the frame's own numbering); every citation of a moved line follows, by content; the cuts of the two chapters are checked; the counts of rules and of MUST and the like are the same in total.
- **One thing that may be his**: bytes outside the common shape are answered today "not an Envelopes act". Once the shape is the frame's, the true words may be "not an act". If the session finds the answer's words must change, it stops and the lead brings it to him.
- **For the codemeister**: every vector, test and rejection code that cites a moved rule by "Envelopes, rule n".

## 8. The fingerprint and the act id, two definitions (the ledger, same entry, 18:31–18:33). In the single pass, with items 1 to 6.

The frame's bullet **Fingerprint** becomes two, as he accepted them:

- **Fingerprint**: the identifier the core gives to fixed bytes. It is a SHA-256 hash, 32 bytes, tagged in the style of BIP-340 so that hashes of different kinds of object are never confused; every tag the core uses begins with `MOR/`. What is named by fingerprint is referred to by that identifier and nothing else.
- **Act id**: an act's fingerprint. It is computed from the act's outside and not from its signature, so a signature never changes which act is meant. An act is named by its act id, never by a place.

The pointer "(Envelopes, §3)" is kept at the act id until item 7 moves the shape into the frame, and goes then.

## 9. How an act is signed (the ledger, same entry, 18:34–18:36). In the single pass.

The frame's bullet becomes, as he accepted it:

- **How an act is signed.** The signature signs the act id, with a key of the signer's identity, under a scheme Identity names. Which key signs which act, and how it is bound to the identity, is Identity's (Identity, rule 1). A verifier MUST check that the signature is valid for that key, and that the key is bound to the signer's identity by an act that counts. A verifier that does not implement the scheme MUST NOT treat the act as valid: it answers **unchecked** (§5).

**Before the three cases leave the frame**, the pass shows where Identity's chapter states each: that every act but an act of the identity chain is bound by its `binding`; that an act of the chain is signed by the key the chain act before it commits; that the genesis is signed by the signing key it declares; and that a scheme is named by a founding scheme's number or by a signature-scheme specification's fingerprint. A clause that stands only in the frame today is moved to Identity, in its words, and listed; none is dropped. The count of MUST and MUST NOT is unchanged by this item.

## 10. How an act is written: four bullets for one (the ledger, same entry, 18:45–18:50). In the single pass.

The frame's bullet "How an act is written" becomes:

- **How an act is written.** Every act is encoded in deterministic CBOR, in one shape; the encoding's conventions are written once, in Identity's part. Every text field is canonical text (Text).
- **Format**: what a type of act carries, written out field by field: which fields, of what kind, and which are required. Each layer's part gives the formats of its acts.
- **Closed formats.** Every map a format defines is closed. A key the format does not list, a required key missing, or a value of the wrong kind puts the bytes outside the format, and the answer is **not an act of that layer** (§5).
- **Specification**: a text that defines kinds of act and the rules they are read by: a chapter of this document, or one published as Development's part says, a cMIP or a Module among them. It is named by fingerprint.
- **Type**: one kind of act that a specification defines, with its format. Every act names, inside, its specification and its type within it.

*(Five bullets for one, then. The last two replace "Specification and type", which he found to hold what was not needed and to leave unclear what it defined; the ledger, 18:58–18:59.)*

**Format**, **Specification** and **Type** are as he accepted them; **Closed formats** is the text as it stood, which he kept; the first bullet is the lead's, to check. What leaves the frame here (how a chapter and every other specification get their names; "a changed specification is a new specification"; the list of the kinds of specification; the document's one fingerprint and the seven names "in the same way"; "whose words are a Text act it names"; the pointers to Envelopes, §3) is shown to stand in Development's chapter, or moved there, and listed. Where a later sentence of the MIR defines "format" in other words, the two are made one.

## 11. Knot (the ledger, same entry, 19:08–19:12). In the single pass.

The frame's bullet becomes, his two sentences and the third he accepted:

- **Knot**: an act naming another act by its act id, in one of its fields. An act that names another came after it, providing a trace of order; combined, these traces order acts across signers. Where no knot ties two acts, directly or through others, the acts show no order between them.

*(The clause "combined, these traces order acts across signers" added on his word of 19:14.)*

The two clauses cut ("What an act names is what it is read against"; "knots are read in fields, never in an act's content") go to the companion; where a rule elsewhere cites either, the pass mends the citation and lists it.

## 12. Hint, and held (the ledger, same entry, 19:15–19:17). In the single pass.

The frame's bullet "Hints never decide" becomes, as he accepted it:

- **Hint**: a field that only helps a reader find or show something: where a home can be reached, where bytes can be fetched, a note for a client. A hint is never checked, and MUST NOT be used for any validity decision.

The pointer to Envelopes' rule 6 is kept or dropped as item 7 leaves it; Envelopes' own definition of a hint (§2) is made to agree, in the fewest words. The count of MUST NOT is unchanged.

"Held, or not held" stays as it stands, with his two additions (19:17 and 19:19), and reads: "An act counts for a verifier only once the verifier holds it fully. An act a verifier does not hold, or only holds in part, decides nothing: it never becomes a yes, and never a no (§5)." Nothing else in the bullet changes.

## 13. Three marks go: the codemeister confirmed them (the lead's; 14 December, 19:25). In the single pass.

The codemeister read the three against the code (its branch `claude/pensive-rubin-rociwo`, `docs/code/mir-marks-for-the-codemeister.md`): the bake's field 9, `text`; Development's fields 14, 15 and 16 and kinds 9 and 10; the word `implements` of line C5's entries. Each is free and collides with nothing. The three marks "the codemeister's to confirm" go from the MIR, and the head's sentence about such marks with them if none is left. "Confirmed" here means free, not built: the code does not read these yet, which is the codemeister's work and no mark of the text's. The mark on the shorter proof stays.

## A check of its own, from the pattern of his read (the lead's)

The pass lists every term the frame uses before it defines it, and every term used in the frame and defined nowhere in it, each with the line of its first use: his read stopped three times on such words ("format", "specification", "type") and once on a coined one where a plain word existed ("taken"). It changes none of them; the list comes back to the lead.

## R1's nine questions, answered (14 December, 19:50)

*R1 placed items 1 to 6 and 8 to 13 (pull request 643, merged; `MIR.md` sha256 c021da232a053c86be3df3d83363bc9c935d1ba3c5b698d1bfcee0a988352a45, recomputed by the lead; 58,678 words; counts unchanged). The lead's, to check. Two small things wait for the next pass over the document; nothing runs for them alone.*

1, 2, 3, 6, 8, 9: kept, as the session leans. 4: no list is added for the three kinds of sentence; the head keeps its own until the freeze.
5. **The signing bullet's pointer** reads "(Identity, rules 1, 5 and 27)": the genesis, an act of the chain, and `binding`. At the next pass.
7. **Identity's rule 12** takes "fully" where it repeats that a verifier holds an act, to say one thing with the frame. At the next pass.

**The check of its own** (22 terms used before they are defined; 33 used in the frame and defined nowhere in it) is in `docs/mir/report.md` and goes to the sweep for misplaced things as its ground.
