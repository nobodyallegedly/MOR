# Ground for Text's rewrite (the lead's, 20 December)

*The lead's. His decisions are in `docs/decisions.md`, quoted there; nothing here is his unless quoted. The method is his of 17 December, 19:46 ("Sounds sound"); Text follows the frame and Identity, both merged into `docs/mir/next/` (the frame at pull request 691, Identity at 697, the schemes pass at 707; sha256 of `docs/mir/next/MIR.md` c99cf96b…). His agreement to Text's line on how: 20 December, 17:09 ("Agree with paragraph about text rewrite"). Same shape as the frame's and Identity's ground notes.*

## What the session is given, and nothing else

1. **The new frame and the new Identity**, `docs/mir/next/MIR.md`, read whole. Text is written in the frame's words and under its answers; nothing the frame or Identity says is said again.
2. **The ledger's decisions that touch Text**, each read whole (below), and any other entry of `docs/decisions.md` whose heading or text names Text, a Text act, canonical text, a text format, the header's text, plain text, or "what you sign is what you saw".
3. **The byte formats, from the code on main**: `core/src/text.rs` (the canonical-text checks, in their order; the Unicode tables pinned; what makes bytes not a Text act), with `core/src/act.rs` for what the frame already gave. Read for the checks, their order and their names; doc comments that cite old drafts are not a source of rules. No byte moves.
4. **Text's data, as data**: `docs/mir/next/text-data.md`: fourteen rule numbers with their titles, all written; one act type; one task; the pinned Unicode version. The session writes each rule fresh under its number.
5. **The two findings that set canonical text**, read as record, not as rules: `docs/findings/MOR-findings-log.md`, F21 ("Canonical text and a growing Unicode") and F22 (the stamped review report of Text's draft 1). They are where the pinned version, NFC over NFKC, no TAB, no final line break, the noncharacters, the warnings and "what you sign is what you saw" come from. His words there are his; the rest is a record of what was applied.
6. **"For the chapters", Text's items**, from the frame's report `docs/mir/next/report.md`, and any item Identity's report `report-identity.md` left for Text.
7. **The warnings**, quoted at the head of the prompt, as always; Text does not carry them.

Not given: the current Text chapter (`docs/mir/MIR.md` lines 946 to 1056); the other chapters; every draft in `spec/`; the companion; the sweep lists; the lead's notes but this one and the two ground notes before it.

## The ledger, by heading, each read whole

*His rule for the chapter:* "Ready to truly write" (the bare minimum). What a Text rule decides changes only where a decision in the ledger changes it; where the bare minimum would change what a rule decides with no such decision, the session stops and names it.

*Text's place among the layers:* "Every act links to a text" (27 November); "Identity and Text need no text link" (29 November); "The header: text first, the act says "find my human form here"" (29 November); "No title in the header" (29 November); "The envelope follows its text, and what its header holds" (29 November); "The words of Terms are a Text act" (26 November); "A specification is a Text act, named by its id" (27 November); "Signing an agreement relies on its words" (26 November), for what Text gives and does not give (a Text act is relied on by a witness act, Identity's).

*Voice and shape:* "His reading of the nineteen sentences; the MIR is to be dry specs"; "Specs, included commentary, additional commentary"; "A sweep for what is out of place" (the Text lister's items are the sweep's, not given; the one decided there is that "(§4.1)" in Text pointed at nothing and goes).

*Earlier stints, where the ledger still carries the rule:* the entries the search in item 2 finds; where two disagree, the later stands and the session says so.

## What Text holds, by section, as a list of topics only

1 Purpose. 2 Definitions (text, canonical text, a text format, plain text; nothing the frame defines). 3 The data each act carries: the one type, field by field; the field that names a format. 4 The validity rules, by number, in the order of the numbers: what a verifier checks of every text field (the canonical form: UTF-8, line breaks, control characters, trailing space, noncharacters, NFC under the pinned tables); what a Text act carries; and the client conformance rules, labelled as such (normalizing for the user, plain text always, a lacked format still shows its text, warnings, what you sign is what you saw). 5 The one task, its question, what it accepts and produces, and what a format may and may not hide. 6 Open technical parameters (the chapter's own name; length bounds).

## The checks, after the draft

- The compare, by a fresh Opus 5.5 subagent given the current Text chapter (`docs/mir/MIR.md` lines 946 to 1056) and the new one: every rule, by number, found or listed as dropped with its decision; every check of `core/src/text.rs` found in a rule; every citation the other chapters make to Text (search the current `docs/mir/MIR.md` for "Text, rule" and "Text, §") still landing. Then the restore, by the frame's principle; then a second compare.
- One stranger, a fresh Opus 5.5, the new frame, Identity and Text alone: (1) what canonical text is, in five sentences; (2) what a verifier does with a Text act whose format it lacks; (3) what "what you sign is what you saw" obliges a client to do; (4) which of Text's rules a verifier checks and which a client follows; (5) the five sentences it understood least.
- The hash last, plain sha256 of `docs/mir/next/MIR.md`, Text appended after Identity.

## Guards

No byte moves; no rule number reused; nothing of the frame or Identity said again; nothing of another chapter written into Text; no word of his paraphrased into the MIR; no "clock", no "time", no "MICS", no "MIP"; no Unicode version but the pinned one; no line ends in a space; nothing forbidden (keys, addresses, names). Where the bare minimum would change what a rule decides and no decision in the ledger does, the session stops and names it.
