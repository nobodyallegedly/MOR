# Ground for the frame's rewrite (the lead's, 17 December, evening)

*The lead's. His decisions are in `docs/decisions.md`, quoted there; nothing here is his unless quoted. The method is his of 19:46 ("Sounds sound"), recorded under "The MIR is rewritten from the frame, not edited; the lead's seat leaves Fable 5.2". The line on how, which he saw first (19:49, "It feels right"): the frame is written from the ledger's decisions and the byte formats, by a fresh Fable 5.1 session that receives his §1 to §3 word for word and has not seen the current frame beyond them.*

## What the session is given, and nothing else

1. **His §1 to §3 of the frame**, word for word, as merged on 14 December (R1, pull request 643) and amended by him since (the ledger, "His own redraft of the MIR's first section", every "Then"). The session keeps them as written; where a later decision changed a definition (knot, anchoring, hint, held), the ledger's wording wins and is listed.
2. **The ledger's decisions that touch the frame**, each read whole (below, by heading). The session quotes nothing of his into the MIR; it writes rules.
3. **The byte formats, from the code on main**, which do not change: `core/src/act.rs` (the act: `[ outside, locked, signature ]`, the inside, objects, refs, the act id, the inside commitment, sequences and the running summary), `core/src/cbor.rs` (deterministic CBOR), `core/src/hash.rs` (SHA-256; the tagged hashes and their tags), `core/src/sig.rs` (the schemes), `core/src/text.rs` (canonical text). Read for the shape and the names; the doc comments cite the old Envelopes draft and are not a source of rules.
4. **Three lists of data taken from the current frame, as data, not as text**: the task table (number, layer, name, socket), with the two changes decided on 17 December (task 11 is Agreements', its socket the Terms' `anchoring`; Money reads no anchoring); the common fields with their keys (`for`, key 11; `text`; `refs`; `prev`; `acks`; `objects`); the common header lines C1 to C5 by name. Numbers are never reused; 7, 8, 9, 10, 12 to 15 stay not given.
5. **The warnings**, quoted, at the head of the prompt, as always; they are written in the MIR at Agreements' head only (his, 19:48), never in the frame.

Not given: the current frame beyond his §1 to §3; the six chapters; the old drafts in `spec/`; the companion; the sweep lists; the lead's notes but this one.

## The ledger, by heading, each read whole

*Shape and voice:* "One document, the MIR: a common frame, then layer by layer"; "Ready to truly write: a redraft, the bare minimum, layer by layer from Identity"; "Six layers; the collective is gone from Identity"; "His reading of the nineteen sentences; the MIR is to be dry specs" (three kinds of sentence: rules upright; stated costs upright, label italic; included commentary italic); "Specs, included commentary, additional commentary"; "The warning on Agreements is in the MIR's own voice"; "A sweep for what is out of place: each agent in its own chapter; the frame's warning goes"; "The MIR is rewritten from the frame, not edited; the lead's seat leaves Fable 5.2" (the method; the frame first; the warnings at Agreements' head).

*§1 to §3:* "His own redraft of the MIR's first section", whole, every "Then" (purpose; layers before the act; no introduction; italics; stated costs; the envelope sentence; `for`; "compromised"; the shape of an act; fingerprint and act id; signing; format; specification and type; knot; hint; held); "The frame's first draft: the report block leaves; the ground, the four and the free electron"; "Bytes outside the shape of an act are answered "not an act""; "An act names its chapter; the one fingerprint stays the root; seven names"; "Forking a chapter of the MIR is a Module, Dubsar's to build".

*Order, knots, anchoring:* "Knots are knots: one reading, "shown after""; "Knots of different kinds"; "A missing act stays unchecked: no door around it"; "Unclear means unchecked"; "Order inside a chain and across chains; the anchoring is defined in the frame"; ""Anchoring" is the pointing; what is pointed at is the record" (whole, to its last "Then": the definition stays in the frame; any act can be anchored; only Agreements reads it; nothing of 15:07 to 15:17 is decided); "No clock on MOR: there is anchoring"; "Time is the cMIPs' business".

*The common fields:* "Only agreements are acted for; one field, `for`"; "No one acts in a person's name"; "Every act links to a text"; "Identity and Text need no text link"; "The envelope follows its text, and what its header holds"; "The field that names a bake is called `bake`".

*The answers:* "Valid: the core can verify this"; "Valid, for the whole of Agreements"; "Valid and in force, two words, two jobs"; "No pin, no "in force" in the core"; ""Disputed" joins the answers; succession retires from Identity"; "The rule on a disputed act; a dispute does not lock an agreement, it is named"; ""As far as I can see" is the honest answer"; "A resolve with nothing to resolve: "not shown", with the reason"; "MOR stops at what it can compute".

*Sockets and tasks:* "A task is a socket"; "We provide the sockets"; "Who am I to decide?"; "Shares and how they move are the cMIPs'"; "The fee leaves the core; a specification is an address"; "The machine is a Module"; "A specification is a Text act, named by its id"; "The core's words: the delegate, delegating, checks".

*The header and the three verbs:* "The header first"; "The header is the client's: "cannot lie on these. Verify yourself""; "The header: text first, the act says "find my human form here""; "The header's test: what is needed to decide"; "No title in the header"; "Terms carry the price, in Money's terms"; "A mismatch is the client's call"; "The header's lines, one by one"; "No authors line"; "The header starts where an obligation starts; a specification's address is a map"; "The header's form is the MICS's"; "A shared language for transport, defined by the relays"; "Not a town square: the first hop is not the core's"; "A keeper is a relay: lodge, relay, fetch".

*Open parameters:* "The post-quantum door: not specified yet"; "One root, seven names" is in "An act names its chapter".

## What the frame holds, by section, as a list of topics only

1. Purpose (his). 2. The six layers, and the direction (his). 3. The act: his definitions; then the shape and the encoding conventions as the code has them; sequences, chains, the running summary, public and private. 4. The common fields. 5. The answers: the closed list, each word defined once, "not an act" and "not an act of that layer" both, "disputed", "as shown" and "as anchored" never both. 6. Sockets: task, socket, cMIP, Module, answers with their ground, what no cMIP may break, the one numbering, the table. 7. The header, and the three verbs. 9. Open technical parameters. There is no 8; the number is not reused.

## The checks, after the draft

- By a different session, Opus 5.5, with the current frame: every rule of the current frame found in the new one, or listed as dropped with the decision that lets it go; every definition compared word for word with his; the task table and the fields compared as data.
- One stranger, a fresh Opus 5.5, the new frame alone: (1) what an act is and how it is named, in five sentences; (2) what a verifier answers and what each word means; (3) what a socket is and what a cMIP may not break; (4) what the header is for and who reads it; (5) the five sentences it understood least.
- The hash last, both forms, as every pass has run them.

## Guards

No byte moves; no number reused; nothing of the chapters written into the frame; no word of his paraphrased into the MIR; no "clock", no "time", no "MICS", no "MIP"; no line ends in a space; nothing forbidden (keys, addresses, names).
