I am Opus 5.5, a model, not a person: a list shows what the text holds, never what MOR must be.

# The sweep: Text (layer 1), what is not its own and what is said twice

The wish (Nobody, allegedly, 10 December 2026, 16:59; `docs/decisions.md`, "Current wish"): "We’re working towards a final draft."

His words, from the ledger entry "A sweep for what is out of place: each agent in its own chapter; the frame's warning goes" (14 December), exact: "I browsed quickly and I have seen a fair bit of stuff out of place so far. Let’s aproach it this way. One agent per layer and one for the common part, seeking outside of their section to information that belongs to them. What do you think?" Then: "Maybe each looking their own is better then, and we avoid the risk" Then (19:51): "Talking about repeats. Quite a few paragraphs had some repetition. Would be worth having a pass look at in paragraph or in section repetitions." The "Arrived at (to check)" lines of that entry are the MOR lead's reading, not his.

A lister, one of seven, for the MOR lead, handed back to Nobody, allegedly. This is research: nothing moves, nothing is cut, `docs/mir/MIR.md` is not touched. A list decides nothing.

**What was read.** `docs/mir/MIR.md` at commit 00ed6c4a, sha256 `b58543924ad8c4eac84c258cbcb2c63a4d24ee3b77c60e603dd23b8e48411b99` (checked: it matches), lines 928 to 1038, the chapter "Text", read whole, sentence by sentence. Every line number below is in the file at that hash. To read those lines my command printed a few lines either side (920 to 927, the end of the chapter before, and 1039 to 1045, the start of the chapter after); I used nothing from them, and no other chapter was read. The ledger was read only to check his quotations above, and to search for his wordings of 14 December in this chapter: none of them is in it (counted: each quoted message of that entry searched for in lines 928 to 1038; none found).

**How claims are marked.** *Traced*: a line quoted, with its number. *Counted*: a list shown. *Inferred*: my reading, marked certain, likely or unsure.

## The counts

- **Part 1, not this chapter's own:** 17 items (certain 0, likely 8, unsure 9). None is certain because every one of them carries a citation to the chapter I believe owns it: each is a restatement beside a pointer, not a rule standing alone in the wrong place.
- **Part 2, said twice:** 21 items (4 inside a paragraph, 5 inside a section, 12 across two sections of this chapter); of the 21, 15 are plain repeats and 6 are unsure.
- **Part 3, could not place:** 8 items.
- **Questions for the MOR lead:** 6.

## The ten weightiest, in plain words

1. **Who owns the rule that every piece of text in every message must be in the one clean form.** Text defines the clean form ("canonical text"). But the rule that *every* message of *every* part, and every extension, must use it, reads like a rule about what every message is written in, and that is the common part's ("the frame"). Both can claim it (unsure). Lines 942 and 988.
2. **The signing rule speaks about Terms, which belong to Agreements.** Text's rule 6 ("What you sign is what you saw") has a general half (show any text plainly before signing: Text's) and a half about Terms and Statements, which are Agreements' acts, naming Agreements' own route (likely Agreements'). Line 1020.
3. **Two places disagree on what makes a Text message invalid.** The list of answers says a Text act carrying `acks` *or* `objects` is invalid; rule 14, which it cites, names only `objects`. I cannot tell which is meant. Lines 950 and 982.
4. **One sentence appears twice word for word.** "this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text" stands in §3 and again in §6. Lines 959 and 1036.
5. **The definition of "a text field" could belong to the common part.** It says what counts as text anywhere in any message, whatever part defines it; the frame owns how every message is encoded. Shared definition, unsure. Line 942. Also, from the brief, the frame has a field named `text`: two different things carry nearly the same name (part 3).
6. **"Not a Text act" is said, and set in bold as a definition, twice.** Once in the answers list, once under the format, the second more precise. Lines 951 and 980.
7. **"The plain text is always there" is said five times.** In the definition of a text format, in rules 3 and 4, and twice at the end of §5. Lines 944, 1010, 1012, 1030.
8. **The pinned Unicode version is said three times, and its definition is narrower than its uses.** It is defined "for the normalization check", but rule 5 and the floor in §5 also lean on Unicode's tables of character kinds, and the floor names no version. Lines 945, 1002, 1006, 1018, 1030.
9. **Identity's reasons for "unchecked" are listed again here.** Text says it is unchecked only where Identity makes it so, then lists Identity's causes (likely Identity's). Line 953.
10. **"Text carries no `objects`, so it belongs to no chain but its signer's sequence" is said three times.** Lines 950, 955, 982.

## Part 1. What is not this chapter's own, and whose it is

The test, the frame's own: the frame owns what every act is written in; a layer owns its acts, its rules and its sockets, "there, and nowhere else". A pointer to another chapter is not a misplacement; neither is Text answering "shown" of what rests above it.

| # | Line | First words | Whose, by the test | Why | Call |
|---|---|---|---|---|---|
| T1 | 930 | "*Layer 1. In this part a bare § names…*" | the frame | How a part's opening line cites its own and others' sections is a convention for every part, not a Text rule. "Rules keep draft 11's numbers; rule 14 stands beside the act it describes" is Text's own. The brief says the header's lines are the frame's; I take this italic opening line to be among them, but cannot tell whether "header's lines" means this or the list header of line 967. | unsure |
| T2 | 934 | "Text is the only native media of MOR." | the chapter that owns media | A claim about MOR's media as a whole. Text can say what it is; whether it is the *only* native media is for the chapter that defines media. I cannot name that chapter without reading another (part 3, U8). | unsure |
| T3 | 936, 982 | "A Text act MAY carry `for` (the frame, §4)…"; "and `for`, as any act of the four layers MAY carry it (the frame, §4)" | the frame | The permission to carry `for` is the frame's, cited both times; restated here as a rule. Text's own part is "Text reads nothing in it, and answers shown, naming the agreement": that is the direction working. | likely |
| T4 | 940 | "A word in bold is defined where it first appears…" | the frame | A convention for definitions across the whole MIR, stated inside one part. | likely |
| T5 | 942 | "**Text field**: every CBOR text string anywhere in an act…" | shared: the frame, or Text | Frame's claim: it says what is text in every act, "whatever specification defines the field", which is about what every act is written in (CBOR, the frame's encoding). Text's claim: the word exists only to say where canonical text applies, which Text owns. Shared definition; the eighth reader says which. | unsure |
| T6 | 942 (second sentence), 988 | "Every text field of every act, of every part and of every cMIP, is canonical text (rule 1)."; "**Rule 1. Every text field is canonical.**" | shared: the frame, or Text | Frame's claim: a rule binding every act of every layer and every cMIP is a rule of what every act is written in. Text's claim: the lead's list gives Text "canonical text", and rule 1 is how canonical text bites. The *form* (rules 7 to 13) is Text's in either reading; only the *reach* of rule 1 is in question. Its private-act sentence ("only those who hold its key can check this, and they MUST before counting it") applies the frame's counting rule, cited. | unsure |
| T7 | 943, 934 | "Canonical text is a text string that meets rules 7 to 12 (§4.1)."; "canonical text (the frame, §3)" | Text, or the frame | Line 934 cites the frame, §3 for canonical text, and line 943 does not set it in bold, while line 940 says no word the frame defines is defined again. If the frame defines it, line 943 is a second definition; if not, line 934's citation points at a word the frame only names. I cannot tell without reading the frame. | unsure |
| T8 | 950 | "The act itself shows each: no act the verifier does not hold could make it count." | the frame | The principle that an act which shows its own fault is invalid, not unchecked, is the frame's §5, which line 988 cites for the same thing. Here it is restated without a citation. | likely |
| T9 | 953 | "A Text act is unchecked where Identity makes it so: the act its binding names, or its signer's chain, not held, or a scheme the verifier does not implement…" | Identity | The list of causes is Identity's (cited: Identity, §4.2). The first half, "unchecked where Identity makes it so", is a pointer and Text's own; the enumeration after the colon restates Identity. | likely |
| T10 | 967 | "it carries no header line (the frame, §7)" | the frame | Which acts carry a header line on a list of acts is a rule of the list's format, cited to the frame. The entry `Text, Text act` is Text's own. | likely |
| T11 | 980 | "The payload is decoded strictly: a closed map…" | the frame | Strict decoding and closed maps are "the conventions of every format" (line 936 says Text reads them from the frame), cited to the frame, §3, "Formats". The field list itself is Text's own. | likely |
| T12 | 980 | "field 1, if present, a 32-byte hash" | Identity, or the frame | The size of a hash is not Text's: line 959 says hashes are written in Identity's part. The CDDL (line 976) says only `hash`. | unsure |
| T13 | 980 (and 934) | "every client implements Text, so every client answers so"; "a plain message every client can read" | the frame, or Text | Which specifications every client implements is a statement about all clients, which reads as the frame's (or the part that defines what a client is). Text's claim: that it is the one layer every client reads is what Text is for. | unsure |
| T14 | 982 | "`to` where it is addressed or answers someone…", "`refs` (the acts or web resources it responds to or mentions)" | the frame | These glosses say what fields of an act mean; the fields belong to the shape of an act, which is the frame's (line 936: "the shape of an act (the frame, §3)"). Which of them a Text act carries is Text's own (rule 14). | likely |
| T15 | 992 | "**Rule 7. UTF-8.** It is valid UTF-8." | the frame | A CBOR text string is UTF-8 by the encoding, which is the frame's. If the frame's encoding already requires it, the first sentence of rule 7 restates it; the U+FEFF ban is Text's own. I cannot tell without reading the frame. | unsure |
| T16 | 1020 | "SHOULD show it that way by default for Terms and the acts made within an agreement, the Statements (Agreements, §2). Before a user signs Terms or assents to them, a client MUST show as visible marks every character that changes the direction…", and "*For implementers:* … in the words the Terms' route finds (Agreements, 5.2.2)" | Agreements | A rule about how clients present Agreements' acts, naming Agreements' route, stated in layer 1. The first sentence (any act, all its text, as plain text, before signing) is Text's own, since every act's text is canonical text. Note for whoever moves it: line 1004 ("the protection against their misuse is in display (rule 6)") leans on the Terms half, so that sentence would need its pointer kept. | likely |
| T17 | 1037 | "**Length bounds**: none beyond the format's; relays set their own." | the chapter that owns relays | That relays set their own bounds is a statement about relays. That Text fixes no bound is Text's own. | unsure |

Checked and found to be this chapter's own or a pointer (counted, so the reader can see they were read): 934 the two things Text defines and its one task; 936 "Text reads Identity for signers…", "checked by this part's rules and by Identity's (the frame, §2)" (pointer), "no rule here needs an act of a layer above"; 944 the text format; 945 the pinned Unicode version and its value; 946 the bidirectional controls; 948 "Text answers in the frame's words and no other (the frame, §5)" (pointer); 950 to 955 the answers (apart from T8 and T9), with "Shown" the direction working; 959 first sentence (pointers) and `TEXT`; 963 to 965 the type table; 971 "an everyday act of its signer (Identity, §2), public or private as any act is (the frame, §3)" (Text placing its act in Identity's word; pointer); 973 to 978 the CDDL; 982 rule 14 (apart from T3 and T14); 988 rule 1 (apart from T6); 990 to 1006 rules 7 to 13 (apart from T15); 1010 rule 3; 1012 rule 4, with "(the frame, §5, rule 4)" a pointer; 1016 rule 2; 1018 rule 5; 1020 first sentence of rule 6; 1024 to 1030 the task, its table and its bound, the floor (certain: Text's own socket, "there, and nowhere else"); 1034 to 1036 the open parameters (apart from T17).

No words a cMIP's author needs beside the socket are proposed to go elsewhere: the floor (line 1030) is the socket's own bound and stays where a text format's author reads it.

## Part 2. What is said twice

A repeat is the same rule, definition or fact stated again. Where two statements differ in whom they bind, their answer or their scope, they are marked unsure with the difference named. Citations are not counted as repeats.

### 2a. Inside a paragraph

| # | Where | What | Better | Lost if only that one were kept |
|---|---|---|---|---|
| R1 | 1020, rule 6 | Its title "**Rule 6. What you sign is what you saw.**" and its last sentence but one, "What you sign is what you saw." | the title | the closing echo, which marks where the rule's reason ends and the *For implementers* note and the verifier remark close the paragraph; nothing of substance. |
| R2 | 1018, rule 5 | Its title "**Rule 5. Warnings, not rules.**" and "These are client warnings, not validity rules" | the sentence, which adds "text in every script, mixed as people need, stays valid" | nothing; the title would lose its meaning only if the sentence went. |
| R3 | 1030, the floor | "a character between two digits", "any run of hidden characters between two digits (a line break that ends a block excepted…)", "emphasis or code markup between two digits" | unsure, they differ in scope: one character between digits; a run between digits, with a block-break exception; markup specifically | keeping only "any run…" would carry its exception over to the single character and to markup, which may not be meant. |
| R4 | 1030, the floor | "a mathematical sign (Sm) next to a digit" and "a plus or minus sign (U+002B, U+002D, U+2212, …) directly before a digit or a currency sign or directly after a digit" | unsure, they overlap but differ: U+002B and U+2212 are Sm, so they are in both; U+002D and the dash-like signs are not Sm; the second also covers "before a currency sign" | either alone loses part of the other's set. |

### 2b. Inside a section

| # | Where | What | Better | Lost if only that one were kept |
|---|---|---|---|---|
| R5 | §4.1: 1002 (rule 12), 1006 (rule 13) | NFC "checked with the tables of the pinned Unicode version" and "rule 12 with the tables of the pinned Unicode version, never with whatever version its system happens to have" | rule 13, which adds the "never…" | rule 12 would no longer say by itself which tables; a reader of rule 12 alone would not know. (Also said in the definition, line 945: see R10.) |
| R6 | §4.2: 1010 (rule 3), 1012 (rule 4, first sentence) | "A client MUST be able to display any valid Text act as plain text, whatever its text format" and "A client that does not implement the text format a Text act names MUST still display its text as plain text" | unsure, they differ: rule 3 is an ability ("be able to display"), rule 4 an act ("still display"), for the one case rule 4's title names | keeping only rule 3 loses the obligation to actually show the text when the format is missing; keeping only rule 4 loses the general ability for every format. |
| R7 | §3: 973 to 978 (CDDL), 980 (prose) | The payload: field 0 a text string, field 1 optionally a hash, nothing else | the CDDL for the shape; the prose adds strictness (T11) and "32-byte" (T12) | without the prose, the closed map and strict decoding are only implied by the frame's conventions; without the CDDL, the machine-readable form. |
| R8 | §5: 1028 (table), 1030 | "Accepts: a canonical text" and "A text format must accept every canonical text" | 1030 ("every", "must") | the table's column would be blank; the row form is the frame's layout for every socket. |
| R9 | §2: 950, 955 | "a Text act carrying `acks` or `objects` (rule 14)" is invalid; "a Text act carries no `objects`, so it belongs to no chain this part defines (rule 14)" | unsure, they differ in answer: one gives the answer (invalid), the other the consequence (no fork). Also said in rule 14: see R16 | each answer in the list would lose its own reason. |

### 2c. Across two sections of this chapter

| # | Where | What | Better | Lost if only that one were kept |
|---|---|---|---|---|
| R10 | 945, 1002, 1006 | The pinned Unicode version is what the normalization check uses | 1006 (rule 13) | see R5; the definition would still be needed to give the value, Unicode 17.0. |
| R11 | 943, 990 | Canonical text is a text string that meets rules 7 to 12 | 990 ("a sequence of Unicode characters, encoded as a CBOR text string") | without 943, the definitions list has no entry for the chapter's first word; without 990, §4.1 opens with no statement of what the six rules make. |
| R12 | 942 (second sentence), 988 (rule 1) | Every text field of every act is canonical | 988, the rule, with its consequence and the private-act case | without 942's sentence, the definition does not say why the word exists; nothing of rule 1's substance. |
| R13 | 950, 988 | Invalid "whatever else in it the verifier cannot read" | 988 ("invalid, not unchecked (the frame, §5: the act itself shows it)") | the answers list would not say that the answer holds for acts of specifications the verifier lacks. |
| R14 | 951, 980 | Not a Text act: a type under `TEXT` this part does not define, or a payload not in its form. Both set "**not a Text act**" in bold, a definition twice by line 940's own convention | 980 (names type 0; cites the frame, §3 and §5; adds that every client answers so) | the answers list would lose its entry for this answer. |
| R15 | 959, 1036 | "this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text" — word for word | 1036, in the section for open parameters, which is where an unfixed value is looked for | without 959, §3 introduces `TEXT` with no gloss; without 1036, §6 misses an open parameter. |
| R16 | 950, 955, 982 | A Text act carrying `objects` is invalid; it belongs to no chain but its signer's sequence | 982 (rule 14), the rule itself | see R9; and note the `acks` difference, part 3, U1. |
| R17 | 953, 1012 | A text format the verifier does not implement is lacking for no rule, so it makes nothing unchecked | 1012 (cites the frame, §5, rule 4; adds "the text itself is always understood") | without 953, the answers list's "Unchecked" would not say why a missing format does not count. |
| R18 | 936, 953 | "no rule here needs an act of a layer above"; "no rule here needs a cMIP or an act the verifier might lack" | unsure, they differ in scope: a layer above, against any act or cMIP the verifier lacks; the second is wider | keeping only 953 would lose the statement of direction in the Purpose; keeping only 936 would lose the cMIP case. |
| R19 | 936, 954, 982 | A Text act MAY carry `for`; Text answers shown, naming the agreement | 936 (adds "Text reads nothing in it") | 954 is the answers list's entry; 982 is rule 14's list of fields. Each is in its expected place. |
| R20 | 944, 1010, 1012, 1030 | The text is always readable as plain text whatever its format ("The text stays readable as plain text without it"; rules 3 and 4; "Plain display is always the fallback") | rules 3 and 4, the rules | 944 tells a reader of the definitions what a text format cannot take away; 1030 tells a text format's author, beside the socket. |
| R21 | 1020, 1030 | Before signing, all text can be shown as plain text: rule 6, and "before signing, the plain text is always available (rule 6)" | unsure, 1030 is a citation that restates; rule 6 is the rule | 1030 would point without saying why it matters to a text format's author. |

Also noted, not counted as repeats: 934 "every client can read", 980 "every client implements Text", 1010 "A client MUST be able to display any valid Text act" (unsure: they differ, reading, implementing, displaying; see T13); 1004 "the protection against their misuse is in display (rule 6), not in validity" and 1018 "These are client warnings, not validity rules" (differ: bidirectional controls against lookalikes and invisible characters; the sets overlap, see U4).

## Part 3. What could not be placed

- **U1** (950 against 982) "a Text act carrying `acks` or `objects` (rule 14)": rule 14 names only `objects` as invalid; `acks` is excluded only by "carrying what rule 14 says and no more" (952). Whether rule 14 should name `acks`, or line 950 should not, I cannot tell.
- **U2** (942) "**Text field**": the brief says the frame has a field named `text`. "Text field" here means every CBOR text string in an act. Two things with nearly one name; I did not read the frame to see how it uses its `text`.
- **U3** (945, 1018, 1030) The pinned Unicode version is defined as the tables "for the normalization check", but rule 5 uses it for general category Cf and the properties Bidi_Control and Default_Ignorable_Code_Point, and the floor uses general categories L, N, M, Sc and Sm with no version named.
- **U4** (946, 1018) "**Bidirectional controls**" are U+202A to U+202E and U+2066 to U+2069; rule 5 names "the bidirectional marks (U+061C, U+200E, U+200F)" and Unicode's Bidi_Control property, which holds both sets. Rule 6 makes only the first set visible before signing Terms. Whether the marks are meant to be outside rule 6 I cannot tell; it is a question of scope, not of placement.
- **U5** (1024 against 976, 980) "names a cMIP by fingerprint" and "hash": one field, two words. Whose word "fingerprint" is, I cannot say without reading another chapter.
- **U6** (1010, 1012, 1018, 1016, 1020) Rules 3 and 4 bind clients but sit under §4 "The validity rules", 4.2, while 4.3 is "What a client does"; rules 2 and 6 are marked *Client conformance*, rule 5 is not. Placement inside the chapter is outside this lister's two questions.
- **U7** (982) "Besides what every act carries (the frame, §3), a Text act carries, on its outside, `signer`, `binding`…": which of these every act already carries I cannot tell without the frame, so I cannot say whether any is a repeat of the frame.
- **U8** (934) The chapter that owns media: I cannot name it from this chapter alone (T2).

## Questions for the MOR lead

One at a time, the largest first. Each carries my lean; none is a decision.

1. **Rule 1 and the definition of a text field: the frame's or Text's?** (T5, T6; lines 942, 988.) My lean: the form (rules 7 to 13, the space characters, the noncharacters, the pinned tables) is Text's beyond doubt; the reach of rule 1 over every act of every part and every cMIP reads as the frame's, what every act is written in. Unsure; for the eighth reader.
2. **Rule 6's Terms clauses: Agreements' or Text's?** (T16; line 1020.) My lean: the first sentence stays Text's; the sentences about Terms, Statements and the Terms' route read as Agreements', with line 1004's reliance on them kept by a pointer. Likely.
3. **`acks` in the answers list but not in rule 14** (U1; lines 950, 982). My lean: a check of the two lines against each other, since one of them does not say what the other says.
4. **"Text field" beside the frame's `text` field** (U2; line 942). My lean: pass to the frame's lister, who can see both.
5. **The `TEXT` sentence word for word in §3 and §6** (R15; lines 959, 1036). My lean: it is the clearest repeat in the chapter; if one is kept whole, §6 is where an unfixed value is looked for. For whoever moves.
6. **The pinned Unicode version's scope** (U3; lines 945, 1018, 1030). My lean: the definition says less than its uses; the floor names Unicode categories with no version.
