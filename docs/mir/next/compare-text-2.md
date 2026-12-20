*The second comparison of the current Text chapter (`docs/mir/MIR.md`, lines 946 to 1056) with the new one (`docs/mir/next/MIR.md`, from `# Text` to the end, after its restore from the first compare), by a fresh comparison session at commit 187a827. It describes the current chapter and never quotes it. A record of work, not a decision; nothing here proposes wording. The first compare is `docs/mir/next/compare-text.md`; its section F is not repeated.*

Markings: (i) stated by the frame at §... (new frame, `docs/mir/next/MIR.md` lines 1 to 262; where the new Identity chapter states it instead, that is said); (ii) dropped by decision: <ledger heading, date>; (iii) missing, no decision found. "Added" marks what the new text has that the current lacks.

The "dry specs" entry cited below is **His reading of the nineteen sentences; the MIR is to be dry specs** (12 and 14 December): he wished the MIR to be dry specs as much as possible, with more words moving to the companion; reading "dry" as each sentence saying what a verifier or client does is marked there as the lead's, to check. Where a reason or an example of the current chapter is absent, this session reads it as covered by that entry, and says so.

## A. Rules 1 to 14

**Rule 1. Every text field is canonical.**
- Answer word. The current rule makes an act with a non-canonical text field invalid (and says so even under a specification the verifier does not implement, the act's own bytes showing it). The new rule hands the answer to the frame, which gives not an act for it. (i) the frame at §3, "Text in an act", and §3, "Opening" (canonical text in every text string is part of the inside's shape). No ledger entry found that moves a non-canonical text from invalid to not an act; **Bytes outside the shape of an act are answered "not an act"** (14 December) settles the word for bytes outside the shape, and the new frame is what places canonical text inside the shape. This difference carries into rules 7 to 12 and 13 (each failure now not an act) and is counted here once.
- Reach. The current rule reaches text strings on the outside as well as the inside, and in arrays and tags. The new rule checks the inside (map keys and tag contents named) and says the outside carries none. (i) the frame's outside table at §3, "The shape of an act", has no text-string field; arrays are covered by "every text string" of the frame's §3, "Text in an act".
- Private acts: only key holders can check, and must before counting. (i) the frame at §3, "Opening" (the key opens the inside before the canonical check) and §3, "Public and private" (held in part without its key: unchecked).
- Unimplemented specification: still refused, not unchecked. (i) the frame at §3, "Opening", which runs on every act before any format is read.
- Added: the check runs at opening, in rule 13's order, on the bytes as they stand; the verifier must not normalize, trim or change a string before or instead of checking.

**Rule 2. The client normalizes for the user.** Strength (SHOULD, client conformance), the steps and their order (line breaks to LF; NFC; trailing spaces off each line and the end; the final LF off; U+FEFF off; tab to spaces; the other control characters off; noncharacters off) and telling the person of a visible removal: same.
- The current rule's purpose clause (the person is never refused for characters they could not see) is absent. (ii) dry specs, 12 and 14 December.
- Added: scope widened from text a client composes to every text string it writes into an act; "before the act is signed"; the trailing spaces tied to rule 10's fixed list; no verifier can check it.

**Rule 3. Plain text, always.** Same decision.
- Added: marked client conformance; every Text act (the current rule says any valid one); whether or not the client implements the format; must show it so when asked; showing accepts nothing; no verifier can check it.

**Rule 4. A text format the client lacks still shows its text.** Same outcome as the current rule now (a lacking format makes nothing unchecked; the client shows plain text). Remaining:
- Answer word. The new rule says the verifier answers valid or not valid for the Text act by rules 1 and 14. The current chapter never gives a Text act the word not valid; its outcomes are valid, invalid and not a Text act, and rules 1 and 14 in the new chapter yield not an act, not a Text act or invalid, never not valid. (iii) missing, no decision found (a word introduced, not stated by rule 1 or 14).
- The current rule's reason (that the words need no format to be read) is absent. (ii) dry specs, 12 and 14 December.
- Added: client part marked client conformance; must not show the act as not valid or unchecked for want of the format; no check of this part rests on the format's answer. (A note, not a difference between the chapters: the new frame's §6, last sentence of the default paragraph, and §5, unchecked, have a verifier lacking a socket's cMIP answer unchecked; both chapters set task 4 apart from that.)

**Rule 5. Warnings, not rules.** Same code point list and properties (U+200B; U+061C, U+200E, U+200F; general category Cf, Bidi_Control, Default_Ignorable_Code_Point, all from the pinned version), same SHOULD, same exemption of U+200D and U+200C for presence alone (the current says never; the new says MUST NOT). Remaining:
- Lookalikes. The current rule warns of lookalike letters from different scripts, with no condition on the text. The new rule warns where a text mixes characters that look alike across scripts: a condition (the text mixes) the current lacks, and "characters" where the current says letters. (iii) missing, no decision found.
- The current rule's two reasons (that text in every script, mixed as needed, stays valid; that the joiners are needed by emoji sequences and several scripts) are absent; the outcome of the first is kept by the new first sentence. (ii) dry specs, 12 and 14 December.
- The current rule's description of what the format characters do (they can make display differ from the bytes) is absent from the rule; the new §2 definition of a warning carries a shorter one. (ii) dry specs.
- Added: marked client conformance; a verifier refuses under rules 7 to 12 and no other character rule; a client must not treat a text as not valid for a warning; no verifier can check it.

**Rule 6. What you sign is what you saw.** Same decisions: the plain-text view before any signing; the default for agreement acts; the visible escape of every bidirectional control (same set, via §2) in the words the Terms reach, before signing or assenting to Terms. Remaining:
- Default scope. The current SHOULD names Terms and the Statements; the new names acts of Agreements. Same if Agreements defines no other kind of act a person signs; not checked here (the new Agreements chapter is not written yet). (iii) if it does.
- The current rule's reason for the escape (to stop the clauses being read out of their signed sequence) and its closing restatement of the title are absent. (ii) dry specs, 12 and 14 December; item 5 of that entry is his acceptance of the lead's cleaner rewording of this rule.
- The current cross-reference to Agreements, 5.2.2, for the route is replaced by the frame's `text` route. (i) the frame at §4, `text`.
- Added: the text shown is the carried string as its bytes stand; no change between showing and signing; pointer to task 4.

**Rule 7. UTF-8.** Same decision (valid UTF-8; U+FEFF nowhere). Invalid UTF-8 now fails at the encoding. (i) the frame at §3, "Deterministic CBOR". Answer word: see rule 1.

**Rule 8. One line break.** Same decision (LF only; U+000D, U+2028, U+2029 never).

**Rule 9. No control characters.** Same decision (U+0000 to U+001F but U+000A; U+007F to U+009F; tab included). Added: U+0085 named; the ranges read from no table.

**Rule 10. No trailing spaces or line break.** Same decision; the same fixed list (U+0020, U+00A0, U+1680, U+2000 to U+200A, U+202F, U+205F, U+3000) and the same three refusals (a space before LF, a space at the end, a final LF). Added: U+200B not a space here; a leading LF and runs of empty lines allowed.

**Rule 11. No noncharacters.** Same decision (66: U+FDD0 to U+FDEF and the last two of each plane). Added: 17 planes named.

**Rule 12. NFC.** Same decision; unassigned code points left as they are. Added: "in NFC" defined as equality with its own normalization.

**Rule 13. Exactly, with the pinned tables.** Same decision: 7 to 11 exactly, 12 by the pinned tables only (17.0, written 17.0.0), the lowest-numbered rule named by a verifier that names one.
- Answer word: the current rule gives invalid whichever rule is named; the new gives the frame's (not an act). (i) the frame at §3, "Text in an act"; counted at rule 1.
- Strength: the current rule describes what a naming verifier names; the new puts it as MUST, with the method (each rule over the whole string in numbered order). Same outcome; added.

**Rule 14. What a Text act carries.** Same decisions: type 0 only, another type not a Text act; the closed payload (key 0 text string, optional key 1 a 32-byte hash, nothing else), a departure not a Text act; any `objects` invalid; valid when it passes. Remaining:
- The current rule lists the outside fields (signer, binding, content key if public, `to` where addressed or answering) and the inside fields (`spec`, `type`, `prev`, position, summary, payload, optional `refs` and `hint`). The new rule names none of the outside and signer's-line fields. (i) the frame at §3, "The shape of an act" and "The signer's line"; §3, "Sequences". The current's case of `to` used for an answer is covered by the frame's "where the signer names recipients".
- `for`: the current rule says a Text act may carry it and (in §1 and the answers) that Text answers shown, naming the agreement. The new rule says this part reads nothing in it. (i) the frame at §4, `for` (any act but Identity's may carry it; the act's layer answers only shown).
- Valid: the current requires Identity's checks on every act and its everyday checks as a whole (Identity, §4.2); the new names the signature and the place in the sequence, citing Identity rule 7 alone. Stated by the new Identity chapter, rule 5 (the verifier runs all of Identity's checks, on every act, in order) and (i) the frame at §3, "How an act is signed" and "Sequences".
- The current reason sentence on `objects` (the signer's sequence is the Text act's only line) is now §3's convention "No chain, no tag". Same.
- Added: written as a verifier's ordered check; canonical text checked before; the format asked apart.

## B. Sentences outside the rules

**Opening italic line.** Layer 1: (i) the frame at §2. The citation conventions (bare §, the frame's and Identity's forms, how other parts cite Text): (iii) missing, no decision found; editorial, and the new chapter keeps the rule numbers it would serve. The note that rules keep draft 11's numbers is history: (ii) dry specs, 12 and 14 December. Rule 14's placement beside the act: the new places it in §4; editorial.

**§1 Purpose.**
- The only native media: present.
- The reason for one canonical form (the same words give the same bytes and so the same hash): absent; the new says only that canonical text is canonical for every verifier or none. (ii) dry specs.
- The Text act as a message every client reads whatever cMIPs two clients use: present.
- One task handed out, task 4: present.
- What Text reads (Identity, the frame) and that no rule needs a layer above: present as "checked by this part, by Identity's and by the frame, and by nothing else"; (i) the frame at §2, "The direction".
- `for` read for nothing, answered shown: (i) the frame at §4, `for`.
- Added: no format of Text lists `text` or a route to a text; the Text act as the human form other layers point to.

**§2 Definitions.**
- Text field (every CBOR text string anywhere, whatever specification, implemented or not): content (i) the frame at §3, "Text in an act" and "Opening". The term itself is no longer defined, yet rule 1's title (and the frame's §3, "How an act is written") still uses it. (iii) missing, no decision found (a term used undefined).
- Canonical text: present; added the "every verifier or none" clause and the empty string.
- Text format: present. The examples (emphasis, links) are absent: (ii) dry specs. The readability without the format is carried by rule 3. Added: a format may add rules of its own to the text under it (which sits beside rule 4's statement that no check of Text rests on the format's answer; see also the frame at §6, a cMIP may add rules).
- Pinned Unicode version 17.0: in rule 13, written 17.0.0. Same.
- Bidirectional controls U+202A to U+202E, U+2066 to U+2069, changing display order and no byte: present, same code points.

**The answers.**
- Invalid for a non-canonical text field: now not an act; (i) the frame at §3, "Text in an act" (see A, rule 1). Invalid for `objects`: same (rule 14). The act's own bytes showing it, no unheld act able to change it: (i) the frame at §5, invalid.
- Not a Text act (an undefined type, or a payload out of form): same, rule 14.
- Valid: same, rule 14 (see A, rule 14 on Identity's checks).
- Unchecked: nothing of Text's own and the lacking format: same, rule 4. The Identity cases (bound act or chain not held): (i) the frame at §3, "Held, or not held", and §5, unchecked. The case of a scheme the verifier does not implement: gone; the frame at §3, "How an act is signed", says every verifier implements both founding schemes and no act is unchecked for its scheme. (ii) **The chain key is post-quantum: a decision made, written in the paper, and lost on the way to the text** (18 December, and 20 December, 11:32: two founding schemes, scheme 3 not given).
- Shown, for a Text act carrying `for`: (i) the frame at §4, `for`, and §5, shown.
- Fork: none of Text's; two Text acts on one `prev` a sequence matter Identity checks: present in §3, "No chain, no tag". Same.

**§3 The data.**
- Encoding, formats, envelope, hashes, the human forms in the frame: (i) the frame at §3.
- No tag of its own: present ("No chain, no tag").
- Every act names the chapter's fingerprint inside, value at the freeze: present in §6; (i) the frame at §9. The symbol `TEXT` is not used; editorial.
- Types table (type 0, signing key, a sequence): present.
- The kind-line wording `Text, Text act`: present. No header lines on a Text act: (i) the frame at §7, "Header".
- An everyday act of its signer: present. Public or private as any act: (i) the frame at §3, "Public and private".
- The payload's form and its strict decoding: present (payload table; rule 14); (i) the frame at §3, "Closed formats".
- Every client answers not a Text act alike, since every client implements Text: (i) the frame at §2, "Client conformance".
- Added: "The text MAY be empty"; the header standing at the head of a text, canonical, read by no verifier; the included commentary on language, title and a format's marks.

**Between rules 12 and 13.**
- The empty string canonical: present (definition, §3).
- Bidirectional controls valid as canonical text, their danger met in display (rule 6): the outcome follows from rule 5's first sentence and rules 7 to 12, and rule 6 holds the display protection; the explicit sentence and its reason are absent. (ii) dry specs.
- The lead-in naming rules 7 to 12 as the canonical form: present in the definition.

**§5 Task 4, its bound and its floor.**
- Task 4 of the one numbering, asked at payload key 1; question, accepts, produces: present. Added: nothing of the act but key 0 is accepted; the format's words kept apart; an empty socket asks nothing and the text shows plain.
- Must accept every canonical text: present (MUST).
- May change how text looks: not said in so many words; carried by the definition of a text format (how a client shows the text beyond plain text). Same in outcome.
- Hides only its own markup, declared, in declared positions: present.
- The floor, item by item against the current list:
  1. Letters, digits, combining marks, categories L, N, M: same.
  2. Currency signs, Sc: same.
  3. Mathematical signs, Sm, next to a digit: same.
  4. U+0025, U+066A, U+FE6A, U+FF05, U+2030, U+0609, U+2031: same seven, same order.
  5. A character between two digits: same.
  6. U+002B, U+002D, U+2212 and U+2010, U+2011, U+2012, U+2013, U+2796, U+FE63, U+FF0D, directly before a digit or a currency sign or directly after a digit: same code points, same three positions. The current calls the second group minus signs, the new dash-like signs; same set.
  7. Any run of hidden characters between two digits, a block-ending line break excepted: same, with the exception. The current's reason for the exception is absent: (ii) dry specs.
  8. Emphasis or code markup between two digits: same.
  9. A full stop or comma directly before a digit: same.
  10. A bracket directly around an amount: same.
  11. A space or apostrophe between two letters: same.
  12. A question mark or exclamation mark: same.
  Floor complete; no item, code point or condition missing.
- The declaration says which hidden characters end a block: present.
- Floor beats declaration: shown as text, the document not refused: present.
- Adds nothing not in the bytes: present (MUST NOT).
- Characters not hidden shown in byte order: present.
- No styling (colour, size, position) hides or makes unreadable: present.
- Plain display the fallback, plain text before signing: present (rules 3 and 6).
- Client conformance, the client checks rendering against the bound, no verifier can: present; the new writes MUST where the current states it plainly under the client-conformance label. Same.

**§6 Open parameters.**
- The chapter's fingerprint at the freeze: present.
- Length bounds: the current admits none beyond "the format's" and leaves relays their own; the new sets none on a text or its lines and leaves homes and relays their own. (i) the frame at §3, "No length bound". Added: homes; the number of lines.

## C. Code (`core/src/text.rs`) against the new chapter

- `check`: rules 7 to 12 in numbered order, each over the whole string, first rule broken reported: stated by rules 7 to 13. Not stated: the byte offset it reports with each failure (none for NFC); the new chapter no longer mentions an offset.
- Rule 10 in `check`: a space before any LF, then a final LF, then a final space; both are rule 10, so naming agrees with rule 13.
- `is_space`, `is_noncharacter`, `is_nfc`, the compile-time pin to 17.0.0: stated by rules 10, 11, 12, 13; lists agree.
- `check_value`: every text string, map keys, array items and tag contents: stated by rule 1 (and the frame at §3).
- `nfc`: only the NFC step of rule 2; the other steps of rule 2 have no helper (client conformance, no verifier check).
- `check_act`, type 0 and the closed payload: stated by rule 14.
- `check_act`, `acks`: rejects an inside carrying `acks` as not a Text act. Not stated by the new chapter; the new frame makes inside key 7 not written, which puts such bytes outside the shape (not an act) before Text is reached.
- `check_act`, `objects`: accepts exactly one entry and answers not a Text act for more. Stated differently: new rule 14 makes any `objects` invalid.
- Comments (not checks): doc comment says a failing act is invalid (rule 14: not a Text act); old rule numbers (`check`'s doc names rules 1 to 5 and 6, `is_nfc` rule 6, `is_space` rule 4, `nfc` "Text, rule 6"); sections cited that the new chapter lacks ("Act format", draft 5, draft 8, the collective's decision and the grant).

## D. Citations

From `grep -n "Text, rule\|Text, §\|Text's rule\|Text rule" docs/mir/MIR.md`, lines 946 to 1056 excluded:

- 71 (frame, `tstr` canonical, Text §4.1): does not land; the new chapter has no §4.1 (canonical text is its §2 definition and rules 7 to 13).
- 1059 (Envelopes, citation form "Text, rule n"): lands.
- 1065 (Envelopes, canonical text, rule 1): lands, same subject.
- 1096 (Envelopes, answers: non-canonical invalid, rule 1): lands on rule 1; answer differs (new: not an act).
- 1218 (Envelopes rule 5, invalid, rule 1): lands; answer differs (not an act).
- 1312 (Envelopes rule 32, rules 3 and 4): lands; same answer (plain text; nothing unchecked).
- 1342 (Money, citation form): lands.
- 1352 (Money, the Text act a Money act links to, rule 14): lands.
- 1618 (Agreements, citation form): lands.
- 1628 (Agreements, the Text act of the words of Terms, rule 14): lands.
- 1886 (Agreements 5.2.2, the words a Text act, rule 14): lands.
- 2006 (Development, citation form): lands.
- 2012 (Development, the Text act of a specification's words, rule 14): lands.
- 2032 (Development, answers: non-canonical invalid, rule 1): lands; answer differs (not an act).
- 2085 (Development, `tstr` canonical, rule 1): lands.
- 2117 (Development, the MIR's fingerprint, Text §4.1): does not land; no §4.1.
- 2165 (Development rule 10, non-canonical shown invalid under an unadopted specification, rule 1): lands; answer differs (not an act, still given over unchecked).
- 2173 (Development rule 13, the signer approves what is shown, rule 6): lands.
- Outside the grep pattern: line 2129 (Development, "Text, task 4") lands on new §5, task 4.

## E. Counts

- Rules with the same decision: 7 (3, 7, 8, 9, 10, 11, 12).
- Rules with a difference: 7 (1, 2, 4, 5, 6, 13, 14); of these, items marked (iii) in 3 (rule 4: the word not valid; rule 5: the lookalike condition; rule 6: the default scope, if Agreements has other signed acts), the rest (i) or (ii).
- Rules missing: 0.
- Sentences outside the rules still missing (iii): 2 (the opening line's citation conventions; "text field" used undefined).
- Code checks not stated or stated differently: 2 (`acks`; one entry of `objects` and its answer), plus 1 reported detail not stated (the byte offset).
- Citations: 18 by the grep; 16 land (of which 4 with a different answer word: 1096, 1218, 2032, 2165), 2 do not land (71 and 2117, §4.1).

## F. In the new chapter: reasons, histories, attributions, examples

- §1: "Text gives every act its words, and is the core's one native media." (a description of purpose rather than a rule)
- §1: "This part states what canonical text is, …" (the clause "a message every client reads whatever cMIPs the two clients use" reads as a reason)
- §2, canonical text: "…so that it is canonical for every verifier or for none." (a reason clause)
- §2, bidirectional controls: "…which change the order in which a text is displayed and change no byte of it." (an explanation)
- §2, warning: "…about characters that can mislead a reader." (an explanation)
- Rule 2: "No verifier can check it: a verifier never normalizes (rule 1); it checks what was signed." (a reason after the colon)
- Rule 9: "…the tab, U+0009, and the next line, U+0085, are among them." (an example)
- Rule 10: "A character not on the list, U+200B among them, …" (an example)
- Rule 12: "A code point the pinned version does not assign has no decomposition in those tables…" (an explanation of why it stands as it is)
- Rule 13: "…by the code points they list, which no Unicode version changes." (a reason clause)
- §5, the bound: "No styling a format applies, a colour, a size or a position among them, …" (examples)
- No history or attribution found.
