# Item 7, the shape of an act: the list (L7, list only; nothing moves)

*The scribe's session L7 (Fable 5.1), 14 December 2026, for the MOR lead, and through it for Nobody, allegedly. A list and a sort: nothing in it is a decision, nothing in the MIR moves, no wording for any answer is proposed, nothing is renumbered. Branch `claude/eager-faraday-hzdaz9`, from main as it stood when the session opened: 4ebd3e80, one merge past 6d8fb874 that touched `Cargo.lock` and `Cargo.toml` only, so `docs/mir/` is byte for byte as at 6d8fb874. `docs/mir/MIR.md` sha256 `c021da232a053c86be3df3d83363bc9c935d1ba3c5b698d1bfcee0a988352a45`; `MIR-companion.md` `7034704783513f5254c538086a40f318823599296da54a93b2a7ff68cfdfa346`; `report.md` `025c1d40b78ebddb5c551814a7e4f701860fb7df7ce784ef7e3e783d8cdb3880`; none touched. Every line number below is `MIR.md`'s on main at that commit. The code is read on `claude/verifier-3` at c625dd77 and on main at 4ebd3e80; the codemeister's sheet on `claude/pensive-rubin-rociwo` at e1cf8c41. All three were reachable.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December, 16:59).

His warning, quoted (the ledger, ""Not to be used bare", bigger in the prompts", 28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP" This session edits nothing, Agreements included; it reads Agreements only where a line of it cites Envelopes, §3, a rule of Envelopes, or Identity, §3.

His words for this session (the ledger, "His own redraft of the MIR's first section", 14 December, 18:25): "Right, even a text act is shaped that way" And his test for the core, the MIR's §1: "Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no cMIP or Module may be able to break."

The brief is the MOR lead's: item 7 of `docs/lead/notes/2026-12-14-his-read-of-the-merged-mir.md` ("The shape of an act moves into the frame"), its words "The session first lists, and stops". The head of this file (in plain words, the columns' sizes, the answers whose words might change, what needs a choice) was written last, in stage 4, and stands below.

## In plain words

Every act in MOR has one shape: an outside a relay can read, a locked inside, a signature, an act id computed one way, encoded one way. Today that shape is written in Envelopes' chapter, and the encoding's conventions in Identity's, because those chapters were drafted first; the frame cites them. He said the shape is the frame's: "even a text act is shaped that way". Before anything moves, the lead asked for a sorted list.

This file sorts every unit of Envelopes' chapter (108) and of Identity's §3 (29) into three columns. **A, the frame's** (33 units): the CDDL of the act, its outside and its inside, the `object`, `ref` and `signature` lines, the note on the unused key 7, "How it fits together" (the lock, the two commitments, the act id), the order of checks on every act, rules 1, 2, 3, 13 and 20 with their paragraphs, the running summary, the three definitions of 956, the salt, the hint line; and Identity's encoding, strict decoding, CDDL conventions and act id. **B, the chapter's own** (66): sealing and the delivery of keys, the bake and media, relays, the tasks, the types' formats, and Identity's keys, schemes and shared parts. **C, not clear** (38), each with its reason: public and private (rules 7, 9, 10: A by the test, "stays" by the brief), chains (D7, rules 14 to 16), the repeats the move exposes (rules 4, 5, 6, 30, line 1151, the closed map at 266), the answers' bullets that mix A and B sentences, the tags list, "Written for people", and the units of Identity's §3 that restate the shape.

One answer's words would have to change. Bytes outside the shape are answered "not an Envelopes act" on four lines. Once the shape is the frame's, those words name a layer whose format the bytes no longer fail, and the frame's own word, "not an act of that layer", needs a layer's name that such bytes do not give; the frame's list of answers is closed. The true words would have to be other words, or a new case: his. This file proposes none. The words stay where Envelopes speaks of its own types.

Everything in A is shown to apply to a Text act by Text's own lines, and to an act of Money and of Identity. Thirty-five lines of `MIR.md` cite what would move (42 if Identity's conventions move too), and 75 lines in 21 files of the code at c625dd77. Nothing moved: `MIR.md`, the companion and the report are byte for byte as on main.

One note on the ground: the branch was opened on main at 4ebd3e80, one merge past the 6d8fb874 the brief names; the difference is `Cargo.lock` and `Cargo.toml` only, and the three files of `docs/mir/` are identical at both.

## The three columns' sizes

| Column | Envelopes' chapter | Identity's §3 | In all |
| --- | --- | --- | --- |
| A, the frame's | 23 | 10 | **33** |
| B, the chapter's own | 59 | 7 | **66** |
| C, not clear | 26 | 12 | **38** |
| Units | 108 | 29 | 137 |

Envelopes' rules in A: **1, 2, 3, 13, 20**. In B: 11, 12, 21 to 27, 29. In C: 4 to 10, 14 to 16, 30, 31.

## The answers whose words might change

One: the words said of bytes outside the shape, "not an Envelopes act", on 4 lines of `MIR.md` (982, first sentence; 1153; 1155; 1157). The finding is in stage 2, "The answer's words". No other answer's words change.

## What needs a choice

For the MOR lead, one batch, each with a lean and the principle line it rests on; where no line of `docs/lead/principles.md` decides it, the line it fails on is named. His alone are set apart below, with no lean.

1. **Identity's conventions (A19 to A28).** The test puts the encoding, strict decoding, the CDDL conventions and the act id's formula in A; they stand in Identity by the frame's own bullet "How an act is written" (36), the lead's wording of R1's item 10, to check, which says "the encoding's conventions are written once, in Identity's part". Move them, or keep them in Identity with the frame citing them? Lean: keep them this pass, the shape moving first and alone (the sweep note's order), and list them as A so the frame lister of the sweep sees them; moving them adds no rule and mends fourteen citations. Principle: "Yes, the core documents should only state the bare minimum." (the ledger, "Ready to truly write"); the sentence stays stated once either way.
2. **The shape block's place.** §3, after the bullets, or §4, before `for`? Lean: §3, after the bullets: §3 is "The act", and the common fields follow it in his order. Principle, his: "First flesh out the layers, then define the act, it’s common fields(4)…" (the ledger, "His own redraft", 18:04).
3. **The frame's numbering of moved rules.** The frame numbers no rule today. Lean: "the frame, rule n", from 1, in the order moved (Envelopes' 1, 2, 3, 13, 20 become the frame's 1 to 5), Envelopes' numbers named where they fall. No principle line decides it; the brief's guard does ("moved rules keep their numbers as numbers never given again there, and take the frame's own numbering").
4. **Public and private: rules 7, 9, 10 and the content key (C4, C16, C18, C19).** A by the test, "stays in Envelopes" by the brief's list; "the lock and the commitments" move by the same list. Lean: they stay this pass, the frame's bullet "Public and private" keeping its pointer "(Envelopes, rules 7 and 10)", and the sweep's eighth reader takes them. No principle line decides it: two lines of the brief pull apart, and the lead wrote both.
5. **Rule 20, references (A18).** A by the test, beyond the brief's own list of what moves. Lean: move it with the shape, into §4 as `refs`: the frame's §7 already defines the reference by pointing at it, and `refs` are knots on every act (Agreements, 1630). Principle, his: "Knots is a MOR wide concept, but in agreement Rely is a good place to discuss their importance." (the ledger, "Agreements gets an introduction", 27 November).
6. **Chains (C5, C10, C20 to C23).** Lean: the definitions of chain and predecessor (960, first two sentences) and rule 14 to the frame, since the frame's bullet Fork and §5 use both words undefined; rules 15 and 16 and line 1044 stay for the sweep. Principle: the same line of his on knots; it does not name chains, so it decides only the direction.
7. **The repeats the move exposes (C2, C12, C13, C14, C15, C25, C27).** Lean: nothing cut this pass; each listed to the sweep's repeats question, with what each place says that the other does not. Principle: the brief's guard ("the counts of rules and of MUST and the like are the same in total"); no line of his decides it.
8. **Rule 8 (C17).** Identity's for Identity's acts (rule 17 says it), Envelopes' for the encryption key, the frame's in its last sentence. Lean: stays whole for the sweep. No principle line decides it.
9. **Rules 30 and 31 (C25, C26).** Lean: stay for the sweep, whose frame lister carries client conformance across chapters as a second brief. No principle line decides it.
10. **The tags and the vectors (C9, C24, C28).** Lean: `MOR/inside`, `MOR/mmr-leaf` and `MOR/mmr-node` become the frame's, listed in the shape block, Identity's "each other part names its own" (274) counting the frame; the running summary's vectors stay in Envelopes' set, the frame's §9 pointing at them. No principle line decides it.
11. **"Envelopes' shape" at 319, 562 and 1353 (C37).** Mend as citations by content, the mover's words to check? Lean: yes. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps...": these three are not his words, so the mover's.
12. **Envelopes' purpose sentence (C1).** Lean: the mover redrafts it to the fewest words, cutting what moved, and lists the clauses cut, to check. Principle: "Yes, the core documents should only state the bare minimum."
13. **"Written for people", the schemes, the hashes, the closed map, `hash`, "No line" (C27 to C38, C11).** Lean: not this pass; the sweep's frame lister and Identity lister. No principle line decides it.
14. **The envelope's definition (C3).** Lean: stays where R1's item 4 put it. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..." (his 18:17: "Remove or move").

**His alone, set apart, no lean:**

- **The words of the answer for bytes outside the shape**, today "not an Envelopes act" (982, 1153, 1155, 1157), once the shape is the frame's: a new word, or a case of "not an act of that layer" said with no layer's name, is a change to the closed list of answers (the frame, §5). The lead's note names one possibility; this file proposes none.
- **Nothing else the test could not sort** was found to be his: every unit is in A, B or C, and C is the lead's to read, by the brief.


## How the sort was made

Three columns, the lead's, with the test the brief gives:

- **A. The frame's**: the shape every act has (the outside's and the inside's fields common to every layer, the signature, how the act id is computed, the lock and the commitments, the one shape and what puts bytes outside it) or a convention every format uses (CDDL, deterministic CBOR, closed maps, strict decoding, text fields). The test: would the rule or line read the same if the act were a Text act or an act of Money? If yes, A.
- **B. The chapter's own**: for a unit of Envelopes' chapter, what an act of Envelopes adds or decides (public and private, sealing and the delivery of keys, the bake and media, routes of delivery, the inbox, anchoring, its tasks, its own types' formats); for a unit of Identity's §3, what is Identity's own (its keys and schemes, its types' shared parts, how its acts use the shape). B is written "B" for Envelopes' units and "B (Identity's)" for Identity's.
- **C. Not clear**, with the reason: A in one sentence and B in the next; a unit the frame already states in other words; a unit whose ownership turns on a word nobody has defined; a unit the frame's by the test but whose bytes are Envelopes' key numbers or tags; a unit the test puts in A and the lead's brief lists among what stays.

A unit is one definition, one format line or CDDL block, one rule with its own paragraph, one unnumbered paragraph of §4, one task row, one open item. The unnumbered paragraphs of §4 are units too, since several hold format statements. The head of Envelopes' chapter and its §1 are inventoried, because the move rewrites the sentence that says what Envelopes is. Nothing is sorted by force: where the test will not decide, the unit is C.

## Stage 1. The inventory

### Envelopes' chapter (lines 939 to 1295)

**The head and §1, Purpose.**

| # | Line | First words | What it is |
| --- | --- | --- | --- |
| E0 | 941 | "*Layer 2. In this part a bare § names one of its own sections; … Rules keep draft 12's numbers; a number whose rule is not written is named where it falls." | the part's head |
| E1 | 945 | "Envelopes is the shape every act is written in (the frame, §3): the outside a relay reads and the locked inside; how an inside is locked, …" | §1, first paragraph: what the part defines, and its two tasks |
| E2 | 947 | "Envelopes reads Identity for signers, keys and bindings, for the encoding and the conventions of every format (Identity, §3), …" | §1, second paragraph: what it reads, by what it is checked, `for` (one MAY) |

**§2, Definitions.**

| # | Line | First words | What it is |
| --- | --- | --- | --- |
| D0 | 951 | "A word in bold is defined where it first appears, here, in the frame or in the parts before; …" | the convention of every part's §2 |
| D1 | 953 | "**The act's two parts.** Every act has an outside, a locked inside and a signature (the frame, §3)." | the group's heading sentence |
| D2 | 955 | "**Envelope**: the actual packet of bytes; Envelopes is the layer." | definition (placed by R1, item 4) |
| D3 | 956 | "**Locked bytes**: the inside, encoded and locked with a content key. The outside commits to them by their hash, the **locked hash**, and to the unlocked inside by the **inside commitment**, …" | three definitions in one line |
| D4 | 957 | "**Content key**: the key that locks one inside or one media object; a new one for every object (rule 9)." | definition |
| D5 | 958 | "**Salt**: 16 bytes of the inside, unpredictable to anyone without the signer's secrets, …" | definition |
| D6 | 959 | "A hint, here, is a text field of the inside (the frame, §3)." | the part's reading of the frame's word (R1, item 12) |
| D7 | 960 | "**Chain**: the acts on one object, each naming in `objects` the chain and the act it follows in it, that act being its **predecessor** in the chain. A chain is named by its root act. …" | two definitions, and who defines a chain's rules |
| D8 | 964 | "**Encryption key**: a public key an identity publishes, in an act of this part (type 4), …" | definition |
| D9 | 965 | "**Bare key**: a key of the same scheme that no identity publishes, …" | definition |
| D10 | 966 | "**Key delivery**: an act of this part (type 1) that says which key opens which act or media object. …" | definition |
| D11 | 967 | "**Sealed container**: a wrapper, not an act, that carries a private act and its content key to its recipients, … A **capsule** is …" | two definitions |
| D12 | 968 | "**Going public**: making a private act or media public by a public key delivery that names it." | definition |
| D13 | 972 | "**Work**: what a media object holds, taken whole as plaintext, … Its **work hash** is `tagged_hash("MOR/work", plaintext)`, …" | two definitions |
| D14 | 973 | "**Media object**: bytes stored locked under a content key of their own, and described by a bake." | definition |
| D15 | 974 | "**Bake**: the act of this part (type 0) that locks and stores a media object and says one thing: … A **bare bake** is …" | two definitions |
| D16 | 975 | "**Media type**: the cMIP a bake names in its field 0, which answers task 5, …" | definition |
| D17 | 977 | "**Relays.** A relay, an uploader and the three verbs are the frame's (§7); a home and the routes, an inbox among them, are Identity's (§2); a keeper is a relay in a role Agreements' part gives … A relay is named by its operator's identity, …" | the group's paragraph: pointers and one statement |
| D18 | 979 | "**The answers.** Envelopes answers in the frame's words and no other (the frame, §5). Of what each is said here:" | the answers' heading |
| D19 | 981 | "**Invalid**: an act that fails a check its own bytes fix: its locked bytes do not hash to the locked hash, or its opened inside does not match the inside commitment (rule 3); …" | the answer's cases |
| D20 | 982 | "**Not an Envelopes act**: bytes that do not decode as deterministic CBOR in the shape of §3 (an unlisted key, outside or inside, among them) or that nest deeper than the encoding allows (rules 1 and 2; Identity, §3); and bytes claiming a type of this part that fall outside its formats: …" | the answer's cases, and the same test for every layer |
| D21 | 983 | "**Unchecked**: the verifier lacks what a rule needs: the specification an act names, which it does not implement (rule 30); a scheme it does not implement (rule 4; …); a private act's key, …" | the answer's cases |
| D22 | 984 | "**Valid**: an act in this part's shape and formats that passes the rules this part applies to it, Text's and Identity's (the frame, §2)." | the answer |
| D23 | 985 | "**Not valid**: an act of this part whose route reaches no text (§3, "The route to a text"; the frame, §4)." | the answer |
| D24 | 986 | "**Fork**: two acts naming the same predecessor in the same chain (rule 15); and, of the encryption key's chain, two acts naming one predecessor, …" | the answer's two cases |
| D25 | 987 | "**Shown**: of an act of this part that carries `for`, naming the agreement (the frame, §2 and §4)." | the answer |
| D26 | 988 | "**As shown**: every answer about which act of a chain is latest, or whether anything came after, is given as shown (the frame, §5, rule 1)." | the qualifier |
| D27 | 990 | "What a client shows of a bake whose size does not match its media (rule 22), or of a key delivery whose key does not open what it names (rule 11), is the client's showing, and no answer of a verifier: …" | a closing paragraph |

**§3, The data each act carries.** The CDDL blocks are lines 998 to 1034 (the act), 1060 to 1071 (the bake), 1079 to 1096 (the encryption key and the key delivery) and 1102 to 1110 (the sealed container).

| # | Line | First words | What it is |
| --- | --- | --- | --- |
| F0 | 994 | "Encoding, formats, hashes and "Written for people" are written once, in Identity's part (Identity, §3; the frame, §3). The tags of this part are `MOR/inside`, `MOR/work`, `MOR/mmr-leaf`, `MOR/mmr-node` and `MOR/sealed/wrap`; … written here `ENVELOPES` …" | §3's opening: the pointer, the tags, the specification's name |
| F1 | 996–999 | "#### The act" and "act = [ outside, locked: bstr, signature ]" | the heading and the act's triple |
| F1b | 1001–1009 | "outside = { ? 0 => hash, ; signer … ? 1 => hash, ; binding … 2 => hash, ; inside commitment … 3 => hash, ; locked hash … 4 => bstr .size 24, ; nonce … ? 5 => bstr .size 32, ; content key … ? 6 => [+ hash] ; to …}" | the outside: seven field lines |
| F1c | 1011–1025 | "inside = { 0 => hash, ; spec … 1 => uint, ; type … ? 2 => [* hash], ; prev … ? 3 => [+ object], ; objects … 4 => { * any => any }, ; payload … ? 5 => uint, ; position … ? 6 => hash, ; running summary … ? 8 => [+ ref], ; refs … ? 9 => tstr, ; hint … 10 => bstr .size 16, ; salt … ? 11 => hash ; for …}" | the inside: eleven field lines, key 7 absent |
| F1d | 1027 | "object = [ chain: hash, predecessor: hash ]" | an entry of `objects` |
| F1e | 1029–1031 | "ref = hash / [ act: hash, signer: hash ] / [ address: tstr, ? hash ]" | the three forms of a reference |
| F1f | 1033 | "signature = [ scheme: 1 / 2 / 3 / hash, key: bstr, sig: bstr ]   ; scheme as Identity defines it (Identity, §3)" | the signature |
| F2 | 1036 | "Inside key 7 is not written, and never reused (the companion, 7.2). The two array forms of `ref` are told apart by their first item: …" | two conventions of the shape |
| F3 | 1038–1042 | "**How it fits together.** 1. The inside is encoded in deterministic CBOR, then locked with the content key using XChaCha20-Poly1305 and the nonce, … 2. The outside commits to both: … 3. The act id is `tagged_hash("MOR/act", outside)` (Identity, §3). The signature signs the act id and is not part of it (the frame, §3): …" | the lock, the two commitments, the act id, the signature apart |
| F4 | 1044 | "Each `objects` entry names its chain, so two entries with the same chain are a merge of two branches of it, and two entries with different chains are one act touching two objects." | how `objects` entries read |
| F5 | 1046–1056 | "#### Types defined by Envelopes", the table (types 0, 1, 4), "Types 2, 3 and 5 are not defined, and no such number is reused.", "On a list of acts an act of Envelopes is written `Envelopes, ` …" | the type table and its two sentences |
| F6 | 1058–1073 | "#### Bake (type 0)", "media = { 0 => hash, ; the media type … 9 => hash ; text … }", "A bake is an everyday act of its signer (Identity, §2), and a public act. …" | the bake's format and paragraph |
| F7 | 1075–1098 | "#### Encryption key (type 4) and key delivery (type 1)", "**The scheme.** An encryption key, and a bare key, is `[scheme, key]`, in the form Identity defines for keys and in the same number space (Identity, §3): founding number 4 is X-Wing, …", "enc-key = …", "encryption-key-payload = { … }", "key-delivery-payload = { … }", "An encryption key is an everyday act of the identity it is for, …" | two formats, the scheme, their paragraph |
| F8 | 1100–1116 | "#### Sealed container", "sealed = [ to: [* hash], locked-act: bstr ]", "locked-act-content = …", "capsule = …", "contents = …", the five numbered steps "**Recipients.** … **Locking.** … **No signature.** … **Opening.** … **Addressing (rule 11).**" | the container's format and its five steps |
| F9 | 1118–1127 | "#### The running summary", "**The summary of n acts.** `S(n)`, the summary of a sequence's first `n` acts, is the root of a Merkle mountain range over their act ids, in order: …", the four bullets, "**Which summary an act carries.** The act at position `p` of a sequence carries `S(p − 1)`: …" | the summary's recipe, its tags, which summary an act carries, where its vectors are |
| F10 | 1129–1145 | "#### The header lines", "Every act of Envelopes but an encryption key carries header lines (the frame, §7); …", the table V1 to V5, "**The route to a text** (the frame, §4, C4). …", "**Line C5.** …", "**No line**, beyond the frame's list: the nonce, the salt, the locked hash and the inside commitment, the content key, a bake's locked-bytes hash and its fetch hints, …" | the part's header lines, route, C5, no line |

**§4, The validity rules.** Rules keep draft 12's numbers; 17, 18, 19, 28 and 32 are "not written" and named where they fall. The 27 rules written are 1 to 16, 20 to 27, 29, 30 and 31.

| # | Line | First words | What it is |
| --- | --- | --- | --- |
| P4.1a | 1151 | "Every act names, inside, the specification that defines its type, by fingerprint, and a type number within it (the frame, §3). Every tag used by MOR begins with `MOR/` (the frame, §3)." | §4.1's first paragraph |
| P4.1b | 1153 | "A verifier checks the rules below in the order the bytes allow: the outside, then the locked bytes against the locked hash, then the inside once unlocked, against the inside commitment, then the inside's shape and its text. Bytes that fail rule 1 or 2 are not an Envelopes act; …" | the order of checks on every act, and what each failure is called |
| R1 | 1155 | "**Rule 1. One shape, in deterministic CBOR.** An act MUST decode as deterministic CBOR in the shape §3 gives ("The act"), the encoding and its conventions being Identity's (Identity, §3). Bytes with a key the shape does not list, outside or inside, are **not an Envelopes act** (the frame, §3)." | rule (1 MUST) |
| R2 | 1157 | "**Rule 2. No deeper than 128 levels.** In an encoded act, and in an encoded inside, no data item is nested more than 128 levels below the outermost item, … Bytes that nest deeper are **not an Envelopes act**, for every verifier." | rule |
| R3 | 1159 | "**Rule 3. The lock and the commitments match.** The locked bytes MUST hash to the locked hash. Whoever unlocks the inside MUST check it against the inside commitment; an inside that does not match makes the act **invalid**." | rule (2 MUST) |
| R4 | 1161 | "**Rule 4. The signature scheme.** An act's signature and scheme are checked as Identity says (the frame, §3; Identity, §3 and rule 9): a scheme the verifier does not implement makes the act **unchecked**, never valid." | rule |
| R5 | 1163 | "**Rule 5. Canonical text.** Every text field MUST be canonical text (Text, rule 1): every CBOR text string in the inside, map keys included, at any depth, whatever specification the act names. An act with one that is not is **invalid**." | rule (1 MUST) |
| R6 | 1165 | "**Rule 6. Hints never decide.** A hint MUST NOT be used for any validity decision (the frame, §3): the inside's hint, and a bake's fetch hints (field 6), among them." | rule (1 MUST NOT) |
| R7 | 1169 | "**Rule 7. A public act carries the key that opens it.** A public act's content key sits on its outside (key 5), and MUST open its inside; one whose key does not is **invalid**. …" | rule (1 MUST) |
| R8 | 1171 | "**Rule 8. Identity acts are public.** Every act of Identity, and every encryption key (type 4), MUST be a public act, save a private link (Identity, rule 17): one that is private is **invalid**. They go through the same lock as every act, with their key attached, so that every act has one shape." | rule (1 MUST) |
| R9 | 1173 | "**Rule 9. A new key for every object.** *Client conformance.* A content key MUST NOT be reused for two objects. No verifier checks it, and no answer reads it." | rule (1 MUST NOT) |
| P4.3a | 1177 | "A private act carries no key on its outside. Its key reaches each recipient in a sealed container: …" | §4.3's opening |
| P4.3b | 1179 | "**The encryption key.** An identity that is to receive private content publishes an encryption key (type 4); its acts form their own chain, …" | paragraph |
| P4.3c | 1181 | "**The key delivery.** A key delivery (type 1) names the act whose content key it carries, or the bake whose media key it carries, and the key itself. …" | paragraph |
| P4.3d | 1183 | "**The sealed container.** A private act reaches its recipients inside a sealed container, with its content key (§3). Nothing on the container's outside is signed, …" | paragraph |
| R10 | 1185 | "**Rule 10. A private act counts only once opened.** Rules about an act's inside can be checked only by those who hold its key. A verifier MUST NOT treat a private act as valid for anything that depends on its inside unless it has opened and checked it; until then every such answer is **unchecked** (the frame, §3)." | rule (1 MUST NOT) |
| R11 | 1187 | "**Rule 11. A private act reaches its recipients with its key.** A private act MUST reach its recipients in a sealed container that carries its content key, or have its content key delivered by a key delivery that does. …" | rule (3 MUST) |
| C4.3 | 1189 | "*Included commentary. A recipient cannot be added to a sealed container, nor a capsule moved to another: …* *Stated cost:* a recipient may show what it was given to anyone: …" | commentary and a stated cost |
| R12 | 1191 | "**Rule 12. A container that fails delivers nothing.** A sealed container MUST follow the format of §3. … a client MUST NOT treat its inner act as delivered, …" | rule (1 MUST, 1 MUST NOT) |
| P4.3e | 1193 | "**Going public later.** The signer, or anyone holding the key, publishes a public key delivery addressed to no one, with the key on its outside: …" | paragraph |
| P4.4a | 1197 | "Every everyday act (Identity, §2) carries, inside, its position in the signer's sequence and the running summary of that sequence before it (§3, "The running summary")." | §4.4's opening |
| P4.4b | 1199–1200 | "- **Single lines.** Within a sequence, every act names at most one predecessor in `prev`. …" and "- **Position.** The first act of a sequence (empty `prev`) has position 1; …" | two bullets |
| R13 | 1202 | "**Rule 13. Position and summary.** An everyday act MUST carry a position and a running summary consistent with the line before it (the empty summary for the first act of a sequence), and `prev` (empty for the first act of a sequence), with at most one entry. An everyday act that carries no `prev` is **invalid**; …" | rule (1 MUST) |
| P4.4c | 1204 | "Position and summary are not checked act by act, and nor is their absence: … They are checked when a line is rebuilt (Identity, §4.6, kept ancestry): …" | paragraph |
| R14 | 1208 | "**Rule 14. Chains.** An act that belongs to an object's chain names, in `objects`, that chain and the act it follows in it: one entry normally, several where branches of one chain merge …" | rule |
| R15 | 1210 | "**Rule 15. Forks.** Two valid acts naming the same predecessor in the same chain are a **fork**, provable from their signatures and insides (the frame, §3). Whether a fork is normal or a conflict, and what resolves it, is defined by the part that defines the object." | rule |
| R16 | 1212 | "**Rule 16. Order.** A chain's order records when acts were added to it, never when the things they refer to were created. Every "before" in the core is read inside one named chain, by reference to a specific act (the frame, §3)." | rule |
| N17 | 1216 | "Rules 17, 18 and 19 are not written (the companion, 7.2)." | numbers named where they fall |
| R20 | 1218 | "**Rule 20. References.** An act names other acts, or web resources, in `refs` (the frame, §7), meaning only "look at this": a reference is no entry of any chain, and no part reads what it means beyond that. A web reference MAY carry the hash of what was there …" | rule (1 MAY) |
| P4.6a | 1220 | "**A reference may name the act's signer.** A reference to an act MAY carry, beside the act id, the identity hash of the act's signer (§3, `ref`). A reader uses it only to know where to look: …" | paragraph (1 MAY) |
| P4.6b | 1222 | "*Client conformance.* When the act referenced is public, the client that writes the reference MUST hold that act and MUST name its signer. When the act referenced is private, naming its signer is the writer's choice. A web reference names no signer." | paragraph (2 MUST) |
| P4.7a | 1226 | "Nothing forces propagation; delivery is the signer's interest (Identity, rule 12). Clients SHOULD deliver an act that concerns a counterparty to that counterparty's inbox route where one is declared …" | paragraph (1 SHOULD) |
| P4.7b | 1228 | "Whether a relay accepts deliveries, from whom, at what price and for how long, and whether it passes acts on to other relays, is the relays' own business, not the core's; …" | paragraph |
| C4.7 | 1230 | "*Included commentary. Content is found per identity and per route: …*" | commentary |
| P4.8a | 1234 | "A bake is a neutral carrier: it says only that its uploader lodged these bytes, and never claims the work. …" | §4.8's opening |
| R21 | 1236 | "**Rule 21. Check the media against the work hash.** A client MUST check unlocked media against the work hash before treating what it unlocked as the work, …" | rule (1 MUST) |
| R22 | 1238 | "**Rule 22. A size that does not match is shown.** A bake whose size (field 3) is not the size of the unlocked media is shown so by the client that unlocks it. …" | rule |
| R23 | 1240 | "**Rule 23. Money sent to a bare bake is its uploader's.** Said through the fields Money has: …" | rule |
| C4.8 | 1242 | "*Included commentary. Whoever uploads a bake, someone else's work included, receives the payments sent to that bake; …*" | commentary |
| P4.8b | 1244 | "**Parts, streams and live media.** Segmentation, chunk fingerprints, streaming and live media are defined by the media type the bake names (field 0, task 5); …" | paragraph |
| R24 | 1248 | "**Rule 24. A bake is never withdrawn.** A bake is never withdrawn by the protocol: that its uploader lodged these bytes stays true. …" | rule |
| R25 | 1252 | "**Rule 25. Untrusted by default.** A relay takes in the acts, media and sealed containers lodged with it, relays them and lets clients fetch them (the frame, §7). Nothing a relay says is trusted unless it is signed." | rule |
| R26 | 1254 | "**Rule 26. Operated by identities.** A relay's statements are signed by its operator's identity; a relay is named by its operator's identity and has none of its own (Identity, §4.4). …" | rule |
| R27 | 1256 | "**Rule 27. What relays check.** A relay SHOULD check an act's signature and that its locked bytes match the locked hash; it cannot, and need not, read a private act. A relay holding a copy of an act whose signature it could not verify SHOULD replace it … (§3, "How it fits together", step 3)." | rule (2 SHOULD) |
| N28 | 1258 | "Rule 28 is not written: a relay's statement of the acts it holds is no act of the core, …" | a number named where it falls |
| R29 | 1260 | "**Rule 29. Storage and delivery policy.** What a relay keeps, whose deliveries it accepts, for how long and at what price is the relay's own, not the core's." | rule |
| R30 | 1264 | "**Rule 30. Nothing under a specification the client lacks.** A client MUST NOT sign, pay or accept anything whose specification it does not implement (the frame, §2). It answers such an act **unchecked**, naming the specification. An act whose type its specification does not define, or whose payload is not in the format that specification gives for the type, is **not an act of that layer** wherever that specification is implemented (the frame, §3 and §5); …" | rule (1 MUST NOT) |
| R31 | 1266 | "**Rule 31. Adopted by opt-in.** A client MAY fetch a specification it lacks by its fingerprint, show it to the user, and adopt it by opt-in (Development, rule 11)." | rule (1 MAY) |
| N32 | 1268 | "Rule 32 is not written: that a text is shown as plain text whatever its text format, … is Text's (Text, rules 3 and 4; the frame, §5, rule 4)." | a number named where it falls |
| S4.12 | 1272 | "*Stated cost:* a thief holding the signing key can publish a new encryption key, and every private delivery until the owner rotates goes to the thief; …" | §4.12, a stated cost |

**§5, The tasks handed to cMIPs, and §6, Open technical parameters.**

| # | Line | First words | What it is |
| --- | --- | --- | --- |
| T0 | 1276 | "Envelopes' tasks are 5 and 11 of the one numbering (the frame, §6). Task 5 is asked through a socket: a bake's field 0, …" | §5's opening |
| T5 | 1280 | "| 5 | Media interpretation (Bake, field 0) | What do these bytes show or play? | …" | task row |
| T11 | 1281 | "| 11 | Anchoring (through the anchoring an act names: its Module's field 5) | Did this act exist by this point? | …" | task row |
| TA | 1283 | "**Anchoring.** The anchoring cMIP fills task 11; what an act is anchored on is a Module under it, the anchoring Module. …" | paragraph |
| O0 | 1287 | "The values these rules depend on and this part does not fix." | §6's opening |
| O1 | 1289 | "**The specification an act of Envelopes names** (`ENVELOPES`, §3): this chapter's name, computed from its own text …" | open item |
| O2 | 1290 | "**`XWING`** (§3): the SHA-256 of the X-Wing draft's revision 11 as released, …" | open item |
| O3 | 1291 | "**The running-summary test vectors** (§3): `S(0)` to `S(11)` and a three-act sequence, given with this part's conformance vectors; …" | open item |
| O4 | 1292 | "**The bake's field 9, `text`** (§3): the scribe's number." | open item |
| O5 | 1293 | "**How a client finds the key deliveries and sealed containers addressed to it**, and how a home or relay is queried: transport's, which is not specified … The core fixes only what a client checks of what it finds: the act, the sealed container and the key delivery, in the formats of §3." | open item |
| O6 | 1294 | "**Length bounds**: none beyond the formats' and the encoding's depth (rule 2); homes and relays set their own." | open item |

Envelopes' units: 3 + 28 + 16 + 50 + 4 + 7 = **108**.

### Identity's §3 (lines 245 to 360)

Every unit from "Encoding and conventions" to "Shared parts" is inventoried, so that the lead sees the whole of §3 read; the conventions of writing are I0 to I11, the rest is Identity's own and sorted so. The CDDL blocks are lines 337 to 340 and 344 to 357.

| # | Line | First words | What it is |
| --- | --- | --- | --- |
| I0 | 249 | "Written here once, for every part (the frame, §3)." | the section's opening sentence |
| I1 | 251–260 | "**Encoding.** Every act, and every structure the core hashes or signs, is encoded in deterministic CBOR: RFC 8949's core deterministic encoding (section 4.2.1), which is:" and its eight items, "1. Every integer, length and tag number is in the shortest form that holds it. … 6. No data item is nested more than 128 levels below the outermost one (Envelopes, rule 2): … 8. A simple value is written in one byte where it can be …" | the encoding |
| I2 | 262 | "A verifier MUST reject bytes that are not in this encoding. Tags and simple values are allowed by the encoding and carried as they are, … no format of the core allows a tag, a float or a simple value other than `true`, `false` and `null` where it does not write `any`." | strict decoding (1 MUST) |
| I3 | 264 | "**Formats.** Formats are written in CDDL (RFC 8610), with these conventions, which every part follows:" | the formats' opening |
| I4 | 266 | "- Every map a format defines is closed. Its keys are the small unsigned integers it lists. A key it does not list, a key that is not an unsigned integer, a required key missing, or a value of another type than the one written puts the act outside its format: it is **not an act of that layer** (the frame, §3 and §5). Duplicate keys never reach this point: the encoding refuses them." | closed maps |
| I5 | 267 | "- `? n => x` is optional: absent, the field is not given. It is never written as `null` unless the format writes `/ null`. Where a format says a value is written as absent (a route's kind 0), writing it puts the act outside the format." | optional fields |
| I6 | 268 | "- `uint` is an unsigned integer (major type 0), from 0 to 2^64 − 1; … `bstr` is a byte string; `bstr .size n` …; `hash` is `bstr .size 32`. `tstr` is a text string, and every `tstr` is canonical text (the frame, §3), address hints included. `true` is the value true alone. `any` is any data item the encoding allows." | the types |
| I7 | 269 | "- A map written `{ * any => any }` (an act's payload in the envelope) takes any keys at the encoding's level; the format of the act's type closes it." | the payload's convention |
| I8 | 270 | "- `[ a, b ]` is an array of exactly those items, in that order, a trailing `? c` being one item more or none; `[+ x]` is an array of one or more `x`; `[* x]` of zero or more." | arrays |
| I9 | 272 | "The core sets no length bound beyond these; homes and relays set their own." | length bounds |
| I10 | 274 | "**Hashes.** Every hash is SHA-256, 32 bytes. A tagged hash is computed as in BIP-340: `tagged_hash(tag, x) = SHA-256(SHA-256(tag) \|\| SHA-256(tag) \|\| x)`, … Every tag the core uses begins with `MOR/` (the frame, §3); Identity's are `MOR/act` and `MOR/safety`; each other part names its own. … A plain SHA-256, untagged, is used only where a part says so: in Identity, the Merkle tree of a home's log …" | hashes and tags |
| I11 | 276 | "**The act id.** It is `tagged_hash("MOR/act", outside)`, where `outside` is the encoded outside of the act, which commits to its locked inside (Envelopes, §3). The signature is not part of it (the frame, §3)." | the act id's computation |
| I12 | 278–287 | "**Signature schemes.** A scheme is a founding number, or the fingerprint of a signature-scheme specification …", the table of schemes 1, 2, 3 and `hash`, "In a signature, a signing key or a chain-key commitment, the scheme is written as the unsigned integer 1, 2 or 3, or as a 32-byte fingerprint; … An act's signature always signs the 32-byte act id; a signature a format carries inside a payload signs what that format says. SLH-DSA signatures are … A verifier that does not implement a scheme answers **unchecked** for the act, never valid (rule 9). …" | the schemes |
| I13 | 289 | "**Chain key commitment.** A chain key is committed as `tagged_hash("MOR/safety", scheme \|\| key)`, …" | Identity's commitment |
| I14 | 291 | "**The specification an act names.** Every act names, inside, the specification that defines its type (the frame, §3). For the acts below it is written `IDENTITY`: …" | the specification's name |
| W1 | 295 | "**The form.** An object a person copies is written in bech32m (BIP-350), in small letters: …" | "Written for people": the form |
| W2 | 297–305 | "**The labels**, one per kind of thing hashed, never per meaning:" and the table `mid`, `mact`, `mkey`, `mspec`, `mwork` | the labels |
| W3 | 307 | "**A reader refuses, saying why:** a checksum that does not hold; …" | the reader's refusals |
| W4 | 309 | "**No form for any secret.** No label writes a private key, a seed or a content key: …" | no form for a secret |
| W5 | 311 | "**Where an identity lives.** The where-it-lives form is the short form followed by `?r=` and an address hint, … hints never decide (the frame, §3). A reader MAY look there first; …" | the where-it-lives form (1 MAY) |
| W6 | 313 | "**Bare hexadecimal stays accepted** for a 32-byte hash: 64 characters, …" | hexadecimal |
| W7 | 315 | "**A kind a cMIP defines** MAY write its own objects in the same form under a label of its own, …" | a cMIP's labels (1 MAY) |
| V1 | 319 | "Every act is an act in Envelopes' shape: an outside (`signer`, `binding`, commitments, and for a public act its content key), a locked inside (`spec`, `type`, `prev`, `objects`, payload, position, summary, `refs`, hint, salt, `for`), and a signature (Envelopes, §3). Below, `signer` and `binding` are outside fields; `prev`, `objects` and payload are inside fields." | "The envelope": the shape restated, and Identity's reading note |
| V2 | 321 | "Every act of Identity is a public act, except a private link (rule 17)." | Identity's acts public |
| V3 | 323 | "The genesis and a rotation carry neither `binding` nor `prev`: they belong to the identity chain, not to a sequence. Their position is the one in their payload … an inside position or running summary (inside keys 5 and 6) on an identity-chain act is not read, and nor are its `refs`, hint and outside `to`. …" | how the chain's acts use the shape |
| V4 | 325–335 | "**What an Identity act names in `objects`.** Where this part says an act names another in `objects`, the act carries the entry `[ chain, named ]`, …", the table of five rows, "For the acts of the first four rows, one entry is enough, … two acts of this part naming one act so are a fork of that chain as Envelopes reads it (Envelopes, rule 15), …" | Identity's `objects` entries |
| V5 | 337–340 | "hash   = bstr .size 32" and "scheme = 1 / 2 / 3 / hash" | two CDDL lines |
| S1 | 342–357 | "#### Shared parts" and "signing-key = …", "chain-key-commit = …", "home = …", "home-rule = …", "audit = …", "declaration = …", "protocol-id = …" | Identity's shared formats |
| S2 | 359 | "How an address hint and a null operator are read is in §4.4 ("A home's address")." | a pointer |

Identity's units: 15 + 7 + 5 + 2 = **29**. Units in all: **137**.

## Stage 2. The sort

Citations are written "line n (the words cited)"; the check reads each and confirms the words stand on that line. "Internal" means a line of Envelopes' own chapter that cites the unit. The companion's records (its §§5 to 13) keep the numbers of their day, as R1 left them; only its §2 ("Why each line of the frame is there") describes the frame as it stands and would follow a move. Code lines are on `claude/verifier-3` at c625dd77 unless marked "main"; where a code comment cites a rule by a draft's number and not the MIR's, it is marked "draft-era numbering".

### A. The frame's (33 units)

Where a unit would go is named, not written. The frame holds no CDDL and no numbered rules today (its §5 lists five numbered sentences on how any reader answers); so "the shape block" below names a new block in §3, after the bullets, which the lead may place elsewhere (§4, before `for`, is the other candidate). Moved rules take the frame's own numbering, which the frame does not have yet: the lead's to give.

**A1. F1, lines 996–999: the act's triple `act = [ outside, locked: bstr, signature ]`.** Reason: every act of every layer is this triple (Text, rule 14, line 882: "Besides what every act carries (Envelopes, §3)"; Money, line 1353: "an act in Envelopes' shape"; Identity, line 319: "Every act is an act in Envelopes' shape"). Would go: §3, the shape block, under the bullet Act. Citations of the shape (shared by A1 to A8): MIR 31 (Envelopes, §3), 34 (Envelopes, §3), 171 (Envelopes, §3), 185 (Envelopes, §3), 276 (Envelopes, §3), 319 (Envelopes, §3), 836 (Envelopes, §3), 882 (Envelopes, §3), 1308 (Envelopes, §3), 1353 (Envelopes, §3), 1371 (Envelopes, §3), 1581 (Envelopes, §3), 1626 (Envelopes, §3), 1688 (Envelopes, §3), 1710 (Envelopes, §3), 1749 (Envelopes, §3), 1807 (Envelopes, §3), 1959 (Envelopes, §3), 2092 (Envelopes, §3), 2098 (Envelopes, §3): twenty lines; and the words "Envelopes' shape" at 319 (in Envelopes' shape), 562 (in Envelopes' shape), 1353 (in Envelopes' shape); internal 982 (the shape of §3), 1155 (the shape §3 gives), 1293 (the formats of §3). The nine "Envelopes, §3" that point at Envelopes' own formats stay: 52 (the bake's field 9), 303 (`enc-key`), 305 (the work hash), 1581's second ("§3 and §4.5", the bake and its chain), 1959's second (the bake), 2056, 2058, 2066 (twice), 2179. Companion: §2, "§3 The act", lines 108 and 110 (would follow); the records at 902, 904, 906, 912, 1332, 1334, 1336, 1673, 1902 (keep their day). Code: `core/src/act.rs` (the whole file is the shape; its doc comments at 122, 445, 632), `core/examples/support/agreements_26_checker.rs:222` (quotes "Envelopes, §3, "The act", the inside's CDDL"), `core/vectors/agreements-26/valid.json:683`, `core/tests/act.rs:292` ("Envelopes, §3: an inside MAY carry `for` at key 11"), `core/vectors/open-act.json` (the ten cases), `core/vectors/sequence-three-acts.json`. Answer's words: none of its own; what its failure is called is rule 1's (A10). Rule number: none.

**A2. F1b, lines 1001–1009: the outside.** Reason: `signer`, `binding`, the inside commitment, the locked hash, the nonce, the content key and `to` are on every act's outside: Text names `signer`, `binding`, the content key and `to` (line 882); Identity names `signer`, `binding`, commitments, the content key (319) and the outside `to` (323); Money's acts carry them by the shape (1353). Would go: the shape block. Citations beyond A1's: the frame 41 (Envelopes, rules 7 and 10) for the content key's presence (rules 7 and 10 are C); the frame 131 (`signer`: C2's row, "outside, field 0"); the frame 159 (`to`, "No line"). Code: `core/src/act.rs` (`Outside`), `core/examples/gen_vectors.rs:485` ("an unknown key on the outside"; its comment says "invalid", the word of draft 12, which E1 changed). Answer's words: see A10. Rule number: none. Note: the comment on key 6 names key deliveries, an act of Envelopes, as its first example; the words are kept by the mover.

**A3. F1c, lines 1011–1025: the inside.** Reason: `spec`, `type`, `prev`, `objects`, payload, position, running summary, `refs`, hint, salt and `for` are the inside of every act: Text names all but salt and `objects` and forbids `objects` (882); Identity lists all eleven (319) and says which an identity-chain act does not read (323); Money's `for` is "at inside key 11" (1371); Agreements names `type` as "inside key 1" (1688) and `for` as "the inside's key 11" (1710, 1749, 1807). Would go: the shape block. Citations beyond A1's: the frame 50 and 171 (`for`, the frame's own field, "the inside's key 11 (Envelopes, §3)"); the frame 132 (C3's row: "inside, field 0, `spec`, and field 1, `type`"); 323 (inside keys 5 and 6); 1688 (Envelopes, §3, inside key 1); companion 1673 (inside key 8). Each field line's comment cites a rule: key 2 (rule 13: A), key 3 (rule 14: C), keys 5 and 6 (rule 13: A), key 8 (rule 20: A), key 9 (rule 6: C), key 11 (the frame, §4; Identity, §1). Code: `core/src/act.rs` (`Inside`), `core/vectors/agreements-26/valid.json:682–683, 873`, `core/vectors/agreements-26/reference-payloads.json:428`, `core/vectors/agreements-26/invalid.json:2234`. Answer's words: see A10. Rule number: none.

**A4. F1d, line 1027: `object = [ chain: hash, predecessor: hash ]`.** Reason: the entry's shape is parsed on every act that carries key 3, of whatever layer; Text reads it to refuse it (882: "A Text act carrying `objects` is **invalid**"); Identity writes its entries in this form (325–335). The shape of the entry is A; what a chain is, and its rules, is C (C5, C21 to C23). Would go: the shape block. Citations: 325 (`[ chain, named ]`), 1016 (rule 14). Code: `core/src/act.rs`. Answer's words: see A10. Rule number: none.

**A5. F1e, lines 1029–1031: the three forms of `ref`.** Reason: `refs` is a field of every act (Text 882 "optionally `refs`"; Agreements 1630 "It MAY carry `refs`"; Identity 323; the frame 138 defines the reference for every act of the four layers). Would go: the shape block; its meaning with rule 20 (A17). Citations: 1030 (rule 20), the frame 138 (Envelopes, rule 20), 1220 (§3, `ref`). Code: `core/src/act.rs` (`Ref`), `core/tests/refs_f272.rs`. Answer's words: no. Rule number: none.

**A6. F1f, line 1033: `signature = [ scheme: 1 / 2 / 3 / hash, key: bstr, sig: bstr ]`.** Reason: every act's signature has this form (Text 865 (the table row of type 0: "signing key"); Identity 565, step 4; the frame's bullet "How an act is signed"). Its values are Identity's ("scheme as Identity defines it (Identity, §3)", which stays). Would go: the shape block. Citations: the frame 35 (the signing bullet, no pointer to this line), 287 ("An act's signature always signs the 32-byte act id"). Code: `core/src/act.rs` (`Signature`), `core/vectors/signatures.json`. Answer's words: no. Rule number: none.

**A7. F2, line 1036: inside key 7 never reused; the two array forms of `ref` told apart by their first item.** Reason: a convention of the one shape, read the same on any act. Would go: the shape block, as the CDDL's note. Citations: the companion 7.2 (named in the line); none else. Code: `core/src/act.rs` (`Ref::from_value`). Answer's words: no. Rule number: none.

**A8. F3, lines 1038–1042: "How it fits together", steps 1 to 3.** Reason: the lock (XChaCha20-Poly1305, the nonce, no associated data), the two commitments (locked hash for the relay, inside commitment for the reader) and the act id (`tagged_hash("MOR/act", outside)`, the signature apart) are the same for a Text act, a Money act and an Identity act: Identity's "checks on every act" run exactly these steps (562, steps 2 and 3); Text's act is "public or private as any act is" (871). Step 3's clause "a relay's part is rule 27" points at a rule that stays (B). Would go: the shape block, after the CDDL; step 3 with the bullet Act id (A30). Citations: 276 (Envelopes, §3) and the frame 34 (Envelopes, §3), both for the act id; 1256 (§3, "How it fits together", step 3), rule 27's pointer, which would then point at the frame. Code: `core/src/act.rs` (`seal`, `open`, `id`), `core/src/lock.rs`, `core/vectors/lock.json`, `core/vectors/open-act.json`, `core/vectors/tagged-hash.json`. Answer's words: no. Rule number: none. Note: the tag `MOR/inside` (step 1's commitment, line 1004) is listed at line 994 among "the tags of this part"; it would be the frame's, and 994 loses one tag (F0 is C for this).

**A9. P4.1b, line 1153: the order of checks on every act.** Reason: "the outside, then the locked bytes against the locked hash, then the inside once unlocked, against the inside commitment, then the inside's shape and its text" is the order on every act, of whatever layer (Identity, 562, runs it as its checks on every act; the code's `open` runs it: `core/src/act.rs:711–721`). It names rules 1, 2, 3 (A), 5 and 7 (C) and 4 (C) and §2's "Invalid" (C). Would go: the shape block, after "How it fits together", or §5 (how any reader answers). Citations: none. Code: `core/src/act.rs:721–728` (`open`, "1. the locked bytes hash …"), `core/vectors/check.py:495` ("it does not open: Envelopes rules 1 to 5"), `core/examples/support/verdicts.rs:543` ("Envelopes rules 1 to 5"), `core/vectors/README.md:27` ("Envelopes rules 1 to 5"). Answer's words: **yes**: it says "Bytes that fail rule 1 or 2 are not an Envelopes act" (below, "The answer's words"). Rule number: none (a paragraph).

**A10. R1, line 1155: "One shape, in deterministic CBOR."** Reason: an act of any layer MUST decode in the one shape; Identity cites it as step 1 of its checks on every act (562). The rule says only the shape. Would go: §3, the bullet "How an act is written" ("in one shape"), as the frame's rule beside the shape block. Citations: MIR 562 (Envelopes, rule 1); internal 982 (rules 1 and 2), 1153 (rule 1 or 2). Code: `core/src/act.rs:445, 632`; `core/src/identity.rs:7`; `core/src/agreements_new/check.rs:126` (the rejection string "Envelopes rule 1"); `core/vectors/agreements_new_check.py:358, 360, 366, 384, 386`; `core/vectors/agreements-new/invalid.json:14, 19, 31, 36`; `core/examples/support/agreements_new.rs:554, 555`; `core/tests/agreements_new_vectors.rs:77`; `core/tests/act.rs:2` ("rules 1 and 4", draft-era numbering for its second); `core/examples/gen_vectors.rs:485, 497`; `core/vectors/README.md:27`; `core/vectors/check.py:495`; `core/examples/support/verdicts.rs:543`; `core/vectors/open-act.json` (result `shape`, three cases; `cbor`, one). Answer's words: **yes**: "**not an Envelopes act**". Rule number: 1 would be left never reused in Envelopes, named where it falls.

**A11. R2, line 1157: "No deeper than 128 levels."** Reason: the depth bound on an encoded act and an encoded inside is the encoding's, for every act; Identity's encoding item 6 cites it (258) and Identity's §6 and Text's §6 lean on it through the formats. Would go: §3, the bullet "How an act is written", or with the encoding (A22) if the encoding moves. Citations: MIR 258 (Envelopes, rule 2); internal 982 (rules 1 and 2), 1153 (rule 1 or 2), 1294 (rule 2). Code: `core/src/agreements_new/check.rs:125` ("Envelopes rule 2"); `core/vectors/agreements_new_check.py:358`; `core/src/cbor.rs:87, 115` ("rule 1a", draft-era numbering); `core/src/act.rs:641` ("rule 2, first half", draft-era numbering of today's rule 3) and 721 ("rules 2, 3 and 5", draft-era); `core/vectors/cbor.json` (the 128-level cases). Answer's words: **yes**: "**not an Envelopes act**, for every verifier". Rule number: 2 left never reused.

**A12. R3, line 1159: "The lock and the commitments match."** Reason: the locked hash and the inside commitment are checked the same on every act (Identity 563, step 2: "it opens the inside, which matches the inside commitment"; Text 888: a private act is checked once opened). Would go: §3, the bullet Act, or the shape block. Citations: internal 981 (rule 3), 1153 (rule 3, 5 or 7). Code: `core/src/agreements_new/check.rs:124` ("Envelopes rule 3"); `core/examples/support/agreements_new.rs:558, 562`; `core/vectors/agreements-new/invalid.json:48, 53, 65, 70`; `core/vectors/agreements_new_check.py:371, 378, 380`; `core/tests/agreements_new_vectors.rs:77`; `core/vectors/open-act.json` (results `locked_hash`, `unlock`, `inside_commitment`). Answer's words: no ("invalid" stays "invalid"). Rule number: 3 left never reused.

**A13. D3, line 956: locked bytes, the locked hash, the inside commitment.** Reason: three terms of every act's outside and inside; defined nowhere else; the frame's §3 uses "locked **inside**" (31) without them. Would go: §3, the bullet Act, or the shape block's comments. Citations: internal 981 (rule 3), 1041, 1159, 1256 (the words). Code: `core/src/act.rs` (`LockedHash`, `InsideCommitment`). Answer's words: no. Rule number: none.

**A14. D5, line 958: the salt.** Reason: inside key 10 is on every act, for every signer's secrets. Would go: the shape block, as key 10's comment, or a bullet. Citations: internal 1022. Code: `core/src/act.rs` (`salt`), `core/examples/gen_vectors.rs` (the salts drawn). Answer's words: no. Rule number: none.

**A15. D6, line 959: "A hint, here, is a text field of the inside (the frame, §3)."** Reason: it says which field of the shape is a hint; the word is the frame's (R1, item 12). Once the inside's CDDL is the frame's, key 9's comment says it there. Would go: the shape block (key 9's comment) or the bullet Hint. Citations: internal 1021 (rule 6); the frame 45 (Envelopes, rule 6) cites rule 6, which is C (C13). Code: none. Answer's words: no. Rule number: none.

**A16. P4.4a, P4.4b, R13, P4.4c, lines 1197–1204: sequences; "Position and summary".** Reason: every everyday act of every layer carries `prev`, a position and a running summary: Text's rule 14 names "the fields of the signer's line (`prev`, its position and its running summary: the frame, §3)" (882); the frame's bullet "The signer's line" (42) cites rule 13; Agreements' acts carry them "the next of all the signer's acts, a Text act included (Envelopes, rule 13)" (1630); Money's acts by the shape (1353). The sequence itself is Identity's definition (Identity, §2) and Identity's §4.6 rests on P4.4c; the rule reads the same for every layer. Would go: §3, the bullet "The signer's line", expanded into a block holding the two bullets and the rule. Citations: MIR 42 (Envelopes, rule 13), 1581 (rules 13 and 15), 1630 (Envelopes, rule 13); internal 981 (rule 13), 983 (rule 13), 1015 (rule 13), 1018 (rule 13), 1019 (rule 13); Text 855 (Envelopes, §4.4). Code: `core/src/agreements_new/check.rs:212, 215, 216` (the rejection string "Envelopes rule 13"); `core/examples/support/agreements_new.rs:578, 581`; `core/vectors/agreements-new/invalid.json:184, 189, 201, 206`; `core/vectors/agreements_new_check.py:405`; `core/examples/support/verdicts.rs:1382, 1407, 1416, 3382, 3383`; `core/vectors/verdicts.json:9663, 9713, 9730, 9893, 9910`; `core/tests/drafts_after_step_15.rs:8, 224`; `core/tests/agreements_new_vectors.rs:77`; `core/src/act.rs:746` ("rule 4", draft-era numbering of today's rule 13). Answer's words: no ("invalid", "unchecked" stay). Rule number: 13 left never reused.

**A17. F9, lines 1118–1127: the running summary.** Reason: `S(n)` is how inside key 6 of every everyday act is computed, one recipe for every layer; Identity's kept tip and §4.6 cite it (202, 666); Text carries it (882). Its tags `MOR/mmr-leaf` and `MOR/mmr-node` would be the frame's (F0 loses two tags: C9). Its last sentence points at "this part's conformance vectors (§6)" (O3: C). Would go: §3, with the signer's line (A16), as the block "The running summary"; the vectors' note to §9. Citations: MIR 185 (Envelopes, §3), 202 (Envelopes, §3, "The running summary"), 666 (Envelopes, §3, "The running summary"); internal 1197 (§3, "The running summary"), 1291 (§3). Code: `core/vectors/running-summary.json`, `core/vectors/sequence-three-acts.json`, `core/vectors/README.md:26`, `core/examples/support/verdicts.rs:1382` and `core/vectors/verdicts.json:9663` ("Envelopes rule 13, "The running summary""), `core/vectors/check.py` (the summary's recomputation). Answer's words: no. Rule number: none.

**A18. R20, P4.6a, P4.6b, lines 1218–1222: references.** Reason: `refs` is a field of every act of the four layers and of Identity's everyday acts; what a reference means ("look at this", no entry of any chain), its optional hash, its signer form and what a client writes in it read the same on a Text act (882: "the acts or web resources it responds to or mentions") and on a Money act; the frame's §7 already defines the reference by pointing here (138). Its last sentence names a bake as its example ("An act that names a bake, or any other act, in `refs` is never a bake of its own"), generalised by its own words. This is beyond the brief's own list of what moves (the format's fields and the rules that say only that); the test puts it in A, so it is listed here, and asked (stage 4, question 5). Would go: §4, The common fields, a new paragraph `refs`, which §7's definition would then point at. Citations: MIR 138 (Envelopes, rule 20), 1630 (Envelopes, rules 6 and 20), 2062 (Envelopes, rule 20); internal 1020 (rule 20), 1030 (rule 20). Companion 1106, 1673. Code: `core/examples/support/verdicts.rs:3393` and `core/vectors/verdicts.json:9928` ("Envelopes rule 20: an act whose reference names a wrong signer stays valid"); `core/tests/refs_f272.rs`. Answer's words: no ("stays valid"). Rule number: 20 left never reused.

**A19 to A27. I0 to I9 save I4 (C27), lines 249–272, nine units: the encoding and the conventions of every format.** Reason: deterministic CBOR (I1), strict decoding (I2), CDDL (I3), optional fields (I5), the types and canonical text in every `tstr` (I6), the payload's convention (I7), arrays (I8), no length bound (I9), and the sentence "Written here once, for every part" (I0) are conventions every format uses; Text (859, 880), Envelopes (947, 994, 1155), Money (1353), Agreements (1626) and Development (1959, 1990, 2032) all point at them as such. They are A by the test. They stand in Identity by the frame's own bullet "How an act is written" (36: "the encoding's conventions are written once, in Identity's part"), the lead's wording of R1, item 10, to check; moving them changes that bullet's words. So: A, and the first question of stage 4. Would go: §3, the bullet "How an act is written", expanded into a block "Encoding and formats"; or they stay, the frame citing them as today. Citations if they move: MIR 36 (written once, in Identity's part), 836 (Identity, §3), 859 (Identity, §3), 880 (Identity, §3, "Formats"), 947 (Identity, §3), 982 (Identity, §3), 994 (Identity, §3), 1155 (Identity, §3), 1157 (Identity, §3), 1353 (Identity, §3), 1626 (Identity, §3), 1959 (Identity, §3), 1990 (Identity, §3), 2032 (Identity, §3, "Formats"): fourteen lines; and I1's item 6 cites 258 (Envelopes, rule 2) (A11). The "Identity, §3" that point at Identity's own stay: 1033, 1077, 1127, 1161, 1228, 1543, 1600, 2058, and 1122 (`tagged_hash`, I10: C). Code: `core/src/cbor.rs:4`, `core/src/lib.rs:8`, `core/src/text.rs:154` ("Identity, "Encoding""), `core/vectors/README.md:22` ("Identity, Part three", draft-era), `core/vectors/agreements-new/README.md:7` ("Identity, "Encoding and conventions""), `core/vectors/cbor.json`, `core/vectors/canonical-text.json`. Answer's words: no (I2's "reject" is no answer word; I4, the closed map's "not an act of that layer", is C). Rule number: none (Identity's §3 numbers no rule). I2 carries one MUST.

**A28. I11, line 276: the act id's computation.** Reason: `tagged_hash("MOR/act", outside)`, the outside committing to the locked inside, the signature apart: the frame's bullet Act id (34) states it in words and cites Envelopes, §3; Envelopes' step 3 (1042) states the formula and cites Identity, §3; Identity's checks on every act compute it (564, step 3). One formula, three places, every act. The tag `MOR/act` is listed at 274 as Identity's (I10: C). Would go: §3, the bullet Act id. Citations: MIR 34 (Envelopes, §3), 1042 (Identity, §3); the frame's C1 row (130: "the act's own act id, computed from its outside"). Code: `core/src/act.rs` (`id`), `core/vectors/tagged-hash.json`, `core/vectors/check.py`. Answer's words: no. Rule number: none.

### B. The chapter's own (66 units)

Envelopes' (59):

- **E0** (941), the head: the chapter's own numbering note. Its sentence "a number whose rule is not written is named where it falls" already covers rules that move ("not written here: the frame's"); the guard of stage 4 rests on it.
- **E2** (947), what the part reads: the chapter's own; cites Identity, §3 (A19, if the conventions move: a mend).
- **D0** (951): every part's convention.
- **D8 to D12** (964–968): encryption key, bare key, key delivery, sealed container and capsule, going public: sealing and the delivery of keys.
- **D13 to D16** (972–975): work and work hash, media object, bake and bare bake, media type: the bake and media.
- **D17** (977), relays: pointers to the frame, Identity and Agreements, and rule 26's statement; routes of delivery. Whether §4.10's relay rules are the frame's §7's is the sweep's question, not the shape's.
- **D18** (979), the answers' heading; **D22** (984) Valid; **D23** (985) Not valid, the route to a text; **D25** (987) Shown; **D26** (988) As shown; **D27** (990), the client's showing: the part's own, as every part has them.
- **F5** (1046–1056), the types table; **F6** (1058–1073), the bake; **F7** (1075–1098), the encryption key and the key delivery, with the scheme (its number space is Identity's table, I12: a pointer that stays); **F8** (1100–1116), the sealed container: its step 4 says the inner act is "checked against its outside as any act is (rules 1 to 7)": a citation that would point at the frame for rules 1 to 3 and at Envelopes for 4 to 7 (a mend).
- **P4.3a to P4.3e** (1177–1193), **R11** (1187), **C4.3** (1189), **R12** (1191): private delivery, the container, the key delivery, going public.
- **N17** (1216) and **N32** (1268): numbers named where they fall; stay.
- **P4.7a, P4.7b, C4.7** (1226–1230): how acts reach people; the inbox; transport not specified.
- **P4.8a, R21, R22, R23, C4.8, P4.8b** (1234–1244): media, the work hash, the bare bake.
- **R24** (1248): a bake is never withdrawn.
- **R25, R26, R27, N28, R29** (1252–1260): relays. R27 cites "§3, "How it fits together", step 3" (A8): a mend, its pointer going to the frame.
- **S4.12** (1272): the stated cost of a stolen signing key.
- **T0, T5, T11, TA** (1276–1283): the two tasks and anchoring. (The sweep expects anchoring to be a restructure of its own; not this pass's.)
- **O0, O1, O2, O4** (1287–1292): §6's opening, `ENVELOPES`, `XWING`, the bake's field 9. **O5** (1293): transport; its last sentence names "the act, the sealed container and the key delivery, in the formats of §3": a mend for the act. **O6** (1294): length bounds; cites rule 2 (A11): a mend.

Identity's (7):

- **I13** (289), the chain key commitment and `MOR/safety`: Identity's.
- **I14** (291), the specification an Identity act names, `IDENTITY`: Identity's; its first sentence is the frame's Type bullet repeated, as every part's §3 repeats it (Text 859, Envelopes 994, Money 1353, Development 1990): the sweep's repeats question, not this pass's.
- **V2** (321): Identity's acts are public, save a private link: Identity's (rule 17 says it).
- **V3** (323): which fields of the shape the genesis and a rotation carry and which an identity-chain act does not read: Identity's use of the shape.
- **V4** (325–335): Identity's `objects` entries; its last sentence cites 335 (Envelopes, rule 15) (C22: a mend if rule 15 moves).
- **S1** (342–357), the shared parts, and **S2** (359): Identity's formats.

### C. Not clear (38 units), each with its reason

| # | Unit | Line | Reason |
| --- | --- | --- | --- |
| C1 | E1 | 945 | A in its first clauses ("Envelopes is the shape every act is written in … the outside a relay reads and the locked inside … the signer's line"), B in the rest. The chapter's purpose sentence: the move rewrites it, and the words are the mover's, to check, not this list's. |
| C2 | D1 | 953 | A by the test, and the frame already states it in other words: §3, the bullet Act (31), "Every act has an **outside**, … a locked **inside**, and a **signature**". A heading sentence that cites the frame; after the move it heads a group whose first bullets (D3, D5) are the frame's. |
| C3 | D2 | 955 | By the test A (a Text act's bytes are an envelope too); but it was placed here by R1's item 4 on his word of 18:17 ("Remove or move") as what "the envelope" means in Envelopes; "Envelopes is the layer" is the chapter's own. Moving it again is the lead's. |
| C4 | D4 | 957 | A in its first half (the content key locks "one inside": every act's lock), B in its second ("or one media object": the bake's). One definition for two things; and the frame's bullet "Public and private" (41) names the key without the term. |
| C5 | D7 | 960 | Ownership turns on whether chains are the shape's (inside key 3 is on every act's CDDL, and the frame's bullet Fork (44) and §5 use "predecessor" and "chain" undefined: two of the report's 33) or a mechanism only Identity, Envelopes and Money use (a Text act and an Agreements act MUST NOT carry `objects`: 882, 1630), so the test's "reads the same for a Text act" fails literally. The sweep's note expects a shared definition to be claimed by the frame and by its first user. His line stands beside it: "Knots is a MOR wide concept" (the ledger, "Agreements gets an introduction", 27 November). |
| C6 | D19 | 981 | A in the sentences on rule 3 (the lock and the commitments), rule 5 (canonical text), rule 7 (a public act's key) and rule 13 (`prev`); B in the sentences on rule 8 (a private Identity act or encryption key) and the encryption key's version; its last sentence ("Where a rule the verifier can apply shows an act invalid, that is the answer …") the frame's §5 Invalid and Text's rule 1 already state. |
| C7 | D20 | 982 | A in its first sentence (bytes outside the shape or too deep: rules 1 and 2), B in its second (bytes claiming a type of this part outside its formats), A in its third (the same test for every layer, which the frame's §5 "Not an act of that layer" already states). It carries the answer's words: see "The answer's words" below. |
| C8 | D21 | 983 | A in its sentences on rule 4 (the frame's signing bullet states it), rule 10 (a private act's key) and rule 13 (the line a position is checked against); B in its sentences on the key delivery; its first case, rule 30, is C (C25); its last sentence (an act naming a non-specification) is Development's and rule 30's. |
| C9 | F0 | 994 | A for two of its tags, `MOR/inside` (the commitment of every act, A8) and `MOR/mmr-leaf` and `MOR/mmr-node` (the running summary of every everyday act, A17), which would be the frame's; B for `MOR/work` and `MOR/sealed/wrap` and for `ENVELOPES`. Identity's "Hashes" (274) says "each other part names its own": the frame would name three. |
| C10 | F4 | 1044 | How two `objects` entries read (a merge; two objects): with chains (C5, C21). |
| C11 | F10 | 1145 | "No line" is B for the bake's, the key delivery's and the encryption key's fields; A for "the nonce, the salt, the locked hash and the inside commitment, the content key", five fields of the shape that take no line in any layer's act, which the frame's §7 "No line" (159) does not list (it lists `to`). |
| C12 | P4.1a | 1151 | The frame already states both sentences in other words: §3, the bullet Type (40: "Every act names, inside, its specification and its type within it") and the bullet Fingerprint (33: "every tag the core uses begins with `MOR/`"). Nothing of Envelopes' own; a pure repeat with citations; cutting it is the sweep's repeats question, since this pass cuts nothing. |
| C13 | R4 | 1161 | A by the test, and a repeat thrice: the frame's signing bullet (35: "A verifier that does not implement the scheme MUST NOT treat the act as valid: it answers **unchecked**"), Identity's §3 (287: "A verifier that does not implement a scheme answers **unchecked** for the act, never valid (rule 9)") and Identity's rule 9 (558). No obligation word, so cutting it would not change the counts; whether it becomes "Rule 4 is not written: the frame's" is the lead's. |
| C14 | R5 | 1163 | A by the test, and a repeat of Text, rule 1 (888: "Every text field of every act MUST be canonical text … **invalid**") with Text's §2 definition of a text field (842: "every CBOR text string anywhere in an act … as a map key, inside an array or a tag, whatever specification defines the field"); the frame's bullet "How an act is written" (36) already points at Text. Moving it would state Text's rule in the frame; cutting it drops one MUST (71 to 70), which the guard forbids this pass. |
| C15 | R6 | 1165 | A in its first clause, a repeat of the frame's bullet Hint (45: "MUST NOT be used for any validity decision (Envelopes, rule 6)"), B in its last ("a bake's fetch hints (field 6)"). One MUST NOT in each place today; the frame's bullet cites this rule for its own sentence. |
| C16 | R7 | 1169 | A by the test (a public Text act whose key does not open its inside is invalid; the frame's bullet "Public and private" (41) cites it), and the brief lists "public and private" among what stays in Envelopes. Two lines of the lead's pull apart ("the lock and the commitments" move; "public and private" stays): the lead's. |
| C17 | R8 | 1171 | Its first sentence is Identity's for Identity's acts (Identity, rule 17, 587, and 321 say it) and B for the encryption key (type 4); its last sentence ("They go through the same lock as every act, with their key attached, so that every act has one shape") is the frame's. |
| C18 | R9 | 1173 | A by the test for an inside's content key (every act's lock; a client-conformance rule), B for a media object's; one MUST NOT for both. As C4. |
| C19 | R10 | 1185 | A by the test (a private Text act counts only once opened: Text's rule 1 says so, 888, citing the frame), the frame's bullet "Public and private" (41) already states its first sentence; and the brief lists "public and private" among what stays. As C16. |
| C20 | D24 | 986 | A or C in its first case (a fork in a chain, rule 15: C22), B in its second (the encryption key's chain). |
| C21 | R14 | 1208 | Chains: with C5. What inside key 3 means on any act that carries it; the test fails for a Text act and an Agreements act, which may not carry it. |
| C22 | R15 | 1210 | Chains: with C5; and the frame's bullet Fork (44) already states "two acts naming the same predecessor, neither replacing the other … What a fork means for the acts of a layer, and what resolves it, is that layer's part", which is this rule's second sentence in other words. Cited by Identity 335 (Envelopes, rule 15), Money 1308 (rules 14 and 15), Agreements 1581 (rules 13 and 15). |
| C23 | R16 | 1212 | Chains: with C5; its second sentence ("Every "before" in the core is read inside one named chain, by reference to a specific act (the frame, §3)") is the frame's Knot bullet's kin and cites the frame; the frame's Knot (43) says the order knots give without naming a chain. |
| C24 | O3 | 1291 | A for what it states (the running summary's vectors are the frame's once the summary is, A17), but it says "given with this part's conformance vectors": whether the frame gets conformance vectors of its own in §9 or points at Envelopes' is a choice; the vectors' files do not move. |
| C25 | R30 | 1264 | A by the test (it reads the same for every layer and every cMIP), and the frame already states its first sentence word for word with its MUST NOT (§2, 27: "A client MUST NOT sign, pay or accept anything whose specification it does not implement (Envelopes, rule 30)") and its third (§3 Closed formats, 38; §5, 64); what stands only here (unchecked naming the specification; an act whose specification is no specification, with Development, §2 and rule 10; a later format is a new specification, unchecked never invalid, with Development, rule 4) is the frame's or Development's. Moving it doubles a MUST NOT in the frame unless §2's sentence becomes the pointer: the lead's. |
| C26 | R31 | 1266 | Neither the shape's nor Envelopes' own: a client's rule stated by Development, rule 11 (2114), repeated here with one MAY. The sweep's, not this pass's. |
| C27 | I4 | 266 | A by the test, and the frame's bullet Closed formats (38) already states most of it ("Every map a format defines is closed. A key the format does not list, a required key missing, or a value of the wrong kind puts the bytes outside the format, and the answer is **not an act of that layer** (§5)"); what stands only here (keys are the small unsigned integers listed; a key that is not an unsigned integer; "Duplicate keys never reach this point: the encoding refuses them") is A. One sentence in two places; the lead chooses which keeps it. |
| C28 | I10 | 274 | A for the tagged hash's recipe (the frame's Fingerprint (33) says "tagged in the style of BIP-340" and not the formula) and for "`MOR/act`", the tag of every act's id, listed here as Identity's; Identity's for `MOR/safety` and the Merkle tree of a home's log; "each other part names its own" would have to count the frame. One paragraph, two owners. |
| C29 | I12 | 278–287 | Identity's by the frame's signing bullet, as R1's item 9 settled it ("under a scheme Identity names. Which key signs which act, and how it is bound to the identity, is Identity's"), save one sentence: "An act's signature always signs the 32-byte act id; a signature a format carries inside a payload signs what that format says", which is every format's (A), its first half the frame's signing bullet's first sentence already. |
| C30 to C36 | W1 to W7 | 295–315 | "Written for people": a convention every part uses (Text 859, Envelopes 994, Money 1353, Development 1990 say it is "written once, in Identity's part"; the frame's §7 (122) shows pointers "in the forms of "Written for people" (`mid`, `mact`, `mspec`, `mwork`: Identity)"), so the frame's by the test; but no part of an act's shape, item 7's subject, and attributed to Identity by the frame's own words. The sweep's frame lister's, not this pass's. Seven units, one reason. |
| C37 | V1 | 319 | A in its first sentence, a restatement of the shape field by field, whose words "in Envelopes' shape" would be wrong once the shape is the frame's (a mend by content, with 562 and 1353); Identity's in its second ("Below, `signer` and `binding` are outside fields; `prev`, `objects` and payload are inside fields"). |
| C38 | V5 | 337–340 | `hash = bstr .size 32` is every format's (A), and I6 (268) already gives it in prose; `scheme = 1 / 2 / 3 / hash` is Identity's (I12). One CDDL block, two owners. |

### The answer's words: "not an Envelopes act"

The words stand on four lines of the MIR, three in bold: 982 (D20, the answer defined), 1153 (A9, the order of checks), 1155 (A10, rule 1) and 1157 (A11, rule 2). The brief counted three; the fourth, 1153, is unbolded.

What each decides:

- **982, first sentence**: bytes that do not decode as deterministic CBOR in the shape of §3, an unlisted key among them, or that nest deeper than the encoding allows (rules 1 and 2). The shape's case.
- **982, second sentence**: bytes claiming a type of this part that fall outside its formats: a type Envelopes does not define (2, 3, 5), a payload not in the form §3 gives, a bake carrying field 7 or 8. Envelopes' own case, as every layer says of its own ("not a Text act", 880; "not a Money act", 1353; "not an Agreements act", 1626; "not a Development act", 2032).
- **982, third sentence**: the same test, under its own specification, answers every other layer's act "not an act of that layer", with the layer's or the cMIP's name. The frame's §5 (64) already says this.
- **1153**: bytes that fail rule 1 or 2 are not an Envelopes act, before anything else is checked.
- **1155**: rule 1's bytes, with a key the shape does not list, outside or inside.
- **1157**: rule 2's bytes, nesting deeper than 128 levels, "for every verifier".

The finding. Once the shape is the frame's, the words at 982 (first sentence), 1153, 1155 and 1157 can no longer be true as they stand: they name a layer, Envelopes, whose format the bytes would no longer be failing. The frame's own word, "**Not an act of that layer**" (§5, 64), is defined as "bytes that claim a layer's type and fall outside its format (§3), said with the layer's name": bytes that fail the shape claim no type, since the type is inside, which is locked or does not decode at all, so there is no layer's name to say it with. And the frame's §5 says of its list: "the list is closed; a layer's part says of which of its things each is said, and adds no word of its own". So, for the shape's case, the true words would have to be other words, or a new case of an existing word said without a layer's name: either is a change to the answers, which is his. The lead's note already names one possibility ("perhaps 'not an act'"); this list proposes none. The words at 982, second sentence, stay as they are: Envelopes says of its own types what every layer says of its own.

Not changed by the move: "not an act of that layer" stands on six lines (38, 64 as "Not an act of that layer", 266, 982, 1264, 2092), all the frame's word for a layer's or a cMIP's format, said with its name; the brief counted five, the sixth being 64's capitalised definition. The layer-named answers of Identity (242), Text (851, 880, 1141, 1835, 1981), Money (1347, 1353), Agreements (1622 to 1879, fourteen lines) and Development (1971 to 2052, five lines) stay.

The code's words. The core at c625dd77 does not use the MIR's words for this case: `open-act.json` answers `shape` (three cases) and `cbor` (one); `core/src/agreements_new/check.rs:123–126` answers "Rejected" with the rule's name ("Envelopes rule 1", "Envelopes rule 2"); `core/examples/gen_vectors.rs:485` still says "an unknown key on the outside makes the act invalid", draft 12's word, which E1 changed to "not an Envelopes act" (the companion, 767–768). Whatever he decides, the codemeister's list (stage 4) carries these.

History, for the lead: draft 12's rule 1 said "an unknown key, outside or inside, makes it invalid"; E1 wrote "**not an Envelopes act**" (the companion, 7.5, 767–768, and 881, 888), the frame's word "with this layer's name" (845, 849). The frame's §3 Closed formats and §5 were written for a layer's format; the shape was a layer's format then.

## Stage 3. The proof, and the counts

### The proof: every A unit on a Text act, a Money act and an Identity act

His line: "even a text act is shaped that way". Each A unit is shown to apply to a Text act by Text's own lines, then to an act of Money (an invoice, or any act of Money: Money's chapter states its acts' shape in one pointer) and to an everyday act of Identity (a routes act, type 3) by Identity's lines. Where a chapter does not name the field itself, the proof is the chapter's pointer to the shape, which is itself the point: the pointer reads the same for every layer.

| A unit | A Text act (Text, §2 and §3) | A Money act (Money, §1 and §3) | An Identity act (Identity, §3 and §4.2) |
| --- | --- | --- | --- |
| A1, the triple | 882: "Besides what every act carries (Envelopes, §3), a Text act carries …" | 1353: "Every act of this part is an act in Envelopes' shape (Envelopes, §3)" | 319: "Every act is an act in Envelopes' shape: an outside …, a locked inside …, and a signature"; 562, step 1: "Decode the act" |
| A2, the outside | 882: "on its outside, `signer`, `binding`, its content key if it is public, and `to` where it is addressed or answers someone" | 1353: "Payee pointers are public; invoices, receipts and invoice ends are private by default" (the content key's presence); the rest by 1353's pointer | 319: "`signer`, `binding`, commitments, and for a public act its content key"; 323: the genesis and a rotation carry no `binding`; "outside `to`" not read on a chain act; 569, everyday check 1: "`signer`, `binding` and `prev` are present" |
| A3, the inside | 882: "inside, `spec` (`TEXT`), `type` 0, the fields of the signer's line (`prev`, its position and its running summary …), the payload above, and optionally `refs` … and `hint`; and `for`" | 1353: "names, inside, the specification that defines its type"; 1371: "`for` … at inside key 11 (Envelopes, §3)"; the rest by 1353's pointer | 319: "`spec`, `type`, `prev`, `objects`, payload, position, summary, `refs`, hint, salt, `for`"; 291: `spec` written `IDENTITY`; 323: "an inside position or running summary (inside keys 5 and 6) on an identity-chain act is not read" |
| A4, `object` | 882: "A Text act carrying `objects` is **invalid**": the entry is read to be refused | 1308: Envelopes read "for the shape of an act, its chains and forks (Envelopes, §3; rules 14 and 15)" | 325: "the act carries the entry `[ chain, named ]`"; the table 329–333 |
| A5, `ref` | 882: "optionally `refs` (the acts or web resources it responds to or mentions)" | by 1353's pointer (Money's chapter names `refs` nowhere) | 319 lists `refs`; 323: "nor are its `refs`" on a chain act |
| A6, the signature | 865: "signing key" (the table row of type 0) | 1308: "Money reads Identity for signers and their two keys" | 565, step 4: "the signature is valid for the act id under the key in the signature"; 287 |
| A7, key 7 unused; the `ref` forms | by 882's "what every act carries" | by 1353's pointer | by 319 |
| A8, how it fits together | 871: "public or private as any act is (the frame, §3)"; 888: "a private act counts only once opened" | 1353: public, or "private by default, visible to whom their signer gives them (Envelopes, §4.2 and §4.3)" | 562, steps 2 and 3: "its content key is on the outside, and it opens the inside, which matches the inside commitment. Compute the act id from the outside." |
| A9, the order of checks | 880: "The payload is decoded strictly … Bytes whose payload is not in this form … are **not a Text act**": the inside's shape after the outside's | by 1353's pointer and "Every format of this part is closed (the frame, §3)" | 562, steps 1 to 4, in that order |
| A10, rule 1 | 859: "Encoding, formats, hashes, "Written for people" and the envelope are written once, in Identity's part"; 880 | 1353: "Encoding, formats, hashes and "Written for people" are written once, in Identity's part" | 562, step 1: "reject it unless it is deterministic CBOR in Envelopes' shape (Envelopes, rule 1)" |
| A11, rule 2 | 859 (the encoding, Identity's, whose item 6 is this rule) | 1353 (the same) | 258: "No data item is nested more than 128 levels below the outermost one (Envelopes, rule 2)" |
| A12, rule 3 | 882: "its content key if it is public"; 888: "only those who hold its key can check this, and they MUST before counting it" | 1353: public or private by default | 563, step 2: "it opens the inside, which matches the inside commitment" |
| A13 to A15, locked bytes, salt, hint | 882: "`hint`"; the salt among "what every act carries" | by 1353's pointer | 319: "hint, salt"; 323: "hint … not read" on a chain act |
| A16, sequences and rule 13 | 882: "the fields of the signer's line (`prev`, its position and its running summary: the frame, §3)"; 855: "Two Text acts naming one `prev` are a matter of the signer's sequence, which Identity checks (…; Envelopes, §4.4)" | Money's chapter names neither `prev`, position nor the summary: its acts carry them by 1353's pointer alone (an observation for the lead, not a flaw found) | 202: the kept tip's "position in the sequence and the running summary"; 323: the genesis and a rotation carry no `prev`, "Their position is the one in their payload"; 569: "`signer`, `binding` and `prev` are present" |
| A17, the running summary | 882: "its running summary" | by 1353's pointer | 202: "(Envelopes, §3, "The running summary")"; 666: the kept tip's summary "(Envelopes, §3, "The running summary")" |
| A18, rule 20 | 882: "`refs` (the acts or web resources it responds to or mentions)" | by 1353's pointer | 319; 323 |
| A19 to A27, the encoding and formats | 859: "written once, in Identity's part (Identity, §3; the frame, §3)"; 880: "decoded strictly: a closed map, … (Identity, §3, "Formats")" | 1353: "written once, in Identity's part (Identity, §3; the frame, §3)"; "Every format of this part is closed" | 249: "Written here once, for every part (the frame, §3)" |
| A28, the act id | 882 (what every act carries); the frame's C1, 130 | 1353 | 276; 564, step 3 |

Development's specification, for completeness: 2002, "A specification is an everyday act of its signer (Identity, §2), public or private as any act is (the frame, §3)"; 1984: "a specification carries no `objects` … Two specifications naming one `prev` are a matter of the signer's sequence". Agreements' Terms: 1626 ("The acts are written as every act is (Envelopes, §3)") and 1630 ("their inside carries `prev`, a position and a running summary … (Envelopes, rule 13) … It MAY carry `refs` and a hint (Envelopes, rules 6 and 20)").

### The counts

| Count | Value |
| --- | --- |
| Units inventoried | 137 (Envelopes 108; Identity's §3 29) |
| A, the frame's | 33 (Envelopes 23; Identity 10) |
| B, the chapter's own | 66 (Envelopes 59; Identity 7) |
| C, not clear | 38 (Envelopes 26; Identity 12) |
| Envelopes' rules written | 27 (1 to 16, 20 to 27, 29, 30, 31) |
| Rules in A | 5: rules 1, 2, 3, 13, 20 |
| Rules in B | 10: rules 11, 12, 21, 22, 23, 24, 25, 26, 27, 29 |
| Rules in C | 12: rules 4, 5, 6, 7, 8, 9, 10, 14, 15, 16, 30, 31 |
| MUST in the A rules | 6 (rule 1: 1; rule 3: 2; rule 13: 1; rule 20's client-conformance paragraph, 1222: 2) |
| MUST NOT in the A rules | 0 |
| SHOULD in the A rules | 0 |
| MAY in the A rules | 2 (1218; 1220) |
| In A units that are not rules | MUST 1 (Identity, 262: "A verifier MUST reject bytes that are not in this encoding"); no other obligation word |
| The total the next pass must keep, A rules alone | MUST 6, MUST NOT 0, SHOULD 0, MAY 2 |
| The total if Identity's conventions move too | MUST 7, MUST NOT 0, SHOULD 0, MAY 2 |
| The MIR's totals, unchanged by any move | MUST 71, MUST NOT 37, SHOULD 22, MAY 62 (R1's guard) |

**Citations to mend**, by count and by file (a citation is a line that names a moved unit by "Envelopes, §3", "Envelopes, rule n", "§3" inside Envelopes, or by the words "Envelopes' shape"):

| Where | Lines | Count |
| --- | --- | --- |
| `MIR.md`, the frame | 31, 34, 42, 138, 171 | 5 |
| `MIR.md`, Identity | 185, 202, 258, 276, 319 (with its words), 562 (with its words), 666 | 7 |
| `MIR.md`, Text | 836, 882 | 2 |
| `MIR.md`, Envelopes, lines that stay and cite a moved unit | 981, 982, 983, 1115, 1256, 1293, 1294 | 7 |
| `MIR.md`, Money | 1308, 1353 (with its words), 1371 | 3 |
| `MIR.md`, Agreements | 1581, 1626, 1630, 1688, 1710, 1749, 1807 | 7 |
| `MIR.md`, Development | 1959, 2062, 2092, 2098 | 4 |
| **`MIR.md`, in all, if the A column moves as listed** | | **35** |
| `MIR.md`, more, if Identity's conventions (A19 to A27) move too | 36 (its words), 859, 880, 947, 994, 1990, 2032 | 7, so 42 in all |
| `MIR-companion.md`, §2 "§3 The act", describing the frame as it stands | 108, 110 | 2 (would follow) |
| `MIR-companion.md`, records that keep their day's numbers | 902, 904, 906, 912, 1106, 1332, 1334, 1336, 1673, 1902 | 10 (not mended) |
| `core/src/act.rs` | 122, 445, 632, 641, 721, 746 | 6 (3 draft-era numbering) |
| `core/src/identity.rs` | 7 | 1 |
| `core/src/cbor.rs` | 87, 115 | 2 (draft-era numbering) |
| `core/src/agreements_new/check.rs` | 124, 125, 126, 212, 215, 216 | 6 (rejection strings and comments) |
| `core/vectors/agreements_new_check.py` | 358, 360, 366, 371, 378, 380, 384, 386, 405 | 9 (rejection strings) |
| `core/vectors/agreements-new/invalid.json` | 14, 19, 31, 36, 48, 53, 65, 70, 184, 189, 201, 206 | 12 (vectors) |
| `core/vectors/agreements-new/README.md` | 17 | 1 |
| `core/examples/support/agreements_new.rs` | 554, 555, 558, 562, 578, 581 | 6 (vector cases) |
| `core/tests/agreements_new_vectors.rs` | 77 | 1 |
| `core/tests/act.rs` | 2, 292 | 2 |
| `core/tests/drafts_after_step_15.rs` | 8, 224 | 2 |
| `core/tests/refs_f272.rs` | 1 | 1 (cites draft 9's rule 20) |
| `core/examples/gen_vectors.rs` | 485, 500 | 2 |
| `core/examples/support/verdicts.rs` | 543, 1382, 1407, 1416, 3382, 3383, 3393 | 7 (vector cases) |
| `core/vectors/verdicts.json` | 9663, 9713, 9730, 9893, 9910, 9928 | 6 (vectors) |
| `core/vectors/README.md` | 26, 27 | 2 |
| `core/vectors/check.py` | 495 | 1 |
| `core/examples/support/agreements_26_checker.rs` | 222, 227, 229 | 3 (quote the MIR at a pinned commit: a record) |
| `core/vectors/agreements-26/valid.json`, `reference-payloads.json`, `invalid.json` | 682, 683, 873; 428; 2234 | 5 (the same pinned quotes) |
| **The code at c625dd77, in all** | 21 files | **75 lines**, of which 5 draft-era numbering and 9 pinned quotes |
| The code, more, if Identity's conventions move | `core/src/cbor.rs:4`, `core/src/lib.rs:8`, `core/src/text.rs:154`, `core/vectors/README.md:22`, `core/vectors/agreements-new/README.md:7` | 5 |
| The code on main at 4ebd3e80 | the same files less `agreements_new`, `agreements-new` and `agreements-26` (which are on `claude/verifier-3` only), at shifted lines (`act.rs` 438, 622, 631, 711, 736; `gen_vectors.rs` 479, 541; `verdicts.rs` 546, 1385, 1410, 1419, 3384, 3385, 3395; `drafts_after_step_15.rs` 8, 223) | 36 lines in 12 files |

The codemeister's sheet (`docs/code/mir-marks-for-the-codemeister.md` on `claude/pensive-rubin-rociwo`) cites Envelopes, §3 for the bake's field 9 only (B); nothing in it cites a moved unit.

**Answers whose words might change**: one answer, the words said of bytes outside the shape, "not an Envelopes act", on 4 lines (982 first sentence, 1153, 1155, 1157). No other answer's words change: "invalid" (rules 3 and 13), "unchecked" (rule 13), "valid" (rule 20) and "not an act of that layer" (6 lines) stay.

## Stage 4. The plan for the moving pass

A list the lead can turn into a prompt; nothing here runs. The mover is Opus 5.5, by the brief; it moves on the document as the sweep leaves it, by sessions that did not list.

**Before the mover starts** (the lead's, and his):

1. The lead sorts C: which of C1 to C38 join A, which join B, which wait for the sweep. Until sorted, every C unit stays where it is.
2. His answer on the words of the shape's answer (today "not an Envelopes act", 4 lines). If the words change, the mover carries his words into commit 2; if not, commit 2 moves rules 1 and 2 and line 1153 with the words as they stand, and the lead says so in the prompt.
3. The lead names the shape block's place (§3 after the bullets, or §4 before `for`) and the frame's numbering for moved rules.

**The order of moves**, each a commit, so that no citation dangles between commits (a moved unit and every citation of it change in the same commit):

1. **The shape**: A1 to A8 and A13 to A15 (the CDDL, the note on key 7 and the `ref` forms, "How it fits together", the three definitions of 956, the salt, the hint line) into the frame's shape block. Envelopes' §3 "The act" becomes one sentence pointing at the frame (the mover's words, to check, the fewest). The twenty "Envelopes, §3" citations of the shape and the three "Envelopes' shape" word-places (319, 562, 1353) follow by content; the frame's own pointers at 31 and 34 go; Envelopes' 982, 1115, 1256 and 1293 are mended; C1 (E1) and C2 (D1) as the lead sorted them. Check: the fenced CDDL block byte for byte the same wherever it stands; every chapter's §3 pointer resolves.
2. **The rules of the shape**: A9 to A12 (line 1153, rules 1, 2 and 3) into the frame beside the block, under the frame's numbers, words unchanged but for pointers ("the shape §3 gives" becomes the frame's own; "(Identity, §3)" stays), and with his words for the answer if they changed. Identity's 258 and 562 and Envelopes' 981, 982, 983 and 1294 are mended; Envelopes' §4.1 keeps rules 4, 5 and 6 (C, unless sorted) and gains the line "Rules 1, 2 and 3 are not written here: the frame's". MUST moved: 3.
3. **The signer's line**: A16 and A17 (§4.4's paragraphs, rule 13, the running summary) into the frame's bullet "The signer's line", expanded into a block. The frame's 42, Identity's 185, 202 and 666, Agreements' 1581 and 1630 are mended; the tags `MOR/mmr-leaf` and `MOR/mmr-node`, and `MOR/inside` from commit 1, are listed as the frame's where the lead sorted C9 and C28; O3 as the lead sorted C24. Envelopes' §4.4 keeps its heading with "Rule 13 is not written here: the frame's". MUST moved: 1.
4. **References**: A18 (rule 20 and its two paragraphs) into the frame's §4 as `refs`, if the lead keeps it in A (question 5); §7's definition (138) then points at §4; Agreements' 1630 and Development's 2062 are mended; Envelopes' §4.6 line "Rules 17, 18 and 19 are not written" names 20 too. MUST moved: 2; MAY moved: 2.
5. **Identity's conventions**, only if the lead says they move (question 1): A19 to A28 into the frame's bullet "How an act is written", expanded into a block; the bullet's own words change (the lead's bullet, to check); the fourteen "Identity, §3" citations and the frame's 36 are mended; Identity's §3 keeps the hashes (as C28 is sorted), the schemes, the chain key commitment, the specification's name, "Written for people", "The envelope" and "Shared parts". MUST moved: 1.
6. **The record**: the companion's §2, "§3 The act" (108, 110) follows the frame as it stands; a new section of the companion records each move: the line before, the line after, the citations touched; the mover's report beside this file, as R1's `report.md`.
7. **The check**, by a session that moved nothing: the stranger's questions below, and every guard.

**The guards**, each checked by script at every commit and at the end:

- **No byte.** Every CDDL block byte for byte equal before and after, wherever it stands; no key number, tag string, size or length changes; `core/vectors/` not touched.
- **No answer.** The words of every answer the same, save the one he decides; checked by counting each answer word per chapter before and after, and by walking `core/vectors/open-act.json`'s ten cases against the text before and after.
- **Rule numbers never reused.** Envelopes' 1, 2, 3, 13 and 20 are never given again there, each named where it falls, as 17, 18, 19, 28 and 32 are today; moved rules take the frame's own numbering as the lead gives it; nothing else is renumbered: rules, tasks, fields, kinds.
- **Citations follow by content.** Each of the 35 lines (42 with commit 5) is mended to the line that now holds the words it cited; R1's script resolves every "the frame, §n", "Chapter, §n" and "Chapter, rule n" (554 before; the count after reported); none dangles between commits.
- **Cuts of the two chapters checked**: the seven chapters' cuts (Development, rule 26) recomputed, and reported as R1 did; all seven change, Text's included (836 and 882 are mended).
- **Counts the same in total**: rules 178; MUST 71, MUST NOT 37, SHOULD 22, MAY 62; stated costs 13; "included commentary" 13; the set of rule headings, numbered rules, task rows and header rows the same (152), moved rules counted under their new numbers with the mapping listed.
- **Nothing cut.** A repeat the move exposes (C12 to C15, C25, C27) is listed for the sweep's repeats question, not cut.
- **His wordings of 14 December not lost.** The bullets R1 placed (Fingerprint, Act id, How an act is signed, How an act is written, Format, Closed formats, Specification, Type, Knot, Hint, Held) keep their words; the shape block stands after them, not inside them.

**What the mover must not touch**: every B unit; every C unit until the lead sorts it; the code and the vectors; the companion's records (§§5 to 13); the ledger; `CLAUDE.md`; any wording of an answer.

**The stranger's questions after the move** (a fresh Opus, as the brief's practice):

1. Does every chapter find the shape by one pointer, and does the frame state it once?
2. Walk `open-act.json`'s ten cases and the vectors' rule strings against the text: does each case's answer read the same before and after, save the shape's case if he changed its words?
3. Are rules 1, 2, 3, 13 and 20 absent from Envelopes' §4, each named where it falls, and present in the frame under the frame's numbers, words unchanged but for pointers?
4. Does any sentence of B stand in the frame (public and private, sealing, the bake, relays, anchoring)? Does any sentence of the shape still stand in Envelopes?
5. Does Identity's §4.2, step 1, still name the shape it checks, and Identity's encoding item 6 the depth rule?
6. Does the frame now use "chain", "predecessor", "sequence", "position" and "running summary" (five of the report's 33 undefined terms) with or without a definition, and did the move change that list?
7. Are the counts the same in total, and the cuts recomputed?
8. Does the frame now say one thing twice (the shape block against the bullets Act, Act id, How an act is written, Public and private, The signer's line, Hint)? List; do not cut.

**For the codemeister**: every vector, test and rejection code that cites a moved rule by "Envelopes, rule n", the shape by "Envelopes, §3", or the conventions by "Identity, §3": the table of stage 3, 75 lines in 21 files at c625dd77 (36 lines in 12 files on main), with:

- the rejection strings "Envelopes rule 1", "rule 2", "rule 3", "rule 13" in `core/src/agreements_new/check.rs:124–126, 212–216`, `core/vectors/agreements_new_check.py:358–405`, `core/vectors/agreements-new/invalid.json` (12 lines), `core/vectors/agreements-new/README.md:17`, `core/examples/support/agreements_new.rs:554–581`, `core/tests/agreements_new_vectors.rs:77`: to become the frame's rule names once the lead gives them;
- the rule strings for 13 and 20 in `core/examples/support/verdicts.rs` and `core/vectors/verdicts.json`;
- `core/vectors/open-act.json`'s result words (`shape`, `cbor`) and `gen_vectors.rs:485`'s "invalid", if his answer's words give the shape's case a name: a label, not a byte;
- the five draft-era comments (`act.rs:641, 721, 746`; `cbor.rs:87, 115`), to be read as drafts' numbers, not this move's;
- the nine pinned quotes (`agreements_26_checker.rs:222, 227, 229`; `agreements-26/*.json`, five lines; `refs_f272.rs:1`), records that stay;
- the five lines for Identity's conventions, only with commit 5.

## The check

By script, over this file as committed, against `MIR.md` at 4ebd3e80 and the code at c625dd77. Each line pass or fail; a unit is read from the column that lists it (A by its bold label, B by its bold label, C by the table's second column; "A19 to A27" is I0 to I9 save I4). The citations checked are every `line: "words"` and `line ("words")` of `MIR.md`, every `line (Chapter, §n)` and `line (Chapter, rule n)`, and every `path:lines` of the code; a code range passes where one line of it holds the cited words. The forbidden-text check looks for keys, signing words, hidden-service and numeric network addresses, port numbers and access words, and for every word of the author names git records on main, without printing one.

```
pass | rule 1 in exactly one column | A
pass | rule 2 in exactly one column | A
pass | rule 3 in exactly one column | A
pass | rule 4 in exactly one column | C
pass | rule 5 in exactly one column | C
pass | rule 6 in exactly one column | C
pass | rule 7 in exactly one column | C
pass | rule 8 in exactly one column | C
pass | rule 9 in exactly one column | C
pass | rule 10 in exactly one column | C
pass | rule 11 in exactly one column | B
pass | rule 12 in exactly one column | B
pass | rule 13 in exactly one column | A
pass | rule 14 in exactly one column | C
pass | rule 15 in exactly one column | C
pass | rule 16 in exactly one column | C
pass | rule 20 in exactly one column | A
pass | rule 21 in exactly one column | B
pass | rule 22 in exactly one column | B
pass | rule 23 in exactly one column | B
pass | rule 24 in exactly one column | B
pass | rule 25 in exactly one column | B
pass | rule 26 in exactly one column | B
pass | rule 27 in exactly one column | B
pass | rule 29 in exactly one column | B
pass | rule 30 in exactly one column | C
pass | rule 31 in exactly one column | C
pass | every one of the 27 written rules in exactly one column
pass | rule 17 (not written) named in exactly one column, as unit N17 | B
pass | rule 18 (not written) named in exactly one column, as unit N17 | B
pass | rule 19 (not written) named in exactly one column, as unit N17 | B
pass | rule 28 (not written) named in exactly one column, as unit N28 | B
pass | rule 32 (not written) named in exactly one column, as unit N32 | B
pass | every CDDL line of Envelopes §3 (60 lines) and Identity §3, Formats and Shared parts (11 lines) in exactly one column
pass | every quoted citation of MIR.md (76) resolves to the line it names
pass | every "line (Chapter, §n / rule n)" citation of MIR.md (73) resolves to a line holding that pointer
pass | every code citation (98 lines or ranges) resolves at c625dd77 to a line holding the cited words | c625dd77 present
pass | docs/mir/MIR.md byte for byte as on main (sha256 c021da23…2a45) | c021da23
pass | docs/mir/MIR-companion.md byte for byte as on main (sha256 70347047…a346) | 70347047
pass | docs/mir/report.md byte for byte as on main (sha256 025c1d40…3880) | 025c1d40
pass | docs/mir/MIR.md identical to main by git
pass | docs/mir/MIR-companion.md identical to main by git
pass | docs/mir/report.md identical to main by git
pass | only the one new file on the branch | docs/mir/item-7-the-shape-of-an-act.md
pass | working tree clean but for this check
pass | no key, signing word, address, port or access detail | []
pass | no personal name or nickname of the author (author names in git history, by word) | 0 hit(s)
pass | 'Nobody, allegedly' is the only name used for him
pass | no line ends in a space or tab | []
pass | A count 33 | 33
pass | B count 66 | 66
pass | C count 38 | 38
pass | no unit in two columns | set()
pass | every inventoried unit in a column | []
```

Recorded after the last mend of this file: 54 lines, 54 pass, 0 fail.
