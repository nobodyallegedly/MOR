# Item 7, the shape of an act: the list (L7, list only; nothing moves)

*The scribe's session L7 (Fable 5.1), 14 December 2026, for the MOR lead, and through it for Nobody, allegedly. A list and a sort: nothing in it is a decision, nothing in the MIR moves, no wording for any answer is proposed, nothing is renumbered. Branch `claude/eager-faraday-hzdaz9`, from main as it stood when the session opened: 4ebd3e80, one merge past 6d8fb874 that touched `Cargo.lock` and `Cargo.toml` only, so `docs/mir/` is byte for byte as at 6d8fb874. `docs/mir/MIR.md` sha256 `c021da232a053c86be3df3d83363bc9c935d1ba3c5b698d1bfcee0a988352a45`; `MIR-companion.md` `7034704783513f5254c538086a40f318823599296da54a93b2a7ff68cfdfa346`; `report.md` `025c1d40b78ebddb5c551814a7e4f701860fb7df7ce784ef7e3e783d8cdb3880`; none touched. Every line number below is `MIR.md`'s on main at that commit. The code is read on `claude/verifier-3` at c625dd77 and on main at 4ebd3e80; the codemeister's sheet on `claude/pensive-rubin-rociwo` at e1cf8c41. All three were reachable.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December, 16:59).

His warning, quoted (the ledger, ""Not to be used bare", bigger in the prompts", 28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP" This session edits nothing, Agreements included; it reads Agreements only where a line of it cites Envelopes, §3, a rule of Envelopes, or Identity, §3.

His words for this session (the ledger, "His own redraft of the MIR's first section", 14 December, 18:25): "Right, even a text act is shaped that way" And his test for the core, the MIR's §1: "Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no cMIP or Module may be able to break."

The brief is the MOR lead's: item 7 of `docs/lead/notes/2026-12-14-his-read-of-the-merged-mir.md` ("The shape of an act moves into the frame"), its words "The session first lists, and stops". The head of this file (in plain words, the columns' sizes, the answers whose words might change, what needs a choice) is written last, in stage 4, and stands below this paragraph once written.

<!-- HEAD -->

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

**§3, The data each act carries.** The CDDL blocks are lines 998 to 1034 ("The act"), 1060 to 1071 (the bake), 1079 to 1096 (the encryption key and the key delivery) and 1102 to 1110 (the sealed container).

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
