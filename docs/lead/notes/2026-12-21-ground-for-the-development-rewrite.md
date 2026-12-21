# Ground for Development's rewrite (the lead's, 21 December)

*The lead's. His decisions are in `docs/decisions.md`, quoted there; nothing here is his unless quoted. The method is his of 17 December, 19:46 ("Sounds sound"); Development is the last chapter, after the frame, Identity, Text, Envelopes, Money and Agreements in `docs/mir/next/`. His line on how for Development is put to him with this note and is not yet agreed. Same shape as the six ground notes before it.*

## What is different about Development

1. **It lost the most on 12 December**, in one afternoon: the MIP and the MICS as kinds ("The MIP left long ago"); the fee, the checker's label, the predecessors and what only explains ("The fee leaves the core; a specification is an address"; "The machine is a Module; what only explains leaves Development"); the machine as a kind. What is left is the addressing: a specification is a Text act named by its id, of a kind, with the fields a verifier reads; the mechanics of publishing, finding, paying and checking specifications are Dubsar's cMIP and Module. The session reads those four entries whole before anything else of Development's.
2. **The code is older than the text**: `core/src/development.rs` still knows kinds 6 and 8 and lacks fields 14 to 16 and kinds 9 and 10. Keys only.
3. **Development hands no task.** No field of a specification is a socket. The one place a task table lives is the frame's §6.
4. **The schemes decision reaches it**: kind 5, a signature scheme published as a specification, is never an identity's key's (the frame's §9 as rewritten; Identity's rules 1 and 27); it remains for signatures inside payloads. The open parameter on a key-exchange specification for sealing points at the MOR2 case study, as the current chapter has it.
5. **Two things the other chapters left for it**: field 14 (what a cMIP needs; Agreements 5.8.4, and the current chapter's line that a need depending on parameters is "not Agreements' invalid", against 5.8.4; the rewrite settles it in one place, Agreements' word standing unless the ledger says otherwise); and fields 5, 11 and 13 of a rail Module's specification, which Money names by number (Money's report, question 7): keep the numbers.
6. **The seven names and the root** (rule 26; "An act names its chapter; the one fingerprint stays the root; seven names"; "Forking a chapter of the MIR is a Module, Dubsar's to build"): the recipe is Development's; the values wait for the frozen text.

## What the session is given, and nothing else

1. **The new frame and the five chapters before Development**, `docs/mir/next/MIR.md`, read whole. Development is written in the frame's words and under its answers; nothing said before is said again.
2. **The ledger's decisions that touch Development**, each read whole (below), and any other entry of `docs/decisions.md` whose heading or text names Development, a specification, a kind, a cMIP's or Module's specification, a unit, a media type, a signature scheme as a specification, a relay program, a client, a release, adoption, usage, discovery, a verification rule or its machine, the root, a successor, or the seven names.
3. **Development's data, as data**: `docs/mir/next/development-data.md`: the rule numbers with titles; the numbers not written; the one type and its CDDL (the bytes); the kinds; the header lines D1 to D5; that it hands no task; the schemes decision as it reaches this part; the open values.
4. **"For the chapters", Development's items**, from every report in `docs/mir/next/`.
5. **The warnings**, quoted at the head of the prompt; Development does not carry them.

Not given: the current Development chapter (`docs/mir/MIR.md` lines 2004 to 2233); the other current chapters; every draft in `spec/`; the companion; the sweep lists; the lead's notes but this one and the six ground notes before it.

## The ledger, by heading, each read whole

*His rule for the chapter:* "Ready to truly write" (the bare minimum).

*12 December, read first:* "The MIP left long ago; the checker's label becomes a field of the cMIP and Module that publish specifications"; "The fee leaves the core; a specification is an address: the core gives the addressing, Dubsar the mechanics"; "The machine is a Module; what only explains leaves Development, and what no verifier reads moves with the label"; "The header starts where an obligation starts; a specification's address is a map, said in the MIR"; "An act names its chapter; the one fingerprint stays the root; seven names"; "Forking a chapter of the MIR is a Module, Dubsar's to build"; "Why two keys; a client is published; what a thief signed and another relied on" (a client is published as a specification); "MOR's browser build judges no agreement and computes none; DubLaw becomes a sort of official tester".

*What a specification is:* "A specification is a Text act, named by its id" (27 November); "Every act links to a text"; "The payer is a MOR identity tied to the payment" and its "Then" of 12 December on a specification's fields ("What are the fields we request when publishing a spec?"; "And the publishing itself is signed"; "The spec leads to it specified specs no?"); "No authors line" (14 December: a specification has no creator's line, "the signature leads to the ID"); "The chain key is post-quantum" (18 to 20 December: kind 5 never an identity's; the founding schemes; the door for the everyday key closed; the MOR2 case study).

*Tasks, sockets, adoption:* "A task is a socket" (read with 17 December, 20:56: his words working out the word; the approved text stands: most tasks through a socket, 1, 3 and 6 another way); "We provide the sockets"; ""Who am I to decide?""; "Unclear means unchecked"; "A missing act stays unchecked"; "Valid: the core can verify this"; "The core's words: the delegate, delegating, checks"; "Not a town square: the first hop is not the core's"; "A shared language for transport, defined by the relays" (a relay program as a specification).

*Verification rules and the machine:* the entries the search finds on "a rule names its machine", "the rule decides; the text explains", "a mismatch is a bug", RISC-V, WebAssembly; where the only record is the Production MIP's drafts of October, the current chapter's rule stands as approved text and the companion says so.

*Voice:* "His reading of the nineteen sentences; the MIR is to be dry specs"; "Specs, included commentary, additional commentary".

## What Development holds, by section, as a list of topics only

1 Purpose. 2 Definitions (specification, kind, adoption, a verification rule and its machine, the root and a successor; nothing the frame defines). 3 The data: the one type and its CDDL; numbers never reused; the kinds; what each kind carries; the header lines D1 to D5. 4 The validity rules, by number, under the current chapter's nine headings, each labelled where it is client conformance; the not-written numbers named where they fall. 5 No task handed; what a cMIP declares; a declaration's kind. 6 Open technical parameters.

## The checks, after the draft

- The compare, by a fresh Opus 5.5 subagent given the current Development chapter (`docs/mir/MIR.md` lines 2004 to 2233) and the new one: every rule, by number, found or listed as dropped with its decision; the CDDL compared field by field; every citation the other chapters make to Development (search the current `docs/mir/MIR.md` for "Development, rule", "Development, §", "field 14", "field 5", "kind 5") still landing. Then the restore; then a second compare.
- One stranger, a fresh Opus 5.5, the whole new MIR alone: (1) what a specification is and how a verifier finds the one an act names, in five sentences; (2) what a verifier does with an act under a cMIP it has not adopted; (3) what "a rule names its machine" obliges; (4) how a chapter of the MIR is named and what a successor changes; (5) the five sentences it understood least.
- The hash last, plain sha256 of `docs/mir/next/MIR.md`, Development appended after Agreements: the first hash of the whole rewritten MIR.

## Guards

No byte moves; no number reused; nothing said before said again; no "MIP", no "MICS", no fee, no checker's label, no machine as a kind, no "clock", no "time"; no word of his paraphrased into the MIR; no line ends in a space; nothing forbidden (keys, addresses, names). Where the bare minimum would change what a rule decides and no decision in the ledger does, the session stops and names it.
