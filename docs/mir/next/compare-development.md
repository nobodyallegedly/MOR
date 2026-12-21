# The first compare: Development, fresh draft against the current chapter

*A fresh session's read of the current chapter (docs/mir/MIR.md, lines 2004 to 2233) against the first draft of the new one, before the restore. A record of work, no decision. The restore was written from its descriptions.*

REPORT: Development, the CURRENT chapter (docs/mir/MIR.md lines 2004–2233) compared with the NEW one (docs/mir/next/MIR.md lines 1455–1678). I changed no file. Line numbers marked "cur" are in /home/user/MOR/docs/mir/MIR.md and those marked "new" are in /home/user/MOR/docs/mir/next/MIR.md.

The two CDDL blocks are word for word the same, comments included. All the differences are in the prose, the tables, the verdicts and the rules.

======================================================================
1. THE NINE HEADINGS (§4)
======================================================================

CURRENT §4 (cur 2139–2211):
| # | heading | rules |
|---|---|---|
| 4.1 | A specification, named and frozen | 1, 2, 3, 4, 5 |
| 4.2 | Tasks | 6, 7, 8, 9 |
| 4.3 | Adopting | 10, 11, 12 |
| 4.4 | Signing what a rule computes | 13 |
| 4.5 | Usage | 14 (not written), 15, 16 (not written) |
| 4.6 | Discovery | 17 |
| 4.7 | New act types | 18, 19 (not written), 20, 21 (not written) |
| 4.8 | Verification rules | 22, 23, 24, 25 (not written) |
| 4.9 | The root and a successor | 26, 27 |

NEW §4 (new 1578–1654), with `###` headings that carry no numbers:
| heading | rules |
|---|---|
| Named, typed and signed | 1, 2, 3 |
| Never updated | 4, 5 |
| Tasks | 6, 7, 8 |
| Modules | 9 |
| Adoption | 10, 11, 12 |
| The client | 13 |
| Evidence and discovery | 14 (not written), 15, 16 (not written), 17, 18 |
| Rules a specification publishes | 19 (not written), 20 ("Not written here"), 21 (not written), 22, 23, 24 |
| The names of this document | 25 (not written), 26, 27, plus an unnumbered closing paragraph listing the answers (new 1654) |

Rules now under a differently named heading:
- 4 and 5: from "A specification, named and frozen" to "Never updated".
- 9: from "Tasks" to "Modules".
- 13: from "Signing what a rule computes" to "The client".
- 14–16: from "Usage" to "Evidence and discovery".
- 17: from "Discovery" to "Evidence and discovery".
- 18: from "New act types" to "Evidence and discovery".
- 19–21: from "New act types" to "Rules a specification publishes".
- 22–24: from "Verification rules" to "Rules a specification publishes".
- 25: from "Verification rules" to "The names of this document".
- 26 and 27: from "The root and a successor" to "The names of this document".
- The current list of answers sits in §2 (cur 2029–2039). The new one is at the end of §4 (new 1654).

======================================================================
2. EVERY RULE BY NUMBER
======================================================================

**Rule 1.** Current: 4.1. New: Named, typed and signed. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "A specification is named by its act id (the frame, §3), and its creator is its signer: names cannot collide, and there is no registry. What its text says is what the specification says; what its fields declare, a verifier reads from the act (§3). This document is named by its one fingerprint (rule 26), and by nothing else."
- Found in the new text: named by its specification act's act id and by nothing else; this document is named by its root.
- Added in the new text:
  - The specification is named "not by the hash of its words, not by a word in them, not by where it is found".
  - A verifier "MUST read the specification from the specification act it holds under that act id, or from the chapter's text it ships … and from no other copy, list or place"; where it holds neither, every question is unchecked.
  - "Two specification acts whose words are one text are two specifications … a verifier MUST NOT read one for the other".
  - An act naming a non-specification is unchecked.
  - "Each chapter by the name rule 26 computes" (current puts this in rule 26).
- Left out of the new rule: "names cannot collide, and there is no registry" (the registry is in new rule 17). Also "What its text says is what the specification says". Against that last sentence, new §3 (new 1481) says "what the words say is read by people and by no verifier", while new rule 2 has a verifier read a type's format "by the format that specification's words give".

**Rule 2.** Current: 4.1. New: Named, typed and signed. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "Every act names its type within the specification that defines it (the frame, §3). Two specifications never define the same type: a type is a specification and a number. The types a specification defines are those its text defines, as a verifier implementing it knows them; field 3 only lists them. An act whose type its specification does not define, or whose payload is not in the form the specification gives it, is not an act of that layer, or of that cMIP, wherever the specification is implemented (Envelopes, rule 30)."
- Added in the new text:
  - A type is "numbered within its specification, from 0".
  - The verifier "MUST read an act's `type` under the specification its `spec` names … and under no other".
  - "an act is never not an act of a specification for want of an entry there" (field 3).
- Left out of the new rule:
  - The explicit "or whose payload is not in the form the specification gives it". The new text only says the act is read "by the format that specification's words give".
  - The qualifier "wherever the specification is implemented".
- New wording of the verdict: "not an act of that specification, said as the frame says (§5, not an act of that layer)".

**Rule 3.** Current: 4.1. New: Named, typed and signed. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "A specification is its creator's by the signature of its act, and by nothing inside it: no field names a creator, and field 1 is not written. A specification whose act its creator's rotation left out or disowned is **not valid** as its creator's (Identity, rule 34), and is shown so; it keeps its name, and a client that adopted it chose to (rule 11). This document has no creator (rule 26)."
- Changed: the creator is now "its signer or, where it carries `for`, the agreement named". In the current text the creator is the signer only. Current §1 says of `for`: "Development reads nothing in it, and answers shown, naming the agreement".
- Added in the new text:
  - "No field of a specification names its creator, its authors or a name: a verifier MUST read who published a specification from the act's signature and `for`, and from nothing in its fields or its words."
  - "Anyone MAY publish a specification; the core asks no standing of a creator".
- Left out of the new rule:
  - The verdict "**not valid** as its creator's … and is shown so; it keeps its name, and a client that adopted it chose to". The new text only has "a specification's standing is its act's (Identity, rule 34)"; new rule 4 says "this part says nothing of the acts made under a specification whose act was left out or disowned (open: the lead)"; the closing answers list "Not valid: … whatever Identity's rule 34 makes not valid".
  - "This document has no creator" does not appear anywhere in the new chapter.

**Rule 4.** Current: 4.1. New: Never updated. Verdict: FOUND, with additions.
- Current text: "A changed specification is a new specification, with a new name (the frame, §1). The earlier one stays exactly as it was."
- Added in the new text:
  - No act withdraws, replaces, amends or ends a specification, and no field names one it replaces.
  - The verifier MUST read an act under the specification "as that specification stands, whatever its creator published later".
  - A later specification naming an earlier one in field 4 "relies on it and replaces nothing".
  - An act under the earlier one is "unchecked to a client that has not adopted it and never invalid for its age".
  - Rotations are left open (open: the lead).

**Rule 5.** Current: 4.1. New: Never updated. Verdict: FOUND WITH A DIFFERENCE. The two texts decide largely different things.
- Current text: "Every act made under a cMIP or a Module is in the core's shape (the frame, §3), and what is agreed under one is in the core's words (Agreements, §3): what rests on a fading specification is taken to another by new acts, never by changing the old (the frame, §1; rule 12)."
- New decides:
  - "A format is defined in a specification's words, never in a Module's code, a machine's included."
  - A verifier MUST read a Module's declarations, including fields 5, 11 and 13, "from that specification act and never from the Module's code (Money, §2)". In the current chapter that idea is in §3, cur 2105: "The payment cMIP reads both from the Module's specification, on behalf of a verifier, never from its code".
  - An unadopted Module that a specification leans on leaves the act readable, and only what the Module computes is unchecked.
- Not in new rule 5: "in the core's shape"; "what is agreed under one is in the core's words (Agreements, §3)". The "new acts, never by changing the old" part is in new rule 12.

**Rule 6.** Current: 4.2. New: Tasks. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "Every task has one number, in the frame's table (the frame, §6), and a number is never reused. A cMIP declares each task it fills by that number, in field 2. A successor protocol may add tasks with new numbers; this document's never change."
- New: the verifier reads each field 2 entry as the frame's task of that number. It "MUST count the cMIP for no task on an entry that names a number the table does not give (open: the lead)". That is a new decision.
- "Never reused" is the frame's in the new text (new 204).
- Left out: "A successor protocol may add tasks with new numbers; this document's never change."

**Rule 7.** Current: 4.2. New: Tasks. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "For each task, the part of the layer that defines it states its one question, what the cMIP accepts and what it produces (the frame, §6). A cMIP that fills a task MUST accept everything the task requires and produce only what it allows; what it produces is taken by the layer whose socket it is, in that part's words."
- New turns it into an obligation on the verifier: put the stated question, and take "only what it says the task produces, given in the frame's words with its ground". It adds that a cMIP's own words change nothing of what is put to it, and an answer to a question not put is no answer.
- Left out: the cMIP's obligation "MUST accept everything the task requires".
- Changed: "in that part's words" becomes "in the frame's words with its ground".

**Rule 8.** Current: 4.2. New: Tasks. Verdict: FOUND WITH A DIFFERENCE. The verdict changes.
- Current text: "A verifier counts a cMIP only for the tasks its specification declares in field 2, a guarantee no cMIP may break (the frame, §6). A cMIP named in a socket of a task it does not declare fills that socket with nothing: where the verifier holds the cMIP, the act that so names it is **invalid**, naming the cMIP and the task, since no act the verifier does not hold could make the cMIP declare it (the frame, §5); where it does not hold the cMIP, **unchecked**. One cMIP per socket (the frame, §6)."
- New verdict: the verifier "MUST ignore any answer the cMIP gives for it … and answers the socket's question unchecked, naming the cMIP and the task it does not declare (open: the lead)". So where the cMIP is held, the current text makes the act invalid and the new text makes only the socket's question unchecked (also new §6, 1674).
- Added in the new text:
  - The tasks are read only from field 2, "never from the words, from the header's D3 or from the sockets".
  - "A cMIP named at the inside's `spec` of an act of its own type declares no task by it".
- "One cMIP per socket" is not in the new rule. The frame has it (new 193: "A socket MUST name at most one cMIP").

**Rule 9.** Current: 4.2. New: Modules. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "Several Modules may work at once under one cMIP (several rail Modules under the payment cMIP, one per rail: Money, §2), each naming that cMIP in field 5. A Module that works under this document with no cMIP (a key Module: Identity, §5) names this document, or a chapter of it, in field 5. A Module is a specification: it signs nothing, holds nothing and is paid nothing by itself; the identities acting under it do (the frame, §6)."
- Found: field 5 names the cMIP, this document or a chapter.
- Added in the new text:
  - The verifier MUST read the cMIP a Module works under only from field 5.
  - The verifier MUST read a Module's answer only under that cMIP's rules, in the Module's own words, kept apart from the frame's.
  - A kind 1 act whose field 5 names a held act that is neither a cMIP nor this document or a chapter "is no Module … what rests on it is unchecked, naming the act". If not held, it is unchecked as to the cMIP.
  - "A socket whose value names a specification of kind 1 names no cMIP", answered as in rule 8 (open: the lead).
  - "A Module is named by the cMIP it works under, or by a layer's part … a socket names no Module".
- Left out of new rule 9:
  - "Several Modules may work at once under one cMIP (… one per rail …)". The frame has "a cMIP MAY name several Modules" (new 193); "one per rail" is not in Development.
  - The key Module example (Identity, §5).
  - "signs nothing, holds nothing and is paid nothing … the identities acting under it do". The frame has the first half (new 195).

**Rule 10.** Current: 4.3. New: Adoption. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "A verifier that has not adopted a specification answers **unchecked** for every act under it, naming the specification, and never signs, pays or accepts under it (the frame, §2); an act signed under a scheme it has not adopted is unchecked in the same way (Identity, rule 9). An act whose `spec` names an act that is no specification (§2) is unchecked to every verifier, naming that act: no client has adopted it, and none can. Where a rule the verifier can apply shows such an act invalid (a text field that is not canonical: Text, rule 1), that is the answer (the frame, §5). A verifier that implements a text whose published specification is no specification has not adopted that specification, since adoption is of a published specification; an act naming it is unchecked to that verifier as to every other."
- Changed scope: the new text answers unchecked "for every question that specification answers, and for no other", where the current says "for every act under it". The new text lists where the specification is named: `spec`, socket, Module, unit, scheme of a signature inside a payload, machine.
- Added in the new text: the checks from the bytes run first; "Holding a specification act is not adopting it"; "MUST NOT answer not valid or invalid for want of adoption".
- Moved: "never signs, pays or accepts" is in new rule 13 for signing, and the frame has "MUST NOT sign, pay or accept anything whose specification it does not implement" (new 27).
- Changed: "an act signed under a scheme it has not adopted … (Identity, rule 9)" has no counterpart. In the new text a kind 5 scheme is only for a signature inside a payload, and a hash scheme on an identity's key is invalid (new 1553; Identity new 313).
- Found elsewhere: the non-specification case is in new rule 1, rule 11 and the closing answers. "Implements a text whose published specification is no specification" corresponds to new rule 11, "bytes that are no specification cannot be adopted".

**Rule 11.** Current: 4.3. New: Adoption. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "A client MAY fetch a specification by its fingerprint, show its text to the user, and adopt it on the user's choice. Adoption is the client's own act, and no verifier checks it."
- New: adoption is "the verifier's own choice: no act, no cMIP, no Module, no relay and no other party adopts a specification for a verifier". The core requires this document, plus whatever each part requires.
- Added: the verifier "MUST adopt only a specification whose specification act it holds and has checked under this part and Identity's, or whose chapter's text it ships".
- Left out: fetching by fingerprint, showing the text to the user, "on the user's choice", and "no verifier checks it".
- The definitions moved the same way. Current §2: "taken it, by its user's opt-in". New §2: "a verifier's own choice … by holding its specification act, or shipping the chapter's text, and implementing".

**Rule 12.** Current: 4.3. New: Adoption. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "What rests on a cMIP moves to another by new acts: an agreement, by a new agreement whose closing pointer meets the old one's ending condition (Agreements, 5.5); never by changing the old (the frame, §1)."
- New: an identity or an agreement moves by new acts that name another cMIP. A verifier reads each act under its own sockets' cMIPs; "an act made under a cMIP stays under it"; dropping an adopted specification means answering as one that has not adopted it.
- Left out: the mechanism "by a new agreement whose closing pointer meets the old one's ending condition (Agreements, 5.5)".

**Rule 13.** Current: 4.4. New: The client. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "*Client conformance.* Before its user signs anything that runs through a rule (a condition, a division of a payment), a client MUST show what the rule computes on a concrete example, with the specification's creator and enough of its fingerprint to tell it apart. The signer approves the numbers the code produces, not the description (Text, rule 6). No verifier can check this."
- New: before signing "an act whose fields name a cMIP, a Module or a verification rule", the client MUST run what that specification computes "of the act", including its verification rules where it holds the machine, and show the result beside the text. Where it has not adopted the specification it "MUST say so and MUST NOT sign under it". Both say no verifier can check it.
- Changed: the current shows the rule on "a concrete example"; the new runs it on the act itself.
- Left out: "with the specification's creator and enough of its fingerprint to tell it apart" and "The signer approves the numbers the code produces, not the description".

**Rule 14.** Not written in either text. FOUND. Current: "Rule 14 is not written (§3, "Numbers never reused")." New: "Not written, and never reused."

**Rule 15.** Current: 4.5. New: Evidence and discovery. Verdict: FOUND, with additions.
- Current text: "The evidence that a Module or a cMIP was used is an act signed by a party, never by the specification, which signs nothing (the frame, §6)."
- Added in the new text: the evidence is an act "that names the specification in a field", with examples (socket, receipt's `rail`, Terms' `relies_on`, `spec`). A specification act "evidences its publishing and nothing more". The verifier MUST NOT read a cMIP's or Module's own output, a relay's word or anything unsigned as evidence.

**Rule 16.** Not written in either text. FOUND.

**Rule 17.** Current: 4.6. New: Evidence and discovery. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "Discovery happens through use. Indexes, catalogues and repositories of specifications are clients and services, built above the core and competing like everything else above it; the core keeps none."
- New: a verifier "MUST rest no answer on a list, index or registry of specifications, however signed". A list "decides nothing"; it is "a cMIP's or a relay's service". Field 5 is read (rule 9). Field 4 is read "for nothing of validity, each entry being its creator's own claim". A commentary on how a specification's act id leads to payee pointers is added (new 1627).
- Left out: "Discovery happens through use"; "competing like everything else above it". Changed: "clients and services" becomes "a cMIP's or a relay's service".

**Rule 18.** Current: 4.7. New: Evidence and discovery. Verdict: FOUND.
- Current text: "A cMIP may define act types for what no task foresaw, built from the core's pieces. Its acts are checked by its own rules, as a verifier that adopted it implements them, with the core's rules beneath (rule 20); a verifier that has not adopted it answers unchecked (rule 10). A cMIP that fills no task is named in no socket; its act types are named in `spec` and `type`, as every act's are (rule 2)."
- The new text says the same in other words: listed in field 3; `spec` and `type`; "fills no socket and asks no task"; adopted means read by the cMIP's rules; unadopted means unchecked; "The frame's checks on every act apply to it".
- Small change: "A cMIP that fills no task is named in no socket" becomes a statement about the act, which "fills no socket".

**Rule 19.** Not written in either text. FOUND.
- Current: "Rule 19 is not written: an agreement names cMIPs in its sockets and nowhere else (Agreements, §3), and Terms have no field for a specification outside them; what rule 19 asked of a client, that it sign nothing under a specification it does not implement, is Envelopes' rule 30 (the frame, §2)."
- New: the same reason, pointing to "the frame's (§2, Client conformance) and Envelopes' (rule 30)".

**Rule 20.** Current: 4.7. New: Rules a specification publishes. Verdict: FOUND WITH A DIFFERENCE. The new chapter moves it to the frame.
- Current text: "A cMIP may add rules, never relax the core's: what no cMIP may break (the frame, §6), and each part's own guarantees, hold whatever a specification says; an act the core's rules make invalid or not valid is so whatever a cMIP answers of it, and a verifier MUST NOT count it as valid under the cMIP."
- New: "Not written here: the frame states it (§6, What no cMIP may break)."
- Frame new 198 says: "A cMIP MAY add rules and MUST NOT relax the core's: where a cMIP's answer and a rule of this document disagree, the rule of this document decides. … Each layer's part names its own guarantees beside these."
- Not stated in those words in the frame: "an act the core's rules make invalid or not valid is so whatever a cMIP answers of it, and a verifier MUST NOT count it as valid under the cMIP."
- New rule 20 does not say "never reused".

**Rule 21.** Not written in either text. FOUND.

**Rule 22.** Current: 4.8 (plus §3, "A rule's bytes", cur 2119). New: Rules a specification publishes. Verdict: FOUND WITH A DIFFERENCE.
- Current rule text: "Where a specification says that anyone can run its rule, the rule is published as a program, and its reference names the machine it runs on, by fingerprint (§3, field 6). The machine is a Module (rule 9). A client that lacks it answers **unchecked**, naming it (the frame, §5)."
- Current §3 text: "A verification rule's binary is a media object of its own, carried by a bake (Envelopes, §3); `bytes-hash` is its work hash, `tagged_hash("MOR/work", binary)` over its complete bytes (Envelopes, §3), and `machine` the fingerprint of the machine the rule runs on (rule 22). A verifier reads both: the binary, to run it; the machine, to answer unchecked, naming it, where it lacks it. The binary's length, its step budget, and what else running it needs are the machine's: no verifier of the core reads them."
- New:
  - A specification "MAY publish any of its rules".
  - The bytes are "a work, found through a bake that carries that work hash and checked against it (Envelopes, rule 21)".
  - A verifier that has adopted the machine and holds the bytes "MUST run them on it, over what the machine's specification says a rule is given, and MUST take the output as the rule's answer … given as the ground".
  - A verifier that has not adopted the machine, or does not hold the bytes, answers unchecked "for what the rule computes, and for nothing else".
  - "no machine is written in the core".
  - Adds a stated cost: "a rule published for a machine few have adopted is unchecked on many devices until the machine spreads."
- Changed: the current condition is that the client "lacks" the machine; the new condition is that it "has not adopted" it.
- Left out: "naming it", meaning the machine, on the unchecked answer. Also the explicit sentence that length, step budget and running needs are the machine's and no verifier reads them. New §6 (1678) only says "what a machine or a relay sets is its own".

**Rule 23.** Current: 4.8. New: Rules a specification publishes. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "Every verifier runs the rule and reaches the same answer, so the published rule decides what the specification checks. The text should match it."
- New: the verification rule decides; the verifier "MUST answer by the rule's output, and never by a reading of the words".
- Left out: "Every verifier runs the rule and reaches the same answer". New rule 24 instead contemplates two runs disagreeing. Also left out: "The text should match it."

**Rule 24.** Current: 4.8. New: Rules a specification publishes. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "Where a rule and its text disagree, the fix is a new specification with its own name; people adopt it by choice. The faulty specification stays on record, its creator's."
- New: the defect also covers "two runs of one verification rule on one machine over one act". It is "no fault of any act": the verifier changes no answer, makes nothing not valid or invalid, "and names it with its answer (open: the lead)". The mending is a new specification (rule 4).
- Left out: "people adopt it by choice"; "The faulty specification stays on record, its creator's" (new rule 4 implies the first half).

**Rule 25.** Not written in either text. FOUND.

**Rule 26.** Current: 4.9 (plus §3 cur 2117). New: The names of this document. Verdict: FOUND WITH A DIFFERENCE.

Current rule text in full: "Below every specification there is one root: the frozen text of this document, named by its one fingerprint, computed from its canonical text as §3 says. Each of its seven chapters, the frame and the six parts, has a name computed from its own text by the same recipe (§3), and an act's `spec` names its chapter. A chapter's text is a cut of the document's text, no byte changed. The frame's begins at the first byte of the document's text; each part's at the first byte of its heading line, `## ` and its layer's name (`## Identity`, `## Text`, `## Envelopes`, `## Money`, `## Agreements`, `## Development`), the one line of the document that is so written. Each chapter but the last ends at the last byte before the line break that ends its last line, which is out, as is the empty line after it: the two line breaks before the next chapter's heading line are in no chapter. Development's ends at the last byte of the document's text. So each chapter's text is canonical text on its own. A client ships the text, or its canonical bytes, and recomputes the fingerprint it accepts and the seven names, so that two clients can differ only about a text, which anyone can read. Every act a client accepts names this document, a chapter of it, or a specification whose text rests on it. This document has no creator. A test suite is named the same way (§3). A text presenting another fingerprint is a different protocol: an act naming it names a specification this document does not (rule 10). *Included commentary. A build and a list of fingerprints are signed by the same author, so checking one against the other checks nothing; a text anyone can read and hash is a root nobody has to take on trust.*"

Current §3 text in full (cur 2117): "This document is named by one fingerprint: `tagged_hash("MOR/spec", content)`, `content` the deterministic CBOR encoding of the map `{ 0 => 4, 9 => text }`, 4 the number of its kind and `text` its whole canonical text (Text, §4.1); a test suite's is the same, with 7. Each chapter of this document is named the same way, with 4 and the chapter's text, cut as rule 26 says. None is an act, and none has a creator (rule 26). The frozen text is committed to the genesis repository as a file of canonical text, save that the file may end with exactly one line break, which is not part of the text: the text is the file's content as UTF-8 with that one final line break removed, if present; a file whose text so read is not canonical text is refused. Anyone MAY publish the text as a Text act, so that it can be fetched as every text is; that act names nothing: the fingerprint names the document."

Found: the same recipe (`MOR/spec`, `{0 => 4, 9 => text}`, deterministic CBOR); the test suite with 7; the root and seven names; a verifier computes them from the text it ships; a `spec` that is one of the seven names that chapter; at most one final line break removed.

Differences:
- **The cut.**
  - Current: a part begins at a `## ` heading, and the two line breaks before the next heading are in no chapter.
  - New: "A chapter begins at the first byte of a line that begins with `# ` … and ends at the byte before the next such line, … its text is those bytes, with at most one final line break removed (open: the lead)".
  - With the new document's layout (a blank line, then `# Next`), the bytes before the next heading end in two line breaks. Removing one leaves a text that ends with U+000A. New Text rule 10 (new 688) says a verifier "MUST refuse … a text string that ends with U+000A".
  - The current text states "So each chapter's text is canonical text on its own". The new text says no such thing, and its cut seems not to give canonical text for chapters other than the last.
  - The new text also says a file "with a trailing space, or two final line breaks, has no fingerprint".
- **Added in the new text:**
  - The constants `IDENTITY`, `MONEY`, `AGREEMENTS` and `DEVELOPMENT`. New §6 says the frame's, Text's and Envelopes' have none (open).
  - "A specification's field 4 or 5 MAY name the root or a chapter."
  - The recipe over another text yields "a test suite's …; another specification's; or a successor's". The current text calls such a value "a different protocol's name".
- **Left out of the new text:**
  - The genesis repository.
  - "Anyone MAY publish the text as a Text act … that act names nothing".
  - "Every act a client accepts names this document, a chapter of it, or a specification whose text rests on it."
  - "This document has no creator" / "none has a creator".
  - "so that two clients can differ only about a text".
  - The commentary.
- Changed: "A text presenting another fingerprint is a different protocol" becomes a `spec` that is none of the seven and no held act "names a specification it does not hold (rule 1)".

**Rule 27.** Current: 4.9. New: The names of this document. Verdict: FOUND WITH A DIFFERENCE.
- Current text: "A protocol that succeeds MOR and reuses its formats MUST use a different tag prefix in every tagged hash (the frame, §3), so that no act of one protocol is valid in the other. Nothing crosses as it is, and nothing is reinterpreted: an identity leaves for a successor by its end (Identity, §4.7); an agreement by its dissolution here, under its own ending condition, and new Terms there (Agreements, 5.5); what is owed is settled here or stays owed here (Money). A successor's specifications have new names."
- New:
  - Every tag begins `MOR/`.
  - A successor has another root, seven names, and a prefix "never `MOR/`".
  - A verifier MUST read an act whose `spec` names no chapter and no held specification act as naming a specification it does not hold, "never as an act of a chapter of this document".
  - "What this version says of a successor is this, and nothing more; an identity's way to a successor is the transfer (Identity, rule 31)."
- Changed: the identity's way out is "by its end (Identity, §4.7)" in the current text and "the transfer (Identity, rule 31)" in the new.
- Left out: "and reuses its formats"; "Nothing crosses as it is, and nothing is reinterpreted"; the agreement's dissolution and new Terms; "what is owed is settled here or stays owed here (Money)"; "A successor's specifications have new names".

----------------------------------------------------------------------
2b. Sentences in the CURRENT §1, §2, §3, §5 and §6 that decide something, and how they fare in the NEW text
----------------------------------------------------------------------

**(a) §1, cur 2012.** "A specification MAY carry `for` (the frame, §4): Development reads nothing in it, and answers shown, naming the agreement (the frame, §2)."
- The new text keeps "Shown: `for`, naming the agreement". But it does read `for`, as the creator (rule 3). That contradicts "reads nothing in it".

**(b) §2, Adopted, cur 2022.** "A client never signs, pays or accepts under a specification it has not adopted, and answers unchecked for every act under one."
- The new Development chapter has only "MUST NOT sign under it" (rule 13). The frame (new 27) has "A client MUST NOT sign, pay or accept anything whose specification it does not implement". That sentence says "implement", not "adopted".

**(c) §2, Relay program, cur 2025.** "A relay program is not the relay: what the program does is its specification's to say; what a running relay keeps, for whom, at what price and for how long is its operator's, in the operator's signed acts and in Terms (Envelopes, rules 26 and 29; Agreements)."
- The new text has only "A relay's claim to run a program is its operator's signed word, in no act of this part" (new 1564).
- The "keeps, for whom, at what price and for how long is its operator's" split is not in the new Development chapter. New Envelopes rule 29 (871) now says those things are "stated as its relay program's statement says". See item 5.

**(d) §2, the answers, cur 2031–2037.** Verdicts that differ from new 1654:
- "a field 11 other than 0 or 1": current gives not a Development act (cur 2105); new gives **Invalid** (1529, 1654).
- "a request rail whose field 13 lacks the payee or the purpose": current gives not a Development act; new gives **Invalid** (1530, 1654).
- "field 13 … outside 0 to 2": current gives not a Development act. New: not listed in any answer. The new field table lists only 0, 1 and 2 as meanings.
- Current invalid verdict: "a Module that lacks fields 11 and 13 and whose field 5 names an act the verifier holds that is a payment cMIP (§3, "A rail Module's kind and binding")", with the reasoning in cur 2105: "no act the verifier does not hold could make it a rail Module".
  - The new text has no verdict for the held case. It says only that where the act is not held, "whether fields 11 and 13 are required is unchecked" (1553). It also calls 11 "required … on a Module whose field 5 names a payment cMIP" (1529).
  - The current also has: "where the verifier does not hold that act, whether the Module is a specification is **unchecked**, and so is every answer that rests on it." The new text has "and so is the Module as a rail Module".
- Current invalid: "a text field that is not canonical (Text, rule 1)". The new answers list has no explicit counterpart; it says "whatever the frame makes invalid of any act".
- Current unchecked: "does not implement the scheme the act is signed under (Identity, rule 9)". The new text has no counterpart, because kind 5 changed (see (g)).
- Field 16 naming a layer the frame does not count: **Invalid** in the new text (1533, 1654). Not in the current text.
- Kind 4 or 7 on an act: the new text says explicitly "not a Development act". The current text says "a kind not listed", and lists 4 and 7 as "An act: no".
- Current Fork: "none of this part's: a specification carries no `objects` and belongs to no chain this part defines (§3). Two specifications naming one `prev` are a matter of the signer's sequence, which Identity checks (Identity, §2 and §4.6)."
  - New: "A specification act carries `objects`, `refs`, `hint`, `for` and `to` as the frame gives them; … reads an entry of `objects` only for a fork" (1479), and "Fork: two acts naming one predecessor of one chain in `objects`" (1654).
  - So the current says a specification carries no `objects`; the new allows them.
- Current Valid: "a specification in this part's format that passes the rules this part applies to it, Envelopes', Text's and Identity's (the frame, §2)." There is no Valid entry in the new list.
- New adds: "Unchecked: a private specification act not opened".

**(e) §3, cur 2055.** "a private specification can be adopted only by those who hold its key."
- New §6 (1677): "whether a specification may be published as a private act is not said (open: the lead)".

**(f) §3, kind line, cur 2051.** "On a list of acts a specification is written `Development, Specification`, then `, ` and the name of its kind as the table below gives it (the frame, §7, C3)."
- New (1480): "an act of this part is written `Development, Specification`". There is no kind-name suffix.

**(g) §3, signature scheme (kind 5), cur 2111.** DROPPED. The new text decides the opposite.
- Current text in full: "A scheme named by fingerprint (Identity, §3) is a specification of this kind, and the fingerprint is its act id. Its text MUST state: its public key's encoding and length, as the bytes Identity's `signing-key` and a signature's `key` carry; its signature's encoding and length, as the bytes a signature's `sig` carries; how a signature is verified over the 32-byte act id, with any context string it uses; which roles it may fill, a signing key, a chain key or both, and, for a chain key, that its commitment is Identity's `tagged_hash("MOR/safety", scheme || key)`, `scheme` being this specification's act id; and test vectors: keys, act ids and signatures, valid and invalid. It MAY carry field 6. A verifier that has not adopted the scheme answers unchecked for every act signed under it, never valid or invalid, whatever the lengths (Identity, rule 9); one that has adopted it verifies as the text says. No kind of this part names a scheme for sealing: the key-exchange specification Envelopes names has none here (Envelopes, §3; §6)."
- New (1553): "A specification of kind 5 defines a scheme for a signature inside a payload, as a cMIP or an agreement defines one …; it names no scheme of an identity's key, and a `scheme` that is a hash in an act's signature or a chain key commitment is invalid (Identity, §3)."
- The list of what the text MUST state is gone. Only the sealing sentence survives.

**(h) §3, unit (kind 2), cur 2107.** Mostly DROPPED.
- Current text in full: "A unit is a specification whose text MUST say: what one smallest, indivisible part of the unit is, which every amount naming it counts (Money, §2); how many smallest parts make the unit as people write it, and the symbol or code a client shows, for display only; and what makes it distinct from any other unit. A verifier reads nothing of a unit but its name, the act id of its specification, as every specification is named (rule 1): two amounts are in one unit only where they name the same specification, and no rule of the core converts between units (Money, §1). Money names a unit so (Money, §2)."
- New, all of it: "A unit's specification names what an amount counts in; its words give the unit's smallest part (Money, §2)."
- Missing from the new text: how many parts make the displayed unit, the symbol or code, distinctness, "A verifier reads nothing of a unit but its name", and "no rule of the core converts between units". New Money 916 keeps "Two amounts are in one unit only where they name the same act id".

**(i) §3, media type, cur 2109.** FOUND. The new kinds table, row 3, has it; the frame (new 193) names "the code that plays a kind of media" as a Module.
- Current text in full: "A media type is a cMIP, kind 0, whose field 2 declares task 5: the cMIP a bake names in its field 0 (Envelopes, §3), the socket of task 5 (Envelopes, §5); the code that plays its bytes is a Module under it. What it must say, and what that Module accepts and produces, is that task's."

**(j) §3, relay program (kind 9), cur 2113.** FOUND WITH A LARGE DIFFERENCE.
- Current text in full: "A relay program is published as a specification, as a cMIP is. Its text says what the program does, in the core's names and no other: for which of the three verbs it answers, lodge, relay and fetch (the frame, §7); what it keeps, acts, sealed containers or media, public acts or private too, of which layers (field 16); the roles it can play, a relay, a home, an inbox or a keeper (the frame, §7; Identity, §2; Agreements, §2); where an act that names, in `refs`, an act it holds is delivered; the grounds on which it refuses a lodge on its own account; and the limits the program fixes. The core decides none of these, and depends on none of them (the frame, §7): it gives the names. A relay program's specification says nothing of a running relay: not its address, not its operator, not its price, not how long it keeps, not whom it serves; those are the operator's signed acts and the Terms it sells under (Identity, §2; Envelopes, rules 26 and 29; Agreements). Transport is not specified (the frame, §7)."
- New (1557–1564): a statement says, for each named relay question (`lodge`, `fetch`, `fetch naming`, `end of list` with the two words `more follow` / `that is all I hold that matches`), whether it is answered, and which kinds of act it refuses. Field 16 gives the layers. "where possible, how" is in its words. Anything not named is not stated, and no verifier reads more into it.
- Missing from the new text: the roles (relay, home, inbox, keeper); where an act naming in `refs` a held act is delivered; the grounds for refusing a lodge; the limits; "in the core's names and no other"; "says nothing of a running relay: not its address … not whom it serves".
- Changed: the verb `relay` is not a relay question.
- New in the new text: `fetch naming` and `end of list`.

**(k) §3, client (kind 10), cur 2115.** Partly DROPPED.
- Current text in full: "A client is published as a specification of its own kind: its text names it and states what it implements, the layers (field 16) and the specifications (field 4); a new build is a new specification. Nothing is added to any other act for it: no act carries a mark of the client that made it, and this part reads none. An act MAY name the client that made it among its references (the frame, rule 6), which say "look at this" and decide nothing. *Included commentary. Publishing a client proves nothing of any act: it cannot show which client made an act, and it cannot make a maker publish. It gives a client a name, by fingerprint, that a person can read before trusting their keys to it, and that a community can point at; a community that wants an act to say which client made it builds that above the core, in the references, and the core vouches for none of it.*"
- New (1564): field 16 names "every layer it acts on among them (Identity, rule 9)", which is a new requirement. "Nothing obliges a relay program or a client to name the cMIPs and Modules it implements; where one does, it names them in field 4."
- Missing from the new text: "a new build is a new specification"; "no act carries a mark of the client that made it, and this part reads none"; "An act MAY name the client … among its references"; the commentary.

**(l) §3, types and declaration kinds, cur 2121.**
- Current text in full: "Both serve discovery only. The act types a specification defines are those its text defines, as a verifier that implements it knows them, and so are the declaration kinds; no verifier checks an act, or a declaration, against field 3 or field 15. A `type-def`'s `payload-schema` is a CDDL rule for the type's payload, under Identity's conventions, naming the shared parts of the formats by the names they carry there; its `name` is what the header's line C3 writes for the type (the frame, §7). A `kind-def`'s `name` is what a client shows for a declaration of that kind."
- Found: discovery only.
- Changed: the conventions become "under the frame's conventions (§3)" in the new prose (1484). The new CDDL comment still says "under Identity's conventions" (1514).
- Missing: "naming the shared parts of the formats by the names they carry there"; "A `kind-def`'s `name` is what a client shows". The type's name in the kind line is in the frame (new 236).

**(m) §3, header, cur 2133.** DROPPED. "A media type in a bake's field 0, a rail Module and the Module an anchoring (the frame, §3) names are each shown by their own layer's line (Envelopes, V1; Money, M2; Agreements, A4), with no D group."

**(n) §3, Line C5, cur 2137.** Changed.
- Current text: "A specification stands on the specification field 5 names: it is an entry of C5, after `implements` and a space (the scribe's word, §6). Field 4 names what a specification relies on for discovery, and is no entry."
- New (1482): the chain line has `implements` for field 5, and also "`depends on` for each entry of field 4 (open: the lead)". So field 4 is now an entry.

**(o) §5, What a cMIP declares, cur 2217.** Mostly found (new 1659, 1531, 1668).
- The current wording "so that a Terms act that lacks one is invalid as Agreements says" is reduced to a reference to Agreements 5.8.4.

**(p) §5, A declaration's kind, cur 2219.**
- Current text: "A verifier that has not adopted the specification answers unchecked for the declaration, and for nothing else of the chain act that carries it (Identity, rule 31). Each part defines its own kinds under its own name (Identity, §4.7; Money, §3)."
- The new text names the parts' kinds (Identity's end, kind 0; Money's three), but does not have the sentence "answers unchecked for the declaration, and for nothing else of the chain act that carries it". New rule 10 says in general "for every question that specification answers, and for no other".

**(q) §6, cur 2229.** "what then follows is the cMIP's own answer in its socket, not Agreements' invalid."
- New (1669, 1531): "what follows is read where the socket is (Agreements, 5.8.4)". The explicit "not Agreements' invalid" is gone.

**(r) §3, cur 2105.** "Where field 13 holds part of the set, Money reads it element by element (Money, rule 11); a proof binding the purpose binds the invoice the payment answers (Money, §2)."
- Not in the new Development chapter. New Money (912, 1044) carries the substance.

**(s) Other sentences: the same thing decided in both texts.**
- Field 2 cannot be required by bytes; numbers never reused; the route to a text; no socket.
- Length bounds (cur 2233 "none beyond the formats'; relays set their own"; new 1678).
- Key-exchange.
- The output of a verification rule is not an answer of the core (cur 2039; new 1654).

======================================================================
3. THE CDDL, FIELD BY FIELD
======================================================================

The CDDL blocks are identical (cur 2057–2083 and new 1492–1518), comments included. The table compares the prose meaning, the requirement and the verdict.

| key | CURRENT | NEW | same/different |
|---|---|---|---|
| 0 kind | uint. Allowed on an act: 0, 1, 2, 5, 9, 10. 4 and 7 are never an act. 3, 6, 8 are not given. Any other value is "a kind not listed": not a Development act. | uint, the same values. 4 or 7, or any other value, is "outside its format", stated explicitly (1522, 1654). | same |
| 1 | not written; carrying it is outside the format | the same | same |
| 2 tasks | [+ uint], ascending, no repeats. Carried "where it fills a task"; "cannot be required by bytes". | The same. "absent, the cMIP fills no task". A number not in the frame's table counts for no task (rule 6, open). | same field. New verdict on an unknown number. |
| 3 types | [+ type-def], discovery | the same, "a verifier reads no format from it" | same |
| 4 dependencies | [+ hash], discovery, "is no entry" of C5 | The same, but each entry is "a knot and its creator's own claim", and each is an entry `depends on` of the chain line (open) | different (header role) |
| 5 implements | hash. For a Module: the cMIP by act id, or this document or a chapter by fingerprint. | The same ("by its specification act's act id"). Required "on a Module". Adds the no-Module verdict when it names a held non-cMIP (rule 9). | same field. New verdict added. |
| 6 rules | [+ rule-ref] | the same | same |
| 7, 8 | not written | not written | same |
| 9 text | hash, required, the Text act | the same | same |
| 10 | not written | not written | same |
| 11 rail kind | uint 0/1, with 13. Another value: not a Development act. Required where field 5 names a payment cMIP. | uint 0/1. "any other value is invalid". Present iff 13 is (one without the other: not a Development act). | different verdict for a value outside 0/1 |
| 12 | not written | not written | same |
| 13 binds | [* uint], ascending, no repeats, from 0/1/2. Out of order or outside 0–2: not a Development act. A request rail lacking 0 or 1: not a Development act. | Ascending, no repeats. Out of order: not a Development act. A request rail lacking 0 or 1: **invalid**. A value outside 0–2 gets no stated verdict. | different |
| 14 needs | [+ uint], keys, ascending, no repeats (Agreements 5.8.4) | The same, "in every case"; parameter-dependent needs are not in bytes | same |
| 15 declaration kinds | [+ kind-def], discovery | the same | same |
| 16 layers | [+ uint], ascending, no repeats, for a relay program or a client | The same. Required "on a relay program or a client" (cur: "MAY carry 4, 16"; new table row 16 says required, while the new kinds table still says "MAY carry 4, 16"). "a number the frame does not count is invalid". For a client: every layer it acts on. | different: a new invalid verdict; new internal tension on required vs MAY |
| any other key | outside the format | "No other key is written" | same |

Sub-forms:
- type-def `[type, name, payload-schema]`: the same in both. The new prose says the frame's conventions; both CDDL comments say Identity's. The current text has `name` be what C3 writes.
- kind-def `[kind, name]`: the same in both. The current text says the name is what a client shows; the new text does not.
- rule-ref `[bytes-hash, machine]`: the same in both. The current text spells out `tagged_hash("MOR/work", binary)`; the new text says "work hash (Envelopes, §2)" and "Envelopes, rule 21".

Kinds table (cur 2091–2101; new 1539–1551):
- The rows are the same except:
  - Kind 4 is named "the MIR" in the current text and "this document" in the new, which adds "the root".
  - Kind 7 is "as the MIR" in the current text; the new spells it out ("with 7 at key 0").
  - The new text adds explicit rows for kinds 6 and 8 ("not given … never reused").
  - The Module row adds "(Money, §2)".
- Common to both: a field on a kind that does not carry it puts the act outside the format.
- The current text also says that a field "absent where its kind carries it" is outside the format. The new text (1535) speaks only of the present-but-not-carried case; the absent case falls to the frame's Closed formats rule on a missing required key.

======================================================================
4. HEADER LINES
======================================================================

| line | CURRENT | NEW | difference |
|---|---|---|---|
| D1 `cmip` | Translates the field that names the cMIP, listed by task (Text 4; Envelopes 5, 11; Money 6, 16, 17; Agreements 18–24), "and inside field 0, `spec`, where it names a cMIP's act type". A pointer, `mspec` form; "on a specification's own act, one group for itself, its D1 written `this act`". | "the field of an act that names a cMIP as the answer to a task, as its layer's part lists its sockets (the frame, §6); and the inside's `spec` of an act whose type a cMIP defines (rule 18)". The form is identical; "on a specification act". | The task list is replaced by a pointer to the frame; otherwise the same. |
| D2 | not used | "not written, and never reused" | same |
| D3 `tasks` | field 2, statement, form identical | the same ("specification act, field 2") | same |
| D4 | not used | not written, never reused | same |
| D5 `parameters` | the form as given | word for word the same | same |

- Added in the new text (1576):
  - D1, D3 and D5 are written in the block of the naming act, one group per cMIP, in field order.
  - "No line translates a specification's kind beyond the kind line, its dependencies, its rules, its needs, its declaration kinds or its layers … the chain line carries the pointers among them."
- In the current text only: the sentence that media types, rail Modules and anchoring Modules are shown by V1, M2 and A4 with no D group (dropped, see 2b(m)).
- Line C5: the current text has field 5 only (`implements`). The new chain line has `implements` and `depends on` (open).
- The kind line: in the current text with the kind name appended; in the new text without (see 2b(f)).

======================================================================
5. CITATIONS FROM THE OTHER CHAPTERS OF THE NEW MIR (lines 1–1453)
======================================================================

There are no hits for "Development, rule n" other than line 878. "Development, §" appears at 869 and 1361. "kind 5" and "field 16" have no hits outside Development.

| line | what the citing sentence expects | provided? (new Development line) |
|---|---|---|
| 19 | Development is layer 5 | yes: field 16 "numbered as the frame counts them" (1533) |
| 25 | Development is read by every layer and gives no verdict on another layer's act | yes (1459) |
| 39 | a specification "published as Development's part says" | yes (1463, rule 1 at 1582) |
| 154 | an act of Development reaches its Text act "by its field 9" | yes (1481, 1528) |
| 184 | Development answers in the frame's words; a verification rule's output keeps its own words, as the ground | yes (1654 "Of what this part gives no answer…"; 1639) |
| 195 | evidence that a Module was used is signed by a party, "as Development says" | yes (rule 15, 1622) |
| 197 | "A cMIP declares the tasks it fills (Development)" | yes (rule 8, 1600; 1523) |
| 200 | a specification's "publishing act is signed, and its signer is read from it (Development)" | yes (rule 3, 1586), but Development reads the creator as signer or the `for` agreement |
| 202 | commentary: a specification is found by fingerprint, its act leads by signature to identity/agreement, and what it names leads on (Development) | yes (rule 17 and commentary, 1626–1627) |
| 231 | Development's acts carry header lines | yes (1566–1576; kind line 1480) |
| 245 | "the form in which a relay program states what it does, on which layer, and which questions of clients it answers, and the names of those questions, in Development's part" | yes (1555–1562; field 16, 1533) |
| 254 | the recipe; "Development's part states to the byte where each chapter begins and ends"; "an act names its chapter at key 0 of the inside" | given in rule 26 (1650), marked "(open: the lead)". Rule 26 speaks of the act's `spec`. The cut seems not to give canonical text (see rule 26). |
| 525 (Identity r24) | a home's acceptance conditions "stated as its relay program's statement says (Development)" | partly: the statement covers the questions answered and the kinds of act refused (1557). It has no place for other conditions; the current text had "the grounds on which it refuses a lodge". |
| 738 (Envelopes) | "a key-exchange specification, of which Development gives no kind" | yes (1553 "No kind of this part gives a key-exchange scheme") |
| 865 (Envelopes r26) | "A relay program states what it does as Development says" | yes (1557) |
| 869 (Envelopes r28) | how a relay program states what it does is "Development's (… Development, §3)" | yes (§3, 1555) |
| 871 (Envelopes r29) | storage and delivery policy (what is held, how long, for whom, price, whose deliveries accepted, whether it passes acts on, kinds refused) "stated as its relay program's statement says (… Development)" | partly: only the kinds refused and the questions answered have a place (1557). How long, for whom, price, whose deliveries and passing on have none. The current Development text said these are the operator's, not the program's. |
| 876 (Envelopes r30) | "A later format is a new specification with a new name, as Development says" | yes (rule 4, 1590) |
| 878 (Envelopes r31) | "how a specification is adopted is Development's (Development, rules 10 and 11)"; a relay program says in its statement that it refuses sealed containers or locked media | yes (1608, 1610; 1557) |
| 906 (Money §1) | of Development, "a rail Module's specification, its fields 5, 11 and 13" | yes (1526, 1529, 1530) |
| 912 (Money) | fields 5, 11, 13 "as Development gives those fields"; read from the specification, never the code; "a request rail Module whose field 13 lacks the payee or the purpose is no specification" | yes (1526–1530; rule 5, 1592). The no-specification result is reached through "invalid" (1654) and "An act that is … invalid under this part, is no specification" (1654). |
| 916 (Money) | a unit is named by the act id of its specification, "the act of Development that publishes it"; its smallest part is given by that specification | yes (1553 "its words give the unit's smallest part"; rule 1) |
| 1034 (Money r6) | the rail Module's specification names the payment cMIP in field 5 (Development) | yes (1526; rule 9, 1604) |
| 1044 (Money r11) | the rail Module's field 13 says what the proof binds | yes (1530) |
| 1068 (Money task 6) | the rail Module's field 5 names the payment cMIP | yes (1526) |
| 1079 (Money §6) | "What a unit's text says is Development's" | barely: 1553 gives only the smallest part. The current text's MUST-list (display ratio, symbol, distinctness) is not in the new text. |
| 1089 (Agreements §1) | of Development, "a cMIP's declaration of the tasks it fills and of what it needs" | yes (1523, 1531, 1659) |
| 1130 (Agreements) | a cMIP or another specification, "as Development names every specification" | yes (rule 1, 1582) |
| 1268 (A1) | the spot's cMIP parameters "shown through the cMIP's own lines (Development)" | yes, as D5 (1574) |
| 1270 (A3) | met / not met, "also beside the body's socket as the cMIP's own lines show it (Development)" | not provided: Development's lines are D1, D3 and D5, none of which shows an answer. 1576 and the frame (231) put answers outside the header. |
| 1274 (A7) | the number of keepers in the cMIP's parameters, "shown through the cMIP's own lines (Development)" | yes, as D5 (1574) |
| 1303 (5.2.6) | the pair's `spec` "names that layer's specification as Development names every specification"; a held act that is "no specification" makes the Terms invalid | yes (rules 1 and 26, 1582, 1650; "no specification" defined at 1654) |
| 1361 (5.8.4) | "(Development, §3, field 14)": the declared needs; unheld means unchecked | yes (1531; rule 1, 1582) |
| 1432 | "A cMIP declares what it needs (Development; rule 5.8.4)" | yes (1531, 1659) |
| 1451 | field 14 of its specification (Development); a cMIP names a part of the words in its own parameters | yes (1531, 1668) |
| 1452 | the pair's `spec`: "a fingerprint, a chapter's name or a specification's act id, as Development names specifications" | yes (1582, 1650) |

======================================================================
6. ANYTHING ELSE A VERIFIER DOES IN ONE TEXT AND NOT THE OTHER
======================================================================

Only in the NEW text:
- A verifier reads a specification only from the held act or the shipped chapter text, never from a copy or a list (rule 1).
- Holding is not adopting (rule 10).
- A verifier adopts only a checked specification act (rule 11).
- After dropping an adoption, it answers as unadopted (rule 12).
- It must run a verification rule on an adopted machine over what the machine's specification says, and take the output as the ground (rule 22).
- It does not change answers on a mismatch, and names the mismatch (rule 24, open).
- It must read a non-chapter, unheld `spec` as a specification not held, never as this document's (rule 27).
- It rests no answer on any list (rule 17).
- Field 16 out of range is invalid.
- A kind 1 act whose field 5 names a held non-cMIP is no Module, and a socket naming a kind 1 specification is answered as in rule 8 (rule 9).
- The relay-question vocabulary.
- New §6 items left open: the private specification act; acts under a rotated-out specification.

Only in the CURRENT text:
- A held cMIP in a socket of an undeclared task makes the act invalid (rule 8).
- A Module lacking 11 and 13 under a held payment cMIP is invalid.
- An act signed under an unadopted signature scheme (kind 5) is unchecked, and an adopted one is verified as the scheme's text says.
- A specification left out or disowned by rotation is not valid as its creator's, and shown so.
- A text field that is not canonical is named as an invalid case.
- The frozen file is read with exactly one final line break, and a non-canonical one is refused (genesis repository).
- "Every act a client accepts names this document, a chapter of it, or a specification whose text rests on it."
- A verifier reads a unit's name only, and nothing converts between units.

Two internal tensions in the NEW text, reported as observed:
- The CDDL comment for type-def says "Identity's conventions" (1514), while the prose says "the frame's" (1484).
- Field 16 is "required … on a relay program or a client" (1533), while the kinds table says "MAY carry 4, 16" (1550–1551).

Nothing in memory bore on this task.