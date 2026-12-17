# The second compare: the current frame against the rewrite, after the restoration

*A record of work: the report of the second stage 3(a) checking session (a fresh session given the current frame, `docs/mir/MIR.md` lines 1 to 335, and `docs/mir/next/MIR.md` at 259 lines, with the ledger to name a decision for a dropped rule), copied without change. Its line numbers for the new frame are those of the draft before the data fixes it led to (the frame is now 261 lines). Nothing in it is a decision. Its tallies: 191 units, 150 found whole, 23 found in part, 15 found with a meaning that differs, 0 missing, 3 dropped, 37 added. The writing session then fixed, as data, every "in part" and "differs" item that named a word, a form or a case of the approved text, and listed the rest in `report.md`.*

Two facts first. Lines 1–335 of the current frame have no §8: it runs §7 and then §9. So the 14 December drop of the §8 warning removes nothing inside this range. `acks` is in neither frame, and both say inside key 7 is not written.

## A. Rules of the current frame (cur = current frame, new = new frame; l. = new frame line)

§1
1 MOR and the act defined: FOUND §1 l.7
2 What a verifier is; it decides alike: FOUND l.7
3 The core, the MIR, its parts; cMIPs and Modules sit outside: FOUND l.9
4 What belongs in the core: FOUND l.11
5 Once frozen it never changes; a change is a new act: FOUND l.13
6 Included commentary: FOUND l.15

§2
7 Six layers numbered 0–5, one part each: FOUND l.19
8 Identity is the ground: FOUND l.21
9 The direction: FOUND l.23
10 Development: FOUND l.25
11 The client conformance paragraph: FOUND l.27

§3 definitions
12–28 Act, One signer, Fingerprint, Act id, How signed, How written, Format, Closed formats, Specification, Type, Public and private, Signer's line, Knot, Anchoring, Fork, Hint, Held or not held: each FOUND, l.31–47, word for word.

Encoding and conventions
29 A bold word is defined once: FOUND l.51
30 Every act, and every structure the core hashes or signs, is deterministic CBOR: FOUND IN PART l.52. Only "an act" is named; other hashed or signed structures are not.
31 Items 1–7 (shortest form, definite length, keys distinct and ordered, floats, UTF-8, depth 128, exactly one item): FOUND l.52
32 Item 8, simple values: FOUND, DIFFERS l.52. "Where it can be" and the list (0–23, false, true, null, undefined) are dropped. Read literally, every simple value must be one byte, so 32–255 are excluded.
33 A verifier MUST reject bytes outside the encoding: FOUND l.52 (new names the answer: not an act)
34 Tags and simple values are carried; tag content is checked; meaning is never read; the format decides; core formats allow only true, false, null outside `any`: FOUND l.53, l.58
35 `?` optional; absent is never null unless `/ null`; writing a field the format says is absent puts the act outside: FOUND l.54–55
36 The kinds: FOUND IN PART l.54. Missing: `bstr .size n`, "major type 0", and "`true` is the value true alone".
37 `{ * any => any }` payload, closed by the type's format: FOUND l.100, l.115
38 Arrays `[a, b]`, trailing `? c`, `[+]`, `[*]`: FOUND l.54
39 Keys are small uints; a non-uint key is outside; duplicates are refused: FOUND l.56
40 A signature in a payload signs what its format says: FOUND l.59
41 No length bound; homes and relays set their own: FOUND l.60
42 SHA-256, the tagged-hash formula, tags as UTF-8, a tag never refers to a layer, untagged only where said, parts name their own tags: FOUND l.57
43 The frame's four tags: FOUND l.57

Written for people
44 bech32m: FOUND IN PART l.66. Missing: separator `1`, bech32's 32 characters, the six-character checksum, BIP-350 by name.
45 All capitals accepted, mixed case refused: FOUND l.66 (new makes it MUST)
46 One label per kind of thing hashed: FOUND l.67
47 The label table's data: FOUND, DIFFERS l.67. mkey's data changes; mwork loses "complete plaintext" (see E).
48 A reader refuses, saying why, in five cases: FOUND, DIFFERS l.68. The fifth case changes (see E).
49 No form for any secret: FOUND l.69 (the seed is not named)
50 `?r=` / `&r=`: FOUND, DIFFERS l.70. It now applies to any human form, not only an identity's. The RFC 3986 percent-encoding is missing. "Counts only as the signed acts it gets back" becomes "counts as what it is, by its hash".
51 Bare hexadecimal: FOUND IN PART l.71. Missing: the 0–9 a–f restriction and "read as the kind asked".
52 A cMIP's own label: FOUND IN PART l.72. Missing: "never one of the five".

The act (subsection)
53 Content key, a new one per object: FOUND l.87, l.90, l.116
54 Locked bytes, locked hash, inside commitment: FOUND l.84–85, l.90
55 Salt: FOUND l.109
56 A hint is a text field of the inside: FOUND l.105
57 Chain, predecessor, named by its root: FOUND l.127
58 Outside keys 0–6: FOUND l.80–88
59 Inside keys 0–6 and 8–11, with what each requires: FOUND l.94–107; key 11 never on Identity at l.152
60 object = [chain, predecessor]: FOUND l.99
61 `ref`'s three forms: FOUND l.150
62 The signature array: FOUND l.111
63 Key 7 not written, never reused: FOUND l.103
64 The two array forms of `ref` told apart by their first item: FOUND l.150
65 XChaCha20-Poly1305, no associated data, 16-byte tag: FOUND l.90
66 The outside commits to both (a relay checks what it stores, a reader checks what it opened): FOUND l.84–85, l.141, l.247
67 Act id = tagged_hash("MOR/act", outside); the signature is not part of it: FOUND l.113, l.34
68 Two copies, keep the one with the valid signature; the relay's half is Envelopes': FOUND l.113

Running summary
69 How S(n) is built (the Merkle mountain range): FOUND l.123
70 The act at position p carries S(p−1); the first carries S(0): FOUND l.122
71 A rotation's kept tip is Identity's: FOUND l.123
72 Test vectors S(0)–S(11): FOUND IN PART l.123, l.259. Missing: "a three-act sequence among them" and "Envelopes'" (vectors).

Every act
73 Order of the checks: FOUND l.114
74 Which failures give not an act and which give invalid: FOUND IN PART l.114. The ground "Envelopes, rule 5" has no counterpart, and the invalid list at l.162 does not include it.
75 An unimplemented scheme gives unchecked only where no other rule fails: FOUND l.114
76 Rule 1: FOUND l.52, l.56, l.114
77 Rule 2: FOUND l.52, l.114, l.258
78 Rule 3: FOUND l.114

Sequences
79 Every everyday act carries position and summary: FOUND l.121
80 Single lines; how an identity splits its acts into sequences is Identity's: FOUND l.120–121
81 Position 1 on the first act, plus 1 after: FOUND l.122
82 Rule 4, `prev` missing or with more than one entry is invalid: FOUND l.121
83 Position and summary checked only when the line is rebuilt: FOUND, DIFFERS l.121–122. In the current frame an act that does not fit "cannot be proven kept". In the new frame, a verifier holding the sequence from its first act answers invalid.
84 A private act on a line needs its key: FOUND l.121

Chains
85 Rule 5: FOUND l.127

Public and private
86 Rule 7: FOUND l.140
87 Rule 8: FOUND l.140

§4
88 `for`: any act but Identity may carry it; the root is the Terms act id: FOUND l.152
89 Only agreements are acted for; a person signs with their own keys: FOUND l.152
90 Acting for a person is a mandate: FOUND IN PART l.153. Missing: "built by its cMIP".
91 Made in the agreement's name; Agreements answers valid or not valid: FOUND l.152
92 The act's own layer answers only shown: FOUND l.152
93 No `for` means the signer's own name only: FOUND l.152
94 The Text act defined: FOUND IN PART l.154. Missing: "which any client can show".
95 Every act of the four layers must reach a text: FOUND l.154
96 Exemptions: FOUND, DIFFERS l.154. Current exempts the encryption key act (Envelopes type 4). New exempts "an act that delivers a key".
97 Each layer's route to its text: FOUND IN PART l.154. Missing: Money's "answer or close", and Development's "field 9".
98 No route gives not valid; an unheld act on the route gives unchecked: FOUND l.154
99–104 Rule 6 ("look at this"), the web hash, the signer as a hint, never a validity rule, a genesis's signer, the client conformance on references: FOUND l.150–151

§5
105 A verifier answers questions, not disputes: FOUND l.158
106 The list is closed: FOUND IN PART l.158. Missing: "a layer's part says of which of its things each word is said".
107 An answer names its ground and reason: FOUND l.158, l.183
108 Shown: FOUND, DIFFERS l.167. The general sense, "the acts held establish it under the rules", is gone; only "names the thing, the verdict left" remains.
109 Not shown: FOUND IN PART l.166. Missing: "and named by none held".
110 Unchecked: FOUND l.165
111 Invalid: FOUND, DIFFERS l.162. A closed list of grounds replaces "cannot count as what it claims to be", and "a client shows it" replaces "a verifier shows it, with the answer".
112 Valid: FOUND l.160
113 Not valid, which is not invalid: FOUND l.161
114 "by default" and "by this cMIP's default": FOUND l.183, l.199
115 Fork: FOUND l.45, l.168
116 Not an act: FOUND IN PART l.163. Missing: "said with no layer's name".
117 Not an act of that layer: FOUND, DIFFERS l.164. "Outside the format of every type of that layer" replaces the format of the type claimed (l.115 matches the current frame).
118 Dissolved, met, settled: FOUND, DIFFERS l.170. Settled is said "of a debt", not "of an invoice". The rule numbers (Agreements 5.5.3, Money 15) are not given.
119 Disputed: FOUND l.169
120 As shown, with keepers: FOUND l.174
121 As anchored, per anchoring: FOUND l.175, l.177
122 As anchored and as shown never both: FOUND IN PART l.176. Missing: "as anchored takes the place of as shown" where the answer rests on the Terms' anchoring.
123 Relied on, set aside: FOUND l.178
124 The rail's four words: FOUND l.184
125 Development's answers and a verification rule's own words: FOUND l.184
126 Every part answers in the list's words: FOUND l.158, l.184
127 Two layers answer one act; a client marks each: FOUND l.185
128–132 Reader rules 1–5: FOUND at l.136 and l.174; l.186; l.187; l.165; l.188

§6
133–139 Task, socket, "asked another way", what a task states, one cMIP per socket, two fields are two tasks, empty socket and default: FOUND l.193–199
140 cMIP: anyone may write one, named by fingerprint, declares its tasks, counted only for those: FOUND l.194, l.197
141 Several sockets, each asked apart: FOUND l.194
142 cMIPs compete; the signer chooses: FOUND l.194
143 Module defined: FOUND l.194
144 A Module signs nothing; evidence is signed by a party: FOUND l.195
145 Answers come with their ground; the verifier never computes them: FOUND l.196
146 What no cMIP may break: FOUND l.198 (who disowned and who relied is at l.169)
147 One numbering; 7 not given: FOUND l.204
148 The task table: FOUND l.206–223. Row 11's layer changes, under drop 150 (see C).
149 How tasks 1, 3, 6 and 11 are asked: FOUND IN PART l.225 (see C)
150 Anchoring is task 11, Envelopes': DROPPED by "'Anchoring' is the pointing; what is pointed at is the record" (17 December)
151 How an anchoring is named, and what its Module accepts and produces, is Envelopes': DROPPED, same entry (17 December)
152 The anchoring cMIP is the one the anchoring's Module works under: FOUND l.225
153 An act that names an anchoring is anchored: FOUND l.225

§7
154 The header is the client's: FOUND l.229
155 The test for a line: FOUND l.230
156 Which acts carry lines: FOUND l.229
157 A tool reads the layer from `spec`, for every act: FOUND IN PART l.234. It appears only for the kind line, not as how a tool decides whether an act carries lines.
158 On a list, an act of Identity or Text by layer and type: FOUND l.229
159 One template: FOUND l.230
160 Five common lines plus each layer's: FOUND l.234
161 Statement and pointer: FOUND l.231
162 A pointer in the human forms: FOUND l.231
163 The core's names only: FOUND l.234–235
164 An amount in Money's terms: FOUND l.231
165 "Always" and "wherever present": FOUND IN PART l.231. Missing: "with the value the row gives for its absence".
166 Backquotes and "and": FOUND, DIFFERS l.231. Backquotes become "a field's name"; current: "written as it stands". "And" no longer means one space.
167 Positions shown counted from 1: FOUND l.231
168 The common lines table: FOUND IN PART l.234 (see E)
169 `for`'s line, A2: FOUND l.234
170 `prev` and `refs` never in C5: FOUND IN PART l.234. Missing: "any field a layer's part uses in its place".
171 An answer is never a line: FOUND l.230
172 A tool writes the header from bytes, never by hand: FOUND l.229, l.233
173 Text first: FOUND IN PART l.232. Missing: "the header names no act that comes after it", "it states the lines that act will carry", "the software prepares every act beneath the request".
174 Blocks: FOUND, DIFFERS l.232, l.236. In the new frame an act made before the text has its own block, naming it by act id. In the current frame it is named only as a value in a block's lines.
175 An act made after the text has no block; its common lines are "shown, not compared": FOUND, DIFFERS l.237. The new frame applies "shown, not compared" to every act's common lines.
176 The least form: FOUND IN PART l.236 (see E)
177 The routes: FOUND l.154
178 Matching: FOUND, DIFFERS l.237 (see E)
179 What a client does on a mismatch: FOUND l.233
180 No verifier can check it: FOUND, DIFFERS l.233. "A compromised client sees nothing wrong" puts the compromise in the checking client. In the current frame it is in the client that writes the text, header and act.
181 No line: FOUND l.235 (the "to check" mark on referral is not carried)
182 A relay is operated by an identity; homes and keepers are relays in roles: FOUND l.241
183 Lodge, relay, fetch: FOUND l.241
184 The core asks a relay nothing more than the three verbs: DROPPED by "A shared language for transport, defined by the relays" (29 November); replaced at l.244
185 A relay MAY do more: FOUND l.244
186 Nothing a relay says is trusted unless signed: FOUND l.245
187 Transport not specified; the relay program statement is Development's: FOUND l.243

§9
188 The keys of `text`; `for` is key 11: FOUND l.256
189 The identifier of a relay: FOUND IN PART l.257. Missing: "and none of its own", and the Identity and Envelopes halves.
190 One root, seven names: FOUND l.252
191 Test vectors: FOUND IN PART l.259. Missing: "Envelopes'".

ADDED (in the new frame, with no counterpart in the current one)
1. l.58: a text string that is not canonical, map keys included, makes the bytes not an act.
2. l.64: Written for people is marked client conformance; no verifier reads the forms.
3. l.69: a reader shown a secret in a human form has been shown something no client writes.
4. l.116: a new nonce and a new salt per act (client conformance).
5. l.120: Sequence defined as a term.
6. l.128: a chain's order is the order of adding; "before" is read against a specific act; order across chains comes from knots.
7. l.133: every act id in a field is a knot, whatever the layer; a verifier reads fields, never content.
8. l.134: "shown after", by a path of acts; a gap in the path gives unchecked.
9. l.135: any act can be anchored; only Agreements reads an anchoring.
10. l.142: no answer rests on `to`; delivery is transport.
11. l.146: "common field" defined, five of them.
12. l.150: a fetched act MUST have the act id the reference names; the first two reference forms are knots.
13. l.152: `for` naming a held act that does not begin an agreement gives not valid.
14. l.153: stated cost, a party cannot later hand its voice to another.
15. l.160: in Agreements, valid is always given under the named cMIPs.
16. l.165: an answer resting on an unchecked one is unchecked; a key not given, a Module not implemented.
17. l.166: not shown requires that the verifier lack nothing; examples given.
18. l.169: disputed is Agreements' only; "rotation left out"; never names one party at fault; a contest may follow.
19. l.174: every answer of absence carries as shown.
20. l.175: as anchored is given only by Agreements, through the Module.
21. l.184: no word of human speech is an answer of the core.
22. l.189: where the acts held cannot compute an answer, the verifier says so and leaves it to people.
23. l.194: a Module may be a signature scheme, a machine a rule runs on, or the reading of an outside record; a cMIP MAY name several Modules.
24. l.197: a verifier MUST ignore an answer given for a task the cMIP did not declare.
25. l.198: a cMIP MAY add rules and MUST NOT relax the core's; three more guarantees (shape and act id; held or not held; the direction).
26. l.200: a specification's publishing act is signed, and its signer is read from it.
27. l.202: commentary, no registry.
28. l.234: the chain line tells "no longer valid" apart from "relied on"; each cMIP an act names is written by fingerprint with its tasks.
29. l.239: commentary on the header.
30. l.241: relay program defined.
31. l.243: the questions clients ask of relays, and their names.
32. l.244: no rule requires a relay to answer or accept; a relay MAY refuse kinds of act and says so.
33. l.246: what a layer makes of where an act was fetched is that layer's.
34. l.248: the first hop to an identity's acts is not the core's.
35. l.253: founding schemes 1–3; no post-quantum scheme in this version.
36. l.254: one lock, and no field names another.
37. l.255: how an act is anchored, and the proof, is the anchoring cMIP's.

## B. Definitions word for word

§1, §2 and §3 up to "Held, or not held" (cur lines 5–47 against new lines 5–47): checked with diff, IDENTICAL, no differences.

Later definitions that the new frame words with a different meaning (cur → new):
- Fork, §5: "two acts naming the same predecessor, neither replacing the other" → l.168 "two held acts of one chain name the same predecessor"; l.129 "neither of which the other names". The §3 wording at l.45 is kept word for word.
- Shown, Invalid, Not shown, Not an act of that layer, Settled: see A 108, 111, 109, 117, 118.
- Chain: "the acts on one object … named by its root act" → l.127 "a line of acts that begins at one act, its root".
- Text act: "which any client can show" → l.154 "carries the act's human form … with its header".
- cMIP: "a community specification that fills a task" → l.194 "a specification … that fills one or more tasks".
- Module: "a rail, the Module an anchoring names, the code that plays a media type" → l.194 adds a signature scheme, a machine a rule runs on, and the reading of a record outside MOR.
- Task: "a question the core hands to a cMIP" → l.193 "one question …, with what it accepts and what it produces".
- Header: "the human translation of the bytes of the few fields a person needs in order to decide" → l.229 "lines at the head of a Text act that is the human form of one or more acts".
- Statement: "a line whose value is shown" → "read from a field, in the core's names". Pointer: "shows a fingerprint, naming what the row says" → "whose value is a hash, written in a human form".
- Reference (§7): "says look at this of an act it does not stand on" → l.150 "says 'look at this' and no more".
- Relay: "a server operated by an identity, which relays acts" → l.241 "a server running a relay program, operated by an identity, whose identifier the relay's is".
- Anchored: "through that task" dropped.
- Root of an agreement: "the act id of its Terms act" → "of the Terms act that begins it".
- Salt: "unpredictable to anyone without the signer's secrets" → "cannot be predicted".
- Content key: the current frame's own definition ("locks one inside or one media object") has no definitional sentence in the new frame; it appears there as key 5, 32 bytes, plus l.90.

## C. The task table as data

- Columns: cur "# | Layer | Task"; new "number | layer | name". Neither has a socket column.
- Rows 1–6 and 16–24: identical in number, layer and name.
- Row 11: cur "Envelopes | Anchoring (its one socket: Agreements' Terms, `anchoring`)"; new "Agreements | Anchoring". This is the 17 December drop.
- Unassigned numbers: cur has rows "8, 9, 10" and "12, 13, 14, 15", each "not given, and never reused", plus the sentence "Number 7 is not given". New has no such rows; l.204 reads "The numbers 7, 8, 9, 10 and 12 to 15 are not given", and "never given again" covers every number.
- The sentence on how tasks are asked:
  - cur: four tasks (1, 3, 6, 11) are asked another way. New: three (1, 3, 6); task 11 is asked "through the one socket named `anchoring`, in Agreements' Terms".
  - Task 1: same.
  - Task 3: cur "by the cMIP a reader adopts for the protocol the claim names"; new drops "for the protocol the claim names".
  - Task 6: cur "the rail Module a receipt names, whose field 5 names the payment cMIP"; new "the rail Module a receipt names, in its field 5 (Money)". Field 5 now reads as the receipt's field naming the Module, and nothing says field 5 names the payment cMIP.
  - Task 11: cur "whose Module names the anchoring cMIP in its field 5"; new "the anchoring cMIP is the one the Module that reads that record works under", with no field 5.
  - New adds "a socket of an act of their layer; each layer's part names the field".
  - New drops the pointer list (Identity §5; Money rule 6; Envelopes §5; Development rule 9).

## D. The common fields as data

- Count: cur §4 treats three (`for`, `text`, `refs`) and gives no count or term. New l.146 defines "common field" and counts five: `prev` 2, `objects` 3, `refs` 8, `for` 11, and `text` (a payload field, keyed by each format).
- Keys agree: `prev` 2 ([* hash], at most one), `objects` 3 ([+ object], new: "non-empty array of pairs"), `refs` 8 ([+ ref], new: "non-empty array"), `for` 11 (hash), `text` (each part's key; Money's is the encoding's).
- `acks`: in neither frame; key 7 is not written and never reused in both (cur l.~137, new l.103).

## E. The header as data

Common lines
- Names: `act`, `signer`, `kind`, `text`, `chain`, and `for`. The labels C1–C5 and A2 are absent in the new frame.
- Carried: `always` for the first four, `wherever present` for `chain`. Same in both.
- `act`: cur form `mact`, and in a text the block-opening line `act` and its number, "not itself compared"; new gives "pointer, always", with no form and no "not itself compared".
- `signer`: cur "outside, field 0", `mid`; new gives neither the field nor `mid`.
- `kind`: cur separator `, `, `mspec` for a cMIP's type, and "`type` and its number" where the cMIP gives no name; new gives "fingerprint and the type", with no separator and no fallback.
- `text`: cur form `mact` + `, directly, by` + field, or `through` … `, by`; `this text` for the text itself (its id is computed over the header); `act` N for another block; `none` "where the act's type has no route yet". New: `this text` "where the act is the text's own"; `none` "where it needs none"; no `, directly, by`, `through` or `, by`.
- `chain`: cur "field name, a space, `mact`, entries separated by `; `"; new gives no form, and adds the "no longer valid" / "relied on" distinction.
- Written from: cur, by a tool, from the bytes of every act the text is used for; new l.229 "from the bytes", l.233 "from the fields of the act, never from a person's hand".

Least form
1. cur: the first lines of the text are `MOR header`, the blocks, `MOR header end`, one empty line, then the words. New: same markers and empty line; "first lines of the text" and "then the words" are not stated.
2. cur: `act` N counted from 1 "in the order the acts are published"; the number stands for an act that has no act id yet. New: "in the order the acts are made", without "stands for the act"; adds "an act made before the text is named in its block by act id".
3. Name, colon, one space, value: same.
4. Order: cur "C2 to C5, then the layers' lines"; new "the common lines, then the layer's".
5. `; ` and `to come`: same. Writing a value from another block as `act` and its number appears in new only in the matching rule (l.237) and under `text`, not as a writing rule.
6. Canonical text, no tab, no trailing space: same.

Matching
- Which block: cur uses the act's own block (same `kind`; `signer` the act's or `to come`, "(then, whose `for` is the act's)"; reached by the act's route), and only for an act with no block, the nearest block on its route. New uses "the nearest block on its route" for every act, and its `for` condition is unconditional.
- Pointers: cur "by the fingerprint it shows, whatever is written beside it"; new "by fingerprint", without "whatever is written beside it". `this text` and `act` N: same.
- "shown, not compared": cur, where there is nothing to compare with (the common lines of an act with no block); new, for the common lines of every act.
- "shown: not a line to compare": cur, a line never compared by rule, whatever the header holds; new, "a line of an act's own that no field states".
- Results: matching / not matching / not in the header, same three words. Cur also puts a line held as `to come` under "not in the header"; new does not say so.

Human forms of a hash
- Labels: the same five, mid, mact, mkey, mspec, mwork.
- Data: mid, mact and mspec agree. mkey: cur "Identity's `[scheme, key]`, or Envelopes' `enc-key`, in deterministic CBOR"; new "a public key, as its scheme writes it", with no CBOR and no encryption key. mwork: cur "the hash of its complete plaintext"; new "the hash of a work (Envelopes)".
- Format: the separator `1`, the 32-character data alphabet and the six-character checksum are missing in new.
- The five cases a reader refuses: cur = checksum fails; mixed case; a label neither this section nor an implemented specification defines; data of the wrong length or shape; a string of another kind than the one asked, naming both. New = checksum; a label it does not know; the wrong length; mixed case; data not of the kind its label names. Cur's fifth case (the kind asked, naming both) has no counterpart.
- `?r=` and `&r=`: same strings. Cur: an identity's short form, the hint percent-encoded (RFC 3986); new: any human form, no percent-encoding.
- Hexadecimal: cur 0–9 a–f, read as the kind asked; new "64 hexadecimal characters".

## F. Answers

- Words, the same closed list of 16 in both: valid, not valid, invalid, not an act, not an act of that layer, unchecked, not shown, shown, fork, disputed, dissolved, not dissolved, met, not met, settled, not settled.
- Qualifiers, the same in both: as shown, as anchored, per anchoring, "relied on, set aside". The defaults: "by default", "by this cMIP's default". The rail's four (valid, invalid, pending, unknown) are the Module's in both.
- Meanings that differ: shown (A108); invalid (A111); not shown, which adds "lacks nothing" (A109); not an act of that layer (A117); settled, of a debt rather than an invoice (A118); fork in §5, "of one chain, held"; disputed, Agreements' only (ADDED 18); as anchored, Agreements' only (ADDED 20); as shown, carried by every answer of absence (ADDED 19); valid adds "held fully".

## G. Tallies (191 units in A)

- FOUND whole: 150
- FOUND IN PART: 23 (30, 36, 44, 51, 52, 72, 74, 90, 94, 97, 106, 109, 116, 122, 149, 157, 165, 168, 170, 173, 176, 189, 191)
- FOUND, DIFFERS: 15 (32, 47, 48, 50, 83, 96, 108, 111, 117, 118, 166, 174, 175, 178, 180)
- MISSING: 0
- DROPPED: 3 (150 and 151 by the 17 December entry; 184 by the 29 November entry)
- ADDED: 37
