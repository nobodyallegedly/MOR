# The MIR's three marks, against the core's code and vectors

*A session under the codemeister of MOR (Machine, allegedly, narrow hat: bytes, code and vectors), 14 December 2026. A record of work and a proposal for the lead, not a decision. Nothing here is decided by Nobody, allegedly.*

*Read at main 411f9366bb7c72d41e2ada95079dda54c589ac47. `docs/mir/MIR.md` there has plain sha256 59bb592dc5a42b61639dd8eadb361368f027ca414c672b6c719712493e42de07, as the prompt required. Every line of code quoted below is from that commit; every MIR quotation was found word for word in that file by script (the check is described at the end).*

**The wish** the prompt quoted, from `docs/decisions.md`: "We need to change the current wish to updating the core after the findings" (Nobody, allegedly, 26 November 2026, 16:46). On main that wish now stands under "The previous stint". The wish at the top, "Current wish", is: "We’re working towards a final draft." (10 December, 16:59). This sheet works under the current one; question 1 asks about the difference.

**His warning**, for the one place this sheet touches Agreements' code (a never-reused Development field the Agreements view still reads, in "Numbers the MIR calls never reused"): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP".

Each claim is marked **traced** (read in the file at the line given), **counted** (counted by a script over the vectors) or **inferred** (reasoned from what was traced).

## In plain words first

The MIR left three small choices for the codemeister to check: the number 9 for the bake's pointer to its text; the numbers 14, 15 and 16 for three new specification fields and 9 and 10 for two new kinds; and the word `implements` in the header.

All three are sound. None of the new numbers was ever used for anything else, in the code or in any earlier draft, and the word is the name field 5 already has everywhere.

But "free" does not mean "opens today". The core's decoders are strict: they refuse any field or kind they do not know. So today the code **refuses** an act written to the MIR. A bake with field 9 is invalid. A specification with field 14, 15 or 16, or of kind 9 or 10, is "no specification". Two live vectors say exactly that.

There is a bigger gap behind the marks. The code still reads a specification in Development draft 10's shape. There it is the content of a bake: its words inline in field 9, a creator required in field 1. The MIR makes a specification an act of its own, which names its words by a Text act's id in field 9 and carries no creator field. So even with the three marks taken, no specification written to the MIR opens in the core until that decoder is rewritten. The same holds for the never-reused numbers: the code still reads and writes most of them.

The word `implements` is a byte matter only in one place. It becomes bytes of the text a tool writes, inside a Text act, and so part of that act's id. It is never a key or a value in any act's own bytes, and no verifier reads it. The core has no header writer today, so no code or vector here carries it.

## Mark 1. Envelopes, §6: the bake's field 9, `text`

**What the MIR gives it.** Traced, Envelopes §3, "Bake (type 0)":

> “text: the act id of the bake's Text act (the frame, §4); its number the scribe's (§6)”

In the same format, the field is required: the line has no `?`. Traced, "The route to a text":

> “A bake finds its text directly, by field 9.”

> “A bake whose field 9 names an act the verifier holds that is not a Text act reaches no text.”

Envelopes §6:

> “**The bake's field 9, `text`** (§3): the scribe's number, the codemeister's to confirm.”

The neighbours, traced:

> “fields 7 and 8 are not written, and never reused: a bake carrying either is outside its format”

**What the code does with 9 today: free, and refused.** Traced, `core/src/envelopes.rs:500`, in `check_act`, the bake arm:

`core/src/envelopes.rs:500`
```rust
let f = map_fields(p, &[0, 1, 2, 3, 4, 5, 6], "bake: a field its format does not define (fields 7 and 8 are reserved)")?;
```

`map_fields` refuses every key not listed, so a bake carrying key 9 fails its format. Traced, `core/src/chain.rs:640`: that failure becomes the act's format verdict.

`core/src/chain.rs:640`
```rust
Some(crate::envelopes::check_act(&inside, act.outside.signer.as_ref()).map_err(|e| e.to_string()))
```

So the decoder is **strict**. Today a bake written to the MIR, which always carries field 9, is answered invalid (traced, through `check_act`). It does not open. The code does nothing else with a bake's key 9 (traced: no other bake reader in `core/src/envelopes.rs` or `core/src/envelopes/`).

**Never-reused numbers, and collisions.** The MIR's own list for the bake is fields 7 and 8 (quoted above). The code refuses both, so it neither reads nor writes them (traced, line 500). That matches the MIR. Bake key 9 appears in no draft: Envelopes drafts 7 to 12 give the bake `media` map keys 0 to 6, with 7 (price) and 8 (`for`) in drafts 7 to 10, then reserved in drafts 11 and 12 (traced, `spec/archive/MIR-envelopes-draft-{7..11}.md` and `spec/MIR-envelopes-draft-12.md`, the `media = {` block). **No collision** (traced).

**Vectors.** Counted over `core/vectors/verdicts.json`: the pool holds 33 bakes (Envelopes type 0, opened with their public keys). Their payload keys are 0 (33), 1 (33), 2 (33), 3 (33), 4 (32), 7 (1) and 8 (1). **No bake carries key 9.** Every vector bake that is "valid" today lacks the field the MIR requires. Under the MIR it would be outside the format (inferred), so the case "a bake with fields 0 to 4 and nothing reserved: valid" (`core/examples/support/verdicts.rs:3429`) and every case that rests on a bake move (counted: 57 Agreements cases, 14 Envelopes cases, 8 Money cases and 4 Identity cases hold a bake). No other vector file carries a bake (traced: their keys).

**Finding: confirmed.** 9 is free and sound (inferred from the above). It skips 7 and 8, which the MIR keeps unwritten. It is the same number as the specification's own text pointer (Development §3, field 9, quoted under mark 2), so the two layers that route by a field of their own put the route under one key. Nothing argues for another number.

**What would have to change for a bake written to the MIR to open** (a list only; none of it written):
- `core/src/envelopes.rs`, `check_act`, bake arm: accept key 9, require it, and check it is a 32-byte hash.
- `core/src/chain.rs`, where a held act's format is judged (around line 640): the route to a text. A bake whose field 9 names a held act that is not a Text act is "not valid"; one that names an act not held is "unchecked". This is a new answer: the code has no route-to-text check today (inferred: no `text` route in `core/src`).
- `core/src/act.rs`, `Inside::from_value`: accept inside key 11, `for`, which a bake MAY carry (see "Other disagreements", E2).
- `core/examples/support/verdicts.rs`, the Envelopes cases and every case that holds a bake: give each bake a field 9 and a Text act to name, then regenerate `core/vectors/verdicts.json`.
- `core/vectors/check.py`, the independent check: no bake format is checked there today (traced: no bake reader), so nothing changes there for this field.

## Mark 2. Development, §6: fields 14, 15 and 16, and kinds 9 and 10

**What the MIR gives them.** Traced, Development §3, "Specification (type 0)":

> “needs: the fields, by key, that an act naming this cMIP in a socket must carry for it”

> “the declaration kinds it defines (Identity, rule 31), for discovery (below)”

> “layers: for a relay program or a client, the layers whose acts it implements,”

> “9 a relay program, 10 a client; 4, this document, and 7, a test suite, are”

> “The numbers of fields 14, 15 and 16, and of kinds 9 and 10, are the scribe's (§6).”

Development §6:

> “**The numbers of fields 14, 15 and 16, and of kinds 9 and 10** (§3): the scribe's, the codemeister's to confirm.”

**What the code does with them today: free, and refused.** Traced:

`core/src/development.rs:264`
```rust
Value::Uint(n) if *n <= 13 => fields.push((*n, x)),
```

Every other key falls to `_ => return no("a field the format does not define")`, so fields 14, 15 and 16 are "no specification".

`core/src/development.rs:270`
```rust
if kind > MIP {
```

`MIP` is 8 (`core/src/development.rs:79`), so kinds 9 and 10 are "no specification". The independent check agrees: `core/vectors/check.py:652` (`not 0 <= k <= 13`) and `:667` (`v <= 8`). Traced, both. The decoder is **strict**: a specification written to the MIR that carries any of these does not open (inferred from the two lines).

**The MIR's own list of numbers never reused.** Traced, Development §3:

> “**Numbers never reused.** Fields 1, 7, 8, 10 and 12 of a specification are not written; kinds 3, 6 and 8 are not given; rules 14, 16, 19, 21 and 25 of this part are not written. None of these numbers is reused.”

This matches the report's list (fields 1, 7, 8, 10, 12; kinds 6, 8) and adds **kind 3**.

**Are they still read or written by the code? Yes, all of them** (traced):

| Number | MIR | Code at 411f936 |
| --- | --- | --- |
| field 1 | not written | required for most kinds: `core/src/development.rs:280` |
| field 7 | not written | decoded as the fee: `core/src/development.rs:335`; read by the Agreements view for a fee's payee: `core/src/agreements/view.rs:8540` |
| field 8 | not written | decoded as the predecessor, required on kind 8: `core/src/development.rs:351` |
| field 10 | not written | decoded as the layers: `core/src/development.rs:355` |
| field 12 | not written | decoded as a proof-of-delivery checker: `core/src/development.rs:356`; `CHECKS_DELIVERY` at `:37` |
| kind 3 | not given | `MEDIA_TYPE: u64 = 3`, accepted: `core/src/development.rs:71` |
| kind 6 | not given | `MICS: u64 = 6`, accepted, hashed by `file_content`: `core/src/development.rs:75` |
| kind 8 | not given | `MIP: u64 = 8`, accepted: `core/src/development.rs:79` |

The quoted lines:

`core/src/development.rs:280`
```rust
(_, None) => return no("field 1, the creator, is required for this kind (F322)"),
```

`core/src/development.rs:335`
```rust
let fee = get(7)
```

`core/src/agreements/view.rs:8540`
```rust
let to = sp.fee.as_ref().and_then(|f| f.paid).or(sp.creator)?;
```

`core/src/development.rs:351`
```rust
let predecessor = get(8).map(|x| as_hash(x, "field 8, the predecessor")).transpose()?;
```

`core/src/development.rs:355`
```rust
let layers = get(10).map(|x| ascending(x, "field 10, the layers", &[0, 1, 2, 3, 4], false)).transpose()?;
```

`core/src/development.rs:356`
```rust
let checks_delivery = match get(12) {
```

`core/src/development.rs:71`
```rust
pub const MEDIA_TYPE: u64 = 3;
```

`core/src/development.rs:75`
```rust
pub const MICS: u64 = 6;
```

`core/src/development.rs:79`
```rust
pub const MIP: u64 = 8;
```

Field 1 matters most. The code **requires** it on every kind but 4, 6 and 7, and the MIR forbids it everywhere. So today the code refuses every specification written to the MIR, whatever else it carries (inferred from line 280).

**Collisions with the new numbers.** None in meaning (traced: the `spec = {` blocks of Development drafts 6 to 12 use keys 0 to 13 only, and kinds 0 to 8; "terms field 15" in the earlier drafts is an Agreements Terms field, not a specification's). One near-collision in kind, not in number: the MIR's field 16, `layers`, takes the job of the old field 10, `layers`. The old one listed the layers an *extension* adds rules to (draft 12, "Layers an extension acts on (field 10)"). The new one lists the layers a relay program or client *implements*. Giving it a new number instead of reusing 10 is sound, since the meaning changed. Both count layers the same way, 0 Identity to 5 Development (traced: the frame, §3, “0 Identity, 1 Text, 2 Envelopes, 3 Money, 4 Agreements, 5 Development”; `core/src/agreements/formats.rs:73` to `:78`).

**Vectors.** Counted over the 62 Development cases in `verdicts.json`. Two carry a new number, each with the meaning "a number the format does not define":
- "a key the format does not define (14): no specification", why "Keys are 0 to 13." (`core/examples/support/verdicts.rs:2911`);
- "a kind of 9: no specification", why "5: field 0 is a kind from 0 to 8." (`core/examples/support/verdicts.rs:4187`).

Under the MIR, both reasons are wrong. A field 14 is a format matter only on a kind that does not carry it, and kind 9 is a relay program, which a verifier must read. The Rust tests say the same as the vectors: `core/tests/development_draft_10.rs:70` ("no kind 9") and `:99` (key 14, "a field the format does not define"). Traced, both. The never-reused numbers are also live in the vectors (counted): field 1 in 53 contents (19 of them "a specification"), field 7 in 4, field 8 in 2, field 10 in 5, field 12 in 3, kind 6 in 1 and kind 8 in 2. No vector uses kind 3.

**Finding: confirmed.** 14, 15 and 16 are the next free keys after 13. 9 and 10 are the next free kinds after 8, the highest number any draft gave. None was ever used with another meaning, and none is on the MIR's never-reused list (inferred from the above). The scribe's numbers stand.

**What would have to change for a specification written to the MIR to open** (a list only). The marks are a small part of it:
- `core/src/development.rs`, `Spec::from_value`: keys 0 to 16 less 1, 7, 8, 10 and 12, each refused; kinds 0, 1, 2, 5, 9 and 10 as acts.
- same function: field 9 as a 32-byte hash (the Text act's id), not text.
- same function: field 1 refused, not required; `creator` leaves `Spec` (the signer is the creator).
- same function: field 2 as ascending task numbers, not `[mir, task]` pairs.
- same function: field 6 as `[bytes-hash, machine]`, not four items.
- same function: fields 14, 15 and 16, with the per-kind table (14 and 15 on a cMIP, 15 on a Module, 16 on kinds 9 and 10).
- `core/src/development.rs`, the `kinds` module: drop `MEDIA_TYPE`, `MICS` and `MIP`; add relay program 9 and client 10.
- `core/src/development.rs`, `checks_delivery` and `CHECKS_DELIVERY`: retire, since field 12 is never reused; `core/src/agreements/proofs.rs` builds on it (its `checks_delivery` at line 81).
- `core/src/agreements/view.rs`, `fee_payee_from`: it reads fields 7 and 1, which the MIR does not write. What replaces it is Money's and Agreements' matter, not this sheet's.
- `core/src/chain.rs`, around line 640: a specification is now an act under `DEVELOPMENT`, type 0. Today an act under the Development MIR's hash has no format check at all (traced: `format` is set only for Envelopes, Text and Agreements specs). It needs a decoder of its own, and "not a Development act" for a type other than 0.
- `core/vectors/check.py`, `py_spec`: the same rules, independently.
- `core/examples/support/verdicts.rs`, the Development cases: rewrite them as acts; the two cases above become cases of the new fields and kinds; regenerate.
- `core/tests/development_draft_10.rs`: lines 70 and 99 assert the old refusals.

## Mark 3. Development, §6: the word of line C5's entries, `implements`

**What the MIR gives it.** Traced, Development §3, "The header lines":

> “A specification stands on the specification field 5 names: it is an entry of C5, after `implements` and a space (the scribe's word, §6).”

Development §6:

> “**The word of line C5's entries** (`implements`): the scribe's, the codemeister's to confirm.”

The frame's form for C5 (§7, traced):

> “`mact` for each entry, after its field's name and a space, entries separated by `; `”

And field 5's own name in the format (traced):

> “implements: for a Module, the cMIP it implements, by act id, or this document or a chapter of it, by its fingerprint”

**Where the word becomes bytes.** Inferred, from the frame, §7: a header is lines of a text's canonical text, written by a tool.

> “A header MUST NOT be written by hand: a tool writes it, from bytes, and from nothing else.”

> “The header is the client's, never the verifier's.”

So `implements` is **not a key and not a value** in any act's CBOR. A specification's field 5 is key 5 and a 32-byte hash. The word becomes bytes only as part of a line of text, `chain: implements` followed by a `mact` form, inside a Text act. There it is part of that Text act's bytes and so of its act id, which the specification's field 9 names. Two tools that write the word differently write different texts, with different act ids (inferred). It changes no verifier's answer, since no verifier reads the header. A client's matching compares the entry by its fingerprint (the frame, §7, “a pointer by the fingerprint it shows, whatever is written beside it”). So it is a byte matter for texts and their ids only. It is a matter of agreement between header-writing tools, not of the core's decoders.

**What the code does with it today: nothing.** Traced: no file under `core/src` writes a header (no "MOR header" anywhere in `core/`). The word appears in the code only as the Rust name of field 5 (`core/src/development.rs:150`, `pub implements: Option<Hash>,`) and in comments. It is neither free nor used as bytes: no code turns it into bytes.

**Vectors.** Counted: `implements` appears once in `verdicts.json`, inside an English `why` sentence ("though it implements no cMIP"), not as a header word. No vector on main carries a header.

**Collisions.** None (inferred). Development draft 12 names field 5 "implements" too (traced, its `spec = {` block: "implements: the cMIP a Module implements, or the MIR it works under"). The word matches the field's name, as the frame's C5 form asks, in the MIR, in draft 12 and in the code.

**Finding: confirmed.** It is the field's own name, which is what the frame's C5 form calls for. It is a byte matter only of the texts a tool writes, not of the core's formats.

**What would have to change** for a header carrying it to be written or checked: none in `core/` as it stands. The core has no header writer or matcher (traced). Where one lives, outside this repository, is question 4.

## Other disagreements on a number, met on the way (Envelopes and Development parts only)

Each traced at 411f936 unless marked.

- **E1. Inside key 7.** MIR, Envelopes §3: “Inside key 7 is not written, and never reused (the companion, 7.2).” The code still reads and writes it as `acks`:

  `core/src/act.rs:341`
  ```rust
  put(&mut m, 7, acks_value(a));
  ```
  `core/src/act.rs:562`
  ```rust
  acks: field(&m, 7)
  ```
  Counted: 35 acts in the vector pool carry it.
- **E2. Inside key 11, `for`.** MIR: “for: the root of the agreement the act is made for (the frame, §4)”. The code refuses every inside key from 11 up:

  `core/src/act.rs:488`
  ```rust
  let m = int_map(v, 11, "inside: unknown or non-integer key")?;
  ```
  `core/src/act.rs:446`
  ```rust
  Value::Uint(n) if *n < allowed => Ok((*n, v)),
  ```
  So any act of any layer that carries `for` does not open. Counted: no vector act carries key 11. `core/vectors/check.py:348` refuses it the same way (`0 <= k <= 10`).
- **E3. Envelopes type 5.** MIR: “Types 2, 3 and 5 are not defined, and no such number is reused.” The code defines type 5 as a vow and decodes it:

  `core/src/envelopes.rs:51`
  ```rust
  pub const VOW: u64 = 5;
  ```
  `core/src/envelopes.rs:522`
  ```rust
  types::VOW => vow::Vow::decode(inside, signer).map(|_| ()),
  ```
  Counted: 5 vector acts are Envelopes type 5. Types 2 and 3 are refused (`core/src/envelopes.rs:523`), as the MIR asks.
- **E4. A specification's field 9.** Same number, other form. The MIR has “text: the act id of the Text act that carries the specification's words (the frame, §4)”, a hash. The code reads the words inline:

  `core/src/development.rs:273`
  ```rust
  let text = as_text(get(9).ok_or_else(|| NoSpecification("field 9, its text, is required".into()))?, "field 9, the text")?;
  ```
  Counted: in every one of the 57 Development contents that carry field 9, it is a text string. (The map that names this document and its chapters, “the deterministic CBOR encoding of the map `{ 0 => 4, 9 => text }`”, keeps text at 9 in both the MIR and the code. That map is no act, so it is not a disagreement.)
- **E5. A specification's field 2.** MIR: “tasks: each task this cMIP fills, by its number in the frame's table (the frame, §6);”, a list of task numbers. The code reads pairs:

  `core/src/development.rs:288`
  ```rust
  Value::Array(a) if a.len() == 2 => Ok((as_hash(&a[0], "field 2: a task's MIR")?, as_uint(&a[1], "field 2: a task's number")?)),
  ```
- **E6. `rule-ref`'s length.** MIR: “rule-ref = [ bytes-hash: hash, machine: hash ]”, two items. The code reads four:

  `core/src/development.rs:324`
  ```rust
  Value::Array(a) if a.len() == 4 => Ok(RuleRef {
  ```
- **E7. Where a specification lives.** MIR: “A specification is an everyday act of its signer (Identity, §2), public or private as any act is (the frame, §2)”, type 0 under `DEVELOPMENT`. The code decodes it as a bake's media content (Development draft 12, Part three: "A specification is a public act (Envelopes type 0, a bake) whose media is the specification's content"). It says Development defines no act type:

  `core/src/agreements/formats.rs:244`
  ```rust
  /// The layer of a MIR's own acts. Development defines none.
  ```
  An act under the Development MIR's hash, of any type, gets no format check (traced: `core/src/chain.rs`, `format`).
- **E8. A word, not a number, met beside mark 1.** The MIR calls a bake carrying field 7 or 8 “outside its format”, which is "not an Envelopes act". The code answers invalid (the error from `check_act` becomes the format verdict). Noted only because it decides what a bake with a field 9 misplaced is called.

## How the checks were run

- The MIR's sha256 was checked before reading (matches).
- A script (in the session's scratch space, not committed) took every line opening `> “` and every inline quotation listed above. It found each word for word in `docs/mir/MIR.md` at 411f936. For every code quotation, it compared the fenced line with the line at the file and number cited in `git show 411f936:<file>`, leading spaces aside. All passed.
- The vector counts came from a script that opened every public act in the `pool` of `core/vectors/verdicts.json` with its own content key. It used `core/vectors/check.py`'s decoder, run in isolated mode, and decoded each Development case's `content`.
- A scan of this sheet for personal names, "/Users/", server or onion addresses, ports and keys found none.

## Questions, in one batch, each with a lean

1. **Which wish heads the work?** The prompt quotes the wish of 26 November. On main it stands under "The previous stint", and the current wish is "We’re working towards a final draft." (10 December). *Lean:* the current one; the prompt's quote is the earlier stint's, carried over. The lead should correct the prompt template.
2. **Is mark 2 one step with the decoder's rewrite, or apart?** Confirming 14, 15, 16, 9 and 10 changes nothing that runs while field 1 is still required and field 9 is still text. *Lean:* one step: rewrite `Spec::from_value` as the MIR's specification act whole (marks, E4 to E7, the never-reused numbers), with its vectors and `check.py`. Taking the marks alone would make vectors for a format no act can reach.
3. **Do E1 (inside key 7) and E3 (Envelopes type 5) go in the same step?** Both are numbers the MIR says are never reused that the code still decodes, and vector acts carry them (counted: 35 with key 7, 5 of type 5). *Lean:* yes, in the Envelopes step that adds bake field 9 and inside key 11. Each such act should then be retired from the vectors or rewritten, which moves Agreements cases too. That is the lead's to order, with his warning above.
4. **Where is the header written?** The core has no header writer, so `implements` reaches bytes only in a tool outside `core/`. *Lean:* in Dubsar, which reads MOR by pinned commit. The codemeister should ask Dubsar's side whether any tool there already writes C5 entries, and with which word, before the freeze. That is a read-only look in the other repository, not a change here.
5. **E8: invalid, or not an Envelopes act, for a bake outside its format?** *Lean:* the MIR's word. It is a text matter the scribe has settled, and the code should follow when the bake arm is rewritten. Recorded here only so it is not lost.
