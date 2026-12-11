# The MIR, Text's part: report of session T1

*The scribe's, 11 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from e92c7ab7 (I2's last commit). I2's report is in this file's history at e92c7ab7, I1's at 1895b654. One session on Fable 5.1: Text's part, first draft, written from Text's draft 11 (`spec/MIR-text-draft-11.md` on main, the record, read whole and not edited) by the lead's three moves and no fourth (`docs/lead/notes/2026-12-11-ground-for-text.md`, the lead's, to check); then one stranger, a fresh Opus 5.5 given the MIR alone. Identity's part is not touched; the frame is touched only at its four lines that waited on Text. Nothing of Identity's third pass (I3) is written.*

## In plain words

Text is the layer every other layer links to: one act type any client can read, canonical text with its six rules, plain text always, and one socket, the text format. Draft 11 held that in 175 lines, with two pointers in `objects`, a list in rule 6 and a stated cost that served the grant, the collective and the clone, now gone. The part is written from draft 11 by three moves: what served only what is gone is removed, each with his line; the reasoning, the plain summary, the scenarios and the examples are in the companion or the record; the rest is said once, in the frame's words. What Text's rules decide does not change: every text field of every act is canonical text, checked exactly with the pinned tables; the Text act, type 0, carries its text and, optionally, a text format, and no `acks` and no `objects`; a client shows plain text always, and warns rather than rules; what you sign is what you saw, as client conformance; the text format may hide only its own markup and never the floor. Draft 11's one old answer word, "unknown", is given as the frame's unchecked, with its reason; its "invalid" for bytes outside the format is given as the frame's "not a Text act". Nothing was stopped at. One flaw is named: rule 6 protects the text of the act being signed, and the words of Terms are now a Text act signed before the Terms. The part is 2,500 words against draft 11's 3,591.

## What was removed

Each with his line, counted in draft 11 as whole words (the companion, 6.2):

| Removed | His line | Count in draft 11 |
| --- | --- | --- |
| The grant and the grant key: rule 14's first case (`[grantor, grant]`), "grants" in the Purpose, "and grants" and "a grant" in rule 6, the reasoning's first pointer, the scenario on a grant key | "Agreed. Grants can be built with safer mechanics elsewhere" ("No one acts in a person's name", 2 December) | "grant" 17, "scoped" 1 |
| The collective and a collective's decision: rule 14's second case (`[collective, decision]`) and its client-conformance sentence, the paragraph on a verifier without Agreements, the reasoning's second pointer and "a collective's log", the scenario on a text for a collective | "That is gone. It was replaced by the concept of agreement as a party" ("Six layers; the collective is gone from Identity", 10 December) | "collective" 18, "decision" 14 |
| The clone and versions of an agreement: "or a clone" in rule 6; "each version" in the chained-texts paragraph | "Nothing is ever updated, it’s new acts." (the principles); "Guarding its end, and forcing the creation of knots used to order stuff" ("No versions", 28 November); "I laughed… because to me it still always the same question." ("The clone is the new agreement", 27 November) | "clone" 2, "version" (of an agreement or a text) 1 |
| The two pointers in `objects` (the paragraph after rule 14) | the lines above | 1 paragraph |
| Rule 6's two lists: "agreements, terms and grants"; "terms, a grant or a clone" | the lines above; written "Terms and the acts made within an agreement" and "Terms" (question 1) | 2 lists |
| The stated cost beside the collective's case | gone with it | 1 |
| "Time": the four are "most of the time", in the mark's gloss, the plan, Part one's title and its plain summary | "Yes, the core documents should only state the bare minimum." ("Time is the cMIPs' business", 10 December) | "time" 4, "clock" 0; none was a rule |
| "MICS" | "One document, the MIR" (9 December) | 1 |

By count: 7 things removed on his lines (the grant, the collective, the clone and versions, the two pointers, rule 6's lists, the stated cost, "MICS"), and "time" 4 times read and left to the record. Nothing was found to rest on any of them.

## What was taken out, and where

To the companion (6.3) or the record: "How to read this MIR" and the four-part plan; "Words used" as a glossary (each word now defined in bold where first used); Part one's plain summary; the locking sentences (Envelopes'); the chained-texts paragraph (a statement of what is a cMIP's, not a rule); every italic reason beside a rule; the ten reasoning bullets and the Tasks' reasoning on the floor; "Parameters" (the pinned version to §2, length bounds to §6, language tags to the companion); the freeze scenarios, walked in 6.9; "Dependencies" into §1.

## What was kept because something rests on it

- **Rule 14's number and the closed Text act**: draft 26 (5.2.2, 5.2.6, §2) and Money 15 (four times) cite "Text, rule 14"; DubLaw T1 and DubPay T1 rest on it. Kept as rule 14, beside the act, as draft 11 has it, without its two exceptions.
- **`to`, `refs`, `hint`** in rule 14: draft 11's list; DubWeb 18 asks whether `refs` stays: it does (waits on Envelopes for the shapes).
- **`for` on a Text act**: the frame's §4 and draft 26's `powers` (a power's sort may name another layer's act type) rest on it; nothing in draft 11 stands against it. Confirmed for Text: written in §1 and rule 14; Text answers shown, naming the agreement.
- **The text format's bound**: Development draft 12's table cites "Text's floor"; the frame's table names task 4. Kept whole.
- **Rule 6 as client conformance**: the header rests on it (header 2; the audit's T6).
- **Rules 9 and 10**: the frame's §7 least form rests on them ("no tab, no space at the end of a line"); the part says so after rule 13.
- **Rule 1's "whatever else in the act the verifier cannot read"**: the frame's invalid says it; kept, Envelopes rule 30 no longer cited.

## The frame's four

Each line of the frame that waited on Text, in the frame's text (the frame otherwise untouched: 163 lines before and after, changed on four lines only):

1. **§2, canonical text**: confirmed. "(waits on Text)" → "(Text)".
2. **§4, the Text act**: corrected. "an act of Text whose payload is canonical text that any client can show" → "an act of Text, type 0, whose payload carries one canonical text, which any client can show (Text)": the payload is a closed map carrying the text in field 0 and, optionally, its text format in field 1.
3. **§6, task 4**: confirmed. "Text format (waits on Text)" → "Text format".
4. **§5, the last bullet**: Text's words given. "The words Text, Envelopes and Development use today … (waits on Text, Envelopes and Development). Identity's part gives its answers in this list's words." → "The words Envelopes and Development use today … (waits on Envelopes and Development). Identity's and Text's parts give their answers in this list's words." I3 corrects this same line again for "disputed" (the answers to I2, 6); this pass touched only Text's marker.

Not one of the four, untouched: §4's "(to check)" on Identity's and Text's acts needing no text link; the part confirms Text's half (§1).

## Draft 11's answer words

Each with the list's word, or the stop (the companion, 6.6):

| Draft 11 | In the part | Stop? |
| --- | --- | --- |
| valid | **valid** | no |
| invalid, where the act shows it (a non-canonical text field; `acks`; `objects`) | **invalid** | no |
| invalid, for a payload outside the format or a type Text does not define | **not a Text act** (the frame, §2 and §5; F1's eight, 2) | no |
| unknown (the signer's chain not held; the chain, decision or grant named not held; a Text-only verifier before one object) | **unchecked**, Identity's, with its reason; the rest gone with the cases | no |
| "not unknown" (rule 1) | "not unchecked" | no |
| "does not make an act unknown" (rule 4) | "makes nothing unchecked" (the frame, §5, rule 4); "the only case" not written (question 4) | no |
| backed, not backed, unknown; nobody's; "counting for nothing in Agreements" | not written | gone with the grant and the collective |
| a fork, of another MIR's chain | **fork**: none of this part's | no |

Stopped: 0.

## Citations to change

- **Draft 26** (3d887056): §2's "Text, draft 11" → Text's part; "(Text, rule 14)" in 5.2.2 and 5.2.6 stands; 5.2.2's and 5.2.6's "A Text act invalid under Text's own grammar rules is no Text act here" meets two words now, **invalid** and **not a Text act**: at Agreements' part the sentence says which, or both. 3 citations.
- **Money 15** (6fda2ee4): "Text, draft 11" → Text's part; "(Text rule 14)" four times stands; "a text act like any other" stands. 1 to change, 5 standing.
- **The Dubs**: DubWeb 18's kind `Text, text` → `Text, Text act`. 1.

## Citations before I3

The part cites Identity's §2 (everyday act, sequence), §3 (encoding, formats, "Written for people", the envelope), §4.2 (the checks on every act, the everyday checks) and §4.6 (what a rotation keeps, for two acts naming one `prev`). None of these is a line I3 changes (the witness act, rule 34's reliance, succession): 0 citations before I3. One line of the frame this pass touched, §5's last bullet, is one I3 corrects again (above). Rule 1's "before relying on it" is draft 11's plain word, not rule 34's reliance (question 6).

## The client audit's four

Read against the part as written (the companion, 6.8); no rule changed for them, as the lead answered (no new core line; "plain text" for a Dubsar document).

- **F1** (a rendering bounded in what it shows, never in what it does): the part says "a rendering for display", "how text looks", what a format may hide and may not, adds no text, keeps the order, hides nothing by styling. Nothing in it says a rendering fetches, embeds, follows or runs anything, and nothing says it does not. A careful reader reads display; the silence stands as the audit found it. The stranger, asked, read nothing in the part as telling a client to fetch, embed, follow or run.
- **F2** (address-shaped text): the part's one such field is `refs`, "responds to or mentions" (rule 14), its shape Envelopes'. "Mentions" says look, not follow; the part says nothing of what is done with what is found. Nothing misleads into following.
- **F3** (third-party strings shown unbounded): a Text act's text is one. The part's answer to the class is rules 3 to 6 and the task's bound; it presents the words as the signer's and warns of lookalikes and invisible characters. Nothing misleads.
- **F5** ("plain text" undefined): used in rules 3, 4, 6 and the task, undefined, as draft 11 and the ground have it. Beside it stand "character for character" (rule 6) and "the characters it does not hide in the order of the bytes" (the task); whether plain text rules out a rendering that does more is not said. For a Dubsar document.

## Flaws found

None stopped the session; each is listed, nothing written.

1. **Rule 6 and the words of Terms.** Rule 6 protects the text of the act being signed ("all of its text", "in that plain-text view"); its bidirectional-control MUST was for "terms, a grant or a clone", the acts that carried the words. Under draft 26 the words of Terms are a Text act named by `body`, signed before the Terms (5.2.2), and the Terms act carries fingerprints and sockets. So the MUST, written "Before signing Terms", reaches the Terms act's own few text fields, and the words it binds were signed as a Text act, under rule 6's first sentence only (the MUST on plain text, not on bidirectional controls). Whether the MUST reaches the Text act whose header block says it is the words of Terms (the tool writes the header first, so a client knows), or the text an act finds (the frame, §4), is a choice (question 2). Nothing in the part changes a decision; the scenario (6.9, 4) is marked with the seam.
2. **Rule 4's "only".** Draft 11 said the format is "the only case where an unknown cMIP does not make an act unknown" (Envelopes rule 32, "The one exception"), a claim across every layer. The frame's reader rule 4 gives unchecked only for answers that depend on the lacking cMIP, so the exception follows by logic for any task whose output no answer depends on; the part says that of the text format and does not say "only". Whether Envelopes' part keeps its rule 32 is Envelopes' (question 4).
3. **"Statement", twice.** The frame bolds **statement** as a header line (§7) and uses "Statements" for Agreements' acts (§4) undefined; draft 26's Statement is an act type. Writing rule 6 ran into it: "the acts made within an agreement" is written, not "Statements". For Agreements' part and the closing pass; not Text's.
4. **The stranger's five least understood** (below): one of Text's rewritten (the fork sentence), one of draft 11's words kept (rule 1's private act, now with the frame's pointer), one of the frame's (§7, "Text first": "names no act that comes after it" against "states the lines that act will carry"), one of the floor's (draft 11's "any run of hidden characters between two digits", whose reach beside "a character between two digits" the stranger could not tell), one a marker (fixed). Rewording the floor's or the frame's sentence could change what it decides: listed (question 7).
5. **Lines that may be included commentary** (his, 11 December; placed by I3 and the closing pass, not here): rule 5's "These are client warnings, not validity rules: text in every script, mixed as people need, stays valid" and its zero-width joiner sentence; rule 2's "so users never see a rejection for invisible reasons"; rule 4's "the text itself is always understood"; the task's "Plain display is always the fallback". Listed for the pass that places the mark; nothing marked here.

## For the codemeister

1. No byte changed: no code, vector or key was touched; the hashes below are of a document.
2. `core/src/text.rs`, `check_act`, allows a Text act one `objects` entry (rule 14's two cases, F334), its comments naming Agreements rule 58, a grant key and a collective; under the part any `objects` on a Text act is invalid. `core/vectors/README.md`'s Text row (35 cases) holds cases on both cases ("a collective's text naming its own decision, valid"; "a grant key's text naming its grant"; "unknown while not held"). List and change nothing until the part is read.
3. The error type's words, "not a text act in its format", already match the frame's "not a Text act"; the check's "unknown" for a Text-only verifier before one object (the README, "What the Python check judges") has no case left under the part.
4. The pinned Unicode version, 17.0 (`PINNED_UNICODE_VERSION`), and `TextError`'s rules 7 to 12 match the part; rule 13's lowest-numbered rule is what `text_rule` returns.
5. `Spec::mir_file_hash` was run from a throwaway crate in the session's scratchpad depending on `core/` by path; it gives I2's tagged hash for I2's text at e92c7ab7 (`988c5b31…`), then the hash below for this one.

## For the header

Text's acts carry no header line (the frame, §7); the part says so in §1 and §3. The type's name for C3 is "Text act", so a Text act on a list is written `Text, Text act` (the part, §3; DubWeb's stand-in `Text, text` changes). The least form's item 6, "no tab, no space at the end of a line", is rules 9 and 10, named after rule 13. The words' header being lines of the text's canonical text, no header line can end in a space or hold a tab, and `to come` and `none` are canonical as written.

## For the Dubsar Suite

1. **DubLaw T1** (the Text act's form and id; a specification as a Text act): the part's §3; the frame's §2 for the specification, its fields Development's.
2. **DubPay T1** (a Text act named by its act id, read as signed): the part's §3 and the frame's §2; nothing new.
3. **DubWeb 18**: the type's name `Text, Text act`; a header's block sits in the first lines of the text (the frame, §7, the least form); a Text act still carries `refs` (rule 14; waits on Envelopes).
4. **Chained texts** (a co-written document, a thread in one order) are a cMIP's by a companion act that names the texts: the companion, 6.3; no rule of the core.
5. **"Plain text" for client builders**, and what a rendering may do beyond showing characters (F1, F5): a Dubsar document, as the lead answered; the part defines neither.
6. **A text format**'s declaration of its markup and of which hidden characters end a block: the task's bound (§5) is what a format's text declares against.

## What needs a choice

For the MOR lead, one batch, each with the scribe's lean and the principle line it rests on.

1. **Rule 6's acts.** Draft 11's "agreements, terms and grants" is written "Terms and the acts made within an agreement" (the frame's §4 words for an agreement), and "terms, a grant or a clone" is written "Terms", marked to check. Lean: as written. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
2. **Rule 6's reach** (flaw 1). Whether the bidirectional-control MUST applies when signing a Text act whose header holds a block of an act of Agreements (text first: the tool knows what the text is for), or when signing any act, to the text its route finds (the frame, §4). Lean: the first, since the words a person reads to decide are in the Text act and its header says what it is for; it changes what rule 6 decides, so it is written only on his or the lead's word. Principle: "what is needed in order to decide must have the human translation of the bytes". This one may be his: it decides what the core protects at signing.
3. **The client-conformance mark on rules 2 to 5.** Draft 11 marks rule 6 only. Rule 2 is the composing client's (the signer's own); rules 3 to 5 bind every client and no verifier checks them. Lean: mark rule 2 at the next pass, as I1 marked Identity's rule 3; leave 3 to 5 as draft 11 has them, the frame's mark being for "a rule that only the signer's own client can honour". Principle: "please, use my language" (the frame's own definition of the mark).
4. **"The only case"** (flaw 2). Lean: not in Text's part; the frame's reader rule 4 covers it by logic. Principle: "Are you creating rules for exceptions that are covered by logic?"
5. **The task's question and trust column.** Draft 11 gives the text format neither its one question nor whom it makes you trust; the part writes "How is this text displayed?" and "the text format named, for how the text looks and for nothing it says". Lean: keep, as the frame's table form asks of every task. Principle: "Only the sockets matter, and all that goes with it in terms of answers and format".
6. **"Relying" in rule 1.** "They MUST before relying on it" is draft 11's plain word; "relying" is now Agreements' (I3). Lean: keep the plain word, with the frame's pointer added; or "before counting it" at a later pass. Principle: "please, use my language".
7. **The stranger's three** (flaw 4): the frame's "Text first" sentence, the floor's "any run of hidden characters", and rule 1's private act. Lean: leave all three, each being a rule's wording and a rewording a change. Principle: "please, use my language".
8. **Two words that are not his**: **text format** (for draft 11's "Format", since the frame uses "format" for an act's byte form) and **floor** (draft 11's and Development's word). Lean: keep both. Principle: "core speaks core".

**Only Nobody, allegedly, can answer**, set apart, no lean: none. Question 2 is marked as one that may be his.

## The check

Script: `check.py` in the session's scratchpad, run on `docs/mir/` as committed at 3b7ae5ba, 99 tests, all pass:

- every rule of draft 11, 1 to 14, written in the part by its number, and each a row of the companion's 6.5;
- forbidden words, whole words, case ignored, 0 in the part: "grant", "collective", "decision", "clone", "time", "clock", "MICS", "keeper", "stake", "pending", "void", "disputed", "scoped"; "version" only of Unicode (7); "unknown" once, as draft 11's quoted word;
- no word defined twice across the frame, Identity's part and this one: the part's 7 new bold terms (text field, text format, pinned Unicode version, bidirectional controls, space characters, noncharacters, floor) are bold in neither;
- every answer word of the part's §2 in the frame's §5 list (invalid, not a Text act, valid, unchecked, shown, fork); "dissolved", "met", "settled", "disputed", "relied on" absent;
- every quotation of him in the companion's section (10) word for word in the ledger or the principles, typos and apostrophes kept;
- nothing forbidden in `MIR.md` or the companion: no onion, URL, address or secret; no 64-character hash literal; no at-sign in the part or its companion section; no line ends in a space; no tab;
- only `docs/mir/` touched since e92c7ab7; Identity's part byte for byte as at e92c7ab7; the frame 163 lines before and after, changed on four lines only (§2, §4, §5, §6's table); no "waits on Text" left;
- the part's six sections in the frame's shape; task 4 in its table; the ten scenarios walked in 6.9.

**The standing check**, every bold term and answer word read against his "please, use my language" and "core speaks core": the part's new bold terms are draft 11's words (5) and two qualified or taken from draft 11's reasoning and Development's table (text format, floor); the human words used as core terms are "plain text", "lookalike characters", "markup", "floor", "warning", "media", "relying" (the companion, 6.7).

**The stranger**, a fresh Opus 5.5 given `MIR.md` alone (the frame, Identity's part, Text's part), that had seen neither draft 11, nor the ledger, nor the prompt:

1. What a Text act is and who can read it, in five sentences: an act of Text, type 0, whose payload carries one canonical text and optionally a text format; an everyday act of its signer, carrying `signer`, `binding`, `prev`, optionally `to`, `refs`, `hint` and `for`, invalid with `acks` or `objects`; a plain message every client can read, since every client implements Text; public or private as any act, a private one read by its recipients; whoever can open it reads the words as plain text, whatever its format (rules 3 and 4). As the part means it.
2. What makes a text canonical: rules 7 to 12, each named rightly; the empty string and bidirectional controls canonical; a text that is not: invalid, for every text field of every act, whatever else the verifier cannot read, the lowest-numbered rule named (rule 13). As the part means it.
3. What a text format may hide: only its own declared markup, never the floor (its list given whole), never adding text, keeping the order, hiding nothing by styling; conformance, no verifier checks. As the part means it.
4. How an act of another layer reaches its text: the frame's §4, directly or through an act it names, each layer's route in its part; not valid where the route reaches no text, unchecked through an act not held; the header's C4. As the frame means it.
5. Least understood: the part's fork sentence (fixed: Text says nothing of two Text acts naming one `prev`; the sequence is Identity's); rule 1's private act (the frame's pointer added; the word kept, question 7); the frame's "Text first" sentence (question 7); the floor's "any run of hidden characters between two digits" (question 7); rule 6's "to check: the report" (fixed: the marker now reads "to check", the head naming `report.md`).

Asked whether anything in the part told a client to fetch, embed, follow or run anything: no; it named the two places that come near without saying (the text format's "such as emphasis or links"; `refs`' "web resources"), as F1 and F2 do.

## The counts

- Draft 11: 175 lines, 3,591 words. The part: 112 lines, 2,500 words.
- `MIR.md`: 933 lines, 21,760 words (I2: 820, 19,264); the frame 163 lines, 5,511 words (I2: 163, 5,515: the four lines, 4 words fewer); Identity's part 658 lines, 13,749 words, unchanged; the part 112 lines, 2,500 words.
- `MIR-companion.md`: 592 lines, 19,544 words (I2: 447, 14,453).
- Bold terms new in the part: 7; the task's number: 4.
- Removed: 7 things on his lines; "time" 4, read; words given in the list's words: 6 (valid, invalid, not a Text act, unchecked, "not unchecked", "makes nothing unchecked") and 1 given as "none of this part's" (fork); stopped 0; the frame's four: 3 confirmed, 1 corrected; citations to change: 5 (draft 26 3, Money 15 1, DubWeb 1); citations before I3: 0; flaws: 5; questions: 8, none set apart for him alone, 1 marked as possibly his.

## The hashes

Of `docs/mir/MIR.md` at this pass's last edit of it (3b7ae5ba; no later commit changes it), computed last:

- tagged, by `Spec::mir_file_hash`: `3b0ed0d32100d201aaca4d02da0f2678c619d021fa5750612014e2f92c93921c`
- plain, by `sha256sum`: `e2951bbcb05cc975fe2572d0ec28384bd6d4d538acab5353b9d55f6075d01bf7`
