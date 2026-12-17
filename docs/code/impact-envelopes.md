# Impact sheet: Envelopes and the frame's §3, against main

*17 December 2026. Written by a session working for the codemeister of MOR. It is a record of work, not a decision. Nothing here was decided by Nobody, allegedly. Every statement carries one mark:*

- *[traced]: read in the file and at the line named;*
- *[counted]: produced by a script, whose command and output are in the appendix;*
- *[inferred]: a reading of what the code or the text implies.*

*Nothing in the repository was run to change it, and no generator was run. The only file this session adds is this one.*

**The wish**, quoted from `docs/decisions.md` on main, "Current wish": "We’re working towards a final draft." (Nobody, allegedly, 10 December 2026, 16:59)

**What the lead asked**, quoted from the codemeister's prompt: "Cut the Envelopes impact sheet first: reading only, no code." It covers "what main's code must change to follow the MIR's Envelopes chapter and the frame's §3 as they stand, and which vectors of which layers move by it."

**The ground.**
- The MIR is `docs/mir/MIR.md` at commit `5676136440c2e1ca6263e1e49bac33fed3d953ba`, the last commit that touches it. Its sha256 is `39e1d9f95dc55e0d82b28257477c78b70b5319a97b1a308dc655769cd1c681e6`, recomputed here and the same as the prompt's.
- Main is at `0ae1ed7576d1dbceda13b403b458cea566c45891`.
- Line numbers below are main's at that commit.

## In plain words

1. The code still reads and writes an inside field the MIR has removed: key 7, the acknowledgements. Bytes that carry it must become "not an act".
2. A bake must now name its text, a Text act, in a new field 9. No bake among the vectors has it, so every bake must be made again, along with the 143 acts that name a bake, directly or through other acts.
3. The vow (Envelopes type 5) leaves the core. Its 5 acts, and the 25 acts that build on them, leave or move to a cMIP.
4. Today the code answers "invalid" in three situations where the MIR now gives other answers. Bytes outside the shape every act has are "not an act". A bake or a key delivery outside its format is "not an Envelopes act". An act carrying `for` is "shown". The code has neither of the first two words, and no reader for `for`.
5. In the verdict vectors, 240 of the pool's 1887 acts change their bytes. They appear in 138 of the 550 cases of the five layers counted. Another 18 Envelopes and Text cases change their answer: 12 to "not an Envelopes act", and 6 to "not an act".
6. Nothing in Development's 62 cases moves. Money, Agreements and Identity move because they use bakes, vows and key 7.
7. The frame's encoding rules (items 1 to 8, the depth limit, the lock and the commitments) already hold in the code. What differs is the answer words, and that the code turns acts away instead of holding them and showing them as invalid.
8. Seven tasks are not the code's to settle alone. They are listed under "Whose decision".

## 1. What was read

- **The MIR:**
  - the frame, §1 to §5;
  - all of Envelopes;
  - Identity's §1, its sentence on `for` and its list of types not defined;
  - Development's §3 field 9, as far as the earlier note's E4 to E7 need.
- **The MIR's reports:**
  - `docs/mir/report.md` (S1, "For the codemeister");
  - `docs/mir/sweep/envelopes.md` and `frame.md`;
  - `docs/lead/notes/2026-12-17-the-sweep-reconciled.md`;
  - `docs/lead/what-stands-now.md`.
- **Code, all of it:**
  - `core/src/`: `act.rs`, `cbor.rs`, `lock.rs`, `text.rs`, `envelopes.rs` with `envelopes/vow.rs` and `envelopes/anchoring.rs`, `chain.rs`, and `agreements_new/check.rs`;
  - `wasm/src/lib.rs`;
  - `core/vectors/check.py`.
- **Code, the parts that touch acks, vows and bakes:**
  - `identity.rs`, `money.rs`, and `agreements/` (`formats.rs`, `view.rs`, `view/owning.rs`, `view/vows.rs`);
  - `verifier2/`.
- **Tests:**
  - every `#[test]` function in `core/tests/*.rs` and `wasm/tests/*.rs`, scanned by script;
  - `core/tests/common/mod.rs`, read whole.
- **Vectors:** every act in `core/vectors/**/*.json`, decoded and opened by script with `check.py`'s own decoder.
- **The earlier note:** `docs/code/mir-marks-for-the-codemeister.md` (branch `claude/pensive-rubin-rociwo`), E1 to E8, checked again in §3 below.

## 2. The entries

### a. The bake's field 9, `text`

**The MIR.**
- Envelopes, §3, "Bake (type 0)", the format, line beginning "9 => hash": `9 => hash             ; text: the act id of the bake's Text act (the frame, §4); its number the scribe's (§6)`.
- Same section, "The route to a text", the sentence beginning "A bake finds its text directly": "A bake finds its text directly, by field 9."
- Same paragraph, the sentence beginning "A bake whose field 9 names": "A bake whose field 9 names an act the verifier holds that is not a Text act reaches no text."
- Same paragraph, the sentence beginning "An act of Envelopes whose route": "An act of Envelopes whose route reaches no text is not valid; where the route runs through an act the verifier does not hold, or holds and cannot open (rule 10), unchecked (the frame, §4)."
- The frame, §3, "Encoding and conventions", "Formats", the bullet beginning "`? n => x` is optional", read with the frame's "Closed formats" in Envelopes, §2: "a payload not in the form §3 gives" is "not an Envelopes act". Field 9 has no `?`, so it is required.

**What the code does today** [traced].
- `core/src/envelopes.rs:500`, `check_act`, the bake arm: `map_fields(p, &[0, 1, 2, 3, 4, 5, 6], "bake: a field its format does not define (fields 7 and 8 are reserved)")`.
- A bake carrying field 9 is refused there as a field the format does not define. One without it is accepted.
- No code anywhere follows a route to a text. There is no answer "not valid" for Envelopes, and `Status` (`core/src/chain.rs:289`) has no "not valid".

**What must change.**
- *In plain words:* every bake must name its Text act, and a verifier must check that it does.
- *Precisely:*
  - allow and require key 9 in the bake arm, as a 32-byte hash;
  - add the route check: field 9 names a held act that is not Text type 0 gives "not valid"; it names an act not held, or one held and not opened, gives "unchecked";
  - give the key delivery its route through its field 0, as "The route to a text" says.
- Field 9's number is set in the MIR ("the scribe's number", Envelopes, §6, the item beginning "The bake's field 9"). It is not the code's choice. The earlier note's mark 1 asked the codemeister to confirm it; the MIR has settled it.

**Which vectors move** [counted].
- **Bytes move.** No bake in any vector file carries field 9.
  - Bakes in `verdicts.json`: 33. Their payload keys: 0 to 4 on 30; 0 to 4 with 7 on 1; 0 to 4 with 8 on 1; 0 to 3 only on 1.
  - Acts whose bytes move, counting every act that names a bake's act id, directly or through other acts: **176** (33 bakes and 143 more).
  - Cases those acts appear in: **85**, namely agreements 57, envelopes 15, identity 4, money 9, text 0, development 0.
- **New acts.** Each bake needs a Text act to name: up to 33, fewer if bakes share one. The codemeister's choice, in "Whose decision", also decides whether those Text acts sit in the bake signer's own line. If they do, the signer's later acts also move [inferred].
- **Answers move.** Envelopes case 25, "a bake with fields 0 to 4 and nothing reserved: valid", keeps "valid" only if it is rebuilt with field 9. As written, without field 9, it becomes "not an Envelopes act" [inferred from the MIR quoted].
- **No Envelopes act** is carried in `agreements-26/` or `agreements-new/` [counted].

**Which tests move** [counted]. 26 test functions mention a bake, in 9 files:
- `agreements_collective.rs` 12;
- `money_price_tag.rs` 4;
- `review_live_work.rs` 3;
- `drafts_after_step_15.rs` 2;
- `agreements.rs`, `envelopes.rs`, `keyless_collective.rs`, `review_announcements.rs` and `vows.rs`, 1 each.

These are lower bounds: the scan reads the test's own body and misses helpers. Bakes are built in the generators at `core/examples/support/verdicts.rs:1442` and in `agreements_26_grammar_v2.rs:949` (`baker_cases`) [traced]. Those generators are not run here.

**WebAssembly.** No name changes. There is no bake builder in `wasm/src/lib.rs` [traced]. → Dubsar.

**Tangled with:**
- **Development**, field 9 of a specification, which the earlier note's E4 covers.
- **Money**, which names bakes ("Rule 23 is not written: Money, rule 2.").
- **Agreements**, whose cases sell through bakes: agreements 5 to 10, where a bake is the act asked about; and 223 to 225, where a bake carries a specification [counted, from the case list].

### b. Inside key 7

**The MIR.**
- The frame, §3, "The act", the note beginning "Inside key 7 is not written": "Inside key 7 is not written, and never reused (the companion, 7.2)."
- The frame, §3, "Every act", **Rule 1. One shape, in deterministic CBOR.**, the sentence beginning "Bytes with a key the shape does not list": "Bytes with a key the shape does not list, outside or inside, are **not an act** (§3)."
- Envelopes, §4.6 "References", the sentence beginning "Rules 17, 18 and 19": "Rules 17, 18 and 19 are not written (the companion, 7.2)."

**What the code does today** [traced].
- `core/src/act.rs`: `Inside` has `acks: Option<Vec<Hash>>`.
  - It is written at lines 344 to 346: `put(&mut m, 7, acks_value(a))`.
  - It is read at lines 569 to 571.
  - `int_map(v, 12, …)` at line 495 accepts keys 0 to 11.
- `core/src/chain.rs:550`, `acks_allowed`:
  - Envelopes and Text acts with acks: invalid;
  - Identity, Money and Agreements acts with acks: allowed.
- `chain.rs:1984`, `acknowledged`, feeds `Status::Disputed` at lines 2610 and 2613.
- `text.rs:263` refuses acks on a Text act, citing "Envelopes rule 18".
- `identity.rs:959` requires acks on a witness act (type 15).
- `agreements_new/check.rs:222` rejects acks (its E3).
- `core/vectors/check.py:348` (`inside_shape_ok`) accepts keys 0 to 10, so it accepts 7.

**What must change.**
- *In plain words:* key 7 leaves the inside. Bytes that carry it are not an act at all, and every rule that read it goes with it.
- *Precisely:*
  - drop `acks` from `Inside`, `to_value` and `from_value`, and refuse key 7 as a key the shape does not list;
  - remove `acks_allowed` and `acknowledged`, the witness act and the Disputed status they feed;
  - remove the acks readers in `money.rs`, `agreements/formats.rs` (negotiation messages), `agreements/view*.rs` and `text.rs`;
  - make `check.py` refuse 7.
- The test helpers `everyday_act` and `everyday_act_refs` in `core/tests/common/mod.rs` take an `acks` argument. Their 468 + 20 call sites in 25 files lose it [counted]. This is a mechanical change that moves no bytes where the argument was `None` [inferred].

**Which vectors move** [counted].
- Acts carrying key 7 in `verdicts.json`: **35**.
  - 30 use it as working data: Identity type 15 (witness) 20; Money type 3: 6; Money type 0: 2; Agreements type 12: 1; Agreements type 18: 1.
  - 5 test its refusal: Text type 0: 3; a cMIP reaction: 1; an Envelopes bake: 1.
- **Bytes move**, the working-data acts and their closure: **45 acts**, in **62 cases** (agreements 15, envelopes 4, identity 16, money 27).
  - The 20 witness acts are not rewritten. Identity's "Types 11, 15 and 16 are not defined" removes their type too.
- **Answers move**, the refusal acts: 6 acts appear in 7 cases.
  - Envelopes cases 6, 9, 10 and 11, and text case 9, go from "invalid" to "not an act".
  - Envelopes case 12, "a witness act acknowledging the same post: valid", goes from "valid" to "not an act".
  - Envelopes case 5 holds one of these acts but asks about another. Its answer changes only by the word of h3, but the act it holds can no longer be held as an act [counted, mode `list-key7`; the answer inferred].
- Outside `verdicts.json`:
  - `agreements-26/invalid.json`, case 15 ("held: Terms whose body names a Text act (Text draft 11, type 0, field 0 a text string) that carries `acks`, which its own Text draft makes invalid", answered invalid, 5.2.2): 1 act with key 7;
  - `agreements-new/invalid.json`, case 13 ("act: carries acks", rejected E3): 1 act.
  - What those cases answer is the Agreements sheet's to say. See reading (e) in §5.

**Which tests move** [counted].
- 21 test functions name acks or witnesses: `drafts_after_step_15.rs` 8; `agreements_collective.rs` 4; `chain.rs` 4; `agreements_draft_10.rs` 2; `vows.rs` 2; `private_links.rs` 1.
- `core/tests/act.rs`'s `full_inside` helper builds an inside with `acks: Some` [traced].
- 32 lines write `acks:` as a field: 9 in examples, 3 in src, 15 in tests, 5 in wasm/src [counted].

**WebAssembly.** `describeAct` returns `acks` (`wasm/src/lib.rs:338`, 393 to 395), and `makeEveryday` takes `acks` (lines 930 and 989) [traced]. Both lose it. → Dubsar.

**Tangled with:**
- **Identity**: the witness act, which the MIR no longer defines, and the code's "disputed" by acknowledgement, which has no ground left in the MIR [inferred: no "acknowledg" in the MIR, by grep].
- **Money**: receipts and claims citing acks (`money.rs`, around lines 196 to 219).
- **Agreements**: negotiation messages (`agreements/formats.rs`, lines 3388 to 3446).

### c. Envelopes type 5, the vow

**The MIR.**
- Envelopes, §3, "Types defined by Envelopes", the sentence beginning "Types 2, 3 and 5": "Types 2, 3 and 5 are not defined, and no such number is reused."
- Envelopes, §2, "**Not an Envelopes act**", the sentence beginning "bytes claiming a type of this part": "… a type this part does not define (2, 3 and 5 among them) …"
- The companion, 7.2, quoting him: "Yes, it is not an envelope. It’s agreement for a specific case. It’s a cMIP. But, we keep the contest, and we apply it to all agreements" (the ledger, "The header's lines, one by one", 29 November, 10:36 to 10:38).

**What the code does today** [traced].
- `envelopes.rs:51` defines `VOW = 5`, and `check_act` decodes it at line 522.
- `envelopes/vow.rs` (106 lines) holds the payload `{0 words, ? 1 [cMIP, params]}`.
- `agreements/view/vows.rs` reads vows, and wasm's `vowContestPayload` (line 1885) builds the contest, Agreements type 14.

**What must change.**
- *In plain words:* the core stops knowing what a vow is. Type 5 of Envelopes answers "not an Envelopes act".
- *Precisely:* remove the `VOW` arm and `envelopes/vow.rs`. In Agreements' view, what sold through a vow waits on the cMIP that the companion's quote gives it, and the contest stays.

**Which vectors move** [counted].
- **Bytes move:** 5 vow acts, and the 25 acts that build on them: **30 acts**.
- **Cases:** **12**, namely agreements 79, 144 and 157, and money 16 to 22, 102 and 103.
- Three of these acts also carry key 7, so b and c overlap there.
- No vow is carried in `agreements-26/` or `agreements-new/`.

**Which tests move** [counted].
- 29 test functions name vows: `vows.rs` 12 of its 13; `agreements_collective.rs` 6; `review_announcements.rs` 4 (the whole file); `purchase_contest.rs` 3; `review_live_work.rs` 2; `read_publication.rs` 1; `vectors.rs` 1.
- The generators name `types::VOW` in `verdicts.rs` (twice), `s7j.rs`, `s7r.rs` and `scenario9.rs`.

**WebAssembly.** `vowContestPayload` is Agreements', and waits for that sheet. → Dubsar.

**Tangled with:** **Agreements**, which keeps the contest "for all agreements"; and **Money**, which uses vows in sales (money 16 to 22).

### d. "Not an act" for bytes outside the shape

**The MIR.**
- The frame, §3, "Every act", the paragraph beginning "A verifier checks the rules below": "Bytes that fail rule 1 or 2 are not an act; an act that fails rule 3, or Envelopes, rule 5 or 7, is invalid, whichever the verifier finds first; …"
- **Rule 2. No deeper than 128 levels.**, the sentence beginning "Bytes that nest deeper": "Bytes that nest deeper are **not an act**, for every verifier."
- The frame, §5, the item beginning "**Not an act**": "**Not an act**: bytes outside the shape every act has (§3, rules 1 and 2), said with no layer's name."

**What the code does today** [traced].
- `act.rs:48` and `49`: `ActError::Cbor` displays "not deterministic CBOR: …", and `ActError::Shape` displays "not in the Envelopes' shape: …". That is a layer's name.
- `Verifier::add` and `add_with_key` (`chain.rs`, around line 572) return the error, and the act is not held.
- No `Status` says "not an act".
- The verdict test (`core/tests/vectors.rs:321`) maps every act that `add` refuses to "invalid".
- `check.py:495` answers "invalid" for an act that does not open.
- `cbor.rs:87` and `:115` say "Invalid for every verifier (Envelopes rule 1a, F91)".

**What must change.**
- *In plain words:* where the bytes are not an act, say "not an act", with no layer's name.
- *Precisely:*
  - give the error a "not an act" word;
  - say the shape error without "Envelopes'";
  - give the verdict test and `check.py` the answer "not an act" for cases of rules 1 and 2;
  - correct the comments.
- The decoding itself does not change (§f).

**Which vectors move** [counted]. No bytes move.
- **Answers:** the 6 key-7 cases of entry b whose answer changes, and nothing else in `verdicts.json`. The pool holds no act refused for depth or shape apart from key 7.
- **Words:** `open-act.json` keeps its result word `shape` and `cbor`. Its case "an unknown inside key (11)" needs a new `why`, because key 11 is now listed: its value `0` is the wrong kind, not an unknown key [traced; generator line `core/examples/gen_vectors.rs:425` to 427].

**Which tests move** [counted]. The test files that assert `ActError::Shape`, `ActError::Cbor` or `EnvError::Shape` hold 14 such lines between them: `act.rs` 9, `vectors.rs` 4, `refs_f272.rs` 1. They move only if the error's form changes.

**WebAssembly.** The text that `add` and `addWithKey` throw changes, and `Verifier.status` may need a new string. → Dubsar.

**Tangled with:** every layer, since this answer is the frame's.

### e. The bake, and every Envelopes act, outside its format

**The MIR.**
- Envelopes, §2, "**Not an Envelopes act**", the sentence beginning "bytes claiming a type of this part": "**Not an Envelopes act**: bytes claiming a type of this part that fall outside its formats: a type this part does not define (2, 3 and 5 among them), a payload not in the form §3 gives, a bake carrying field 7 or 8."
- Envelopes, §3, "Bake (type 0)", the note beginning "fields 7 and 8 are not written": "fields 7 and 8 are not written, and never reused: a bake carrying either is outside its format".
- Envelopes, §4.11, **Rule 30. Nothing under a specification the client lacks.**, the sentence beginning "An act whose type its specification does not define": "… is **not an act of that layer** wherever that specification is implemented (the frame, §3 and §5); a verifier that does not implement the specification answers unchecked."

**What the code does today** [traced].
- `envelopes.rs:494` to 525 returns `EnvError::Shape` for:
  - every bake outside its fields;
  - types 2 and 3 (line 523);
  - a key delivery without its key;
  - an encryption key under scheme 1.
- `chain.rs` around line 638 stores the error as `format`. `status_cx` around line 2526 turns any `format` error into `Status::Invalid`.
- The comment at `envelopes.rs:499` still says "a bake carrying either is invalid".

**What must change.**
- *In plain words:* an Envelopes act whose payload falls outside its format is "not an Envelopes act", not "invalid".
- *Precisely:*
  - split `EnvError::Shape` into two outcomes. One is outside the format, answered "not an Envelopes act". The other is the encryption key's version and X-Wing length errors, which the MIR keeps as invalid (Envelopes, §2, "**Invalid**": "an encryption key of version 0, of version 1 carrying field 1 or of a later version without it, or an X-Wing key of another length than its scheme's (§3)");
  - give `Status` that word, said with the layer's name.
- The same split falls on Text, Identity, Money and Agreements, by the frame's "Closed formats". That is their sheets' work, noted here only for the count.

**Which vectors move** [counted]. No bytes move. **Answers move**, from "invalid" to "not an Envelopes act", in 12 Envelopes cases:
- 17 to 22: type 3, retired;
- 23 and 24: a bake carrying field 8 or field 7;
- 26: type 2, retired;
- 27: a bake without its nonce;
- 29: a key delivery carrying no key;
- 32: an encryption key under scheme 1.

Case 31 (an X-Wing key of 1215 bytes) and case 33 (a private encryption key) stay invalid, as the MIR says.

Every bake not rebuilt with field 9 would join these, since its required key is missing [inferred].

The same rename in other layers covers 14 cases: text 2 and 11 to 16; identity 44, 86 and 87; money 6; agreements 192, 213 and 232. This is [inferred] from the code's own error text, collected by the probe in the appendix.

**Which tests move** [counted]. Ten test files assert `Status::Invalid`, in 65 lines: `chain.rs` 21, `drafts_after_step_15.rs` 13, `money_price_tag.rs` 8, `agreements_collective.rs` 6, `money_f295.rs` 5, `private_links.rs` 4, `agreements_draft_14.rs` 4, `agreements_draft_10.rs` 2, `keyless_collective.rs` 1, `vectors.rs` 1. Which of these lines test a format failure was not separated [not counted].

**WebAssembly.** `Verifier.status` gains a word (`wasm/src/lib.rs:1520` to 1531). → Dubsar.

**Tangled with:** every layer, through the frame's "Closed formats".

### f. The frame's §3, rule by rule

- **Encoding, items 1 to 8: holds** [traced, `core/src/cbor.rs`]:
  - item 1, shortest forms;
  - item 2, definite lengths;
  - item 3, sorted, distinct keys;
  - item 4, preferred floats;
  - item 5, UTF-8;
  - item 6, depth over 128 refused as `TooDeep`, with tags counted one level down;
  - item 7, one item only;
  - item 8, two-byte simple values below 32 refused;
  - a final re-encoding check.
- **"Tags and simple values are allowed by the encoding and carried as they are, a tag's content decoded and checked as any item (its text strings are text fields: Text)…": holds.** `text.rs`'s `check_value` walks into tags [traced].
- **The outside's shape, keys 0 to 6: holds.** `Outside::from_value` accepts keys 0 to 6 only [traced]. `check.py` agrees.
- **The inside's shape: differs.** Key 7 is read (entry b). Key 11 is read in Rust but refused in `check.py` (entry g). Everything else holds.
- **`signature = [ scheme: 1 / 2 / 3 / hash, key: bstr, sig: bstr ]`: holds.**
- **"The frame's tags are `MOR/inside`, `MOR/mmr-leaf` and `MOR/mmr-node`.": the code does more.** It also uses `MOR/act`, which the frame's own "The act id" paragraph uses but this list omits. S2's A9 adds it to the list (`docs/lead/notes/2026-12-17-the-sweep-reconciled.md`). This sheet does not settle it.
- **"How it fits together", steps 1 to 3, and "The act id": hold** [traced, `act.rs:728` to 742, `lock.rs`]. On step 3, keeping the copy with the valid signature is a relay's (Envelopes rule 27); the verifier keeps the first copy it is given [inferred; not tested here].
- **"The running summary": holds.** Its vectors are `S(0)` to `S(11)` and `sequence-three-acts.json` [traced; not re-run].
- **The "Every act" paragraph: differs in its words.** The order the code checks in holds: locked hash, then key, then unlock, then commitment, then decode, then shape and text (`act.rs:728` to 742). The answers differ, as in entry d. Also, "an act that fails rule 3 … is invalid … it stays readable as an act" (the frame, §5, the item beginning "**Invalid**"), but the code does not hold an act that fails rule 3 or rule 5. See h4.
- **Rule 1: differs**, in its answer (entry d) and in the list of keys (entries b and g).
- **Rule 2: holds** in what it refuses, and differs in its answer (entry d).
- **Rule 3: holds** in what it checks [traced]. The answer is "invalid" only through the test's mapping of a refused act, because no held act carries it (h4).
- **Rule 4. Position and summary.: holds.** An act with no `prev`, or with more than one entry, is invalid [traced, `status_cx`]. Position and summary are not checked act by act (Envelopes cases 13 and 14, valid).
- **Rule 5. Chains.: holds.** `objects` is parsed as the CDDL gives [traced].
- **§4, "**Rule 6. References.**": holds.** A wrong signer in a ref stays valid (Envelopes case 15) [traced].
- **§4, `text`: differs.** No route is checked anywhere (entry a).

### g. Inside key 11, `for`

**The MIR.**
- The frame, §3, "The act", the CDDL line beginning "? 11 => hash": `? 11 => hash          ; for: the root of the agreement the act is made for (§4); never on an act of`, continued on the next line `; Identity (Identity, §1)`.
- The frame, §4, "**`for`.**", the sentence beginning "The layer the act belongs to": "The layer the act belongs to answers only **shown**, naming the agreement."
- Envelopes, §1, the sentence beginning "An act of Envelopes MAY carry `for`": "An act of Envelopes MAY carry `for` (the frame, §4): Envelopes reads nothing in it, and answers shown, naming the agreement (the frame, §2)."
- Identity, §1, the sentence beginning "Every format of Identity is closed": "Every format of Identity is closed (the frame, §3) and none lists `for` or a route to a text: an act of Identity carries neither (the frame, §4)."

**What the code does today** [traced].
- Rust reads and writes key 11: `act.rs:354` to 356 and 575 to 577.
- A comment at `act.rs:123` says `"Never on an act of Identity" is checked by Identity's layer, not here (Identity, §1).` No code reads `Inside::for_` outside `act.rs` [traced: grep of `\.for_\b` and `for_:`. The `for_` fields in `agreements_new/grammar/` belong to its own Statement type, not to the inside].
- `check.py:348` refuses key 11 as an unknown key.
- No `Status` is "shown".

**What must change.**
- *In plain words:* an Identity act carrying `for` must be refused. An Envelopes act carrying it is answered "shown", naming the agreement. Python must stop refusing the key.
- *Precisely:*
  - in Identity's format check, refuse `for` as outside the format;
  - give Envelopes (and Text, read by the frame) the answer "shown", naming the root, for an act carrying `for`;
  - let `check.py`'s `inside_shape_ok` accept 11 as a 32-byte hash.

**Which vectors move** [counted]. No bytes move. No act in `verdicts.json` carries key 11.
- `agreements-26/` holds 26 acts that carry it: grammar.json 22, invalid.json 2, valid.json 2. They are read by `core/tests/agreements_26_vectors.rs`, in Rust [traced].
- `check.py` does not open those files [traced: its `main` names only `agreements-new/`]. Rust and Python therefore do not yet disagree on any shared vector [inferred].

**Which tests move** [counted]. 3 test functions in `act.rs` assert on key 11: `inside_with_for_round_trips`, `inside_for_of_the_wrong_form_is_refused` and `for_changes_the_act_id`. `inside_for_twice_is_refused` and `inside_key_12_is_refused` hold.

**WebAssembly.** `makeEveryday` has no `for` input, and `describeAct` does not show it (`wasm/src/lib.rs`). A client that acts for an agreement needs both. → Dubsar.

**Tangled with:** **Identity**, which refuses `for`; and **Agreements**, which gives "valid" or "not valid".

### h. Whatever else the reading found

- **h1. The route to a text, across layers.** The frame's §4 `text` paragraph gives every act of Envelopes, Money, Agreements and Development a route to a text. Main checks none [traced]. Only Envelopes' share is in entry a. The rest belongs to each layer's sheet.
- **h2. A key delivery's route.** 4 key deliveries are in the pool [counted]:
  - 2 public ones, envelopes cases 28 and 29, point at Text act `585b3fb98b2f…`, so they reach a text;
  - 2 private ones, in agreements cases 219 and 220, point at acts not in the pool, so their route is "unchecked" [counted; the answer is inferred].
- **h3. "Unknown" and "unchecked".**
  - The frame, §5, the item beginning "**Unchecked**", names the word.
  - The code's `Status::Unknown` (`chain.rs:289` ff.) and the vectors' "unknown" (40 cases: agreements 11, development 1, envelopes 3 (cases 1, 5, 7), identity 6, money 17, text 2) need only the WORD changed [counted].
  - The rail's four words (frame §5, the item beginning "**The rail's four words.**") keep "unknown" for the rail's proof. Money's sheet must keep those apart.
- **h4. An invalid act, held and shown.**
  - The frame, §5, the item beginning "**Invalid**": "it stays readable as an act, and a verifier shows it, with the answer."
  - `Verifier::add` refuses an act whose locked hash, unlock, commitment or text fails, and the act is not held [traced]. The verdict test maps the refusal to "invalid" (`vectors.rs:321`).
  - Four cases go through that mapping: envelopes 8, and text 1, 17 and 18 [counted]. Their answers hold. What differs is how the verifier gets there.
- **h5. A private act with no key.**
  - Envelopes, §4.3, **Rule 10. A private act counts only once opened.**: "until then every such answer is **unchecked**".
  - `act::open` returns `NoKey`, and `add` holds nothing [traced]. `agreements_new/check.rs` answers `Unopened`, citing "Envelopes rule 10" [traced].
  - In main's Verifier, a private act with no key gets no answer, where the MIR gives "unchecked".
- **h6. A private bake.**
  - Envelopes, §3, "Bake (type 0)", the sentence beginning "A bake is an everyday act": "A bake is an everyday act of its signer (Identity, §2), and a public act."
  - `check_act` does not check that a bake is public [traced]. All 33 bakes in the pool are public [counted]. What a private bake answers is reading (h) in §5.
- **h7. Anchoring.**
  - Envelopes, §5, the paragraph beginning "**Anchoring.**": "an anchoring is named by its Module and that Module's parameters" and "The cMIP says how two anchorings on one Module compare".
  - `core/src/envelopes/anchoring.rs` names an anchoring by a cMIP hash and parameters, and fixes the comparison itself (earliest point, as u64), where the MIR gives it to the cMIP [traced]. Six lines use the words "clock" and "time reference" [counted].
  - It is used by `money.rs`, by Agreements' view (keepers, deadlines) and by tests: `vectors.rs:269` and `:584`, `agreements_collective.rs:14806`, `money_rule_15.rs:29`, `verdicts.rs:22`.
- **h8. The pickup tag.**
  - Envelopes, §4.7, the sentence beginning "How a client finds": "How a client finds the key deliveries and sealed containers addressed to it is transport's, which is not specified".
  - `envelopes.rs` defines a tag, `MOR/transport/pickup`, and wasm exports `pickupTag` [traced]. Here the code does more than the text asks.
- **h9. Stale words and citations** [traced or counted]. These are words only, and move no answer:
  - **Envelopes rule numbers cited in strings:** 9 literals, not comments: `chain.rs:638`, `text.rs:263`, and `agreements_new/check.rs` lines 123 to 126, 141, 215 and 216.
  - **Envelopes rule numbers in vector strings:** `verdicts.json` 33 (rule 30 ten times); `agreements-new/invalid.json` 16.
  - Rules 1 to 3, 13 and 20 are now the frame's rules 1 to 4 and 6. Rules 17 to 19 and 23 are not written.
  - **`envelopes.rs:11` and 12** say the container is "signed by a one-time key". The MIR's "Sealed container" step 3 says "The container carries no key of its own and no signature".
  - **wasm's `openMedia`** cites "Envelopes rule 14", which is now rule 21.
  - **`core/tests/review_live_work.rs:228`** cites rule 23, as S1's report names.
  - **`core/tests/act.rs`, `the_shape_is_exact`:** "An unknown outside key makes the act invalid".
- **h10. "Contested" and "fork".** The frame, §5, the item beginning "**Fork**", gives the word. `envelopes.rs:283` to 292 calls a forked encryption-key chain `contested` [traced]. The answer word is "fork" [inferred; uses not counted line by line].

## 3. The earlier note's E1 to E8, checked again

| Mark | What it said | Today |
| --- | --- | --- |
| E1 | Inside key 7 is read and written | **Still holds** (`act.rs:344`–346, 569–571) |
| E2 | Inside key 11 is refused | **No longer holds in Rust**, which reads it (`act.rs:495`, 575–577). **Still holds in Python** (`check.py:348`) |
| E3 | Envelopes type 5 is the vow | **Still holds** (`envelopes.rs:51`, 522) |
| E4 | A specification's field 9 is read inline | **Still holds** (`development.rs:273`) |
| E5 | A specification's field 2 is read as pairs | **Still holds** (`development.rs:288`) |
| E6 | `rule-ref` read with four items | **Still holds** (`development.rs:324`) |
| E7 | Where a specification lives | **Still holds** (`agreements/formats.rs:244`, "Development defines none") |
| E8 | A bake outside its format answered invalid | **Still holds** (`chain.rs`, around line 2526; entry e) |

E4 to E7 are Development's, and noted here only as tangles.

## 4. The moves, added up

| Entry | What moves | Acts whose bytes move (closure included) | Cases | Answer only | Word only | Tests (lower bound) | WebAssembly |
| --- | --- | --- | --- | --- | --- | --- | --- |
| a. field 9 | bytes | 176 of 1887, plus up to 33 new Text acts | 85 (agr 57, env 15, id 4, money 9) | env 25, if left unbuilt | — | 26 | none forced |
| b. key 7 | bytes; answers | 45 | 62 (agr 15, env 4, id 16, money 27) | 6 cases (env 6, 9, 10, 11, 12; text 9), env 5 holding one such act; plus 1 in agreements-26, 1 in agreements-new | — | 21, and 488 helper calls | `describeAct`, `makeEveryday` |
| c. type 5 | bytes, or retired | 30 | 12 (agr 3, money 9) | — | — | 29 | `vowContestPayload` (Agreements') |
| d. not an act | answers | 0 | — | the 6 of b | open-act's `why` for key 11 | ≤ 14 assert lines | error text, a status word |
| e. outside the format | answers | 0 | — | 12 Envelopes cases; 14 more in other layers (theirs) | — | ≤ 65 assert lines | a status word |
| f. the frame's §3 | — | 0 | — | through d and e | — | — | — |
| g. key 11 | answers | 0 in verdicts.json | — | — | — | 3 | a `for` input and output |
| h3. unchecked | words | 0 | — | — | 40 cases | every test naming `Unknown` (not counted) | the status string |
| **a + b + c together** | | **240 of 1887** | **138 of 550** (agr 63, env 15, id 18, money 42; dev 0) | | | | |

Overlaps [counted]: bakes and key 7, 8 acts; vows and key 7, 3 acts; bakes and vows, none. The 550 cases are those of Agreements, Envelopes, Identity, Money and Text. Development's 62 cases and the 6 `mir_hashes` cases name none of these acts.

**What can be one step, what must be apart** [inferred]:
- **One step, words only:** h3 ("unchecked") and h9 (citations and comments). No bytes move, and no answer.
- **One step, answers only:** d and e together with g's "shown". All three add answer words to `Status` and to the verdict test, and none moves bytes. Putting them first means the later byte steps are checked against the new words.
- **Apart, bytes:** b and c each remove a thing other layers read: witness acts in Identity, receipts and negotiation in Money and Agreements, vows in Agreements' sales. Each must wait on, or go with, that layer's sheet.
- **Last, bytes:** a moves the most acts, and its closure overlaps b's and c's. Made after b and c, every act it rebuilds is made once.

**The smallest safe order** [inferred]:
1. words (h3, h9);
2. answers (d, e, g), with `check.py` following in the same step;
3. key 7 (b), with Identity's sheet;
4. the vow (c), with Agreements' sheet;
5. field 9 and the route to a text (a, h1, h2), then the vectors regenerated once.

## For the Dubsar Suite

What the WebAssembly surface (`wasm/src/lib.rs`) changes, apart from the core. Every item is [traced] unless marked otherwise. `wasm/tests/surface.rs` lists 71 names; no Envelopes change forces a name to change [traced].

- **`describeAct`:** its output loses `acks` (lines 338, 393 to 395). It should gain `for` (entry g).
- **`makeEveryday`:** its input loses `acks` (lines 930, 989). It should gain a `for` input (entry g).
- **`Verifier.status`:** its strings change (lines 1520 to 1531). "unknown" becomes "unchecked" (h3), and "not an act", "not an Envelopes act" and "shown" are added (entries d, e, g).
- **`Verifier.add` and `addWithKey`:** the error text they throw changes (entry d). If the Verifier comes to hold invalid acts (h4), what they return changes too.
- **`vowContestPayload` (line 1885):** this is Agreements' type 14. It waits for the Agreements sheet (entry c).
- **`pickupTag`:** it leaves the core if the lead so times it (h8).
- **The `openMedia` comment:** its citation of rule 14 becomes rule 21. This is a word only (h9).
- **Bakes:** no binding builds a bake [traced]. A Dubsar client that builds one must add field 9 and a Text act (entry a) [inferred].

## 5. Whose decision

### The codemeister's

1. **How the new Text acts for bakes are made** (entry a). The MIR says only: `9 => hash             ; text: the act id of the bake's Text act (the frame, §4); its number the scribe's (§6)`. The open questions are one Text act per bake or shared, and whether they sit in the bake signer's own line. *Lean:* a Text act per bake, in a line of its own (a new test identity). That keeps the cascade to the 176 acts counted.
2. **The names in the code for the new answer words.** These are `Status` variants and `ActError`/`EnvError` text. The frame, §5: "Every answer of the core is one of the words below, and no other". *Lean:* the variants spelled as the list's words, `NotAnAct`, `NotAnActOfLayer(layer)`, `Unchecked` and `Shown(root)`, and no other.
3. **Whether `check.py` moves in the same step as Rust.** *Lean:* yes, in every step, so the two checks never disagree on a vector.
4. **The words and citations of h9.** *Lean:* correct them in the first step.

### The MOR lead's

1. **Whether the vow leaves the core before Agreements' cMIP for it exists** (entry c). The companion, 7.2, quoting him: "It’s a cMIP. But, we keep the contest, and we apply it to all agreements". *Lean:* remove it from the core with its 12 cases, and record the contest as Agreements' to carry. The order belongs to the lead, because it ties two layers' steps together.
2. **Whether the witness act, and the code's Disputed status by acknowledgement, leave with key 7** (entry b). Identity: "Types 11, 15 and 16 are not defined, and no such number is reused." *Lean:* yes, in the Identity sheet's step. The owner is the lead because two chapters meet here.
3. **Whether the Verifier holds an act that fails rule 3 or 5** (h4). The frame, §5: "it stays readable as an act, and a verifier shows it, with the answer." *Lean:* hold it and answer invalid. It is the lead's because it changes the core's interface that Dubsar reads.
4. **Anchoring by a Module, the comparison given to the cMIP** (h7). Envelopes, §5: "The cMIP says how two anchorings on one Module compare". *Lean:* the comparison leaves the core. It is the lead's because Money's and Agreements' sheets read it too, and it is not plainly Envelopes' alone.
5. **The pickup tag** (h8). Envelopes, §4.7: "… is transport's, which is not specified". *Lean:* it leaves the core for Dubsar ("MOR is MOR"). Whether a core tag may be removed while Dubsar reads it is the lead's to time.

### Nobody, allegedly's

1. **A bake and `for`.** The frame, §4: "Any act but an act of Identity MAY carry `for`". Envelopes, §3, "Bake (type 0)": "A bake carries no price and names nobody it is made for: an upload only stores." The two can be read against each other (§6, reading a). *Lean:* none here. The words are his, and this sheet settles nothing.
2. **A private act whose inside falls outside the shape** (§6, reading g). The frame, §5: "**Not an act**: bytes outside the shape every act has". The words are his. *Lean:* none.

## 6. Where the text can be read two ways

Settled by none here. Each reading notes whether a verifier's answer changes.

- **(a) A bake carrying `for`.**
  - *One reading:* "names nobody it is made for" says that a bake never carries `for`. A bake carrying it is outside its format, "not an Envelopes act".
  - *The other:* the sentence describes what a bake says. `for` stays allowed, as the frame's "Any act but an act of Identity MAY carry `for`" and Envelopes §1's "An act of Envelopes MAY carry `for`" say, and the answer is "shown".
  - *Lean:* the second, because §1 speaks of every act of Envelopes.
  - *The answer changes:* yes, "not an Envelopes act" or "shown".
- **(b) "Shown" beside "valid", or in its place.**
  - *The question:* is an Envelopes act carrying `for` answered "valid" (Envelopes, §2: "an act in this part's shape and formats that passes the rules") and also "shown", or only "shown" (the frame, §4: "answers only **shown**")?
  - *Lean:* both. "Only" limits what the layer says about the agreement.
  - *The answer changes:* yes, in what a verifier returns for the act.
- **(c) "whichever the verifier finds first".**
  - *One reading:* it orders only the invalid causes (rule 3, rules 5 and 7).
  - *The other:* it also orders "not an act" against "invalid".
  - *Lean:* the first. "Not an act" is said of bytes before they are an act, and the check order ("the outside, then the locked bytes … then the inside's shape and its text") reaches shape before text.
  - *The answer changes:* only for bytes that fail both.
- **(d) A bake outside its format whose signature is broken.**
  - *The question:* is it "not an Envelopes act" or "invalid"? The text gives no order between format and signature. Envelopes case 2 ("invalid, which beats unknown") orders only invalid against unchecked.
  - *Lean:* "not an Envelopes act". The format is the act's claim to be of the layer at all.
  - *The answer changes:* yes.
- **(e) Terms naming bytes that are "not an act".**
  - *The case:* `agreements-26/invalid.json` case 15, whose body names a Text act carrying key 7.
  - *One reading:* the route reaches no text, so "not valid".
  - *The other:* the verifier holds no act by that id, so "unchecked" (the frame, §4: "where the route runs through an act the verifier does not hold, the answer is **unchecked**").
  - *Lean:* "unchecked". Bytes that are not an act are not held as an act.
  - *The answer changes:* yes. That case's answer belongs to the Agreements sheet.
- **(f) An Identity act carrying `for`.**
  - *One reading:* "not an Identity act", by Identity's closed formats ("none lists `for`").
  - *The other:* "invalid", since key 11 is in the frame's shape and the act is an act.
  - *Lean:* "not an Identity act". The sentence ties it to closed formats.
  - *The answer changes:* yes.
- **(g) A private act whose inside fails the shape.**
  - *The question:* for a verifier holding the key, the bytes are "not an act". For one without it, they are an act, unchecked by rule 10. Can "not an act" be said of bytes that are an act to another verifier?
  - *Lean:* yes, each verifier answers from what it holds. This is still listed under his decisions above, because the word is the frame's.
  - *The answer changes:* it differs between verifiers.
- **(h) A private bake.**
  - *One reading:* "and a public act" is a format condition, giving "not an Envelopes act".
  - *The other:* it is a rule like rule 8, giving "invalid". Rule 8 names only Identity acts and the encryption key.
  - *Lean:* none. The code checks neither today (h6).
  - *The answer changes:* yes, between the two words. Today the answer is "valid".

## 7. What could not be read or counted

- **5 private Agreements acts** in `agreements-26/valid.json` (3), `agreements-26/retired/grammar-26-retired.json` (1), `agreements-new/invalid.json` (1) and `agreements-new/valid.json` (1) were not opened: no key in their files opens them [counted, "private, no key found"]. Whether they carry key 7 is not known. 6 insides "do not decode" in those files [counted]. These are cases built not to decode, outside this sheet's subject.
- **The test counts are lower bounds.** The scan reads each test's own body and misses helpers and shared setup. A test may count under several topics.
- **The cascade of entry a** assumes the new Text acts sit outside the bake signers' own lines. If they sit inside them, more acts move. That is not counted.
- **The 14 format failures in other layers (entry e)** are classed by the code's own error text [inferred], not by each layer's MIR.
- **Which `Status::Invalid` assert lines test a format failure** (entry e) was not separated.

## Appendix: the commands and their output

The scripts sit in this session's scratchpad. They are not added to the repository, because "Change no file but the one added" applies. Each one reads and writes nothing. They use `core/vectors/check.py`'s own decoder, unlock and act id, with `unicodedata2==17.0.0` installed outside the repository.

**Acts in each vector file:**

```
$ python3 -I -B count_acts.py /home/user/MOR summary
agreements-26/grammar.json {'acts': 609, 'inside key 11': 22}
agreements-26/invalid.json {'acts': 83, 'inside key 11': 2, 'inside key 7': 1}
agreements-26/retired/checker-26-retired.json {'acts': 11}
agreements-26/retired/grammar-26-retired-p19.json {'acts': 84}
agreements-26/retired/grammar-26-retired.json {'acts': 503, 'inside does not decode': 1, 'private, no key found': 1}
agreements-26/retired/grammar-retired.json {'acts': 28}
agreements-26/retired/retired.json {'acts': 13}
agreements-26/valid.json {'acts': 44, 'inside does not decode': 3, 'inside key 11': 2, 'private, no key found': 3}
agreements-26/waiting/grammar-26-waiting.json {'acts': 35}
agreements-new/grammar.json {'acts': 237}
agreements-new/invalid.json {'acts': 117, 'inside does not decode': 2, 'inside key 7': 1, 'private, no key found': 1}
agreements-new/valid.json {'acts': 46, 'inside does not decode': 1, 'private, no key found': 1, 'private, opened with a key in the file': 1}
sealed.json {'acts': 1, 'private, opened with a key in the file': 1}
verdicts.json {'acts': 1887, 'envelopes type 0': 33, 'envelopes type 1': 4, 'envelopes type 2': 1, 'envelopes type 3': 5, 'envelopes type 4': 4, 'envelopes type 5': 5, 'inside key 7': 35, 'private, opened with a key in the file': 18}
```

**The closures.** An act moves if it names an affected act id anywhere in its outside or opened inside, and the rule is applied again to every act that names one of those. A case counts if any of its acts moves.

```
$ python3 -I -B count_acts.py /home/user/MOR moves
key 7: working 30 by kind {('money', 3): 6, ('identity', 15): 20, ('money', 0): 2, ('agreements', 18): 1, ('agreements', 12): 1} ; testing refusal 5
bake acts 176 cases {'agreements': 57, 'envelopes': 15, 'identity': 4, 'money': 9, 'text': 0} 85
vow acts 30 cases {'agreements': 3, 'envelopes': 0, 'identity': 0, 'money': 9, 'text': 0} 12
key7 working acts 45 cases {'agreements': 15, 'envelopes': 4, 'identity': 16, 'money': 27, 'text': 0} 62
key7 refusal acts 6 cases {'agreements': 0, 'envelopes': 6, 'identity': 0, 'money': 0, 'text': 1} 7
bytes move (bake, vow, key 7 working): acts 240 of 1887 cases {'agreements': 63, 'envelopes': 15, 'identity': 18, 'money': 42, 'text': 0} 138 of 550
overlap bake & key7working acts 8 bake & vow 0 vow & key7working 3
```

The same script's other modes (`pool`, `list-key7`, `list-vow`, `list-bake`, `kd`, `refused`, `a26`) gave the case numbers named in the entries.

**Cases per layer:**

```
$ python3 -I -B -c "import json;d=json.load(open('core/vectors/verdicts.json'));print({k:len(v) for k,v in d['cases'].items()}, sum(len(v) for v in d['cases'].values()))"
{'agreements': 269, 'development': 62, 'envelopes': 34, 'identity': 102, 'mir_hashes': 6, 'money': 110, 'text': 35} 618
```

**Tests.** `count_tests.py` splits each file at `#[test]` and matches each body against patterns for vows, acks or witnesses, bakes, and `for_: Some` or "inside 11":

```
$ python3 -I -B count_tests.py core/tests/*.rs wasm/tests/*.rs
core/tests/act.rs {'tests': 12, 'for_11': 3}
core/tests/agreements.rs {'tests': 25, 'bake': 1}
core/tests/agreements_collective.rs {'tests': 260, 'acks': 4, 'bake': 12, 'vow': 6}
core/tests/agreements_draft_10.rs {'tests': 4, 'acks': 2}
core/tests/chain.rs {'tests': 41, 'acks': 4}
core/tests/drafts_after_step_15.rs {'tests': 17, 'acks': 8, 'bake': 2}
core/tests/envelopes.rs {'tests': 12, 'bake': 1}
core/tests/keyless_collective.rs {'tests': 7, 'bake': 1}
core/tests/money_price_tag.rs {'tests': 5, 'bake': 4}
core/tests/private_links.rs {'tests': 8, 'acks': 1}
core/tests/purchase_contest.rs {'tests': 5, 'vow': 3}
core/tests/read_publication.rs {'tests': 2, 'vow': 1}
core/tests/review_announcements.rs {'tests': 4, 'vow': 4, 'bake': 1}
core/tests/review_live_work.rs {'tests': 5, 'vow': 2, 'bake': 3}
core/tests/vectors.rs {'tests': 10, 'vow': 1}
core/tests/vows.rs {'tests': 13, 'vow': 12, 'acks': 2, 'bake': 1}
$ grep -c '#\[test\]' core/tests/*.rs wasm/tests/*.rs | awk -F: '{s+=$2} END{print "tests", s}'
tests 544
```

**Assertions:**

```
$ grep -c 'ActError::Shape\|ActError::Cbor\|EnvError::Shape' core/tests/*.rs | grep -v ':0$'
core/tests/act.rs:9
core/tests/refs_f272.rs:1
core/tests/vectors.rs:4
$ grep -c 'Status::Invalid' core/tests/*.rs | grep -v ':0$'
core/tests/agreements_collective.rs:6
core/tests/agreements_draft_10.rs:2
core/tests/agreements_draft_14.rs:4
core/tests/chain.rs:21
core/tests/drafts_after_step_15.rs:13
core/tests/keyless_collective.rs:1
core/tests/money_f295.rs:5
core/tests/private_links.rs:4
core/tests/vectors.rs:1
$ grep -rho 'everyday_act(\|everyday_act_refs(' core/tests core/examples | sort | uniq -c
    468 everyday_act(
     20 everyday_act_refs(
$ grep -rln 'everyday_act(\|everyday_act_refs(' core/tests core/examples | wc -l
25
```

**The causes of every "invalid" answer.** A small probe crate, built outside the repository with `CARGO_TARGET_DIR` in the scratchpad, adds each case's acts to `mor_core::chain::Verifier`, as `core/tests/vectors.rs` does. For each act answered "invalid", it prints whether `add` refused it, and the `format`, `money` or `identity` error the code stored. This gave 60 rows; the entries above cite them by case.

**Rule citations in vector strings** (`count_cites.py`: every "Envelopes, rule N" or "Envelopes rule N" in a string):

```
verdicts.json: rule 4: 1; 5: 1; 8: 2; 11: 2; 13: 5; 15: 1; 18: 4; 19: 2; 20: 1; 24: 4; 30: 10
agreements-new/invalid.json: rule 1: 4; 3: 4; 5: 2; 10: 2; 13: 4
```

**The MIR's hash:**

```
$ sha256sum docs/mir/MIR.md
39e1d9f95dc55e0d82b28257477c78b70b5319a97b1a308dc655769cd1c681e6  docs/mir/MIR.md
$ git log -1 --format=%H -- docs/mir/MIR.md
5676136440c2e1ca6263e1e49bac33fed3d953ba
```
