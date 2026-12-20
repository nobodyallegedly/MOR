# The rewrite: Text (the writing session's report)

*A record of work, the writing session's. Nothing in it is a decision. The chapter is in `docs/mir/next/MIR.md`, after Identity; its companion section is §5 of `docs/mir/next/MIR-companion.md`; the two compares are `compare-text.md` and `compare-text-2.md`; the stranger's answers are `stranger-text.md`. The ledger (`docs/decisions.md`) is the only record of what Nobody, allegedly, decided.*

## In plain words

Text was written again from the start, after the frame and Identity, by a session that had not seen the current Text chapter or any draft in `spec/`, from five things: the new frame and Identity, the ledger's decisions, the canonical-text checks in the code, the fourteen rule numbers with their titles kept as data, and the two findings that record where the canonical form came from. Then a fresh session that had read the current chapter set the two side by side and described, without quoting, every rule and sentence the current chapter holds that the new one lacked or decided differently. Where no decision had dropped it, it went back in, written fresh from that description and its data lists; where the first draft had changed a rule's strength or answer with no decision behind it, the current chapter's stood. A second fresh session compared again; a stranger read the frame, Identity and Text alone and answered five questions; a script checked the text. No one decided anything: what the ledger left silent is listed below, and what would change a rule without a decision was stopped at and is named.

The chapter is short where the frame already speaks. The frame says that every text string in an act is canonical and what the answer is when one is not; Text says what canonical means, character rule by character rule, what the verifier does when it opens an act, what a Text act carries, and what a client owes a person: plain text always, a text it can show before anything is signed, warnings that are warnings and not rules, and a format that may hide its own markup and nothing of the words, with a floor of characters no format ever hides.

## What the chapter holds

- **§1 Purpose.** What Text gives: every act its words; the core's one native media; what the part states; that a Text act is a message every client reads whatever cMIPs two clients use; that an act of Text is checked by this part, Identity's and the frame alone; that no format of Text lists `text`.
- **§2 Definitions.** Canonical text; text (of a Text act); text format; plain text; bidirectional controls; warning. Nothing the frame or Identity defines.
- **§3 The data each act carries.** The one type, an everyday act signed with the signing key; no chain, no hash and no tag of Text's own, and no fork of Text's; the header as part of the text where a text carries one; the kind line's form; one included commentary (no core field for a language, a title or a format's mark); type 0's payload, key 0 the text and key 1 the format, the socket of task 4; the text may be empty.
- **§4 The validity rules.** Fourteen, under their numbers: 1 and 2 on every text string; 3 to 6 on what a client shows; 7 to 13 the canonical form and the pinned tables; 14 the Text act. Six carry a client-conformance part, each saying that no verifier can check it.
- **§5 The task.** Task 4 through key 1: its question, what it accepts (every canonical text) and produces (what a client shows, within the bound); the socket empty asks nothing; what a format may hide (its declared markup, in declared positions), what it never adds, byte order, no hiding by styling; the floor; showing instead of refusing; the client's check of what a format shows.
- **§6 Open technical parameters.** The fingerprint of the part, fixed at the freeze; no length bound of Text's own.

## Rules by number

| rule | title | what the verifier does, or the client | client conformance |
| --- | --- | --- | --- |
| 1 | Every text field is canonical | checks every text string of the inside at opening, keys and tag contents included, as the bytes stand, never normalizing; the answer is the frame's | no |
| 2 | The client normalizes for the user | the client's steps, in order, before signing; tells the person what visible thing it removed | yes, whole |
| 3 | Plain text, always | every client can show every text as plain text, and does when asked; showing accepts nothing | yes, whole |
| 4 | A text format the client lacks still shows its text | a format the verifier lacks makes nothing unchecked; the Text act is checked by rules 1 and 14; the client shows plain text and does not show the act as not valid or unchecked for want of the format | in part |
| 5 | Warnings, not rules | the verifier refuses under rules 7 to 12 and no other character rule; the client's warning list; never the joiners for their presence alone; a warning makes nothing not valid | in part |
| 6 | What you sign is what you saw | the whole text shown as plain text before a Text act, or any act that reaches one, is signed; by default for acts of Agreements; the bidirectional controls shown as visible marks before Terms are signed; the text shown is the string carried | yes, whole |
| 7 | UTF-8 | no U+FEFF anywhere | no |
| 8 | One line break | U+000A alone; no U+000D, U+2028, U+2029 | no |
| 9 | No control characters | U+0000 to U+001F but U+000A, and U+007F to U+009F, refused; fixed ranges | no |
| 10 | No trailing spaces or line break | the fixed space list; none before U+000A or at the end; no final U+000A; U+200B not a space | no |
| 11 | No noncharacters | the 66 | no |
| 12 | NFC | equal to its own normalization under the pinned tables; unassigned code points stand | no |
| 13 | Exactly, with the pinned tables | 17.0.0 and no other; a verifier that names the rule broken names the lowest, found in numbered order | no |
| 14 | What a Text act carries | type 0, else not a Text act; signature and sequence per the frame and Identity; the payload's two keys, else not a Text act; no `objects`, else invalid; valid when it passes; the format asked apart | no |

## Where the ledger is silent

Written from the code, the findings or the current chapter's data, with no decision of the ledger behind the sentence:

1. The whole of task 4's bound: every canonical text accepted; declared markup in declared positions; the floor with its categories and code points; block-ending markup; showing instead of refusing; byte order; no hiding by styling; the client's check. The current chapter's, restored because no decision dropped it.
2. Rule 5's warning list: the three marks, the general category Cf and the two properties, the lookalikes. The current chapter's; F21 and F22 give only the zero-width space, the bidirectional marks and controls, the lookalikes and the two joiners.
3. Rule 2's steps, their order and the SHOULD; what a tab becomes (spaces, how many not said). The current chapter's.
4. Rule 6's visible marks for the bidirectional controls before Terms are signed or assented to. The current chapter's.
5. Rule 13's "names the lowest-numbered" as what a verifier that names one does. The current chapter's; the code's order.
6. "The text MAY be empty." The code's (the empty string is canonical; the format wants a text string of any length).
7. The sentence that the header, where a text carries one, is part of the text and read by no verifier. From the frame's §7 and the ledger's "text first" entries; stated here so that a builder does not take the header for a field.
8. The included commentary on a language, a title and a format's mark having no core field. From "No title in the header" and F22's "no language tags"; placed where a builder might add the field.
9. §6, no length bound of Text's own. F22's "no length limit" and the frame's §3.
10. The purpose's "the core's one native media" and "a message every client reads whatever cMIPs the two clients use". The current chapter's purpose, restored.

## Stops

Named, not decided; nothing changed for them:

1. **The answer word for a non-canonical text string.** The current Text chapter says invalid; the new frame (§3, Text in an act) says not an act, and Text is written under the frame's answers, so the chapter hands the answer to the frame. The first compare found no decision for the change; it is the frame's, made at the frame's rewrite, and four citations in the other chapters (Envelopes 1096 and 1218; Development 2032 and 2165), the vectors' expected answers and the code's comments still say invalid. Not Text's to change either way.
2. **The code's `check_act` against the chapter.** The code accepts one entry of `objects` on a Text act, the leftover of a grantee's pointer to its grant and a member's to a collective's decision, both gone by decision ("Only agreements are acted for; one field, `for`", 1 and 2 December; "Six layers; the collective is gone from Identity", 10 December); the current chapter, written after those decisions, says a Text act carries no `objects` and one carrying it is invalid, and the new chapter says the same. The code also refuses `acks` by its own check, where the new frame makes key 7 not written and the shape refuses it first. No byte moves in this stint; the code's comments cite the old rule numbers throughout.
3. **Rule 4 against the frame's §5 and §6.** The frame says a verifier that lacks a cMIP an act names answers unchecked for every question that cMIP answers; the current chapter, restored, says a text format the verifier lacks is lacking for no rule of Text and makes nothing unchecked. The first draft had followed the frame (unchecked for task 4 alone); the compare found no decision for the change, and the current rule stood. The two read together only if task 4 asks no question a verifier answers; the chapter says that no answer of this part rests on the format, and no more.

## The two compares

**The first compare** (`compare-text.md`, by a fresh session on the first draft): 14 rules found under their numbers, 7 with the same decision and 7 with a difference, none missing; 15 sentences outside the rules missing with no decision found, 8 of them task 4's bound; 6 of 6 code checks found in a rule, with the three disagreements of `check_act` (`acks`; the one `objects` entry; invalid against not a Text act); 19 citations, 17 landing, 2 not (the two "Text, §4.1"). Of the 7 with a difference, 5 were the first draft's own (rule 2's MUST and missing steps, rule 4's unchecked for task 4, rule 5's MAY and open list, rule 6's missing visible marks, rule 13's mandatory report and rule 14's one `objects` entry), restored to the current chapter's decision from the compare's description and its data lists (its section F); 2 are the frame's word, not an act, for a non-canonical text (rules 1 and 13; stop 1). Everything marked missing with no decision went back in but the opening line's citation conventions, which the new MIR's chapters do not carry, and the reasons, which "His reading of the nineteen sentences; the MIR is to be dry specs" (12 and 14 December) moves here and to the companion.

**The second compare** (`compare-text-2.md`, by another fresh session on the restored chapter): 7 rules the same, 7 with a difference, none missing; the floor complete, all twelve items, every code point and every condition; 2 sentences outside the rules still missing (the citation conventions; "text field" used undefined); 2 code checks stated differently (`acks`; one `objects` entry) and one detail not stated (the byte offset the code reports); 18 citations by the grep, 16 landing, 4 of them with the frame's new answer word, 2 not landing (§4.1). Of the differences it marked with no decision found, three were fixed, needing no choice: rule 4 named "not valid" as the Text act's answer, a word rules 1 and 14 never give, and now answers "as it would with the format held"; rule 5's lookalikes had gained a condition and now read as the current chapter decides, letters from different scripts, no condition; "text field" is defined in §2. Its section F named eleven clauses reading as reasons or examples: four were cut (the "so that" at canonical text, the gloss at the bidirectional controls, the reason after the colon in rule 2, the clause in rule 13), and the rest stand as data or as the current chapter's own sentences restored (the purpose's two sentences, the tab and U+0085 named in rule 9, U+200B in rule 10, the unassigned code point in rule 12, the three stylings).

**What remains different, each with why:**

1. The answer for a non-canonical text string, not an act against the current chapter's invalid: the frame's (stop 1).
2. Rule 6's default, acts of Agreements against the current chapter's Terms and Statements: the same unless Agreements defines another act a person signs, which Agreements' rewrite will show (question 5).
3. The opening italic line with its citation conventions: the new MIR's chapters open with none, Identity's included.
4. The code's `check_act` against both chapters on `objects` and `acks`, and the byte offset the code reports and neither chapter states: the code's (stop 2).
5. The reasons and the one history line (draft numbers), moved to the companion under the dry-specs entry.

## Citations from other chapters

Searched in the current `docs/mir/MIR.md` for "Text, rule", "Text, §", "Text's rule" and "Text rule", the current Text chapter's own lines excluded (both compares, sections D).

- **Land, same answer** (12): Envelopes 1059, 1065 (rule 1), 1312 (rules 3 and 4, plain text and nothing unchecked); Money 1342, 1352 (rule 14); Agreements 1618, 1628 and 1886 (rule 14); Development 2006, 2012 (rule 14), 2085 (rule 1), 2173 (rule 6); and, outside the pattern, Development 2129 (task 4).
- **Land, the frame's answer word** (4): Envelopes 1096 and 1218, Development 2032 and 2165 cite rule 1 with invalid; the new frame and the chapter give not an act (stop 1). Each chapter's rewrite brings its own citation to the frame's word.
- **Do not land** (2): the current frame's line 71 and Development's 2117 cite "Text, §4.1"; the new chapter has no numbered subsections, canonical text being its §2 definition and rules 7 to 13; the new frame already writes "(Text)" in that place (question 8).
- **In the code and the vectors** (first compare, D): the error messages of `text.rs` land on rules 7 to 12; the `nfc` comment cites rule 6 for normalization (rule 2 under both numberings); `chain.rs`, the collective tests, the two READMEs and the verdicts cite rule 14 for the one `objects` entry and for `acks`, which neither chapter now has; the vectors' expected answers say invalid where the frame says not an act. None touched: no byte moves, and the suite is rewritten for the MIR.
- **Identity's report left for Text**: its citations at Text 970, 971 and 973 of Identity's §4.2 and §4.6 are gone with the current chapter's lines; the new chapter cites Identity by rule 7 and §2, both landing.

## The stranger's five answers

A fresh session given the new frame, Identity and Text alone (`stranger-text.md`, on the chapter at 187a827; the text has since gained the rewordings named under "The two compares").

1. **Canonical text, in five sentences.** Right in every sentence: rules 7 to 12 from the bytes alone under the pinned tables, the same for every verifier; the fixed lists read from no table; the empty string canonical; checked as signed, never normalized; an act carrying one that is not canonical is not an act, by the frame.
2. **A Text act whose format it lacks.** Right: the verifier checks everything it would with the format held, asks nothing of task 4, and answers by rules 1 and 14; the client shows plain text with the header as part of it, warns under rule 5, and never shows the act as not valid or unchecked for want of the format. It noticed, rightly, that rule 4 names only valid and not valid where the frame's other words still apply for other causes, that the text does not say whether the answer names the lacking format, and the tension with the frame's unchecked for every question a lacked cMIP answers (stop 3; question 2).
3. **What rule 6 obliges a client to do.** Right, in six steps: able to show the whole text as plain text before a Text act or any act that reaches one is signed; by default for acts of Agreements; the bidirectional controls as visible marks before Terms; the string as carried and no other; nothing changed between showing and signing; normalization before showing (its own inference, right). It noted that the escape's form and "assents" are not given in the text; neither is in the ledger (question 13).
4. **Verifier against client.** Right: the verifier checks 1, the first part of 4, the first sentence of 5, and 7 to 14; the client follows 2, 3, the client parts of 4 and 5, and 6. It noticed that task 4's client-conformance line belongs to no numbered rule, which is so, the task section being its place as in Identity's §5.
5. **The five sentences it understood least.** Rule 4's "valid or not valid" (reworded); task 4's "makes nothing unchecked" against the frame (stop 3); rule 6's escape in a plain view that adds nothing (reworded); the floor's "between two digits", its "run of hidden characters" among what is never hidden, and "an amount" undefined (the run reworded; the two others are the current chapter's data, question 14); rule 13's optional naming, and rule 7 against the frame's encoding, which refuses bad UTF-8 before any text is read (so it is, and rule 7 says so: its own refusal is U+FEFF).

## The check

By script (`docs/mir/next/check-text.py`, the session's, run from the repository root on the chapter as pushed): no line of `docs/mir/next/MIR.md` ends in a space; "clock", "time", "MICS" and "MIP" as a word appear nowhere in the chapter ("cMIP" is not "MIP"); no hexadecimal string of 40 or more characters, no onion address, no port, no address, no at-sign, no human-form string, and no token of any git author's name in the chapter; only files under `docs/mir/next/` differ from main at 3fd4a10c; 201 bold terms across the frame, Identity and Text, 197 bolded once, the four bolded twice being the frame's own ("act", "shown", "fork") and his label "Included commentary"; the frame's and Identity's lines, 1 to 621, unchanged byte for byte against main. The chapter's seventeen bold terms are each defined once, none the frame or Identity defines. The companion's Text section ends no line in a space. No file the prompt forbade was opened or shown by any tool result.

## Questions for the MOR lead

One batch. Each with the session's lean and the line of `docs/lead/principles.md`, or of the ground, that settles it; what only he can answer is set apart at the end, with no lean.

1. **The answer word for a non-canonical text string** (stop 1). Lean: the frame's word, not an act, stands for Text, and each chapter's rewrite brings its own citations to it; the vectors' expected answers follow when the freeze suite is rewritten for the MIR. Principle: the ground's "Text is written in the frame's words and under its answers"; the frame was approved first.
2. **Rule 4 and the frame's unchecked** (stop 3). Lean: read together, task 4 asks nothing a verifier answers, so a lacked format leaves nothing unchecked; one clause saying so belongs in whichever text the lead chooses, and Text already says that no answer of this part rests on the format. Principle: "Whatever the verifier can do alone is always best."
3. **The code's `check_act`** (stop 2). Lean: the code follows the text at the suite's rewrite: no `objects` on a Text act, `acks` refused by the shape, the comments' rule numbers brought to the chapter's; nothing of it is a byte. Principle: the repository's rule that the freeze test suite is the specification of what to test, and the ground's "no byte moves".
4. **The floor's categories and the pinned version.** The floor names general categories (L, N, M, Sc, Sm), which are read from Unicode tables, where rules 7 to 11 are written without them; the chapter does not say which version's tables, and the current chapter's data gives none. Lean: the pinned version, one clause at the floor. Principle: his "Every verifier checks identical things. For one major reason, identity is universal like text."
5. **Rule 6's default.** F22 says agreements, terms and grants; the current chapter says Terms and the Statements made within an agreement; the chapter says acts of Agreements. Lean: acts of Agreements, Agreements' rewrite naming its own; grants are gone. Principle: "Are you creating rules for exceptions that are covered by logic?"
6. **Rule 2's tab.** A tab becomes spaces; neither the current chapter nor the code says how many. Lean: the client's choice, nothing added. Principle: "simple rulebook becomes complicated if cMIP ends up in it."
7. **The data file's line on the header.** `text-data.md` says a Text act carries the common lines as the frame gives them; the frame says acts of Text carry none, the lines being the acts' that the text serves. Lean: the frame's reading; the chapter says the header is part of the text and read by no verifier. Principle: each stint touches its own text; the frame is merged.
8. **The two dangling "Text, §4.1" citations** (the current frame's line 71, Development's 2117). Lean: nothing for Text; the new frame already writes "(Text)" in that place, and Development's rewrite fixes its own. Principle: each stint touches its own text.
9. **The code's comment at `nfc`** cites Text rule 6 for normalization, which is rule 2 under both numberings. Lean: a comment, fixed with the code at the suite's rewrite. Principle: "no byte moves".

Only he can answer:

10. Whether the floor, a long list of client rules on what a format may hide, stays in the core's Text at all, or becomes a cMIP's, the core keeping only "a format hides its own markup and adds nothing" (F22's sentence). The chapter keeps it whole, as the current chapter has it and no decision dropped it.
11. Whether a client is to warn of every character of general category Cf or with the property Default_Ignorable_Code_Point, as the current chapter has it and the chapter keeps, or only of the zero-width space and the bidirectional marks and controls, as F22 records.
12. Whether the review's optional rule, at most one empty line in a row, is wanted; F22 left it open to him, and the chapter does not have it.
13. What the visible mark for a bidirectional control looks like, and whether "assents to Terms" is Agreements' word to define; the current chapter gives neither, nor does the ledger.
14. Whether the floor's "between two digits" means immediately between, and what "an amount" is there; both are the current chapter's data, kept as they were.

## The counts

| what | count |
| --- | --- |
| lines of the chapter | 90 |
| words of the chapter | 2,509 |
| rules | 14, all written, none not written |
| MUST | 21 |
| MUST NOT | 6 |
| SHOULD | 4 |
| MAY | 4 |
| bold terms defined in the chapter | 17 |
| rules with a client-conformance part | 6 (2, 3, 4, 5, 6, and task 4's line) |
| stated costs | 0 |
| included commentary | 1 |
| "(open: the lead)" marks left | 0 |
| stops named | 3 |
| questions | 14, five of them his alone |

## The hash

sha256 of `docs/mir/next/MIR.md`, the frame, Identity and Text, taken last:

fb5c7763c2b2d133c0e90076fcb76e34370757f73dee32dcf8f05d39ee0895a9
