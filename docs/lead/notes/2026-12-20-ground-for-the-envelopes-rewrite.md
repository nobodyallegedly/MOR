# Ground for Envelopes' rewrite (the lead's, 20 December)

*The lead's. His decisions are in `docs/decisions.md`, quoted there; nothing here is his unless quoted. The method is his of 17 December, 19:46 ("Sounds sound"); Envelopes follows the frame, Identity and Text in `docs/mir/next/`. His line on how for Envelopes is put to him with this note and is not yet agreed. Same shape as the three ground notes before it.*

## What the session is given, and nothing else

1. **The new frame, Identity and Text**, `docs/mir/next/MIR.md`, read whole. Envelopes is written in the frame's words and under its answers; nothing the frame or the chapters before it say is said again. The shape of an act, the encoding conventions, sequences, chains, the running summary, public and private, hints and "held" are the frame's now: Envelopes does not restate them, and its rules 1, 2, 3, 7, 10, 13, 14 and 20 stay not written, each pointing where the data file says.
2. **The ledger's decisions that touch Envelopes**, each read whole (below), and any other entry of `docs/decisions.md` whose heading or text names Envelopes, an envelope, a bake, a work, media, a lock, a sealed container, a key delivery, an encryption key, a relay, a home as a relay, a keeper, storage, delivery, a fork, order, a hint, or the running summary.
3. **The byte formats, from the code on main**: `core/src/envelopes.rs` (the bake, the key delivery, the encryption key, the sealed container, their fields and keys, the checks in their order), `core/src/lock.rs` (the lock: XChaCha20-Poly1305; X-Wing for key delivery), with `core/src/act.rs` for what the frame already gave. `core/src/envelopes/anchoring.rs` is task 11's, which is Agreements' now; `core/src/envelopes/vow.rs` is read for the vow only where the ledger makes it Envelopes'. Doc comments that cite old drafts are not a source of rules. No byte moves.
4. **Envelopes' data, as data**: `docs/mir/next/envelopes-data.md`: rule numbers with titles; the numbers not written and where each went; the act types and the numbers not defined; the header lines V1 to V5; the one task; the open values. The session writes each rule fresh under its number.
5. **"For the chapters", Envelopes' items**, from `docs/mir/next/report.md`, `report-identity.md` and `report-text.md` (when it exists).
6. **The warnings**, quoted at the head of the prompt, as always; Envelopes does not carry them.

Not given: the current Envelopes chapter (`docs/mir/MIR.md` lines 1057 to 1339); the other current chapters; every draft in `spec/`; the companion; the sweep lists; the lead's notes but this one and the three ground notes before it.

## The ledger, by heading, each read whole

*His rule for the chapter:* "Ready to truly write" (the bare minimum). What a rule decides changes only where a decision in the ledger changes it; where the bare minimum would change what a rule decides with no such decision, the session stops and names it.

*The shape of an act and what left Envelopes for the frame:* "His own redraft of the MIR's first section" (its "Then" on the shape of an act, 14 December, 18:25, and what followed); "Bytes outside the shape of an act are answered "not an act""; "A sweep for what is out of place" (the Envelopes lister's items are the sweep's, not given); "Order inside a chain and across chains; the anchoring is defined in the frame" (rule 16, his words); ""Anchoring" is the pointing; what is pointed at is the record" (task 11 is Agreements'; Envelopes keeps no anchoring); "Knots are knots: one reading, "shown after""; "Knots of different kinds"; "A missing act stays unchecked: no door around it"; "The gate and the pin; a fork, not a race"; "A fork is a fork"; "A race changes nothing"; "No release by a fork or a key".

*Bakes, works, media, the lock:* "Envelopes' three: a reply's delivery, the layer's name, what a locked bake shows; and when commentary is included"; "The field that names a bake is called `bake`"; "The same work, baked again"; "A sealed container: the core gives the address, not a name"; "The envelope follows its text, and what its header holds"; "The header's lines, one by one" (Envelopes' lines); "No title in the header"; finding F98 ("Key delivery uses X-Wing") in `docs/findings/MOR-findings-log-round-2.md`, read as record.

*Relays, homes, keepers, transport:* "Not a town square: the first hop is not the core's"; "A shared language for transport, defined by the relays"; "A keeper is a relay: lodge, relay, fetch"; "The keeper's ordered record is a service, not the core"; "Rely when a relay dies: a proof, not one for the bytes"; "The header is the client's: "cannot lie on these. Verify yourself"".

*Voice:* "His reading of the nineteen sentences; the MIR is to be dry specs"; "Specs, included commentary, additional commentary".

*Earlier stints:* the entries the search in item 2 finds; where two disagree, the later stands and the session says so.

## What Envelopes holds, by section, as a list of topics only

1 Purpose. 2 Definitions (envelope, bake, work, media, the lock, a sealed container, a key delivery, an encryption key, a relay, a home as a relay in a role, storage and delivery; nothing the frame defines). 3 The data each act carries: Envelopes' own conventions; each type's format field by field (bake, key delivery, encryption key; the sealed container's form); the header lines V1 to V5. 4 The validity rules, by number, in the order of the numbers, each labelled where it is client conformance or a relay's; the not-written numbers named where they fall. 5 The one task (5), its question, what it accepts and produces. 6 Open technical parameters (the chapter's own name; `XWING`; the running-summary vectors; how a client finds what is addressed to it, which is transport's and not specified; length bounds).

## The checks, after the draft

- The compare, by a fresh Opus 5.5 subagent given the current Envelopes chapter (`docs/mir/MIR.md` lines 1057 to 1339) and the new one: every rule, by number, found or listed as dropped with its decision; every type's format compared field by field against the code; every citation the other chapters make to Envelopes (search the current `docs/mir/MIR.md` for "Envelopes, rule" and "Envelopes, §") still landing; and, this chapter being the one most moved by the sweep, every sentence of the current chapter that the frame now holds listed as "the frame's", not as missing. Then the restore, by the frame's principle; then a second compare.
- One stranger, a fresh Opus 5.5, the new frame and the four chapters alone: (1) what a bake is and how its media is checked, in five sentences; (2) how a private act reaches its recipient and what a verifier answers when the container fails; (3) what a relay checks and what it never decides; (4) a fork between two acts at one position, and what is answered; (5) the five sentences it understood least.
- The hash last, plain sha256 of `docs/mir/next/MIR.md`, Envelopes appended after Text.

## Guards

No byte moves; no rule number reused; nothing of the frame or the earlier chapters said again; nothing of Money, Agreements or Development written into Envelopes; no anchoring; no word of his paraphrased into the MIR; no "clock", no "time", no "MICS", no "MIP"; no line ends in a space; nothing forbidden (keys, addresses, names). Where the bare minimum would change what a rule decides and no decision in the ledger does, the session stops and names it.
