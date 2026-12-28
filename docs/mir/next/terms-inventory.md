# The terms of the rewritten MIR: inventory (pass S2)

Scribe's inventory for pass S2, over `docs/mir/next/MIR.md` as it stood on `origin/main` before the pass (sha256 `81b67b4fb680740c9110da64254daa3c749e2835e7ca53387872761249e0684e`, 1,784 lines). Line numbers are the base text's; the pass adds one line (the preface's fifth convention, after line 18), so from line 19 on the result's numbers are one higher. This file is an inventory, not a proposal: it records what the text does. Where a judgement was needed (which sense a word has in a sentence), it is the scribe's and is marked so. Nothing here changes a rule.

Three parts: (1) every bold term; (2) every "show" form, classified; (3) the overload table for "chain", "kind", "key", "counts", "line" and "sort".

## Part 1. The bold terms

Every bold span of the text (`**…**`), 434 in all, is one of two things: a **term**, bold where it is defined (the preface's Bold convention), or a **label**, bold as the lead-in of a bullet, a task's name, an open parameter, the marking *Included commentary* or a header-lines lead-in. Terms are in table 1a, grouped: one row per term, with every line where it is bold. Labels are in table 1b. The split is the scribe's reading: a bold span that opens a bullet and is followed by a definition of the bold words is a term; one followed by a rule or a statement about something else is a label. Borderline rows are marked.

Statuses: **once** (bold in one place), **twice+** (bold in two or more places; the primer and the body both count), **used before** (the term, in the defined sense, appears in the text before the line that defines it; the preface and the primer count as uses). Where an earlier occurrence of the word is the ordinary word or another sense, the row says so and the term is not counted as used before. No term is bold without being defined somewhere: every bold span that is not a definition is a label (table 1b).

### 1a. Terms

| term | bold at line(s) | defined in | status | used before it is defined? |
|---|---|---|---|---|
| Act | 22, 45, 69 | the frame, How to read this document; the frame, 1. Purpose; the frame, 3. The act | defined twice or more | yes: line 16 (preface, "the shape of an act") |
| Verifier | 23, 45 | the frame, How to read this document; the frame, 1. Purpose | defined twice or more | yes: line 7 (preface) |
| Layer | 24, 47 | the frame, How to read this document; the frame, 1. Purpose | defined twice or more | yes: line 7 (preface) |
| Part | 25, 47 | the frame, How to read this document; the frame, 1. Purpose | defined twice or more | yes: line 7 (preface) |
| Specification | 26, 77 | the frame, How to read this document; the frame, 3. The act | defined twice or more | no |
| Fingerprint | 27, 71, 1213 | the frame, How to read this document; the frame, 3. The act; Agreements, 3. The data each act carries | defined twice or more | yes: line 26 (primer, Specification entry) |
| cMIP | 28, 47 | the frame, How to read this document; the frame, 1. Purpose | defined twice or more | yes: line 7 (preface) |
| Module | 29, 219 | the frame, How to read this document; the frame, 6. Sockets | defined twice or more | yes: line 7 (preface; body uses from 47 before the body definition at 219) |
| Socket | 30, 218, 1215 | the frame, How to read this document; the frame, 6. Sockets; Agreements, 3. The data each act carries | defined twice or more | yes: line 25 (primer, Part entry; body uses from 47 before 218) |
| Task | 31, 218 | the frame, How to read this document; the frame, 6. Sockets | defined twice or more | yes: line 18 (preface; body uses from 160 before 218) |
| Text act | 32, 179 | the frame, How to read this document; the frame, 4. The common fields | defined twice or more | no |
| Chain act | 33, 319 | the frame, How to read this document; Identity, 2. Definitions | defined twice or more | no |
| Everyday act | 34, 322 | the frame, How to read this document; Identity, 2. Definitions | defined twice or more | no |
| Sequence | 35, 145 | the frame, How to read this document; the frame, 3. The act | defined twice or more | no |
| Chain | 36, 152 | the frame, How to read this document; the frame, 3. The act | defined twice or more | yes: line 124 (the `objects` row of the outside table, before §3 Chains (the primer's line 33 and his line 80 use the identity-chain sense)) |
| Knot | 37, 81 | the frame, How to read this document; the frame, 3. The act | defined twice or more | no |
| Anchoring | 38, 82 | the frame, How to read this document; the frame, 3. The act | defined twice or more | no |
| Home | 39, 325 | the frame, How to read this document; Identity, 2. Definitions | defined twice or more | no |
| Relay | 40, 262 | the frame, How to read this document; the frame, 7. Relays, and the header's one rule | defined twice or more | yes: line 39 (primer, Home entry; body uses from 45 before 262) |
| Keeper | 41, 1191 | the frame, How to read this document; Agreements, 2. Definitions | defined twice or more | no |
| MOR | 45 | the frame, 1. Purpose | defined once | yes: line 1 (the title) |
| The core | 47 | the frame, 1. Purpose | defined once | yes: line 7 (preface) |
| the MIR | 47 | the frame, 1. Purpose | defined once | yes: line 1 (the title) |
| shown | 61, 192 | the frame, 2. The six layers, and the direction; the frame, 5. The answers | defined twice or more | no: line 17's "shown to a person" is the display sense (class c), not the answer word |
| client | 65 | the frame, 2. The six layers, and the direction | defined once | yes: line 7 (preface) |
| outside | 69 | the frame, 3. The act | defined once | no: the preposition (35, 47); the noun is first used at 69, where it is defined |
| inside | 69 | the frame, 3. The act | defined once | no |
| signature | 69 | the frame, 3. The act | defined once | yes: line 45 (his §1, "what a signature, a hash and an act are" (line 29's "signature scheme" is a compound)) |
| signer | 70 | the frame, 3. The act | defined once | yes: line 11 (preface; his line 65 ("the signer's own client") before the definition at 70) |
| identity | 70 | the frame, 3. The act | defined once | yes: line 45 (his §1, "signed by an identity" (line 7's "Identity" names the layer)) |
| Act id | 72 | the frame, 3. The act | defined once | yes: line 36 (primer, Chain entry) |
| Format | 75 | the frame, 3. The act | defined once | yes: line 16 (preface; body use at 57 before 75) |
| not an act of that layer | 76 | the frame, 3. The act | defined once | no |
| Type | 78 | the frame, 3. The act | defined once | yes: line 18 (preface; body use at 75 ("what a type of act carries") before 78) |
| public act | 79 | the frame, 3. The act | defined once | no |
| private act | 79 | the frame, 3. The act | defined once | no |
| Fork | 83, 83 | the frame, 3. The act | defined twice or more | no |
| Hint | 84 | the frame, 3. The act | defined once | no |
| Deterministic CBOR | 89 | the frame, 3. The act | defined once | yes: line 74 (his §3, "encoded in deterministic CBOR") |
| content key | 115 | the frame, 3. The act | defined once | yes: line 112 (the outside table's row, three lines before the sentence that defines it) |
| Running summary | 148 | the frame, 3. The act | defined once | yes: line 80 (his §3, "carries its position and running summary") |
| empty summary | 148 | the frame, 3. The act | defined once | yes: line 147 (the Sequences bullet, one line before) |
| root | 152 | the frame, 3. The act | defined once | yes: line 36 (primer, Chain entry; body use at 148 (the root of the Merkle mountain range: a second sense) before 152) |
| predecessor | 152 | the frame, 3. The act | defined once | yes: line 83 (his §3, Fork, "two acts naming the same predecessor") |
| Shown after | 159 | the frame, 3. The act | defined once | no |
| common field | 171 | the frame, 4. The common fields | defined once | yes: line 169 (the heading of §4) |
| `prev` | 173 | the frame, 4. The common fields | defined once | no |
| `objects` | 174 | the frame, 4. The common fields | defined once | no |
| `refs` | 175 | the frame, 4. The common fields | defined once | no |
| reference | 175 | the frame, 4. The common fields | defined once | no: line 94 "never a reference to a layer" is the ordinary word |
| `for` | 177 | the frame, 4. The common fields | defined once | no |
| root of an agreement | 177 | the frame, 4. The common fields | defined once | no |
| `text` | 179 | the frame, 4. The common fields | defined once | no |
| verifier's answer | 183 | the frame, 5. The answers | defined once | yes: line 9 (preface; body use at 167 before 183) |
| valid | 185 | the frame, 5. The answers | defined once | yes: line 65 (his §2) |
| not valid | 186 | the frame, 5. The answers | defined once | yes: line 177 (§4, `for`) |
| invalid | 187 | the frame, 5. The answers | defined once | yes: line 95 (§3 Encoding, "is invalid (§5)") |
| not an act | 188 | the frame, 5. The answers | defined once | no: defined twice under two strings: "not an act of that layer" (76, his) and "not an act" (188) |
| unchecked | 190 | the frame, 5. The answers | defined once | yes: line 73 (his §3) |
| not shown | 191 | the frame, 5. The answers | defined once | yes: line 147 (§3 Sequences, "is not shown as kept") |
| disputed | 194 | the frame, 5. The answers | defined once | no |
| dissolved | 195 | the frame, 5. The answers | defined once | no |
| not dissolved | 195 | the frame, 5. The answers | defined once | no |
| met | 195 | the frame, 5. The answers | defined once | no |
| not met | 195 | the frame, 5. The answers | defined once | no |
| settled | 195 | the frame, 5. The answers | defined once | no: line 194 "until it is settled within the rules" is the ordinary verb; Money's answer word is defined at 195 |
| not settled | 195 | the frame, 5. The answers | defined once | no |
| as shown | 199 | the frame, 5. The answers | defined once | yes: line 65 (his §2) |
| as anchored | 200 | the frame, 5. The answers | defined once | no |
| per anchoring | 202 | the frame, 5. The answers | defined once | no |
| relied on, set aside | 203 | the frame, 5. The answers | defined once | no |
| anchored | 252 | the frame, 6. Sockets | defined once | yes: line 160 (§3 Anchoring) |
| Header | 256 | the frame, 7. Relays, and the header's one rule | defined once | yes: line 179 (§4, `text`) |
| relay program | 262 | the frame, 7. Relays, and the header's one rule | defined once | yes: line 40 (primer, Relay entry; body use at 227 before 262) |
| lodges | 262 | the frame, 7. Relays, and the header's one rule | defined once | no: first used where defined |
| relays | 262 | the frame, 7. Relays, and the header's one rule | defined once | no: line 45's "Relays" is the noun in the acronym; the verb is first used where it is defined |
| fetches | 262 | the frame, 7. Relays, and the header's one rule | defined once | yes: line 175 (§4, `refs`, "An act fetched by following a reference") |
| The human form of a hash | 288 | the frame, Appendix A. Written for people | defined once | no |
| The labels | 289 | the frame, Appendix A. Written for people | defined once | no: line 258 "labels it" is the verb |
| Template | 300 | the frame, Appendix B. The header | defined once | no |
| statement | 301, 1181 | the frame, Appendix B. The header; Agreements, 2. Definitions | defined twice or more | yes: line 179 (Agreements' Statement is used at 179 before 1181; the header's "statement" (301) is a second sense bold under the same word) |
| pointer | 301 | the frame, Appendix B. The header | defined once | no: line 269 "a pointer to where its acts are found" is the ordinary word; Appendix B's pointer is a line whose value is a hash |
| The common lines | 302 | the frame, Appendix B. The header | defined once | yes: line 300 (the Template definition, two lines before) |
| Signing key | 315 | Identity, 2. Definitions | defined once | yes: line 34 (primer, Everyday act entry; body use at 108 (the outside table) before 315) |
| Chain key | 316 | Identity, 2. Definitions | defined once | yes: line 274 (frame §9, "scheme 2 the chain key's") |
| Owner | 318 | Identity, 2. Definitions | defined once | no |
| Identity chain | 319 | Identity, 2. Definitions | defined once | yes: line 35 (primer, Sequence entry; his line 80 before 319) |
| position | 319 | Identity, 2. Definitions | defined once | no: line 17 and the frame's `position` (146) are an act's position in its sequence; Identity's bold position is a chain act's place in the identity chain: two senses under one word |
| Genesis | 320 | Identity, 2. Definitions | defined once | yes: line 33 (primer; his line 70 before 320) |
| Rotation | 321 | Identity, 2. Definitions | defined once | yes: line 33 (primer; body use at 194 before 321) |
| Kept tip | 323 | Identity, 2. Definitions | defined once | no |
| kept ancestry | 323 | Identity, 2. Definitions | defined once | no |
| Disowned | 324 | Identity, 2. Definitions | defined once | yes: line 194 (§5, disputed) |
| operator | 325 | Identity, 2. Definitions | defined once | no |
| address hint | 325 | Identity, 2. Definitions | defined once | no |
| self-hosted | 325 | Identity, 2. Definitions | defined once | no |
| self-hosted identity | 325 | Identity, 2. Definitions | defined once | no |
| Home receipt | 326 | Identity, 2. Definitions | defined once | yes: line 325 (the Home entry, one line before) |
| Home rule | 327 | Identity, 2. Definitions | defined once | yes: line 321 (the Rotation entry) |
| authoritative | 327 | Identity, 2. Definitions | defined once | no |
| threshold | 327 | Identity, 2. Definitions | defined once | no |
| Counts | 328 | Identity, 2. Definitions | defined once | yes: line 73 (his §3 "an act that counts"; the frame uses the verb throughout before Identity §2 defines it for Identity's objects) |
| Log summary | 329 | Identity, 2. Definitions | defined once | no |
| auditor | 329 | Identity, 2. Definitions | defined once | no |
| cosignature | 329 | Identity, 2. Definitions | defined once | yes: line 328 (the Counts entry, one line before) |
| absence statement | 329 | Identity, 2. Definitions | defined once | yes: line 328 (the Counts entry, one line before) |
| audit | 329 | Identity, 2. Definitions | defined once | yes: line 321 (the Rotation entry) |
| cosigned | 329 | Identity, 2. Definitions | defined once | no |
| Route | 330 | Identity, 2. Definitions | defined once | no: line 179's "route" is the route to a Text act (frame §4); Identity's Route is an entry of a routes act: two senses |
| scope | 330 | Identity, 2. Definitions | defined once | no |
| outbox route | 330 | Identity, 2. Definitions | defined once | no |
| inbox route | 330 | Identity, 2. Definitions | defined once | no |
| Name | 331 | Identity, 2. Definitions | defined once | no: lines 25 and 57 use the ordinary word; Identity's Name is a name act |
| name withdrawal | 331 | Identity, 2. Definitions | defined once | no |
| Link | 332 | Identity, 2. Definitions | defined once | yes: line 235 (the task table, "Outside link proofs") |
| link claim | 332 | Identity, 2. Definitions | defined once | yes: line 252 (frame §6) |
| link confirmation | 332 | Identity, 2. Definitions | defined once | no |
| link termination | 332 | Identity, 2. Definitions | defined once | no |
| Declaration | 333 | Identity, 2. Definitions | defined once | yes: line 321 (the Rotation entry) |
| declarations slot | 333 | Identity, 2. Definitions | defined once | no |
| End | 334 | Identity, 2. Definitions | defined once | no: line 61 "What ends an act" is the verb; Identity's End is a declaration |
| transfer | 334 | Identity, 2. Definitions | defined once | no |
| Homeless rotation | 335 | Identity, 2. Definitions | defined once | yes: line 329 (the Log summary entry) |
| gone | 335 | Identity, 2. Definitions | defined once | no |
| Objection | 336 | Identity, 2. Definitions | defined once | yes: line 325 (the Home entry) |
| Closure | 337 | Identity, 2. Definitions | defined once | no |
| Escape endorsement | 338 | Identity, 2. Definitions | defined once | no |
| escape with both keys | 338 | Identity, 2. Definitions | defined once | no |
| abandoned | 338 | Identity, 2. Definitions | defined once | no |
| Final | 339 | Identity, 2. Definitions | defined once | no |
| provisional | 339 | Identity, 2. Definitions | defined once | no |
| Succession | 340 | Identity, 2. Definitions | defined once | no |
| recovery | 340 | Identity, 2. Definitions | defined once | no |
| The chain key commitment | 346 | Identity, 3. The data each act carries | defined once | no |
| proven dishonest | 616 | Identity, 4. The validity rules | defined once | yes: line 542 (rule 28, before rule 45 defines it) |
| Text field | 701 | Text, 2. Definitions | defined once | yes: line 74 (his §3, "Every text field is canonical text") |
| Canonical text | 702 | Text, 2. Definitions | defined once | yes: line 32 (primer, Text act entry; his line 74 before 702) |
| Text | 703 | Text, 2. Definitions | defined once | no: "Text" before 703 names the layer; the defined Text is the string a Text act carries |
| Text format | 704 | Text, 2. Definitions | defined once | yes: line 236 (the task table) |
| Plain text | 705 | Text, 2. Definitions | defined once | yes: line 704 (the Text format entry, one line before) |
| Bidirectional controls | 706 | Text, 2. Definitions | defined once | no |
| Warning | 707 | Text, 2. Definitions | defined once | no |
| space characters | 757 | Text, 4. The validity rules | defined once | yes: line 737 (rule 2, "the space characters of rule 10", before rule 10 defines them) |
| Envelope | 796 | Envelopes, 2. Definitions | defined once | no: "Envelopes" before 796 names the layer; the defined Envelope is the bytes of an act as a packet |
| Media | 797 | Envelopes, 2. Definitions | defined once | yes: line 219 (frame §6, "plays a kind of media" (line 45's "Media Over Relays" expands the acronym)) |
| Media type | 797 | Envelopes, 2. Definitions | defined once | no |
| Work | 798 | Envelopes, 2. Definitions | defined once | no: line 59 "nothing works without it" is the verb; Envelopes' Work is defined at 798 |
| Work hash | 798 | Envelopes, 2. Definitions | defined once | no |
| Bake | 799 | Envelopes, 2. Definitions | defined once | yes: line 792 (Envelopes §1) |
| Baker | 799 | Envelopes, 2. Definitions | defined once | no |
| Bare bake | 799 | Envelopes, 2. Definitions | defined once | no |
| Locked media | 800 | Envelopes, 2. Definitions | defined once | no |
| public media | 800 | Envelopes, 2. Definitions | defined once | no |
| Key delivery | 801 | Envelopes, 2. Definitions | defined once | yes: line 792 (Envelopes §1) |
| Encryption key | 802 | Envelopes, 2. Definitions | defined once | yes: line 179 (§4, `text`) |
| counting encryption key | 802 | Envelopes, 2. Definitions | defined once | no |
| Bare key | 802 | Envelopes, 2. Definitions | defined once | no |
| Sealed container | 803 | Envelopes, 2. Definitions | defined once | yes: line 792 (Envelopes §1) |
| container key | 803 | Envelopes, 2. Definitions | defined once | no |
| address | 803 | Envelopes, 2. Definitions | defined once | no: line 91 "an address or a hint" is a text string saying where something is found; Envelopes' address is a sealed container's list of recipients: two senses |
| Capsule | 803 | Envelopes, 2. Definitions | defined once | no |
| Recipient | 804 | Envelopes, 2. Definitions | defined once | yes: line 79 (his §3, "chosen recipients") |
| Storage and delivery policy | 805 | Envelopes, 2. Definitions | defined once | no |
| wrap key | 817 | Envelopes, 3. The data each act carries | defined once | no |
| Payee | 991 | Money, 2. Definitions | defined once | yes: line 987 (Money §1) |
| Payer | 992 | Money, 2. Definitions | defined once | no |
| Rail | 993 | Money, 2. Definitions | defined once | yes: line 29 (primer, Module entry; body use at 209 before 993) |
| Rail Module | 993 | Money, 2. Definitions | defined once | yes: line 252 (frame §6) |
| purpose | 993 | Money, 2. Definitions | defined once | no: the headings "Purpose" (43 and each part's §1) are the ordinary word; Money's purpose is the invoice a payment answers |
| request rail | 993 | Money, 2. Definitions | defined once | no |
| push rail | 993 | Money, 2. Definitions | defined once | no |
| proof | 993 | Money, 2. Definitions | defined once | no: "proof" before 993 is Identity's (233, 252, 470) or the frame's; Money's bold proof is a rail's proof of a payment: several senses under one word |
| Payment cMIP | 994 | Money, 2. Definitions | defined once | yes: line 252 (frame §6) |
| The rail's four words | 995 | Money, 2. Definitions | defined once | no |
| Payment | 996 | Money, 2. Definitions | defined once | yes: line 211 (frame §6) |
| Unit | 997 | Money, 2. Definitions | defined once | no |
| Amount | 997, 1258 | Money, 2. Definitions; Agreements, 3. The data each act carries | defined twice or more | yes: line 301 (Appendix B, "An amount is written in Money's terms"; defined twice (Money 997, Agreements 1258)) |
| Entry | 998 | Money, 2. Definitions | defined once | no: line 16 "an entry of a map" and line 146 (an entry of `objects`) are other senses; Money's Entry is a place a payee can be paid |
| Payee pointer | 999 | Money, 2. Definitions | defined once | yes: line 998 (the Entry definition, one line before) |
| flow | 999 | Money, 2. Definitions | defined once | yes: line 660 (Identity rule 13, "the flow (Money)", a forward pointer) |
| Vault | 1000 | Money, 2. Definitions | defined once | yes: line 998 (the Entry definition) |
| two pots | 1000 | Money, 2. Definitions | defined once | no |
| Routing declaration | 1001 | Money, 2. Definitions | defined once | no |
| Custody declaration | 1001 | Money, 2. Definitions | defined once | no |
| Invoice | 1002 | Money, 2. Definitions | defined once | yes: line 195 (§5, settled) |
| Receipt | 1003 | Money, 2. Definitions | defined once | yes: line 212 (frame §6; Identity's bare "receipt" means a home receipt (326): two senses under one word) |
| Invoice end | 1004 | Money, 2. Definitions | defined once | yes: line 987 (Money §1) |
| closes | 1004 | Money, 2. Definitions | defined once | yes: line 179 (§4, `text`, "the act it serves, answers or closes") |
| Closed | 1004 | Money, 2. Definitions | defined once | no: "closed" before 1004 is the ordinary adjective (a closed list, 9; a closed map, 76); Money's Closed is of an invoice |
| Refund route | 1005 | Money, 2. Definitions | defined once | no |
| Trusted party | 1006 | Money, 2. Definitions | defined once | yes: line 995 (the rail's four words entry) |
| Agreement | 1179 | Agreements, 2. Definitions | defined once | yes: line 41 (primer, Keeper entry; body use at 57 before 1179) |
| Terms | 1180 | Agreements, 2. Definitions | defined once | yes: line 41 (primer, Keeper entry; body use at 177 before 1180) |
| Party | 1182, 1227 | Agreements, 2. Definitions; Agreements, 3. The data each act carries | defined twice or more | yes: line 178 (§4, `for`; defined twice (1182, 1227)) |
| role | 1182, 1227 | Agreements, 2. Definitions; Agreements, 3. The data each act carries | defined twice or more | no: "role" before 1182 is the ordinary word (39, 262, 325); Agreements' role is a party unknown when the Terms are made |
| spot | 1182 | Agreements, 2. Definitions | defined once | yes: line 248 (the task table) |
| Known party | 1183 | Agreements, 2. Definitions | defined once | no |
| Unknown party | 1183 | Agreements, 2. Definitions | defined once | no |
| filling | 1183 | Agreements, 2. Definitions | defined once | no: line 28 "filling one or more tasks" is the verb |
| filling's proof | 1183 | Agreements, 2. Definitions | defined once | no |
| holder | 1183 | Agreements, 2. Definitions | defined once | no: line 165 "any holder of the act" is the ordinary word; Agreements' holder is who fills a spot |
| Author | 1184 | Agreements, 2. Definitions | defined once | no: line 303 "a cMIP's author" is the ordinary word; Agreements' Author is a position in `parties` (also bold as "Authors" at 1240) |
| Assent | 1185 | Agreements, 2. Definitions | defined once | yes: line 747 (Text rule 6, "signs or assents to Terms") |
| Counter signature | 1185 | Agreements, 2. Definitions | defined once | yes: line 1181 (the Statement entry) |
| Completion | 1186 | Agreements, 2. Definitions | defined once | yes: line 177 (§4, `for`) |
| Power | 1187, 1240 | Agreements, 2. Definitions; Agreements, 3. The data each act carries | defined twice or more | yes: line 177 (§4, `for`; defined twice (1187, 1240)) |
| Delegate | 1187 | Agreements, 2. Definitions | defined once | no |
| delegating | 1187 | Agreements, 2. Definitions | defined once | no |
| mandate | 1187 | Agreements, 2. Definitions | defined once | yes: line 178 (§4, `for`) |
| Ending condition | 1188 | Agreements, 2. Definitions | defined once | yes: line 247 (the task table) |
| Obligation | 1189 | Agreements, 2. Definitions | defined once | yes: line 194 (§5, disputed) |
| Closing pointer | 1190 | Agreements, 2. Definitions | defined once | no |
| keepers' socket | 1191 | Agreements, 2. Definitions | defined once | no |
| at the keepers | 1191 | Agreements, 2. Definitions | defined once | no |
| Record | 1192 | Agreements, 2. Definitions | defined once | yes: line 38 (primer, Anchoring entry; body use at 45 before 1192) |
| unanchored | 1192 | Agreements, 2. Definitions | defined once | no |
| Line | 1193 | Agreements, 2. Definitions | defined once | no: the primer (35) and his line 80 use "line" of a sequence; Agreements' Line is one signer's acts within one agreement: two senses, and the header's "line" a third |
| Tip | 1193 | Agreements, 2. Definitions | defined once | no: the frame (146, 148) and Identity (323, kept tip) use "tip" of a sequence; Agreements' Tip is an act of a fork: two senses under one word |
| shared act | 1193 | Agreements, 2. Definitions | defined once | no |
| Branch | 1193 | Agreements, 2. Definitions | defined once | no: line 152 "a chain MAY branch and merge" is the verb |
| built on | 1193 | Agreements, 2. Definitions | defined once | no: line 644 "every rotation built on it" is the ordinary phrase; Agreements defines it for its branches |
| set aside | 1193 | Agreements, 2. Definitions | defined once | yes: line 203 (frame §5, the answer "relied on, set aside"; bold again at 1193) |
| attempt | 1193 | Agreements, 2. Definitions | defined once | no: line 522 "attempts to reach the homes" is the ordinary word; Agreements' attempt is an act of a branch set aside |
| Resolve | 1194 | Agreements, 2. Definitions | defined once | no: his line 83 "what resolves it" and line 609 are the verb; the Statement kind is defined at 1194 |
| Contest | 1195 | Agreements, 2. Definitions | defined once | yes: line 194 (§5, disputed, "a contest may follow") |
| Reliance | 1196 | Agreements, 2. Definitions | defined once | no |
| rests on | 1196 | Agreements, 2. Definitions | defined once | yes: line 65 (his §2 "an act that rests on a layer above"; the frame uses the phrase throughout before Agreements defines it at 1196) |
| Settlement | 1197 | Agreements, 2. Definitions | defined once | no: line 609 "by settlement under the rule" is Identity's ordinary use; Agreements' Settlement is defined at 1197 |
| An identifier | 1214 | Agreements, 3. The data each act carries | defined once | no: line 27 "the identifier the core gives" is the ordinary word |
| The body | 1221 | Agreements, 3. The data each act carries | defined once | yes: line 179 (§4, `text`, "Terms by `body`") |
| Authors | 1240 | Agreements, 3. The data each act carries | defined once | yes: line 1180 (the Terms entry; "Author" is also bold at 1184) |
| The four words | 1240 | Agreements, 3. The data each act carries | defined once | no: line 995 "The rail's four words" is Money's term for a rail Module's answers; Agreements' four words are the four Statement kinds: two "four words" |
| A kind | 1240 | Agreements, 3. The data each act carries | defined once | yes: line 1181 (the Statement entry, "a Statement of a kind a cMIP defines" (the ordinary word is used from line 7)) |
| `previous` | 1240 | Agreements, 3. The data each act carries | defined once | no |
| The pair | 1257 | Agreements, 3. The data each act carries | defined once | no: line 124's "pairs" are the entries of `objects`; Agreements' pair is (spec, type) |
| Specification act | 1556 | Development, 2. Definitions | defined once | yes: line 1552 (Development §1) |
| Kind of a specification | 1557 | Development, 2. Definitions | defined once | no |
| Creator | 1558 | Development, 2. Definitions | defined once | no |
| Adoption | 1559 | Development, 2. Definitions | defined once | yes: line 1552 (Development §1) |
| adopts | 1559 | Development, 2. Definitions | defined once | yes: line 252 (frame §6, "the cMIP the reader adopts") |
| Verification rule | 1560 | Development, 2. Definitions | defined once | yes: line 209 (frame §6) |
| Machine | 1561 | Development, 2. Definitions | defined once | yes: line 219 (frame §6) |
| Relay question | 1562 | Development, 2. Definitions | defined once | no |
| Successor | 1563 | Development, 2. Definitions | defined once | yes: line 1552 (Development §1) |

Terms: 244 distinct. 217 defined once; 27 defined twice or more. Used before defined, in the defined sense: 108. Earlier occurrences that are another sense or the ordinary word, so not counted: 35.

### 1b. Labels: bold that is not a definition

The preface's Bold convention says a term in bold is defined where it first appears. These spans are bold for another reason: they lead a bullet, name a task or an open parameter, or mark included commentary. They define nothing and are listed so the lead can see the second use of bold whole. Kinds: *lead-in* (the first words of a bullet, stating its subject), *lead-in (header lines)* (the same in each part's §8), *task name* (each part's §5), *open parameter* (each part's §6, and the frame's §9), *marking* (the italic-and-bold *Included commentary*).

| line | bold text | kind | where |
|---|---|---|---|
| 15 | Bold. | lead-in | the frame, How to read this document |
| 16 | Key N. | lead-in | the frame, How to read this document |
| 17 | Counted from 1. | lead-in | the frame, How to read this document |
| 18 | Numbers are stable. | lead-in | the frame, How to read this document |
| 53 | *Included commentary. | marking | the frame, 1. Purpose |
| 61 | The direction. | lead-in | the frame, 2. The six layers, and the direction |
| 65 | Client conformance. | lead-in | the frame, 2. The six layers, and the direction |
| 70 | One signer. | lead-in | the frame, 3. The act |
| 73 | How an act is signed. | lead-in | the frame, 3. The act |
| 74 | How an act is written. | lead-in | the frame, 3. The act |
| 76 | Closed formats. | lead-in | the frame, 3. The act |
| 79 | Public and private. | lead-in | the frame, 3. The act |
| 80 | The signer's line. | lead-in | the frame, 3. The act |
| 85 | Held, or not held. | lead-in | the frame, 3. The act |
| 90 | Tags and simple values | lead-in | the frame, 3. The act |
| 91 | Formats | lead-in | the frame, 3. The act |
| 92 | Absent fields. | lead-in | the frame, 3. The act |
| 93 | Keys. | lead-in | the frame, 3. The act |
| 94 | Hashes in an act. | lead-in | the frame, 3. The act |
| 95 | Text in an act. | lead-in | the frame, 3. The act |
| 96 | A signature inside a payload | lead-in | the frame, 3. The act |
| 97 | No length bound. | lead-in | the frame, 3. The act |
| 139 | Opening. | lead-in | the frame, 3. The act |
| 141 | Fresh values. | lead-in | the frame, 3. The act |
| 221 | Answers with their ground. | lead-in | the frame, 6. Sockets |
| 223 | What no cMIP may break | lead-in | the frame, 6. Sockets |
| 227 | *Included commentary. | marking | the frame, 6. Sockets |
| 229 | The one numbering. | lead-in | the frame, 6. Sockets |
| 260 | *Included commentary. | marking | the frame, 7. Relays, and the header's one rule |
| 262 | The three verbs. | lead-in | the frame, 7. Relays, and the header's one rule |
| 273 | The fingerprints of this document. | lead-in | the frame, 9. Open technical parameters |
| 274 | The founding signature schemes | open parameter | the frame, 9. Open technical parameters |
| 275 | The lock | open parameter | the frame, 9. Open technical parameters |
| 276 | How an act is anchored | open parameter | the frame, 9. Open technical parameters |
| 277 | The key of `text` | open parameter | the frame, 9. Open technical parameters |
| 278 | The identifier of a relay | open parameter | the frame, 9. Open technical parameters |
| 279 | The nesting depth | open parameter | the frame, 9. Open technical parameters |
| 280 | Test vectors | open parameter | the frame, 9. Open technical parameters |
| 291 | No form for a secret. | lead-in | the frame, Appendix A. Written for people |
| 292 | Where it lives. | lead-in | the frame, Appendix A. Written for people |
| 303 | No line | lead-in | the frame, Appendix B. The header |
| 304 | The least form. | lead-in | the frame, Appendix B. The header |
| 305 | Matching. | lead-in | the frame, Appendix B. The header |
| 317 | *Included commentary. | marking | Identity, 2. Definitions |
| 347 | The signature schemes. | lead-in | Identity, 3. The data each act carries |
| 355 | Hashes. | lead-in | Identity, 3. The data each act carries |
| 356 | The forms this part's formats use | lead-in | Identity, 3. The data each act carries |
| 367 | The outside and the inside of Identity's acts. | lead-in | Identity, 3. The data each act carries |
| 368 | What an Identity act names in `objects`. | lead-in | Identity, 3. The data each act carries |
| 369 | Which key signs which type. | lead-in | Identity, 3. The data each act carries |
| 370 | Types not written. | lead-in | Identity, 3. The data each act carries |
| 470 | The proofs a verifier is handed. | lead-in | Identity, 3. The data each act carries |
| 557 | *Included commentary. | marking | Identity, 4. The validity rules |
| 612 | *Included commentary. | marking | Identity, 4. The validity rules |
| 676 | Task 1, Identity proofs and credentials. | task name | Identity, 5. The tasks |
| 677 | Task 2, Naming. | task name | Identity, 5. The tasks |
| 678 | Task 3, Outside link proofs. | task name | Identity, 5. The tasks |
| 683 | A shorter proof that an act was kept. | open parameter | Identity, 6. Open technical parameters |
| 691 | On a list in a header | lead-in (header lines) | Identity, 8. Header lines |
| 713 | One type. | lead-in | Text, 3. The data each act carries |
| 714 | No chain, no tag. | lead-in | Text, 3. The data each act carries |
| 716 | *Included commentary. | marking | Text, 3. The data each act carries |
| 771 | Task 4, Text format. | task name | Text, 5. The task |
| 772 | What a format may hide. | lead-in | Text, 5. The task |
| 773 | The floor: what no format hides. | lead-in | Text, 5. The task |
| 778 | The fingerprint of this part | open parameter | Text, 6. Open technical parameters |
| 779 | Length bounds. | open parameter | Text, 6. Open technical parameters |
| 785 | The header in a text. | lead-in (header lines) | Text, 8. Header lines |
| 811 | Three types. | lead-in | Envelopes, 3. The data each act carries |
| 812 | Tags and hashes. | lead-in | Envelopes, 3. The data each act carries |
| 813 | The forms used by this part's formats | lead-in | Envelopes, 3. The data each act carries |
| 819 | Sealing. | lead-in | Envelopes, 3. The data each act carries |
| 820 | Opening a container. | lead-in | Envelopes, 3. The data each act carries |
| 821 | Which chain this part reads. | lead-in | Envelopes, 3. The data each act carries |
| 895 | *Included commentary. | marking | Envelopes, 4. The validity rules |
| 933 | *Included commentary. | marking | Envelopes, 4. The validity rules |
| 947 | Task 5, Media interpretation. | task name | Envelopes, 5. The task |
| 951 | This part's fingerprint | open parameter | Envelopes, 6. Open technical parameters |
| 952 | The key-exchange scheme. | open parameter | Envelopes, 6. Open technical parameters |
| 953 | The lock for media | open parameter | Envelopes, 6. Open technical parameters |
| 954 | The conformance vectors of this part | open parameter | Envelopes, 6. Open technical parameters |
| 955 | The key of `text` on a bake | open parameter | Envelopes, 6. Open technical parameters |
| 956 | Holding from the baker. | open parameter | Envelopes, 6. Open technical parameters |
| 957 | A key delivery for an act that reaches no Text act. | open parameter | Envelopes, 6. Open technical parameters |
| 958 | How a client finds what is addressed to it | open parameter | Envelopes, 6. Open technical parameters |
| 959 | Bounds. | open parameter | Envelopes, 6. Open technical parameters |
| 967 | In the kind line of a header | lead-in (header lines) | Envelopes, 8. Header lines |
| 1013 | Four types. | lead-in | Money, 3. The data each act carries |
| 1014 | Three declarations. | lead-in | Money, 3. The data each act carries |
| 1015 | No tag. | lead-in | Money, 3. The data each act carries |
| 1016 | The forms of this part's fields | lead-in | Money, 3. The data each act carries |
| 1021 | The chain this part reads. | lead-in | Money, 3. The data each act carries |
| 1022 | The route to a text | lead-in | Money, 3. The data each act carries |
| 1087 | *Included commentary. | marking | Money, 4. The validity rules |
| 1129 | Task 6, Payment. | task name | Money, 5. The tasks |
| 1130 | Task 16, Routing. | task name | Money, 5. The tasks |
| 1131 | Task 17, Custody. | task name | Money, 5. The tasks |
| 1135 | The fingerprint `MONEY` | open parameter | Money, 6. Open technical parameters |
| 1136 | The type numbers | open parameter | Money, 6. Open technical parameters |
| 1136 | the keys | open parameter | Money, 6. Open technical parameters |
| 1136 | the kinds | open parameter | Money, 6. Open technical parameters |
| 1137 | The vault entry's form, and the form of `paid` | open parameter | Money, 6. Open technical parameters |
| 1138 | The payment commitment | open parameter | Money, 6. Open technical parameters |
| 1139 | Rail proof formats and vault-source formats | open parameter | Money, 6. Open technical parameters |
| 1140 | The unit's name | open parameter | Money, 6. Open technical parameters |
| 1141 | Where the chain holds no custody declaration | open parameter | Money, 6. Open technical parameters |
| 1142 | No bound. | open parameter | Money, 6. Open technical parameters |
| 1150 | The kind line | lead-in (header lines) | Money, 8. Header lines |
| 1151 | The chain line. | lead-in (header lines) | Money, 8. Header lines |
| 1152 | Matched lines | lead-in (header lines) | Money, 8. Header lines |
| 1165 | The comparison. | lead-in (header lines) | Money, 8. Header lines |
| 1171 | Agreements is not to be used bare. | lead-in | Agreements, |
| 1204 | Two types. | lead-in | Agreements, 3. The data each act carries |
| 1205 | No tag of its own. | lead-in | Agreements, 3. The data each act carries |
| 1206 | How the acts of an agreement are tied. | lead-in | Agreements, 3. The data each act carries |
| 1207 | This part's route to a text | lead-in | Agreements, 3. The data each act carries |
| 1259 | Lists. | lead-in | Agreements, 3. The data each act carries |
| 1341 | Not an Agreements act | lead-in | Agreements, 3. The data each act carries |
| 1342 | Invalid, of this part | lead-in | Agreements, 3. The data each act carries |
| 1343 | Not read | lead-in | Agreements, 3. The data each act carries |
| 1386 | Where a dissolution stands | lead-in | Agreements, 4. The validity rules |
| 1391 | *Included commentary. | marking | Agreements, 4. The validity rules |
| 1513 | The fingerprint `AGREEMENTS` | open parameter | Agreements, 6. Open technical parameters |
| 1514 | The keys of this part | open parameter | Agreements, 6. Open technical parameters |
| 1515 | How Terms name their record | open parameter | Agreements, 6. Open technical parameters |
| 1516 | The anchoring cMIP's proof | open parameter | Agreements, 6. Open technical parameters |
| 1517 | How a cMIP declares what it needs | open parameter | Agreements, 6. Open technical parameters |
| 1517 | how a cMIP names a part | open parameter | Agreements, 6. Open technical parameters |
| 1518 | The pair's `spec` | open parameter | Agreements, 6. Open technical parameters |
| 1519 | No bound of this part. | open parameter | Agreements, 6. Open technical parameters |
| 1527 | The kind line of this part | lead-in (header lines) | Agreements, 8. Header lines |
| 1528 | This part's chain line. | lead-in (header lines) | Agreements, 8. Header lines |
| 1529 | Matching this part's lines | lead-in (header lines) | Agreements, 8. Header lines |
| 1569 | A single type. | lead-in | Development, 3. The data each act carries |
| 1570 | One tag. | lead-in | Development, 3. The data each act carries |
| 1571 | Numbers never reused. | lead-in | Development, 3. The data each act carries |
| 1572 | No chain of its own. | lead-in | Development, 3. The data each act carries |
| 1573 | Development's route to a text | lead-in | Development, 3. The data each act carries |
| 1574 | Development's forms | lead-in | Development, 3. The data each act carries |
| 1665 | *Included commentary. | marking | Development, 3. The data each act carries |
| 1716 | *Included commentary. | marking | Development, 4. The validity rules |
| 1739 | *Included commentary. | marking | Development, 4. The validity rules |
| 1745 | No task. | lead-in | Development, 5. No task handed |
| 1746 | What a cMIP declares. | lead-in | Development, 5. No task handed |
| 1747 | A declaration's kind. | lead-in | Development, 5. No task handed |
| 1751 | The seven names, and the root. | open parameter | Development, 6. Open technical parameters |
| 1752 | The numbers of fields 14, 15 and 16, and of kinds 9 and 10 | open parameter | Development, 6. Open technical parameters |
| 1753 | The form in which a specification gives the translation of its parameters | open parameter | Development, 6. Open technical parameters |
| 1754 | How a cMIP names a part of the words | open parameter | Development, 6. Open technical parameters |
| 1755 | What a cMIP needs that depends on its parameters | open parameter | Development, 6. Open technical parameters |
| 1756 | The word of the chain line's entry | open parameter | Development, 6. Open technical parameters |
| 1757 | How a specification's words state, for people, what its fields declare | open parameter | Development, 6. Open technical parameters |
| 1758 | The names of the relay questions, and the two words that end a list | open parameter | Development, 6. Open technical parameters |
| 1759 | A key-exchange specification for sealing | open parameter | Development, 6. Open technical parameters |
| 1760 | A socket naming a specification that is no cMIP | open parameter | Development, 6. Open technical parameters |
| 1761 | A number in field 2 that the frame's table does not give | open parameter | Development, 6. Open technical parameters |
| 1762 | A number in field 16 that the frame does not count | open parameter | Development, 6. Open technical parameters |
| 1763 | No bounds on a specification. | open parameter | Development, 6. Open technical parameters |
| 1771 | Development's kind line | lead-in (header lines) | Development, 8. Header lines |
| 1772 | Development's chain line. | lead-in (header lines) | Development, 8. Header lines |

Labels: 160 spans: 76 lead-in; 50 open parameter; 14 marking; 12 lead-in (header lines); 8 task name.

Two labels name things the text later uses as terms without defining them elsewhere: **The founding signature schemes** (274) is the only place "founding scheme" is explained, and **The lock** (275) the only place "the lock" is; both are §9 open parameters, bold as such. Three words the header lines use as names, "chain line", "kind line" and "text line", are bold only inside lead-ins (1150, 1151, 1527, 1528, 1771, 1772) and are defined by Appendix B's list of common lines (302) without being bold there.

## Part 2. The "show" forms

Every occurrence of show, shows, shown and showing, 279 in all, classified: **(a)** the answer word *shown* and its kin (*shown*, *not shown*, *as shown*, "shown so", "shown where", "shown as", "is shown" of an answer); **(b)** "shown after" and its negation ("no order shown between"); **(c)** what a client displays to a person: the client's verb; **(d)** what evidence makes visible ("the acts show that", "the bytes show", "the proof shows"); **(e)** anything else. Only (c) is replaced in this pass. Of (c), three occurrences are in his sections (65.1, 65.2, 84.1) and are left as they are. The classification is the scribe's; every row was read in its sentence.

| line.n | form | class | context |
|---|---|---|---|
| 17.1 | shown | c | …- **Counted from 1.** A position that the bytes count from 0 is [[shown]] to a person counted from 1 (Appendix B).… |
| 61.1 | shown | a (his) | …on which everything rests; by nothing above. Of what rests on a layer above, it answers **[[shown]]** (§5), naming what it rests on: it establishes that the act names that thing, and no mor… |
| 65.1 | shows | c (his: unchanged, listed for the lead) | …**Client conformance.** A **client** is software that holds, [[shows]], signs and sends acts for a person. Every client implements Identity, Text and Envelopes.… |
| 65.2 | shows | c (his: unchanged, listed for the lead) | …ent that reads a layer and not the layers above it is a complete client of that layer: it [[shows]] an act that rests on a layer above as shown, naming what it rests on. A client MUST NOT s… |
| 65.3 | shown | a (his) | …ove it is a complete client of that layer: it shows an act that rests on a layer above as [[shown]], naming what it rests on. A client MUST NOT sign, pay or accept anything whose specificat… |
| 81.1 | show | b (his) | …er acts across signers. Where no knot ties two acts, directly or through others, the acts [[show]] no order between them.… |
| 84.1 | show | c (his: unchanged, listed for the lead) | …- **Hint**: a field that only helps a reader find or [[show]] something: where a home can be reached, where bytes can be fetched, a note for a client. … |
| 147.1 | shown | a | …rst. An act that does not fit its place in its sequence cannot be proven kept, and is not [[shown]] as kept.… |
| 159.1 | Shown | b | …- **[[Shown]] after**: act B is shown after act A when the verifier holds a path of acts from B back to… |
| 159.2 | shown | b | …- **Shown after**: act B is [[shown]] after act A when the verifier holds a path of acts from B back to A, each naming the one … |
| 159.3 | show | b | …eld, the order is unchecked (§5). Two acts joined by no path, directly or through others, [[show]] no order between them.… |
| 161.1 | show | d | …, or that an act does not exist. Every answer of absence is given as far as the acts held [[show]] (§5, as shown).… |
| 161.2 | shown | a | …act does not exist. Every answer of absence is given as far as the acts held show (§5, as [[shown]]).… |
| 177.1 | shown | a | …t else of them bears on it is Agreements' part. The layer the act belongs to answers only [[shown]] (§5), naming the agreement. An act that carries no `for` is made in its signer's name onl… |
| 179.1 | show | c | …m: an act of Text, type 0, whose payload carries one canonical text, which any client can [[show]], with its header (§7). Every act of Envelopes, Money, Agreements and Development MUST rea… |
| 187.1 | show | d | …- **invalid**: the act's own bytes [[show]] that it cannot count as what it claims to be: its locked bytes, key or commitment do not … |
| 187.2 | shows | e (the verifier presents, beside its answer) | …f one of its checks. An invalid act counts for nothing; it stays readable, and a verifier [[shows]] it, with the answer. An act is never invalid where an act the verifier does not hold coul… |
| 189.1 | shows | c | …ney act", or with the cMIP's where a cMIP's type was named; one wording, so that a client [[shows]] one thing.… |
| 191.1 | shown | a | …- **not [[shown]]**: the verifier lacks nothing, the acts it holds do not establish what is asked, and no a… |
| 191.2 | shown | a | …en two acts, nothing to resolve, an act not yet anchored. A verifier MUST state, with not [[shown]], what is not shown and why, and, where an act it does not hold might show it, that too.… |
| 191.3 | shown | a | …g to resolve, an act not yet anchored. A verifier MUST state, with not shown, what is not [[shown]] and why, and, where an act it does not hold might show it, that too.… |
| 191.4 | show | d | …tate, with not shown, what is not shown and why, and, where an act it does not hold might [[show]] it, that too.… |
| 192.1 | shown | a | …- **[[shown]]**: the acts the verifier holds establish it under the rules. Of a thing that rests on a h… |
| 192.2 | shown | a | …the verifier holds establish it under the rules. Of a thing that rests on a higher layer, [[shown]] says that the act names it, and no more; the verdict is left to the layer that holds the … |
| 199.1 | shown | a | …- **as [[shown]]**: as far as the acts the verifier holds show. Every answer of absence (nothing later, no… |
| 199.2 | show | d | …- **as shown**: as far as the acts the verifier holds [[show]]. Every answer of absence (nothing later, not ended, no second act) carries it, and names … |
| 201.1 | shown | a | … Where an answer rests on the anchoring the Terms name, as anchored takes the place of as [[shown]].… |
| 210.1 | shows | c | …- Where two layers answer of one act, each answers in its own right, and a client [[shows]] each answer marked as its layer's.… |
| 213.1 | shown | a | …n answer rests on answers unchecked, and says how far it followed. It MUST NOT answer not [[shown]] or invalid because it stopped.… |
| 214.1 | shown | a | …d). Where the acts held cannot compute an answer, the verifier says so, by unchecked, not [[shown]] or disputed, and leaves it to people.… |
| 223.1 | shown | a | …ty's signature; no cMIP answers over a dispute without naming it, and what is disputed is [[shown]] disputed until it is settled; the direction between the layers. Each layer's part names i… |
| 258.1 | shows | c | …ST write every line from the fields of the act, never from a person's hand. A client that [[shows]] an act with its text MUST check that each line the act's fields state is found in the hea… |
| 258.2 | shows | d | …eck this: a compromised client writes the text, the header and the act alike, and nothing [[shows]].… |
| 291.1 | shown | e (a reader (the software that reads a human form) is shown a string) | … No secret, a private key or a content key among them, has a human form; a reader that is [[shown]] one in a human form has been shown something no client writes.… |
| 291.2 | shown | e (a reader is shown a string) | …ent key among them, has a human form; a reader that is shown one in a human form has been [[shown]] something no client writes.… |
| 300.1 | shows | c | …t the words mean, whether something is the latest, and every answer of §5, which a client [[shows]] beside the header, marked as the verifier's, and never in it.… |
| 301.1 | shown | c | …between two parts of a value is one space. A position that the bytes count from 0 MUST be [[shown]] counted from 1.… |
| 305.1 | shown | e (echo of Appendix B's marking "shown, not compared" (305), a literal string a client writes; left with the marking) | …after the text, is compared with the nearest block on its route, and its common lines are [[shown]] and not compared, each marked "shown, not compared". A pointer is compared by the fingerp… |
| 305.2 | shown | e (the literal label "shown, not compared") | …nearest block on its route, and its common lines are shown and not compared, each marked "[[shown]], not compared". A pointer is compared by the fingerprint it shows, whatever is written be… |
| 305.3 | shows | e (a header line shows a value) | … compared, each marked "shown, not compared". A pointer is compared by the fingerprint it [[shows]], whatever is written beside it; `this text` with the text's own act id; `act` and a numbe… |
| 305.4 | shown | e (the literal label "shown: not a line to compare") | …d; `act` and a number with the act of that block. A line that no rule compares is marked "[[shown]]: not a line to compare", whatever the header holds. Each line compared is one of: matchin… |
| 323.1 | show | d | …ation is its kept tips and every act they descend from through `prev`, so that anyone can [[show]] that an act lies within it without opening a private act.… |
| 335.1 | shown | a | …eless rotation**: a rotation marked homeless, by which an owner whose homes are **gone**, [[shown]] no longer to serve as rule 46 says, moves the identity to new homes under the new homes' … |
| 336.1 | showing | d | …2) by the operator of a home a homeless rotation leaves, naming the homeless rotation and [[showing]] the home alive after it was made.… |
| 522.1 | shown | a | …es. An answer that rests on the verifier's own failed attempt to reach a home is given as [[shown]], naming the attempt; reading and following the identity MAY rest on such an answer, and n… |
| 556.1 | shows | d | …n. An end gives no authority and moves nothing; its pointer is the holder's own claim and [[shows]] nothing of the other side; a link confirmed while the identity lived shows both sides.… |
| 556.2 | shows | d | … own claim and shows nothing of the other side; a link confirmed while the identity lived [[shows]] both sides.… |
| 563.1 | shown | a | …whose `binding` names the latest chain act, which no rotation has yet judged, is valid as [[shown]]: it may yet be left out. Nothing another identity does keeps a left-out or disowned act v… |
| 577.1 | shows | d | …is ignored for every purpose. No verifier can check that a home keeps rules 19 and 20: it [[shows]] only through receipts, cosigned summaries and the other homes, and no omission is provabl… |
| 587.1 | shown | a | …eft out or disowned, or bound to a rotation its signer's escape endorsement abandoned, is [[shown]] and decides nothing, with one exception. A receipt is an everyday act of its operator, an… |
| 591.1 | shown | a | …ntity. What a verifier's own attempts to reach the homes yield is read as rule 5 says: as [[shown]], naming the attempt.… |
| 605.1 | shows | c (reread: the client's verb beside the answer "not valid") | …A fork of the identity chain. A client [[shows]] the losing rotation as not valid, naming the one that counts. The acts bound to the losin… |
| 614.1 | show | e (the verifier presents, beside its answer) | …eck of rule 20, a verifier MUST count neither receipt while the conflict stands, and MUST [[show]] both with its answer. The other homes' receipts may still meet the rule, and a rotation t… |
| 620.1 | shows | d | … Where an identity requires an audit, a home receipt counts only where an inclusion proof [[shows]] it, at its log position, under a log summary of that home carrying at least the required … |
| 642.1 | shown | a | …ntity declares. Each counts only while its signer's chain keeps it valid; one left out is [[shown]], undoes nothing and proves nothing gone.… |
| 648.1 | shown | a | …s them is provably homeless; one that stops without a closure leaves its identities to be [[shown]] gone by absence statements or by the verifier's own attempt (rule 46, the fourth step; ru… |
| 654.1 | shown | a | …'s own failed attempt to reach an old home is the exception: a verifier MUST answer it as [[shown]], naming the attempt; nothing binding may rely on it, for every purpose but reading and fo… |
| 662.1 | shows | c | …mance:* a client MUST NOT display a claim without its confirmation as a link, wherever it [[shows]] it.… |
| 687.1 | shown | a | …lved. Fork: two chain acts at one position, or two routes acts naming one predecessor. As [[shown]]: every answer of which chain act is latest, and every answer that rests on the verifier's… |
| 697.1 | shows | c | …nt to, and a message every client reads whatever cMIPs the two clients use; what a client [[shows]] of a text, and what it shows a person before anything is signed; and the one task, how a … |
| 697.2 | shows | c | …ient reads whatever cMIPs the two clients use; what a client shows of a text, and what it [[shows]] a person before anything is signed; and the one task, how a text is shown under a format.… |
| 697.3 | shown | c | …xt, and what it shows a person before anything is signed; and the one task, how a text is [[shown]] under a format. An act of Text is checked by this part, by Identity's and by the frame, a… |
| 704.1 | shows | c | …cMIP that fills task 4, named by a Text act at key 1 of its payload: it says how a client [[shows]] that text beyond plain text, and may add rules of its own to the text under it. A Text ac… |
| 704.2 | shown | c | …nd may add rules of its own to the text under it. A Text act that names none has its text [[shown]] as plain text.… |
| 705.1 | shown | c | …- **Plain text**: a text [[shown]] as its bytes hold it: every character, each as itself, in order, a line ending at each U+… |
| 707.1 | shows | c | …- **Warning**: a note a client [[shows]] beside a text, about characters that can mislead a reader. It is the client's: no rule of… |
| 739.1 | shows | c (a heading) | …### What a client [[shows]]… |
| 741.1 | show | c | …Rule 3. Plain text, always. *Client conformance:* every client MUST be able to [[show]] the text of every Text act as plain text, whatever text format the act names and whether … |
| 741.2 | show | c ("so" points at "as plain text") | … whatever text format the act names and whether or not the client implements it, and MUST [[show]] it so when asked. Showing a text accepts nothing: no act is signed, relied on or counted … |
| 741.3 | Showing | c | …he act names and whether or not the client implements it, and MUST show it so when asked. [[Showing]] a text accepts nothing: no act is signed, relied on or counted by its text having been sh… |
| 741.4 | shown | c | …ng a text accepts nothing: no act is signed, relied on or counted by its text having been [[shown]]. No verifier can check it.… |
| 743.1 | shows | c (a rule's title) | …Rule 4. A text format the client lacks still [[shows]] its text. A text format a verifier does not hold is lacking for no rule of this part, and… |
| 743.2 | show | c | …ient conformance:* a client that does not implement the text format a Text act names MUST [[show]] the text as plain text, and MUST NOT show the Text act as not valid, or as unchecked, for… |
| 743.3 | show | c (reread: the client's verb beside the answers "not valid" and "unchecked") | …implement the text format a Text act names MUST show the text as plain text, and MUST NOT [[show]] the Text act as not valid, or as unchecked, for want of the format. No verifier can check… |
| 745.1 | show | c | …s 7 to 12 and under no other rule about characters. *Client conformance:* a client SHOULD [[show]] a warning where a text carries the zero-width space, U+200B; one of the bidirectional mar… |
| 745.2 | show | c | …lt_Ignorable_Code_Point; and where letters from different scripts look alike. It MUST NOT [[show]] one for the zero-width joiner, U+200D, or the zero-width non-joiner, U+200C, for their pr… |
| 747.1 | show | c | …u saw. *Client conformance:* before a person signs a Text act, the client MUST be able to [[show]] them its whole text as plain text; before a person signs any other act, the client MUST b… |
| 747.2 | show | c | …whole text as plain text; before a person signs any other act, the client MUST be able to [[show]] them, as plain text, the whole text of the Text act that act reaches (the frame, §4, `tex… |
| 747.3 | show | c ("so" points at "as plain text") | …text, the whole text of the Text act that act reaches (the frame, §4, `text`), and SHOULD [[show]] it so by default where the act is of Agreements. Before a person signs or assents to Term… |
| 747.4 | show | c | …here the act is of Agreements. Before a person signs or assents to Terms, the client MUST [[show]] every bidirectional control (§2) in the words the Terms reach, as a visible mark standing… |
| 747.5 | shown | c | … the words the Terms reach, as a visible mark standing for it in the plain view. The text [[shown]] under this rule is the text string the Text act carries, as its bytes stand, and no other… |
| 747.6 | showing | c | …carries, as its bytes stand, and no other: a client MUST NOT change a text string between [[showing]] it and signing it, or signing what points to it. What a text format may hide of it, and w… |
| 771.1 | shown | c | …ext format.** Asked through key 1 of a Text act's payload. The question: how is this text [[shown]] to a person? It accepts the text at key 0, canonical text as its bytes stand, and nothing… |
| 771.2 | shows | c | …lse of the act; a text format MUST accept every canonical text. It produces what a client [[shows]] for the text under the format, within the bound below. The format's own reading of the te… |
| 771.3 | shown | c | …checked (rule 4). Where key 1 is absent the socket is empty and asks nothing: the text is [[shown]] as plain text.… |
| 772.1 | shown | c | …- **What a format may hide.** A text format MAY hide, when the text is [[shown]] under it, only characters that are its own markup, and only those its specification decla… |
| 772.2 | shown | c | …, a word or a line that the text's bytes do not hold. The characters it does not hide are [[shown]] in the order of the bytes. No styling a format applies, a colour, a size or a position am… |
| 772.3 | shown | c | …bytes. No styling a format applies, a colour, a size or a position among them, may make a [[shown]] character invisible or unreadable. Plain text stays available under every format (rule 3)… |
| 773.1 | shows | c (the text format, as the client's means of display) | …ark. Where the floor forbids hiding a character the format declared as markup, the format [[shows]] it as text; it does not refuse the text.… |
| 774.1 | shows | c | …- *Client conformance:* a client that implements a text format MUST check what the format [[shows]] against this bound. No verifier can check it.… |
| 797.1 | shown | c | …r a bake's media, named at key 0 of the bake's payload; it says how the media is read and [[shown]].… |
| 803.1 | shows | d (a container makes its recipients visible to a relay) | …t an act: it has no act id, no signer and no signature, and the core gives it no name; it [[shows]] a relay its recipients and its size, and never its sender. Its **address** is its list of… |
| 893.1 | shown | a ("shown so by the client": the brief names it the answer's; unchanged) | …used only where it opens what the delivery names, and a key that does not is ignored, and [[shown]] so by the client: no answer on the key delivery rests on it. Where the act or the media n… |
| 894.1 | shows | d | …ontainer: who is addressed is not hidden, only what, and a container sealed to a bare key [[shows]] no recipient at all. A recipient may show what it got to anyone: a private inner act stay… |
| 894.2 | show | e (reveal) | …nly what, and a container sealed to a bare key shows no recipient at all. A recipient may [[show]] what it got to anyone: a private inner act stays locked unless its key is shown, and a de… |
| 894.3 | shown | e (reveal) | …ipient may show what it got to anyone: a private inner act stays locked unless its key is [[shown]], and a delivered key can be delivered on, or made public, by whoever holds it; nothing in… |
| 903.1 | show | a (the verifier establishes (answers shown) that two bakes carry one work) | …counts. Bakes: two bakes carrying one work hash are two acts and no fork; a verifier MUST [[show]] that they carry one work, and MUST NOT pick between them; what a client makes of their or… |
| 916.1 | shown | c (a rule's title) | …Rule 22. A size that does not match is [[shown]]. *Client conformance:* a client that unlocks media whose size is not key 3 bytes shows so… |
| 916.2 | shows | c ("so" points at the mismatch of sizes) | …is shown. *Client conformance:* a client that unlocks media whose size is not key 3 bytes [[shows]] so, the size stated and the size found. It cannot be checked without the media's key, so … |
| 916.3 | shows | c (reread beside 893.1, which stays "shown so by the client") | …is no validity rule, and changes no verifier's answer on the bake; nor does what a client [[shows]] under rule 11 of a key that does not open. No verifier can check it.… |
| 920.1 | shows | c | … its act lives (the frame, §2). What a relay no longer holds, and what a client no longer [[shows]], is theirs (rule 29).… |
| 932.1 | shows | d | … act, to deliver any act, or to hold media. Spam control, the privacy of what a container [[shows]], and gossip between relays are cMIPs'; how a client finds what is addressed to it is tran… |
| 947.1 | shown | c | …interpretation.** Asked through key 0 of a bake. The question: how is this media read and [[shown]] to a person? It accepts the work, the bytes the locked media opens to once they pass rule… |
| 947.2 | shows | c | …e reads another bake, another act or anything outside the work. It produces what a client [[shows]] for the media under the media type, in that cMIP's own words, kept apart from the core's … |
| 963.1 | shows | d | …type 4); an X-Wing key of a length other than 1216 bytes (§3). Where a check of this part [[shows]] invalid, that is the answer whatever else the verifier cannot read (rule 30). Not valid: … |
| 963.2 | Shown | a | …or two of version 1; two acts naming one predecessor of one chain in `objects` (rule 15). [[Shown]]: an act carrying `for`, naming the agreement (the frame, §4). As shown: every answer of w… |
| 963.3 | shown | a | …bjects` (rule 15). Shown: an act carrying `for`, naming the agreement (the frame, §4). As [[shown]]: every answer of which encryption key counts, and every answer of whether anything came a… |
| 987.1 | shown | a | … specification, its fields 5, 11 and 13. Of what rests on an agreement, this part answers [[shown]]. Every act of this part reaches a Text act (the frame, §4).… |
| 1083.1 | shows | c | …revious`, or two of version 1, are a fork: a client uses the last act before the fork and [[shows]] the fork to the payee, who resolves it by rotating; a fork behind an act the payee's late… |
| 1083.2 | shown | a | …dentity, rule 34); a receipt to it is read by rule 5. Which pointer counts is answered as [[shown]].… |
| 1087.1 | shows | d | …se's work included, receives what is sent for its bake; a claim of another's on that work [[shows]] only through Agreements.*… |
| 1091.1 | shown | a | …who signed, the amount, the entry paid and whether a receipt meets an amount, and answers [[shown]] for the rest, naming the agreement: settled, closed or invalid in an agreement's name is … |
| 1091.2 | shows | a (this part shows (answers shown of) such pointers) | …hat resolves a fork of its pointers where no rotation applies, are Agreements'; this part [[shows]] such pointers and decides nothing.… |
| 1093.1 | shown | a | …ent, this part reads that the pointer names the agreement and is made for it, and answers [[shown]] on whether it is the agreement's own (rule 4); (c) the entry is the one rule 3 gives for … |
| 1093.2 | shown | a | …r payee pointer, or a rotation that changed the vault or left the pointer out, (b) is not [[shown]], the order named as the reason; the rail's proof is what would show it: the rail Module's… |
| 1093.3 | show | d | …nter out, (b) is not shown, the order named as the reason; the rail's proof is what would [[show]] it: the rail Module's answer under task 6 (rule 9), and no anchoring (the frame, §3, Orde… |
| 1093.4 | shows | a | …whether what the invoice serves is met, not met or disputed is Agreements', and this part [[shows]] it.… |
| 1099.1 | showing | a | …ice whose `for` names the root its `payee` names is not invalid for its signer, this part [[showing]] it and Agreements deciding whether it counts (rule 4); an invoice whose signer is neither… |
| 1101.1 | shown | a | …Agreements' answer (task 18), or sits in a person's mind and in no act; this part answers [[shown]] of `serves`, naming the act, and unchecked where that act is not held. An invoice without… |
| 1101.2 | show | c | …rests on it. *Client conformance:* beside an invoice addressed to its user, a client MUST [[show]] whether it serves an act the user signed, and which (M3); an invoice serving nothing the … |
| 1101.3 | shown | c (reread: "shown so", where "so" points at the M3 line, not at an answer) | …ves an act the user signed, and which (M3); an invoice serving nothing the user signed is [[shown]] so.… |
| 1103.1 | shown | a | …t answers invalid, the proof does not hold and the receipt counts for nothing, not valid, [[shown]] with the Module's word; where it answers pending or unknown, the receipt is unchecked, th… |
| 1103.2 | shows | d | …at amount, the Module's answer deciding where they differ (rule 11); a Module whose proof [[shows]] no amount or no entry is no rail Module. A receipt whose `rail` names no rail Module is n… |
| 1107.1 | shown | a | …ind it, the payer's receipt decides, and the payee's contrary receipt is not valid and is [[shown]] beside it; where no receipt is the payer's, the invoice naming no `to`, the purpose is no… |
| 1107.2 | shown | a | …eside it; where no receipt is the payer's, the invoice naming no `to`, the purpose is not [[shown]], and no refund route counts (rule 16); where two receipts of the payer's name different p… |
| 1107.3 | shows | d | … payer holds a valid proof and the payee brought in no receipt, the payer's receipt alone [[shows]] that the money arrived.… |
| 1108.1 | shows | d | …payment on a rail whose proof binds no purpose, answering an invoice addressed to no one, [[shows]] that money arrived and not what it was for: the core decides nothing of it.… |
| 1113.1 | shown | a | …s on the invoice. A receipt without `answers` states a payment and answers nothing; it is [[shown]] so. The tie between this part and Agreements is two knots and no cMIP's answer: the recei… |
| 1117.1 | shown | a | …gner is that signer; an invoice end made for the invoice's agreement by another signer is [[shown]], Agreements deciding whether it counts (rule 4); an invoice end by anyone else closes not… |
| 1117.2 | shown | a | …, the invoice is closed and not settled. Two invoice ends closing one invoice are a fork, [[shown]]. No receipt closes an invoice, and no act of another layer does.… |
| 1119.1 | shown | a | …Rule 15. Settled or not settled. A verifier MUST answer settled of an invoice, as [[shown]], where it holds an invoice end that closes it (rule 14) and names in `settled by` a recei… |
| 1119.2 | shown | a | …e invoice's unit, at least the invoice's amount. Otherwise it MUST answer not settled, as [[shown]], naming what is lacking: no invoice end held, an invoice end that names no receipt, or a … |
| 1119.3 | shown | a | …tled is computed from this part's facts, and whether it counts in the agreement's name is [[shown]], naming the agreement (rule 4). No act carries settled or not settled: every verifier com… |
| 1121.1 | shown | a | …rifier MUST count a refund route only in the payer's receipt: one in any other receipt is [[shown]] and counts for nothing, and where the payment has no payer in MOR (rule 12) none counts. … |
| 1131.1 | show | d | …t? It accepts the declaration's parameters; a receipt; the payee's chain as the acts held [[show]] it, before the change and after; and the rail's proof, where it orders the payment agains… |
| 1146.1 | shown | a | … 8); a route through an act held and not opened (§3); whatever rests on any of these. Not [[shown]]: the order of a payment against a later pointer or a rotation, where the acts held do not… |
| 1146.2 | Shown | a | …nt's purpose where no receipt is the payer's, or the payer's receipts disagree (rule 11). [[Shown]]: `for` and `serves`, naming the agreement or the act (the frame, §4; rules 4 and 8); an i… |
| 1146.3 | shown | a | …losing one invoice (rule 14). Settled and not settled: of an invoice, as rule 15 says. As [[shown]]: every answer of which payee pointer counts, and every answer of settled and not settled.… |
| 1152.1 | shows | e (a header line shows a value) | …n is compared with the nearest block on its route, its M1 by the identity or agreement it [[shows]], the part after `, through` shown and not compared; the comparison M1 adds, M3, and M4 on… |
| 1152.2 | shown | e (echo of Appendix B's marking "shown, not compared" (305), a literal string a client writes; left with the marking) | …ck on its route, its M1 by the identity or agreement it shows, the part after `, through` [[shown]] and not compared; the comparison M1 adds, M3, and M4 on a receipt are shown and not compa… |
| 1152.3 | shown | e (echo of Appendix B's marking "shown, not compared" (305), a literal string a client writes; left with the marking) | …r `, through` shown and not compared; the comparison M1 adds, M3, and M4 on a receipt are [[shown]] and not compared, and are never written in a text's header.… |
| 1162.1 | shows | c | …ssents and their `terms` among them (Agreements, §3) \| statement \| on an invoice a client [[shows]] to its reader; never written in a text's header, which is written before any reader is kn… |
| 1162.2 | shown | e (echo of Appendix B's marking "shown, not compared" (305), a literal string a client writes; left with the marking) | …ts reader; never written in a text's header, which is written before any reader is known; [[shown]], not compared \| one of: `serves an act you signed`, where the act `serves` names is signe… |
| 1162.3 | showing | d | …rves` names carries `for`, whoever signed it, such an act being made in no one's name and [[showing]] a claim; `serves nothing you signed`, where none of these holds, or the invoice carries n… |
| 1163.1 | shown | e (echo of Appendix B's marking "shown, not compared" (305), a literal string a client writes; left with the marking) | … unit's smallest parts, a space, then the unit's `mact`, its specification; on a receipt, [[shown]], not compared \|… |
| 1165.1 | shows | c | …hin Terms, read through to those Terms as the `text` line's route reads it, a client that [[shows]] the invoice writes after M1's value, from the bytes, `; ` and one of: `a signer the Terms… |
| 1165.2 | shown | e (echo of Appendix B's marking "shown, not compared" (305), a literal string a client writes; left with the marking) | …`payee` names those Terms' own act id, the agreement's root (rule 4); or `neither`. It is [[shown]], not compared, and is never written in a text's header. No verifier reads it.… |
| 1167.1 | shows | c | …the invoice: `serves` is the invoice's signer's to write. Beside M3's third form a client [[shows]] the served act's two answers, this part's and Agreements' (the frame, §5). Whether a refu… |
| 1167.2 | show | c | …ether a receipt settles its invoice (rule 15) are this part's answers, which a client MAY [[show]] beside M2 and M4 and never writes in a header. Beyond the frame's list, the payer, or a g… |
| 1175.1 | shows | c | …5), and the sequence every act lies in; of Text, the act the words are, and what a client [[shows]] before a signature (rule 6); of Envelopes, the bake Terms may name (§2), the identity of … |
| 1193.1 | shown | b | …red act**; of a dissolution, each act that would dissolve the agreement where no order is [[shown]] between them, or each is shown after the other (rule 5.12.2). **Branch**: a tip and what … |
| 1193.2 | shown | b | …ch act that would dissolve the agreement where no order is shown between them, or each is [[shown]] after the other (rule 5.12.2). **Branch**: a tip and what is **built on** it: of a line, … |
| 1195.1 | shown | a | … of a kind whose cMIP declares it a contest: a party's signed word against the agreement, [[shown]] and changing no answer of this part (rule 5.14.1).… |
| 1357.1 | shows | c | …(rule 5.13.2); a Statement of any kind does likewise. *Client conformance:* what a client [[shows]] before an assent is signed is Text's (Text, rule 6).… |
| 1359.1 | show | c | …record, an ending condition or a price from the words where the field is absent, and MUST [[show]] the field absent; whether the words and the fields say the same thing is for tools built … |
| 1369.1 | shown | a | …y `for` are not reached by it (rule 5.1.1). Where an assent is lacking, the Terms are not [[shown]] complete, naming the assents lacking, and never not valid. Until Terms are complete, a ve… |
| 1369.2 | shown | a | …ssents lacking, and never not valid. Until Terms are complete, a verifier MUST answer not [[shown]], with the same reason, for every question under them but the completion itself and a coun… |
| 1369.3 | shown | a | …led, no act counts in the agreement's name, and whether the agreement is dissolved is not [[shown]].… |
| 1377.1 | shown | b | …t assent made in that same agreement's name (rule 5.6.1). It cancels only where it is not [[shown]] after the assents that complete the Terms (rule 5.13.3); where no order is shown between … |
| 1377.2 | shown | b | …t is not shown after the assents that complete the Terms (rule 5.13.3); where no order is [[shown]] between it and them, it cancels, and the Terms are not shown as complete. A counter signa… |
| 1377.3 | shown | a | …e 5.13.3); where no order is shown between it and them, it cancels, and the Terms are not [[shown]] as complete. A counter signature shown after the completion cancels nothing and is shown … |
| 1377.4 | shown | b | …een it and them, it cancels, and the Terms are not shown as complete. A counter signature [[shown]] after the completion cancels nothing and is shown so: once Terms are complete, a party le… |
| 1377.5 | shown | a | … shown as complete. A counter signature shown after the completion cancels nothing and is [[shown]] so: once Terms are complete, a party leaves them only as their ending condition, or a spo… |
| 1383.1 | shown | a | …the cMIP's ground, and MUST name the condition's cMIP; the agreement is not dissolved, as [[shown]]. (d) Valid: the condition is met, and nothing more is asked of the ending's signatures; w… |
| 1383.2 | shown | a | …swers valid, naming the default, "by default"; where one is lacking, the condition is not [[shown]] met, never not valid. (f) Not written, and never reused. (g) Where the cMIP is not implem… |
| 1386.1 | shown | a | …obligation is disputed (rule 5.12.10), whether the agreement is dissolved is disputed, as [[shown]]: the verifier states the ending condition met, with its signatures, and the obligation di… |
| 1386.2 | shown | a | …nd no more. Where the body's cMIP gives no part about obligations, the dissolution is not [[shown]], naming the cMIP; where an obligation's answer is unchecked, the dissolution is unchecked… |
| 1386.3 | shown | a | … where an obligation's answer is unchecked, the dissolution is unchecked; where it is not [[shown]], the dissolution is not shown, with the same reason. **Where a dissolution stands**: at t… |
| 1386.4 | shown | a | …is unchecked, the dissolution is unchecked; where it is not shown, the dissolution is not [[shown]], with the same reason. **Where a dissolution stands**: at the later of the acts that meet… |
| 1386.5 | shown | b | …f rule 5.5.5, and the ground the body's cMIP gives for the last obligation met; every act [[shown]] after it is after the dissolution (rule 5.6.4), and an act with no order shown against it… |
| 1386.6 | shown | b | … every act shown after it is after the dissolution (rule 5.6.4), and an act with no order [[shown]] against it is read as rule 5.6.4 says. Every answer of absence under this rule, not disso… |
| 1386.7 | shown | a | ….6.4 says. Every answer of absence under this rule, not dissolved among them, is given as [[shown]], naming the acts it rests on and, where the Terms name keepers, how many and which (rule … |
| 1388.1 | shown | a | …ule 5.8.2), and a keeper that no longer relays does not stop it. Otherwise the pointer is [[shown]], and the named agreement stays not dissolved as shown. Once an agreement is dissolved, no… |
| 1388.2 | shown | a | …t stop it. Otherwise the pointer is shown, and the named agreement stays not dissolved as [[shown]]. Once an agreement is dissolved, no act within it counts for anything new, a contest exce… |
| 1390.1 | shown | a | …two such acts are ordered by the record: the one anchored first dissolves, and the other, [[shown]], counts for nothing; they are no fork. Two anchored at the same point of the record are t… |
| 1390.2 | shown | b | …ms name no record, two such attempts are ordered by knots alone (rule 5.13.3): one, B, is [[shown]] after the other, A, where B meets the ending condition only when signatures shown after A… |
| 1390.3 | shown | b | …, B, is shown after the other, A, where B meets the ending condition only when signatures [[shown]] after A's acts are counted, and does not meet it without them; then A dissolves, and B co… |
| 1390.4 | shown | b | …es not meet it without them; then A dissolves, and B counts for nothing. Where each is so [[shown]] after the other, or neither is, they are a fork (rule 5.12.2), and the agreement is not d… |
| 1395.1 | shown | a | … by which the agreement signs by every one of its signers (rule 5.1.2), the agreement not [[shown]] to have signed until every one is held, and an act of another layer is not valid, as rule… |
| 1395.2 | shown | a | …eement, which counts in its name is the power's cMIP's answer; where both count, both are [[shown]], and no rule of this part chooses.… |
| 1401.1 | shown | b (shown before: the relation read the other way) | …re the dissolution; a verifier MUST answer from the order (rule 5.13.3): where the act is [[shown]] before the act at which the dissolution stands (rule 5.5.3), it counts, as shown; where i… |
| 1401.2 | shown | a | …e act is shown before the act at which the dissolution stands (rule 5.5.3), it counts, as [[shown]]; where it is shown after, it is not valid, with that reason; where nothing shows their or… |
| 1401.3 | shown | b | …re the act at which the dissolution stands (rule 5.5.3), it counts, as shown; where it is [[shown]] after, it is not valid, with that reason; where nothing shows their order, it is not show… |
| 1401.4 | shows | b (the negation: nothing shows their order) | …unts, as shown; where it is shown after, it is not valid, with that reason; where nothing [[shows]] their order, it is not shown. Where the Terms name a record, the act counts only once anc… |
| 1401.5 | shown | a | …hown after, it is not valid, with that reason; where nothing shows their order, it is not [[shown]]. Where the Terms name a record, the act counts only once anchored to it, and is ordered a… |
| 1401.6 | shown | a | …ered against the dissolution by the record, as anchored; an act not anchored to it is not [[shown]], as anchored (rule 5.8.5). A power ends as its own cMIP answers, from what the power's pa… |
| 1405.1 | shows | e (the verifier presents, beside its answer) | …here `previous` names an act the verifier does not hold, the act counts, and the verifier [[shows]] that signer's line as unchecked before it; every answer that rests on the order of that s… |
| 1411.1 | shown | a | … each of them and for every act that rests on either, and the state before them stays, as [[shown]]: the Terms not complete, the agreement not dissolved, the line at its last shared act. A … |
| 1413.1 | shown | b | …e dissolution: two acts that would each dissolve the agreement, between which no order is [[shown]], or each of which is shown after the other (rule 5.5.5). Three or more such acts are one … |
| 1413.2 | shown | b | …t would each dissolve the agreement, between which no order is shown, or each of which is [[shown]] after the other (rule 5.5.5). Three or more such acts are one fork. An act not at the kee… |
| 1413.3 | shown | b | …ot's cMIP's to admit or refuse (rule 5.10.2); an act made for the agreement with no order [[shown]] against the dissolution is not shown (rule 5.6.4).… |
| 1413.4 | shown | a | …5.10.2); an act made for the agreement with no order shown against the dissolution is not [[shown]] (rule 5.6.4).… |
| 1415.1 | show | e (the verifier presents, beside its answer) | …5.12.3. Both tips stop. A verifier MUST [[show]] both tips of a fork, and what is built on each, as the fork's. A fork of a signer's line … |
| 1415.2 | shown | b | …each back: it is made after where the tip that competes with that signer's counted act is [[shown]] after acts enough for the ending condition; then what those acts decided stands, and the … |
| 1415.3 | shown | b | …t those acts decided stands, and the fork is of what came after. Where the fork is not so [[shown]] after them, the agreement is not shown as dissolved (rule 5.5.2(a)). A fork of the dissol… |
| 1415.4 | shown | a | …rk is of what came after. Where the fork is not so shown after them, the agreement is not [[shown]] as dissolved (rule 5.5.2(a)). A fork of the dissolution leaves the agreement not dissolve… |
| 1417.1 | shown | a | …s such an act of the signer's, or where the power's cMIP answers valid of it, and answers [[shown]] for it, naming this rule; a resolve that is neither is not shown as a resolve, with the r… |
| 1417.2 | shown | a | …valid of it, and answers shown for it, naming this rule; a resolve that is neither is not [[shown]] as a resolve, with the reason it fails. Once a fork is resolved, the act `continues` name… |
| 1417.3 | shown | a | …ffect from the resolve on, and the other tips are set aside: each changes nothing, and is [[shown]] so. After a line's fork is resolved, the signer's next act MAY name as `previous` the res… |
| 1417.4 | shown | b | …e a fork. Two resolves of one fork that name different acts in `continues`, with no order [[shown]] between them, are themselves a fork of the line they stand in, resolved the same way.… |
| 1421.1 | shown | a | …have given it had that tip stood alone, that is, as if no rival tip had been held, and is [[shown]] with the qualifier relied on, set aside (the frame, §5), naming the party and its act; it… |
| 1423.1 | shown | a | …Identity, rule 34), and on which another party's act rests (rule 5.12.6), is disputed, as [[shown]]: a verifier MUST answer disputed for it and for everything that rests on it, naming both,… |
| 1425.1 | shown | a | …` names acts that are no fork is an act like any other in its signer's line, answered not [[shown]] as a resolve, with the reason "nothing to resolve"; one that fails otherwise is not shown… |
| 1425.2 | shown | a | …shown as a resolve, with the reason "nothing to resolve"; one that fails otherwise is not [[shown]], with the reason it fails (rule 5.12.4); either may itself be a tip. A third act after th… |
| 1429.1 | show | c (reread: the client's verb beside "resolved" and the answer "fork") | …5.12.9. A client's duty. *Client conformance:* a client MUST NOT [[show]] a tip as resolved, nor an act of a fork as taking effect, where the verifier answers fork… |
| 1429.2 | show | c | …resolved, nor an act of a fork as taking effect, where the verifier answers fork; it MUST [[show]] the fork, with both tips, and a resolve only where the verifier counts it (rule 5.12.4).… |
| 1431.1 | shown | b (a heading) | …### 5.13 Knots: what an act names, and "[[shown]] after"… |
| 1437.1 | shown | b | …5.13.3. Act B after act A. This part has one reading of "[[shown]] after", the frame's (§3, Order): B is shown after A where the verifier holds a path of kn… |
| 1437.2 | shown | b | … B after act A. This part has one reading of "shown after", the frame's (§3, Order): B is [[shown]] after A where the verifier holds a path of knots from B back to A. A verifier answers fro… |
| 1437.3 | shown | b | …rd where the Terms name one, these questions and no other: whether a counter signature is [[shown]] after the assents that complete the Terms (rule 5.4.5); whether an act made for the agree… |
| 1437.4 | shown | b | …he assents that complete the Terms (rule 5.4.5); whether an act made for the agreement is [[shown]] after the act at which the dissolution stands (rule 5.6.4); which of two acts that would … |
| 1437.5 | show | b (the negation: knots and the record show no order) | …ts anchored to it (rule 5.5.5), and knots do the rest. Where neither knots nor the record [[show]] an order, the answer is not shown, or fork where rule 5.12.2 says so; a verifier MUST NOT… |
| 1437.6 | shown | a | …nd knots do the rest. Where neither knots nor the record show an order, the answer is not [[shown]], or fork where rule 5.12.2 says so; a verifier MUST NOT order two acts by a keeper's word… |
| 1439.1 | shown | a | …t names another, by any field that knots (rule 5.13.1), a verifier MAY give that order as [[shown]], with no keeper and no qualifier: it is what the bytes show. After the ending: an act wit… |
| 1439.2 | show | d | …ifier MAY give that order as shown, with no keeper and no qualifier: it is what the bytes [[show]]. After the ending: an act within the agreement is after the ending where the acts it is s… |
| 1439.3 | shown | b | …w. After the ending: an act within the agreement is after the ending where the acts it is [[shown]] after are, by themselves, enough for the ending condition to answer valid; it is not show… |
| 1439.4 | shown | b | …hown after are, by themselves, enough for the ending condition to answer valid; it is not [[shown]] as after where the acts held, less those shown after it, are not enough; otherwise no ord… |
| 1439.5 | shown | b | …nding condition to answer valid; it is not shown as after where the acts held, less those [[shown]] after it, are not enough; otherwise no order is shown between it and the ending (rule 5.1… |
| 1439.6 | shown | b | …ter where the acts held, less those shown after it, are not enough; otherwise no order is [[shown]] between it and the ending (rule 5.13.3). Terms that name a bake name in `bake_at` the act… |
| 1439.7 | shown | a | …not to the bake's chain. A verifier MUST answer whether the Terms hold from the baker, as [[shown]]: shown where the bake's signer is a known party of the Terms, or where `bake_at` names an… |
| 1439.8 | shown | a | …the bake's chain. A verifier MUST answer whether the Terms hold from the baker, as shown: [[shown]] where the bake's signer is a known party of the Terms, or where `bake_at` names an act of… |
| 1439.9 | shown | a | …holding from the baker, name in turn, followed back act by act to the bake; otherwise not [[shown]], naming where the trace stops. It is a trace and no right: Terms that do not hold from th… |
| 1446.1 | show | e (a reader may show a copy as evidence) | …er fetched it: a copy the verifier holds from anywhere else only is evidence a reader may [[show]]; it counts for nothing under the Terms, makes no fork, and stops nothing. A verifier that… |
| 1446.2 | shows | e (the verifier presents, beside its answer) | …res answers unchecked for every act it would have fetched from it, naming the keeper, and [[shows]] beside that answer the copies it holds, as evidence. The Terms of another agreement that … |
| 1448.1 | shown | a | …ty, the default is every keeper named. An act that is at none of the keepers named is not [[shown]] at the keepers; an act that is at some of several but not at enough is not valid at the k… |
| 1448.2 | show | d | …Terms that name keepers names how many keepers it rests on, and which: three keepers that [[show]] no act that would dissolve the agreement give an answer of not dissolved as shown that re… |
| 1448.3 | shown | a | …ers that show no act that would dissolve the agreement give an answer of not dissolved as [[shown]] that rests on three, and one keeper an answer that rests on one; neither proves that noth… |
| 1449.1 | shown | a | …eeper stops relaying; where fillings stand under them, their obligations can no longer be [[shown]] met, and they can never be dissolved.… |
| 1451.1 | shown | a | …P a Statement's `kind` names needs what the Terms do not supply, the kind's answer is not [[shown]], naming the need (task 23). Where the verifier does not hold the cMIP's declaration, the … |
| 1453.1 | shown | a | …re anchored, they are unanchored: a verifier MUST count nothing under them and answer not [[shown]], as anchored, with the reason "not yet anchored", an obligation under them among it. An a… |
| 1453.2 | shown | a | …me, and no other: an answer that rests on the record is given as anchored, in place of as [[shown]] (the frame, §5). Where an answer rests on acts under two agreements whose Terms name diff… |
| 1456.1 | show | d | …e, or on another record than the one they name, is refused, not answered: where the bytes [[show]] it, in the cMIP's declaration or the socket's parameters, the Terms are invalid (rule 5.8… |
| 1456.2 | shows | d | …ion or the socket's parameters, the Terms are invalid (rule 5.8.4); where only the answer [[shows]] it, the answer is set aside and the question unchecked (rule 5.8.4). Terms anchored late … |
| 1456.3 | shown | a | …e are unanchored, not refused: a record named and not yet reached leaves every answer not [[shown]], never not valid (rule 5.8.5).… |
| 1468.1 | shown | b | …its ground; a dissolved agreement's spots take none (rule 5.5.4). A filling with no order [[shown]] against the acts that would dissolve the agreement is read as a filling, as shown.… |
| 1468.2 | shown | a | …o order shown against the acts that would dissolve the agreement is read as a filling, as [[shown]].… |
| 1474.1 | shown | a | … standing, its spot or what it earned: such an act changes nothing of the filling, and is [[shown]] so beside it; a filling gives no power (rule 5.6.3); and what a filling earned changes on… |
| 1474.2 | shown | e (the verifier presents copies, beside its answer) | …per the filling's Terms name cannot be reached, the filling is unchecked, the copies held [[shown]] as evidence (rule 5.8.2).… |
| 1476.1 | shown | a | …t or not met as the body's cMIP answers, as anchored to the record its Terms name, or not [[shown]] where those Terms are unanchored (rule 5.8.5). A filling whose proof names Terms other th… |
| 1484.1 | shown | a | …greement's Terms give; where that socket is empty, nothing answers, and the Terms are not [[shown]] as that agreement's. A verifier reads an act made for an agreement one level: it answers … |
| 1486.1 | shown | a | … and 12 and their `for` is the same, and not otherwise. Until every one is held, x is not [[shown]] as having signed, and an act of another layer made for x, with no power for its type, is … |
| 1494.1 | shown | a | …task 23), is made within any agreement, whether the agreement is dissolved or not, and is [[shown]]. It counts as an act of the agreement only from one with standing in it: a known party, b… |
| 1494.2 | shown | a | …s cMIP, the standing is unchecked. For a contest from anyone else, a verifier answers not [[shown]] for it as an act of the agreement, naming this rule; the contest is shown. A contest that… |
| 1494.3 | shown | a | …ier answers not shown for it as an act of the agreement, naming this rule; the contest is [[shown]]. A contest that counts is shown, with its signer; it changes no answer of this part, lock… |
| 1494.4 | shown | a | …an act of the agreement, naming this rule; the contest is shown. A contest that counts is [[shown]], with its signer; it changes no answer of this part, locks nothing, and dissolves nothing… |
| 1503.1 | shown | a | …ation, met or not met, with its ground, as anchored where the Terms name a record, or not [[shown]] where the Terms are unanchored (rule 5.8.5); where Money settles an obligation by an invo… |
| 1503.2 | shown | a | …he invoice names in `to` (Money, §2 and rule 12), and where Money answers the purpose not [[shown]], met is not shown from that receipt; one payment answering several invoices is this task'… |
| 1503.3 | shown | a | …n `to` (Money, §2 and rule 12), and where Money answers the purpose not shown, met is not [[shown]] from that receipt; one payment answering several invoices is this task's (Money, rule 13)… |
| 1504.1 | shown | a | …for`, the default of rule 5.4.1; for Terms carrying `for`, nothing, and the Terms are not [[shown]] as that agreement's \|… |
| 1508.1 | shown | a | …e Terms the Statement is made within do not supply what the cMIP needs, the answer is not [[shown]], naming the need (rule 5.8.4) \|… |
| 1523.1 | shown | b | …hose power's cMIP answers not valid (rules 5.1.2 and 5.6.1); an act made for an agreement [[shown]] after its dissolution, or under a power its cMIP answers ended (rule 5.6.4); an act at so… |
| 1523.2 | shown | a | …le 5.8.5); a cMIP's answer given against a record the Terms do not name (rule 5.8.4). Not [[shown]]: an agreement not yet shown to have signed (rule 5.1.2); Terms carrying `for` whose compl… |
| 1523.3 | shown | a | …iven against a record the Terms do not name (rule 5.8.4). Not shown: an agreement not yet [[shown]] to have signed (rule 5.1.2); Terms carrying `for` whose completion socket is empty (rule … |
| 1523.4 | shown | b | …1); Terms not complete, naming the assents lacking, and a counter signature with no order [[shown]] against the completing assents (rules 5.4.1 and 5.4.5); the ending condition where a sign… |
| 1523.5 | shown | b | …gives no part about obligations (rule 5.5.3); an act made for the agreement with no order [[shown]] against the dissolution (rule 5.6.4); unanchored Terms, and everything under them (rule 5… |
| 1523.6 | shown | b | … fails otherwise, and one that no one may make (rules 5.12.4 and 5.12.7); a line fork not [[shown]] after the ending, as to the dissolution (rule 5.12.3); a contest without standing, as an … |
| 1523.7 | Shown | a | …13.3); Terms that do not hold from the baker, naming where the trace stops (rule 5.13.4). [[Shown]]: `for`, naming the agreement (the frame, §4); an act of another layer made for the agreem… |
| 1523.8 | shown | a | …4.5); a copy held from elsewhere than the keepers, as evidence (rule 5.8.2); a filling as [[shown]] (rule 5.10.2); an act that would reach a filling and does not (rule 5.10.6); the tips of … |
| 1523.9 | shown | a | …5.5 says; met and not met: as the body's cMIP answers, read by rules 5.5.3 and 5.10.7. As [[shown]]: every answer of absence, naming the keepers it rests on (rules 5.5.3 and 5.8.3); as anch… |
| 1529.1 | shows | c | … it names, and matches only where that entry is a `spot`. The verifier's answers a client [[shows]] beside the lines (A2, A3, A4) are never written in a header.… |
| 1537.1 | shown | c (displayed through header lines) | …spec` of the cMIP of its spot, what the spot asks being that cMIP's parameters (task 22), [[shown]] through the cMIP's own lines (Development); or `agreement` and its root, `mact` \|… |
| 1538.1 | shows | c (reread: the client's verb beside the answers) | …own Terms, which the root names (rule 5.1.2): no second fingerprint. Beside it the client [[shows]] the verifier's answer, never written in a header: of an act of this part, valid, naming t… |
| 1538.2 | shown | a | …et (task 20), or not valid (rule 5.6.1); of an act of another layer, that layer's answer, [[shown]], naming the agreement, and this part's answer, valid naming the cMIP, or not valid, and, … |
| 1539.1 | show | c | …t of each obligation (task 18), are the verifier's answers (rule 5.5), which a client MAY [[show]] beside the line in those words and never writes in a header \|… |
| 1542.1 | shown | e (echo of Appendix B's marking "shown, not compared" (305), a literal string a client writes; left with the marking) | …ue in the unit's smallest part, a space, then the unit's `mact`. On a receipt the line is [[shown]], not compared (Money, M4) \|… |
| 1543.1 | shown | c (displayed through header lines) | …bsent, the keepers' socket being then absent too. The number is in the cMIP's parameters, [[shown]] through the cMIP's own lines (Development) \|… |
| 1552.1 | shown | a | …ification act MAY carry `for` (the frame, §4): this part reads nothing in it, and answers [[shown]], naming the agreement.… |
| 1576.1 | shows | c | …on defines (§5), its number within the specification and its name, which is what a client [[shows]] for a declaration of that kind. Read for discovery only.… |
| 1646.1 | shows | c (reread: "a client displays, for display only") | …how many smallest parts make the unit as people write it, and the symbol or code a client [[shows]], for display only; and what makes it distinct from every other unit. A verifier reads not… |
| 1648.1 | shows | d | … verifier that has not adopted the scheme answers unchecked for what a signature under it [[shows]], never valid or invalid, whatever the lengths (rule 10); one that has adopted it verifies… |
| 1660.1 | shown | a | …ne of two words, `more follow`, or `that is all I hold that matches`, the second given as [[shown]] (the frame, §5).… |
| 1665.1 | show | d | …***Included commentary.** Publishing a client proves nothing of any act: it cannot [[show]] which client made an act, and it cannot make a maker publish. It gives a client a name, b… |
| 1675.1 | shown | a | …ification from the act's signature, and from nothing in its fields or its words; `for` is [[shown]], naming the agreement, and read for nothing (§1). Anyone MAY publish a specification; the… |
| 1675.2 | shown | a | …s rotation left out or disowned is not valid as its creator's (Identity, rule 34), and is [[shown]] so; it keeps its name, and a client that adopted it chose to (rule 11).… |
| 1697.1 | shows | d | …e frame and the parts make from the bytes without it: where a rule the verifier can apply [[shows]] the act invalid, a text field that is not canonical among them (Text, rule 1), that is th… |
| 1699.1 | show | c | …Rule 11. Adoption by opt-in. A client MAY fetch a specification by its fingerprint, [[show]] its words to its user, and adopt it on the user's choice. Adoption is the client's own ac… |
| 1705.1 | show | c | …le of a specification, a condition or a division of a payment among them, the client MUST [[show]] what the rule computes on a concrete example, with the specification's creator and enough… |
| 1767.1 | Shown | a | …t naming a cMIP not held, or an act naming a specification that is none (rules 8 and 10). [[Shown]]: `for`, naming the agreement (§1). Fork: none of this part's; a specification act carries… |
| 1784.1 | shown | c (displayed by header lines) | …media type in a bake's field 0, a rail Module, and the Module an anchoring names are each [[shown]] by their own layer's lines, where that part gives one (Envelopes, V1; Agreements, A4), wi… |

Counts: (a) 118, (b) 38, (c) 72 (of which 69 are replaced; 3 are his), (d) 29, (e) 22. Total 279.

**Class (e), what it holds.** Six occurrences are a verifier's or a Module's answer being *presented* rather than displayed ("the verifier shows the fork as the frame says", 187.2, 614.1, 1405.1, 1415.1, 1446.2, 1474.2): these are the answer word used as a verb of the verifier, not of the client, and are left. Three are "a reader is shown" (291.1, 291.2, 1446.1), where the subject is a person reading, not a client. Two are "reveal" ("the signature reveals / shows the key", 894.2, 894.3). Nine are Appendix B's marking "shown, not compared": the two literal labels it prescribes, "shown, not compared" and "shown: not a line to compare" (305.2, 305.4), which are strings a client writes, and seven echoes of the first in Appendix B's matching rule and in the header-lines tables of Money and Agreements (305.1, 1152.2, 1152.3, 1162.2, 1163.1, 1165.2, 1542.1), left with the marking so that it keeps one spelling: whether the marking itself should say "displayed" is his, since clients write it. Two are a header line that "shows" a value (305.3, 1152.1), where the subject is the line itself.

**Should (d) go the same way as (c)?** No. In (d) the subject is evidence (an act's bytes, a proof, an ancestry) and the verb means *establishes*: it is the answer word *shown* used actively, and the frame defines *shown* as "the acts the verifier holds establish it under the rules" (192). Rewriting (d) to "display" would say that bytes display something, which is false; rewriting it to "establish" would touch the answer word's own family. Three examples: 187.1 "the act's own bytes show that it cannot count as what it claims to be"; 323.1 "so that anyone can show that an act lies within it without opening a private act"; 258.2 "a compromised client writes the text, the header and the act alike, and nothing shows". The scribe's view: (d) stays, and the frame's definition of *shown* already covers it.

## Part 3. The overloads

For each of the six words: its senses, the count of each, and where the senses collide within one sentence or one paragraph (in this text a paragraph is one line). Tokens inside fenced CDDL blocks are counted apart. The sense of each token was first assigned by its immediate context and then every token of every minority sense, and every token the rules left doubtful, was read in its sentence; the assignment is the scribe's. A collision within a sentence is listed with the sentence; a collision only across a paragraph's sentences is listed by line.

### "chain": 262 tokens

| sense | count | example |
|---|---|---|
| the identity chain | 130 | 33: "…- **«Chain» act**: a genesis or a rotation, an act…" |
| chain key (a cryptographic key) | 58 | 274: "…me 1 is the signing key's, scheme 2 the «chain» key's (Identity, §3, Identity's convent…" |
| a chain under `objects` | 42 | 36: "…- **«Chain»**: a line of acts that begins at one ac…" |
| the chain line of the header | 21 | 302: "…where the act's type has no route yet; `«chain»`, what the act stands on, each field it…" |
| a numbered chain (routes, encryption key, payee pointer) | 11 | 672: "…. Routes: a verifier follows the routes «chain» from version 1, each act naming the one…" |

Collisions: 12 sentences hold two senses; 23 paragraphs do (the sentence-level ones included).

Sentences with two senses:

- 316 (chain key / the identity chain): "It is a key of founding scheme 2, committed before it is used: each chain act carries the commitment of the chain key that will sign the next rotation, and that rotation's signature reveals the key."
- 318 (chain key / the identity chain): "- **Owner**: whoever holds an identity's current signing key and the chain key its chain last committed."
- 321 (chain key / the identity chain): "- **Rotation**: a chain act (type 1), signed by the chain key, that binds a new signing key, commits the next chain key and records what of the identity's sequences is kept; it may also change the homes, the home rule, the declarations or the audit, disown acts, or carry the end."
- 354 (chain key / the identity chain): "The column "used by" is a rule: the signing key is of scheme 1 and the chain key of scheme 2, and a verifier checks it at every chain act (rules 1 and 27)."
- 369 (chain key / the identity chain): "- **Which key signs which type.** The genesis is signed by the signing key it declares; a rotation by the chain key the chain act before it committed; a home receipt, a log summary and an objection by the operator's signing key, in the operator's own sequence; a cosignature and an absence statement by the auditor's signing ke…"
- 524 (chain key / the identity chain): "A verifier MUST NOT count as a chain act any act signed with a signing key, or with any key other than the chain key the chain act before it committed; such an act claiming type 0 or 1 is invalid, the genesis excepted (rule 1)."
- 536 (chain key / the identity chain): "A verifier MUST check a rotation in this order: that its outside carries `signer` and no `binding`, its inside no `prev`, and its position is 1 or more; that the scheme in its signature is 2, that the scheme and key in its signature hash under `MOR/safety` to the chain key commitment carried by the chain act its key 0 names, …"
- 536 (chain key / the identity chain): "A rotation that fails any of these but the last is invalid, and was never a rotation: the chain act before it stays the tip, and the owner may sign again with the same chain key (rule 29)."
- 548 (chain key / the identity chain): "The chain key a rotation's signature reveals is the one the chain act before it committed, and signs that rotation alone; two rotations signed with one chain key, or naming one chain act at key 0, are competing rotations at one position, and rule 40 decides between them."
- 552 (chain key / the identity chain): "A declaration is made by a genesis at key 4 or by a rotation at key 8, and so only with the chain key, in a counting chain act."
- 1000 (chain key / the identity chain): "- **Vault**: an identity's entries declared in its identity chain (Identity, §2, Declaration), so changed only with the chain key, by a rotation."
- 1093 (chain key / the identity chain): "Which receipt counts after a change of the chain key, for a vault, is task 17's answer, through the custody declaration (§5); where the chain holds none, the socket asks nothing, and this part states both facts (open: the lead); a verifier that does not hold the cMIP the custody declaration names answers unchecked for the rec…"

Paragraphs where the senses meet only across sentences: lines 508, 526, 559, 620, 630, 650, 821, 903, 1021, 1085, 1131, 1298.

Note. "Chain act" (a genesis or a rotation) is counted under the identity chain, as its definition says (319). The five senses are two words apart from the decided compounds: the decided "identity chain" and "chain key", and the frame's "chain" under `objects`; the numbered chains of routes, encryption keys and payee pointers are called chains by the text (672, 802, 903, 1083) without being chains under `objects` or the identity chain, which is the overload worth his eye. The chain line is a header line named by its word.

### "kind": 198 tokens

| sense | count | example |
|---|---|---|
| a kind within a specification (Development; named by a declaration) | 61 | 333: "…on stating, under a specification and a «kind» that specification defines, a value; th…" |
| a Statement's kind (Agreements) | 50 | 249: "…\\| 23 \\| Agreements \\| «Kind» \\|…" |
| the kind of a value (CBOR) | 20 | 75: "…t field by field: which fields, of what «kind», and which are required. Each layer's p…" |
| the kind line of the header | 19 | 256: "…s written by its layer and type, in the «kind» line's form. A tool reads an act's laye…" |
| what a label names (Appendix A: the kind asked for, the kind given) | 6 | 289: "…aintext (Envelopes). A label names what «kind» of thing follows and nothing more; the…" |
| a route's kind (Identity routes: 0 outbox, 1 inbox) | 3 | 366: "…scope: hash / null, hints: [+ tstr], ? «kind»: 0 / 1 ]`: the scope a specification's…" |
| rail kind (Money) | 3 | 993: "…P it works under, and states the rail's «kind» (field 11) and which of the payee, the…" |
| the ordinary word (kinds of act, fork, evidence…) | 20 | 7: "…This document is read by three «kinds» of reader: someone implementing a verif…" |
| in a fenced CDDL block: the ordinary word (kinds of act, fork, evidence…) | 11 | 1246: "…ontest, 3 resolves; hash: the cMIP of a «kind» a cMIP defines;…" |
| in a fenced CDDL block: a Statement's kind (Agreements) | 5 | 1314: "…never for kind 0, 1 or 3; optional for «kind» 2; as the kind says for a socket…" |

Collisions: 11 sentences hold two senses; 13 paragraphs do (the sentence-level ones included).

Sentences with two senses:

- 1337 (a Statement's kind / the kind line of the header): "A Statement of kind `resolve` carries `terms`, `kind`, `previous`, `resolves` and `continues`, and MAY carry `for`, `relies_on` and `settlement`; one carrying `resolves` or `continues` with another kind, `content` with kind 0, 1 or 3, or `role` with a kind other than 0, is not an Agreements act."
- 1341 (a Statement's kind / the kind of a value): "`objects`; a value of another kind, a kind's cMIP that is no hash among them; an empty list other than `previous`; a set out of order or with an entry twice; a party twice in `parties`;"
- 1351 (a Statement's kind / the kind of a value): "A kind's socket, in a Statement, names its cMIP as a hash by the bytes, or the Statement is not an Agreements act (Kinds of value)."
- 1451 (a Statement's kind / the kind line of the header): "Where the Terms do not supply it, naming no keeper or no record where the cMIP needs one, the Terms are invalid, naming the need and the cMIP; where the cMIP a Statement's `kind` names needs what the Terms do not supply, the kind's answer is not shown, naming the need (task 23)."
- 1508 (a Statement's kind / the kind line of the header): "| 23, Kind | Statement, `kind`, where it is a socket | What does a Statement of this kind state, and which cMIPs read it? | the kind's cMIP, by fingerprint, the Statement's `content`, and the acts its fields name | the meaning of `content`, and how cMIPs may read it; among them, whether a Statement of this kind would dissolve…"
- 1527 (a Statement's kind / the kind line of the header): "- **The kind line of this part** (the frame, Appendix B): an act of this part is written `Agreements, ` and its type's name, `Terms` or `Statement`; a Statement adds `, ` and its kind, in the format's own word:"
- 1527 (a Statement's kind / the kind line of the header): "`assent`, `counter_signature`, `contest`, `resolve`, or the `mspec` of the kind's cMIP and the kind's name, or `kind` and its number where the cMIP gives no name."
- 1613 (a kind within a specification / the kind line of the header): "4 and 7 name kinds that are never an act, and 3, 6 and 8 are not given | every rule; the kind line |"
- 1620 (a kind within a specification / rail kind): "| 11, rail kind | on a Module whose field 5 names a payment cMIP (Kinds, below) | `uint`:"
- 1771 (a kind within a specification / the kind line of the header): "- **Development's kind line** (the frame, Appendix B): an act of this part is written `Development, Specification`, then `, ` and the name of its kind as the table of kinds gives it."
- 1784 (a kind within a specification / the kind line of the header): "No line translates a specification's kind beyond the kind line, its dependencies, its rules, its needs, its declaration kinds or its layers: each is in the bytes for whoever wants it, and the chain line carries the pointers among them."

Paragraphs where the senses meet only across sentences: lines 1523, 1654, 1746.

Note. The two large senses are both "kind N": a Statement's kind in Agreements (`kind`, the four words or a cMIP) and a kind within a specification in Development (kind 0 a cMIP, kind 2 a unit, kind 5 a signature scheme …, and a declaration's kind, numbered within the cMIP). They meet in Development §3 and §8 (1576, 1623, 1664) and in the task table (249, "Kind"). A route's kind (0 outbox, 1 inbox) is a third numbered kind, in Identity. The CBOR sense ("a value of the wrong kind") is the frame's and Agreements' ("Kinds of value").

### "key": 582 tokens

| sense | count | example |
|---|---|---|
| a cryptographic key | 409 | 34: "…its chain acts, signed with the signing «key» (Identity, §2).…" |
| a map key / an entry of a map (field) | 170 | 16: "…- **«Key» N.** In a format, "key N" is the number…" |
| in a fenced CDDL block: a map key / an entry of a map (field) | 2 | 1237: "…; «keys» 0 and 1 are not written, and never reus…" |
| in a fenced CDDL block: a cryptographic key | 1 | 1598: "…+ uint], ; needs: the fields, by «key», that an act naming this cMIP in a sock…" |

Collisions: 18 sentences hold two senses; 28 paragraphs do (the sentence-level ones included).

Sentences with two senses:

- 89 (a cryptographic key / a map key / an entry of a map): "In such an item every integer, length and tag argument is in its shortest form; no string, array or map has indefinite length; the keys of every map are in bytewise lexicographic order of their encodings, and no key appears twice; every floating-point value is in the shortest of the half, single and double forms that preserve…"
- 93 (a cryptographic key / a map key / an entry of a map): "A map that carries a key the shape does not list, that lacks a key the shape requires, or whose value is of the wrong kind or length, is outside the shape: the bytes are not an act."
- 165 (a cryptographic key / a map key / an entry of a map): "- A public act (§3, Public and private) carries its content key at key 5 of the outside; any holder of the act opens it with that key."
- 508 (a cryptographic key / a map key / an entry of a map): "A verifier MUST check a genesis so: its outside carries no `signer` and no `binding`, and its inside no `prev` and no `objects`; the scheme and key in its signature are the signing key its key 0 declares, whose scheme is 1, and the signature is valid under it; the chain key commitment at its key 1 names scheme 2; it declares …"
- 526 (a cryptographic key / a map key / an entry of a map): "An everyday act MUST be signed with the signing key bound by the chain act its `binding` names, that chain act being a chain act of the identity named in `signer`; signing with the key declared at key 0 or key 2 of a chain act is what binding means."
- 536 (a cryptographic key / a map key / an entry of a map): "A verifier MUST check a rotation in this order: that its outside carries `signer` and no `binding`, its inside no `prev`, and its position is 1 or more; that the scheme in its signature is 2, that the scheme and key in its signature hash under `MOR/safety` to the chain key commitment carried by the chain act its key 0 names, …"
- 548 (a cryptographic key / a map key / an entry of a map): "The chain key a rotation's signature reveals is the one the chain act before it committed, and signs that rotation alone; two rotations signed with one chain key, or naming one chain act at key 0, are competing rotations at one position, and rule 40 decides between them."
- 552 (a cryptographic key / a map key / an entry of a map): "A declaration is made by a genesis at key 4 or by a rotation at key 8, and so only with the chain key, in a counting chain act."
- 634 (a cryptographic key / a map key / an entry of a map): "An owner whose homes are gone makes a homeless rotation: key 11 written and new homes at key 6, signed with the chain key like any rotation (rule 27)."
- 800 (a cryptographic key / a map key / an entry of a map): "Media is **public media** where the bake carries its content key at key 5; where it does not, the media's key is delivered apart (rule 11)."
- 821 (a cryptographic key / a map key / an entry of a map): "The encryption key's chain is named by its own payload, each act naming the one it replaces at key 1."
- 825 (a cryptographic key / a map key / an entry of a map): "A public act: it carries its content key at key 5 of the outside; its media may be locked."
- 853 (a cryptographic key / a map key / an entry of a map): "| 2 | media | `? true`: present, the key is the media's, and key 0 names a bake |"
- 887 (a cryptographic key / a map key / an entry of a map): "These acts go through the same lock as every act, their key carried at key 5 of the outside, so that every act has one shape (the frame, §3)."
- 893 (a cryptographic key / a map key / an entry of a map): "The key of locked media reaches a recipient as a key delivery naming the bake at key 0, with key 2 written; the key of a private act already held reaches a recipient as a key delivery naming the act at key 0, with key 2 absent; either key delivery is itself delivered in a sealed container, or is published as a public act, add…"
- 914 (a cryptographic key / a map key / an entry of a map): "*Client conformance:* a client that holds bytes said to be a bake's locked media checks them in this order: that SHA-256 of the bytes equals key 2; where it holds the media's content key, from key 5 or from a key delivery (rule 11), that the key and the nonce at key 4 open them; and that the tagged hash, tag `MOR/work`, of wh…"
- 967 (a cryptographic key / a map key / an entry of a map): "A bake reaches its Text act directly, by `text` at key 9 of its payload; a key delivery reaches it through the act it names at key 0, by that act's own route, and where that act is a Text act, that is the text reached; an encryption key reaches none, and needs none (the frame, §4)."
- 979 (a cryptographic key / a map key / an entry of a map): "| V5 | `opens` | a key delivery's key 0, with key 2 | pointer | always, on a key delivery | the `mact` of the act named; where key 2 is present, `the media of` and the bake's `mact` |"

Paragraphs where the senses meet only across sentences: lines 620, 630, 677, 855, 869, 916, 1013, 1264, 1308, 1581.

Note. The map sense is what class A of this pass renames "field" where the text writes "key N", "keys N and M", "at key N", "the key of `text`" or the table header "key"; the remaining map-sense tokens ("no other key is written", "a key the format does not list", "the keys of their fields", CBOR's "keys") stay as "key" and are listed in the report. After the pass, the sentence-level collisions above fall to those where "key" is CBOR's word beside a cryptographic key (73, 89, 93 are his or the Encoding's), and the others become "field N" beside a key.

### "counts" (count, counts, counted, counting): 266 tokens

| sense | count | example |
|---|---|---|
| standing: holds for every verifier / is the one in effect (incl. counts as, count X as Y, counting = in effect) | 232 | 73: "…to the signer's identity by an act that «counts». Every verifier implements both foundin…" |
| counts toward: is reckoned in a tally a rule reads (a receipt toward the home rule or an invoice, an assent toward the ending condition, an act toward a filling) | 7 | 587: "…ed log summary, and that a receipt that «counted» toward the home rule at a position keep…" |
| a tally (the ordinary arithmetic sense) | 26 | 17: "…- **«Counted» from 1.** A position that the bytes cou…" |
| in a fenced CDDL block: a tally (the ordinary arithmetic sense) | 1 | 1602: "…; numbered as the frame «counts» them (the frame, §2); ascending, withou…" |

Collisions: 4 sentences hold two senses; 11 paragraphs do (the sentence-level ones included).

Sentences with two senses:

- 510 (a tally / standing: holds for every verifier / is the one in effect): "A verifier counts an identity's homes by distinct operators: every entry whose operator is `null`, and every entry naming the identity itself, count together as one operator, the identity; every other entry counts under the identity it names, once however many entries name it."
- 542 (a tally / standing: holds for every verifier / is the one in effect): "A verifier MUST proceed so: it reads the home rule in effect before the position, declared or default (rules 2 and 41); it counts the receipts that support each held rotation there, leaving out receipts that are not valid, receipts in a standing conflict (rule 44) and every receipt of a home proven dishonest for this identity…"
- 587 (counts toward: is reckoned in a tally a rule reads / standing: holds for every verifier / is the one in effect): "A receipt is an everyday act of its operator, and the operator's later rotations apply to it as rule 34 says, save that no rotation of the operator makes not valid a receipt under a cosigned log summary, and that a receipt that counted toward the home rule at a position keeps counting there, and stays valid, whatever the oper…"
- 1373 (counts toward: is reckoned in a tally a rule reads / standing: holds for every verifier / is the one in effect): "An assent counts for the Terms it names only while they are complete and not dissolved: before the completion it is one of the assents counted toward it, and after the dissolution it counts for nothing new (rule 5.5.4)."

Paragraphs where the senses meet only across sentences: lines 997, 1093, 1107, 1369, 1383, 1399, 1448.

### "line": 183 tokens

| sense | count | example |
|---|---|---|
| a line of the header (the chain, kind and text lines; Appendix B) | 122 | 256: "…- **Header**: «lines» at the head of a Text act that is the h…" |
| a signer's line within an agreement (Agreements) | 31 | 1151: "…ointer's `previous` is its signer's own «line» and is not written there; `paid` has it…" |
| the signer's line (frame §3) / a sequence rebuilt as a line (Identity) | 3 | 80: "…- **The signer's «line».** Every act other than an act of the s…" |
| a line of text (canonical text, line break) | 22 | 302: "…`mact`, always, which in a text is the «line» that opens the act's block, `act` and i…" |
| a line of acts (the generic word in the definitions of chain, sequence, identity chain) | 5 | 35: "…- **Sequence**: the «line» of one signer's acts outside its identi…" |

Collisions: 6 sentences hold two senses; 10 paragraphs do (the sentence-level ones included).

Sentences with two senses:

- 304 (a line of text / a line of the header): "- **The least form.** *Client conformance:* the first lines of the text are the header: the line `MOR header`, the blocks, the line `MOR header end` and one empty line; then the words."
- 305 (a line of text / a line of the header): "A line that no rule compares is marked "shown: not a line to compare", whatever the header holds."
- 737 (a line of text / a line of the header): "*Client conformance:* a client SHOULD make every text string it writes into an act canonical text before the act is signed, by these steps: every line break to U+000A; the string to Normalization Form C under the pinned tables (rules 12 and 13); the space characters of rule 10 removed from the end of each line and of the stri…"
- 1419 (a line of the header / a signer's line within an agreement): "A resolve made through a power stands in its signer's own line within the agreement, and counts in the name of the signer whose line forked, as rule 5.6.1(b) says; the ending condition is not asked of it."
- 1437 (a line of the header / a signer's line within an agreement): "A verifier answers from knots, and from the record where the Terms name one, these questions and no other: whether a counter signature is shown after the assents that complete the Terms (rule 5.4.5); whether an act made for the agreement is shown after the act at which the dissolution stands (rule 5.6.4); which of two acts th…"
- 1738 (a line of text / a line of the header): "A chapter's text is a cut of the document's text, no byte changed: the frame's begins at the first byte of the document's text; each part's at the first byte of its heading line, `# ` and its layer's name (`# Identity`, `# Text`, `# Envelopes`, `# Money`, `# Agreements`, `# Development`), the one line of the document so written."

Paragraphs where the senses meet only across sentences: lines 302, 687, 1151, 1528.

Note. The header's "line" dominates (Appendix B and every §8). Agreements' **Line** (1193) and the frame's "The signer's line" (80, his) are near neighbours: both are one signer's acts in order, but one is within one agreement and the other is the sequence. Text's "line" is a line of characters. "Chain line", "kind line" and "text line" are header lines by name.

### "sort": 28 tokens

| sense | count | example |
|---|---|---|
| a power's sort (Agreements) | 25 | 1187: "…- **Power**: an entry of `powers`: a «sort» and a socket (task 20), by which the Te…" |
| in a fenced CDDL block: CDDL comment: sorted (ordering) | 1 | 1243: "…authors = [+ uint] ; «sorted», each once…" |
| in a fenced CDDL block: a power's sort (Agreements) | 2 | 1245: "…power = [ «sort»: 0 / 1 / 2 / 3 / hash / layer-type, rul…" |

Collisions: 0 sentences hold two senses; 0 paragraphs do (the sentence-level ones included).

Note. One sense in prose. "sorted" occurs once, in a CDDL comment (the frame's or Agreements' block), meaning ordered.

### "counts": every sense found, one example each

| # | sense | form | count | example |
|---|---|---|---|---|
| 1 | standing: X counts = X holds for every verifier, is the one in effect, takes effect | intransitive ("an act that counts", "which value counts", "counts only while", "counts in a signer's name", "counts for the Terms") | 177 | - **Held, or not held.** An act «counts» for a verifier only once the verifier h |
| 1b | standing, the verifier's side: a verifier counts X = treats X as holding | transitive ("MUST count a cMIP only for the tasks it declares", "MUST NOT count the link") | 19 | it fills (Development). A verifier MUST «count» a cMIP only for the tasks it declares, |
| 1c | standing, with a complement: counts as Y, count X as Y = is reckoned as Y | "counts as" / "count … as" | 14 | the identity chain. A verifier MUST NOT «count» as a chain act any act signed with a si |
| 1d | standing, as an adjective: the counting X = the X in effect | participle before a noun ("counting chain act", "counting payee pointer", "counting rotation") | 21 | veryday act, that the `binding` names a «counting» chain act that bound that key (rule 7). |
| 1e | the defined term Counts, Identity §2: sense 1 stated for Identity's objects | bold definition | 1 | - **«Counts»**: of a chain act, that it is the chain |
| 2 | counts toward X = is reckoned in a tally a rule reads (a receipt toward the home rule or an invoice, an assent toward the ending condition, an act toward a filling) | "counts toward", "counted toward" | 7 | Where the two acts are assents, neither «counts» toward the ending condition (rule 5.5.2 |
| 3 | a tally: the ordinary arithmetic sense (counted from 1, counts the layers, counts the receipts, counted once, a count or a set) | verb or noun | 27 | eclared or default (rules 2 and 41); it «counts» the receipts that support each held rot |

Sense 1 (with its four grammatical frames 1b to 1e) is one meaning: *to count* is to be reckoned, by every verifier from the bytes it holds, as holding: as the act or value in effect at its place, as valid toward what a rule reads it for, as made in the name it claims. The frame uses it so from his §3 on (73, 79, 85) and Identity §2 defines it for Identity's objects only (328). Sense 2 is the hinge between the two: "counts toward" is a tally (sense 3) whose result decides standing (sense 1); its seven tokens are all in rules about thresholds (the home rule, the ending condition, a filling, an invoice). Sense 3 is the ordinary word.

**Proposal, for the lead and not in the text.** One definition covers sense 1 whole, and sense 2 with it; it cannot cover sense 3, which is the ordinary verb and noun. A frame-level definition could read: *An act, a value or a key* **counts** *where every verifier, from the bytes it holds, reckons it as holding: as the one in effect at its place, as valid toward what a rule reads it for, or as made in the name it claims. The* counting *act or value is the one that counts; a verifier* counts *a thing as something where it so reckons it.* The place for it would be his §3 (where "an act that counts" first appears, 73) or the primer; both are his to decide. Sense 3 then stays the ordinary word, and the four sentences where the two meet (542, 587, 1107, 1373, above) are the stated cost, or are reworded in a later pass ("numbered from 1" for "counted from 1", "tallies the receipts" for "counts the receipts", "a number or a set" for "a count or a set"), which would be a change of 27 words and no rule. The scribe's view: one word, one definition at the frame level, and the tally sense left ordinary; "needs two words" only if he wants the four collision sentences gone.
