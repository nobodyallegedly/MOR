# The MIR, Development's part: report of session D1

*The scribe's, 12 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from 4b21bc72 (A3's last commit). A3's report is in this file's history at 4b21bc72; A2's at ef28c361; A1's at bf797643. Commits: 2c9691b1 (stage 1, the part and the waiting lines), db222f05 (stage 2, the companion's §10), b7f425b9 (stage 3, the check and the stranger), and this one (stage 4, the hash and this report).*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

His warning, quoted, since this session touched Agreements' waiting lines: "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

## In plain words

The MIR is now whole: one document, a frame and six parts, Development's the last. Development is the grammar everything above the core is written in: it says what a specification is, how it is named, what it must declare, and what a client answers for an act under a specification it has not adopted. This session wrote that part from draft 12 by the same three moves the five parts before it used, and changed what draft 12 decided only where his lines since draft 12 say: a specification is now an act whose words are a Text act, named by its act id, as he put it, "the agreement act point to the text act, no?"; the six hashes of the old core are one fingerprint; a client is published as a relay program is, "the publishing of it only"; transport is not specified, only how to specify it; leaving MOR is an end, not a succession; the tasks are the frame's one table; what served the collective, the old Agreements and `under` is gone. The subjects none of his lines touched (a creator's fee, usage evidence, bounties, signing what a rule computes, the frozen machine, discovery, earlier specifications, xtypes) stay, at the bare minimum, and are judged apart below for him. Then every line of the frame and the five parts that waited on Development was confirmed or corrected in place: 44 marks on 42 lines. One question the part cannot settle alone is set apart: with one fingerprint for the whole document, what does an act's `spec` name, and does each part keep a name of its own under it?

## The document is whole

| Part | Lines | Words |
| --- | --- | --- |
| The frame (§1 to §9) | 165 | 5,815 |
| Identity | 642 | 13,252 |
| Text | 113 | 2,508 |
| Envelopes | 359 | 7,930 |
| Money | 271 | 6,562 |
| Agreements | 380 | 16,784 |
| Development | 251 | 7,868 |
| The whole MIR | 2,181 | 60,711 |

Draft 12 is 494 lines and 9,427 words; the part is 251 and 7,868. The companion (`MIR-companion.md`) is 1,760 lines; its §10 is Development's.

## What changed, and on which line of his

Eight changes; each is in the companion's 10.2 with what draft 12 had and what the part has.

1. **One document, one fingerprint** (rule 26): "I think a single document is best." (10 December). Six hashes become one, by the recipe the code already computes; kinds 6 and 8 (the MICS document, a MIP) not given, never reused.
2. **A specification is a Text act, named by its id** (rules 1, 3; §3): "the agreement act point to the text act, no?" "Why bake a spec again if it is available out there. A change to it warrants a new bake, no?" (27 November). One act of Development, type 0, named by its act id; its words a Text act named in field 9; its creator its signer.
3. **A client is published as a relay program is** (kind 10): "Let’s take the publishing of it only." (11 December). Nothing added to any act; `refs` confirmed as the place for a community's tag.
4. **Transport not specified; how to specify it is** (kind 9): "I don’t want to define anything, I just want them to define things in a way everybody understands." (29 November). A relay program's statement is a specification; what it may say is listed in the core's names and none decided; the running relay is the operator's acts and Terms.
5. **Leaving for another protocol** (rules 12, 27): "It”s really an end to the identity on MOR1." (11 December). The prefix rule kept; an identity leaves by its end, an agreement by its dissolution and new Terms there; nothing of succession or cloning.
6. **The tasks** (§5; rules 6 to 9): the frame's one table; the guarantee that a cMIP counts only for the tasks it declares written in full, field 2 its mechanism.
7. **Things gone**: the collective ("That is gone."), `under` ("one field, `for`"), versions and the clone ("Nothing is ever updated, it’s new acts."), the old Agreements' Terms fields, extensions as a Terms field (rule 19 not written).
8. **The header's four lines** (D1, D3, D4, D5): from header 2 at e60cc942, "Fingerprint was the first one, its MOR name, then the tasks it uses." (29 November).

## ONE DOCUMENT, ONE FINGERPRINT

Set apart, because it is the one thing the part writes as not settled and cannot settle alone. His lines: "The whole document needs a name, MIR is maybe the best, the MIR document." "I think a single document is best." "Dubsar will work on module that allows chapters to be forked, not only the full document." The lead's reading, to check: an act names the MIR whole; forking a chapter is a Module's business, and the core leaves it what it needs.

The part writes one root: this document's frozen text, named by one fingerprint, `tagged_hash("MOR/spec", { 0 => 4, 9 => text })`, the recipe of draft 12 kept so that `Spec::mir_file_hash` stands. What it does not settle: every act names its specification by fingerprint and its type within it, and the six parts each number their types from 0, so under one fingerprint `spec, type` would read the same for six different acts. Three answers are possible, set out in the companion's 10.3 with what each changes elsewhere: each part keeps a name of its own under the one fingerprint, derived from its text (no byte moves; the chapter-forking Module has its handle); or the type numbers are renumbered across the document (every part, vector and constant moves); or the act carries its layer beside its type (Envelopes' inside and every vector move). The frame's §9, each part's §6 line and the part's §6 say so. *The session's lean, not written:* the first. It is listed under "What needs a choice", set apart, as his to answer.

## NOT THE CORE'S, IN THE SESSION'S JUDGMENT

Set apart, as the ground asked: subjects no line of his touched this stint, each written at the bare minimum as draft 12 decides it, none removed, each judged by his test ("Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no cMIP or Module may be able to break"). The lean is out of 100 that the subject belongs to the core; the reasons and principle lines are in the companion's 10.7.

| Subject | Where | Lean (core) |
| --- | --- | --- |
| The creator's fee (rule 14; field 7; D4) | shown by the header, read by no verifier | 45 |
| Usage evidenced by a party (rule 15) | the first sentence is the frame's own guarantee | 70 for the first sentence, 20 for the rest |
| Bounties (rule 16) | true without being written | 10 |
| Signing what a rule computes (rule 13) | client conformance, as Text's rule 6 | 60 |
| The one frozen machine (rules 22 to 24; field 6; the profile) | a door promised, no rule published in MOR 1 | 50 |
| Discovery (rule 17) | a guarantee of absence, "Not a town square" | 40 |
| Earlier specifications (field 8; rule 25) | a claim read by no verifier | 35 |
| Xtypes (rule 18) | the fact is the frame's; the word names nothing new | 30 for the word, 80 for the fact |
| Add, never subtract (rule 20) | the frame's §6 already says it | 50 |
| A successor's tasks (rule 21) | a consequence of the freeze and advice | 20 |
| The proof-of-delivery checker's field (field 12) | a discovery flag of the old Agreements' | 10 |
| Type definitions and declaration kinds (fields 3 and 15) | discovery; the header's C3 reads field 3 | 40 |

The one field the session would have removed, had the ground not said none: field 12.

## What was removed

Each with his line, in the companion's 10.4; counted in draft 12 as whole words.

| Removed | His line | In draft 12 |
| --- | --- | --- |
| The collective (rule 3, rule 16, rule 19, field 10, the checker) | "That is gone. It was replaced by the concept of agreement as a party" | 9 |
| The grant (rule 3; task 12) | "Grants can be built with safer mechanics elsewhere" | 3 |
| The publication, the split, the fee entry, the role share, the use record's payment, the access form (rules 8, 14, 15, 16; field 12's form) | draft 26: none of these exist | 19 and 9 |
| The old Agreements' Terms fields; the retired fee terms act | "If agreements it’s always a cMIP" | 4 |
| Extensions as a Terms field; rule 19; field 10 | the same | 17 |
| Versions | "Nothing is ever updated, it’s new acts." | 3 |
| Succession and cloning (rules 12, 27; the MIP) | "it’s identity (and more) transfer to a new protocol" | 1 and 4 |
| Clock, time (rule 22; tasks 10, 11) | "No such thing as a clock on MOR. There is anchoring." | 2 and 5 |
| MICS, as a document and a kind (kind 6) | "One common frame, that opens with what the mics were" | 26 |
| A MIP (kind 8) | "I think a single document is best." | 21 |
| "The six hashes" | the same | 5 |
| The uploading tool's rule; the spec hash as a name for loose content | a specification is an act with one signer (27 November) | 1 paragraph; 2 sections |
| "Unknown", "pending" as the verifier's answers; "scoped" | the frame's §5 | 41, 4, 1 |

## What was taken out, and where

The plan, the four parts' titles, "Words used", every italic passage and reason, "Parameters", the freeze scenarios and the task table's columns: to the companion's §10 or the record (10.5). Four passages stay in the part as included commentary, by his test: rule 10's (a client decodes before it adopts), rule 22's (a founding rule is a reference implementation), rule 26's (a build and a list of fingerprints signed by one author check nothing), and the client's (publishing proves nothing of any act). The four are listed for the closing pass against his narrowing of the test.

## Settled for other parts

- **"No specification"**: defined once (§2): bytes an act's `spec` names that are not a Development act, or a Development act that is invalid. An act naming such bytes is **unchecked** to every verifier, naming that act (rule 10), which confirms Envelopes' rule 30 and Agreements' 5.2.5 and 5.2.6. A rail Module lacking fields 11 or 13 under a payment cMIP the verifier holds is **invalid**; where the cMIP is not held, unchecked (§3).
- **The declarations slot's kinds**: a cMIP declares the kinds of declaration it defines in field 15 (§3, "Type definitions and declaration kinds"), which Identity's rule 31 and Money's tasks 16 and 17 read. The field's number is the scribe's, to check.

## The waiting lines

44 marks on 42 lines of the frame and the five parts, each confirmed or corrected in place and nothing else of theirs touched (the companion's 10.10, line by line; the check confirms the 42 changed lines are these).

| Part | Confirmed | Corrected |
| --- | --- | --- |
| The frame | 4 | 3 |
| Identity | 2 | 4 |
| Text | 0 | 2 |
| Envelopes | 6 | 5 |
| Money | 5 | 3 |
| Agreements | 2 | 8 |
| In all | 19 | 25 |

The corrections of substance: the frame's §2 definition of a specification (named by fingerprint; this document by one computed from its text; every other by the act id of its Development act, its words a Text act); the frame's §5 last bullet ("void" was never a word of draft 12; "unknown" is unchecked); each part's `IDENTITY`, `TEXT`, `ENVELOPES`, `MONEY`, `AGREEMENTS` line (set out and not settled); Envelopes' type table (rule 28 is Envelopes' own, not written); Envelopes' key-exchange specification (no kind now); Money's unit (the collision named); Agreements' E28 (a pair's `spec` is a fingerprint, the stand-ins stay until the codemeister moves them); Agreements' 5.8.4 (field 14); task 18 (how a cMIP names a part of a body: not given). Left for the closing pass: 53 marks on 50 lines of the whole document, listed in the companion's 10.12 with what each waits on, none of them "waits on Development".

## Draft 12's answer words

In the frame's §5 list or stopped: "unknown" (41 in draft 12) is **unchecked** everywhere it was a verifier's answer; "pending" and "unknown" as a verification rule's output and a rail's answer are the specification's own words, which a Module gives and Money's part reads (the frame, §5; Development, rule 22): not this part's answers; "scoped" (1) was commentary and is not written; "void" (0) was never a word of draft 12, and the frame's §5 is corrected. Nothing stopped.

## The tasks

Development hands no task to cMIPs; the frame's §6 is the one table (1 to 3 Identity's, 4 Text's, 5 and 11 Envelopes', 6, 16 and 17 Money's, 18 to 24 Agreements'; 7 to 10 and 12 to 15 never reused); field 2 declares by those numbers.

## The header's four lines

D1 `cmip` (the cMIP's `mspec` and the field it sits in; a specification's own act one D group, D1 `this act`), D3 `tasks` (every task declared), D4 `fee` (field 7, for information), D5 `parameters` (the form not given, §6); D2 unused. C5's entries after `implements` or `replaces`: the scribe's words, to check.

## Citations to change

Twelve, in the companion's 10.11: Agreements' E28 and §6 (corrected in place; encoding 3's `SPEC_DRAFT_26` and the vectors' stand-ins stay until the codemeister moves them); Money's §2 "Unit" and M4 (the unit's name: Text act or specification act, to check; not edited); Envelopes' §2 "Media type" (one of three words, not edited); header 2's D lines, routes row and nine "must add" rows (written or marked open); the audit's rows D1 to D19 (which hold and which no longer); the transport research's lean (not taken: a kind of its own); the MOR2 study's 2.3 and 2.5 (written; named); the Dubs' stand-in rows (DubLaw D1 to D4, DubPay D1 to D7, DubWeb 4, 7 to 10, 21: each given its place); draft 12's own table (the record).

## Open

The part's §6, fourteen items: one document, one fingerprint; the numbers of fields 14, 15, 16 and kinds 9, 10; the form of D5's translation; how a cMIP names a part of a body; a need that depends on parameters (field 14); rule 8's answer where the cMIP is held; which name an amount gives its unit; which word names what a bake's field 0 names; C5's words; the profile of the frozen machine; how a specification's text states for people what its fields declare; a key-exchange specification for sealing (none, his line of 6 December); length bounds.

## Flaws found

Named, not resolved; each goes to the batch.

1. **The frame's §6 against Development's fields**: "Every field of an act that names a cMIP is a task, and nothing else is", yet fields 4, 5 and 8 of a specification name cMIPs and are no task (the part's §5 says so, to check). The stranger found it too (its 8.3). The frame's line is not marked waiting and was not edited.
2. **Three words for one thing**: what a bake's field 0 names is a cMIP in the frame's §6 (a socket), a Module in Envelopes' §2, and a media type of its own kind in draft 12 (kept, kind 3).
3. **The unit's name**: Money names a unit by its Text act's id (§2, M4); Development names every specification by its own act's id. Which an amount names is open (§6); Money's lines are listed, not edited.
4. **"Void" in the frame's §5**: listed as a draft 12 word; draft 12 never uses it. Corrected on the waiting line.
5. **Unchecked against invalid for a held malformed specification**: draft 12 decides "unknown", so unchecked; the frame's definition of invalid ("a rule the verifier can apply shows it") pulls toward invalid where the verifier holds the bytes. Written as draft 12 decides, with the frame's qualifier (rule 10); listed.
6. **The direction rule's wording** (the frame, §3, line 39): "no layer's verdict waits on Development", while rule 8 and Agreements' 5.8.4 make a verdict depend on reading a specification's fields 2 and 14. The sentence means a verdict does not wait on Development's *verdict*; a reader who did not know that read it the other way (the stranger's 2 and 8.2). Not edited: the frame's.

## For the codemeister

- Field numbers 14 (needs), 15 (kind-defs), 16 (layers) and kinds 9 (relay program), 10 (client) are the scribe's; kinds 6 and 8 and fields 1 and 10 are not given and never reused; field 9 is a hash (an act id), not `tstr`; field 2 is `[+ uint]` by the frame's numbering; `implements` (field 5) is a cMIP's act id or the MIR's fingerprint.
- `Spec::mir_file_hash` and `mir_content` (`{ 0 => 4, 9 => text }`) stand unchanged; the file rule (one final line break, not part of the text) stands.
- Encoding 3's `SPEC_DRAFT_26` and the pair's `spec` stand-ins (E28) are spec hashes of draft 12's form; a pair's `spec` becomes a 32-byte act id or the document's fingerprint when moved. Nothing moved by this pass.
- A unit's name on an amount: Text act id (Money today) or specification act id (Development): wait for the answer before touching Money's vectors.
- "No specification" and rule 8's answer: unchecked where not held; invalid where held and the frame's §5 applies; to check before coding either.

## For the Dubsar Suite

- A relay program (kind 9) and a client (kind 10) are specifications: signed by their maker, named by act id, their words a Text act, each build a new act naming the earlier in field 8. The core reads nothing of them.
- A community's client tag goes in `refs` (Envelopes, rule 20): every act carries it; the core vouches for none of it.
- The chapter-forking Module: what it needs is set out in the companion's 10.3; the first answer there gives each part a name under the one fingerprint without a rule.
- The Dubs' stand-in rows naming Development: each given its place (the companion's 10.11); DubPay D6 (a clock Module) is an anchoring Module under Envelopes' task 11; DubPay D7 (a use record) is an act of a kind the cMIP defines, the core has none.

## FOR THE CLOSING PASS

- The 53 marks on 50 lines of the whole document, by part and line, each with what it waits on (the companion's 10.12); the six part heads say what their marks mean and wait on the pass to say the document is whole.
- The frame's §6 sentence on fields naming cMIPs (flaw 1), the frame's §3 direction sentence (flaw 6) and the frame's §3 word "taken" (the stranger's 8.1: used, never defined in bold).
- The media type's three words (flaw 2); the unit's two names (flaw 3).
- The four included commentaries of the part, against his narrowing of the test.
- Each part restates the frame's answer words in its §2 and lists "Length bounds" in its §6: the parts' pattern, not a double definition; to confirm once.
- The payment cMIP (task 6) is named by no socket field of any act, only by a rail Module's field 5 (the stranger's 3): Money's and the frame's to confirm.
- Agreements' A1 translation uses `under` as a word of the spot (line 1788): not the retired field; to confirm the word.

## What needs a choice

One batch for the MOR lead, `docs/lead/principles.md` applied before each; lean and principle line on each; those only he can answer set apart at the end, with no lean.

1. **Rule 8's answer where the cMIP is held** (§6): invalid, or unchecked. Lean: invalid, 70. Principle: "Whatever the verifier can do alone is always best."
2. **A need that depends on a cMIP's parameters** (field 14; Agreements, 5.8.4): declared in bytes in every case, with the parameter-dependent need the cMIP's own answer in its socket. Lean: as written, 75. Principle: "Are you creating rules for exceptions that are covered by logic?"
3. **Which word names what a bake's field 0 names**: cMIP, Module or media type. Lean: a Module under the frame's §6, the kind kept as draft 12's word for it, 55. Principle: "please, use my language".
4. **Which name an amount gives its unit**: the specification's act id (as every specification) or the Text act's (Money today). Lean: the specification's, 65, unless the lead reads it as changing Money's rule; then his. Principle: "Nothing is ever updated, it’s new acts." (one name for every specification).
5. **The numbers of fields 14, 15, 16 and kinds 9, 10; C5's words**: the codemeister's to confirm. Lean: as written, 80. Principle: the encoding's.
6. **The subjects judged not the core's** (the table above): keep each at the bare minimum, or remove. Lean: keep rules 13, 15's first sentence, 17, 20, 22 to 24 (50 and above); the rest are a way of using the blocks. Principle: "MOR used to specify all this, not anymore. It gives the language for others to chose the specs they operate under."
7. **The four included commentaries**: keep or cut. Lean: keep rule 10's and the client's, 65; rule 22's and rule 26's, 50. Principle: "only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it".
8. **The frame's §6 sentence** "Every field of an act that names a cMIP is a task" against fields 4, 5 and 8: reword the frame's sentence (a field that names a cMIP *as the answer to a question*) or exempt Development's fields in its §5. Lean: the frame's sentence, 60. Principle: "Are you creating rules for exceptions that are covered by logic?"
9. **The direction rule's wording** (the frame, §3): add "Development's verdict" or leave. Lean: leave, 55; the sentence already says a layer reads what Development defines. Principle: "you guys keep inventing problems where there are none."

*Only he can answer, set apart, no lean:*

- **One document, one fingerprint**: what an act's `spec` names when the layers are parts of one document, and whether each part keeps a name under it (the three answers set out above and in the companion's 10.3).
- **The kinds 6 and 8**: that the MICS document and a MIP are gone as kinds follows from "a single document"; to confirm in his words.
- **Field 12** (the proof-of-delivery checker's flag): the one field the session would have removed; his line decides.

## The check

`check.py` in the scratchpad, over the whole document at b7f425b9: 21 lines pass. Rules 1 to 27 written by number, 19 named as not written. In the part: "six hashes" 0, "cloning" 0, "clone" 0, "collective" 0, "clock" 0, "time" 0; "succession" 1 (the head's sentence retiring it), "MICS" 1 and "MIP" 1 (the kinds paragraph naming the retired kinds); "void" 0, "scoped" 1 and "pending" 1 (the answer-words paragraph), "unknown" 3 (that paragraph, and rule 22's rail word). "`under`" as a field only in the frame's wording (Agreements' A1 uses the word of the spot, listed). No bold term defined twice, the parts' restatement of the frame's answers and "Length bounds" being the parts' pattern, listed. No draft 12 answer word in bold. The part quotes him nowhere directly; its two ledger headings are word for word; the companion's quotations of him checked against the ledger, the principles and the ground, all found; seven quotations of texts made exact in stage 3. No task table in the part. No key, address, port, URL or trailing space in `MIR.md`, `MIR-companion.md` or this file; the author written as "Nobody, allegedly" wherever named. Only `docs/mir/` touched since 4b21bc72; the frame and the five parts changed at 42 lines, all of them waiting lines.

*Standing check*, every bold term and answer word against "please, use my language" and "core speaks core": the part's defined terms are Creator, Adopted, Verification rule, The frozen machine and its profile, No specification, Xtype, Relay program, The MIR's fingerprint, Test suite, and the answers (Not a Development act, Invalid, Unchecked, Not valid, Valid, Shown, Fork). Human words used as core terms, listed: "adopted" (draft 12's, his "opt-in" being the rule's word); "creator" (draft 12's); "xtype" (draft 12's coinage, kept); "relay program" (his, 29 November, through the transport research); "fingerprint" (the frame's); "profile" (draft 12's); "kind" (draft 12's). None is new to this session but "relay program" and "client" as kinds, both his words.

## The counts

Draft 12: 494 lines, 9,427 words, 27 rules. The part: 251 lines, 7,868 words, 26 rules written (rule 19 named), 17 definitions in §2, 11 kinds (0 to 10, 6 and 8 not given), 16 fields of a specification (0 to 16, 1 and 10 not written), no task. The whole MIR: 2,181 lines, 60,711 words, six parts and a frame; 53 marks left for the closing pass. The companion: 1,760 lines.

## The stranger's eight answers

A fresh reader (Opus 5.5), given only `docs/mir/MIR.md` at b7f425b9, having seen neither draft 12, nor the ledger, nor the prompt; read whole in seven parts. Answers 1 to 6 summarized; 7 and 8 in full, as the prompt asked. Nothing of the part was changed on them: what they found needs a choice or is another part's, and is listed above.

1. **What MOR is**: a protocol in which people sign small records, acts, passed through relays; "the law where bytes can prove it"; one signer per act, named by hash never by place; six layers; verifiers answer from a closed list; a missing act is never a yes or a no; the core states the bare minimum and the rest is cMIPs and Modules; guarantees no cMIP may break; relays untrusted; nothing updated, a successor changes the prefix. Ten sentences, all right.
2. **What Development is**: "the grammar in which everything built above the core is written"; one act, the specification, its kinds, its naming, adoption, the frozen machine, the MIR's fingerprint, the prefix. Why every layer reads it: every act names its specification; it listed each layer's reading rightly. It could not reconcile the frame's direction sentence with rule 8 and 5.8.4 (flaw 6).
3. **How a cMIP comes to exist, is named, is checked**: Text act first, then the specification act of kind 0 with field 2; named by its act id; adopted by opt-in; sockets name it by fingerprint; rule 8 counts only declared tasks, invalid where held (marked to check), unchecked where not; rules 7, 20 and 22 confine it. It noted that nothing checks a cMIP's behaviour against its declaration beyond the socket (true: the core cannot), that rule 22 cannot be used until a profile is published (true), the frame's §6 collision (flaw 1), and that the payment cMIP is named by no socket field (Money's, listed).
4. **A specification that cannot be found**: unchecked, naming it; cited the frame's §5 and rule 4, Envelopes' rule 30, Development's §2 and rule 10, Agreements' 5.2.5 and 5.2.6; noted invalid wins where another rule applies, and that "cannot be found" and "not adopted" are not told apart (draft 12's decision: both unchecked).
5. **A client**: the network can know the acts it signs, what a relay sees of a private act, a published client specification and a reference in `refs`; it cannot know which client made an act, nor whether a client obeys any rule marked client conformance; transport unspecified. Right, with the citations.
6. **Leaving for a successor**: the prefix rule; an identity by its end, nothing it signs after counts, an end moves nothing; agreements dissolved here, new Terms there, obligations stand; money settled here or stays owed. It asked what happens to payments to an old payee pointer after the end, how a successor proves continuity, and whether anyone acts for the ended identity: Identity's and Money's, listed for the closing pass.

7. **One rule per part it could not apply from the document alone** (in full):

> A problem across all parts first: every act must name its specification by fingerprint, but the values `IDENTITY`, `TEXT`, `ENVELOPES`, `MONEY`, `AGREEMENTS` and `DEVELOPMENT` are "not settled" (frame §9; Development §6). From the document alone I could not compute a single real act id.
>
> - **Identity.** Homeless procedure step 4, third case (l.745), and "Re-homed without audit" (l.771): a home counts as gone when "the verifier itself has tried and failed to reach the home". I would need: the transport, meaning how a home is queried, which is "transport's, which is not specified" (Identity §6); a definition of what counts as a failed attempt (how many tries, how long, from where). (Also: task 1, "Identity proofs and credentials", has no field in any Identity format that names its cMIP.)
> - **Text.** The bound on a text format (§5, l.912): it "may hide only its own markup: the characters its specification declares as markup, in the positions it declares them". I would need: a form for that declaration, which no field of a Development specification provides; definitions for terms like "an amount" and "a block" inside plain text; the Unicode 17.0 tables for rule 12 and rule 5's categories, which are outside the document.
> - **Envelopes.** Task 11, anchoring (§5, l.1264–1266): "Did this act exist by this point?" I would need: the anchoring cMIP and its Modules; what "a point" is ("it is the Module's"); how an anchoring is identified (Agreements key 9's "32 bytes" — "what they identify is the anchoring task's"); how a commitment "an act determines" is computed ("to check"). (Also: `XWING`, the hash of the X-Wing draft, is not yet written in.)
> - **Money.** Every rule, in practice, because the type numbers of the payee pointer, invoice, receipt and invoice end, and all their field keys, are "the encoding's" and are not given (Money §3, l.1337; §6, l.1543). Draft 14's are explicitly not carried over. I would need the encoding. Rule 5 and rule 11 also need a real rail Module and payment cMIP. And whether a unit is named by its Text act's id or its specification's id is "to check" (Development §6).
> - **Agreements.** 5.5.3, dissolved or not dissolved: it depends on whether every open obligation is "met or not met, as the body's cMIP answers (task 18)". I would need: an actual body cMIP; a way for a cMIP to name a "part" of the words, which is "not given" (task 18; Development §6); an anchoring definition, if the Terms name one.
> - **Development.** Rule 22, the one frozen machine: to run any verification rule I would need the "profile" (memory size, input and output encoding, entry point). It is "published after the freeze", and until then "no verifier reads field 6". The field numbers 14, 15 and 16 and kinds 9 and 10 are also "the scribe's, to check".

8. **The ten sentences it understood least** (in full; none of Development's):

> 1. l.41: "Such a rule holds only in a client that is not taken; the bytes cannot tell." Not understood: "taken" is never defined. I guessed it means compromised or seized, but the document does not say.
> 2. l.39: "Development is read by every layer, and gives no verdict on another layer's act: a layer may read what Development's part defines, and no layer's verdict waits on Development." Not understood: Agreements 5.8.4 and Development rule 8 make a verdict (invalid or unchecked) depend on reading a Development act's fields 14 and 2. That seems to be exactly a verdict waiting on Development.
> 3. l.76: "Every field of an act that names a cMIP is a task, and nothing else is: a field that names a relay, a Module or an act is not a task." Not understood: a cMIP is itself named by the act id of a Development act, so a field naming a cMIP also names an act. Development's fields 4, 5 and 8 name cMIPs but are said not to be tasks.
> 4. l.47: "Acts of Identity, which are universal on the protocol, and acts of Text, which are text, need none (to check)." Not understood: "universal on the protocol" is not defined, and I could not tell why it exempts Identity acts from linking to a text.
> 5. l.618: "A home receipt that counted toward the home rule at a position (the rotation it names counting there by it, the operator's later rotations left aside) keeps counting there whatever the operator's later rotation keeps, disowns or, by an escape, abandons, and stays **valid**, every answer naming this check." Not understood: the parenthesis seems circular (it counted because the rotation counted by it), and I could not tell how a verifier decides "counted" while leaving later rotations aside.
> 6. l.672: "At a position: the end of what is held; then a fork, where two or more homeless rotations there are final; then evidence that cannot be judged; then a fork, where the fork is under the home rule (rules 40 and 44, and rule 4's two rotations served at a self-hosted identity), or between homeless rotations there that are still provisional; then none counts yet." Not understood: how two homeless rotations at one position could both become "final", and why that fork is ranked differently from a provisional one.
> 7. l.1266: "An anchoring may be of a commitment naming its act: a hash the act determines under the specification that defines it, so that the proof shows that what the commitment binds existed by that point, the act itself being written later (to check: the companion, 7.4)." Not understood: how a commitment can "name" an act that does not exist yet, and what "binds" means here.
> 8. l.1455: "Where the payee's chain declares a custody cMIP, that cMIP answers which receipt counts after a change of the chain key, for a vault (task 17) (to check)." Not understood: rule 5 already decides when a receipt counts, so I could not see when a receipt would stop counting after a chain-key change, or what the custody cMIP overrides.
> 9. l.1844: "Where they name none, knots alone order them (5.13): the later is shown after the earlier where, counting only its signatures not shown after the earlier's acts, it does not meet the ending condition." Not understood: the double negative and the phrase "its signatures not shown after the earlier's acts". I could not work out which attempt is called "later", or why failing the condition shows order.
> 10. l.1899: "It is **not shown** as after them where, counting every act held but those shown after it, they are not enough." Not understood: what "they" refers to, and how leaving out acts shown after it turns into an answer about order.

## The hashes

Of `docs/mir/MIR.md` as committed at 2c9691b1 and unchanged since (stages 2 to 4 touched the companion and this file only), computed last, after every other edit:

- tagged, by `Spec::mir_file_hash` (`tagged_hash("MOR/spec", { 0 => 4, 9 => text })`, a scratch crate on `core/`): `77cbfb9c79072541982b0b69e11ea81ffc8f920a2d5f7f7ec355b50745c86dbd`
- plain, by `sha256sum`: `c602f37b563241372789cd3c4d1964753fdfdbaa562707c983198ba6ffa09550`

The tool was checked first on 4b21bc72's file, giving A3's two hashes (`c0e5a1da…` and `4068b451…`).
