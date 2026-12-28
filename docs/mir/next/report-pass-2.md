# Report of pass S2: the terms of the rewritten MIR

Scribe's report. The pass changed words, not rules, in `docs/mir/next/MIR.md`, on branch `claude/terms-pass-2`. Everything here is the scribe's record or proposal; nothing in it is a decision. Line numbers are the base text's unless marked "result" (the result has one more line, after line 18, so from 19 on the result's number is one higher). The inventory behind this report is `terms-inventory.md`; the edits, one per line, are `pass-2-edits.md`; the guard is `check-terms.py`; the glossary is `glossary.md`.

## 1. The result, and the guard's counts

Base: `origin/main`, sha256 `81b67b4fb680740c9110da64254daa3c749e2835e7ca53387872761249e0684e`, 1,784 lines. Result: sha256 `6df58d33804d8402f3158f35b90ce07945475be068e45eba48aba966deab0d8f`, 1,785 lines. The guard, run on the result, prints:

```
base: commit 4c6213f7f8a4 on origin/main, sha256 81b67b4fb680740c9110da64254daa3c749e2835e7ca53387872761249e0684e
result: sha256 6df58d33804d8402f3158f35b90ce07945475be068e45eba48aba966deab0d8f
lines: base 1784, result 1785, added 1, equal after the addition: True
edits: A 97, B 45, C 4, D 23, total 169, on 162 base lines
bold terms before: 357 once, 30 twice or more, 387 distinct; used before defined (mechanical) 172; bold without definition: see terms-inventory.md, table 1b (labels)
bold terms after:  375 once, 13 twice or more, 388 distinct; used before defined (mechanical) 180
bold twice or more after the pass: act (46,70), amount (998,1259), fingerprint (72,1214), fork (84,84), format (76,92), key (94,1137), kind (1137,1241), party (1183,1228), power (1188,1241), role (1183,1228), shown (62,193), socket (219,1216), statement (302,1182)
show by class before: a 118, b 38, c 72, d 29, e 22 (total 279)
show by class after:  a 118, b 38, c 3, c→display 69, d 29, e 22 (total 279)
show-forms in the result: 210; display-forms: 71 (2 were there before the pass)
normative lines: base 209, result 209; rules: 186 before, 186 after
words: base 63333, result 63431

PASS
```

The guard's "used before defined" is mechanical (the term's words occur on an earlier line, in any sense); the judged count is in the inventory: 108 terms used before they are defined in the defined sense, 35 whose earlier occurrence is the ordinary word or another sense. The guard's "bold twice or more" is the body's own duplicates, which predate the pass; the primer's twenty are plain after it.

## 2. Class A: "key N" → "field N"

97 lines edited, 135 words changed: "key N" and "Key N", "keys N and M" and "keys, N, M and P required", "the keys not listed, N …" (1264, 1308), the column header "key" of the sixteen format tables (105, 119, 376, 391, 411, 422, 432, 445, 462, 483, 491, 500, 724, 829, 849, 863), and the two §9 bullets "The key of `text`" (277) and "The key of `text` on a bake" (955), which are now "The field of `text`". Nothing inside a fenced block changed (1237 and 1280, CDDL comments, still say "keys 0 and 1" and "key 8"). Nothing in his sections changed.

Left as "key", 34 occurrences, each with its reason:

- **CBOR's word for a map key, in the frame's Encoding and Text's rules** (16 ×2, 89 ×2, 93 ×4, 95, 701, 735): "has small unsigned integers as keys", "the keys of every map are in bytewise lexicographic order", "a key that appears twice is refused by the encoding", "a map's key included". The brief keeps CBOR's word here; the new sentence in Keys (C.3) bridges the two words.
- **"No other key is written."** (385, 729, 841, 855, 869, 1626) and **"All four keys are required."** (418), **"Both keys are required"** (437), **"and no other key"** (767): a sentence about a map's keys as a whole, with no number, so not one of the listed forms. In the new vocabulary these would read "No other field is written"; that is a further replacement for him to allow or refuse, not one the brief lists. Line 437 now reads "Both keys are required; field 1 is the socket of task 2": two words in one sentence.
- **"A key the format does not list, a required key missing"** (140): word for word his line 76; changing 140 and not 76 would give one sentence two spellings.
- **"whose key each format gives"** (171, of `text`): not a listed form; it points at the §9 bullet that is now "The field of `text`", so the two now differ. For S5, or for him.
- **"the keys of their fields"** (1013), **"The keys of this part"**, **"The retired keys"** (1514), **"a missing or unknown key, a retired key"** (1341), **"is a missing key"** (1626): the open-parameter bullets and the lists of what is not an act, where "key" is the number itself (a number can be retired or missing; a field cannot be retired). CBOR's word, left.
- **The preface's "Numbers are stable" bullet** (18): "A rule, a type, a key and a task keep their numbers". The brief says nothing else of the preface changes; after the pass it sits two lines below the "Field N" convention. Flagged in §9 below.
- **His line 76** (two): his sections are not changed.
- **The name cells "key"** in Envelopes' tables (852, 867): the field is named `key` because it holds the content key or the encryption key; a name, not the word.

## 3. Class B: show → display

45 lines edited, 69 verbs changed, among them one heading ("What a client displays", 739) and two rule titles (743, 916). The answer word and "shown after" are untouched everywhere (118 and 38 occurrences); the guard checks every row of the inventory's table against its class.

Sentences to reread, because the client's verb and the answer word now stand together, or the sentence reads differently:

- 605: "A client displays the losing rotation as not valid, naming the one that counts."
- 741: "Displaying a text accepts nothing: no act is signed, relied on or counted by its text having been displayed."
- 743 (title): "A text format the client lacks still displays its text." The subject was loose before the pass; it is the client that displays.
- 916 (title): "A size that does not match is displayed." Beside rule 11's "shown so by the client" (893), which the brief keeps.
- 1101: "an invoice serving nothing the user signed is displayed so", in the same line as "this part answers shown of `serves`".
- 1429: "a client MUST NOT display a tip as resolved … where the verifier answers fork; it MUST display the fork, with both tips".
- 1538: "Beside it the client displays the verifier's answer … that layer's answer, shown, naming the agreement" (both words in one cell).
- 1646: "the symbol or code a client displays, for display only".

Left unchanged, and for him: Appendix B's marking "shown, not compared" is a literal string a client writes (305: each line "marked "shown, not compared""), with its twin "shown: not a line to compare". Seven sentences echo it without quotes, in Appendix B's matching rule and in Money's and Agreements' header-lines tables (305.1, 1152.2, 1152.3, 1162.2, 1163.1, 1165.2, 1542.1); the scribe left them with the marking, so that the marking keeps one spelling, and classed them (e). If the marking itself is to say "displayed", that is a change to a string clients write, and his.

**Class (d), what evidence makes visible: should it go the same way?** No. There the subject is evidence (an act's bytes, a proof, an ancestry) and the verb means *establishes*: it is the answer word *shown* used actively, and the frame defines *shown* as "the acts the verifier holds establish it under the rules" (192). "Display" would say that bytes display something; "establish" would touch the answer word's own family. Three examples: 187 "the act's own bytes show that it cannot count as what it claims to be"; 323 "so that anyone can show that an act lies within it without opening a private act"; 258 "a compromised client writes the text, the header and the act alike, and nothing shows". 29 occurrences, all left.

## 4. Class C: the definitions

Three of the four sentences were written; C.2 was not, for the reason given under it. Each sentence is quoted as written, then the places it restates.

**C.1, stated cost** (appended to line 65, after his two client-conformance sentences, so that "Such a rule" keeps its antecedent):

> A consequence a rule has that the core accepts and does not mend is marked *stated cost*, written beside the rule so that nobody builds as if it were not there.

It restates the preface's own description before the pass, "*Stated cost* marks what a rule costs: a consequence the core accepts and does not mend, written down beside the rule." (11), in the shape of the sentence before it, "A rule that only the signer's (§3) own client can honour is marked *client conformance*: no verifier can check it, and the text says so." (65), with the lead's wording from the note after S1. The preface now points to §2 for it (part 5). This is the one place his sections were touched, as the brief directed: his words stand whole; the sentence follows them.

**C.2, predecessor widened, and two acts naming one `prev`: not written.** The brief asked for the definition of *predecessor* in §3 Chains to be widened to "the act a field names as the one followed (`prev`, an entry of `objects`, `previous` in Agreements)", with one more sentence, that two acts naming the same `prev` are not a fork but competing acts of a sequence of which the identity chain keeps at most one, and said: where they would say more than §3 Sequences, §3 Chains and Agreements 5.7 say, do not write them and report. They would. The places:

> §3 Chains (152): "Every later act of the chain names, in one entry of `objects`, the chain and its **predecessor**: the act of that chain it follows."
> §3 Chains (154): "A verifier holding two acts of one chain that name the same predecessor, neither of which the other names, MUST answer fork (§3, Fork; §5)."
> §3 Sequences (146): "their values are checked when the sequence is rebuilt from its first act to a tip an act of the signer's identity chain keeps (Identity). An act that does not fit its place cannot be proven kept."
> §3 Sequences (147): "An act that does not fit its place in its sequence cannot be proven kept, and is not shown as kept."
> Agreements 5.7.1 (1405): "Every act of this part MUST name in `previous` the signer's previous act within the same agreement".
> Agreements 5.7.2 (1407): "Two acts of one signer within one agreement naming the same `previous` are a fork of the signer's line (the frame, §3, Fork): a verifier MUST answer fork for both and for what rests on either".
> Text §3 (714): "Two Text acts naming one act in `prev` are a matter of the sequence, which Identity checks (the frame, §3, Sequences); this part answers fork of nothing."
> Development §3 (1572): "Two specification acts naming one `prev` are a matter of their signer's sequence, which Identity checks (Identity, §3 and §4)."
> Identity §2 (323): "**Kept tip**: an entry of a rotation naming, for one sequence of the identity, the last act the rotation keeps".

What the two sentences would add. (a) The text uses *predecessor* for `objects` (152, 154, 193, 903, 963) and, undefined, for the numbered chains of routes and encryption keys (672, 687, 903, 963: "two routes acts naming one predecessor") and for the identity chain (548), and never for `prev` or `previous`: Text and Development say "naming one act in `prev`", Money says "naming one `previous`" (1083), Agreements says "naming the same `previous`" and has its own word, **shared act** (1193). A definition naming `prev` and `previous` and not the numbered chains would describe a usage the text does not have, and leave out one it has. (b) Nothing in the places says that two acts naming one `prev` are "not a fork": Text and Development say they are "a matter of the sequence, which Identity checks", and answer fork of nothing themselves; §3 Sequences says an act that does not fit its place "cannot be proven kept"; Identity says a rotation names a kept tip "for one sequence" and leaves out whole the sequences it does not name (rule 35), but nowhere says that two acts sharing a `prev` are one sequence of which it keeps at most one, nor what a rotation that names a tip on each line has done. And Agreements 5.7.2 calls two acts naming the same `previous` "a fork of the signer's line (the frame, §3, Fork)": a frame sentence saying such divergence is "not a fork" would cut against that reading unless it named `prev` alone. So both sentences are left unwritten, and the question goes to him: whether two acts naming one `prev` are a fork under §3 Fork ("two acts naming the same predecessor, neither replacing the other", 83), as Agreements reads its `previous`, or a matter for the rotation's kept tips alone, as Text and Development say, and what a rotation that keeps a tip on each of two lines has done. The narrowest sentence the places support, for his decision and not written: "Two acts naming the same act in `prev` are a matter of the signer's sequence, which Identity checks (Identity); whether the frame's answer fork applies to them is for him to say."

**C.3, the field sentence** (line 93, after the first sentence of Keys):

> This document calls such an entry a field, and writes it field N.

It restates the preface's convention before the pass, "In a format, "key N" is the number of an entry of a map: every map the shape of an act defines has small unsigned integers as keys (§3, Encoding, Keys)." (16), beside the sentence it follows, "Every map the shape of an act defines has small unsigned integers as keys, numbered below." (93).

**C.4, the bare §N** (a new bullet after line 18; the count word of line 13 changed from "Four" to "Five" to match, the one preface edit beyond the brief's list, forced by the new bullet):

> - **A bare §N.** In a part, "§N" alone is that part's own section; "the frame, §N" is the frame's. In the frame, "§N" alone is the frame's own.

It restates the practice of the text: the frame cites itself bare, "(§3, Chains)" (36), "(§3, Fork; §5)" (154) and "(§7)" (179); a part cites the frame as "(the frame, §3, Chains)" (903) and its own sections bare, "task 4's (§5)" (747), "(§6)" (1014). One shape runs against it: each part opens its §5 with "The answers of the frame (§5), as this part gives them" (687, 963, 1146, 1523, 1767), where the bare "§5" after "the frame" is the frame's; under the convention it would read "the frame, §5". Not changed (not a listed form); for S5, in §9 below.

## 5. Class D: the preface

Twenty-three lines: the primer's twenty words written plain, the stated-cost description pointing to §2, the reserved-words sentence tightened to §5 and §6, and the "Key N" convention rewritten as "Field N"; with C.4's bullet and the count word of line 13. The preface after the pass, whole (result lines 5 to 42):

> ## How to read this document
>
> This document is read by three kinds of reader: someone implementing a verifier or a client; someone designing a cMIP, a Module or a market above the core; and someone reviewing the core. Each reads the frame first, then the parts for the layers they implement or build on. Every client implements Identity, Text and Envelopes (§2), so those three parts are read by whoever writes a client.
>
> The answers a verifier gives are a closed list (§5): one of those words, given with its ground, and no other. The words of that list are reserved for the verifier's answers: what a Module computes in its own words is kept apart from them (§5); a cMIP answers in those words, with its ground, and what else it says is its own (§6).
>
> Three markings stand in the text. *Client conformance* marks a rule that only the signer's own client can honour: no verifier can check it, and the text says so (§2). *Stated cost* marks a consequence a rule has that the core accepts and does not mend, written beside the rule so that nobody builds as if it were not there (§2). *Included commentary* marks a passage that makes no rule and that no verifier reads, kept so that the core is used properly (§1).
>
> Five conventions hold throughout:
>
> - **Bold.** A term in bold is defined where it first appears, and is defined once.
> - **Field N.** In a format, "field N" is the entry of a map whose key is the unsigned integer N: every map the shape of an act defines has small unsigned integers as keys (§3, Encoding, Keys).
> - **Counted from 1.** A position that the bytes count from 0 is displayed to a person counted from 1 (Appendix B).
> - **Numbers are stable.** A rule, a type, a key and a task keep their numbers; a number not written is named where it falls, "Not written", and is never given again.
> - **A bare §N.** In a part, "§N" alone is that part's own section; "the frame, §N" is the frame's. In the frame, "§N" alone is the frame's own.
>
> Words a reader meets before their definition, each with where it is defined:
>
> - Act: any signed object; a few bytes signed by an identity, naming the act that came before it (§1; §3).
> - Verifier: whoever applies these rules (§1).
> - Layer: the core is six of them, counted from Identity, each with one part of this document (§2).
> - Part: the chapter of this document that holds one layer's acts, rules and sockets, called by its layer's name (§1; §2).
> - Specification: a text that defines kinds of act and the rules they are read by, named by fingerprint (§3).
> - Fingerprint: the identifier the core gives to fixed bytes, a tagged SHA-256 hash of 32 bytes (§3).
> - cMIP: a community specification that plugs into the core's sockets, filling one or more tasks (§1; §6).
> - Module: a specification a cMIP or a layer's part leans on and names by fingerprint, a signature scheme or a rail among them (§6).
> - Socket: a field of an act's format that names the cMIP answering a task (§6).
> - Task: one question the core hands to a cMIP, with what it accepts and what it produces (§6).
> - Text act: an act of Text, type 0, whose payload carries one canonical text, the human form of the acts that reach it (§4, `text`; Text).
> - Chain act: a genesis or a rotation, an act of an identity's chain (Identity, §2).
> - Everyday act: every act of an identity but its chain acts, signed with the signing key (Identity, §2).
> - Sequence: the line of one signer's acts outside its identity chain, each naming in `prev` the act before it (§3, Sequences).
> - Chain: a line of acts that begins at one act, its root, and is named by the root's act id (§3, Chains).
> - Knot: an act naming another act by its act id, in one of its fields; a trace of order (§3).
> - Anchoring: an act pointing to a record outside MOR, to state that the act existed at that point in time (§3).
> - Home: a relay in the role Identity's part gives it; it holds an identity's chain acts and the acts of its sequences, and serves them (Identity, §2).
> - Relay: a server running a relay program, operated by an identity (§7).
> - Keeper: a relay in the role Terms give it; the relay an agreement's acts are fetched from (Agreements, §2).

## 6. His sentences the convention would touch

Listed, not changed. Four items:

- 65: "A **client** is software that holds, shows, signs and sends acts for a person." (class c).
- 65: "it shows an act that rests on a layer above as shown, naming what it rests on." (class c, beside the answer word).
- 84: "**Hint**: a field that only helps a reader find or show something" (class c).
- 76: "A key the format does not list, a required key missing, or a value of the wrong kind puts the bytes outside the format" ("key" in the map sense, with no number, so outside class A's forms; line 140 repeats it word for word and was left to match).

And the one sentence added to his line 65 under C.1, after his words, as the brief directed.

## 7. Terms used before defined, and bold without definition

**Used before defined**, 108 terms, in the inventory's table 1a with the line of the first use; here by kind, for S5:

- *Named in the preface's prose or the primer before any definition* (expected of a reading guide): Act, Verifier, Layer, Part, cMIP, Module, Socket, Task, the core, the MIR, MOR, client, signer, Format, Type, verifier's answer, Fingerprint, Act id, Relay, relay program, Signing key, Identity chain, Genesis, Rotation, Canonical text, Rail, Agreement, Terms, Record, root.
- *Used in the frame's body before the frame defines them*: Chain (124, the `objects` row, before §3 Chains at 152), Deterministic CBOR (74 < 89), content key (112 < 115), Running summary (80 < 148), empty summary (147 < 148), predecessor (83 < 152), signature and identity (45 < 69, 70), common field (169 < 171), valid (65 < 185), not valid (177 < 186), invalid (95 < 187), unchecked (73 < 190), not shown (147 < 191), as shown (65 < 199), anchored (160 < 252), Header (179 < 256), fetches (175 < 262), The common lines (300 < 302), set aside (203 < 1193), Module and Socket and Task (body uses from 47 and 160 before §6 at 218, 219).
- *Used in the frame before a part defines them*: Chain key (274 < 316), Disowned (194 < 324), Counts (73 < 328), Link (235 < 332), link claim (252 < 332), Text field (74 < 701), Text format (236 < 704), Media (219 < 797), Encryption key (179 < 802), Recipient (79 < 804), Rail Module (252 < 993), Payment cMIP (252 < 994), Payment (211 < 996), Amount (301 < 997), closes (179 < 1004), Invoice (195 < 1002), Receipt (212 < 1003), Party (178 < 1182), spot (248 < 1182), Completion (177 < 1186), Power (177 < 1187), mandate (178 < 1187), Ending condition (247 < 1188), Obligation (194 < 1189), Contest (194 < 1195), rests on (65 < 1196), The body (179 < 1221), Statement (179 < 1181), A kind (1181 < 1240, within Agreements), Verification rule (209 < 1560), Machine (219 < 1561), adopts (252 < 1559); and across parts, flow (Identity 660 < Money 999), Assent (Text 747 < Agreements 1185).
- *Used a line or a few before, within the same part*: Home receipt, Home rule, cosignature, absence statement, audit, Declaration, Homeless rotation, Objection, proven dishonest (542 < 616), Plain text, space characters (737 < 757), Bake, Key delivery, Sealed container, Payee, Payee pointer, Vault, Invoice end, Trusted party, Counter signature, Authors, Specification act, Adoption, Successor.

**Bold without definition.** No bold term lacks a definition: every bold span that does not define its words is a label, and there are 160 of them (inventory, table 1b): 76 lead-ins of bullets, 50 open parameters, 12 header-lines lead-ins, 14 markings *Included commentary*, 8 task names. They are a second use of bold beside the one the preface's Bold convention states; whether the convention should say so is his. Three names the text uses as terms are never bold-defined: "chain line", "kind line" and "text line", which Appendix B's list of common lines (302) defines without bold, and which the parts' §8 lead-ins bold as labels; "founding scheme", explained only by the §9 bullet "The founding signature schemes" (274), and read in Identity §2 (315, 316) as the two schemes of an identity's keys; and "the lock", explained only by the §9 bullet "The lock" (275), one scheme, XChaCha20-Poly1305, and read at 887 ("the same lock as every act") and Envelopes §6 (953, "The lock for media") as that scheme.

## 8. The overloads, and "counts"

The table is Part 3 of `terms-inventory.md`, with every collision quoted. In brief:

| word | tokens | senses (count) |
|---|---|---|
| chain | 262 | the identity chain (130); chain key (58); a chain under `objects` (42); the chain line (21); a numbered chain of routes, encryption keys or payee pointers (11) |
| kind | 198 | a kind within a specification, Development (61); a Statement's kind, Agreements (50); the ordinary word (20 + 11 in CDDL); the kind of a value, CBOR (20); the kind line (19); what a label names, Appendix A (6); a route's kind (3); rail kind (3); 5 more Statement kinds in CDDL |
| key | 582 | a cryptographic key (409 + 1 in CDDL); a map key, now mostly "field" (170 + 2 in CDDL) |
| counts | 266 | standing (232: 177 intransitive, 19 transitive, 14 "counts as", 21 participle "counting X", 1 the defined term); counts toward (7); a tally (26 + 1 in CDDL) |
| line | 183 | a header line (122); a signer's line within an agreement (31); a line of text (22); a line of acts, the generic word of three definitions (5); the signer's line as the sequence (3) |
| sort | 28 | a power's sort (25 + 2 in CDDL); "sorted" in one CDDL comment |

Collisions within one sentence: chain 12, kind 11, key 18 (before the pass; after it most are "field N" beside a key), counts 4, line 6, sort 0.

**"Counts", the proposal** (the inventory's, repeated): sense 1 and its frames are one meaning, *to be reckoned by every verifier, from the bytes it holds, as holding*; sense 2, "counts toward", is a tally whose result decides standing; sense 3 is the ordinary word. One definition covers 1 and 2 and cannot cover 3. A frame-level sentence could read: *An act, a value or a key* **counts** *where every verifier, from the bytes it holds, reckons it as holding: as the one in effect at its place, as valid toward what a rule reads it for, or as made in the name it claims. The* counting *act or value is the one that counts; a verifier* counts *a thing as something where it so reckons it.* Its place would be his §3, where "an act that counts" first appears (73), or the primer. The tally sense then stays the ordinary word, and the four sentences where the two meet (542, 587, 1107, 1373) are the stated cost, or are reworded later ("numbered from 1", "tallies the receipts", "a number or a set": 27 words, no rule). So: one word and one definition; "two words" only if he wants those four sentences gone.

## 9. What looked like a rule problem, a contradiction or a gap

Reported, not fixed. Nothing below was changed.

1. **Two acts naming one `prev`** (C.2 above). Text (714) and Development (1572) hand the question to Identity's sequence checks and answer fork of nothing; Agreements (1407) calls the same shape in `previous` a fork under the frame's §3 Fork; the frame's §3 Sequences and Identity's kept tips say what a rotation keeps, not what two such acts are. His §3 Fork (83) is general ("two acts naming the same predecessor, neither replacing the other"); §5's gloss of the answer (193, "two held acts of one chain name the same predecessor") is narrower than §3 and than Identity's own forks (687: "two chain acts at one position, or two routes acts naming one predecessor") and Agreements'.
2. **"Predecessor"** is defined for `objects` (152) and used, undefined, for the numbered chains of routes and encryption keys (672, 687, 903, 963), whose acts name "the one before it" in their own payload, not in `objects`, and for the identity chain (548).
3. **The cMIP's words.** The frame's §6 says "A cMIP checks an act and gives its answer in the words of §5, with its ground" (221), and the preface now says so (9), as the brief directed; before the pass it said "what a cMIP or a Module says in its own words, even the same words, is kept apart from them (§5)". Identity's task 1 says "It produces the cMIP's own answer, in its own words, kept apart from the core's (the frame, §5)" (676); Text's task 4 says "The format's own reading of the text is in the format's own words, kept apart from the core's" (771), and Envelopes' task 5 "what a client displays for the media under the media type, in that cMIP's own words, kept apart from the core's" (947). Tasks 4 and 5 produce a rendering, not an answer, so they may be no conflict; 676 says "answer", against §6.
4. **"Anchored" has two readings.** The frame: "An act that names an anchoring is **anchored**" (252). Agreements 5.8.5: "Anchored to a record, in this part, means that the anchoring task answers that the act is in that record, at a point of it; an act that names an anchoring (the frame, §3) is not anchored to the record until the task so answers of it" (1453). Agreements says so openly; the frame's bold word carries the weaker meaning.
5. **"Statement" is bold twice with two senses**: a header line "is a **statement**, whose value is read from a field" (301) and Agreements' act "**Statement**: the act (type 1) made within Terms" (1181); and a relay program "states so in its statement" (265, 932, 939) is a third.
6. **One word, two things**, found in the bold inventory: *position* (an act's place in its sequence, the frame's `position`, 146; a chain act's place in the identity chain, Identity 319); *tip* (of a sequence, 146, 323; of a fork, Agreements 1193); *line* (three, above); *receipt* (a home receipt, Identity's bare word from 326 on; a payment receipt, Money 1003); *entry* (of a map, 16; of `objects`, 146; of a routes act, 330; of `powers`, 1187; Money's Entry, 998); *route* (to a Text act, 179; an entry of a routes act, 330); *pair* (an entry of `objects`, 124; Agreements' (spec, type), 1257); *four words* (the rail's, 995; Agreements', 1240); *proof* (Identity's, Money's, a filling's, the anchoring cMIP's); *address* (where a relay is reached, 91 and Identity's address hint; a sealed container's list of recipients, 803); *holder* (of an act, 165; of a spot's filling, 1183); *Author* and *Authors* (1184, 1240, both bold).
7. **The answer word "fork"** is bold in his §3 (83) and plain in §5's list (193), where every other answer is bold.
8. **After the pass, three shapes lag the conventions**: the preface's "A rule, a type, a key and a task keep their numbers" (18) two lines below "Field N"; "a field of the payload whose key each format gives" (171) pointing at the §9 bullet now called "The field of `text`"; and each part's "The answers of the frame (§5), as this part gives them" (687, 963, 1146, 1523, 1767), a bare §5 that is the frame's. None is a listed form; all are his or S5's.
9. **Appendix B's marking "shown, not compared"** (305) is a string clients write, and the seven sentences that echo it keep "shown" (part 3), while every other verb of the client's now reads "display"; so the marking is the one place where a client "shows". Its wording is his.
10. **"Counts" is defined only in Identity** (328, for Identity's objects) and used from his §3 on (73, 79, 85) and in every part; the proposal in part 8.
