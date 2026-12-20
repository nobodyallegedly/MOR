# A stranger reads Text

*Answers from `docs/mir/next/MIR.md` alone, at commit 187a827 of branch `claude/happy-dirac-nf0qhl`. Rules cited by bare number are Text's; the frame and Identity are named where they are cited. "Mine" marks my own inference.*

## 1. What canonical text is, in five sentences

1. Canonical text is a text string that passes Text's rules 7 to 12, judged from its bytes alone under the pinned Unicode 17.0.0 tables (rule 13), so that it is canonical for every verifier or for none; the empty string is canonical text.
2. It is UTF-8 with no U+FEFF anywhere in it (rule 7), and its only line break is U+000A: U+000D, U+2028 and U+2029 never appear (rule 8).
3. It holds no control character from U+0000 to U+001F other than U+000A and none from U+007F to U+009F, the tab and U+0085 included (rule 9), and none of the 66 noncharacters (rule 11). These ranges are fixed lists and come from no Unicode table.
4. None of rule 10's fixed list of space characters stands directly before a U+000A or at the end of the string, and the string does not end with U+000A, though it may begin with one and may hold empty lines (rule 10).
5. It is in Normalization Form C under the pinned tables, with any code point that version does not assign left as it is (rule 12). Every text string in an act's inside, map keys and tag contents included, must already be canonical as signed, because a verifier checks it as it stands and never normalizes it; an act carrying one that is not canonical is not an act (rule 1; the frame, §3, Text in an act).

## 2. A Text act whose text format the verifier lacks

**What it checks.** Everything it would check if it held the format. Rule 4 says the missing format "is lacking for no rule of this part" and that the verifier "MUST check the Text act by rules 1 and 14 all the same". That means:
- the frame's opening checks (the frame, §3, Opening): the outside's shape, the locked hash, the key opening the locked bytes, the inside commitment, deterministic CBOR in the shape of the inside;
- every text string of the inside, against rules 7 to 12, as the bytes stand (rule 1, rule 13);
- the signature and the act's place in its signer's sequence, as the frame and Identity's rule 7 say;
- rule 14: type 0; key 0 a text string; key 1, if present, a hash; no other key; no `objects`.

It does not ask task 4, and none of its checks depends on what the format would answer (rule 4; rule 14; §5, Task 4).

**What it answers.** Rule 4 says "valid or not valid", by rules 1 and 14. Rule 14 says that a Text act that passes is valid. The failures the text names carry other words, though:
- a non-canonical text string, or bytes outside the shape: not an act (rule 1, pointing to the frame, §3);
- the wrong type, or a payload outside the format: not a Text act (rule 14);
- an act that carries `objects`, or fails the lock or the commitment: invalid (rule 14; the frame, §3, Opening).

Mine: a verifier could still answer unchecked or not valid for reasons that have nothing to do with the format. Examples are a `binding` it does not hold, a private act whose key it lacks, or an act a rotation left out (Identity, rules 7 and 34). Rule 4 rules out unchecked only *for want of the format*. The text does not say whether the answer names the lacking format. It also does not say what the verifier answers to task 4's own question ("how is this text shown?"). Rule 4 and §5 say a lacking format "makes nothing unchecked". The frame (§5, unchecked; §6) says a verifier lacking a cMIP a socket names answers unchecked for every question that cMIP answers. See section 5, items 1 and 2.

**What is shown.** Rule 4 (client conformance) says the client MUST show the text as plain text: every character as itself, in byte order, a line ending at each U+000A, nothing hidden and nothing added (§2, Plain text). It MUST NOT show the Text act as not valid or as unchecked because the format is missing. The header, if the text has one, is part of the text and is shown as plain text with the rest (§3, The header in a text). The client SHOULD show warnings for the characters rule 5 lists, and never treats the text as not valid because of a warning (rule 5). The verifier's answer is shown beside the text, marked as the verifier's and as Text's (the frame, §5 and §7). Showing the text accepts nothing (rule 3).

## 3. What "what you sign is what you saw" obliges a client to do

All of rule 6 is client conformance, which no verifier can check.

1. **Before a person signs a Text act:** the client MUST be *able* to show them the act's whole text as plain text.
2. **Before a person signs any other act:** the client MUST be able to show them, as plain text, the whole text of the Text act that this act reaches (the frame, §4, `text`). Mine: the client therefore has to follow the act's route to its Text act and hold that Text act.
3. **If the act is of Agreements:** the client SHOULD show that plain text by default. For other acts, being able to show it is enough.
4. **Before a person signs or assents to Terms:** the client MUST show every bidirectional control (U+202A to U+202E, U+2066 to U+2069) in the words the Terms reach, as a visible mark: an escape in the plain view. This is a "MUST show", not a "MUST be able to show". The text does not say what an escape looks like, or what "assents" means apart from signing.
5. **What is shown:** exactly the text string the Text act carries, as its bytes stand, and no other. A rendering under a text format is not this view. The plain text is always to hand before anything is signed (§5, What a format may hide).
6. **Between showing and signing:** the client MUST NOT change the text string. That holds for signing the Text act itself and for signing an act that points to it. Mine: any normalization under rule 2 has to happen before the text is shown, not after.

Mine, from the frame rather than rule 6: where a text carries a header, the client also writes every header line from the act's fields (the frame, §7). When it shows an act with its text, it checks each line against the act.

## 4. Who follows which rule

- **A verifier checks:** 1, 4 (its first part), 5 (its first sentence: refuse only under rules 7 to 12), 7, 8, 9, 10, 11, 12, 13, 14.
- **A client follows:** 2, 3, 4 (its client-conformance part), 5 (its client-conformance part), 6.

Rules with both parts:
- **Rule 4:** the verifier checks the act by rules 1 and 14 whatever the format. The client shows the text as plain text, and never as not valid or unchecked for want of the format.
- **Rule 5:** the verifier refuses characters under rules 7 to 12 only. The client SHOULD warn about some characters, MUST NOT warn about U+200C or U+200D for their presence alone, and MUST NOT treat a warning as making a text not valid.

Mine: rule 2 is client-only, but its steps mirror rules 7 to 12. The client-conformance check at the end of §5 (Task 4), which says a client checks what a format shows against the floor, belongs to no numbered rule.

## 5. The five sentences I understood least

1. "A text format a verifier does not hold is lacking for no rule of this part, and makes nothing unchecked: the verifier MUST check the Text act by rules 1 and 14 all the same, and answers valid or not valid for it by them." (Rule 4)
   This sentence offers only valid or not valid, yet rule 1 leads to not an act, rule 14 to invalid or not a Text act, and Identity's rule 7 can give unchecked.

2. "The format's own reading of the text is in the format's own words, kept apart from the core's (the frame, §5): no answer of this part rests on it, and a format a verifier lacks makes nothing unchecked (rule 4)." (§5, Task 4)
   The frame says a verifier lacking a socket's cMIP answers unchecked for every question that cMIP answers. So it is unclear what the verifier answers to task 4's own question, and whether a verifier or only a client ever asks it.

3. "Before a person signs or assents to Terms, the client MUST show every bidirectional control (§2) in the words the Terms reach, as a visible mark, an escape in the plain view." (Rule 6)
   Plain text is defined as "each as itself … nothing added", so an escape mark seems to add something to the plain view. The escape's form is not given, and "assents" is not defined in this file.

4. "Whatever a format declares, these are never hidden: a letter, a digit or a combining mark, the general categories L, N and M; a currency sign, the category Sc; a mathematical sign, the category Sm, next to a digit; the percent, per-mille and per-ten-thousand signs, U+0025, U+066A, U+FE6A, U+FF05, U+2030, U+0609 and U+2031; any character between two digits; a plus or minus sign, U+002B, U+002D and U+2212, and the dash-like signs U+2010, U+2011, U+2012, U+2013, U+2796, U+FE63 and U+FF0D, directly before a digit or a currency sign or directly after a digit; any run of hidden characters between two digits, a line break that ends a block excepted; emphasis or code markup between two digits; a full stop or a comma directly before a digit; a bracket directly around an amount; a space or an apostrophe between two letters; a question mark or an exclamation mark." (§5, The floor)
   - "Between two digits" may mean immediately between or anywhere between, and the sentence does not say which.
   - "A run of hidden characters" is listed among things never hidden.
   - "An amount" is not defined in Text.

5. "A verifier that names the rule a text string breaks MUST name the lowest-numbered of rules 7 to 12 that it breaks: the first found when the rules are checked in the order of their numbers, each over the whole string before the next." (Rule 13)
   It is unclear whether naming the rule is ever required. It is also unclear how rule 7 can be the rule named for bad UTF-8, when the encoding (the frame, §3) already refuses such bytes before any text is read.
