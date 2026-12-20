*A second comparison, made independently of `compare-envelopes.md`, which was not read. It compares the current Envelopes chapter (CURRENT: `docs/mir/MIR.md`, lines 1057 to 1339) with the new one (NEW: `docs/mir/next/MIR.md`, line 712 to the end), read under the new frame, Identity and Text (lines 1 to 711), against the code (`core/src/envelopes.rs`, `lock.rs`, `act.rs`, `hash.rs`, `xwing.rs`, and where `chain.rs` calls them) and the data file `docs/mir/next/envelopes-data.md`. CURRENT is described, never quoted; NEW is quoted where it helps. A reader's proposal and record of work, not a decision.*

Line numbers for NEW are those of `docs/mir/next/MIR.md`. "The new frame" means its lines 1 to 262.

## 1. Rules by number

| # | Verdict | Where in NEW, and how |
| --- | --- | --- |
| 1, 2, 3 | THE FRAME'S | CURRENT gave them to the old frame's numbered rules 1 to 3. NEW, line 812: "Not written here: the frame states them (§3, Encoding and conventions; §3, The shape of an act, Opening; §9, The nesting depth)". The new frame has no numbered rules; deterministic CBOR and the shape are at its §3 (lines 52 to 56, 76 to 115), depth at its §9 (line 260). Same decision. |
| 4 | FOUND, different | Line 816. CURRENT: signature checked as Identity says, and a scheme the verifier lacks makes the act unchecked, never valid. NEW: checked under founding scheme 1 as the frame and Identity, rule 7 say; adds that scheme 4 (`XWING`) signs nothing, that no act of the part is signed under it, and that no key of scheme 1, 2 or 3 is an encryption key. The unchecked branch is gone: the new frame (line 35) says no act is unchecked for its scheme, and (line 111) a signature whose scheme is 3 or a hash is invalid. The answer word changes (§4 below). The new frame's two-scheme rule rests on the exchanges of 18 to 20 December in `docs/decisions.md` (marked to check). |
| 5 | FOUND, same | Line 818. Same decision (a non-canonical text string is invalid). NEW narrows the rule to the part's own strings, the bake's key 6 hints, and leaves the general rule to the frame (§3, Text in an act, line 58); it adds that a work is no text string and Text's rules never apply to it. |
| 6 | FOUND, same | Line 820. Same decision; NEW names the inside's `hint` as well as key 6, adds that fetched bytes are the bake's media only if they pass rule 21, and that a client MAY look first where a hint says. |
| 7 | THE FRAME'S | Line 822 points to the frame's §3, Public and private; the new frame line 140 says a public act whose content key does not open its inside is invalid. Same decision. |
| 8 | FOUND, same | Line 826. CURRENT put every Identity act and every encryption key under one MUST, private link excepted, private ones invalid. NEW hands which Identity acts are public to Identity, rule 17 (new Identity line 503, which also answers invalid for a private Identity act of another type) and keeps the encryption key: public, a private one invalid. Same decision, split between two parts. The one-lock-one-shape reason is kept. |
| 9 | FOUND, different | Line 828. CURRENT (client conformance): no content key reused for two objects. NEW (client conformance): a new content key and a new nonce for every media object, never an act's or another object's; and a new container key, a new nonce and fresh randomness per capsule for every container. Wider than CURRENT (nonces, container keys, capsule randomness are new); the act half moved to the frame's "Fresh values" (line 116). |
| 10 | THE FRAME'S | Line 830, pointing to the frame's §3, Public and private and Held, or not held (lines 140, 47). CURRENT pointed to the old frame's rule 8. Same decision. |
| 11 | FOUND, different | Line 832, with a stated cost (833) and commentary (834). Same mechanism; differences: CURRENT's three MUSTs (a private act reaches its recipients with its key; a key delivery names what it carries the key of; a private delivery is addressed to the recipient of its container, or carries no `to` for a bare key) are now statements with no MUST, enforced only through rule 12's addressing step and the format's required key 0; validity "by its shape" becomes "by its shape, its signature and its place in its sequence alone"; NEW adds that whether the key opens is unchecked where the target is not held (CURRENT had this in its §2 list), that how a bare key reached the sender is not the core's, that the inbox route is a hint and delivery transport; it absorbs CURRENT's unnumbered "going public later" paragraph; the stated cost gains a sentence that a container's address is readable and a bare-key container shows no recipient. |
| 12 | FOUND, different | Line 836. Same decision (a failing container delivers nothing). Differences: NEW lists the failing steps one by one; says a container makes no act invalid or not valid, that one failing for one recipient MAY open for another, and moves CURRENT's naming sentence here. CURRENT's opening step 4 checked the inner act by its rules 4 to 7 as well, which includes the signature; NEW's opening (line 744) checks the inner act as the frame's Opening says and checks the signature only after delivery ("The inner act, once delivered, is checked as any act is, its signature and its place in its signer's sequence included"). The code does as NEW does. See §4. |
| 13 | THE FRAME'S | Line 838, the frame's §3, Sequences (lines 120 to 123). Same decision. |
| 14 | THE FRAME'S | Line 838, the frame's §3, Chains (lines 127 to 129). Same decision. |
| 15 | FOUND, different | Line 842, with a stated cost (843). CURRENT rule 15 said only that two valid acts on one predecessor of one chain are a fork, provable from their signatures and insides, its meaning being the defining part's; CURRENT put the encryption-key chain's fork in its unnumbered §4.3 paragraph. NEW puts in rule 15: the encryption-key chain (counting, fork, resolution by a kept rotation, now citing Identity, rules 33 and 34), and that an encryption key left out or disowned never counts; a new clause on bakes ("two bakes carrying one work hash are two acts and no fork; a verifier MUST show that they carry one work, and MUST NOT pick between them"); and the chain fork of `objects`, "this part answers fork for it". "Provable from their signatures and insides" is gone. The bake clause is new. |
| 16 | THE FRAME'S | Line 845, the frame's §3, Chains and Order (lines 128, 133 to 136). CURRENT wrote it as a rule; the new frame now holds its content word for word in substance. Same decision. |
| 17, 18, 19 | FOUND, same | Line 847: "Not written, and never reused." CURRENT also left them unwritten, pointing to the companion's 7.2 (the record of what was removed, each with its line from Nobody, allegedly). NEW drops that pointer and adds "never reused". |
| 20 | THE FRAME'S | Line 849, the frame's §4, `refs` (line 150). Same decision. |
| 21 | FOUND, different | Line 853. Same core (a client checks the unlocked media against the work hash before treating it as the work or counting a delivery as made). Differences: NEW marks it *client conformance* (CURRENT did not mark it); gives a three-step order (SHA-256 against key 2; the key and key 4's nonce open; `MOR/work` over the result equals key 1); says failing bytes are not the bake's media wherever fetched; says the bake is checked as an act without its media. |
| 22 | FOUND, same | Line 855. Same decision; NEW marks it client conformance, has the client show both sizes, and absorbs CURRENT's unnumbered paragraph on what a client shows of a key that does not open. |
| 23 | FOUND, same | Line 857: "Not written: Money, rule 2." Same as CURRENT. |
| 24 | FOUND, same | Line 859. Same decision. NEW adds that type 3 is undefined and no field names a bake as withdrawn; that a verifier answers by this part and Identity's whatever the signer publishes later; that a later bake of the same work is another bake; and that a bake left out or disowned is not valid as Identity says. |
| 25 | THE FRAME'S | Line 861: "Not written: the frame, §7." Same as CURRENT. |
| 26 | FOUND, same | Line 865. Same decision; NEW adds the marker *A relay's.*, that this part defines no act for a relay's statement, and that a relay's refusal is no answer (citing Identity, rule 24). Keepers are now "relays in roles the frame names (§7)", CURRENT having cited Agreements, rule 5.8.1. |
| 27 | FOUND, same | Line 867. Same SHOULDs; NEW adds that a relay MAY check rule 21's first step and MAY refuse what fails, that the verifier keeps the valid copy whatever a relay serves, and a closing sentence that a relay never decides. |
| 28 | FOUND, same | Line 869. Same placeholder as CURRENT (relay's statement no act; relay program Development's). |
| 29 | FOUND, different | Line 871, with commentary (872). CURRENT rule 29 was one sentence (what a relay keeps, accepts, for how long, at what price is its own). NEW absorbs CURRENT's unnumbered §4.7 paragraphs and adds: no rule requires a relay to hold or deliver any act or media; a stated cost that what nobody holds is unchecked for everyone; and a client-conformance paragraph: "a client SHOULD lodge an act, and the containers that carry it to its recipients, where its recipients fetch, an inbox route a hint of where, and SHOULD lodge the locked media where the bake's hints say". CURRENT's SHOULD named the counterparty's declared inbox route; the SHOULD on media is new. |
| 30 | FOUND, same | Line 876. Same decision (unchecked under a specification the client lacks; not unchecked but invalid where a check it can run fails; an act naming a non-specification unchecked to all; a later format a new specification). Differences: "not an act of that layer" for an undefined type or off-format payload now lives in the frame (§3, Closed formats; §5); NEW scopes the unchecked to "every question that specification answers, and for no other", and spells out the media type and key-exchange cases. CURRENT's first sentence (what a client never signs, pays or accepts) is the frame's §2 (line 27). |
| 31 | FOUND, different | Line 878. CURRENT: one pointer, adoption is Development's (rules 10 and 11). NEW keeps the pointer and adds rules: a media type counts for a client only once adopted; "nothing of this part is required of a client beyond its three types, scheme 4 and the lock"; a relay program MAY refuse sealed containers or locked media. |
| 32 | THE FRAME'S | Line 880, Text's rules 3 and 4 (new Text lines 672, 674). Same destination as CURRENT. |

No rule number is DROPPED. NEW also says no rule is numbered 33 or higher (line 882), which matches the data file.

### Unnumbered items of CURRENT

| # | Item of CURRENT (described) | Verdict | Where in NEW, and how |
| --- | --- | --- | --- |
| U1 | The italic note under the heading: how this part cites, that rule numbers are draft 12's, how others cite it | DROPPED, no decision named | NEW has no such note, nor do NEW's Identity and Text; numbers are kept all the same. |
| U2 | §1, first paragraph: what the part defines; hands tasks 5 and 11 to cMIPs | FOUND, different | Line 716. Task 11 is gone (Agreements', see U66). NEW's list adds what a relay never decides. |
| U3 | §1, second paragraph: what the part reads; checked by its rules, Text's, Identity's; no higher layer; finds its text; MAY carry `for`, answers shown | FOUND, same | Line 716 (checking); line 745 (`for` carried as the frame gives it); answers paragraph, line 884 ("Shown"). |
| U4 | §2 opening: bold words defined here, in the frame, or earlier | THE FRAME'S | New frame line 51, "Bold". |
| U5 | The act's three parts (outside, locked inside, signature) | THE FRAME'S | New frame line 31. |
| U6 | Envelope: the packet; Envelopes the layer | FOUND, different | Line 720; NEW adds "a work's envelope is its bake". |
| U7 | Content key is the frame's; a new one per object is rule 9's | THE FRAME'S | New frame line 90; rule 9. |
| U8 | Each part defines its chain's rules; this part what chains share | THE FRAME'S | New frame line 127; NEW line 745 says this part defines no chain named in `objects`. |
| U9 | Encryption key: a public key published in type 4, changed with the signing key, its own chain | FOUND, different | Line 726. NEW defines the act, not the key; the phrase about being changed with the signing key is gone (type 4 is signed with the signing key, line 784). |
| U10 | Bare key: same scheme, published by no identity, a device's or application's, supplied by the opener | FOUND, same | Line 726; "device's or application's" dropped; adds that a bare-key container names no recipient. |
| U11 | Key delivery: type 1, which key opens which act or media; private in a container, or public to make public | FOUND, same | Line 725. |
| U12 | Sealed container: wrapper not act; carries private act and key; locked to encryption keys or a bare key; shows recipients, never sender; capsule | FOUND, same | Line 727; adds no act id, the size, and the bold **address**. |
| U13 | Going public: making something public by a public key delivery | FOUND, same | Rule 11 (line 832); the bold term is no longer defined. |
| U14 | Work and work hash (`MOR/work` over complete plaintext; canonical text for a text work) | FOUND, same | Line 722; adds that equal work hashes carry one work. |
| U15 | Media object: bytes stored locked under their own key, described by a bake | FOUND, different | Lines 721 and 724: "Media" and "Locked media"; NEW says the locked media is not part of the bake and no act carries it. The term "media object" is no longer defined but still used (§5 below). |
| U16 | Bake: type 0, locks and stores media, says one thing (its signer lodged the bytes), uploader, anyone may bake, bare bake | FOUND, same | Line 723; "deposited" for lodged; adds **Baker**; a bake "carries no work and no locked media" (line 766). |
| U17 | Media type: the cMIP at field 0 for task 5, a cMIP of kind 0 declaring task 5 (Development), played by a Module | FOUND, same | Line 721 and task 5 (line 888, Modules); the pointer to Development's kind is dropped, Development's own part keeps it. |
| U18 | Relays paragraph: relay, uploader and verbs the frame's; home and routes Identity's; keeper Agreements'; a relay named by its operator | FOUND, same | Line 729 (home a relay in a role); rule 26. |
| U19 | Envelopes answers in the frame's words only | THE FRAME'S | New frame line 158 (closed list); NEW line 884. |
| U20 | "Invalid" list: locked bytes or commitment; non-canonical text; public key does not open; private Identity act or encryption key; missing or double `prev`; encryption key version and X-Wing length; an applicable rule's invalid stands whatever is unreadable, non-canonical text under an unknown specification included | FOUND, same | Line 884 (Invalid), rule 5, rule 8, type 4 (line 794), §3 enc-key (line 738); the general items are the new frame's (lines 114, 121, 140, 162). |
| U21 | "Not an act": not deterministic CBOR in the shape, unlisted key, too deep | THE FRAME'S | New frame lines 52, 56, 114, 163. |
| U22 | "Not an Envelopes act": undefined type (2, 3, 5), payload off format, bake with field 7 or 8; the same test for every layer and cMIP | FOUND, same | Line 735 and type 0 table (line 763, "No other key is written"); the general test is the new frame's (lines 38, 164). |
| U23 | "Unchecked" list: unimplemented specification; unimplemented scheme; a private act's key; the target of a key delivery; the line for position or summary; an act naming a non-specification | FOUND, different | Line 884 (Unchecked) and rule 30; the scheme item is gone (rule 4 above); the sequence item is the new frame's (line 121). NEW adds the inner act of a failed container and the reading under a lacking media type. |
| U24 | "Valid" | THE FRAME'S | New frame line 160. |
| U25 | "Not valid": the route reaches no text | FOUND, same | Line 884 (Not valid); adds an encryption key left out or disowned. |
| U26 | "Fork": same predecessor in one chain; and of the encryption-key chain | FOUND, same | Rule 15; line 884. |
| U27 | "Shown": of an act carrying `for` | FOUND, same | Line 884. |
| U28 | "As shown": which act is latest, whether anything came after | FOUND, same | Line 884. |
| U29 | What a client shows of a size mismatch or a key that does not open is no verifier's answer | FOUND, same | Rule 22 (line 855). |
| U30 | §3 opening: encoding in the frame; the two tags; SHA-256; the specification name `ENVELOPES`, computed later | FOUND, same | Line 736 (tags); §6 line 892 (fingerprint, by the frame's recipe; the name `ENVELOPES` is not used). |
| U31 | The act's shape is the frame's | THE FRAME'S | New frame lines 76 to 115. |
| U32 | Each `objects` entry names its chain: two with one chain a merge, two chains one act on two objects | THE FRAME'S | New frame line 127. |
| U33 | Types table (0, 1, 4 with public or private) | FOUND, same | Line 735 and each type's heading (750, 770, 784). |
| U34 | Types 2, 3 and 5 undefined, never reused | FOUND, same | Line 735. |
| U35 | Kind line written with the part's name and the type's name | FOUND, same | Line 746, which names the three. |
| U36 | Bake prose: everyday, public; media locked as an inside (XChaCha20-Poly1305, nonce in payload, no AD); size unlocked; a relay measures locked bytes; key 5 for public media; otherwise delivered by key delivery with field 2; no price, names nobody | FOUND, same | Lines 735, 750, 724, 766; NEW adds that key 3 MAY be 0. |
| U37 | The scheme paragraph: `[scheme, key]` in Identity's form and number space; 4 is X-Wing draft 11 with its three lengths; 1 to 3 never encryption keys; a hash names a key-exchange specification Development gives no kind for; `XWING` fixed at the freeze; no other scheme | FOUND, same | Line 738, rule 4, §6 line 893. |
| U38 | Encryption key an everyday public act; its version a counter of new acts, nothing updated | FOUND, same | Lines 735, 784, 790; "nothing updated" is the new frame's line 13. |
| U39 | Key delivery an everyday act of the key's holder | FOUND, same | Line 770. |
| U40 | Container step 1, recipients: `to` and capsules in one order; bare key: empty `to`, one capsule, never mixed | FOUND, same | Lines 739, 740, 743. |
| U41 | Step 2, locking: fresh container key, contents under the nonce, X-Wing per recipient with fresh randomness, `wrapped` under the tagged shared secret and a zero nonce | FOUND, same | Lines 741, 743. |
| U42 | Step 3: no key, no signature, nothing relied on; one tag; nothing under `MOR/sealed`; a relay's own name is its business | FOUND, same | Line 743; rule 12 (naming). The sentence on `MOR/sealed` is gone; line 736 says the part defines two tags. |
| U43 | Step 4, opening: own capsule, unwrap, open contents, open the inner act checked as any act (frame rules 1 to 3, this part's 4 to 7); a key for a public act fails | FOUND, different | Line 744; the signature is checked after delivery, not in opening (rule 12 above; §4). |
| U44 | Step 5, addressing | FOUND, same | Line 744; rule 12. |
| U45 | Header lines carried by all but the encryption key, which reaches no text | FOUND, same | Lines 784, 808. |
| U46 | Header table V1 to V5 | FOUND, same | Lines 802 to 806; same names, translations, kinds, carrying and forms. |
| U47 | The route to a text: bake by field 9; key delivery through field 0 and that act's route; a non-Text act at field 9 reaches none; not valid, or unchecked if not held | FOUND, same | Line 746; the non-Text-act case and the answers are the new frame's §4 (line 154). |
| U48 | Line C5: no stand-on field of its own; `objects` written as the chain's part says; field 0 is the route; `refs` never | FOUND, same | Line 746: "This part lists no stand-on field for the chain line." The `objects` clause is dropped (no chain of this part). |
| U49 | No line for the locked-bytes hash, hints, the delivered key, an encryption key's fields | FOUND, same | Line 808; adds the nonce and content key. |
| U50 | §4.1 opening: every act names its specification and type; every tag `MOR/` | THE FRAME'S | New frame lines 33, 40. |
| U51 | §4.3 opening: no key on a private act's outside; key with the act or in a delivery; a relay sees recipients (none for bare key) and size | FOUND, same | New frame line 140; NEW lines 727, 832, 833. |
| U52 | §4.3, encryption-key chain and its fork | FOUND, same | Rule 15. |
| U53 | §4.3, the key delivery paragraph | FOUND, same | Line 725; rule 11. |
| U54 | §4.3, the container paragraph: outside unsigned, nothing relies on it, who and what proven inside, address, no name, dropping a capsule only withholds | FOUND, same | Line 743; rule 12. |
| U55 | Commentary after rule 11: no recipient added, no capsule moved | FOUND, same | Line 834. |
| U56 | Stated cost after rule 11: a recipient may show what it got | FOUND, same | Line 833 (with an added sentence on the address). |
| U57 | "Going public later" paragraph | FOUND, same | Rule 11. |
| U58 | §4.6: an act naming a bake in `refs` is no bake; where payment lands is Money's | FOUND, same | Line 745. |
| U59 | §4.7, first paragraph: nothing forces propagation (Identity, rule 12); clients SHOULD deliver to a counterparty's declared inbox route | FOUND, different | Rule 29 (stated cost; client conformance with a reworded SHOULD and a new SHOULD on media). |
| U60 | §4.7, second paragraph: relays' own business; spam, metadata privacy, gossip cMIPs'; first hop Identity's; finding containers transport's; relay program Development's | FOUND, same | Rule 29; §6 line 899; the first hop is the new frame's line 250. CURRENT handed privacy of metadata in general to cMIPs; NEW names "the privacy of what a container shows". |
| U61 | §4.7 commentary: found per identity and route; nothing merges | FOUND, same | Line 872. |
| U62 | §4.8 opening: the bake a neutral carrier; Agreements binds a work; a reader checks the work hash | FOUND, same | Line 723; rule 21. |
| U63 | Parts, streams and live media | FOUND, same | Task 5, line 888. |
| U64 | §4.12 stated cost: a thief can publish an encryption key; Agreements, 5.12.10 for what was delivered | FOUND, same | Line 843; the Agreements pointer is now "the business of the layer whose act it served". |
| U65 | §5 opening, task 5 through the bake's field 0 | FOUND, same | Line 888. |
| U66 | §5 opening, task 11 through the anchoring an act of a layer above names | DROPPED, decision named | The data file cites the ledger, 17 December, 14:58; `docs/decisions.md`, 17 December, lead's settlement "to check" that task 11 is Agreements'. The new frame line 227 gives it to Agreements. |
| U67 | Task 5 row | FOUND, different | Line 888. Accepts "the work, the bytes the locked media opens to once they pass rule 21, or a manifest of parts, and the bake's fields, and nothing else: no media type reads another bake, another act or anything outside the work"; adds the socket is never empty and unchecked is for the reading only. CURRENT accepted the unlocked media and the bake, with no such limit. |
| U68 | Task 11 row | DROPPED, decision named | As U66. |
| U69 | The anchoring paragraph (cMIP, Modules, comparison, anyone anchors, a client carries the cMIP) | DROPPED, decision named | As U66; the new frame's lines 44, 135 and 227 hold the definition and the routing to Agreements. |
| U70 | §6, `ENVELOPES` | FOUND, same | Line 892. |
| U71 | §6, `XWING` | FOUND, same | Line 893. |
| U72 | §6, running-summary vectors: stand-in summaries final, three-act sequence at the freeze | FOUND, different | Line 895; the final-now versus at-the-freeze split is gone; the vectors' scope grows (the lock, the container, the first failing check). |
| U73 | §6, bake field 9: the scribe's number | FOUND, different | Line 896: 9, and "the core library on main has no such field, and refuses a bake that carries it (open: the lead)". |
| U74 | §6, how a client finds what is addressed to it: transport's | FOUND, same | Line 899. |
| U75 | §6, length bounds | FOUND, same | Line 900. |

### Written in NEW and not in CURRENT (for the record)

The definition of **Recipient** (728); **Storage and delivery policy** as a defined term (729); the bake clause of rule 15; the client-conformance SHOULDs of rule 29; rule 31's relay refusal of containers and media; the marker *A relay's.* (rules 26, 27, 29); the open items on the baker's rights chain (897) and on a key delivery for an act that reaches no Text act (898); the open item on the lock for media (894).

## 2. Formats field by field

| # | Row | CURRENT | Code | NEW | Verdict |
| --- | --- | --- | --- | --- | --- |
| F1 | Bake key 0, media type | hash, required | hash, required (`check_act`) | hash, required, socket of task 5 | SAME |
| F2 | Bake key 1, work hash | hash, required | hash, required | hash, required | SAME |
| F3 | Bake key 2, locked hash | hash, SHA-256 of stored bytes | hash, required | hash, plain SHA-256 of the locked media | SAME |
| F4 | Bake key 3, size | uint, unlocked size | uint, required | uint, size of the work, MAY be 0 | SAME |
| F5 | Bake key 4, nonce | 24 bytes | 24 bytes, required | `bstr .size 24` | SAME |
| F6 | Bake key 5, content key | optional, 32 bytes | optional, 32 bytes | optional, 32 bytes; present means public media | SAME |
| F7 | Bake key 6, fetch hints | optional, one or more text strings | optional, non-empty, all text | `? [+ tstr]` | SAME |
| F8 | Bake keys 7, 8 | not written, never reused, outside format | not allowed (Shape) | not written, never reused | SAME |
| F9 | Bake key 9, `text` | hash, required | **not allowed**: the allowed set is 0 to 6, so every bake with key 9 is refused and a bake without it passes | hash, required ("0 to 4 and 9 required") | DIFFERENT: both texts against the code; NEW says so at line 896 |
| F10 | Bake is a public act | yes (prose) | not checked: `chain.rs` checks publicness for the encryption key only; a private bake passes the format | yes (line 750) | DIFFERENT: code; neither text gives the answer word for a private bake |
| F11 | Key delivery key 0 | hash | hash, required | hash | SAME |
| F12 | Key delivery key 1 | 32 bytes | 32 bytes, required | `bstr .size 32` | SAME |
| F13 | Key delivery key 2 | `? true` | only `true`, else Shape | `? true` | SAME |
| F14 | Encryption key key 0, version | uint, 0 invalid | uint, 0 refused | uint, 0 invalid | SAME |
| F15 | Encryption key key 1, previous; version rule | absent only at 1; 1 with it, later without it invalid | same test (`version_of`), refused as Shape | same, invalid | SAME (the code gives every refusal one word, see §4) |
| F16 | Encryption key key 2 | `enc-key` | `EncKey::from_value` | `enc-key` | SAME |
| F17 | Encryption key public | rule 8 | `chain.rs` line 637 | rule 8 | SAME |
| F18 | `enc-key` scheme | `4 / hash` | `Uint(4)` or a 32-byte hash; any other refused | `4 / hash`; 1 to 3 never encryption keys (rule 4) | SAME |
| F19 | X-Wing key length | 1216, else invalid | 1216, else Shape | 1216, else invalid | SAME |
| F20 | `sealed` | `[ to: [* hash], locked-act: bstr ]` | same (`Sealed::decode`) | same | SAME |
| F21 | `locked-act` content | `[ [+ capsule], bstr .size 24, bstr ]`, not itself locked | same; capsule count must equal `max(len(to), 1)` | same; one per `to` entry or exactly one for empty `to` | SAME |
| F22 | `capsule` | `[ bstr .size 1120, bstr .size 48 ]` | same | same | SAME |
| F23 | Wrap key and nonce | `tagged_hash("MOR/sealed/wrap", ss)`, 24 zero bytes | `wrap_key`, `ZERO_NONCE` | same | SAME |
| F24 | `contents` | `[ act: bstr, ? key: bstr .size 32 ]` | same; key present for a public act refused after opening | same | SAME |
| F25 | Opening order | step 4 checks the inner act by frame rules 1 to 3 and this part's rules 4 to 7 (signature among them) | `open`: capsule by position, decapsulate, unwrap, unlock, decode, open the act, public-with-key, addressing; "the inner act's signature is judged by the caller" | as the code; signature after delivery | DIFFERENT: CURRENT against code and NEW |
| F26 | Addressing | identity named in inner `to`; bare key: no `to` | same | same | SAME |
| F27 | Tags of this part | `MOR/work`, `MOR/sealed/wrap` | `hash::tag::WORK`, `envelopes::tag::WRAP` | same two | SAME |
| F28 | Other tags in the code | none | `EncKey::pickup_tag` hashes under `MOR/transport/pickup`, a relay-transport cMIP's tag, inside the core library | none; NEW says the part defines two tags | DIFFERENT: code only |
| F29 | X-Wing lengths | 1216, 1120, 32 | `PUBLIC_LEN` 1216, `CIPHERTEXT_LEN` 1120, shared secret `[u8; 32]` | 1216, 1120, 32 | SAME |
| F30 | The lock | XChaCha20-Poly1305, no AD | `lock.rs`, empty AAD, 16-byte tag | same (line 894; new frame line 90) | SAME |
| F31 | Types defined | 0, 1, 4 | 0, 1, 4 **and 5** (`types::VOW`, decoded by `vow.rs`) | 0, 1, 4 | DIFFERENT: code; the vow was dropped by decision, so the code is behind |
| F32 | Types 2, 3 | undefined, never reused | refused (`_` arm) | undefined, never reused | SAME |
| F33 | Header lines V1 to V5 | as listed | no code found in `core/src` for these lines | identical | SAME (texts) |

Two smaller notes on the code. The module comment at the top of `envelopes.rs` still says the container is signed by a one-time key (draft 9); the `Sealed` comment below it says the opposite, which is right. `EnvError::Addressing` and `seal` cite "rule 10" for addressing, where both texts have it under rules 11 and 12.

## 3. Citations

### 3a. CURRENT citations of Envelopes outside lines 1057 to 1339

Section numbers like §4.2, §4.3, §4.5, §4.7, §4.8, §4.12 and "§2, Invalid" do not exist in NEW, whose §4 has titled subsections and no numbers. Where the content is there, the verdict is LANDS, and the pointer still has to be rewritten.

| # | Line | Cites | Relies on | Verdict |
| --- | --- | --- | --- | --- |
| 1 | 46 | rule 6 | a hint decides nothing | LANDS, rule 6 |
| 2 | 93 | §3 | `enc-key` as the `mkey` form | LANDS, §3 Envelopes' conventions, `enc-key` (line 738) |
| 3 | 95 | §3 | the work hash | LANDS, §2 (line 722), tag at §3 (line 736) |
| 4 | 109 | rule 9 | a new key per object | LANDS, rule 9 |
| 5 | 138 | rule 6 | the hint is never load-bearing | LANDS, rule 6 |
| 6 | 159 | rule 27 | a relay's part with two copies | LANDS, rule 27 |
| 7 | 172 | §6; §9 | the running-summary vectors | LANDS, §6 (line 895) |
| 8 | 176 | rule 5 | non-canonical text invalid, for every act | LANDS IN THE FRAME, §3 Text in an act (line 58); NEW's rule 5 now covers only this part's strings |
| 9 | 176 | rule 4 | an unimplemented scheme makes an act unchecked | DOES NOT LAND: NEW rule 4 has no such branch; the new frame (lines 35, 111) says no act is unchecked for its scheme and scheme 3 or a hash is invalid |
| 10 | 176 | §2, "Invalid" | an applicable invalid stands over what cannot be read | LANDS, the answers paragraph (line 884) and rule 30 |
| 11 | 209 | type 4 | the encryption key needs no text | LANDS, type 4 and line 746 |
| 12 | 209 | rule 8 | the encryption key is of Identity's kind | LANDS IN THE FRAME, §4 `text` (line 154); NEW rule 8 no longer calls it of Identity's kind |
| 13 | 209 | §3 | the field by which an act finds its text | LANDS, type 0 key 9 and line 746 |
| 14 | 274 | §5 | task 11 asked through the anchoring | LANDS IN THE FRAME, §6 (line 227), as Agreements' |
| 15 | 276 | §5 | how an anchoring is named; what its Module accepts and produces | DOES NOT LAND: gone from Envelopes; the new frame points to Agreements, task 11 (lines 227, 257) |
| 16 | 325 | rule 26 | homes and keepers are relays | LANDS, rule 26 |
| 17 | 332 | rule 26 | a relay's identifier is its operator's | LANDS, rule 26 (and new frame §9, line 259) |
| 18 | 334 | §6 | vectors | LANDS, §6 |
| 19 | 451 | rule 15 | a fork of `objects` as Envelopes reads it | LANDS, rule 15, "Chains in `objects`" |
| 20 | 589 | §4.3 | private acts, keys in sealed containers | LANDS, rules 11 and 12 |
| 21 | 695 | §4.7 | delivery is the signer's interest | LANDS, rule 29 (stated cost) |
| 22 | 697 | §4.12 | the encryption key's theft window | LANDS, rule 15 (stated cost, line 843) |
| 23 | 705 | §4.3 | what a private act is | LANDS IN THE FRAME, §3 Public and private (lines 41, 140); delivery in rule 11 |
| 24 | 1342 | "Envelopes, rule n" | the numbering | LANDS: numbers 4 to 31 kept |
| 25 | 1352 | rule 15 | forks | LANDS, rule 15 |
| 26 | 1352 | §4.2 and §4.3 | private acts | LANDS, §4 Public and private, rules 8 to 12 |
| 27 | 1352 | §2 | the bake | LANDS, §2 Bake |
| 28 | 1398 | §4.2 and §4.3 | private by default | LANDS, as 26 |
| 29 | 1557 | rule 11 | the receipt's signer may seal it | LANDS, rule 11 |
| 30 | 1590 | §4.7 | an ordinary message to the inbox route | LANDS, rule 29 (client conformance) |
| 31 | 1618 | "Envelopes, rule n" | the numbering | LANDS |
| 32 | 1628 | rule 15 | forks | LANDS |
| 33 | 1628 | rule 26 | relays | LANDS |
| 34 | 1628 | §3 and §4.5 | the bake and its chain, which Terms may name | DOES NOT LAND for the chain: NEW says "this part defines no chain named in `objects`" (line 745) and leaves the baker's chain open (line 897); the bake itself lands, type 0 |
| 35 | 1628 | task 11 | the anchoring task | DOES NOT LAND: Agreements' now (new frame line 215) |
| 36 | 1632 | §2 | the bake | LANDS |
| 37 | 1679 | rule 6 | `refs` and hint | LANDS |
| 38 | 1686 | rule 26 | a keeper's identifier | LANDS |
| 39 | 1686 | §5 | an anchoring named by its Module and parameters | DOES NOT LAND |
| 40 | 1686 | task 11; §6 | how the 32 bytes name an anchoring | DOES NOT LAND |
| 41 | 1739 | rule 5 | every text string anywhere in an act is canonical | LANDS IN THE FRAME, §3 Text in an act |
| 42 | 1754 | §4.8 | a knot to the bake | LANDS, §4 The media; the knot is the new frame's §3 Order (line 133) |
| 43 | 1755 | §4.5 | a knot to the bake's chain; what follows from the act named is Envelopes' | DOES NOT LAND: NEW defines no bake chain |
| 44 | 1999 | §5 | how Terms name their anchoring | DOES NOT LAND |
| 45 | 2006 | "Envelopes, rule n" | the numbering | LANDS |
| 46 | 2012 | §3 | the bake carrying a rule's binary | LANDS, type 0 |
| 47 | 2012 | rule 30 | what a client does under a lacking specification | LANDS, rule 30 |
| 48 | 2016 | §2 and §3 | media type and bake | LANDS, §2 |
| 49 | 2024 | rule 30 | an act naming a non-specification | LANDS, rule 30 |
| 50 | 2025 | rules 26 and 29 | a running relay is its operator's | LANDS |
| 51 | 2109 | §3 | the bake's field 0 | LANDS, type 0 key 0 |
| 52 | 2109 | §5 | the socket of task 5 | LANDS, §5 |
| 53 | 2111 | §3; §6 | the key-exchange specification | LANDS, line 738; §6 line 893 |
| 54 | 2113 | rules 26 and 29 | a relay's operator and policy | LANDS |
| 55 | 2119 | §3 | the bake carrying the binary | LANDS, type 0 |
| 56 | 2119 | §3 | the work hash | LANDS, §2 (line 722) |
| 57 | 2145 | rule 30 | undefined type or off-format payload is not an act of that layer | LANDS IN THE FRAME, §3 Closed formats (line 38) and §5 (line 164); NEW rule 30 no longer says it |
| 58 | 2232 | §3 | the key-exchange specification for sealing | LANDS, line 738 |

### 3b. "Envelopes" in the new frame, Identity and Text (lines 1 to 711)

| # | Line | Relies on | Verdict |
| --- | --- | --- | --- |
| 1 | 19 | Envelopes is layer 2 | LANDS, §2 Envelope |
| 2 | 23 | Envelopes stacks on Text and Identity | LANDS, §1 (line 716) |
| 3 | 27 | every client implements Envelopes | LANDS, rule 31 |
| 4 | 46 | rule 6 | LANDS, rule 6 |
| 5 | 67 | `mkey` as Envelopes' encryption key | LANDS, line 738 |
| 6 | 67 | `mwork` (Envelopes) | LANDS, §2 work hash |
| 7 | 90 | the content key of a media object, new for every object "as Envelopes says" | LANDS, rule 9 (the term "media object" is undefined in NEW: §5) |
| 8 | 113 | what a relay does with the other copy | LANDS, rule 27 |
| 9 | 123 | vectors with Envelopes' | LANDS, §6 line 895 |
| 10 | 140 | how a private act's key reaches recipients | LANDS, rule 11 |
| 11 | 154 | an act of Envelopes reaches its text by the field its format gives | LANDS, line 746, type 0 key 9 |
| 12 | 154 | the encryption key needs no text (Envelopes, type 4) | LANDS, type 4 (wording: §5) |
| 13 | 212 | task 5 is Envelopes' | LANDS, §5 |
| 14 | 231 | acts of Envelopes carry header lines | LANDS, header section (with the encryption key excepted in NEW: §5) |
| 15 | 261 | vectors | LANDS, §6 |
| 16 | 324 | a fork of `objects` as Envelopes reads it | LANDS, rule 15 |
| 17 | 493 | delivery is the signer's interest (Envelopes) | LANDS, rule 29, which cites Identity, rule 12 back (§5) |
| 18 | 495 | the encryption key's theft (Envelopes) | LANDS, rule 15 stated cost |
| 19 | 503 | a private link's key delivered as Envelopes says | LANDS, rules 8 and 11; but such a key delivery reaches no Text act (§5, needs a choice) |
| 20 | 154 | Envelopes, Money, Agreements, Development MUST reach a Text act | LANDS, §1 and line 746 |

## 4. Answer words

| Situation | CURRENT | NEW | Note |
| --- | --- | --- | --- |
| An act whose signature names a scheme by hash (or scheme 3) | unchecked, where no other applicable rule fails (rule 4; §2 Unchecked; old frame line 176) | invalid (new frame lines 111, 162) | Rests on the new frame's two founding schemes, `docs/decisions.md`, 18 to 20 December, to check. |
| A sealed container whose inner act opens and matches its outside but whose signature fails | the container delivers nothing (step 4 includes this part's rule 4), the inner act is not held through it: unchecked | delivered; the inner act is then checked as any act: invalid | The code does as NEW. |
| Two bakes carrying one work hash | no rule; no word | "a verifier MUST show that they carry one work" | Not one of the frame's words as written; reads as shown. |
| A bake carrying key 9 / a bake lacking key 9 (code against both texts) | valid / not an Envelopes act | valid / not an Envelopes act | The code refuses the first and accepts the second. |
| An encryption key of version 0, or an X-Wing key of the wrong length (code against both texts) | invalid | invalid | The code refuses it with the same error as an off-format map; it gives no separate word for "invalid" and "not an Envelopes act". |
| An Envelopes act of type 5 (code against both texts) | not an Envelopes act | not an Envelopes act | The code decodes it as a vow. |

No other situation was found where the two texts give different words. A private bake has no stated word in either text (see §5, needs a choice).

## 5. What needs no choice

1. **Bare "§5" meaning the frame's.** Rule 12 ("nothing of §5 rests on that name"), rule 26 ("its refusal is no answer of §5") and rule 27 ("nothing a relay does changes an answer of §5") mean the frame's §5; this part's own §5 is the task. Write "the frame's §5", as Identity and Text do.
2. **Rule 32's citation.** "(rules 3 and 4; the frame, §5, unchecked)" reads as this part's rules 3 and 4; it means Text's. Write "Text, rules 3 and 4".
3. **"Counting encryption key" used before it is defined.** It is used at §3 "Sealing" (line 743) and rule 11 (line 832), and put in bold only in rule 15 (line 842). The frame says a bold term is defined where it first appears (line 51). Define it at its first use, or in §2.
4. **"Media object" used and never defined.** NEW's §2 defines media and locked media, not a media object; the term is still used in rule 9 (line 828), in rule 29's stated cost (line 871), and in the new frame's line 90. Use "locked media" or "media", or define it.
5. **"Deposited" and "lodged".** §2's bake says its signer "deposited" the bytes; rule 24 says "lodged", which is the frame's verb (line 243). Use "lodged".
6. **`XWING` named as the scheme.** Line 738 ("Scheme 4 is `XWING`") and rule 4 ("is `XWING`, scheme 4") use `XWING` as the scheme's name, while §6 (line 893) defines `XWING` as the SHA-256 of the draft's revision 11. The scheme field carries 4, never that hash. Write "Scheme 4 is X-Wing, pinned by `XWING`".
7. **Circular citation.** New Identity, rule 12 (line 493) says delivery is the signer's interest and cites "(Envelopes)"; NEW rule 29 (line 871) says the same and cites "(Identity, rule 12)". Keep the statement in one place and cite it from the other.
8. **The frame says every Envelopes act carries header lines.** New frame line 231 has no exception; NEW type 4 says "it carries no header lines" (line 784, and line 808). The frame's §4 (line 154) already excepts the encryption key for `text`; §7 needs the same exception.
9. **"The act that delivers an encryption key".** New frame line 154 uses this phrase for type 4, which publishes the key; "delivers" is the word for a key delivery, type 1. Write "publishes".
10. **Rule 26's "roles the frame names (§7)".** The frame's §7 (line 243) says homes and keepers are relays in roles that Identity and Agreements name. Fix the wording to match.
11. **Rule 31's "nothing of this part is required of a client beyond its three types, scheme 4 and the lock".** Read alone, it seems to clash with the client-conformance rules 9, 21, 22 and 29. The context is adoption, so say what is meant: no media type and no other key-exchange scheme is required.
12. **Rule 12's last clause on held bytes.** "The recipient holds no act and no key from it" sits beside "what the recipient holds of the inner act's bytes, if anything, is what it is to the frame". The answers paragraph says the inner act of a failed container is unchecked, not held through it. Keep that and drop the second clause, or say it means bytes the recipient got some other way.

No stray "(open: the lead)" is already answered by the text. All three (lines 896 to 898) are below.

### What needs a choice

1. **The bake's key 9 and the code** (line 896, open: the lead). Both texts require key 9; the code allows keys 0 to 6 only. The data file says the key number is "as the code has it", but the code has none.
2. **The baker's rights chain** (line 897, open: the lead). NEW defines no chain for a bake. Current Agreements (lines 1628, 1755) relies on "the bake and its chain" and on a knot to the bake's chain, which do not land (§3a, 34 and 43).
3. **A key delivery whose target reaches no Text act** (line 898, open: the lead). A key delivery for an Identity act, such as a private link, is not valid under the frame's §4, while new Identity, rule 17 and NEW rule 8 route that key through Envelopes; NEW's §1 ("Every act of this part but the encryption key reaches a Text act") is not true for that case. The text gives an answer (not valid); whether that answer is wanted is the choice. CURRENT has the same answer.
4. **The answer for a private bake.** Both texts say a bake is a public act; neither gives the word for one that is private (invalid, as for the encryption key, or not an Envelopes act); the code accepts it.
5. **Rule 12's signature step.** Moving the signature check from opening to after delivery changes the answer (§4). It matches the code, but it is a change from CURRENT.
6. **Rule 21 marked client conformance.** CURRENT did not mark it. CLAUDE.md asks that such markings not be changed quietly.
7. **Rule 29's SHOULDs.** "Where its recipients fetch" replaces CURRENT's counterparty's declared inbox route, and the SHOULD to lodge locked media where the bake's hints say is new.
8. **Rule 15's bake clause.** "A verifier MUST show that they carry one work, and MUST NOT pick between them" is new, and "show" is not one of the frame's words.
9. **The marker *A relay's.*** (rules 26, 27, 29). The frame defines only *client conformance*. Define this marker or drop it.
10. **Rule 9 widened** to nonces, container keys and capsule randomness.
11. **Rule 11's MUSTs** became statements.
12. **Rule 31's additions**: a relay program MAY refuse containers or locked media; a media type counts only once adopted.
13. **Task 5 narrowed**: no media type reads anything outside the work and the bake's fields.
14. **Rule 30's "and for no other".**
15. **The vectors' split** between summaries that are final now and the three-act sequence fixed at the freeze is gone (line 895).
16. **For the code, not the text:** type 5 (vow) still decoded; the code does not tell "invalid" from "not an Envelopes act"; the `MOR/transport/pickup` tag sits in the core library; the stale module comment.

## 6. Summary counts

- **Rules 1 to 32:** FOUND same 13 (5, 6, 8, 17, 18, 19, 22, 23, 24, 26, 27, 28, 30); FOUND different 8 (4, 9, 11, 12, 15, 21, 29, 31); THE FRAME'S 11 (1, 2, 3, 7, 10, 13, 14, 16, 20, 25, 32); DROPPED with decision 0; DROPPED without decision 0.
- **Unnumbered items (75):** FOUND same 51; FOUND different 10 (U2, U6, U9, U15, U23, U43, U59, U67, U72, U73); THE FRAME'S 10 (U4, U5, U7, U8, U19, U21, U24, U31, U32, U50); DROPPED with decision 3 (U66, U68, U69: task 11 and the anchoring, to Agreements); DROPPED without decision 1 (U1: the italic citation note).
- **Format rows (33):** SAME 28; DIFFERENT 5 (F9 bake key 9, F10 bake publicness unchecked in code, F25 opening order CURRENT against code and NEW, F28 code's transport tag, F31 code's type 5).
- **Citations, CURRENT outside the chapter (58):** LANDS 44; LANDS IN THE FRAME 6 (8, 12, 14, 23, 41, 57); DOES NOT LAND 8 (9, 15, 34, 35, 39, 40, 43, 44).
- **Mentions in the new frame, Identity and Text (20):** LANDS 20, with notes at 7, 12, 14, 17 and 19.
