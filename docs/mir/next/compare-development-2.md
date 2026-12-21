# The second compare: Development after the restore

*A fresh session's read of the current chapter (docs/mir/MIR.md, lines 2004 to 2233) against the new one after the restore. A record of work, no decision. The writing session fixed what needed no choice and listed the rest for the lead in the report.*

Read-only compare of CURRENT Development (docs/mir/MIR.md lines 2004–2233) with NEW Development (docs/mir/next/MIR.md line 1455 to the end, 1686). I read the NEW frame (lines 1–252) and checked NEW's citations against NEW lines 1–1453. I changed no file and opened none of the excluded files.

A verdict on the whole: no rule is DROPPED. The CDDL block is byte-identical (checked with `diff`). The main changes are four:
- the signature scheme kind, re-scoped to signatures inside a payload;
- the unchecked-for-the-act's-scheme case, removed;
- many new verifier MUSTs;
- a relay-question list, which is new.

The new reading of the signature scheme follows the NEW frame (§3, §9) and NEW Identity §3, which now make a hash scheme in an act's signature invalid.

---

## 1. Every rule, 1 to 27

(i) means a difference in what a verifier or client does. (ii) means a difference in wording, citation scope or placement only.

| # | CURRENT heading | NEW heading | Verdict |
|---|---|---|---|
| 1 | Named by its act | Named by its act | FOUND WITH A DIFFERENCE |
| 2 | Types by specification | Types by specification | FOUND WITH A DIFFERENCE |
| 3 | The creator's signature | The creator's signature | FOUND WITH A DIFFERENCE |
| 4 | Never updated | Never updated | FOUND WITH A DIFFERENCE |
| 5 | Data formats outlive Modules | same | FOUND WITH A DIFFERENCE |
| 6 | One numbering | One numbering | FOUND WITH A DIFFERENCE |
| 7 | What a task asks | What a task asks | FOUND WITH A DIFFERENCE |
| 8 | Only the tasks it declares | same | FOUND WITH A DIFFERENCE |
| 9 | Modules within cMIPs | same | FOUND WITH A DIFFERENCE |
| 10 | Unchecked until adopted | same | FOUND WITH A DIFFERENCE |
| 11 | Adoption by opt-in | same | FOUND WITH A DIFFERENCE |
| 12 | Moving off a cMIP | same | FOUND WITH A DIFFERENCE |
| 13 | Signing what it computes | same | FOUND WITH A DIFFERENCE |
| 14 | not written | not written | FOUND |
| 15 | Usage is evidenced by a party, never by the Module | same | FOUND WITH A DIFFERENCE |
| 16 | not written | not written | FOUND |
| 17 | No core registry | same | FOUND WITH A DIFFERENCE |
| 18 | New act types need no task | same | FOUND WITH A DIFFERENCE |
| 19 | not written (with reason) | not written (with reason) | FOUND WITH A DIFFERENCE (ii) |
| 20 | Add, never subtract | same | FOUND |
| 21 | not written | not written | FOUND |
| 22 | A rule names its machine | same | FOUND WITH A DIFFERENCE |
| 23 | The rule decides; the text explains | same | FOUND WITH A DIFFERENCE |
| 24 | A mismatch is a bug | same | FOUND WITH A DIFFERENCE |
| 25 | not written | not written | FOUND |
| 26 | One root, seven names | same | FOUND WITH A DIFFERENCE |
| 27 | A successor changes the prefix | same | FOUND WITH A DIFFERENCE |

### The differences, rule by rule

**Rule 1**
- (i) Added: "A verifier ... MUST read the specification from the specification act it holds under that act id, or from the chapter's text it ships ..., and from no other copy, list or place; where it holds neither, ... every question the specification answers is unchecked".
- (i) Added: "Two specification acts whose words are one text are two specifications ...: a verifier MUST NOT read one for the other."
- (i) Added: "not by the hash of its words, not by a word in them, not by where it is found".
- (ii) Moved to rule 3: CURRENT "and its creator is its signer".
- (ii) Moved to the §3 route paragraph: CURRENT "What its text says is what the specification says; what its fields declare, a verifier reads from the act (§3)".
- (ii) CURRENT "This document is named by its one fingerprint (rule 26), and by nothing else." NEW: "This document is named by its root, and each chapter by the name rule 26 computes". The words "and by nothing else" now apply only to published specifications.

**Rule 2**
- (ii) CURRENT "Two specifications never define the same type: a type is a specification and a number" is restated as "one number under two specifications is two types".
- (i) Added: types are numbered "from 0".
- (i) Added: "A verifier MUST read an act's `type` under the specification its `spec` names ... and under no other".
- (i) Added: "a verifier reads no format from [field 3], and an act is never not an act of a specification for want of an entry there". CURRENT had only "field 3 only lists them".

**Rule 3**
- (i) Added: "A verifier MUST read who published a specification from the act's signature, and from nothing in its fields or its words; `for` is shown ... and read for nothing".
- (i) Added: "Anyone MAY publish a specification; the core asks no standing of a creator".
- (ii) Added: "no field names ... those who wrote it or a name".
- (ii) CURRENT "This document has no creator (rule 26)" moved to §2 and rule 26.

**Rule 4**
- CURRENT in full: "A changed specification is a new specification, with a new name (the frame, §1). The earlier one stays exactly as it was."
- (i) Added: "No act of this part withdraws, replaces, amends or ends a specification, and no field ... names one it replaces".
- (i) Added: "A verifier MUST read an act under the specification its `spec` names, as that specification stands, whatever its creator published later".
- (i) Added: a later specification naming an earlier one in field 4 "replaces nothing".
- (i) Added: an act under the earlier one is "unchecked to a client that has not adopted it and never invalid for its age".

**Rule 5**
- The first sentence is the same.
- (ii) Moved in from CURRENT §3: "The payment cMIP reads both from the Module's specification, on behalf of a verifier, never from its code". It is now a verifier MUST: "MUST read what a Module's specification declares, a rail Module's fields 5, 11 and 13 among them, from that specification act and never from the Module's code".
- (i) Added: "A format is defined in a specification's words, never in a Module's code, a machine's included".
- (i) Added: "A verifier that has not adopted a Module a specification leans on reads the act all the same: what the Module computes is unchecked (rule 10), and the act is not thereby unreadable, not valid or invalid."

**Rule 6**
- (i) Added: "a verifier MUST read each entry as the task of that number".
- (i) Added: an unknown number "is not said (§6)". This is new and left open.
- (ii) Added a citation to rule 27.

**Rule 7**
- (ii) CURRENT "states its one question" became "Each task's question".
- (i) Added: "a cMIP changes none of it".
- (i) Added: "A verifier MUST put to a cMIP the question that part states ... and MUST take as the task's answer only what it says the task produces".
- (i) Added: "a cMIP's answer to a question the core did not put is no answer of the core".

**Rule 8**
- (i) Added: "a verifier MUST read them from there, never from the words, from the header's D3 or from the sockets that name the cMIP".
- (i) Added: "a verifier MUST ignore any answer it gives for it". The NEW frame §6 already says this.
- (i) Added: "A cMIP named at the inside's `spec` of an act of its own type declares no task by it (rule 18)."
- (ii) Dropped: "a guarantee no cMIP may break". The frame's §6 list holds it.
- (ii) CURRENT "One cMIP per socket" became "A socket names at most one cMIP".
- The verdicts (held → invalid; not held → unchecked) are the same.

**Rule 9**
- (i) Added: "A Module is named by the cMIP it works under, or by a layer's part, and is read through it; a socket names no Module".
- (i) Added: "A verifier MUST read which cMIP a Module works under from field 5 and from nothing else ..., and MUST read a Module's answer only under that cMIP's rules, in the Module's own words, kept apart from the frame's".
- (i) Added: "where the act field 5 names is not held, what rests on the Module is unchecked".
- (ii) The citation for the key Module changed from "Identity, §5" to "Identity, rule 32".

**Rule 10**
- (i) Scope narrowed. CURRENT: "answers **unchecked** for every act under it". NEW: "for every question that specification answers, and for no other".
- (i) NEW lists how an act names a specification: "as its `spec`, in a socket, as a Module, as a unit, as the scheme of a signature inside a payload or as a machine".
- (i) CURRENT applies "Where a rule the verifier can apply shows such an act invalid ..., that is the answer" to the case of a `spec` that names no specification. NEW applies "running first the checks the frame and the parts make from the bytes" to every act under a specification not adopted.
- (i) DROPPED from NEW: "an act signed under a scheme it has not adopted is unchecked in the same way (Identity, rule 9)".
- (i) Added: "Holding a specification act is not adopting it: a verifier MUST NOT read an act under a specification it holds and has not adopted otherwise than as unchecked, and MUST NOT answer not valid or invalid for want of adoption."
- (ii) The subject changed. CURRENT "[a verifier] ... never signs, pays or accepts". NEW "A client never signs, pays or accepts".
- (ii) "A verifier that implements a text" became "A client that implements a text".

**Rule 11**
- (i) Added: "no act, no cMIP, no Module, no relay and no other party adopts a specification for a client, no act of this part asks it to".
- (i) Added: "The core requires of every client this document, and what each part says it requires".
- (ii) Added: "Bytes that are no specification cannot be adopted".

**Rule 12**
- (ii) Added: "and by nothing else ...; no act of this part moves anything".
- (i) Added: "A verifier MUST read each act under the cMIPs its own sockets name, whatever cMIPs the same signer named before or after it".
- (i) Added: "A verifier that drops a specification it had adopted answers for the acts under it, from then on, as one that has not adopted it".

**Rule 13**
- CURRENT: "Before its user signs anything that runs through a rule (a condition, a division of a payment), a client MUST show what the rule computes on a concrete example, with the specification's creator and enough of its fingerprint to tell it apart."
- NEW adds "beside the text they sign", which is (i) for the client.
- (i) NEW adds: "Where the client has not adopted the specification, it MUST say so and MUST NOT sign under it (the frame, §2)."

**Rule 15**
- CURRENT: "The evidence that a Module or a cMIP was used is an act signed by a party, never by the specification, which signs nothing (the frame, §6)."
- (i) NEW widens the scope to any specification.
- (i) NEW: the verifier "MUST count as evidence ... only an act signed by a party, an identity or one made for an agreement, that names the specification in a field: a socket, a receipt's `rail` (Money), a Terms' `relies_on` (Agreements), an act's `spec`".
- (i) NEW: "its specification act evidences its publishing and nothing more; a verifier MUST NOT read a cMIP's or a Module's own output, a relay's word, or anything not signed by a party, as evidence".

**Rule 17**
- (ii) Added: "a specification is met in the acts that name it (rule 15)".
- (i) Added: "A verifier MUST rest no answer on a list, index or registry of specifications, however signed ... decides nothing".
- (i) Added: field 5 "a verifier reads it"; field 4 "a verifier reads it for nothing of validity, each entry being its creator's own claim".
- (ii) Added included commentary on payee addressing.

**Rule 18**
- (ii) Dropped: CURRENT "for what no task foresaw, built from the core's pieces".
- (i) CURRENT "Its acts are checked by its own rules, as a verifier that adopted it implements them, with the core's rules beneath (rule 20)". NEW: "The frame's checks on every act apply to it; what else is checked of it is the cMIP's". This names the frame's checks, not "the core's rules", and drops the citation to rule 20.
- (ii) CURRENT "A cMIP that fills no task is named in no socket" became, of the act, "it fills no socket and asks no task".
- (i) Added: such an act is read "by the cMIP's formats and rules and answers in the frame's words (§5)".

**Rule 19**
- CURRENT: "what rule 19 asked of a client, that it sign nothing under a specification it does not implement, is Envelopes' rule 30 (the frame, §2)".
- NEW: "is the frame's (§2, Client conformance) and Envelopes' (rule 30)".
- (ii) only.

**Rule 20**
- "may add rules, never relax" became "MAY add rules and MUST NOT relax". The content is the same.

**Rule 22**
- (i) Obligation became permission. CURRENT: "Where a specification says that anyone can run its rule, the rule is published as a program". NEW: "A specification MAY publish any of its rules as a verification rule".
- (i) Added: "A verifier that has adopted the machine and holds the bytes MUST run them on it, over what the machine's specification says a rule is given, and MUST take the output as the rule's answer, ... given as the ground of an answer in the frame's words".
- (i) Changed trigger. CURRENT: "A client that lacks it answers **unchecked**, naming it". NEW: "A verifier that has not adopted the machine, or does not hold the bytes, answers unchecked for what the rule computes, naming the machine or the bytes it lacks, and for nothing else". CURRENT §3 had already said "the machine, to answer unchecked, naming it, where it lacks it".
- (ii) "The machine is a Module (rule 9)" became "A machine is named as any Module is (rule 9), and no machine is written in the core".
- (ii) Moved in from CURRENT §3 "A rule's bytes": the work hash. CURRENT "a media object of its own, carried by a bake" became "a work, found through a bake that carries that work hash and checked against it (Envelopes, rule 21)". The length and step budget sentence is the same.

**Rule 23**
- (ii) CURRENT "The text should match it" became "the words are to match it".
- (ii) CURRENT "Every verifier runs the rule" became "Every verifier that runs a verification rule on its machine".
- (i) Added: "Where the words say otherwise, the verification rule decides: a verifier MUST answer by the rule's output, and never by a reading of the words".

**Rule 24**
- (i) Added: "a defect to mend and no fault of any act: a verifier changes no answer for it (rule 23), and makes no act not valid or invalid by it".
- The rest is the same.

**Rule 26**
- (ii) The recipe moved in from CURRENT §3 "The MIR's fingerprint".
- The heading line is `# ` in NEW and `## ` in CURRENT. Each matches its own file.
- (ii) CURRENT "committed to the genesis repository as a file" became "kept as a file". "The genesis repository" is dropped.
- (i) Added: "the heading and every mark included, and nothing else".
- (ii) The citation for canonical text changed from Text, §4.1 to Text, rules 7 to 13.
- (i) CURRENT "A client ships the text ... and recomputes the fingerprint it accepts and the seven names" became "A verifier MUST compute the root and the seven names from the text it ships".
- (i) Added: "it reads an act's `spec` that is one of the seven as naming that chapter ..., and a `spec` that is none of them, and the act id of no specification act it holds, as naming a specification it does not hold (rule 10)". CURRENT had: "an act naming it names a specification this document does not (rule 10)".
- (i) Added: "a specification's field 4 or 5 MAY name the root or a chapter".
- (ii) Added: the list of the seven names, with the constants `IDENTITY`, `MONEY`, `AGREEMENTS`.
- (ii) CURRENT §3 "None is an act, and none has a creator" became "This document has no creator, and none of the seven has one". The test suite's creator is no longer stated.
- (ii) CURRENT §3 "`DEVELOPMENT`: this chapter's name" is not given in NEW. NEW §6 says this part's name has no constant (open).

**Rule 27**
- (ii) Added: "Every tag this document uses begins with `MOR/` ...".
- (ii) Added: "a successor is another document with another root and seven names of its own".
- (ii) CURRENT "by its end (Identity, §4.7)" became "by its end, the transfer (Identity, rule 31)". This narrows the description to an end that carries a pointer.
- (i) Added: "A verifier of this document MUST read an act whose `spec` names no chapter of this document and no specification act it holds as naming a specification it does not hold (rule 10), a successor's acts among them, and never as an act of a chapter of this document."

---

## 2. CURRENT §1, §2, §3, §5, §6: deciding sentences with no counterpart (or only a partial one) in NEW

### §1
- "Development reads ... Identity ... for what a rotation keeps (Identity, rules 33 and 34) and for the declarations slot (Identity, rule 31); ... Envelopes ... for what a client does under a specification it lacks (Envelopes, rule 30); and Money for the form of an amount (Money, §2), a reading and no verdict." NEW §1 lists no reading of Money. NEW also cites none of Identity rules 33 and 34 or Envelopes rule 30 in its §1.
- "A specification is checked by this part's rules, Envelopes', Text's and Identity's (the frame, §2); no rule here needs an act of Money or of Agreements." NEW §1 says instead "checked by this part, by Identity's and by the frame, and by nothing else". Envelopes and Text are missing from that list. NEW has no counterpart to "no rule here needs an act of Money or of Agreements".

### §2: definitions
- "The word is used of a specification as Agreements uses it of a Statement (Agreements, §2): what the thing is." No counterpart. Wording only.
- Verification rule: "which anyone can run to check what the specification says a verifier checks, a rail Module's check of a rail's proof among them. The rule decides; the text explains it (rule 23)." NEW's definition does not say that a rail Module's proof check is a verification rule. Nothing in NEW Development ties Money rule 9's "rule of the rail Module" to field 6.
- No specification: "it is not a Development act (§3), or it is a Development act that is invalid (§4.1)". NEW, at the end of §4, says "is invalid under this part". This may narrow it, since an act invalid by Identity's rules is not obviously "invalid under this part".

### §2: the list of answers
- Not a Development act: every case has a counterpart in NEW (§3 paragraph after the table; Kinds; the §4 summary). "A kind not listed" became "a kind the format does not give, or one that is never an act (4, 7)". This is explicit in NEW; CURRENT's table lists 4 and 7 as kinds that are "no" act.
- Invalid: "whatever Envelopes and Identity make invalid in any act". NEW says only "whatever the frame makes invalid of any act (§3 and §5)". Envelopes and Identity are not named.
- Invalid: "The act itself, with the acts held, shows it: no act the verifier does not hold could make it count." Found, in NEW Kinds for the rail case and in rule 8.
- Unchecked: "or does not implement the scheme the act is signed under (Identity, rule 9)". DROPPED. NEW frame §3 says "no act is unchecked for its scheme", and NEW Identity rule 9 is "Not written here".
- Unchecked: "the Text act of field 9; the specification field 5 names; a rule's binary; what a rule runs on, rule 22". All found, though the Text act case is in §3 "route to a text" rather than in the summary.
- Unchecked: "a cMIP named in a socket of a task it does not declare, where the verifier does not hold the cMIP (rule 8)". NEW broadens this to "a socket naming a cMIP not held".
- Not valid, Valid, Shown, Fork: all found. For Fork, CURRENT cites "Identity, §2 and §4.6"; NEW cites "Identity, §3 and §4" (ii).
- "'Valid, invalid, pending or unknown', as a verification rule's output or a task's answer, are not this part's answers. A rule's output is in the words the specification that names it gives it: for a rail Module's rule, the rail's four words, the Module's about the proof (Money, §2 and rule 9); for a cMIP in a socket, the words the part whose socket it is takes from it (the frame, §6)." Only partly found. NEW says: "Of what this part gives no answer: the output of a verification rule, which is the ground of an answer ... and never one of them". Neither the rail's four words nor "for a cMIP in a socket, the words the part whose socket it is takes from it" appears in NEW Development.

### §3
- "Every specification names, inside, the specification that defines its type (the frame, §3), written here `DEVELOPMENT`: this chapter's name, computed from its own text (rule 26); its value waits for the frozen text." NEW has no `DEVELOPMENT` constant (NEW §6: "this part's names have no constant written in their parts (open: the lead)"). Rule 26's "an act's `spec` names its chapter" covers the substance.
- "The payload is decoded strictly ...: a closed map, every field of the type written, every array of the length its form gives, `hash` 32 bytes, `tstr` canonical text (Text, rule 1)." NEW says only "closed (the frame, §3)". The array length and hash length rules are left to the frame (Closed formats; Keys).
- "The numbers of fields 14, 15 and 16, and of kinds 9 and 10, are the scribe's (§6)." NEW §6 says "as §3 gives them". They are no longer open.
- Kinds table, kind 4: named "the MIR" in CURRENT, "this document" in NEW. Kind 7: "as the MIR" in CURRENT; NEW "its fingerprint ... with 7 at key 0". NEW adds rows for kinds 6 and 8. (ii)
- "Field 2 cannot be required by bytes: no decoder can tell that a text fills a task; a cMIP without it fills none (rule 8)." NEW: "a cMIP with no field 2 is a cMIP all the same (rule 18)". "Fills none" is only in NEW rule 8.
- Rail paragraph: everything found, in NEW Kinds and the field 13 row.
- Unit: "Money names a unit so (Money, §2)." No counterpart. Wording only.
- Signature scheme. These deciding words have no counterpart in NEW:
  - "A scheme named by fingerprint (Identity, §3) is a specification of this kind, and the fingerprint is its act id."
  - "as the bytes Identity's `signing-key` and a signature's `key` carry"
  - "as the bytes a signature's `sig` carries"
  - "how a signature is verified over the 32-byte act id". NEW: "over what the cMIP or the agreement that names the scheme says is signed".
  - "which roles it may fill, a signing key, a chain key or both, and, for a chain key, that its commitment is Identity's `tagged_hash("MOR/safety", scheme || key)`, `scheme` being this specification's act id"
  - test vectors of "keys, act ids and signatures". NEW: "keys, messages and signatures".
  - "A verifier that has not adopted the scheme answers unchecked for every act signed under it ... (Identity, rule 9)". NEW: "unchecked for what a signature under it shows ... (rule 10)".
  - "No kind of this part names a scheme for sealing: the key-exchange specification Envelopes names has none here". Found, reworded.
- Client: "(the frame, rule 6)" became "(the frame, §4, `refs`)" (ii).
- "The MIR's fingerprint": "committed to the genesis repository". No counterpart.
- "The MIR's fingerprint": "None is an act, and none has a creator". The test suite's creator is not stated in NEW.
- Header lines:
  - D1 "Translates": CURRENT lists the tasks "(Text, task 4; Envelopes, tasks 5 and 11; Money, tasks 6, 16 and 17; Agreements, tasks 18 to 24)" and "inside field 0, `spec`, where it names a cMIP's act type". NEW: "(the frame, §6)" and "the inside's `spec` of an act whose type a cMIP defines (rule 18)" (ii).
  - CURRENT intro "for every act of the four layers that names a cMIP by fingerprint in a socket, and for a specification itself": no direct counterpart.
  - CURRENT cites "Money, M2" for the rail Module. NEW writes only "Money". NEW M2 is `refund route`.
- Route to a text: found.
- Line C5: found, as "Development's chain line". NEW adds the `mspec` form and "and on nothing else".

### §5
- "fields 4 and 5 name specifications, cMIPs among them, and ask them no question, so neither is a socket (the frame, §6); field 2 names tasks by number". NEW: "no field of a specification act is a socket". The reason given for fields 4 and 5 is dropped (ii).
- "The tasks the other parts hand to cMIPs are numbered once ...: 1 to 3 Identity's, 4 Text's, 5 and 11 Envelopes', 6, 16 and 17 Money's, 18 to 24 Agreements'; 7, 8 to 10 and 12 to 15 are not given, and never reused." No counterpart in NEW Development. The NEW frame's table holds the numbers, with 11 as Agreements'.
- "and a verifier reads there and nowhere else". NEW: "declares, in its specification act and nowhere else". The read-only-there rule survives for tasks only, in rule 8.
- Field 14: "by their keys in the format of the layer whose socket it fills". NEW: "the keys that an act naming this cMIP in a socket must carry". The words naming the layer's format are dropped.
- "How a cMIP names a part of a body it reads ...: a cMIP that reads parts names them in its own parameters; the core gives no form (§6)." NEW has this only in §6, as "a part of the words".
- Declaration's kind: found. CURRENT "what its value carries" became NEW "what a verifier does with its value". The citation changed from "(Identity, §4.7; Money, §3)" to Identity rule 31.

### §6
- Field 14 item: "and what then follows is the cMIP's own answer in its socket, not Agreements' invalid." DROPPED. NEW: "what follows is read where the socket is (Agreements, 5.8.4)". NEW Agreements 5.8.4 says "the need may depend on the socket's parameters. Where the Terms do not supply it ... the Terms are invalid". That reverses CURRENT (i).
- Fields 14, 15 and 16 and kinds 9 and 10: changed from "the scribe's" to "as §3 gives them".
- Key-exchange: the ledger citation "(the ledger, 6 December, ...)" is dropped (ii).
- Length bounds: found, and widened in NEW to list entries and rule bytes.

---

## 3. The CDDL, field by field

The `specification`, `type-def`, `kind-def` and `rule-ref` blocks are byte-identical in the two versions. The differences are in the prose and the tables around them.

| key | type | meaning | required on: CURRENT / NEW | verdict for a bad value: CURRENT / NEW | same? |
|---|---|---|---|---|---|
| 0 | uint | kind | always / "yes" | "a kind not listed" → not a Development act / any value other than 0,1,2,5,9,10, 4 and 7 included → outside its format | different (NEW states 4 and 7 explicitly) |
| 2 | [+ uint] asc, no repeats | tasks | "where it fills a task", and "cannot be required by bytes" / table says "on a cMIP that fills a task" | not ascending: no verdict stated for field 2 / any list out of order or with a repeat → not a Development act; unknown number: not said, open (§6) | NEW adds verdicts |
| 3 | [+ type-def] | act types, discovery | MAY on cMIP and Module / no | none / list repeat or "out of order" → not a Development act (no order is defined for this field) | different |
| 4 | [+ hash] | dependencies, discovery | MAY on all six act kinds / no | none / repeat → not a Development act; "each entry is a knot and its creator's own claim" | different |
| 5 | hash | implements: act id, or the document's or a chapter's fingerprint | Module / "on a Module" | not held → unchecked / same, plus rule 9 | same |
| 6 | [+ rule-ref] | verification rules | MAY on cMIP, Module, scheme / no | binary or machine lacking → unchecked / bytes not held or machine not adopted → unchecked; repeat → not a Development act | different (adopted vs lacks) |
| 9 | hash | the Text act | always / yes | held non-Text act → not valid; not held → unchecked / same | same |
| 11 | uint 0/1 | rail kind | Module naming a payment cMIP / same | other than 0/1, or without 13 → not a Development act; Module lacking 11 and 13 whose field 5 names a held payment cMIP → invalid / same | same |
| 13 | [* uint] asc, from 0..2 | what the proof binds | with 11 / "with field 11" | out of order, outside 0..2, request rail lacking 0 or 1 → not a Development act / same, plus "no other value" | same |
| 14 | [+ uint] asc | needs | MAY on cMIP / no | parameter-dependent need: "not Agreements' invalid" / "read where the socket is (Agreements, 5.8.4)" | different (see §2 above) |
| 15 | [+ kind-def] | declaration kinds | MAY on cMIP, Module / no | none / repeat → not a Development act | different |
| 16 | [+ uint] asc | layers | MAY on relay program and client / "no; on a relay program or a client only" | none stated / out of order → not a Development act; unknown number: not said, open (§6) | NEW adds |
| 1, 7, 8, 10, 12 | — | not written | — | outside its format / same | same |
| type-def | [uint, tstr, tstr] | number, name (the kind line), payload schema | — | discovery only / same, plus "never not an act ... for want of an entry" | same |
| kind-def | [uint, tstr] | number, name a client shows | — | discovery only / same | same |
| rule-ref | [hash, hash] | work hash of bytes, machine fingerprint | — | as rule 22 | same |

NEW also adds `objects` present → not a Development act. CURRENT says "a specification carries no `objects`" (under Fork) but gives no verdict for one that does.

---

## 4. Additions in NEW, and whether the NEW frame (lines 29–251) already states them

| Addition (quoted) | Already in the NEW frame? |
|---|---|
| §1 "Development gives no verdict on another layer's act, and every layer reads it" | Yes, §2 |
| §2 "an identity, or an agreement through an act made for it, publishes a specification" | Partly: §4 `for` lets any non-Identity act carry `for` |
| §2 Adoption "A client **adopts** a specification by implementing what the specification's words and fields define" | No |
| §2 Machine "The core fixes no machine" (also rule 22, "no machine is written in the core") | No (§6 lists "a machine a rule runs on" as a Module) |
| §2 Relay question; §3 "lodge", "fetch", "fetch naming", "keep", "end of list" (`more follow` / `that is all I hold that matches`), all "(open: the lead)" | §7 says the names of the questions are "in Development's part", but gives none |
| §3 "A question or a kind its statement does not name, the program is not stated to answer or to refuse, and no verifier reads more into it" | No |
| §3 "the kinds of act, sealed containers and locked media among them, that it refuses" | §7: "MAY refuse whole kinds of act, and states so in its statement" |
| §3 "A relay's claim to run a program is its operator's signed word, in no act of this part" | Yes in substance, §7 ("Nothing a relay says is trusted unless it is signed") |
| §2 Successor "What a successor keeps of MOR is the successor's to say" | No |
| §3 "No chain of its own ... carries no `objects`", with `objects` → not a Development act (§4 summary) | No |
| §3 "Fields 4 and 5 name specifications, and those namings are knots" | Partly: §3 Order says any act id in a field is a knot |
| §3 "A list out of order, or with an entry twice, is outside the format: not a Development act" | No |
| §3 Kinds paragraph "A payment cMIP is a cMIP whose field 2 names task 6" | No (Money states it) |
| §3 Signature scheme "It names no scheme of an identity's key ... a `scheme` that is a hash in an act's signature or a chain key commitment is invalid" | Yes, §3 (The shape of an act), §5 invalid, §9 |
| §3 route: "no verifier reads them in checking an act" | Yes, §3 Order |
| §3 "A private specification act is read, and can be adopted, only by those who hold its key" | Yes for "read", §3 Public and private |
| §3 header: "D1, D3 and D5 are written in the block of the act that names the cMIP, one group per cMIP named, in the order the fields are listed in that act's part" | No |
| §3 header: "No line translates a specification's kind beyond the kind line, its dependencies, its rules, its needs, its declaration kinds or its layers" | Partly, §7 "No line" |
| Rule 1 MUSTs (read only from the held act or the shipped text; two acts with one text) | No |
| Rule 2 "from 0"; no format read from field 3 | No |
| Rule 3 "Anyone MAY publish a specification; the core asks no standing" | Partly: §6 "Anyone MAY write one" (a cMIP) |
| Rule 4 no act withdraws; "never invalid for its age" | Partly: §1 "Nothing in MOR is updated" |
| Rule 5 a Module not adopted: the act is read, the Module's computation is unchecked | No |
| Rule 6 MUST read as that task; unknown number open | No |
| Rule 7 verifier MUSTs | Partly: §6 "Answers with their ground" |
| Rule 8 "never from the words, from the header's D3 or from the sockets"; MUST ignore | The ignore part is in §6 |
| Rule 9 "a socket names no Module" | Yes, §6 (a field that names a Module is not a socket) |
| Rule 10 "for every question ... and for no other"; holding is not adopting; no not valid or invalid for want of adoption | Partly, §5 unchecked ("for every question that cMIP answers") |
| Rule 11 "no ... other party adopts"; "The core requires of every client this document" | No; and §2 requires less (see §5 below) |
| Rule 12 MUST read under its own sockets; dropping adoption | No |
| Rule 13 "MUST say so and MUST NOT sign under it" | Partly, §2 ("MUST NOT sign ... whose specification it does not implement") |
| Rule 15 the list of evidence fields; MUST NOT read output or a relay's word as evidence | Partly, §6 "evidence ... is signed by a party" |
| Rule 17 MUST rest no answer on a list; field 4 is its creator's claim; commentary | Partly, §6 commentary ("A registry ... adds nothing a verifier reads") |
| Rule 22 MUST run and take the output as ground; "for nothing else" | Partly, §5 ("output of a verification rule ... given as the ground") |
| Rule 23 "MUST answer by the rule's output, and never by a reading of the words" | No |
| Rule 24 "no fault of any act" | No |
| Rule 26 "the heading and every mark included"; verifier MUST compute; `spec` none of the seven → not held; field 4/5 MAY name root or chapter | Partly, §9 ("Development's part states to the byte") |
| Rule 27 all tags `MOR/`; MUST read a successor's acts as naming a specification not held | `MOR/` prefix yes (§3); the MUST no |
| §5 declarations for Module, relay program, client, unit, scheme; "A unit and a signature scheme declare nothing beyond their kind and their words" | No |
| §5 "Identity's end, kind 0 under `IDENTITY`; Money's three under `MONEY`"; "numbered within the cMIP" | No |
| §6 new open items: constants for the frame, Text, Envelopes and Development; relay questions; "A socket naming a specification that is no cMIP"; unknown number in field 2; unknown number in field 16 | No |
| §4 summary: Unchecked "a private specification act not opened"; "a specification named and not held" | Partly, §3 Public and private |

---

## 5. Internal tensions inside NEW

1. **What checks a Development act.** §1: "An act of Development is checked by this part, by Identity's and by the frame, and by nothing else." The §4 summary: "Valid: a specification act in this part's format that passes the rules this part applies to it, Envelopes', Text's and Identity's". The invalid list also cites "Text, rule 1".
2. **Field 2.** The table says "required: on a cMIP that fills a task". The paragraph after it says "Field 2 cannot be required by the bytes". The Kinds table says "field 2 where it fills a task".
3. **Fields 11 and 13.** The table says "required: on a Module whose field 5 names a payment cMIP", and the Kinds table says the same. The paragraph says "a field absent where its kind carries it is a missing key: ... not a Development act". The Kinds paragraph says such a Module is invalid, or unchecked where field 5's act is not held. The same tension is in CURRENT, which resolves it explicitly in its rail paragraph.
4. **Field 4 and the chain line.** The field 4 row says it is "read by 17; the chain line". "Development's chain line" says "Field 4 ... is no entry".
5. **The chain line's form.** NEW says it is "written `implements`, a space and the fingerprint in the form `mspec`". The frame §7 says a `chain` entry is "written as the field's name, a space and the `mact`". Field 5 can also name a chapter fingerprint, which is not an act.
6. **Knots.** "Fields 4 and 5 ... those namings are knots (the frame, §3)". A frame knot is an act naming another act by its act id. Field 5 may name "this document or a chapter of it, by its fingerprint", which is no act.
7. **Field 14.** NEW says a parameter-dependent need "is not in the bytes: the cMIP states it in its own answer". Agreements 5.8.4, which NEW cites, says "the need may depend on the socket's parameters. Where the Terms do not supply it ... the Terms are invalid".
8. **Who publishes.** §2 says "an identity, or an agreement through an act made for it, publishes a specification". §1 says this part "reads nothing in" `for`. Rule 3 says "A verifier MUST read who published a specification from the act's signature, and from nothing in its fields". The Creator definition is "the signer".
9. **The bare-§ convention is undeclared and used both ways.**
   - Rule 6 cites "(§6, The one numbering)", which is the frame's §6, and "is not said (§6)", which is Development's §6, in the same rule.
   - The field 2 row "(§6)" and the field 16 row "(§2)" mean the frame.
   - Rule 2 "(§5, not an act of that layer)", rule 18 "(§5)", §5 "the frame's table (§6)" and rule 19 "(§2, Client conformance)" mean the frame.
   - "(§3, Kinds)" and rule 26's "(§6)" mean Development itself.
   - Neither NEW Development nor the NEW frame states the convention. CURRENT stated it in its italic head note.
10. **Unit citation.** "no rule of the core converts between units (Money, §1)". NEW Money §1 does not say this; "convert" occurs only in Development.
11. **Rule 18 citation.** "a cMIP with no field 2 is a cMIP all the same (rule 18)". Rule 18 does not say it. Rule 8 does ("a cMIP whose field 2 is absent fills no task").
12. **Rule 11 against the frame.** "The core requires of every client this document" (citing the frame, §2 and §3). The frame §2 requires Identity, Text and Envelopes, plus every layer a client acts on, and calls a client "a complete client of that layer" without the layers above.
13. **Rule 1 citation.** "where it holds neither, the specification is not held, and every question the specification answers is unchecked (rule 10)". Rule 10 is about not adopted, not about not held.
14. **Rule 9 against rule 1.** Rule 9: "A Module is named by the cMIP it works under, or by a layer's part". Rule 1: a specification is "named by the act id of its specification act, and by nothing else".
15. **The verification rule's input.** §2 Verification rule: "bytes a machine runs over an act". Rule 22: "over what the machine's specification says a rule is given".
16. **Units and adoption.** Rule 10 lists "as a unit" among the namings that are unchecked until adopted. The unit paragraph says "A verifier reads nothing of a unit but its name".
17. **The output of a verification rule.** Rule 23 says "a verifier MUST answer by the rule's output". The §4 summary says the output "is the ground of an answer in the frame's words and never one of them". These can be read together, but they are worded against each other.
18. **Field 0.** The table row says "a value of 4 or 7 names a kind that is never an act, and 3, 6 and 8 are not given: a specification act carrying any other value is outside its format". Read literally, "any other value" excludes 4 and 7 from the outside-format verdict. The §4 summary says 4 and 7 are not a Development act.
19. **Lists and order.** The generic "A list out of order ... is outside the format" covers fields 3, 4, 6 and 15, for which no order is defined, in either the CDDL or the table.
20. **"Invalid under this part".** The §4 summary ends: "An act that is not a Development act, or is invalid under this part, is no specification". The same summary's invalid list includes "whatever the frame makes invalid of any act". It is unclear whether an act made invalid by Identity's or the frame's rules is "invalid under this part".
21. **The rail Module's header line.** "(Envelopes, V1; Money; Agreements, A4)". No Money line is named, and NEW Money's lines (M1 to M4) include none that shows a rail Module as such. M2 is the refund route.
22. **"Signed by the signing key" and agreements.** §3 says the specification act is "signed with the signing key, carrying `signer`, `binding` and `prev`". That is consistent with an agreement publishing through `for`, but nothing ties it to §2's "an agreement ... publishes".

No item for memory: I learned nothing new about the user. I used no memory.
