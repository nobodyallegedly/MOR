# The MIR: report of the pass S2, the sweep's second mover

*The scribe's session S2, 17 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/happy-dijkstra-gek4ok`, from main at e21b47c6, whose `docs/mir/MIR.md` is S1's (sha256 39e1d9f9…81e6, checked before the first edit; S1's report is in this file's history). Commits: afae5f4 (move 9, A10), d50f3c3 (move 10, A9), 57d0ae3 (move 11, A8), 248e94c (C1), 18d5006 (C3), 5cd7ee4 (C4), c57efa5 (C6), 1a49a9c (the anchoring's other sentences), 8bf15ce and 6130b22 (the codemeister's two clauses; "pending" and "unknown"), bbea4c4 (a citation C1 had missed, found by the check), 3495288 (the companion's record), and the commit that carries this report. Only `docs/mir/MIR.md`, `docs/mir/MIR-companion.md` and this file were touched; the sweep's files are byte for byte as on main. The work follows the MOR lead's note `docs/lead/notes/2026-12-17-the-sweep-reconciled.md`, section "S2" and what its last section, "S1 is in", hands to S2, and the eighth reading (`docs/mir/sweep/the-eighth-reading.md`), §2.1 and §2.2; where they differ the note decides. Nothing of S3 is done. His words are quoted from the ledger only.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December, 16:59).

His warnings, quoted (the ledger, ""Not to be used bare", bigger in the prompts", 28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP". Agreements' head paragraph carrying the warning is untouched.

## In plain words

S1 moved things out of the frame; this pass moved things into it, the language every act is written in. The forms people copy (`mid1…` and the rest) now stand in the frame and not in Identity. So do the recipe of a tagged hash, the frame's own tag `MOR/act`, three clauses on how a format's map is keyed, and the sentence on signatures inside a payload. "A word in bold is defined where it first appears" is said once, in the frame, and each part says only where its own bold words come from. The lock's two rules that read the same for every act (a public act carries its key; a private act counts only once opened) are now the frame's rules 7 and 8, with the content key's definition; Envelopes keeps their old numbers as "not written". Envelopes' rule 25, which said again what the frame's three verbs say, is "not written". Where the frame's paragraph on client conformance was said again (Identity's rule 9, Envelopes' rules 30 and 31), the repeat gave way to a pointer, and Agreements' 5.6.3 points at the frame's one MUST NOT on acting with no `for`; the mandate is now defined in Agreements. The sentences that said again what an anchoring is now point at the frame's definition (his, 17 December). Two clauses the codemeister's vectors asked for: whether an agreement is dissolved, where an obligation is disputed, is answered disputed **as shown**; and where an answer rests on the anchoring the Terms name, **as anchored** takes the place of **as shown**, never both. One written rule fewer (C3); one MUST, two MUST NOT and one MAY fewer, each a repeat; nothing renumbered.

## THE MOVES

"Before" is MIR.md at 39e1d9f9…81e6 (S1's); "after", MIR.md at the end of this pass. Every moved sentence is word for word save the citations named.

| Item (the reading's) | Line before | Line after | Citations touched |
| --- | --- | --- | --- |
| **9. A10** Identity 1.17, 1.18, 1.19: "Written for people", whole (23 lines with its heading) | 394 to 416 | the frame, 83 to 105, a subsection of §3 after "Encoding and conventions"; Identity 431, one line: "The forms written for people are the frame's (the frame, §3, "Written for people")." | "an address hint" → "an address hint (Identity, §2)" (1.19's clause pointing at Identity for the hint); "hints never decide (the frame, §3)" → "(§3)"; the table's "(Envelopes, §3)" twice, unchanged |
| A10 pointer, the frame's "One template" | 249 | 286 | "(`mid`, `mact`, `mspec`, `mwork`: Identity)" → "(… : §3)" |
| A10 pointer, Identity's "A home's address" | 736 | 751 | "(§3, "Where an identity lives")" → "(the frame, §3, "Written for people")" |
| A10 and A9, the four pointers | 962, 1095, 1383, 2027 | 977, 1110, 1398, 2043 | "Encoding and formats are written once, in the frame (the frame, §3); hashes and "Written for people", in Identity's part (Identity, §3)" → "Encoding, formats, hashes and "Written for people" are written once, in the frame (the frame, §3)"; Text's keeps "the envelope" in its list; Envelopes' "every hash below is SHA-256 (Identity, §3)" → "(the frame, §3)" |
| **10. A9** Identity 1.13: "Its keys are the small unsigned integers it lists", "a key that is not an unsigned integer", "Duplicate keys never reach this point: the encoding refuses them" | 375 | Identity 412 (the rest of the bullet); the frame 74, a bullet of "Formats": "The keys of a map a format defines are the small unsigned integers it lists; a key that is not an unsigned integer puts the bytes outside the format (§3, "Closed formats"). Duplicate keys never reach this point: the encoding refuses them." | "(§3, "Closed formats")" new; "Closed formats" (38, his "as it stood") byte for byte |
| A9 Identity 1.14: the recipe, "the tag hashed as its UTF-8 bytes", "A tag is a fixed string, never a reference to a layer", where a plain SHA-256 is used | 377 | the frame 79, "**Hashes.**", in "Encoding and conventions", before the tag list; Identity 414: "Identity's tag is `MOR/safety` (the recipe: the frame, §3, "Encoding and conventions"). A plain SHA-256, untagged, is used in Identity only in the Merkle tree of a home's log (RFC 9162, below)." | "Every tag the core uses begins with `MOR/` (the frame, §3)" not carried, the frame's 33 saying it; "Identity's are `MOR/act` and `MOR/safety`; the frame and each other part name their own" → "The frame and each part name their own tags."; "only where a part says so" → "only where the frame or a part says so" (see "Flaws found", 3) |
| A9 Identity 1.15: `MOR/act` | 377 | the frame 81: "The frame's tags are `MOR/act`, `MOR/inside`, `MOR/mmr-leaf` and `MOR/mmr-node`." | the flaw the note settles with A9 |
| A9 Identity 1.16: "a signature a format carries inside a payload signs what that format says" | 388 | the frame 75, a bullet of "Formats", word for word; Identity 425 keeps "An act's signature always signs the 32-byte act id (the frame, §3)." | "(the frame, §3)" new on Identity's sentence |
| A9 the frame 135 | 136 | 167 | "(`tagged_hash` as Identity, §3, defines it)" → "(`tagged_hash` as §3, "Encoding and conventions", defines it)" |
| A9 Identity 1.21: `hash = bstr .size 32` | 439 | 454, byte for byte | none: the codemeister's to say |
| **11. A8** the six §2s | 313, 943, 1054, 1341, 1617, 2000 | the frame 53 ("A word in bold is defined where it first appears; no word the frame or a part defines is defined again.", the reading's words, after "Written here once, for every part."); 350, 958, 1069, 1356, 1632, 2016 | each §2: "The words in bold this part uses are defined here[, …] (the frame, §3, "Encoding and conventions")", keeping what it reads ("here or in the frame"; "here, in the frame or in Identity's part"; "here, in the frame or in the parts before") |

Counts moved by the three: 0 rules, 0 tasks, 0 fields, 0 kinds, 0 MUST, 0 MUST NOT, 0 SHOULD; 2 MAY from Identity to the frame (A10), the total unchanged.

## The contested items

| Item | Line before | Line after | What, and the citations touched |
| --- | --- | --- | --- |
| **C1** Envelopes' rule 7 | 1209 | Envelopes 1224: "Rule 7 is not written: it is the frame's rule 7 (the frame, §3)."; the frame 201, "**Rule 7. A public act carries the key that opens it.**", word for word | a new subsection of the frame's §3, "Public and private" (199), after "Chains"; 1 MUST from Envelopes to the frame |
| C1 Envelopes' rule 10 | 1225 | Envelopes 1240: "Rule 10 is not written: it is the frame's rule 8 (the frame, §3)."; the frame 203, "**Rule 8. A private act counts only once opened.**" | "(the frame, §3)" → "(§3)"; 1 MUST NOT from Envelopes to the frame |
| C1 the content key | 1059 | the frame 109, "**Content key**", before "Locked bytes", whole; Envelopes 1074: "The content key is the frame's (the frame, §3, "The act"); a new one for every object is rule 9's." | "(rule 9)" → "(Envelopes, rule 9)"; rule 9 stays Envelopes', client conformance |
| C1 citations | 41; 145; 1081; 1084; 1187; 1227; 1465; 1613; 1848 | 41 ("(rules 7 and 8)"); 176 ("rule 3 or 7, or Envelopes, rule 5"); 1096 and 1099 ("the frame, rule 7", "the frame, rule 8"); 1202 (Envelopes' route to a text, "(the frame, rule 8)"); 1242 ("the frame, rule 7's test"); 1480 and 1864 (Money's and Agreements' routes to a text, "(the frame, rule 8)"); 1628 (Agreements reads "the frame for the shape of an act, `prev`, sequences and private acts (the frame, §3 and rules 4 and 8)", the Envelopes clause gone) | none left naming Envelopes' rule 7 or 10 |
| **C3** Envelopes' rule 25 | 1281 | 1296: "Rule 25 is not written: the frame, §7." | the frame's §7 (288 → 325) lost "(Envelopes, rule 25)"; the rule carried no obligation word |
| **C4** the frame's §2 | 27 | 27 | "(Envelopes, rule 30)" gone: the paragraph is the one place |
| C4 Identity's rule 9 | 661 | 676 | "A client MUST implement every layer that defines an act it acts on (the frame, §2)." → "What every client implements is the frame's (the frame, §2)."; the rest (an act of a layer, or a scheme, it does not implement: unchecked) kept; 1 MUST fewer |
| C4 Envelopes' rule 30 | 1293 | 1308 | "A client MUST NOT sign, pay or accept anything whose specification it does not implement (the frame, §2). It answers such an act **unchecked**" → "What a client never signs, pays or accepts is the frame's (the frame, §2). A client answers an act whose specification it does not implement **unchecked**"; the rest kept; 1 MUST NOT fewer |
| C4 Envelopes' rule 31 | 1295 | 1310: "**Rule 31. Adopted by opt-in.** Adoption is Development's (Development, rules 10 and 11)." | 1 MAY fewer: Development's rule 11 holds it |
| C4 Development | 1996; 2006; 2149; 2151 | 2012 ("(Envelopes, rule 30)", 31 gone); 2022 ("Adopted": "(rules 10 and 11; the frame, §2)"); 2165 (rule 10: "(the frame, §2)"); 2167 (rule 11: "(Envelopes, rule 31)" gone) | Text's rule 6 byte for byte, as he read it there |
| **C6** the frame's `for` | 170 | 207 | "(Agreements, rule 5.6.3)" gone after the MUST NOT; "a **mandate**" → "a mandate (Agreements, §2)" |
| C6 Agreements' 5.6.3 | 1907 | 1923 | "…, and MUST NOT later be counted as made for anyone else (the frame, §4)." → "…, as the frame says (the frame, §4)."; "a mandate (the frame, §4)" → "a mandate (§2)"; the rest, its answer, kept; 1 MUST NOT fewer |
| C6 Agreements' §2 | 1617; after 1629 | 1632 ("a mandate" gone from the words it calls the frame's); 1645, new: "**Mandate**: what looks like acting for a person: an agreement of its own, built by its cMIP (the frame, §4)." | "mandate", from "S1 is in" |
| C6 the header lines | 263 (`for`'s line); 1840 (A2); 2113 to 2115 (D1, D3, D5) | 300; 1856; 2129 to 2131, byte for byte | nothing moved: A2's thing is the agreement, Agreements'; the D lines' a cMIP, Development's; the frame's §7 says what a header is and points |

## The anchoring's other sentences

S1's list, each line before and after; what each says of an anchoring now points at the frame, §3 (his definition), and how an anchoring is named at Envelopes, §5 (task 11's owner).

| Line before | Line after | Before | After |
| --- | --- | --- | --- |
| 194 | 231 | "**As anchored**: given against the anchoring (task 11, §6) the Terms name" | "(§3; task 11, §6)" |
| 239 | 276 | "An anchoring is named by its Module and that Module's parameters; the anchoring cMIP, which answers task 11, is the one that Module works under (Development, rule 9). An act that names an anchoring is **anchored**: placed against what that Module reads, as the Module's specification says, through that task; what a Module under it accepts and produces is Envelopes' part." | "How an anchoring is named, and what a Module under it accepts and produces, is Envelopes' part (Envelopes, §5); the anchoring cMIP, which answers task 11, is the one the anchoring's Module works under (Development, rule 9). An act that names an anchoring is **anchored**, through that task." |
| 1670 (E6) | 1686 | "(the frame, §6; Envelopes, §5)" | "(Envelopes, §5)" |
| 1737 (`anchoring`) | 1753 | "(E6; Envelopes, task 11)" | "(the frame, §3; E6; Envelopes, task 11)" |
| 1925 (5.8.5) | 1941 | "the anchoring (the frame, §6; Envelopes, task 11)" | "(the frame, §3; Envelopes, task 11)" |
| 1957 (5.13.3) | 1973 | "An anchoring places an act against what its Module reads, not after another act:" | "An anchoring (the frame, §3) does not place an act after another act:" |
| 1983 (§6) | 1999 | "(the frame, §6; Envelopes, §5)" | "(Envelopes, §5)" |

Met and left as they stand, each a use and no definition, or the owner's own: the frame 210 and 237 (now 247, 274); Envelopes 1305, 1310, 1312 (now 1320, 1325, 1327: task 11's owner, which says how an anchoring is named and what a point is); Agreements 1613 ("the anchoring task (Envelopes, task 11)", now 1628), 1842 (A4, now 1858), 1984 (now 2000); Development 2000 (§2's list, now 2016, "an anchoring … the frame's (… §3 …)"). Task 11 keeps its number and row; the socket (key 9) and 5.8.5 stay Agreements'. His bullet (44) is byte for byte.

## The codemeister's two clauses (the lead's reading, to check)

| Line before | Line after | Before | After |
| --- | --- | --- | --- |
| 194 (the frame, §5, "Qualifiers") | 231 | "… Agreements, rule 5.8.5. **Relied on, set aside**: …" | "… Agreements, rule 5.8.5. Where an answer rests on the anchoring the Terms name, as anchored is its qualifier and takes the place of as shown; an answer never carries both. **Relied on, set aside**: …" |
| 1895 (Agreements, 5.5.3) | 1911 | "and answers **disputed** for whether the agreement is dissolved." | "and answers **disputed** for whether the agreement is dissolved, **as shown** (5.12.10)." |
| 1655 (Agreements, §2, "The answers") | 1671 | "Where one answer would carry two qualifiers, a second answer is given beside the first, each with its own." | "Where an answer rests on the anchoring the Terms name, as anchored takes the place of as shown, never beside it (the frame, §5); in any other case where one answer would carry two qualifiers, a second answer is given beside the first, each with its own." |

## What "S1 is in" hands to S2

- **The three things S1 left for S2** (its report, "Left for S2"): the anchoring's other sentences (above); `MOR/act` (with A9, above); what S1 met and left for S2's moves, each placed above (A8's six §2s, A9's lines, A10's subsection and its four pointers, C1's rules and the content key, C3's rule 25, C4's four places, C6's two, the codemeister's clause in 5.5.3).
- **"Mandate" in the frame, with C6**: defined in Agreements' §2; the frame names it plain and points (above).
- **"Pending" and "unknown"**: bold where Money defines the rail's four words (1379 → 1394), and nowhere else; "valid" and "invalid" stay plain there, bold in the frame's list of answers.
- S1's answer 11 ("yes, "(§4.1)" inside Text") is not among what the note hands to S2; Text's 952 still reads "(Text, §4.1)". See "What needs a choice", 7.

## Never given again

- Envelopes, rule 7: "Rule 7 is not written: it is the frame's rule 7 (the frame, §3)."
- Envelopes, rule 10: "Rule 10 is not written: it is the frame's rule 8 (the frame, §3)."
- Envelopes, rule 25: "Rule 25 is not written: the frame, §7."

Each number is never given again in Envelopes. The frame's rules 7 and 8 are its next numbers, after rule 6.

## Left for S3

Repeats noticed, by line after, none cut:

- Identity 412 ("Every map a format defines is closed. A key it does not list, a required key missing, or a value of another type … **not an act of that layer**") against the frame's "Closed formats" (38).
- Identity 425 ("An act's signature always signs the 32-byte act id") against the frame's 35 (the reading's R-cross 30).
- Identity 454 (`hash = bstr .size 32`) against the frame's conventions (70), as the reading has it: the codemeister's.
- Envelopes' rule 30 (1308): "is **not an act of that layer** wherever that specification is implemented" (the frame, §3 and §5), "no specification" (Development, §2 and rule 10) and "a later format is a new specification" (Development, rule 4), the reading's 1.12; and Envelopes' §2 "Unchecked" (1099), which says the "no specification" case a third time.
- Agreements' 5.6.3 (1923), "An act with no `for` is made in its signer's own name only", the frame's clause said again before the pointer.
- Envelopes' §5 (1327) "an anchoring is named by its Module and that Module's parameters", said again at Envelopes' §5 head (1320), Agreements' E6 (1686) and its §6 (1999).
- Identity's rule 9 (676), "A client that meets an act of a layer it does not implement … answers **unchecked**", beside the frame's "MUST NOT treat it as valid" (27).

## The guard

Rules are numbered rules (Agreements' its 5.n.m), counted by "**Rule n. " and "- **5.n.m**"; MUST apart from MUST NOT; by the method of S1's report, which gives 177 at 39e1d9f9…81e6.

| Chapter | Rules | MUST | MUST NOT | SHOULD | MAY | "Not written" lines | Stated costs | Included commentary |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| The frame | 6 → 8 | 13 → 14 | 9 → 10 | 0 → 0 | 5 → 7 | 1 → 1 | 0 → 0 | 1 → 1 |
| Identity | 49 → 49 | 20 → 19 | 10 → 10 | 14 → 14 | 14 → 12 | 6 → 6 | 3 → 3 | 2 → 2 |
| Text | 14 → 14 | 7 → 7 | 0 → 0 | 3 → 3 | 2 → 2 | 0 → 0 | 0 → 0 | 0 → 0 |
| Envelopes | 20 → 17 | 8 → 7 | 5 → 3 | 3 → 3 | 2 → 1 | 10 → 13 | 2 → 2 | 2 → 2 |
| Money | 17 → 17 | 1 → 1 | 1 → 1 | 2 → 2 | 7 → 7 | 0 → 0 | 3 → 3 | 2 → 2 |
| Agreements | 49 → 49 | 17 → 17 | 11 → 10 | 0 → 0 | 21 → 21 | 0 → 0 | 5 → 5 | 2 → 2 |
| Development | 22 → 22 | 5 → 5 | 1 → 1 | 0 → 0 | 11 → 11 | 10 → 10 | 0 → 0 | 2 → 2 |
| **In all** | **177 → 176** | **71 → 70** | **37 → 35** | **22 → 22** | **62 → 61** | **27 → 30** | **13 → 13** | **11 → 11** |

Where each count moved, line by line:

- **Rules.** The frame +2 (its rules 7 and 8, C1); Envelopes −3 (rules 7 and 10, C1, written in the frame; rule 25, C3, not written). In all −1, C3's, the one the note names.
- **MUST.** The frame +1 (rule 7, 201), Envelopes −1 (rule 7, 1209); Identity −1 (rule 9, 661: "A client MUST implement every layer that defines an act it acts on", which stands in the frame, 27). In all −1, C4's.
- **MUST NOT.** The frame +1 (rule 8, 203), Envelopes −1 (rule 10, 1225); Envelopes −1 (rule 30, 1293: "A client MUST NOT sign, pay or accept anything whose specification it does not implement", in the frame, 27); Agreements −1 (5.6.3, 1907: "MUST NOT later be counted as made for anyone else", in the frame, 170 → 207). In all −2, C4's and C6's.
- **MAY.** The frame +2, Identity −2 (A10: 412 and 416 → the frame 101 and 105); Envelopes −1 (rule 31, 1295: "A client MAY fetch a specification it lacks by its fingerprint", which Development's rule 11 holds, 2151 → 2167). In all −1, C4's.
- **Not written.** Envelopes' three, above.

## The marks remaining

Two, unchanged: the shorter proof (Identity, §6, now 942, "(to check: the codemeister's to write)"), and A4's referral (the frame, §7, now 323, "(to check: no chapter's field found: the MOR lead's)").

## For the codemeister

- `core/vectors/agreements-new/invalid.json:116` and `:121` cite "Envelopes rule 10": its words are now the frame's rule 8.
- `core/vectors/verdicts.json` cites "Envelopes rule 30" ten times (9680 to 18272): rule 30 still answers unchecked under a specification the client lacks; the MUST NOT it said first is now the frame's §2 alone.
- Identity's CDDL line `hash = bstr .size 32` (454) is kept for your word on whether Identity's CDDL needs it to parse alone (A9).
- No code cites "Written for people", the hashes or the tags by their MIR place; `core/vectors/README.md:28` names the forms by their labels only. Nothing in `core/` was touched.

## Flaws found

None in what a rule decides. Loose ends, none stopping a move:

1. **The anchoring, two senses** (his alone, set apart below). His definition (44) makes an anchoring "an act pointing to a record outside MOR". The rest of the text uses the word for what an act names: "the anchoring an act names" (274), "An act that names an anchoring is **anchored**" (276), "an anchoring is named by its Module and that Module's parameters" (Envelopes, 1327), "Anyone may anchor any act, and an act may be anchored on any number of Modules" (1327), the Terms' `anchoring` naming "the anchoring this agreement's acts are anchored to" (1753). Read with his words, the act that is anchored points to the record; what it names (a Module and its parameters) is where the record is read. The pass cut only what said again what an anchoring is; it did not reword these uses.
2. **Rule 25's "media and sealed containers".** The frame's §7 says a relay takes in "the act"; rule 25 said "the acts, media and sealed containers lodged with it". Envelopes' §4.3 still says a relay carries a sealed container; media, carried by a bake, is lodged as a bake's bytes. Nothing that binds is lost, but the frame's words are narrower than the rule's were.
3. **"Only where the frame or a part says so."** Identity's sentence read "only where a part says so"; the frame itself names a plain SHA-256, the locked hash (§3, 122), so the sentence, moved to the frame, names the frame too.
4. **"Hashes" is a bold label in two places** (the frame 79, Identity 414), each a paragraph's label and no definition.
5. **The frame's rules out of their order on the page.** Rules 7 and 8 stand in §3 ("Public and private"), before rule 6 in §4: each takes the frame's next number, as the note says, and nothing is renumbered.
6. **"The short form"** (the frame, 101, moved from Identity) names a form no sentence calls short; it was so in Identity.

## What needs a choice

For the MOR lead, one batch, each with a lean and its principle line (`docs/lead/principles.md` applied first):

1. **Where the frame's rules 7 and 8 stand**: a subsection "Public and private" at the end of §3, after "Chains", so that the bullet of the same name (41) is their head. Lean: keep. Principle: "Are you creating rules for exceptions that are covered by logic?"
2. **Rule 25's wider words** (flaw 2). Lean: leave the frame's §7 as he read it; "media and sealed containers" are Envelopes' things, which its §4.3 and §4.8 already say a relay carries. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
3. **The pointers' wordings**: Identity's one line for A10; "Identity's tag is `MOR/safety` (the recipe: …)"; the six §2s' "The words in bold this part uses are defined …"; Envelopes' "The content key is the frame's …; a new one for every object is rule 9's."; Identity's rule 9 and Envelopes' rule 30 opening "What every client implements is the frame's" and "What a client never signs, pays or accepts is the frame's"; 5.6.3's "as the frame says". Lean: keep, each from the sentence it replaces. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
4. **The frame's two new "Formats" bullets and its "Hashes" paragraph** (A9): placed in "Encoding and conventions" rather than beside the Fingerprint bullet (33) or "Closed formats" (38), so that his and the lead's bullets there stay byte for byte. Lean: keep. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
5. **The mandate's definition in Agreements' §2**, among "The acts", after "Signature of an agreement", in the frame's words. Lean: keep. Principle: "Are you creating rules for exceptions that are covered by logic?"
6. **The codemeister's second clause in Agreements' §2**: the sentence on two qualifiers now opens with the exception, "as anchored takes the place of as shown, never beside it", and keeps the second answer "in any other case". Lean: keep. Principle: "Agreed. Whatever the verifier can do alone is always best."
7. **S1's answer 11** ("(§4.1)" inside Text, 952): not handed to S2 by the note's "For S2". Lean: S3 or S4 makes it, as a wording, or the lead names the session. Principle: "Are you creating rules for exceptions that are covered by logic?"
8. **The header lines under C6**: nothing moved, A2 being defined where the agreement is, though `for` itself is the frame's field. Lean: keep; the frame's §7 points (300). Principle: "Yes, it is the purpose I think. It’s “I need to know this to decide” so “what is needed in order to decide must have the human translation of the bytes”"

The listers' 63 questions: those on A10, A9, A8, C1, C3, C4 and C6 are answered by the note as placed above; none bearing on S2 is left open but those listed here.

**His alone, set apart, no lean:** the anchoring's two senses (flaw 1). His definition, quoted from the ledger (17 December, 08:17–08:20): "**Anchoring**: an act pointing to a record outside MOR, to state that the act existed at that point in time. Time is defined by that record, never by MOR." ("Yes, much better"). The text elsewhere calls an anchoring what an act names. Whether those uses are reworded, and how, is a question of his words.

## The check

By script (in the scribe's scratch, not the repository), on MIR.md against S1's file, after the last edit of it; each line pass or fail. The citation check, the text check and the hashes were run by two more scripts, the same way:

```
pass | A10: "Written for people" a subsection of the frame §3, after "Encoding and conventions", before "The act"
pass | A10: no "Written for people" subsection left in Identity; its one line there
pass | A10: the two MAY of the subsection now in the frame
pass | A10/A9: the four pointers name the frame, none names Identity for hashes or forms
pass | A9: the tagged_hash recipe stands once, in the frame
pass | A9: `MOR/act` in the frame's list of its tags, and not listed as Identity's
pass | A9: the closed map's three clauses in the frame, not in Identity
pass | A9: the payload signature in the frame, not in Identity
pass | A9: the frame no longer points at Identity for tagged_hash
pass | A9: Identity's CDDL `hash = bstr .size 32` kept (the codemeister's)
pass | A8: the bold convention once, in the frame's "Encoding and conventions"
pass | A8: each of the six §2 keeps what it reads, pointing at the frame
pass | C1: the frame's rules 7 and 8, word for word as Envelopes' 7 and 10 (citation "(§3)")
pass | C1: Envelopes' 7 and 10 not written, each pointing at the frame
pass | C1: rule 9 stays Envelopes', client conformance
pass | C1: the content key defined once, in the frame
pass | C1: no citation of Envelopes' rule 7 or 10 left
pass | C3: Envelopes' rule 25 not written, pointing at the frame, §7
pass | C4: one "MUST implement every layer" in the MIR, the frame's
pass | C4: one "MUST NOT sign, pay or accept" in the MIR, the frame's
pass | C4: one MAY of adoption, Development's rule 11; Envelopes' rule 31 points there
pass | C4: Text's rule 6 byte for byte
pass | C6: the MUST NOT on an act with no `for` once, in the frame; 5.6.3 points
pass | C6: the mandate defined once, in Agreements' §2
pass | anchoring: his bullet byte for byte, directly after Knot
pass | anchoring: no other sentence defines it ("An anchoring is", "places an act against", "placed against")
pass | anchoring: no citation of the frame, §6 for an anchoring
pass | codemeister: 5.5.3's disputed carries as shown
pass | codemeister: as anchored takes the place of as shown, once in the frame's §5, Agreements' §2 agreeing
pass | S1's handover: pending and unknown bold where Money defines them, nowhere else
pass | his wordings of 14 and 17 December byte for byte (13 lines and sentences)
pass | Agreements' warning paragraph at its head byte for byte
pass | rules 177 -> 176: the frame 6 -> 8 (C1), Envelopes 20 -> 17 (C1, C3), the rest unchanged
pass | MUST 71 -> 70, MUST NOT 37 -> 35, SHOULD 22 -> 22, MAY 62 -> 61: each fall a repeat (C4, C6)
pass | no line ends in a space; no tab
pass | "time" only in his bullet (line 44)
pass | forbidden words 0: clock, MICS, MIP, collective, succession, xtype, void, "disputed by", judge, `envelope`
pass | marks "(to check: ...)": the same two as before
pass | only docs/mir/ touched: docs/mir/MIR-companion.md, docs/mir/MIR.md, docs/mir/report.md
pass | every citation "X, rule n" and "the frame's rule n" names a rule written or "not written" in X; every "X, §n, "name"" names a heading or label X holds
pass | the whole text canonical by text::check, after the edits
```

His wordings checked byte for byte: the frame's Fingerprint, Act id, How an act is signed, Closed formats, Format, Specification, Type, Knot, Anchoring, Hint and Held bullets; Envelopes' rule 16; the three sentences on `for`; "Such a rule holds only in a client that is not compromised; the bytes cannot tell." The paragraph that holds that last sentence lost only "(Envelopes, rule 30)" (C4).

Bold words whose count changed: "as shown" 14 → 15 (5.5.3, an answer bolded at its use, as elsewhere); "Hashes" 1 → 2 (a label, flaw 4); "pending" and "unknown" 0 → 1 (Money); the rule headings that moved. "Content key" and "mandate" stand bold once each, as before, each in its new place.

The diff, line before → line after (MIR.md), each tied to its item:

```
27 -> 27 | C4: the frame's §2
41 -> 41 | C1: Public and private bullet
(new) 52-53 | A8: the bold convention
(new) 74-75 | A9: two Formats bullets
75 -> 79-105 | A9: Hashes, the tag list with MOR/act; A10: Written for people
(new) 109 | C1: Content key
136 -> 167 | A9: tagged_hash pointer
145 -> 176 | C1: Every act's opening
(new) 199-204 | C1: Public and private, rules 7 and 8
170 -> 207 | C6: for, mandate
194 -> 231 | anchoring; the codemeister's clause
239 -> 276 | anchoring
249 -> 286 | A10: One template
288 -> 325 | C3: the three verbs
313 -> 350 | A8: Identity §2
375 -> 412 | A9: closed map
377 -> 414 | A9: Identity's Hashes
388 -> 425 | A9: payload signature
394-416 -> 431 | A10: Identity's one line
661 -> 676 | C4: Identity rule 9
736 -> 751 | A10: A home's address
943 -> 958 | A8: Text §2
962 -> 977 | A10, A9: Text's pointer
1054 -> 1069 | A8: Envelopes §2
1059 -> 1074 | C1: content key
1081 -> 1096 | C1: Invalid
1084 -> 1099 | C1: Unchecked
1095 -> 1110 | A10, A9: Envelopes' pointer
1187 -> 1202 | C1: route to a text
1209 -> 1224 | C1: rule 7
1225 -> 1240 | C1: rule 10
1227 -> 1242 | C1: rule 11's citation
1281 -> 1296 | C3: rule 25
1293 -> 1308 | C4: rule 30
1295 -> 1310 | C4: rule 31
1341 -> 1356 | A8: Money §2
1379 -> 1394 | S1's handover: pending, unknown
1383 -> 1398 | A10, A9: Money's pointer
1465 -> 1480 | C1: Money's route to a text
1613 -> 1628 | C1: Agreements §1
1617 -> 1632 | A8; C6: Agreements §2
(new) 1645 | C6: Mandate
1655 -> 1671 | the codemeister's clause: Agreements' answers
1670 -> 1686 | anchoring: E6
1737 -> 1753 | anchoring: `anchoring`
1848 -> 1864 | C1: Agreements' route to a text
1895 -> 1911 | the codemeister's clause: 5.5.3
1907 -> 1923 | C6: 5.6.3
1925 -> 1941 | anchoring: 5.8.5
1957 -> 1973 | anchoring: 5.13.3
1983 -> 1999 | anchoring: §6
1996 -> 2012 | C4: Development §1
2000 -> 2016 | A8: Development §2
2006 -> 2022 | C4: Adopted
2027 -> 2043 | A10, A9: Development's pointer
2149 -> 2165 | C4: Development rule 10
2151 -> 2167 | C4: Development rule 11
```

## The counts

The whole MIR: 325,926 bytes, 2,217 lines, 58,974 words before; 326,346 bytes, 2,233 lines, 59,052 words after (`wc`). The companion: 454,189 bytes, 2,166 lines, 79,751 words before; 465,814 bytes, 2,208 lines, 81,738 words after (its section 16 added).

| Chapter | Words before | Words after | Bytes before | Bytes after |
| --- | --- | --- | --- | --- |
| The frame | 7,995 | 8,639 | 43,610 | 47,105 |
| Identity | 12,871 | 12,422 | 72,719 | 70,289 |
| Text | 2,324 | 2,316 | 13,144 | 13,104 |
| Envelopes | 5,839 | 5,718 | 32,061 | 31,384 |
| Money | 6,515 | 6,508 | 35,644 | 35,614 |
| Agreements | 16,920 | 16,954 | 92,734 | 92,918 |
| Development | 6,518 | 6,503 | 36,014 | 35,932 |

Words by chapter are counted by splitting on white space; bytes by cutting the file at each part's heading line (`## Identity` and the others), so a chapter's bytes here differ by a few from S1's cuts of rule 26.

## The hashes

Computed last, after every other edit of `MIR.md`, by a scratch crate calling `Spec::mir_file_hash`, which gives M7's `17906107…d783` on the file at f7ab4273 and S1's `16f925a1…2f5b` on S1's:

- Tagged, by `Spec::mir_file_hash`: `01c28c02d3b5934821ec2758cf2a9938222b9bcfab9f5ea61e08eed0219728a7` (before: `16f925a13680fb7689660d1f83ddd6a09ddcf6ed82c6a4a9fe1b2a0056832f5b`).
- Plain sha256 of `docs/mir/MIR.md`: `eb18dae5453929d0c53fa5e5883b27f0972848e1d2c1ca2e0b25c028ed38b7b9` (before: `39e1d9f95dc55e0d82b28257477c78b70b5319a97b1a308dc655769cd1c681e6`).
