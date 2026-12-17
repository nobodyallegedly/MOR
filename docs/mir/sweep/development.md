I am Opus 5.5, a model, not a person: a list shows what the text holds, never what MOR must be.

# The sweep: Development (layer 5)

A lister's file, one of seven. Research, not action: nothing in `docs/mir/MIR.md` is moved, renumbered or cut by this file. It reads only Development's chapter: lines 1977 to 2206 of `docs/mir/MIR.md` at main 00ed6c4a (file sha256 `b58543924ad8c4eac84c258cbcb2c63a4d24ee3b77c60e603dd23b8e48411b99`, checked before reading: it matched). Every line number below is in that file at that sha256. Hand back to Nobody, allegedly, for the MOR lead.

The wish, quoted (Nobody, allegedly, 10 December 2026, 16:59; `docs/decisions.md`, "Current wish"): "We’re working towards a final draft."

The sweep, in his words, from the ledger entry "A sweep for what is out of place: each agent in its own chapter; the frame's warning goes" (14 December): "Maybe each looking their own is better then, and we avoid the risk" and (19:51) "Talking about repeats. Quite a few paragraphs had some repetition. Would be worth having a pass look at in paragraph or in section repetitions." What that entry "arrived at" is marked there "to check", and is the MOR lead's reading.

How claims are marked: **traced** (a line quoted, with its number), **counted** (a list shown), **inferred** (my reading, with certain, likely or unsure). Each call of whose an item is carries certain, likely or unsure. No other chapter was read: where I name an owner, I name it by the chapter's name and by what this chapter's own pointers say of it, so every call is at most "likely" where it rests on a pointer I could not open.

## The counts

- **Part 1, what is not this chapter's own:** 42 items (certain 0, likely 25, unsure 17). An item that holds two calls is counted by its weaker.
- **Part 2, what is said twice:** 23 items (inside a paragraph 7, inside a section 16), and, apart and beyond the brief's two scopes, 17 repeats across this chapter's own sections, listed so they are not lost.
- **Part 3, what I could not place:** 11 items.
- **Questions for the MOR lead:** 8.

## The ten weightiest, in plain words

1. **Who owns "adopting" is said two ways.** Development's own opening says it defines how a client adopts a specification and what it answers under one it has not adopted; but the same opening says Development *reads Envelopes* for that (Envelopes' rules 30 and 31). Development's rules 10 and 11 and its definition of "adopted" restate what those Envelopes rules are cited for. One of the two chapters holds the rule; the other should only point. Unsure which.
2. **The frame's rules for reading bytes are written out again here.** The chapter says formats are "written once, in the frame", then lists the frame's strict decoding rules (closed map, array lengths, 32-byte hashes) a few lines later (line 2058). Likely the frame's.
3. **Identity's formula for a chain key's commitment, and Identity's answer for an unknown signature scheme, appear in the signature-scheme paragraph** (line 2084). Likely Identity's; but a scheme's author needs the formula beside them, so this is noted as words an author needs at that place.
4. **What a payment rail is, and what its proof binds, is Money's; the fields that carry it are Development's.** The chapter states Money's facts three times (that a request rail binds the payee and the purpose; that the payment cMIP reads the fields and never the code; that binding the purpose binds the invoice). Likely Money's for the meaning, Development's for the bytes.
5. **Two rules about every cMIP in every socket may be the frame's:** rule 7 (a cMIP accepts everything the task requires and produces only what it allows) and rule 20 (a cMIP adds rules, never relaxes the core's). The frame's section 6 is cited for both. Unsure.
6. **Rules 12 and 27 state how an agreement ends and what happens to a debt**, which are Agreements' and Money's rules. Likely theirs. Rule 27's line on an identity's end (Identity, §4.7) is one of the places the brief says the test will not decide: it is listed and left.
7. **Section 5 copies the frame's table of task numbers** (which layer owns tasks 1 to 24, which numbers are not given). The table is the frame's. Likely the frame's. Header line D1 lists the same numbers again.
8. **A "unit" is defined twice over.** The chapter says a unit is Money's word, and also defines a unit as a kind of specification and says what its text must contain. A shared definition: both claims are listed, unsure, for the eighth reader.
9. **Inside section 3, one fact is said three or four times:** which numbers are never reused (four places), that a media type is a cMIP declaring task 5 (three), that this document and a test suite are no act (three), and the rail Module's field rules (two in section 3, two more in section 2).
10. **"Unchecked until adopted", and "an act naming something that is no specification is unchecked", are each said in a definition, in the list of answers, and in rule 10** — and rule 10 says the second one twice in its own paragraph.

---

## Part 1. What is not this chapter's own, and whose it is

The test, the frame's own as relayed: the frame owns what every act is written in; a layer owns its acts, its rules and its sockets, "there, and nowhere else". What Development owns, as relayed: the specification (how it is published and named, what it carries by kind, what a verifier reads from it); what a cMIP declares; how a Module names what it works under. A pointer to another chapter is not a misplacement. Development is the top layer, so no layer rests above it.

### 1.a The opening and the definitions (§§1–2)

1. **Line 1979, "Rules keep draft 12's numbers … The other parts cite them as "Development, rule n"."** A convention of citation across the whole document. **Unsure:** the frame's (how every chapter is cited) or Development's own (how its rules are numbered). Traced. Low weight.
2. **Line 1983, "how this document and its chapters are named".** Naming the whole document and its seven chapters (rule 26, line 2182). A shared claim: Development (a fingerprint is how a specification is named; kinds 4 and 7) and the frame (the document is the frame's root; the frame, §9, is cited at line 2198 for "the seven names"). **Unsure**; for the eighth reader. Inferred.
3. **Line 1983, "and the prefix a successor protocol changes".** The tag prefix of every tagged hash is part of what every act is written in. Rule 27 (line 2184) cites "the frame, §3" for it. **Unsure:** the frame's (the prefix) or Development's (the successor). Inferred.
4. **Line 1995, "Adopted": "A client never signs, pays or accepts under a specification it has not adopted, and answers unchecked for every act under one."** Line 1985 says Development reads Envelopes "for what a client does under a specification it lacks (Envelopes, rules 30 and 31)"; line 1983 says Development defines "how a client adopts a specification, and what it answers under one it has not adopted". Two claims on one rule. **Unsure:** Envelopes' (rules 30 and 31) or Development's (rules 10 and 11). The "never signs, pays or accepts" half leans to Envelopes, since line 2164 says what rule 19 asked of a client "is Envelopes' rule 30": **likely Envelopes'** for that half; **unsure** for "answers unchecked". Traced.
5. **Line 2005, "Invalid": "The act itself, with the acts held, shows it: no act the verifier does not hold could make it count."** The general test for "invalid" against "unchecked" is the frame's (the answers are "the frame's", line 1989; "the frame, §5", line 2002). **Likely the frame's.** Traced.
6. **Line 2006, "Unchecked": "or does not implement the scheme the act is signed under (Identity, rule 9)".** An answer for any act, under Identity's rule. **Likely Identity's.** Traced.
7. **Line 2007, "Not valid": "and, as Identity's answer, a specification its creator's rotation left out or disowned (Identity, rule 34; rule 3)".** Labelled in the line itself as Identity's. **Likely Identity's** rule, applied to Development's act. Traced.
8. **Line 2012, "for a rail Module's rule, the rail's four words, the Module's about the proof (the frame, §5; Money, rule 9)".** What a rail Module's rule answers is Money's. **Likely Money's.** The second half, "for a cMIP in a socket, the words the part whose socket it is takes from it (the frame, §6)", is the frame's socket rule: **likely the frame's**. Traced.

### 1.b The format (§3)

9. **Line 2016, "Every specification names, inside, the specification that defines its type (the frame, §3)".** The shape of every act. **Likely the frame's.** Traced.
10. **Line 2028, "a private specification can be adopted only by those who hold its key".** What a private act is and who can read it is Envelopes'; adoption is claimed by Development. **Unsure.** Traced.
11. **Lines 2042–2044 (CDDL fields 11 and 13), "0 a request rail, 1 a push rail (Money, §2)" and "holding 0 and 1 where field 11 is 0".** The field is Development's. That a request rail's proof binds the payee and the purpose is what a request rail is, Money's. **Unsure:** a format constraint (Development's) or a rail's definition (Money's). Traced.
12. **Line 2058, "The payload is decoded strictly (the frame, §3, "Formats"): a closed map, every field of the type written, every array of the length its form gives, `hash` 32 bytes, `tstr` canonical text (Text, rule 1)."** Line 2016 says "Encoding and formats are written once, in the frame". **Likely the frame's** (and Text's, for canonical text). Traced. The next sentence ("Bytes whose payload is not in this form, or whose type under `DEVELOPMENT` is not 0, are not a Development act") is Development's own.
13. **Line 2078, "The payment cMIP reads both from the Module's specification, never from its code (Money, §2 and rule 9)."** It binds the payment cMIP, which fills a Money task. **Likely Money's.** Traced.
14. **Line 2078, "a proof binding the purpose binds the invoice the payment answers (Money, §2)".** What a proof binds, and the invoice, are Money's. **Likely Money's.** Traced. ("Money reads it element by element (Money, rule 11)" in the same sentence is a pointer.)
15. **Line 2080, the unit paragraph as a whole.** A shared definition. Money's claim: line 1989 says "a unit and an amount are Money's (Money, §2)", and "Money names a unit so (Money, §2)". Development's claim: kind 2 is its own, and line 1983 claims "what a unit's … text must say". **Unsure**; for the eighth reader. Inferred.
16. **Line 2080, "two amounts are in one unit only where they name the same specification, and no rule of the core converts between units (Money, §1)".** A rule about amounts. **Likely Money's.** Traced.
17. **Line 2084, "for a chain key, that its commitment is Identity's `tagged_hash("MOR/safety", scheme || key)`".** Identity's formula, named as Identity's. **Likely Identity's.** *Words a scheme's author needs beside the kind:* noted as such; where I would place it elsewhere (Identity), a pointer would remain here. Traced.
18. **Line 2084, "as the bytes Identity's `signing-key` and a signature's `key` carry; … as the bytes a signature's `sig` carries".** Identity's field names, used to say what a scheme's text must state. Pointers in form; **unsure** whether they restate Identity's format. *Words a scheme's author needs.* Traced.
19. **Line 2084, "A verifier that has not adopted the scheme answers unchecked for every act signed under it, never valid or invalid, whatever the lengths (Identity, rule 9); one that has adopted it verifies as the text says."** Identity's rule 9. **Likely Identity's.** Traced.
20. **Line 2086, "The core decides none of these, and depends on none of them (the frame, §7): it gives the names."** and **"Transport is not specified (the frame, §7)."** The frame's statements on relays. **Likely the frame's.** Traced.
21. **Line 2086, "those are the operator's signed acts and the Terms it sells under (Identity, §2; Envelopes, rules 26 and 29; Agreements)"** (and line 1998, the same). What a running relay keeps and sells is Envelopes' and Agreements'. Pointer in form; it is a boundary line, saying what a relay program's text does not say. **Unsure** whether more than a pointer. Traced.
22. **Line 2088, "An act MAY name the client that made it among its references (the frame, rule 6), which say "look at this" and decide nothing."** What a reference means is the frame's. **Likely the frame's** for "which say … decide nothing". Traced.
23. **Line 2092, "`bytes-hash` is its work hash, `tagged_hash("MOR/work", binary)` over its complete bytes (Envelopes, §3)".** Envelopes' work hash. **Likely Envelopes'.** *Words a cMIP's author needs beside field 6.* Traced.
24. **Line 2094, "its `name` is what the header's line C3 writes for the type (the frame, §7)".** What line C3 writes is the frame's header. **Unsure:** a rule of the frame's header that reads a Development field, or Development saying what its own field is for. Traced.
25. **Line 2102, header line D1: "for an entry of `powers` then `, sort` and its sort, as Agreements' part names it (Agreements, §3)".** A form detail of Agreements' list. **Unsure:** Development's line, or Agreements' naming. Traced.
26. **Lines 2098–2104, the header lines D1, D3, D5 as a whole.** They translate "every act of the four layers that names a cMIP by fingerprint in a socket" (line 2098). The socket is the frame's (§6) and each layer's; the cMIP and what it declares are Development's. **Unsure**: the frame (a line common to every socket) or Development (what a cMIP declares). Inferred.

### 1.c The rules (§4)

27. **Line 2118, rule 2: "Every act names its type within the specification that defines it (the frame, §3). Two specifications never define the same type: a type is a specification and a number."** The shape of every act. **Likely the frame's** for the first sentence; **unsure** for the second. Traced.
28. **Line 2118, rule 2: "An act whose type its specification does not define, or whose payload is not in the form the specification gives it, is not an act of that layer, or of that cMIP, wherever the specification is implemented (Envelopes, rule 30)."** An answer for every layer's acts. **Unsure:** the frame's (every layer) or Envelopes' (cited). Traced.
29. **Line 2120, rule 3: "A specification whose act its creator's rotation left out or disowned is not valid as its creator's (Identity, rule 34), and is shown so".** Identity's rule, applied. **Likely Identity's**; "it keeps its name, and a client that adopted it chose to (rule 11)" is Development's own. Traced.
30. **Line 2122, rule 4: "A changed specification is a new specification, with a new name (the frame, §1)."** And **line 2124, rule 5**, "Every act made under a cMIP or a Module is in the core's shape (the frame, §3), and what is agreed under one is in the core's words (Agreements, §3)". Rule 4: **unsure** (the frame's principle, Development's numbered rule). Rule 5's first half: **likely the frame's and Agreements'**. Traced.
31. **Line 2128, rule 6: "Every task has one number, in the frame's table (the frame, §6), and a number is never reused." and "A successor protocol may add tasks with new numbers; this document's never change."** The task table is the frame's. **Likely the frame's** for the first sentence; **unsure** for the last. "A cMIP declares each task it fills by that number, in field 2" is Development's own. Traced.
32. **Line 2130, rule 7: "For each task, the part of the layer that defines it states its one question … (the frame, §6). A cMIP that fills a task MUST accept everything the task requires and produce only what it allows; what it produces is taken by the layer whose socket it is, in that part's words."** The contract of a socket. **Likely the frame's** for the first sentence; **unsure** for the second (the frame's socket rule, or Development's rule on cMIPs). Traced.
33. **Line 2132, rule 8: "One cMIP per socket (the frame, §6)."** **Likely the frame's.** Traced.
34. **Line 2134, rule 9: "A Module is a specification: it signs nothing, holds nothing and is paid nothing by itself; the identities acting under it do (the frame, §6)."** And **line 2152, rule 15**, "never by the specification, which signs nothing (the frame, §6)". A Module is "the frame's" word (line 1989). **Likely the frame's.** Traced.
35. **Line 2138, rule 10: "an act signed under a scheme it has not adopted is unchecked in the same way (Identity, rule 9)" and "Where a rule the verifier can apply shows such an act invalid …, that is the answer (the frame, §5)".** **Likely Identity's** and **likely the frame's**. The rest of rule 10, and rule 11 (line 2140), are item 4's question: **unsure**, Envelopes (rules 30 and 31) or Development. Traced.
36. **Line 2142, rule 12: "an agreement, by a new agreement whose closing pointer meets the old one's ending condition (Agreements, 5.5)".** How an agreement ends. **Likely Agreements'.** Traced. And **line 2146, rule 13: "The signer approves the numbers the code produces, not the description (Text, rule 6)."** **Likely Text's** for that sentence; rule 13 itself (client conformance, before signing through a rule) is Development's own: I did not take the convenient path of calling it Text's. Traced.
37. **Line 2166, rule 20: "A cMIP may add rules, never relax the core's: what no cMIP may break (the frame, §6), and each part's own guarantees, hold whatever a specification says".** A rule over every cMIP in every socket. **Unsure:** the frame's (§6, what no cMIP may break) or Development's (rules on cMIPs). Traced. And **line 2164**, rule 19's vacancy note, "an agreement names cMIPs in its sockets and nowhere else (Agreements, §3), and Terms have no field for a specification outside them": **likely Agreements'** facts, given as a reason.
38. **Line 2184, rule 27: "an agreement by its dissolution here, under its own ending condition, and new Terms there (Agreements, 5.5); what is owed is settled here or stays owed here (Money)."** **Likely Agreements'** and **likely Money's**. **"an identity leaves for a successor by its end (Identity, §4.7)"**: the brief names this as a place the test will not decide, and it does not: an identity's end is Identity's; a successor is Development's rule 27. **Left undecided.** Traced.

### 1.d Sections 5 and 6

39. **Line 2188, "The tasks the other parts hand to cMIPs are numbered once, in the frame's table (the frame, §6): 1 to 3 Identity's, 4 Text's, 5 and 11 Envelopes', 6, 16 and 17 Money's, 18 to 24 Agreements'; 7, 8 to 10 and 12 to 15 are not given, and never reused."** The frame's table, its content restated. **Likely the frame's.** Header line D1 (line 2102) lists the same numbers. Traced.
40. **Line 2192, "A declaration in Identity's slot names a specification and a kind (Identity, rule 31)." and "A verifier that has not adopted the specification answers unchecked for the declaration, and for nothing else of the chain act that carries it (Identity, rule 31)."** Identity's slot and Identity's answer. **Likely Identity's.** What a declaration kind is, and that field 15 lists them, are Development's own. Traced.
41. **Line 2202, "what then follows is the cMIP's own answer in its socket, not Agreements' invalid".** Whether Terms are invalid is Agreements'. **Likely Agreements'.** Traced.
42. **Line 2205, "A key-exchange specification for sealing (Envelopes, §3): no kind of this part gives one; where one is looked at is the MOR2 case study"** and **line 2206, "relays set their own"**. Sealing and relays' limits are Envelopes'. **Unsure**: the absence ("no kind of this part gives one") is Development's own to say. Traced.

**Part 1, counted:** 42 items. Likely 25: items 5–9, 12–14, 16, 17, 19, 20, 22, 23, 27, 29, 31, 33–36, 38–41. Unsure 17: items 1–4, 10, 11, 15, 18, 21, 24–26, 28, 30, 32, 37, 42. Certain 0.

**His wordings of 14 December:** I met none of them inside lines 1977–2206 (inferred, certain: none of the three quoted sentences, nor any of his other sentences of that entry, stands in the chapter).

---

## Part 2. What is said twice

A repeat is the same rule, definition or fact stated again. Where two places differ in whom they bind, their answer or their scope, that is said. A citation is not a repeat. Nothing is cut.

### 2.a Inside a paragraph

1. **Line 2078, field 13's rule, said twice in the paragraph:** "ascending and without repeats from 0 the payee, 1 the purpose and 2 the previous hop, empty where it binds none; where field 11 is 0, a request rail, field 13 holds 0 and 1" and "a field 13 out of order or outside 0 to 2, or a request rail whose field 13 lacks 0 or 1, is not a Development act". The second adds the answer. **Better:** the second (it gives the rule and its answer). **Lost by keeping only it:** the plain statement of the three numbers' meanings (payee, purpose, previous hop), which the second does not give. Traced.
2. **Line 2088, a client's paragraph:** "no act carries a mark of the client that made it, and this part reads none" and, in the commentary, "it cannot show which client made an act"; and "An act MAY name the client that made it among its references …, which say "look at this" and decide nothing" against the commentary's "a community that wants an act to say which client made it builds that above the core, in the references, and the core vouches for none of it". The commentary restates the rule as a reason. **Better:** the rule (normative). **Lost:** the reason, and the commentary's purpose ("a name … that a person can read before trusting their keys to it"), which the rule does not hold. Traced.
3. **Line 2090, the MIR's fingerprint:** "This document is named by one fingerprint" (first sentence) and "that act names nothing: the fingerprint names the document" (last sentence). **Better:** the first, with its recipe. **Lost:** the last one's point that a Text act of the document names nothing. Traced.
4. **Line 2094, fields 3 and 15:** "Both serve discovery only." and "no verifier checks an act, or a declaration, against field 3 or field 15". **Better:** the second (it says what a verifier does). **Lost:** nothing of substance; the first is the short name of the second. Traced.
5. **Line 2138, rule 10:** "An act whose `spec` names an act that is no specification (§2) is unchecked to every verifier, naming that act: no client has adopted it, and none can." and "A verifier that implements a text whose published specification is no specification has not adopted that specification, since adoption is of a published specification; an act naming it is unchecked to that verifier as to every other." The second adds the case of a verifier that implements the text anyway. **Better:** the second for that case; the first for the general rule. **Lost by keeping only the first:** the case of the implementing verifier. **Unsure** whether a repeat or a narrower rule. Traced.
6. **Line 2166, rule 20:** "A cMIP may add rules, never relax the core's" and "an act the core's rules make invalid or not valid is so whatever a cMIP answers of it, and a verifier MUST NOT count it as valid under the cMIP". The second is the first applied to answers and binds the verifier. **Unsure**: a repeat or the rule's operative half. **Lost by keeping only the first:** the MUST NOT on the verifier. Traced.
7. **Line 2182, rule 26:** "Below every specification there is one root: the frozen text of this document" and "Every act a client accepts names this document, a chapter of it, or a specification whose text rests on it." The first states a fact; the second binds a client. **Unsure**; differ in whom they bind. Traced.

### 2.b Inside a section

8. **§3, numbers never reused, four places:** line 2034 (CDDL: "3, 6 and 8 are not given, and never reused"), line 2050 (CDDL: "fields 1, 7, 8, 10 and 12 are not written"), line 2060 ("Numbers never reused", fields, kinds and rules), line 2069 (kinds table, row 3: "the number is never reused"). **Better:** line 2060, the only one that gathers fields, kinds and rules. **Lost by keeping only it:** line 2050's answer ("a specification carrying one is outside its format") and row 3's reason that kind 3 went (a media type is a cMIP). Counted.
9. **§3, a media type is a cMIP declaring task 5, three places:** line 2032 (CDDL: "0 a cMIP, a media type among them"), line 2069 (table row 3), line 2082 (the media type paragraph). (Also line 1993 in §2.) **Better:** line 2082. **Lost:** nothing beyond row 3's note that kind 3 is spent. Counted.
10. **§3, this document and a test suite are no act, three places:** lines 2033–2034 (CDDL: "4, this document, and 7, a test suite, are never an act (rule 26)"), lines 2070 and 2072 (table: "An act: no"), line 2090 ("None is an act, and none has a creator (rule 26)"). **Better:** line 2090. **Lost by keeping only it:** the table's column, which a reader scans. Counted.
11. **§3, the rail Module's fields 11 and 13, two places:** lines 2042–2044 (CDDL comments) and line 2078 (the paragraph). Same constraints (kind 0 or 1; ascending; 0 to 2; request rail holds 0 and 1). **Better:** line 2078 (it gives the answers). **Lost:** the CDDL's place beside the field, where a cMIP's author reads first. *Words an author needs beside the field.* Traced.
12. **§3, a field present or absent against its kind puts the act outside its format:** line 2050 (fields never written), line 2058 ("Bytes whose payload is not in this form … are not a Development act"), line 2076 ("A field present on a kind that does not carry it, or absent where its kind carries it, puts the act outside its format: not a Development act"). Scope differs: 2050 is the never-written fields; 2076 the per-kind table; 2058 the payload's form in general. **Unsure** as a repeat. **Better:** 2076 for kinds. Traced.
13. **§3, how a kind is written on a list of acts:** line 2024 ("On a list of acts a specification is written `Development, Specification`, then `, ` and the name of its kind as the table below gives it") and line 2062 ("On a list of acts, and in a header, a kind is written by this name"). **Better:** line 2024 (it gives the whole form). **Lost by keeping only it:** line 2062's "and in a header". Traced.
14. **§3, `type-def`'s schema:** line 2052 (CDDL comment: "the schema in CDDL, under Identity's conventions") and line 2094 ("A `type-def`'s `payload-schema` is a CDDL rule for the type's payload, under Identity's conventions"). **Better:** line 2094. **Lost:** nothing beyond the comment's place beside the field. Traced.
15. **§3, fields 3 and 15 serve discovery:** lines 2037 and 2047 (CDDL: "for discovery (below)") and line 2094. The CDDL points below. A citation in form; **unsure**. Traced.
16. **§3, field 6's rule reference:** line 2054 (CDDL: "the rule's binary, by its work hash; the machine it runs on, by its fingerprint (rule 22)") and line 2092 (the paragraph, which gives the work hash's formula). **Better:** line 2092. **Lost:** the comment's place beside the field. Traced.
17. **§3, Development's own name:** line 2016 ("`DEVELOPMENT`: this chapter's name, computed from its own text (rule 26)") and line 2090 ("Each chapter of this document is named the same way, with 4 and the chapter's text, cut as rule 26 says"). The first names one chapter; the second, all, with the recipe. **Better:** line 2090. **Lost:** line 2016's tie of the word `DEVELOPMENT` to that name, and "its value waits for the frozen text". Traced.
18. **§3, field 9 and the route to a text:** line 2041 (CDDL: "text: the act id of the Text act that carries the specification's words") and line 2108 ("A specification finds its text directly, by field 9"). The second adds the answers. **Better:** line 2108. **Unsure** as a repeat. Traced.
19. **§2, unchecked until adopted:** line 1995 ("Adopted": "answers unchecked for every act under one") and line 2006 ("Unchecked": "every act under a specification the verifier has not adopted, naming the specification (rule 10)"). The first binds a client, the second gives a verifier's answer. **Better:** line 2006 (it names what is named). **Lost by keeping only it:** the client's "never signs, pays or accepts" in 1995. Traced.
20. **§2, an act naming what is no specification:** line 1997 ("No specification": "An act whose `spec` names such an act is unchecked to every verifier, naming that act (rule 10; Envelopes, rule 30)") and line 2006 ("an act whose `spec` names an act that is no specification, naming that act (rule 10)"). **Better:** line 1997 (it defines the term and gives the answer). **Lost:** nothing; 2006 gathers it into the list of answers. Traced.
21. **§4.1, a creator is a signer:** line 2116 (rule 1: "its creator is its signer") and line 2120 (rule 3: "A specification is its creator's by the signature of its act, and by nothing inside it"). **Better:** rule 3. **Lost by keeping only it:** rule 1's place next to the name, which makes "names cannot collide" follow. Traced.
22. **§4.1, never changing the old:** line 2122 (rule 4: "The earlier one stays exactly as it was") and line 2124 (rule 5: "never by changing the old"). Scope differs: rule 4 is a specification; rule 5 is what rests on one. **Unsure.** Traced.
23. **§5, declaration kinds for discovery:** line 2190 ("for discovery, the act types (field 3) and the declaration kinds (field 15) it defines") and line 2192 ("The kinds a specification defines are those its text defines, listed in field 15 for discovery"). **Better:** line 2192 (it adds that the text defines them). **Lost:** line 2190's place in the full list of what a cMIP declares. Traced.

(Counted: items 1–7 inside a paragraph; items 8–23 inside a section; 23 in all.)

### 2.c Across this chapter's own sections (beyond the brief's two scopes; listed, not counted above)

The brief asks for repeats inside a paragraph and inside a section. These are inside the chapter but cross its sections; they are neither the brief's nor the eighth reader's (who reads across chapters), so they are listed here so as not to be lost. §1 (line 1983) is a summary of the whole chapter and repeats every later section by design: not listed item by item.

- a. **Unchecked until adopted:** lines 1995, 2006, 2084, 2138 (and 2162, a citation). Better: rule 10, line 2138.
- b. **No specification is unchecked:** lines 1997, 2006, 2138 (twice).
- c. **Rail Module fields:** lines 2004, 2005 (§2) against 2042–2044, 2078 (§3).
- d. **A creator by signature:** lines 1994, 2116, 2120.
- e. **A rotation leaves a specification not valid:** lines 2007, 2120.
- f. **The route to a text:** lines 2006, 2007 against 2108.
- g. **Not a Development act:** line 2004 against 2058, 2076.
- h. **Types and kinds are those the text defines:** lines 2094, 2118, 2192.
- i. **A relay program is not the relay:** lines 1998, 2086.
- j. **A rule's machine, unchecked where it is lacked:** lines 2006, 2092, 2172.
- k. **The rule decides, the text explains:** lines 1996, 2174.
- l. **Moving by new acts, never changing the old:** lines 2124, 2142, and in part 2184 (rule 27, "Nothing crosses as it is, and nothing is reinterpreted").
- m. **A Module (a specification) signs nothing:** lines 2134, 2152.
- n. **No registry:** lines 2116, 2158.
- o. **This document: one fingerprint, no creator:** lines 2090, 2116, 2120, 2182 ("This document has no creator" stands at 2120 and at 2182).
- p. **Another text's value is another protocol:** lines 2016, 2182.
- q. **Section 5 against section 6**, near word for word: 2190 and 2201 (how a cMIP names a part of a body); 2190 and 2202 (needs that depend on parameters; 2202 adds the answer); 2104 (D5) and 2200; 2110 and 2203 (C5's word); 2058 and 2199 (the scribe's numbers); 2084 and 2205 (no sealing kind); 2016 and 2198 (`DEVELOPMENT`'s value waits). Section 6 is by its heading a list of open values, so each of these may be its form; **unsure**.

---

## Part 3. What I could not place

1. **Line 2086, "for which of the three verbs it answers, the lodge and the fetch (the frame, §7)".** Three verbs are announced and two are named. I could not tell, from this chapter, whether a word is missing or "the lodge and the fetch" are the two of three a relay program answers for. Inferred, unsure.
2. **Line 2138, rule 10, "A verifier that has not adopted a specification … never signs, pays or accepts under it".** A verifier does not sign or pay; line 1995 gives the same to "a client". I could not place whom the sentence binds. Traced.
3. **Line 2172, rule 22, "A client that lacks it answers unchecked, naming it"** against line 2092, "A verifier reads both: … the machine, to answer unchecked". Client and verifier for one answer. Traced; could not place whether this is one rule.
4. **Where tagged hashes live.** Line 2016: "hashes and "Written for people", in Identity's part (Identity, §3)". Line 2184 (rule 27): "a different tag prefix in every tagged hash (the frame, §3)". Two homes are pointed to; without reading those chapters I cannot say which owns the prefix. Traced.
5. **The brief's "identity's end against Development's rule 27"** (line 2184). As the brief says, the test does not decide it: an identity's end is Identity's; leaving for a successor is rule 27's. Listed at part 1, item 38, and left.
6. **The brief's "stated cost that names two layers' rules".** I searched the chapter for "cost" and found none (counted: the only conformance marker in lines 1977–2206 is rule 13's *Client conformance*, line 2146, which names one other layer's rule, Text rule 6). I could not find this item in my chapter; it may stand in another, or be called otherwise here.
7. **"Included commentary"** (lines 2088 and 2182). The test asks which chapter owns a sentence; reasons are held by the companion, which is not a chapter. I could not place these by the test.
8. **Line 2205, a pointer to the ledger from inside the MIR** ("the ledger, 6 December, "The post-quantum door: not specified yet""). Not an ownership question; whether the MIR cites the ledger is not mine to place.
9. **Line 2192, "A declaration's kind", inside §5, "The tasks handed to cMIPs".** A declaration kind is not a task. Placement inside the chapter, not ownership; noted only.
10. **Line 2202, a rule inside §6, "Open technical parameters".** "what then follows is the cMIP's own answer in its socket, not Agreements' invalid" is an answer, not an open value, and is not said in §5 (line 2190). Placement inside the chapter; noted only.
11. **Line 2164, rule 19's vacancy note, carries reasons** ("an agreement names cMIPs in its sockets and nowhere else"). Whether a vacant rule's reason is the chapter's or the companion's I could not place.

---

## Questions for the MOR lead

Each with my lean; the largest first; one at a time. None is for Nobody, allegedly: a list decides nothing.

1. **Adopting: does Development (rules 10 and 11, the definition "adopted") hold the rule, and Envelopes (rules 30 and 31) point to it, or the other way?** Development's line 1983 claims it; its line 1985 says it reads Envelopes for it. My lean: Development holds what adopting is and what is answered under an unadopted specification; Envelopes holds what a client does at signing; unsure.
2. **The frame's strict decoding (line 2058): pointer only?** My lean: keep "not a Development act" here and point to the frame for the decoding list, since line 2016 says formats are written once there.
3. **Lower layers' formulas beside Development's kinds (Identity's commitment, line 2084; Envelopes' work hash, line 2092): pointer, or kept as words an author needs beside the kind?** My lean: kept, marked as the owner's words quoted for the author, so the guard on such words holds.
4. **The rail Module's fields 11 and 13: Development's bytes carrying Money's meaning (lines 2042–2044, 2078).** My lean: the field and its order Development's; what a request rail binds and that the purpose binds the invoice, Money's, by pointer.
5. **Rules 7 and 20, over every cMIP in every socket: the frame's (§6) or Development's?** My lean: unsure; the eighth reader, who sees the frame's §6, is better placed.
6. **Repeats across this chapter's own sections (part 2.c): the mover's, or out of scope?** My lean: give them to the mover with the rest, since they are inside one chapter.
7. **Rule 10's "a verifier … never signs, pays or accepts" and rule 22's "a client … answers unchecked": one wording slip each, or intended?** My lean: slips; client for signing, verifier for answers.
8. **Line 2086's "three verbs", two named.** My lean: a word is missing; the frame's §7 will say which.
