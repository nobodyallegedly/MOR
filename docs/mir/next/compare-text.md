*A comparison of the current Text chapter (`docs/mir/MIR.md`, lines 946 to 1056) with the new one (`docs/mir/next/MIR.md`, from `# Text` to the end), by a fresh comparison session. It describes the current chapter and never quotes it. A record of work, not a decision; nothing here proposes wording.*

Markings: (i) stated by the frame at §...; (ii) dropped by decision: <ledger heading, date>; (iii) missing, no decision found. "Added" marks what the new rule has that the current one lacks. Frame references are to the new frame (`docs/mir/next/MIR.md`, lines 1 to 262).

## A. Rules by number, 1 to 14

**Rule 1. Every text field is canonical.** Same number, same title.
- The current rule makes a non-canonical text field yield the answer *invalid*. The new rule hands the answer to the frame, and the frame gives *not an act* for an act carrying a non-canonical text string. Different answer word. (i) stated by the frame at §3, "Text in an act" (and §3, "Opening"), with the answer not an act; no decision found for the change from invalid.
- The current rule reaches text strings on the outside of an act as well as the inside. The new rule checks the inside and says the outside carries none. (i) the frame's outside table at §3, "The shape of an act", has no text-string field, so the outcome is the same.
- The current rule says that for a private act only key holders can check, and that they must before counting it. Not in the new rule. (i) stated by the frame at §3, "Opening" (the key is needed to open) and §3, "Public and private" (a private act held without its key is held in part and unchecked).
- The current rule says the check holds even for an act of a specification the verifier does not implement: such an act with a non-canonical string is refused, not left unchecked. Not in the new rule. (i) stated by the frame at §3, "Opening" and "Text in an act", which apply to every act whatever its specification (the answer there being not an act).
- Added: the verifier checks at opening, in rule 13's order, as the bytes stand; it must not normalize, trim or otherwise change a string before or instead of checking; map keys and tag contents are named.

**Rule 2. The client normalizes for the user.** Same number, same title.
- The current rule is a SHOULD; the new rule is a MUST (the client must make every string canonical before signing). Different strength. (iii) missing, no decision found.
- The current rule lists the client's steps: line breaks converted to LF, NFC applied, trailing spaces and a final line break removed, the byte order mark removed, each tab replaced by spaces, other control characters and noncharacters removed. The new rule names NFC and otherwise says only that no string breaking rules 7 to 11 is written; the tab-to-spaces step and the other concrete conversions are absent. (iii) missing, no decision found.
- The current rule requires the client to tell the user when it removed something visible. Absent. (iii) missing, no decision found.
- The current rule states its purpose: that a user never meets a refusal caused by characters they cannot see. The new rule's sentence that a client must not leave canonicalization to a person covers part of this; the telling-the-user part is not covered. Counted with the item above.
- Added: no verifier can check it; a verifier never normalizes; the client must not leave the work to the person.

**Rule 3. Plain text, always.** Same number, same title. Same decision: the client must be able to display any Text act as plain text whatever its format.
- Added: marked client conformance (the current rule is not marked); the client must show it so when asked; showing a text accepts nothing, and nothing is signed, relied on or counted because it was shown; no verifier can check it; the clause on whether or not the client implements the format.

**Rule 4. A text format the client lacks still shows its text.** Same number, same title.
- The current rule says a format the verifier does not implement is lacking for no rule of Text and makes nothing unchecked, because the text itself is always understood. The new rule has the verifier answer *unchecked* for task 4, naming the format, while the Text act is valid or not by rules 1 and 14. Decided differently. (i) the new frame states the unchecked answer for a cMIP not held at §5 ("unchecked", the last sentence) and §6 (the default paragraph's last sentence); no decision found for the change from the current rule's outcome.
- Added: the client must say beside the text that the format is not implemented, naming it by fingerprint; it must not show the Text act as not valid, or as unchecked, for want of the format (a tension worth noting with the verifier's unchecked answer for task 4); no verifier can check the client part; marked client conformance.

**Rule 5. Warnings, not rules.** Same number, same title.
- The current rule has the client SHOULD warn about lookalike characters across scripts. The new rule makes this a MAY. Different strength. (iii) missing, no decision found.
- The current rule gives a fixed list of what to warn about: the zero-width space, the three bidirectional marks by code point, and every character of the pinned version whose general category is format (Cf) or that carries the Bidi_Control or Default_Ignorable_Code_Point property. The new rule names the zero-width space and "a bidirectional mark or control", and leaves the code point list open for the lead. The Cf / Bidi_Control / Default_Ignorable set and the three mark code points are absent. (iii) missing, no decision found.
- The current rule gives the reason the warnings are not validity rules: text in every script, mixed as people need, stays valid. The reason is absent; the new rule's first sentence (a verifier refuses only under rules 7 to 12) gives the same outcome. Outcome kept; the reason is (iii) missing, no decision found.
- The current rule says the zero-width joiner and non-joiner are never warned about for their presence alone, giving as the reason that emoji sequences and several scripts need them. The new rule makes it a SHOULD NOT and gives no reason. Different strength ("never" against SHOULD NOT), and the reason is gone. (iii) missing, no decision found.
- Added: marked client conformance; a verifier refuses under rules 7 to 12 and no other character rule; a client must not treat a text as not valid for a warning; no verifier can check it.

**Rule 6. What you sign is what you saw.** Same number, same title.
- The current rule: before any act is signed, the client must be able to show all its text, character by character, as plain text. The new rule turns this into two cases, a Text act's own text, and for any other act the text of the Text act it reaches. Same in substance, reworded; see (ii) below for the ledger item on the rewording.
- The current rule's SHOULD-show-by-default covers Terms and the Statements made within an agreement. The new rule's covers acts of Agreements. Same in substance.
- The current rule requires, before a user signs or assents to Terms, that every character changing the direction of display be shown as a visible mark, so that no clause can be read in an order other than the one signed. Absent from the new chapter. (iii) missing, no decision found. The ledger's **His reading of the nineteen sentences; the MIR is to be dry specs** (12 and 14 December), item 5, records that he found Text rule 6 could be cleaner and accepted the lead's rewording without jargon; that is a rewording, not a drop.
- The current rule's note for implementers says which characters these are (the bidirectional controls of the definitions), that they are shown as an escape in the plain view, and that this applies to the words reached by the Terms' route (Agreements, 5.2.2). Absent. (iii) missing, no decision found.
- The current rule ends with a one-line restatement of its title and a statement that no verifier can check it. The no-verifier statement is kept; the restatement is not (it is the title).
- Added: the text shown is exactly the string carried, as its bytes stand; a client must not change a string between showing and signing, or signing what points to it; pointer to task 4 for what a format may hide.

**Rule 7. UTF-8.** Same number, same title. Same decision: valid UTF-8, and the byte order mark never appears anywhere. Added: UTF-8 validity read from the frame's encoding; the verifier's MUST-refuse wording.

**Rule 8. One line break.** Same number, same title. Same decision: LF alone; CR, U+2028 and U+2029 never appear.

**Rule 9. No control characters.** Same number, same title. Same decision: the same two ranges, LF excepted, tab included. Added: U+0085 named explicitly; the ranges said to be fixed and read from no Unicode table.

**Rule 10. No trailing spaces or line break.** Same number, same title. Same decision and the same fixed list of space characters, fixed independently of Unicode. Added: U+200B named as not a space of this rule; a string may begin with LF and may hold empty lines, several in a row.

**Rule 11. No noncharacters.** Same number, same title. Same decision: the 66 code points, the same ranges. Added: the 17 planes named.

**Rule 12. NFC.** Same number, same title. Same decision: NFC under the pinned tables, an unassigned code point standing as it is. Added: the definition of "in NFC" as equality, code point by code point, with its own normalization.

**Rule 13. Exactly, with the pinned tables.** Same number, same title.
- The current rule says a verifier that names the broken rule names the lowest-numbered one, making the naming itself optional. The new rule makes reporting mandatory: the first rule broken, checked in numbered order each over the whole string, which gives the same rule. Different strength (naming optional against MUST report). (iii) missing, no decision found for the change; added rather than lost.
- The current rule says the answer is invalid whichever rule is named. The new rule gives no answer word here; the answer is the frame's not an act (see rule 1). (i) stated by the frame at §3, "Text in an act", with a different word; no decision found.
- Added: the pinned version written as 17.0.0 inside the rule (the current chapter puts 17.0 in its definitions); a byte offset of the first offending character, none for rule 12.

**Rule 14. What a Text act carries.** Same number, same title.
- The current rule makes a Text act carrying `objects` *invalid*, stating that a Text act belongs to no chain but its signer's sequence. The new chapter allows `objects` of one entry (which chain it names left open for the lead) and makes more than one entry *not a Text act*. Two differences: one entry is now allowed, and the answer word for a departure changes from invalid to not a Text act. (iii) missing, no decision found. The ledger entries that bear on the subject point the other way: **Six layers; the collective is gone from Identity** (10 December) removes the collective, and **Only agreements are acted for; one field, `for`** (1 December) with **No one acts in a person's name** (1 and 2 December) removes the grant; those were the two cases the code's one-object exception served.
- The current rule enumerates what a Text act carries: on the outside, signer, binding, content key if public, `to` where addressed or answering; inside, `spec`, type 0, the signer's line fields, the payload, optional `refs` and `hint`; and `for` as any act may. The new rule is written as a verifier's check list and does not enumerate `to`, `refs`, `hint` or `for`. (i) stated by the frame at §3, "The shape of an act" (the outside and inside tables), §3, "The signer's line", and §4 (`refs`, `for`).
- Added: the verifier's checks in order (type 0; signature and sequence per the frame and Identity, rule 7; payload form; `objects` count); a Text act that passes is valid; the format is asked apart and the answer does not rest on it.

## B. Other sentences of the current chapter outside its numbered rules

**Opening italic line.** It names Text as layer 1, sets the citation conventions (bare §, the frame's and Identity's forms), says the rules keep draft 11's numbers and that rule 14 stands beside the act, and says other parts cite "Text, rule n". Layer 1: (i) stated by the frame at §2. Citation conventions and numbering note: (iii) missing, no decision found (an editorial line; the new chapter has none of its kind).

**§1 Purpose.**
- Text as the only native media of MOR. (iii) missing, no decision found.
- The reason for canonical text: one form for every text in every act, so the same words always give the same bytes and so the same hash. (iii) missing, no decision found. (The new definition says only that a string is canonical for every verifier or none.)
- The Text act as a plain message every client can read, so that whatever cMIPs two clients use, their users can always exchange text. (i) stated in part by the frame at §2 (every client implements Text); the interoperability purpose itself is not stated anywhere in the new chapter.
- Text hands one task to cMIPs, task 4. Present in the new purpose and §5.
- Text reads Identity for signers and the frame for encoding and act shape; a Text act is checked by Text's and Identity's rules; no rule needs an act of a layer above. Present in the new purpose (checked by Text, Identity and the frame, nothing else); the direction is (i) stated by the frame at §2.
- A Text act may carry `for`; Text reads nothing in it and answers shown, naming the agreement. (i) stated by the frame at §4, `for`.

**§2 Definitions.**
- Text field: every CBOR text string anywhere in an act, whatever specification defines it and whether the verifier implements it, all canonical. (i) stated by the frame at §3, "Text in an act" and "Opening".
- Canonical text: a string meeting rules 7 to 12. Present in the new definitions.
- Text format: a cMIP in the one socket, adding display meaning such as emphasis or links, the text staying readable as plain without it. Present; the "readable without it" part is carried by new rule 3. Added in the new definition: a format may add rules of its own to the text under it.
- Pinned Unicode version, 17.0. Present in new rule 13.
- Bidirectional controls: U+202A to U+202E and U+2066 to U+2069, characters that change visual order without changing bytes. (iii) missing, no decision found (the new rule 5 refers to bidirectional controls without defining them; the definition served the missing part of rule 6).

**§2 The answers** (what each frame word is said of in Text).
- Invalid: for a non-canonical text field, whatever else is unreadable; and for a Text act carrying `objects`; with the statement that the act itself shows each and no unheld act could make it count. The first is (i) stated by the frame at §3, "Text in an act", with the answer not an act instead; the second is covered under rule 14 (decided differently); the "act itself shows it" property is (i) stated by the frame at §5, invalid.
- Not a Text act: bytes under `TEXT` outside the format, either a type Text does not define or a payload not in form. The payload case is in new rule 14 and (i) the frame at §3, "Closed formats". The case of a type other than 0: new rule 14 checks that the type is 0 but names the outcome only for a departing payload or `objects`; (iii) missing, no decision found, for the explicit answer.
- Valid: a Text act in format, carrying what rule 14 allows, every text canonical, passing Identity's checks. Present in new rule 14.
- Unchecked: nothing of Text's own; a format not implemented is lacking for no rule; a Text act is unchecked only where Identity makes it so (binding act or chain not held, scheme not implemented). Decided differently in new rule 4 (see A, rule 4). The Identity cases are (i) stated by the frame at §3 and §5.
- Shown: a Text act carrying `for`, naming the agreement. (i) stated by the frame at §4, `for`.
- Fork: none of Text's, since a Text act is on no chain Text defines; two Text acts naming one `prev` are a sequence matter Identity checks. The general reading of forks and sequences is (i) stated by the frame at §3, "Fork", "Sequences" and "Chains"; Text's own statement that it has no fork is (iii) missing, no decision found, and no longer follows now that one entry of `objects` is allowed.

**§3 The data each act carries.**
- Encoding, formats, envelope, hashes and the human forms are in the frame. (i) stated by the frame at §3.
- Text uses no tag of its own. (iii) missing, no decision found.
- Every Text act names `TEXT` inside, the chapter's name computed from its own text, its value waiting for the frozen text. Present in new §6 and (i) the frame at §9.
- The types table (type 0, signing key, a sequence). Present in new §3, "One type" and the type heading.
- A Text act on a list is written `Text, Text act`. Present in new §3 conventions. It carries no header line: (i) stated by the frame at §7, "Header".
- A Text act is an everyday act of its signer, public or private as any act. Everyday act present in new §3; public or private (i) stated by the frame at §3, "Public and private".
- The CDDL of the payload (key 0 text, optional key 1 hash). Present as the new payload table.
- Strict decoding: closed map, field types, no other field. Present in new rule 14 and the payload table; (i) the frame at §3, "Closed formats".
- Bytes out of form, or a type other than 0, are not a Text act, and since every client implements Text every client answers so. The every-client part is (i) stated by the frame at §2; the type case as noted above.

**Sentences between rule 12 and rule 13.**
- The empty string is canonical. Present in the new definition and §3.
- Bidirectional controls are canonical text; the protection against their misuse is in display (rule 6), not in validity. The first half holds in substance by new rule 5's first sentence; the second half rests on the part of rule 6 that is missing (counted under rule 6).
- The lead-in naming the six rules: a canonical text is a sequence of Unicode characters encoded as a CBOR text string meeting rules 7 to 12. Present in the new definition.

**§5 The task handed to cMIPs.**
- Task 4 in the one numbering, asked through payload field 1; its question, what it accepts (a canonical text) and produces (a rendering within the bound). Present in new §5.
- A text format must accept every canonical text. (iii) missing, no decision found.
- A format may hide only its own markup, and only the characters its specification declares, in the positions it declares. The new §5 keeps "its own markup" but not that the markup and its positions are declared. (iii) missing, no decision found.
- The floor: a long fixed list of what no declaration can make hideable: letters, digits and combining marks (categories L, N, M); currency signs; a math sign next to a digit; the percent, per-mille and per-ten-thousand signs by code point; any character between two digits; plus and minus signs, with their dash-like variants by code point, directly before a digit or currency sign or directly after a digit; any run of hidden characters between two digits, except a block-ending line break; emphasis or code markup between digits; a full stop or comma before a digit; a bracket around an amount; a space or apostrophe between letters; question and exclamation marks. (iii) missing, no decision found. This is the largest single loss.
- A format's declaration says which of its hidden characters end a block. (iii) missing, no decision found.
- Where the floor forbids hiding a markup character, the format shows it as text instead of refusing the document. (iii) missing, no decision found.
- A format never adds text not in the bytes. Present in new §5 (MUST NOT add a character, word or line).
- The characters not hidden are shown in byte order. (iii) missing, no decision found.
- No styling (colour, size, position) may make a shown character invisible or unreadable. (iii) missing, no decision found.
- Plain display is always the fallback, and before signing the plain text is always available. Present in new §5 and new rules 3 and 6.
- A client-conformance clause: a client implementing a format checks its rendering against the bound; no verifier can. (iii) missing, no decision found.

**§6 Open technical parameters.**
- The `TEXT` specification name, from the chapter's own text, value at the freeze. Present in new §6.
- No length bound beyond the format's; relays set their own. Present in new §6 (homes added).

**Stated costs and included commentary.** The current chapter carries no passage marked as a stated cost and none marked as included commentary. Nothing of that kind needs restoring. The new chapter adds one included commentary (no core field for a language, a title or a format's mark: each lives in the text's own bytes under its format): added.

**Added elsewhere in the new chapter, with no counterpart in the current one:** the definitions of *text* (the payload's key 0 as the human form, read as a field only), *plain text* and *warning*; the convention on the header standing at the head of a text, canonical and read by no verifier; the `objects` convention (see rule 14).

## C. The code's checks (`core/src/text.rs`; `core/src/act.rs`)

- **`check`**: rules 7 to 12 in numbered order, each over the whole string, reporting the first rule broken with a byte offset and no offset for NFC. Stated by new rules 7 to 12 and 13. The order and the offset reporting agree with new rule 13; the rule 10 offsets (the space before LF, or the final LF) agree with "the first character that breaks it". The doc comment on `check` still speaks of rules 1 to 5 and 6 (old numbering).
- **`is_nfc`**: full comparison with the NFC form. Stated by new rule 12 (equality with its own normalization). Its doc comment calls it rule 6 (old numbering).
- **`is_space`, `is_noncharacter`** (helpers): new rules 10 and 11; the lists agree. `is_space`'s comment calls it rule 4 (old numbering).
- **The pinned version assert** (17, 0, 0 at compile time): new rule 13 (17.0.0). Agrees.
- **`nfc`**: what a composing client normalizes with. Stated by new rule 2. Its doc comment cites "Text, rule 6", which under both the current and the new numbering is the signing rule, not normalization.
- **`check_value`**: walks every text string, map keys and tag contents included. Stated by new rule 1. Called from `Inside::decode` (act.rs, about line 586) and from `Act::decode` over the whole act value (about line 636), so the code also checks the outside and signature; the new rule 1 says the outside carries no text string, so this agrees in outcome. The code's failure is `ActError::Text`, reported in `agreements_new/check.rs` under "Envelopes rule 5" as a rejection of the act format; the new chapter's answer is the frame's not an act. No conflict found in outcome, though the code's comments call such acts invalid elsewhere.
- **`check_act`**: type 0; payload a closed map with key 0 a text string, key 1 a 32-byte byte string, nothing else; at most one entry of `objects`; no `acks`. Type, payload and the one-entry `objects` limit: stated by new rule 14 and §3 conventions. Disagreements:
  - The `acks` check is not found in a rule of the new chapter. The new frame (inside table, key 7; and the frame's report `docs/mir/next/report.md`) makes key 7 not written at all, which would put such bytes outside the shape of the inside (not an act) before Text is reached; the code still decodes key 7 and rejects it in `check_act`.
  - The code's doc comment and `chain.rs` (around lines 2461 and 2545) read the one object as a grant's or a collective's pointer; the new chapter leaves which chain it names open, and the ledger has removed both the collective and the grant (see A, rule 14).
  - The code's doc comment says an act failing `check_act` is invalid; the new rule 14 says not a Text act.

## D. Citations from other chapters

From `grep` over `docs/mir/MIR.md`, lines inside 946 to 1056 excluded:

- **Line 71** (the frame, encoding conventions): cites Text, §4.1, canonical text in every `tstr`. The new chapter has no §4.1 (its §4 has unnumbered subsections). Does not land: no section of that name. The caller pointed to **A sweep for what is out of place: each agent in its own chapter; the frame's warning goes** (14 December) for this pointer going; the entry's text as read here does not mention §4.1, so that link is not confirmed by this session. The new frame (line 49) writes "(Text)" in its place.
- **Line 1059** (Envelopes, opening italic line): the citation convention "Text, rule n". Lands (the new chapter keeps rule numbers).
- **Line 1065** (Envelopes, purpose): Text, rule 1, canonical text in every text field. Lands (new rule 1).
- **Line 1096** (Envelopes, answers, invalid): Text, rule 1, a non-canonical text field invalid. Lands on the subject; the answer differs (the new frame gives not an act).
- **Line 1218** (Envelopes, rule 5): Text, rule 1, with the answer invalid. Lands on the subject; same answer difference.
- **Line 1312** (Envelopes, rule 32 not written): Text, rules 3 and 4, plain text whatever the format, and a lacking format making nothing unchecked. Rule 3 lands. Rule 4 lands on the subject but decides differently (new rule 4 has the verifier answer unchecked for task 4).
- **Line 1342** (Money, opening italic line): the convention "Text, rule n". Lands.
- **Line 1352** (Money, purpose): Text, rule 14, the Text act a Money act links to. Lands (new rule 14).
- **Line 1618** (Agreements, opening italic line): the convention "Text, rule n". Lands.
- **Line 1628** (Agreements, purpose): Text, rule 14, the Text act carrying the words of Terms. Lands.
- **Line 1886** (Agreements, 5.2.2): Text, rule 14, the words of Terms are a Text act. Lands.
- **Line 2006** (Development, opening italic line): the convention "Text, rule n". Lands.
- **Line 2012** (Development, purpose): Text, rule 14, the Text act carrying a specification's words. Lands.
- **Line 2032** (Development, answers, invalid): Text, rule 1, a non-canonical text field invalid. Lands on the subject; answer differs.
- **Line 2085** (Development, payload decoding): Text, rule 1, `tstr` canonical. Lands.
- **Line 2117** (Development, the MIR's fingerprint): Text, §4.1, the whole text canonical. Does not land: no §4.1.
- **Line 2129** (Development, header table D1): Text, task 4, the socket naming a cMIP. Lands (new §5, task 4, payload key 1).
- **Line 2165** (Development, rule 10): Text, rule 1, a non-canonical text field showing an act invalid even under an unadopted specification. Lands on the subject; answer differs.
- **Line 2173** (Development, rule 13): Text, rule 6, the signer approves what was shown. Lands (new rule 6).

**`core/` and `verifier2/`.** `verifier2/` has no citation. In `core/`:
- `core/src/text.rs` lines 64 to 74 (error messages, rules 7 to 12): land.
- `core/src/text.rs` line 225 (`nfc`, "Text, rule 6"): does not land: normalization is new rule 2; rule 6 is signing.
- `core/src/chain.rs` lines 2461 and 2545, `core/tests/agreements_collective.rs` line 14261, `core/README.md` line 124, `core/vectors/README.md` line 42, and the many rule 14 cases in `core/examples/support/verdicts.rs` about a collective's or a member key's text and its one object: do not land: new rule 14 allows one entry but names no collective, grant or member case, and the ledger removed those.
- `core/examples/support/verdicts.rs` line 3132 (a Text act carrying `acks` invalid, rule 14): does not land: new rule 14 says nothing of `acks`; the new frame makes key 7 not written.
- `core/examples/support/verdicts.rs` lines 1323, 1332, 3137, 3159, 3187 (rules 1, 4, 7 to 12, 12): land on the subjects; the vectors' expected answer (invalid) differs from the frame's not an act for rules 1 and 12, and rule 4's case answers valid for the Text act, which agrees with the new rule 4.
- `core/vectors/check.py` lines 241 and 524, `core/examples/gen_vectors.rs` line 233, `core/vectors/README.md` lines 23 and 63 (rules 13, 14, 7 to 13): land.
- `core/examples/support/agreements_26_checker.rs` line 144 and `agreements_26_grammar_sheet_a.rs` line 26 quote older drafts citing rule 14: land on the subject.

## E. Counts

- Rules found with the same decision: 7 (rules 3, 7, 8, 9, 10, 11, 12).
- Rules found with a difference: 7 (rules 1, 2, 4, 5, 6, 13, 14).
- Rules missing: 0.
- Sentences outside rules missing (marked "missing, no decision found"): 15 (the opening line's conventions; "only native media"; the same-bytes-same-hash reason; the bidirectional controls definition; the explicit answer for a type other than 0; Text's own no-fork statement; no tag of its own; and in task 4: accept every canonical text; declared markup and positions; the floor; block-ending declaration; show as text instead of refusing; byte order; no hiding by styling; the client-conformance check on rendering).
- Code checks found in a new rule: 6 of 6 (`check`, `check_value`, `check_act`, `is_nfc`, the pinned version assert, `nfc`); disagreements noted in `check_act` (`acks`; the collective and grant reading of the one object; invalid against not a Text act) and stale rule numbers in comments.
- Citations from other chapters: 19; landing 17 (of which 5 land on the subject with a different answer: lines 1096, 1218, 1312 for rule 4, 2032, 2165); not landing 2 (lines 71 and 2117, §4.1).

## F. Data lists

*Data taken from the current Text chapter, as code points, categories, property names and key names only. Where the current chapter names nothing, the list says so. Key numbers are those of the new frame's tables; the current chapter names the fields by name.*

### 1. Rule 5, the warning list

- Zero-width space: U+200B
- The three bidirectional marks: U+061C, U+200E, U+200F
- General category: Cf
- Property: Bidi_Control
- Property: Default_Ignorable_Code_Point
- (all three read from the pinned Unicode version)
- Not warned about for presence alone: U+200D, U+200C
- Lookalikes: no code points or properties named

### 2. Rule 6 and §2, bidirectional controls

- U+202A to U+202E
- U+2066 to U+2069

### 3. Task 4, the floor

- Letters, digits, combining marks: categories L, N, M
- Currency signs: category Sc
- Mathematical sign next to a digit: category Sm (no category named for "digit")
- Percent, per-mille, per-ten-thousand signs: U+0025, U+066A, U+FE6A, U+FF05, U+2030, U+0609, U+2031
- Any character between two digits: no category or code point named
- Plus and minus signs: U+002B, U+002D, U+2212
- Dash-like minus signs: U+2010, U+2011, U+2012, U+2013, U+2796, U+FE63, U+FF0D
- (plus/minus condition: directly before a digit, directly before a currency sign, or directly after a digit)
- Any run of hidden characters between two digits: no code points named; exception: a line break ending a block
- Emphasis or code markup between two digits: no code points named
- Full stop or comma directly before a digit: no code points named
- Bracket directly around an amount: no brackets named, by code point or category
- Space or apostrophe between two letters: no spaces or apostrophes named, by code point or category
- Question or exclamation mark: no code points named

### 4. Rule 2, the client's steps (in the current chapter's order)

1. Line breaks to LF (no specific line breaks named)
2. Apply NFC
3. Remove trailing spaces
4. Remove final line break
5. Remove U+FEFF
6. TAB to spaces (number of spaces not said)
7. Remove other control characters
8. Remove noncharacters
9. Tell the user when something visible was removed

### 5. Rule 14 and the answers, what a Text act carries

Besides what every act carries (not enumerated in the chapter):

Outside:
- signer (key 0)
- binding (key 1)
- content key (key 5): if public
- to (key 6): where addressed, or where it answers someone

Inside:
- spec (key 0): `TEXT`
- type (key 1): 0
- prev (key 2)
- position (key 5)
- summary (key 6)
- payload (key 4): key 0 text (required), key 1 format hash (optional)
- refs (key 8): optional
- hint (key 9): optional
- for (key 11): optional, as any act of the four layers may carry it

Not carried:
- objects (key 3): carrying it makes the act invalid
