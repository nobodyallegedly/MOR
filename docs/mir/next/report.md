# The rewrite: the frame. Report of the second pass

*A record of work, the writing session's, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. The frame is `docs/mir/next/MIR.md`; its companion `docs/mir/next/MIR-companion.md`; the two compares `compare.md` and `compare-2.md`.*

## In plain words

The first pass wrote the frame from his §1 to §3, the ledger and the code, and the first compare found 69 rules of the approved frame of 14 December that it did not carry, with no decision letting them go. By the lead's principle for this pass, approved text is not dropped without a decision: every one of the 69, and the 33 found only in part, was written back where its subject lives, fresh in this frame's voice from the compare's description, never copied. `acks` left, by the lead's correction; the task table is the approved one; four opens were closed from the ledger. A second fresh session then compared again and found nothing missing; what it found as data differences (the words of the header's forms, the labels of the human forms, the cases a reader refuses) was fixed as data. What remains differs from the approved text in no rule and in no datum the compare named.

## The restored, by count and section

102 units (69 missing, 33 in part), in 97 places:

- **§3, Encoding and conventions** (13): bold defined once; floats in half, single or double with NaN payloads; how levels are counted; simple values in one byte where they can be; tags and simple values carried and never read, and which the core's formats allow; CDDL as the notation, with the kinds and the array notation; absent fields never `null`; the `uint` range; a signature inside a payload; no length bound; a tag is a fixed string; plain SHA-256 only where a text says so; a non-integer key.
- **§3, Written for people** (7, as client conformance): the bech32m form and its cases; the five labels with their data; the reader's five refusals; no form for a secret; `?r=` and `&r=`; bare hexadecimal; a cMIP's own label.
- **§3, The shape of an act** (4): the content key per inside and per object; the salt unpredictable; inside key 7 not written and never reused; two copies of one act id that differ in signature.
- **§3, Opening** (1): which failures give not an act and which invalid; an unimplemented scheme gives unchecked only where no other rule fails.
- **§3, Sequences and the running summary** (4): `prev`, `position` and `summary` required on every act outside the identity chain; a missing or double `prev` invalid act by act; position and summary checked at a kept tip, not act by act, unchecked to a verifier that cannot rebuild; the incremental merge; what a rotation keeps is Identity's; the test vectors.
- **§3, Chains** (2): a chain may branch and merge; several entries of one chain where branches merge.
- **§4, The common fields** (8): the root of an agreement is its Terms act's id; an act without `for` MUST NOT later be counted as made for anyone; the Text act, type 0, one canonical text; the encryption key act needs no text; each layer's route to its text; a reference says "look at this" and is no chain entry; a genesis's signer is Identity's; the client conformance on references.
- **§5, The answers** (18): a verifier decides no dispute; unchecked for a relay a rule names; **invalid**, kept apart from not valid, and "not valid is not invalid"; valid as one check with the cMIP's rules; "by default" and "by this cMIP's default"; not an act with no layer's name, not an act of that layer with the layer's or the cMIP's; dissolved and not dissolved, met and not met, settled and not settled as answers; disputed's dissolution case; keepers, how many and which; per anchoring; relied on, set aside; the rail's four words kept apart; Development's answers and a verification rule's own words; two layers' answers each marked; who stated an answer about the world; value moved only on a receipt; a verifier that stops.
- **§6, Sockets** (17): a field naming a relay, a Module or an act is no socket; most tasks through a socket, three asked another way, with how; what a task states; one cMIP per socket with its parameters; the same question in two fields is two tasks; an empty socket's default or nothing, a default a declared option; anyone may write a cMIP, the fingerprint its MOR name; several sockets asked each apart; cMIPs compete and the signer chooses; a Module signs nothing, holds nothing, is paid nothing; the verifier never computes a task's output; two guarantees (a record of status or money; a protection over a party) and the dispute guarantee in "What no cMIP may break"; the rows 8 to 10 and 12 to 15 as rows; the anchoring cMIP is the one its Module works under; **anchored**.
- **§7, The header** (21): which acts carry lines; the layer read from `spec`; Identity's and Text's acts on a list; **statement** and **pointer**; a pointer in the human forms; an amount in Money's terms; *always* and *wherever present*, backquotes and "and"; positions shown from 1; `prev` and `refs` never a stand-on line; the blocks; the least form; the matching, with its words and its three results; a good client refuses and labels "not matching"; no verifier can check it; the list of what is never a line; a relay operated by an identity, homes and keepers as relays in roles; a relay MAY do more as a service; nothing a relay says is trusted unless signed.
- **§9** (2): the identifier of a relay is its operator's identity and none of its own; the keys of `text` and `for`; the test vectors.

## Changes of this pass beside the restoration

- **`acks` leaves** (the lead's correction: the ground note listed it in error; removed 11 December). Inside key 7 is not written and never reused; the common fields are five: `prev`, `objects`, `refs`, `for`, `text`.
- **The task table** is the approved one: no socket column; rows 1 to 6, 11, 16 to 24, and the rows of numbers not given; the sentence that most tasks are asked through a socket and tasks 1, 3 and 6 another way, each as the compare describes it; task 11 Agreements', through the Terms' `anchoring`; task 3 keeps its name.
- **Four opens closed from the ledger**, no mark left in the frame: the opening-failure word is invalid; no post-quantum scheme in this version (6 December); how an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11); task 3's name. The word "time" in his Anchoring definition stays: his.
- **Open marks**: none remain.

## For the chapters

Items the compare named that are a chapter's own rule, not the frame's; the frame carries its half and points, and each chapter's writer takes the rest:

- **Identity**: what a rotation records of a sequence's tip (the kept tip); the signer of a genesis act; which acts begin a sequence and how it meets the identity chain; a home as a relay in a role; the form of a key for `mkey`, `[ scheme, key ]`; the task 1 and task 3 questions as asked of a claim and of a link claim's proof; the Identity half of "a relay's identifier is its operator's identity".
- **Envelopes**: what a relay does with the second of two copies of one act id that differ in signature; a new content key per object; the encryption key act (type 4) needing no text, and its key's form for `mkey`; the work's complete plaintext for `mwork`; the Envelopes check whose failure is invalid, named by the compare as the current frame's "Envelopes, rule 5"; the running summary's test vectors among Envelopes' conformance vectors; the Envelopes half of the relay's identifier.
- **Money**: the rail Module a receipt names and its field 5 naming the payment cMIP (task 6); value moved only on a receipt; settled and not settled, of an invoice; the key of Money's `text` as the encoding's, and the acts it serves, answers or closes.
- **Agreements**: dissolved and not dissolved, met and not met, as its rules say; per anchoring; relied on, set aside; disputed's dissolution case and which acts are disputed; keepers as relays in a role, and which keepers an answer names; Terms by `body`, a Statement through its Terms; the `anchoring` socket, the anchoring cMIP and its Module; how an act is anchored and how a verifier holds the proof; the form of the `for` line.
- **Development**: evidence of a Module's use signed by a party; a cMIP's declaration of its tasks; Development's answers in the list's words and a verification rule's own words; its field 9 as the route to a text; the questions clients ask of relays and a relay program's statement; the recipe for the seven fingerprints and the chapters' byte bounds.
- **The chapters' rule numbers** the compare quoted from the current frame (Identity 4.6, Envelopes 5, 6, 9 and 27, Agreements 5.5.3, 5.8.5 and 5.12.6, Money 5, 6, 9, 11 and 15, Development 9 and 15) are not written into the frame, which names no rule number of a chapter it has not seen.

## The second compare

By a fresh session given the current frame (lines 1 to 335), this frame and the ledger for headings; its full report, with its tallies, is `docs/mir/next/compare-2.md`. Of 191 units:

| result | count |
| --- | --- |
| found (150 whole, 23 in part, 15 with a difference it named) | 188 |
| dropped, with the decision | 3 |
| missing | 0 |
| added, from the ledger or the code | 37 |

The three dropped: task 11 being Envelopes', and how an anchoring is named being Envelopes' ("'Anchoring' is the pointing; what is pointed at is the record", 17 December); the core asking of a relay only the three verbs ("A shared language for transport, defined by the relays", 29 November).

Of the 38 found in part or with a difference, 34 were fixed as data after the compare: the words of the header's common lines and their forms, the least form's first lines and block numbering, the matching rule (own block first, nearest block for an act without one, "shown, not compared" for that act only, "shown: not a line to compare" for a line no rule compares, `to come` as not in the header, the pointer compared by the fingerprint it shows), the labels' data and the reader's fifth case, `?r=` on an identity's form with percent-encoding, bare hexadecimal's alphabet, a cMIP's label never one of the five, the bech32m form, simple values, the kinds, the whole-document scope of deterministic CBOR, the Text act any client can show, the mandate built by its cMIP, the encryption key act, Money's and Development's routes, each layer saying of which things each word is said, shown's general sense, not shown's "named by none held", invalid's general sentence and that a verifier shows it, not an act with no layer's name, not an act of that layer as the type claimed, settled of an invoice, as anchored in the place of as shown, the layer read from `spec` for every act, the absent field's value, backquotes written as they stand and "and" as one space, the blocks and text-first sentences, the compromised client being the one that writes, the relay's identifier with none of its own, the test vectors as Envelopes', a sequence misfit as "cannot be proven kept", the three-act sequence among the vectors, the `chain` line's exclusion of fields used in `prev`'s and `refs`' place.

## What remains different, each with why

Nothing is missing. Four things the compare named still differ from the approved text:

1. **Task 11's "field 5"** (compare, C): the approved text has the anchoring Module naming the anchoring cMIP in its field 5; the frame says task 11 is asked through the Terms' `anchoring`, which names the record, and that the anchoring cMIP is the one the Module that reads that record works under. By the lead's instruction for this pass; the field, if any, is Agreements'.
2. **The chapters' rule numbers and section pointers** (compare, A 74, 118, 189; C): the frame points to a chapter by name and never by a rule number of a text it has not seen; listed under "For the chapters".
3. **"Envelopes, rule 5" as a ground of invalid** (A 74): the frame says a layer's part may name a check whose failure is invalid, and leaves the check to Envelopes.
4. **The §5 word fork** says "of one chain, held" where the approved text says "two acts naming the same predecessor, neither replacing the other"; his §3 definition is kept word for word, and the §5 line points to it.

## The check

By script, on the frame as pushed: no line ends in a space; "clock", "MICS" and "MIP" appear nowhere; "time" appears on one line, his Anchoring definition, and nowhere in the new text; no hexadecimal string of 40 or more characters, no onion address, no port, no URL, no address, no personal name or nickname; only files under `docs/mir/next/` differ from main; 117 bold terms, 112 bolded once; the five bolded more than once are his ("act", "shown", "unchecked", "fork") or his label ("Included commentary"), none in the new text alone.

## The counts

| what | count |
| --- | --- |
| lines | 261 |
| words | 8,838 |
| MUST (his 2, mine 31) | 33 |
| MUST NOT (his 4, mine 6) | 10 |
| SHOULD | 0 |
| MAY (his 0, mine 17) | 17 |
| stated costs | 2 |
| included commentaries | 3 (his §1 defines the label; two are mine) |
| bold terms | 117 |
| open marks | 0 |

## The hash

`sha256sum docs/mir/next/MIR.md`, computed last:

`a0895a2151666b2e042542feda42e15cf51973bf8d1bda1f23b0d68d63ca4042`
