# Development: the report of the rewrite

*The writing session's report to Nobody, allegedly, for the MOR lead. A record of work: nothing in it is a decision. The ledger (`docs/decisions.md`) is the only record of what he decided.*

## In plain words

Development is the chapter that says how anything built on MOR gets a name the network can check. Someone who writes a cMIP, a Module, a unit, a signature scheme, a relay program or a client publishes one act, the specification act, signed like every act; the act names the kind of thing it publishes and points to the Text act that holds its words. From then on the thing is named by that act's id, found in the acts that use it, never in a list. A client that has not taken a specification in answers "unchecked" for whatever that specification decides, and nothing else; taking one in is the user's choice. A specification may publish a rule as a program and name the machine it runs on, and the program decides what the specification checks. The chapter also says how the MIR itself and its seven chapters are named: a hash over the frozen text, cut as the rule says, so that two clients can only ever disagree about a text anyone can read. It hands no task to any cMIP.

The chapter was written without opening the current one, from the frame, the five chapters before it, the ledger and the data file, then compared twice against the current chapter by fresh readers and restored where a rule had been lost with no decision behind the loss. One stranger read the whole new MIR alone. The chapter decides nothing new: where the ledger was silent, it writes the least and marks the place open.

## What the chapter holds

- **§1 Purpose.** What the part gives: the publishing act, the names (act id, root, seven chapter names), what a cMIP declares, adoption, verification rules and their machine, the recipe and the successor; no task handed; what checks an act of this part; `for` shown and read for nothing.
- **§2 Definitions.** Specification act; kind of a specification; creator; adoption; verification rule; machine; relay question; successor. The frame's specification, type, root, Module, cMIP, client, relay program are not redefined.
- **§3 Data.** Conventions (one type, one tag, numbers never reused, no chain of its own, the kind line with the kind's name, the route to a text, the chain line with `implements` only, the three CDDL forms); the specification act's CDDL, kept as data from the data file under its field numbers, with the field table and the "read by" column; the kinds table (0, 1, 2, 5, 9, 10 acts; 4 and 7 never; 3, 6, 8 not given); the paragraphs on the rail Module, the unit, the signature scheme (payload signatures only) and the media type; the statement of a relay program with the four named questions and the end of a list; the client's kind with its commentary; header lines D1, D3, D5 (D2 and D4 not written).
- **§4 Validity rules.** Nine headings: Named, typed and signed (1 to 3); Never updated (4, 5); Tasks (6 to 8); Modules (9); Adoption (10 to 12); The client (13); Evidence and discovery (14 to 18); Rules a specification publishes (19 to 24); The names of this document (25 to 27); then the list of the frame's answers as this part gives them.
- **§5 No task handed.** No task; what a cMIP, a Module, a relay program, a client, a unit and a scheme declare; a declaration's kind.
- **§6 Open technical parameters.** Listed below under "Where the ledger is silent".

## Rules by number

| rule | heading | written |
| --- | --- | --- |
| 1 | Named by its act | yes |
| 2 | Types by specification | yes |
| 3 | The creator's signature | yes |
| 4 | Never updated | yes |
| 5 | Data formats outlive Modules | yes |
| 6 | One numbering | yes |
| 7 | What a task asks | yes |
| 8 | Only the tasks it declares | yes |
| 9 | Modules within cMIPs | yes |
| 10 | Unchecked until adopted | yes |
| 11 | Adoption by opt-in | yes |
| 12 | Moving off a cMIP | yes |
| 13 | Signing what it computes | yes, client conformance |
| 14 | | not written, never reused |
| 15 | Usage is evidenced by a party, never by the Module | yes |
| 16 | | not written, never reused |
| 17 | No core registry | yes, with included commentary |
| 18 | New act types need no task | yes |
| 19 | | not written: Agreements' and Envelopes' |
| 20 | Add, never subtract | yes |
| 21 | | not written, never reused |
| 22 | A rule names its machine | yes |
| 23 | The rule decides; the text explains | yes |
| 24 | A mismatch is a bug | yes |
| 25 | | not written, never reused |
| 26 | One root, seven names | yes, with included commentary |
| 27 | A successor changes the prefix | yes |

Twenty-two written, five not written. Fields 1, 7, 8, 10 and 12 not written; header lines D2 and D4 not written; kinds 3, 6 and 8 not given.

## Where the ledger is silent

Each marked "(open: the lead)" in §6 of the chapter, written at the least:

1. The seven names and the root: the values wait for the frozen text; the frame's, Text's, Envelopes' and Development's names have no constant written in their parts (Identity's `IDENTITY`, Money's `MONEY` and Agreements' `AGREEMENTS` are written in theirs).
2. The names of the relay questions and the two words that end a list: written from the 29 November entry's words (`lodge`, `fetch`, `fetch naming`, `keep`, `end of list`; `more follow`, `that is all I hold that matches`); the words are not his.
3. A socket naming a specification that is no cMIP (a Module, a unit): what a verifier answers is not said.
4. A number in field 2 that the frame's table does not give: what a verifier does with the entry is not said.
5. A number in field 16 that the frame does not count: not said.
6. The form in which a specification gives the translation of its parameters (D5): a tool writes `no translation given`.
7. How a cMIP names a part of the words (Agreements, task 18): in its own parameters; no form given.
8. How a specification's words state, for people, what its fields declare: the header and the words; no further form.
9. A key-exchange specification: no kind; the MOR2 case study.
10. Length bounds: none set.

## Stops

No stop was needed: nowhere did the bare minimum change what a rule decides with no decision behind it. Four places are noted instead of stopped, because a decision or the frame already covers them:

1. **27 November's "A specification is a Text act, named by its id" against the data file.** The data has a specification act (type 0) whose field 9 names the Text act; the frame's §4 names that route. The chapter follows the data and the frame; the companion records the entry.
2. **Kind 5, the signature scheme.** The current chapter's kind 5 served an identity's keys. The 18 December entry and the lead's line of 21 December make it a payload scheme only, never an identity's key's; the chapter writes it so and keeps what a scheme's words state. The one place the ledger changed what the current chapter decided.
3. **Rule 10's scope.** The current chapter answers unchecked "for every act under" a specification not adopted; the new frame (§5) and Envelopes' rule 30 say "for every question that specification answers, and for no other". The chapter follows the frame. Listed for the lead below.
4. **Agreements' 5.8.4 and "not Agreements' invalid".** The current Development's §6 said what follows a parameter-dependent need is "not Agreements' invalid"; the Agreements report asked that Development settle it with Agreements' word standing. The chapter says what follows is read where the socket is (Agreements, 5.8.4), and drops the contrary clause.

## The two compares

**The first compare** (`docs/mir/next/compare-development.md`), a fresh Opus 5.5 session given the current chapter and the first draft: twenty-seven numbers; eight FOUND (4, 14, 15, 16, 18, 19, 21 and 25, the not-written numbers among them), nineteen FOUND WITH A DIFFERENCE, none DROPPED as a numbered rule, and fourteen deciding sentences of the current §1 to §6 with no counterpart, of which five were marked dropped outright (the signature scheme's list, the unit's list, the relay program's statement, the client's paragraph, the other layers' lines for Modules). The CDDL blocks were byte for byte the same. The restore put back everything the compare described as lost with no decision behind it, written fresh from its descriptions, and took out three additions of the first draft that decided something.

**The second compare** (`docs/mir/next/compare-development-2.md`), a second fresh Opus 5.5 session after the restore: no rule DROPPED; twenty-two found with a difference, of which the differences in what a verifier does are additions (verifier MUSTs that state what the current chapter said of the act) and two changes with a decision behind them; the CDDL byte-identical; twenty-two internal tensions listed. The session fixed the fourteen that needed no choice: the §1 list of what checks a Development act (now this part's rules, Envelopes', Text's, Identity's and the frame's, as the current chapter had it); the bare section convention (every citation of the frame now says "the frame"); the unit's citation to Money §1 and rule 18's citation for an absent field 2, both wrong, corrected; field 4 no longer "read by the chain line"; the publisher of a specification is an identity, `for` read for nothing, in §2 as in rule 3; the out-of-order verdict restricted to the four fields that have an order; fields 11 and 13 taken out of the missing-key rule, their absence read by the act field 5 names; a knot only where the one named is an act; "as a unit" out of rule 10's list, since a verifier reads nothing of a unit but its name; rule 23's "answer by the output" made "take the output as the ground"; a test suite among what has no creator; the rail Module's line no longer cited to a Money line that is the refund route; rule 1's unchecked for a specification not held cited to the frame's Held, or not held; rule 9 "reached through" a cMIP rather than "named by", against rule 1.

**What remains, with why**, each listed for the lead below where a choice is involved:

- The signature scheme (kind 5) no longer serves an identity's keys and no act is unchecked for its scheme: the 18 December entry and the lead's line of 21 December, and the new frame's §3 and §9 and Identity's §3. A change with a decision behind it, not a loss.
- Rule 10 answers unchecked for every question the specification answers, where the current chapter said every act under it: the new frame's §5 and Envelopes' rule 30. Followed; listed for the lead.
- The current chapter's `DEVELOPMENT` constant is not written: the chapter writes the constants the other parts define and lists this part's as open with the frame's, Text's and Envelopes'.
- "The genesis repository" is not named: the chapter says the frozen text is kept as a file of canonical text, with the same file rule.
- The current §5's list of task numbers by layer is the frame's table and is not repeated.
- The relay questions are new, from the 29 November entry, with their words open.
- Rule 22 reads "MAY publish" where the current read "where a specification says that anyone can run its rule, the rule is published as a program": the same choice of the creator, written as the frame writes a permission; listed for the lead in case the current wording meant an obligation.
- The second compare's remaining tensions: the frame's `chain` entry is written as an `mact` where field 5 may name a chapter's fingerprint (the chapter now says "its human form"); whether a Development act invalid by Identity's rules is "invalid" for the purpose of "no specification" (the chapter now says "that is invalid", any rule); the verification rule's input, now the machine's specification's in both places; Agreements' 5.8.4 and field 14 (settled Agreements' way, as the Agreements report asked).

## Citations from other chapters

The first compare searched the 1,453 lines before Development for every mention of Development and the fields and kinds it owns: thirty-seven citing sentences. After the restore every one lands but two, both the citing chapter's to look at, not Development's:

- **Agreements, A3** (line 1270): "met / not met … also beside the body's socket as the cMIP's own lines show it (Development)". Development's lines D1, D3 and D5 translate fields, and show no answer; the frame (§7) keeps every answer outside the header. The clause in A3 expects a line Development does not give and, under the frame, cannot.
- **Envelopes, rule 29** (line 871): a relay's storage and delivery policy (how long, for whom, at what price, whose deliveries) "stated as its relay program's statement says". Development, following the 29 November entry, has the statement say what the program does and nothing of a running relay; the running relay's service is the operator's, in signed acts and Terms. Identity's rule 24 (a home's own acceptance conditions) lands on "the grounds on which it refuses a lodge on its own account".

The current Development's "(Text, §4.1)" citation that the Text report asked to fix does not recur: the chapter cites Text's rules 7 to 13.

## The stranger's five answers

The stranger (`docs/mir/next/stranger-development.md`), a fresh Opus 5.5 session given the whole new MIR and nothing else:

1. **A specification and how it is found**: read right, in five sentences: a specification is a chapter or one published as Development says; a published one is its specification act, named by its act id and nothing else; the verifier reads it only from the held act or the shipped chapter text; not held means every question unchecked; how the act is fetched over the network is not given, transport being unspecified.
2. **An act under a cMIP not adopted**: read right: the checks from the bytes first, unchecked for the cMIP's questions only, never not valid or invalid for want of adoption, holding is not adopting, no signing, paying or accepting under it. The stranger noted two sentences that cut across it: Text's rule 4 ("makes nothing unchecked" for a format the verifier lacks) and Identity's tasks 1 and 3 ("is not asked" against unchecked); and that the document moves between "does not hold", "does not implement" and "has not adopted" without saying whether they are one thing. For the lead, below.
3. **"A rule names its machine"**: read right: a permission of the specification, an obligation of the verifier that has adopted the machine and holds the bytes, unchecked otherwise; the stranger could not find how a verifier recognises that a Module is a machine (no kind or field marks one), nor what happens where the fingerprint names something that is no machine; and noted that Envelopes' rule 21, which rule 22 cites for the work hash, is marked client conformance.
4. **How a chapter is named and what a successor changes**: read right, including the cut, the two line breaks in no chapter, the root, the prefix and the three exits.
5. **Five sentences understood least**: the frame's §7, "The header names no act that comes after it: it states the lines that act will carry" (line 234); Money's rule 9, "the answer word for it this part's least (open: the lead)" (line 1040); Agreements' 5.12.3 on the tip shown after acts enough for the ending condition (line 1398); Development's rule 26, "a specification whose words rest on it" (line 1659), where it could not tell what rests means or whether anyone checks it; the frame's §2, "Each stop lives where its act lives" (line 23), "stop" being undefined. It also noted that the frame has no §8 and does not say so. One of the five is Development's; the rest are the other chapters' and the frame's, listed for the lead.

## The check

`docs/mir/next/check-development.py`, from the Agreements check with Development's words: all PASS. No line ends in a space in the whole MIR; no "clock", "time", "MICS", "MIP", "fee", "checker", "machine as a kind", "profile", "registry entry", "version", "update", "allegedly" or "authors" in Development; no key, onion address, port, URL, at-sign or bech32 word; no git author token; only `docs/mir/next/` touched against main 1e271cd5; no bold term of Development defined twice across the whole MIR ("Included commentary" is the frame's label, excepted as in every earlier check); the 1,453 lines before Development unchanged against main. Seven convention labels of the first draft were renamed so that each bold term stands once (A single type; Development's forms; Development's kind line; Development's chain line; Development's route to a text; No chain of its own; No bounds on a specification).

## For the codemeister

- **Fields 14 to 16.** Field 14 `needs` (`[+ uint]`, keys, ascending, no repeats) on a cMIP; field 15 `declaration kinds` (`[+ kind-def]`, `kind-def = [ kind: uint, name: tstr ]`) on a cMIP or a Module; field 16 `layers` (`[+ uint]`, the frame's layer numbers 0 to 5, ascending, no repeats) on a relay program or a client. All optional. `core/src/development.rs` stops at field 13: the three keys are to add, with the kinds table's rule of which kind carries which.
- **Kinds 9 and 10.** Relay program (9) and client (10), each carrying fields 0 and 9 and MAY 4 and 16. The code's `kinds 0–8` range becomes 0, 1, 2, 5, 9, 10 as acts; 4 and 7 never acts.
- **Kinds 6 and 8 to drop.** Both are "not given, and never reused" in the chapter; the code still carries them from the older draft. Kind 3 likewise is not given (a media type is a cMIP).
- **Verdicts the code should give.** Field 11 outside 0 and 1, field 13 outside 0 to 2 or lacking 0 or 1 on a request rail, field 11 without 13: not a Development act. A Module lacking 11 and 13 under a held payment cMIP: invalid. A held cMIP named in a socket of a task it does not declare: the act invalid, naming the cMIP and the task.
- **The recipe.** Unchanged: `MOR/spec` over deterministic CBOR `{0: 4, 9: text}`, text canonical, file content with at most one final line break removed; chapter cut from the `# ` heading line, the two line breaks before the next heading in no chapter; the last chapter to the end. The seven names and the root are fixed at the freeze.
- **Nothing moves a byte** before line 1455 of `docs/mir/next/MIR.md`.

## Questions for the MOR lead

Each with the session's lean and the principle it leans on. None is a decision.

1. **Rule 10's scope.** The current chapter answered unchecked "for every act under" a specification not adopted; the new frame (§5) and Envelopes (rule 30) say "for every question that specification answers, and for no other", and the chapter follows them. Lean: the frame's words stand. Principle: the frame decides over a part; a rewrite follows the frame it is written from.
2. **Envelopes' rule 29 against the relay program's statement.** Envelopes has a relay's storage and delivery policy, how long, for whom, at what price, "stated as its relay program's statement says"; Development, following "A shared language for transport" (29 November), has the statement say what the program does and nothing of a running relay, whose service is the operator's in signed acts and Terms. Lean: the ledger's cut stands, and Envelopes' rule 29 is reworded at its next touch to "the kinds it refuses as its relay program's statement says, the rest in its operator's acts and Terms". Principle: the ledger over a rewrite's wording; a question of the Dubsar Suite and the relay operators as to the words.
3. **Agreements' A3.** "met / not met … also beside the body's socket as the cMIP's own lines show it (Development)" expects a header line that shows an answer; Development's lines translate fields, and the frame keeps every answer outside the header. Lean: the clause is Agreements' to drop at its next touch; the answer is shown beside the header, as the frame says. Principle: no verifier reads the header; an answer is never in it.
4. **A socket naming a specification that is no cMIP** (a Module or a unit named where a cMIP is asked). The chapter says nothing and lists it. Lean: the socket's layer's closed format decides, as Agreements' 5.2.6 does for a pair; no answer of Development's. Principle: each layer's format is its own; Development gives no verdict on another layer's act.
5. **A number in field 2, or field 16, that the frame does not give.** Not said. Lean: outside the format, not a Development act, as a value outside a closed set. Principle: closed formats.
6. **The constants for the frame's, Text's, Envelopes' and this part's names.** Identity, Money and Agreements write theirs because declarations are keyed by them; the other four parts have none. Lean: no constant is written for them; the seven values are fixed at the freeze in §6. Principle: no byte that no verifier reads.
7. **Rule 22's "MAY publish".** The current chapter: "Where a specification says that anyone can run its rule, the rule is published as a program". Lean: the same thing, a creator's choice written as the frame writes a permission. Principle: three kinds of sentence; a rule states what a verifier does.
8. **The stranger's three words.** "Does not hold", "does not implement" and "has not adopted" are used across the frame, Envelopes and Development for the unchecked case without a line that ties them. Lean: a line in the frame's §5 at its next touch, that a specification not held is one the verifier cannot have adopted, and one not implemented is one not adopted; Development's §2 defines adoption as implementing. Principle: one word for one thing.
9. **How a verifier knows a Module is a machine.** Nothing in the bytes marks one; a machine is a Module named in a rule-ref. Lean: the naming is the mark, as the current chapter had it ("The machine is a Module"), and no field is added. Principle: add no field no verifier reads.

Only Nobody, allegedly, can answer; no lean:

10. The 27 November entry says a specification is a Text act named by its id; the data file and the frame's §4 have a specification act (type 0) whose field 9 names the Text act, so that a specification has an act of its own beside its words. Does his word stand with the two-act form?
11. The relay questions' names and the two end-of-list phrases are written from the 29 November entry's words and marked open. Do they wait for the Dubsar Suite and the relay operators, or are they his to fix?
12. The current chapter's kind 5 served an identity's keys; under the 18 December entry and the lead's line it serves signatures inside payloads only, and the founding schemes are Identity's. Is anything of the current list (roles; the chain key's commitment) to survive anywhere, or is it all Identity's now?

## Counts

| | Development | the whole MIR |
| --- | --- | --- |
| lines | 232 | 1,686 |
| words | 8,962 | 62,316 |
| rules written | 22 (of 27 numbers) | 168 |
| MUST | 27 | 192 |
| MUST NOT | 7 | 59 |
| SHOULD | 0 | 24 |
| MAY | 19 | 81 |
| bold terms, distinct | 34 | 394 |
| client conformance | 1 (rule 13) | |
| open, marked for the lead | 6 | |

## The hash

`sha256sum docs/mir/next/MIR.md`, taken last, after every change to the text: `e033cc65f12f3c0426632e0136a40f094cb8f7c659219577ff4635b277f49de8`. The first hash of the whole rewritten MIR, seven chapters.
