//! The checker's vectors of verifier 3 on the form pass: `valid.json`,
//! `invalid.json`, `reference-payloads.json` and `retired/retired.json`,
//! written on draft 26 and encoding 3 at commit df056f6d.
//!
//! In plain words: each vector is one or a few acts, as bytes, and what a
//! checker of encoding 3 must say of the last one. The answers are the
//! texts', quoted beside each vector (`decides`), never code's: no checker
//! of encoding 3 exists yet. Each vector says where it comes from (`origin`)
//! and its mark on the impact sheet on the form pass
//! (`docs/code/impact-form-pass.md`, branch
//! `claude/agreements-impact-sheet-4czo79`, part B): **kept** (written again
//! under the present spec hash, the answer unchanged), **rewritten** (written
//! again as the sheet's row says), or **new** (the codemeister's prompt of 30
//! November, part 3: encoding 3's new bytes, pull request 516). What the
//! sheet marks retired is in `retired/`, copied whole, written once.
//!
//! **Test data**: every identity, keeper, operator, cMIP, unit and root is a
//! stand-in derived from a label.

use super::*;

// ================================================================ the vectors' shape

/// What the checker must answer about the last act of a case (encoding 3,
/// section 9, "The answer is written"): its verdict, the rule named, every
/// case of invalid found (in step 7's order) and the notes, each by its rule.
pub struct Want<'a> {
    pub verdict: &'a str,
    pub rule: Option<&'a str>,
    pub invalid: &'a [&'a str],
    pub notes: &'a [&'a str],
}

pub const PASS: Want<'static> = Want { verdict: "pass", rule: None, invalid: &[], notes: &[] };

pub fn rejected(rule: &str) -> Want<'_> {
    Want { verdict: "rejected", rule: Some(rule), invalid: &[], notes: &[] }
}

pub fn invalid<'a>(rules: &'a [&'a str]) -> Want<'a> {
    Want { verdict: "invalid", rule: Some(rules[0]), invalid: rules, notes: &[] }
}

pub fn noted<'a>(notes: &'a [&'a str]) -> Want<'a> {
    Want { verdict: "pass", rule: None, invalid: &[], notes }
}

/// One vector: what it holds, what it must answer, and why.
pub struct Case<'a> {
    pub name: &'a str,
    /// Where it comes from: stage one's case, the encoding-3 branch's, or
    /// the prompt's part 3.
    pub origin: &'a str,
    /// Its mark on the impact sheet (part B, sections 6 and 7): "kept",
    /// "rewritten"; or "new".
    pub mark: &'a str,
    /// Where its answer differs from the sheet's prediction, and why the
    /// text wins.
    pub differs: Option<&'a str>,
    pub acts: Vec<&'a Made>,
    pub want: Want<'a>,
    /// The sentences that decide it, quoted word for word from draft 26 or
    /// encoding 3 at df056f6d, with where each is.
    pub decides: &'a [&'a str],
    /// What else it rests on: the lead's answer, a stand-in, a reading.
    pub reading: &'a [&'a str],
}

pub fn act_json(m: &Made) -> J {
    json!({ "label": m.label, "id": hx(&m.id), "bytes": hx(&m.bytes), "key": m.key.map(|k| hx(&k)), "payload": hx(&m.payload) })
}

pub fn case_json(c: &Case) -> J {
    json!({
        "name": c.name,
        "origin": c.origin,
        "mark": c.mark,
        "differs_from_sheet": c.differs,
        "acts": c.acts.iter().map(|m| act_json(m)).collect::<Vec<_>>(),
        "answer": {
            "verdict": c.want.verdict,
            "rule": c.want.rule,
            "invalid": c.want.invalid,
            "notes": c.want.notes,
        },
        "decides": c.decides,
        "reading": c.reading,
    })
}

pub fn spec_json() -> J {
    json!({
        "draft_26": hx(&SPEC_DRAFT_26),
        "draft_26_is": "a stand-in: the specification every act here names, until Development gives `AGREEMENTS` a value (the MIR at 4b21bc72, Agreements, §3, \"The specification an act names, and its type\", and §6); then one re-signing. The MOR lead's answer 2 of 12 December, to check (docs/lead/notes/2026-12-12-answers-agreements.md)",
        "draft_26_file": DRAFT_26_FILE,
        "draft_26_at": "6c4d9125 (branch claude/draft-26-outline-vbtvu7, the scribe's session P20; draft-26.md as at 3d887056), plain sha256 44af221f50a943ed26e0f3a9c5ba4778bb21ae1521779d9ff58389cfb4745b56",
        "encoding_3_at": "6c4d9125 (the codemeister's bytes of pull request 516 and after P18, pull request 544; the step for 5.2.6 after P19, pull request 550; P19, P20 and the codemeister after P20 changed no byte, key or E-rule)",
        "agreements_part": "the MIR's Agreements part, docs/mir/MIR.md at 4b21bc72 (pull request 571, branch claude/amazing-goldberg-6xxlz5; plain sha256 4068b4512d02c3d7f6863ad4f104c417d23e627f737f8512236778769cda555e): its one move of bytes from encoding 3 is written in these files: `for` is the frame's common field at the inside's key 11, not in a payload; a Statement's payload key 4 is retired. The cases that move quote it; every other case quotes draft 26 and encoding 3 at 6c4d9125",
        "types": { "terms": TERMS, "statement": STATEMENT },
        "text": TEXT_FILES.iter().map(|(n, f)| json!({ "draft": n, "file": f, "spec": hx(&file_hash(f)) })).collect::<Vec<_>>(),
        "not_this_encoding": { "draft_25": hx(&an::SPEC_DRAFT_25), "report_block_4": hx(&an::SPEC_REPORT_BLOCK_4) },
    })
}

pub fn write_file(dir: &Path, name: &str, v: &J) {
    let s = serde_json::to_string_pretty(v).unwrap() + "\n";
    if let Some(p) = dir.join(name).parent() {
        std::fs::create_dir_all(p).unwrap();
    }
    std::fs::write(dir.join(name), s).unwrap();
}

// ================================================================ the sentences quoted

// Every quotation below is checked, word for word, against draft 26 and
// encoding 3 at df056f6d by the script in the build log (" ... " joins two
// pieces of one passage).

const Q_E2: &str = "encoding 3, E2: \"An act under any other spec hash is **not this encoding**.\"";
const Q_E2_OLD: &str = "encoding 3, E2: \"Encoding 2's hashes (draft 25's, `dd90f8af…`, and the report block's fourth proposal's, `7b65c60f…`) and encoding 1's name other specifications: an act under them is **not this encoding**.\"";
const Q_E2_REPORT: &str = "encoding 3, E2: \"*A report is not one of draft 26's act types (draft 26, §2: the report block is the MICS's; P11: §4.3's paragraph on the report left draft 26): it is written under the MICS's hash and type, by the MICS's bytes, and this checker answers a report **not this encoding**.*\"";
const Q_S6: &str = "encoding 3, section 6: \"This text gives a report no bytes, and its checker answers an act under the block's hash **not this encoding** (E2).\"";
const Q_D26_REPORT: &str = "draft 26, §2: \"MOR's shared language: the report block; the three verbs of a relay's actors (lodge, relay, fetch); client conformance;\"";
const Q_STEP3: &str = "encoding 3, section 9, step 3: \"Its spec hash and type (E2): another spec, **not this encoding**; another type, **rejected**, E2.\"";
const Q_KEEPER_CDDL: &str = "encoding 3, section 4, \"Key 8, the keeper field\": \"keeper = [+ hash]              ; one keeper is a list of one; sorted, each keeper once (E18)\"";
const Q_KEY8: &str = "encoding 3, section 4, \"Key 8, the keeper field\": \"One keeper and several are written the same way. A bare `hash` in key 8, or any form but a list of identifiers, is rejected under E6, the rule that gives the keeper's form; an empty list, one out of order, or one keeper twice, under E18.\"";
const Q_E6: &str = "encoding 3, E6: \"of a keeper or of an anchoring is `hash`. Anything else is rejected, under E6.\"";
const Q_E6_STANDIN: &str = "encoding 3, E6: \"**Until their rewrites give it**, the 32 bytes are the identity hash of the relay's operator (the act id of the operator's genesis, as a signer is named, E5), **labelled a stand-in**: they name who operates the relay, not the relay.\"";
const Q_E6_TWO: &str = "encoding 3, E6: \"Both have the same 32 bytes, so Terms cannot name both as keepers (the same identifier twice is rejected under E18), and a K9 cMIP that counts keepers by these bytes counts them as one.\"";
const Q_E6_TWO_KEEPERS: &str = "encoding 3, E6: \"Two relays of one operator are two keepers (answer 9: \"Two relays of one operator are two keepers.\").\"";
const Q_E18_EMPTY: &str = "encoding 3, E18: \"A list with nothing in it is left out: absent means none (no power, no keeper, nothing relied on, nothing closed). An empty list is rejected.\"";
const Q_E18_SET: &str = "encoding 3, E18: \"An entry out of order, or twice, is rejected.\"";
const Q_E18_SORTED: &str = "encoding 3, E18: \"`authors`, `relies_on`, `powers`, `resolves`, the keeper field (key 8) and `closing_pointer` (key 21) are sets: their entries are in the bytewise lexicographic order of their deterministic encodings\"";
const Q_E18_KEEPER_EMPTY: &str = "encoding 3, E18: \"A keeper list that is present and empty is rejected under this rule, as any empty list is\"";
const Q_FAULT: &str = "encoding 3, section 9, \"One fault, one rule\": \"E6 for a keeper and an anchoring (key 8's form: a list of identifiers, section 4)\"";
const Q_FAULT_E18: &str = "encoding 3, section 9, \"One fault, one rule\": \"E18 for a list's emptiness, order and repeats, a keeper list present and empty included\"";
const Q_571: &str = "draft 26, 5.7.1: \"An act whose `previous` names, among the acts held, anything that is not an act of the same signer within the same agreement (an act of another signer, or of another agreement; a report; a payment; any record that is no Terms act and no Statement) is **invalid** (§3.6).\"";
const Q_E23_OTHER: &str = "encoding 3, E23: \"Otherwise the act is **invalid** (5.7.1): `previous` names an act of another signer, an act within another agreement, a report, a payment, an act of another specification (a Text act among them), or an act held that is **rejected**\"";
const Q_E23_SAME: &str = "encoding 3, E23: \"For a Statement, \"the same agreement\" is the Terms its key 1, `terms`, names; for a Terms act, its own act id, the root of the agreement it is\"";
const Q_E23_FOUND: &str = "encoding 3, E23: \"Where the act named opens and is a Terms act or a Statement of this encoding, by the same signer (the outside's field 0), within the same agreement, nothing is found.\"";
const Q_E17_FIRST: &str = "encoding 3, E17: \"The author's first act** (§4.3, \"An author's first act\"): the Terms act is its signer's first act within its agreement, so that signer's next act there, whatever it is, names it, or the act after it, in `previous`; never `[]`.\"";
const Q_522: &str = "draft 26, 5.2.2: \"Where the act `body` names is held and is not a Text act, the Terms are **invalid**: they lack what they need.\"";
const Q_522_TEXT_INVALID: &str = "draft 26, 5.2.2: \"A Text act invalid under Text's own grammar rules is no Text act here.\"";
const Q_E25_TEXT: &str = "encoding 3, E25: \"A Text act is an act under a Text spec hash, `TEXT` (below), of type 0, whose payload is as that Text draft's Part three gives it (Text, rule 14 and \"Text act (type 0)\").\"";
const Q_E25_FOUND: &str = "encoding 3, E25: \"Where the act it names is held, opens, and is a **Text act**, nothing is found.\"";
const Q_E25_NOT: &str = "encoding 3, E25: \"Where the act it names is held, opens, and is not a Text act (an act under another spec hash, of another type, or with a payload Text does not give), the Terms are **invalid**\"";
const Q_E25_RULES: &str = "encoding 3, E25: \"**The checker applies Text's own grammar rules** to the act `body` names, as Text's checker would for that draft: an act Text's rules make invalid is not a Text act, so the Terms are **invalid** (5.2.2).\"";
const Q_E25_NOTE: &str = "encoding 3, E25: \"The checker passes the act with a note naming 5.2.5 (draft 26, §4.4, case 2: \"the note of what is lacking names 5.2.5\") and the act lacking, by its act id, and whether it is not held or held and not opened\"";
const Q_525: &str = "draft 26, 5.2.5: \"Where the act `body` names is not held, or is held and cannot be opened, whether the Terms are invalid under 5.2.2 is **unchecked**, with a note of what is lacking; where several acts are checked together, the note names each.\"";
const Q_CASE2_NOTE: &str = "draft 26, §4.4, case 2: \"Where such an act is not held, or cannot be opened, there is no case: the note of what is lacking names 5.2.5 for `body`, 5.2.6 for a pair's specification.\"";
const Q_E25_LIST: &str = "encoding 3, E25: \"**`TEXT`**: the spec hash of any draft of Text, each listed here.\"";
const Q_TEXT_11: &str = "Text draft 11, Part three: \"a text act with no field 0, a byte string in field 0, a field 2, or type 7 under `TEXT` is not a text act anywhere.\"";
const Q_TEXT_11_ACKS: &str = "Text draft 11, rule 14: \"A text act carrying `acks` is invalid.\"";
const Q_CASE2: &str = "draft 26, §4.4, case 2: \"under §5.2: the body's words, then the cMIP of the body's socket, of `completion`, of `condition`, and of each power's socket, in the order of `powers`, and of the keepers' socket, not named by fingerprint; then the act `body` names (5.2.2), and the act each power's pair names as a specification (5.2.6), in the order of `powers`, held and not a Text act.\"";
const Q_CASE3: &str = "draft 26, §4.4, case 3: \"for each role in `parties`, in their order: its spot's cMIP lacking (§5.10), or not named by fingerprint (§5.2).\"";
const Q_E10: &str = "encoding 3, E10: \"A role that is not a map is rejected; so is a key other than 2 (E4), keys 0 and 1 among them, and a spot that is not a socket (E7).\"";
const Q_531_MUST: &str = "draft 26, 5.3.1: \"`authors` MUST name one or more of the parties these Terms name, each named as a signer: an author is never a party named by role, and never one named as an agreement (§3.2).\"";
const Q_531_INVALID: &str = "draft 26, 5.3.1: \"Terms whose `authors` name a party named by role or as an agreement, or one who is not one of their parties, are **invalid**; so are Terms whose signer is not one of the parties they name as signers.\"";
const Q_CASE5: &str = "draft 26, §4.4, case 5: \"under §5.3: Terms whose `authors` name a party named by role or as an agreement, or one who is not one of their parties, in the order of `authors`; then Terms whose signer is not one of the parties they name as signers.\"";
const Q_STEP74: &str = "encoding 3, section 9, step 7: \"case 5, 5.3.1: each author at fault, in the order of `authors`; then the act's signer named by no party `[0, signer]`\"";
const Q_E13_SIGNER: &str = "encoding 3, E13: \"Where the act's signer is the `signer` of no party `[0, signer]` in `parties`, the Terms are **invalid**, at §4.4's case 5, after the authors\"";
const Q_SEVERAL: &str = "encoding 3, section 9, \"Several faults\": \"Where an act shows several cases of invalid, all are listed, in step 7's order, and the first is named, as §4.4 asks of a verifier that names one.\"";
const Q_521: &str = "draft 26, 5.2.1: \"The `body`, every piece in `relies_on`, and every cMIP named anywhere in a Terms act MUST be named by fingerprint.\"";
const Q_K20: &str = "encoding 3, section 4, \"Key 20, the keepers' socket\": \"It is a socket, as E7 writes one: `[cmip, params]`.\"";
const Q_K20_ONLY: &str = "encoding 3, section 4, \"Key 20, the keepers' socket\": \"Key 20 without key 8 is **rejected** under E19\"";
const Q_K20_FP: &str = "encoding 3, section 4, \"Key 20, the keepers' socket\": \"Its `cmip` not a fingerprint makes the Terms **invalid** under 5.2.1, at §4.4's case 2, after each power's socket\"";
const Q_S4_ITEM1: &str = "encoding 3, section 4, \"What Terms show by themselves\", item 1: \"then the `cmip` of the body's socket, of `completion` (key 6), of `condition`, and of each power's socket (in the order of `powers`), then of the keepers' socket (key 20), is not a fingerprint\"";
const Q_D26_K9: &str = "draft 26, §4.2, `keeper`: \"Beside them, a socket, the keepers' socket (task K9): the cMIP that says at how many of them an act must be; empty means every keeper named (5.8.3)\"";
const Q_E7: &str = "encoding 3, E7: \"A socket that is not an array of exactly two items is rejected\"";
const Q_K21: &str = "encoding 3, section 4, \"Key 21, `closing_pointer`\": \"`[+ hash]`: the roots of the agreements these Terms attempt to dissolve, each the act id of that agreement's Terms act (E5), sorted, each once (E18).\"";
const Q_K21_FAULT: &str = "encoding 3, section 4, \"Key 21, `closing_pointer`\": \"An empty list, one out of order, or a root twice is rejected under E18; an entry that is not 32 bytes, under E5.\"";
const Q_K21_REL: &str = "encoding 3, section 4, \"Key 21, `closing_pointer`\": \"A root in key 21 and in `relies_on` (key 5) of the same Terms is **rejected** under E18\"";
const Q_E18_CLOSED: &str = "encoding 3, E18: \"One root in both `closing_pointer` (key 21) and `relies_on` (key 5) of the same Terms is rejected under this rule: the act says, in its own bytes, that the agreement is no longer valid and that it still stands\"";
const Q_D26_554: &str = "draft 26, 5.5.4: \"Terms MAY carry, in `closing_pointer`, one or more closing pointers, each naming an earlier agreement by its root.\"";
const Q_K22: &str = "encoding 3, section 4, \"Key 22, `amount`\": \"Its form is Money draft 15's, `amount = [ unit: hash, value: uint ]`\"";
const Q_K22_FAULT: &str = "encoding 3, section 4, \"Key 22, `amount`\": \"Anything other than an array of exactly two items, a 32-byte `unit` and an unsigned `value`, is **rejected** under E19, the rule of the Terms' fields.\"";
const Q_D26_592: &str = "draft 26, 5.9.2: \"Terms MAY carry, in `amount`, the price, in Money's own terms: a value in Money's value form, in its unit, named by fingerprint (Money, §2).\"";
const Q_K12: &str = "encoding 3, section 5, \"Key 12, `role`\": \"`? 12 => uint`: the role's position in the `parties` of the Terms its `terms` names, counted from 0, as E13 counts authors.\"";
const Q_K12_UINT: &str = "encoding 3, section 5, \"Key 12, `role`\": \"Anything but an unsigned integer is rejected under E20.\"";
const Q_K12_KIND: &str = "encoding 3, section 5, \"Key 12, `role`\": \"A Statement of any other kind that carries key 12 is **rejected** under E20\"";
const Q_K12_K5: &str = "encoding 3, section 5, \"Key 12, `role`\": \"A position that names no role of those Terms (beyond the list, or an entry that names a signer or an agreement) is the K5 cMIP's, answered **not valid**; it is no case of invalid here, and the checker gives none\"";
const Q_D26_ROLE: &str = "draft 26, 5.10.2: \"an assent that fills a spot names the role's position in `role` (§4.3)\"";
const Q_RETIRED: &str = "encoding 3, section 2, \"Retired keys and values\": \"An act carrying a retired key is **rejected** (E4), where encoding 3 before 30 November passed it; a power of sort 4, a value and not a key, is rejected under E14, the rule that gives a power's form\"";
const Q_RETIRED_NEVER: &str = "encoding 3, section 2, \"Retired keys and values\": \"Its rule: **never given again under `SPEC_DRAFT_26`**; no later choice writes it again, with any meaning, under this spec hash.\"";
const Q_E4: &str = "encoding 3, E4: \"A key it does not list, or one that is not an unsigned integer, makes the act rejected.\"";
const Q_E14: &str = "encoding 3, E14: \"Anything else is rejected, a sort written as text included, and sort 4 (§4.1: \"a power's sort that is neither one of its words, nor a fingerprint among them, nor the pair that names another layer's act type\"; the pair, below).\"";
const Q_E27_FOUND: &str = "encoding 3, E27: \"Where the act it names opens and is a Terms act of this encoding (under `SPEC_DRAFT_26`, type 0), nothing is found here.\"";
const Q_E27_NOT: &str = "encoding 3, E27: \"Where the act it names opens and is not a Terms act of this encoding (a Statement, a Text act, a report, a payment, an act under another spec hash or of another type), the Statement is **invalid** under 5.2.4: its route reaches no text.\"";
const Q_E27_NOTE: &str = "encoding 3, E27: \"Where the act it names is not held, or is held and cannot be opened, the Statement is not invalid: a note, **unchecked**, naming 5.2.4 and the act lacking, by its act id, and whether it is not held or held and not opened.\"";
const Q_524: &str = "draft 26, 5.2.4: \"An act whose fields reach no text is **invalid**; one whose route runs through an act the verifier does not hold is **unchecked** (§3.6).\"";
const Q_CASE9: &str = "draft 26, §4.4, case 9: \"under 5.2.4: a Statement whose route reaches no text.\"";
const Q_E19_AT: &str = "encoding 3, E19: \"`envelope_at` (12) is written exactly when `envelope` (11) is; one without the other is rejected\"";
const Q_ONE_ACT: &str = "encoding 3, section 7: \"A checker handed several acts reads them as the acts a verifier holds.\"";


// ---------------------------------------------------------------- after P18 and P19 (d6bc1337)
const Q_S5_UNDER: &str = "encoding 3, section 5: \"so is key 5 (`under`), after P18: an act made for an agreement carries `for` alone, \"and the power is read from that agreement's own Terms\" (draft 26, §1), and a Statement that carries key 5 is rejected (E4).\"";
const Q_D26_NO_UNDER: &str = "draft 26, §1, **Numbering**: \"One field is no longer given: `under`, which a Statement carried beside `for`; an act made for an agreement carries `for` alone, and the power is read from that agreement's own Terms (§4.3, 5.1.2).\"";
const Q_E11_CDDL: &str = "encoding 3, E11: \"who = [2, root: hash]   ; the agreement the act is made for, by its root; tag 0 (a signer) retired (section 2)\"";
const Q_E11_ONE: &str = "encoding 3, E11: \"One form: the agreement, by its root, with E9's first item for an agreement. Anything else is rejected, under E11: `[0, signer: hash]` among it, and a role, which is never written here.\"";
const Q_D26_FOR: &str = "draft 26, §4.3, `for`: \"the root of the agreement the act is made for: the agreement in whose name it counts, where §5.6 says so; never a signer.\"";
const Q_D26_561B_PERSON: &str = "draft 26, 5.6.1(b): \"`for` names an agreement, never a person: no Terms give a power to act in a known party's own name.\"";
const Q_E14_PAIR: &str = "encoding 3, E14: \"layer-type = [ spec: hash, type: uint ]   ; exactly two items: that layer's specification; the act type, numbered within it\"";
const Q_E14_MAJOR: &str = "encoding 3, E14: \"The checker tells a sort's forms apart by its CBOR major type alone: an unsigned integer (major type 0) is one of the words, a byte string (major type 2) a K7 kind's cMIP, an array (major type 4) the pair.\"";
const Q_E14_PAIR_FAULT: &str = "encoding 3, E14: \"**Rejected under E14**: a pair of any length but two; a pair whose first item is not a byte string of 32 bytes; a pair whose second item is not an unsigned integer.\"";
const Q_D26_POWERS_PAIR: &str = "draft 26, §4.2, `powers`: \"or an act type of another layer, named as a pair: that layer's specification, by its Text act id, and the act type (§4.1).\"";
const Q_E28_SELF: &str = "encoding 3, E28: \"A pair whose `spec` is `SPEC_DRAFT_26` itself, the 32 bytes E2 gives, is **rejected**, under E28\"";
const Q_E28_NOTE: &str = "encoding 3, E28: \"**Not held**, or held and **cannot be opened**: the act passes, with a note, **unchecked**, naming 5.2.6 and the 32 bytes of `spec`, and whether that act is not held or held and not opened, as E25 and E27 give theirs (5.2.6: \"Where it is not held, or cannot be opened, the Terms are **unchecked** as to it, with a note of what is lacking, as 5.2.5 says of the words.\"; §4.4, case 2: \"there is no case: the note of what is lacking names 5.2.5 for `body`, 5.2.6 for a pair's specification.\").\"";
const Q_E28_TEXT: &str = "encoding 3, E28: \"**Held, opened, and a Text act** (as E25 tells one): nothing is found.\"";
const Q_E28_STANDIN: &str = "encoding 3, E28: \"while the stand-in stands, a writer puts that layer's spec hash in the pair's `spec`.\"";
const Q_526: &str = "draft 26, 5.2.6: \"The specification a power's sort names in its pair (§4.1, §4.2) is a Text act, named by its id. Where the act it names is held, opens and is not a Text act, the Terms are **invalid**, as 5.2.2 says of `body` (§4.4, case 2)\"";
const Q_44_ORDER: &str = "draft 26, §4.4: \"Where one fault fits two grammar rules, it is answered under one, and a verifier that finds several faults in one act names the first, in this order.\"";
const Q_D41_KIND: &str = "draft 26, §4.1: \"a field the act does not carry, being what it is (`resolves` or `continues` on a Statement of another kind than `resolve`; `role` on a Statement of another kind than `assent`)\"";
const R_526: &str = "encoding 3 at 6c4d9125 gives the checker's step for 5.2.6 (E28, its second bullet: \"the Terms are **invalid**, under 5.2.6, at §4.4's case 2\"; section 9, step 7.1; the codemeister's, to check, the report, \"For the codemeister\", item 2): the answer is draft 26's, 5.2.6 and §4.4, case 2";
const R_CM_P18: &str = "the codemeister's bytes after P18 (encoding 3 at d6bc1337, section 11, items 29 to 32), the codemeister's, to check; the MOR lead's answer 9 of 2 December (docs/lead/notes/2026-11-30-answers-p15.md, \"P18's nine\"): \"As leaned: E11 keeps `[2, root: hash]` only; the codemeister's.\"";
const R_STANDIN_SPEC: &str = "the pair's `spec` is a stand-in fingerprint of another layer's specification (E28: while Development names no specification by its Text act id, a spec hash), test data";

// The MIR at 4b21bc72 (docs/mir/MIR.md, plain sha256 4068b451…555e): the
// sentences that decide the cases that move with `for` (the build log,
// "Vectors on the MIR's Agreements part"). Every one is checked, word for
// word, against that file by the script there.
const M_ENV_CDDL_FOR: &str = "the MIR at 4b21bc72, Envelopes, §3, \"The act\", the inside's CDDL: \"? 11 => hash          ; for: the root of the agreement the act is made for (the frame, §4)\"";
const M_FOR_ONE: &str = "the MIR at 4b21bc72, Agreements, §3, \"`for` is one field\": \"Terms and Statements carry `for` as every act but an act of Identity does: the frame's common field (the frame, §4), at the inside's key 11 (Envelopes, §3; its key to check, Envelopes, §6), the root of the agreement the act is made for, by the act id of its Terms act.\"";
const M_FOR_RETIRED: &str = "the MIR at 4b21bc72, Agreements, §3, \"`for` is one field\": \"A Statement's own `for`, encoding 3's payload key 4 in the form `[2, root]` (E11), is retired, never given again.\"";
const M_STMT_RETIRED: &str = "the MIR at 4b21bc72, Agreements, §3, the Statement's CDDL: \"; retired, never given again under SPEC_DRAFT_26 (section 2): 0, 5, 7; and 4, `for`, moved to the inside's key 11 (below)\"";
const M_PRESENCE_E4: &str = "the MIR at 4b21bc72, Agreements, §3, \"Presence, in a Statement\" (E20): \"Any of these otherwise, and a retired key (0, 4, 5 or 7), is not an Agreements act (E4, E20).\"";
const M_STMT_FOR_ROW: &str = "the MIR at 4b21bc72, Agreements, §3, the Statement's table, `for`: \"the frame's common field, at the inside's key 11 (Envelopes, §3), not in the payload: the root of the agreement the act is made for: the agreement in whose name it counts, where 5.6 says so; never a signer (the frame, §4).\"";
const M_ASSENT_FOR: &str = "the MIR at 4b21bc72, Agreements, §3, \"Presence, in a Statement\": \"an assent MAY carry `for`, which is how an agreement that is a party signs by each of its signers (5.1.2).\"";
const M_TERMS_FOR_ROW: &str = "the MIR at 4b21bc72, Agreements, §3, the Terms table, `for`: \"the frame's common field, at the inside's key 11 (Envelopes, §3), not in the payload: the root of the agreement in whose name these Terms are made, an agreement authoring them (5.1.1)\"";
const M_511: &str = "the MIR at 4b21bc72, Agreements, 5.1.1: \"Terms MAY carry `for`, naming an agreement by its root (the frame, §4; §3): an agreement may author Terms. Whether Terms carrying `for` are that agreement's is answered by the cMIP in their `completion` socket (task 19); 5.1.2's fallback is for Statements and does not reach them.\"";
const M_D41_KIND: &str = "the MIR at 4b21bc72, Agreements, §3, \"Not an Agreements act, invalid, or not read\": \"a field the act does not carry, being what it is (`resolves` or `continues` on a Statement of another kind than `resolve`; `role` on a Statement of another kind than `assent`)\"";
const R_LEAD_1212_4: &str = "the MOR lead's answer 4 of 12 December, to check (docs/lead/notes/2026-12-12-answers-agreements.md, \"A3's two questions, and the codemeister's four\"): \"So one checker case, passing in form, and no grammar case of the core's: there is nothing of the core's to compute there.\"";
const R_LEAD_1212_KEEPER: &str = "the MOR lead's reading of 12 December, to check (docs/lead/notes/2026-12-12-answers-agreements.md, \"The keeper's identifier\"): \"The reading now is the part's and Envelopes' rule 26: a relay has no identity of its own, and the identifier is its operator's identity hash. The vectors' label \\\"stand-in\\\" goes at the regeneration.\" No byte moves for it; the operator is a test identity (test data)";
const R_FOR_INSIDE: &str = "`for` is written at the inside's key 11 by the core's act format (`Inside::for_`, pull request 597), not in the payload; the MOR lead's answer 1 of 12 December, to check (docs/lead/notes/2026-12-12-answers-agreements.md, \"The codemeister, before the regeneration\"): \"the inside gains an optional `for`, 32 bytes, at key 11\"";

const R_TEXT: &str = "the text alone";
const R_STANDIN_OP: &str = "a keeper's identifier: the identity hash of the relay's operator, here a test operator's (test data) (encoding 3, E6; the MOR lead's answer 9 of 30 November, to check)";
const R_LEAD_1: &str = "the MOR lead's answer 1 of 30 November, to check (docs/lead/notes/2026-11-30-answers-impact-sheet.md): \"Yes, all at once, before any vector of encoding 3 is written again; a retired key never given again.\"";
const R_LEAD_2: &str = "the MOR lead's answer 2 of 30 November, to check: \"As leaned: both rejected (E20, E19)\"";
const R_LEAD_4: &str = "the MOR lead's answer 4 of 30 November, to check: \"As leaned: yes, E27.\"";
const R_LEAD_5: &str = "the MOR lead's answer 5 of 30 November, to check: \"As leaned: rejected under E18\"";
const R_518_9: &str = "the MOR lead's answer 9 to PR 518, 30 November, to check (docs/lead/notes/2026-11-30-answers-impact-sheet.md): \"As leaned: rejected.\" The lean, in the build log's \"Vectors on the form pass\": \"E19, the rule of `amount`'s form.\"";
const R_LEAD_6: &str = "the MOR lead's answer 6 of 30 November, to check: \"As leaned: keys 12, 20, 21 and 22 written fresh; key 22's form is Money draft 15's `amount`.\"";
const R_525: &str = "the note names 5.2.5: the codemeister's answer to part B's question 12, \"the note names 5.2.5, as draft 26's case 2 says.\" Encoding 3's E25 says 5.2.5; its section 9, step 8 and \"One fault, one rule\" still say 5.2.2 (a question in the build log)";

const D_K20: &str = "the sheet predicted rejected, E4: encoding 3 as it stood then listed no key 20. Encoding 3 at df056f6d writes key 20 (section 4), so the text gives this answer";

// ================================================================ the checker's vectors

pub fn write_checker(dir: &Path) {
    let a = tid("A");
    let bb = tid("B");
    let reader = fixed("cMIP: body reader (stand-in)");
    let t11 = text_11();

    // The agreement most acts are made in: A's words (a Text act, first),
    // A's Terms naming them (A the one party), B's assent.
    let words = text_act("words/root", &a, t11, "The words of these Terms (test).", true);
    let root_p = first_terms(&a.id, &words.id, &reader);
    let root = terms_act("terms/root", &a, root_p.clone());
    let b_assent = statement_act("statement/B's assent", &bb, stmt(&root.id, kind::ASSENT, None));

    let mut valid: Vec<J> = vec![];
    let mut inv: Vec<J> = vec![];
    let push = |out: &mut Vec<J>, c: Case| out.push(case_json(&c));
    let w = |label: &str| text_act(&format!("words/{label}"), &a, t11, &format!("The words of {label} (test)."), true);

    // ---------------------------------------------------------------- the keeper field (stage one)
    let k1 = fixed("a keeper's identity (stand-in) 1");
    let k2 = fixed("a keeper's identity (stand-in) 2");
    let (lo, hi) = if k1 < k2 { (k1, k2) } else { (k2, k1) };

    let wk = w("one keeper");
    let m = terms_act("terms/one keeper", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPER, keeper(&[k1])));
    push(&mut valid, Case { name: "terms: one keeper, written as a list of one", origin: "stage one, valid 1 (sheet 6.1, v 1)", mark: "kept", differs: None, acts: vec![&m], want: PASS, decides: &[Q_KEEPER_CDDL, Q_KEY8], reading: &[R_TEXT] });
    let wk = w("two keepers");
    let m = terms_act("terms/two keepers", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPER, arr(vec![b(&lo), b(&hi)])));
    push(&mut valid, Case { name: "terms: two keepers, in the bytewise order of their encodings", origin: "stage one, valid 2 (sheet 6.1, v 2)", mark: "kept", differs: None, acts: vec![&m], want: PASS, decides: &[Q_KEEPER_CDDL, Q_E18_SORTED], reading: &[R_TEXT] });
    let wk = w("keeper bare");
    let m = terms_act("terms/keeper bare", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPER, b(&k1)));
    push(&mut inv, Case { name: "terms: one keeper written bare, 32 bytes, not a list", origin: "stage one, invalid 0 (sheet 6.2, i 0)", mark: "kept", differs: None, acts: vec![&m], want: rejected("E6"), decides: &[Q_KEY8, Q_FAULT], reading: &[R_TEXT] });
    let wk = w("keepers out of order");
    let m = terms_act("terms/keepers out of order", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPER, arr(vec![b(&hi), b(&lo)])));
    push(&mut inv, Case { name: "terms: two keepers out of order", origin: "stage one, invalid 1 (sheet 6.2, i 1)", mark: "kept", differs: None, acts: vec![&m], want: rejected("E18"), decides: &[Q_E18_SET, Q_KEY8], reading: &[R_TEXT] });
    let wk = w("keeper twice");
    let m = terms_act("terms/keeper twice", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPER, arr(vec![b(&k1), b(&k1)])));
    push(&mut inv, Case { name: "terms: the same keeper twice", origin: "stage one, invalid 2 (sheet 6.2, i 2)", mark: "kept", differs: None, acts: vec![&m], want: rejected("E18"), decides: &[Q_E18_SET, Q_KEY8], reading: &[R_TEXT] });
    let wk = w("keepers empty");
    let m = terms_act("terms/keepers empty", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPER, arr(vec![])));
    push(&mut inv, Case { name: "terms: an empty list of keepers", origin: "stage one, invalid 3 (sheet 6.2, i 3)", mark: "kept", differs: None, acts: vec![&m], want: rejected("E18"), decides: &[Q_E18_EMPTY, Q_E18_KEEPER_EMPTY, Q_FAULT_E18], reading: &[R_TEXT] });
    let wk = w("keeper 31 bytes");
    let m = terms_act("terms/keeper 31 bytes", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPER, arr(vec![Value::Bytes(k1[..31].to_vec())])));
    push(&mut inv, Case { name: "terms: a keeper whose identifier is 31 bytes", origin: "stage one, invalid 4 (sheet 6.2, i 4)", mark: "kept", differs: None, acts: vec![&m], want: rejected("E6"), decides: &[Q_E6, Q_FAULT], reading: &[R_TEXT] });

    // ---------------------------------------------------------------- previous names a Text act, a payment (stage one)
    let a_text = text_act("held/A's text", &a, t11, "A note of A's, no Agreements act (test).", true);
    let m = statement_act("held/previous a Text act", &a, stmt(&root.id, kind::CONTEST, Some(&a_text.id)));
    push(&mut inv, Case { name: "held: previous names a Text act held, of the same signer", origin: "stage one, invalid 8 (sheet 6.2, i 8)", mark: "kept", differs: None, acts: vec![&root, &a_text, &m], want: invalid(&["5.7.1"]), decides: &[Q_571, Q_E23_OTHER], reading: &["the Statement is a contest by A, the Terms' author, within the agreement (an author's later act is never an assent: draft 26, §4.3, \"An author's first act\"); stage one wrote an assent"] });
    let pay = payment_act("held/A's payment", &a, &bb.id, &root.id);
    let m = statement_act("held/previous a payment", &a, stmt(&root.id, kind::CONTEST, Some(&pay.id)));
    push(&mut inv, Case { name: "held: previous names a payment held, of the same signer (a Money claim)", origin: "stage one, invalid 9 (sheet 6.2, i 9)", mark: "kept", differs: None, acts: vec![&root, &pay, &m], want: invalid(&["5.7.1"]), decides: &[Q_571, Q_E23_OTHER], reading: &["the payment written as a Money claim (type 3) under Money draft 14's spec hash, as stage one wrote it; the checker reads none of its payload", "the Statement is a contest by A, as in the case before"] });

    // ---------------------------------------------------------------- the act body names (stage one)
    let w_absent = w("not held");
    let other = w("held, another");
    let m = terms_act("terms/words not held", &a, first_terms(&a.id, &w_absent.id, &reader));
    push(&mut valid, Case { name: "held: Terms, with another Text act held but not the one body names: not invalid, a note naming 5.2.5 (the words unchecked)", origin: "stage one, valid 4 (sheet 6.1, v 4)", mark: "rewritten", differs: None, acts: vec![&other, &m], want: noted(&["5.2.5"]), decides: &[Q_CASE2_NOTE, Q_525, Q_E25_NOTE], reading: &[R_525, "the note names the act lacking, `words/not held`, not held"] });
    let w_public = w("held, public");
    let m = terms_act("terms/words held", &a, first_terms(&a.id, &w_public.id, &reader));
    push(&mut valid, Case { name: "held: Terms, with the Text act their body names held and public", origin: "stage one, valid 5 (sheet 6.1, v 5)", mark: "kept", differs: None, acts: vec![&w_public, &m], want: PASS, decides: &[Q_E25_FOUND, Q_E25_TEXT], reading: &[R_TEXT] });
    let m = terms_act("terms/words a Statement", &a, first_terms(&a.id, &b_assent.id, &reader));
    push(&mut inv, Case { name: "held: Terms whose body names a Statement held", origin: "stage one, invalid 10 (sheet 6.2, i 10)", mark: "kept", differs: None, acts: vec![&b_assent, &m], want: invalid(&["5.2.2"]), decides: &[Q_522, Q_E25_NOT], reading: &[R_TEXT] });
    let x = make(Make { label: "words/TEXT type 1", who: &a, spec: t11, type_: 1, payload: text_payload("Words under TEXT, type 1 (test)."), public: true });
    let m = terms_act("terms/words TEXT type 1", &a, first_terms(&a.id, &x.id, &reader));
    push(&mut inv, Case { name: "held: Terms whose body names an act under TEXT (Text draft 11) of type 1", origin: "stage one, invalid 11 (sheet 6.2, i 11)", mark: "kept", differs: None, acts: vec![&x, &m], want: invalid(&["5.2.2"]), decides: &[Q_522, Q_E25_NOT, Q_E25_TEXT], reading: &[R_TEXT] });
    let x = make(Make { label: "words/TEXT bytes", who: &a, spec: t11, type_: 0, payload: P::new().set(0, Value::Bytes(b"Words as a byte string (test).".to_vec())), public: true });
    let m = terms_act("terms/words TEXT bytes", &a, first_terms(&a.id, &x.id, &reader));
    push(&mut inv, Case { name: "held: Terms whose body names an act under TEXT (Text draft 11), type 0, its field 0 a byte string", origin: "stage one, invalid 12 (sheet 6.2, i 12)", mark: "kept", differs: None, acts: vec![&x, &m], want: invalid(&["5.2.2"]), decides: &[Q_522, Q_E25_NOT, Q_TEXT_11], reading: &[R_TEXT] });
    let x = text_act("words/private", &a, t11, "Private words (test).", false);
    let m = terms_act("terms/words private", &a, first_terms(&a.id, &x.id, &reader));
    let held = x.without_key();
    push(&mut valid, Case { name: "held: Terms whose body names a private Text act held without its key: not invalid, a note naming 5.2.5 (the words unchecked)", origin: "stage one, valid 6 (sheet 6.1, v 6)", mark: "rewritten", differs: None, acts: vec![&held, &m], want: noted(&["5.2.5"]), decides: &[Q_CASE2_NOTE, Q_525, Q_E25_NOTE], reading: &[R_525, "the note names the act lacking, `words/private`, held and not opened"] });
    let spot = socket(&fixed("cMIP: spot (stand-in)"), Value::Null);
    let p = first_terms(&a.id, &b_assent.id, &reader).set(tk::PARTIES, arr(vec![party_signer(&a.id), role(spot.clone())])).set(tk::IN_FORCE, socket(&fixed("cMIP: completion (stand-in)"), Value::Null));
    let m = terms_act("terms/words a Statement, a role", &a, p);
    push(&mut inv, Case { name: "held: Terms whose body names a Statement held, with a role (its spot socket, and nothing else) and `completion` present: 5.2.2 alone", origin: "stage one, invalid 13 (sheet 6.2, i 13)", mark: "rewritten", differs: None, acts: vec![&b_assent, &m], want: invalid(&["5.2.2"]), decides: &[Q_CASE2, Q_CASE3, Q_522, Q_E10], reading: &["the role carries its spot socket, so case 3 finds nothing; a role lacking its sort is no case now (its key 0 is retired, E10)"] });
    let x = text_act("words/Text draft 10", &a, text_hash("Text draft 10"), "Words under Text draft 10 (test).", true);
    let m = terms_act("terms/words Text draft 10", &a, first_terms(&a.id, &x.id, &reader));
    push(&mut valid, Case { name: "held: Terms whose body names a Text act made under an earlier Text draft's spec hash (Text draft 10)", origin: "stage one, valid 7 (sheet 6.1, v 7)", mark: "kept", differs: None, acts: vec![&x, &m], want: PASS, decides: &[Q_E25_LIST, Q_E25_FOUND], reading: &[R_TEXT] });

    // ---------------------------------------------------------------- authors (encoding-3 branch)
    let pos = |label: &str| fixed(&format!("a stand-in {label}"));
    let wv1 = w("V 1");
    let other_root = pos("root of another agreement, named as a party");
    let bake = pos("bake of an envelope");
    let k9 = socket(&fixed("cMIP: keepers, at how many an act must be (stand-in)"), arr(vec![u(1)]));
    let powers = sorted_set(vec![
        arr(vec![u(0), socket(&fixed("cMIP: power, assent (stand-in)"), Value::Null)]),
        arr(vec![u(1), socket(&fixed("cMIP: power, counter signature (stand-in)"), Value::Null)]),
        arr(vec![u(2), socket(&fixed("cMIP: power, contest (stand-in)"), Value::Null)]),
        arr(vec![u(3), socket(&fixed("cMIP: power, resolves (stand-in)"), Value::Null)]),
        arr(vec![b(&fixed("cMIP: a K7 kind (stand-in)")), socket(&fixed("cMIP: power, a K7 kind (stand-in)"), Value::Null)]),
    ]);
    let v1 = first_terms(&a.id, &wv1.id, &reader)
        .set(tk::PARTIES, arr(vec![party_signer(&a.id), party_signer(&bb.id), role(spot.clone()), arr(vec![u(2), b(&other_root)])]))
        .set(tk::AUTHORS, arr(vec![u(0), u(1), u(2)]))
        .set(tk::RELIES_ON, sorted_set(vec![b(&pos("piece relied on 1")), b(&pos("piece relied on 2"))]))
        .set(tk::IN_FORCE, socket(&fixed("cMIP: completion (stand-in)"), Value::Null))
        .set(tk::POWERS, powers.clone())
        .set(tk::KEEPER, keeper(&[k1, k2]))
        .set(tk::ANCHORING, b(&fixed("an anchoring's identifier (stand-in)")))
        .set(tk::ENVELOPE, b(&bake))
        .set(tk::ENVELOPE_AT, b(&bake))
        .set(tk::CONDITION, socket(&fixed("cMIP: ending condition (stand-in)"), Value::Null))
        .set(tk::KEEPERS_CMIP, k9.clone())
        .set(tk::CLOSING_POINTER, sorted_set(vec![b(&pos("root of an earlier agreement 1")), b(&pos("root of an earlier agreement 2"))]))
        .set(tk::AMOUNT, amount(&pos("unit"), 1500));
    let m = terms_act("terms/V 1, every optional field", &a, v1);
    push(&mut inv, Case { name: "terms: every optional field of encoding 3's section 4 at once (keys 5, 6, 7, 8, 9, 11, 12, 13, 20, 21, 22); an author at position 2 naming a party named by role", origin: "encoding-3 branch, invalid 14 (verifier 2's V 1; sheet 7.1)", mark: "rewritten", differs: None, acts: vec![&m], want: invalid(&["5.3.1"]), decides: &[Q_531_MUST, Q_531_INVALID, Q_CASE5, Q_STEP74], reading: &["the optional fields as encoding 3 gives them now: the receiver, `control`, `calls` and `data` gone (retired, section 2); the keepers' socket, the closing pointer and the amount added"] });
    let wv7 = w("V 7");
    let p = first_terms(&a.id, &wv7.id, &reader).set(tk::PARTIES, arr(vec![role(spot.clone())])).set(tk::AUTHORS, arr(vec![u(0)])).set(tk::IN_FORCE, socket(&fixed("cMIP: completion (stand-in)"), Value::Null));
    let m = terms_act("terms/V 7, an author by role", &a, p);
    push(&mut inv, Case { name: "terms: no party named as a signer, the one author a party named by role, signed by A, who is no party: both faults of case 5 listed, the author's first", origin: "encoding-3 branch, invalid 15 (verifier 2's V 7; sheet 7.1)", mark: "kept", differs: None, acts: vec![&m], want: invalid(&["5.3.1", "5.3.1"]), decides: &[Q_531_MUST, Q_531_INVALID, Q_CASE5, Q_STEP74, Q_E13_SIGNER, Q_SEVERAL], reading: &[R_TEXT] });
    let w84 = w("line 84");
    let p = first_terms(&a.id, &w84.id, &reader).set(tk::PARTIES, arr(vec![party_signer(&a.id), role(spot.clone())])).set(tk::AUTHORS, arr(vec![u(1)])).set(tk::IN_FORCE, socket(&fixed("cMIP: completion (stand-in)"), Value::Null));
    let m = terms_act("terms/line 84, an author by role", &a, p);
    push(&mut inv, Case { name: "terms: the one author named in `authors` a party named by role, `completion` present, the signer a party named as a signer", origin: "encoding-3 branch, invalid 16 (sheet 7.1)", mark: "kept", differs: None, acts: vec![&m], want: invalid(&["5.3.1"]), decides: &[Q_531_MUST, Q_531_INVALID, Q_CASE5], reading: &[R_TEXT] });
    let wnp = w("signer no party");
    let m = terms_act("terms/signed by A, naming only B", &a, first_terms(&bb.id, &wnp.id, &reader));
    push(&mut inv, Case { name: "terms: one party, B, named as a signer and named in `authors`; signed by A, who is no party", origin: "encoding-3 branch, invalid 17 (sheet 7.1)", mark: "kept", differs: None, acts: vec![&m], want: invalid(&["5.3.1"]), decides: &[Q_531_INVALID, Q_CASE5, Q_E13_SIGNER], reading: &[R_TEXT] });
    let bad_text = make_full(Make { label: "words/a Text act carrying acks", who: &a, spec: t11, type_: 0, payload: text_payload("Words in a text act carrying acks (test)."), public: true }, Some(vec![fixed("an act acknowledged (stand-in)")]));
    let m = terms_act("terms/words a Text act carrying acks", &a, first_terms(&a.id, &bad_text.id, &reader));
    push(&mut inv, Case { name: "held: Terms whose body names a Text act (Text draft 11, type 0, field 0 a text string) that carries `acks`, which its own Text draft makes invalid", origin: "encoding-3 branch, invalid 18 (sheet 7.1)", mark: "kept", differs: None, acts: vec![&bad_text, &m], want: invalid(&["5.2.2"]), decides: &[Q_522_TEXT_INVALID, Q_522, Q_E25_RULES, Q_TEXT_11_ACKS], reading: &[R_TEXT] });

    // ---------------------------------------------------------------- key 20 (encoding-3 branch, rewritten; and part 3)
    let wk = w("key 20 beside key 8");
    let m = terms_act("terms/key 20 beside key 8", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPER, keeper(&[k1, k2])).set(tk::KEEPERS_CMIP, k9.clone()));
    push(&mut valid, Case { name: "terms: two keepers (key 8) and, beside them, the keepers' socket (task K9) under key 20", origin: "encoding-3 branch, valid 10 (sheet 7.1); part 3, key 20, passing", mark: "rewritten", differs: Some(D_K20), acts: vec![&m], want: PASS, decides: &[Q_K20, Q_D26_K9], reading: &[R_LEAD_6] });
    let wk = w("key 20 without key 8");
    let m = terms_act("terms/key 20 without key 8", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPERS_CMIP, k9.clone()));
    push(&mut inv, Case { name: "terms: the keepers' socket under key 20, and no keeper (no key 8)", origin: "encoding-3 branch, invalid 19 (sheet 7.1); part 3, key 20 without key 8", mark: "rewritten", differs: Some("the sheet predicted rejected, E4 (key 20 unlisted then); encoding 3 at df056f6d writes key 20 and names E19 for it alone"), acts: vec![&m], want: rejected("E19"), decides: &[Q_K20_ONLY], reading: &[R_LEAD_2] });
    let wk = w("key 20 not a fingerprint");
    let m = terms_act("terms/key 20 cmip not a fingerprint", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPER, keeper(&[k1, k2])).set(tk::KEEPERS_CMIP, arr(vec![txt("keepers: any one of those named"), arr(vec![u(1)])])));
    push(&mut inv, Case { name: "terms: two keepers, and under key 20 a socket whose cMIP is a text, not a fingerprint", origin: "encoding-3 branch, invalid 21 (sheet 7.1); part 3, key 20's cMIP", mark: "rewritten", differs: Some("the sheet predicted rejected, E4 (key 20 unlisted then); encoding 3 at df056f6d gives invalid, 5.2.1"), acts: vec![&m], want: invalid(&["5.2.1"]), decides: &[Q_K20_FP, Q_521], reading: &[R_LEAD_6] });
    let wk = w("key 20 bare");
    let m = terms_act("terms/key 20 not a socket", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPER, keeper(&[k1, k2])).set(tk::KEEPERS_CMIP, b(&fixed("cMIP: keepers, at how many an act must be (stand-in)"))));
    push(&mut inv, Case { name: "terms: two keepers, and under key 20 a bare fingerprint, not a socket", origin: "encoding-3 branch, invalid 22 (sheet 7.1); part 3, key 20 not a socket", mark: "rewritten", differs: Some("the sheet predicted rejected, E4 (key 20 unlisted then); encoding 3 at df056f6d gives E7"), acts: vec![&m], want: rejected("E7"), decides: &[Q_K20, Q_E7], reading: &[R_LEAD_6] });
    let wk = w("key 20 after a power");
    let bad_power = arr(vec![arr(vec![u(0), arr(vec![txt("power: any party"), Value::Null])])]);
    let m = terms_act("terms/a power's cMIP and key 20's not fingerprints", &a, first_terms(&a.id, &wk.id, &reader).set(tk::POWERS, bad_power).set(tk::KEEPER, keeper(&[k1, k2])).set(tk::KEEPERS_CMIP, arr(vec![txt("keepers: any one of those named"), Value::Null])));
    push(&mut inv, Case { name: "terms: a power's cMIP and the keepers' socket's cMIP both texts, not fingerprints: two cases of 5.2.1, the power's first, then key 20's", origin: "part 3, key 20's cMIP after each power's socket", mark: "new", differs: None, acts: vec![&m], want: invalid(&["5.2.1", "5.2.1"]), decides: &[Q_S4_ITEM1, Q_K20_FP, Q_SEVERAL], reading: &[R_LEAD_6, "the two cases are listed in section 4's order: the power's socket, then the keepers' socket"] });

    // ---------------------------------------------------------------- a new first act closing an earlier agreement (rewritten)
    let wo = w("an earlier agreement");
    let old_root = terms_act("terms/an earlier agreement's root", &a, first_terms(&a.id, &wo.id, &reader).set(tk::KEEPER, keeper(&[k1])));
    let wn = w("a new agreement closing the earlier one");
    let m = terms_act("terms/a new first act, its closing pointer naming the earlier root", &a, first_terms(&a.id, &wn.id, &reader).set(tk::KEEPER, keeper(&[k2])).set(tk::CLOSING_POINTER, arr(vec![b(&old_root.id)])));
    push(&mut valid, Case { name: "held: an earlier agreement (its one Terms act, naming keeper 1), and a new first act, naming keeper 2, whose `closing_pointer` names the earlier root", origin: "encoding-3 branch, valid 11 (sheet 7.1)", mark: "rewritten", differs: None, acts: vec![&wo, &old_root, &wn, &m], want: PASS, decides: &[Q_D26_554, Q_K21], reading: &[R_LEAD_6, "whether the pointer dissolves the earlier agreement is the grammar's (encoding 3, section 4, key 21: \"Whether a pointer dissolves the agreement it names is the grammar's (5.5.4), from other acts: the checker reads no more of it.\")"] });
    let wn = w("a new agreement naming the earlier one in key 1");
    let m = terms_act("terms/a new first act naming the earlier agreement in key 1", &a, first_terms(&a.id, &wn.id, &reader).set(tk::KEEPER, keeper(&[k2])).set(tk::AGREEMENT, b(&old_root.id)));
    push(&mut inv, Case { name: "terms: a new first act naming an earlier agreement's root under key 1 (`agreement`, retired)", origin: "encoding-3 branch, invalid 23 (sheet 7.1)", mark: "kept", differs: Some("the sheet gives E19 while key 1 is kept, E4 once retired: encoding 3 at df056f6d retires it, so E4"), acts: vec![&m], want: rejected("E4"), decides: &[Q_RETIRED, Q_E4], reading: &[R_LEAD_1] });

    // ---------------------------------------------------------------- not this encoding (stage one)
    let v2 = an::Terms { parties: Some(vec![an::Party::Signer(a.id)]), authors: Some(vec![0]), body: Some(an::Body::new(mor_core::hash::work_hash(b"Encoding 2's words (test)."), an::Socket::new(reader, Value::Null))), ..Default::default() };
    let p = P(v2.to_payload().unwrap().into_iter().map(|(k, v)| (if let Value::Uint(k) = k { k } else { unreachable!() }, v)).collect());
    let enc2_terms = make(Make { label: "act/draft 25", who: &a, spec: an::SPEC_DRAFT_25, type_: an::types::TERMS, payload: p, public: true });
    push(&mut inv, Case { name: "act: a Terms act of encoding 2 (valid there), under draft 25's spec hash", origin: "stage one, invalid 14 (sheet 6.2, i 14)", mark: "kept", differs: None, acts: vec![&enc2_terms], want: Want { verdict: "not this encoding", rule: Some("E2"), invalid: &[], notes: &[] }, decides: &[Q_E2, Q_E2_OLD, Q_STEP3], reading: &["the payload written by verifier 2's builder (`Terms::to_payload`), encoding 2's bytes"] });
    let rep = an::Report { call: an::CallRef { act: root.id, task: Some(6) }, relies_on: None, lines: None };
    let p = P(rep.to_payload().unwrap().into_iter().map(|(k, v)| (if let Value::Uint(k) = k { k } else { unreachable!() }, v)).collect());
    let m = make(Make { label: "act/report", who: &a, spec: an::SPEC_REPORT_BLOCK_4, type_: an::types::REPORT, payload: p, public: true });
    push(&mut inv, Case { name: "act: a report under the report block's fourth proposal's spec hash, valid under encoding 2's E21", origin: "stage one, invalid 15 (sheet 6.2, i 15)", mark: "kept", differs: None, acts: vec![&m], want: Want { verdict: "not this encoding", rule: Some("E2"), invalid: &[], notes: &[] }, decides: &[Q_E2, Q_E2_REPORT, Q_E2_OLD], reading: &["the payload written by verifier 2's builder (`Report::to_payload`), encoding 2's bytes"] });
    let m = make(Make { label: "act/report block type 1", who: &a, spec: an::SPEC_REPORT_BLOCK_4, type_: 1, payload: root_p.clone(), public: true });
    push(&mut inv, Case { name: "act: type 1 under the report block's spec hash (a Terms payload of encoding 3)", origin: "stage one, invalid 16 (sheet 6.2, i 16)", mark: "kept", differs: None, acts: vec![&m], want: Want { verdict: "not this encoding", rule: Some("E2"), invalid: &[], notes: &[] }, decides: &[Q_E2, Q_STEP3], reading: &["the spec hash is read before the type (section 9, step 3), so the type is never reached"] });

    // ================================================================ part 3: encoding 3's new bytes (pull request 516)
    // ---------------------------------------------------------------- Statement key 12, `role`
    let wr = w("an offer with a role");
    let offer = terms_act("terms/an offer: A, and a role", &a, first_terms(&a.id, &wr.id, &reader).set(tk::PARTIES, arr(vec![party_signer(&a.id), role(spot.clone())])));
    let m = statement_act("statement/B's assent filling the role at position 1", &bb, stmt(&offer.id, kind::ASSENT, None).set(sk::ROLE, u(1)));
    push(&mut valid, Case { name: "statement: an assent naming the role it fills, `role` 1 (key 12)", origin: "part 3, key 12, passing", mark: "new", differs: None, acts: vec![&m], want: PASS, decides: &[Q_K12, Q_D26_ROLE], reading: &[R_LEAD_6] });
    let m = statement_act("statement/B's assent, role at position 0 (a signer)", &bb, stmt(&offer.id, kind::ASSENT, None).set(sk::ROLE, u(0)));
    push(&mut valid, Case { name: "held: an assent whose `role` names position 0 of the Terms held, a party named as a signer, not a role: the K5 cMIP's, no case for the checker", origin: "part 3, key 12, a position that names no role", mark: "new", differs: None, acts: vec![&wr, &offer, &m], want: PASS, decides: &[Q_K12_K5], reading: &["the MOR lead's answer 3 of 30 November, to check: \"As leaned: the K5 cMIP's, answered not valid.\""] });
    for (label, k, kname) in [("a counter signature", kind::COUNTER_SIGNATURE, "kind 1"), ("a contest", kind::CONTEST, "kind 2")] {
        let m = statement_act(&format!("statement/{label} carrying role"), &bb, stmt(&offer.id, k, None).set(sk::ROLE, u(1)));
        let name = format!("statement: {label} ({kname}) carrying `role` (key 12)");
        push(&mut inv, Case { name: Box::leak(name.into_boxed_str()), origin: "part 3, key 12 on another kind", mark: "new", differs: None, acts: vec![&m], want: rejected("E20"), decides: &[Q_K12_KIND], reading: &[R_LEAD_2] });
    }
    let tip1 = fixed("a tip (stand-in) 1");
    let tip2 = fixed("a tip (stand-in) 2");
    let m = statement_act("statement/a resolve carrying role", &bb, stmt(&offer.id, kind::RESOLVE, None).set(sk::RESOLVES, sorted_set(vec![b(&tip1), b(&tip2)])).set(sk::CONTINUES, b(&tip1)).set(sk::ROLE, u(1)));
    push(&mut inv, Case { name: "statement: a resolve (kind 3) carrying `role` (key 12)", origin: "part 3, key 12 on another kind", mark: "new", differs: None, acts: vec![&m], want: rejected("E20"), decides: &[Q_K12_KIND], reading: &[R_LEAD_2] });
    let m = statement_act("statement/a K7 kind carrying role", &bb, stmt(&offer.id, 0, None).set(sk::KIND, socket(&fixed("cMIP: a K7 kind (stand-in)"), Value::Null)).set(sk::ROLE, u(1)));
    push(&mut inv, Case { name: "statement: a Statement of a K7 kind carrying `role` (key 12)", origin: "part 3, key 12 on another kind", mark: "new", differs: None, acts: vec![&m], want: rejected("E20"), decides: &[Q_K12_KIND], reading: &[R_LEAD_2] });
    for (label, val) in [("a text", txt("1")), ("a byte string", Value::Bytes(vec![1])), ("a negative integer", Value::Nint(0))] {
        let m = statement_act(&format!("statement/role {label}"), &bb, stmt(&offer.id, kind::ASSENT, None).set(sk::ROLE, val));
        let name = format!("statement: an assent whose `role` is {label}, not an unsigned integer");
        push(&mut inv, Case { name: Box::leak(name.into_boxed_str()), origin: "part 3, key 12 not an unsigned integer", mark: "new", differs: None, acts: vec![&m], want: rejected("E20"), decides: &[Q_K12_UINT], reading: &[R_LEAD_2] });
    }

    // ---------------------------------------------------------------- Terms key 21, `closing_pointer`
    let ra = fixed("root of an earlier agreement (stand-in) a");
    let rb = fixed("root of an earlier agreement (stand-in) b");
    let (r_lo, r_hi) = if ra < rb { (ra, rb) } else { (rb, ra) };
    let cp = |label: &str, v: Value, extra: Option<(u64, Value)>| {
        let wc = w(label);
        let mut p = first_terms(&a.id, &wc.id, &reader).set(tk::CLOSING_POINTER, v);
        if let Some((k, x)) = extra {
            p = p.set(k, x);
        }
        terms_act(&format!("terms/{label}"), &a, p)
    };
    let m = cp("closing pointer, two roots sorted", arr(vec![b(&r_lo), b(&r_hi)]), None);
    push(&mut valid, Case { name: "terms: `closing_pointer` (key 21) naming two roots, sorted", origin: "part 3, key 21, passing", mark: "new", differs: None, acts: vec![&m], want: PASS, decides: &[Q_K21, Q_D26_554], reading: &[R_LEAD_6] });
    let m = cp("closing pointer, out of order", arr(vec![b(&r_hi), b(&r_lo)]), None);
    push(&mut inv, Case { name: "terms: `closing_pointer` naming two roots out of order", origin: "part 3, key 21 unsorted", mark: "new", differs: None, acts: vec![&m], want: rejected("E18"), decides: &[Q_K21_FAULT, Q_E18_SET], reading: &[R_LEAD_6] });
    let m = cp("closing pointer, a root twice", arr(vec![b(&r_lo), b(&r_lo)]), None);
    push(&mut inv, Case { name: "terms: `closing_pointer` naming one root twice", origin: "part 3, key 21 repeated", mark: "new", differs: None, acts: vec![&m], want: rejected("E18"), decides: &[Q_K21_FAULT, Q_E18_SET], reading: &[R_LEAD_6] });
    let m = cp("closing pointer, empty", arr(vec![]), None);
    push(&mut inv, Case { name: "terms: `closing_pointer` present and empty", origin: "part 3, key 21 empty", mark: "new", differs: None, acts: vec![&m], want: rejected("E18"), decides: &[Q_K21_FAULT, Q_E18_EMPTY], reading: &[R_LEAD_6] });
    let m = cp("closing pointer, 31 bytes", arr(vec![Value::Bytes(r_lo[..31].to_vec())]), None);
    push(&mut inv, Case { name: "terms: `closing_pointer` whose one entry is 31 bytes", origin: "part 3, key 21 an entry not a fingerprint", mark: "new", differs: None, acts: vec![&m], want: rejected("E5"), decides: &[Q_K21_FAULT], reading: &[R_LEAD_6] });
    let m = cp("closing pointer, a root also relied on", arr(vec![b(&ra)]), Some((tk::RELIES_ON, arr(vec![b(&ra)]))));
    push(&mut inv, Case { name: "terms: one root both in `closing_pointer` and in `relies_on`", origin: "part 3, key 21 and relies_on", mark: "new", differs: None, acts: vec![&m], want: rejected("E18"), decides: &[Q_K21_REL, Q_E18_CLOSED], reading: &[R_LEAD_5] });

    // ---------------------------------------------------------------- Terms key 22, `amount`
    let unit = fixed("a unit's Text act (stand-in)");
    let am = |label: &str, v: Value| {
        let wa = w(label);
        terms_act(&format!("terms/{label}"), &a, first_terms(&a.id, &wa.id, &reader).set(tk::AMOUNT, v))
    };
    let m = am("amount, Money draft 15's form", amount(&unit, 1500));
    push(&mut valid, Case { name: "terms: `amount` (key 22), `[unit, 1500]`, Money draft 15's form", origin: "part 3, key 22, passing", mark: "new", differs: None, acts: vec![&m], want: PASS, decides: &[Q_K22, Q_D26_592], reading: &[R_LEAD_6, "Money draft 15 is under review (pull request 509): the form follows it at commit d0f77ae1, as encoding 3 says"] });
    for (label, v) in [
        ("a bare value", u(1500)),
        ("three items", arr(vec![b(&unit), u(1500), u(2)])),
        ("one item", arr(vec![b(&unit)])),
        ("a unit of 31 bytes", arr(vec![Value::Bytes(unit[..31].to_vec()), u(1500)])),
        ("a value written as text", arr(vec![b(&unit), txt("1500")])),
        ("a negative value", arr(vec![b(&unit), Value::Nint(0)])),
        ("a list of two amounts", arr(vec![amount(&unit, 1500), amount(&unit, 1)])),
    ] {
        let m = am(&format!("amount, {label}"), v);
        let name = format!("terms: `amount` written as {label}");
        push(&mut inv, Case { name: Box::leak(name.into_boxed_str()), origin: "part 3, key 22 malformed", mark: "new", differs: None, acts: vec![&m], want: rejected("E19"), decides: &[Q_K22_FAULT], reading: &[R_LEAD_6] });
    }

    // ---------------------------------------------------------------- every retired key and value, one case each
    let retired_terms: &[(u64, &str, Value)] = &[
        (tk::REPLACES, "key 0, `replaces`", b(&root.id)),
        (tk::AGREEMENT, "key 1, `agreement`", b(&root.id)),
        (tk::RECEIVER, "key 10, the receiver", arr(vec![u(0), u(0)])),
        (tk::CONTROL, "key 14, `control`", socket(&fixed("cMIP: control (stand-in)"), Value::Null)),
        (tk::CALLS, "key 15, `calls`", arr(vec![arr(vec![u(6), u(2)])])),
        (tk::DATA, "key 16, `data`", socket(&fixed("cMIP: data (stand-in)"), Value::Null)),
        (tk::RESOLVES, "key 17, `resolves`", sorted_set(vec![b(&tip1), b(&tip2)])),
        (tk::CONTINUES, "key 18, `continues`", b(&tip1)),
    ];
    for (k, label, v) in retired_terms {
        let wx = w(&format!("retired {label}"));
        let m = terms_act(&format!("terms/retired {label}"), &a, first_terms(&a.id, &wx.id, &reader).set(*k, v.clone()));
        let name = format!("terms: a first Terms act carrying Terms {label} alone (retired)");
        push(&mut inv, Case { name: Box::leak(name.into_boxed_str()), origin: "part 3, a retired key", mark: "new", differs: None, acts: vec![&m], want: rejected("E4"), decides: &[Q_RETIRED, Q_RETIRED_NEVER, Q_E4], reading: &[R_LEAD_1] });
    }
    for (k, label, v) in [(sk::AGREEMENT, "key 0, `agreement`", b(&root.id)), (sk::ANSWERS, "key 7, `answers`", b(&root.id))] {
        let m = statement_act(&format!("statement/retired {label}"), &bb, stmt(&root.id, kind::ASSENT, None).set(k, v));
        let name = format!("statement: B's assent carrying a Statement's {label} (retired)");
        push(&mut inv, Case { name: Box::leak(name.into_boxed_str()), origin: "part 3, a retired key", mark: "new", differs: None, acts: vec![&m], want: rejected("E4"), decides: &[Q_RETIRED, Q_RETIRED_NEVER, Q_E4], reading: &[R_LEAD_1] });
    }
    for (k, label, v) in [(0u64, "key 0, its sort", u(3)), (1u64, "key 1, its `what`", b(&fixed("what: an identity that fits (stand-in)")))] {
        let wx = w(&format!("retired role {label}"));
        let r = arr(vec![u(1), Value::Map(vec![(u(k), v), (u(2), spot.clone())])]);
        let m = terms_act(&format!("terms/retired role {label}"), &a, first_terms(&a.id, &wx.id, &reader).set(tk::PARTIES, arr(vec![party_signer(&a.id), r])));
        let name = format!("terms: a role whose map carries {label}, beside its spot socket (retired)");
        push(&mut inv, Case { name: Box::leak(name.into_boxed_str()), origin: "part 3, a retired key", mark: "new", differs: None, acts: vec![&m], want: rejected("E4"), decides: &[Q_RETIRED, Q_E10], reading: &[R_LEAD_1] });
    }
    let wx = w("retired power sort 4");
    let m = terms_act("terms/retired power sort 4", &a, first_terms(&a.id, &wx.id, &reader).set(tk::POWERS, arr(vec![arr(vec![u(4), socket(&fixed("cMIP: power, replaces (stand-in)"), Value::Null)])])));
    push(&mut inv, Case { name: "terms: a power of sort 4, `replaces` (retired)", origin: "part 3, a retired value", mark: "new", differs: None, acts: vec![&m], want: rejected("E14"), decides: &[Q_RETIRED, Q_E14], reading: &[R_LEAD_1] });

    // ---------------------------------------------------------------- E27: what a Statement's `terms` names
    let m = statement_act("statement/B's contest naming the root held", &bb, stmt(&root.id, kind::CONTEST, None));
    push(&mut valid, Case { name: "held: a Statement whose `terms` names a Terms act of this encoding, held: nothing found", origin: "part 3, E27, passing", mark: "new", differs: None, acts: vec![&words, &root, &m], want: PASS, decides: &[Q_E27_FOUND], reading: &[R_LEAD_4] });
    let m = statement_act("statement/terms names a Statement", &bb, stmt(&b_assent.id, kind::CONTEST, None));
    push(&mut inv, Case { name: "held: a Statement whose `terms` names a Statement held (B's assent)", origin: "part 3, E27", mark: "new", differs: None, acts: vec![&b_assent, &m], want: invalid(&["5.2.4"]), decides: &[Q_E27_NOT, Q_524, Q_CASE9], reading: &[R_LEAD_4] });
    let m = statement_act("statement/terms names a Text act", &bb, stmt(&words.id, kind::ASSENT, None));
    push(&mut inv, Case { name: "held: a Statement whose `terms` names a Text act held", origin: "part 3, E27", mark: "new", differs: None, acts: vec![&words, &m], want: invalid(&["5.2.4"]), decides: &[Q_E27_NOT, Q_524, Q_CASE9], reading: &[R_LEAD_4] });
    let m = statement_act("statement/terms names a Terms act of encoding 2", &bb, stmt(&enc2_terms.id, kind::ASSENT, None));
    push(&mut inv, Case { name: "held: a Statement whose `terms` names a Terms act of encoding 2 (draft 25's spec hash) held", origin: "part 3, E27", mark: "new", differs: None, acts: vec![&enc2_terms, &m], want: invalid(&["5.2.4"]), decides: &[Q_E27_NOT, Q_524], reading: &[R_LEAD_4] });
    let gone = fixed("Terms not held (stand-in)");
    let m = statement_act("statement/terms names an act not held", &bb, stmt(&gone, kind::ASSENT, None));
    push(&mut valid, Case { name: "held: a Statement whose `terms` names an act not held, another act held beside it: a note naming 5.2.4, unchecked", origin: "part 3, E27, not held", mark: "new", differs: None, acts: vec![&root, &m], want: noted(&["5.2.4"]), decides: &[Q_E27_NOTE, Q_524], reading: &[R_LEAD_4, "the note names the act lacking (Terms not held, a stand-in id), not held"] });
    let wp = text_act("words/private Terms", &a, t11, "The words of private Terms (test).", true);
    let priv_terms = make(Make { label: "terms/private Terms", who: &a, spec: SPEC_DRAFT_26, type_: TERMS, payload: first_terms(&a.id, &wp.id, &reader), public: false });
    let m = statement_act("statement/terms names private Terms held without key", &bb, stmt(&priv_terms.id, kind::ASSENT, None));
    let held = priv_terms.without_key();
    push(&mut valid, Case { name: "held: a Statement whose `terms` names a private Terms act held without its key: a note naming 5.2.4, unchecked", origin: "part 3, E27, held and not opened", mark: "new", differs: None, acts: vec![&held, &m], want: noted(&["5.2.4"]), decides: &[Q_E27_NOTE, Q_524], reading: &[R_LEAD_4, "the note names the act lacking, `terms/private Terms`, held and not opened"] });

    // ---------------------------------------------------------------- E23, by key 1
    let m1 = statement_act("statement/B's contest after his assent", &bb, stmt(&root.id, kind::CONTEST, Some(&b_assent.id)));
    push(&mut valid, Case { name: "held: B's contest naming the root in `terms` and his assent to the root in `previous`: the same agreement, by key 1", origin: "part 3, E23 by key 1, passing", mark: "new", differs: None, acts: vec![&root, &b_assent, &m1], want: PASS, decides: &[Q_E23_SAME, Q_E23_FOUND], reading: &[R_TEXT] });
    let m2 = statement_act("statement/A's contest after her Terms act", &a, stmt(&root.id, kind::CONTEST, Some(&root.id)));
    push(&mut valid, Case { name: "held: A's contest naming her own Terms act in `terms` and in `previous` (her next act within the agreement it is the root of)", origin: "part 3, E23 by key 1, a Terms act's own id", mark: "new", differs: None, acts: vec![&root, &m2], want: PASS, decides: &[Q_E23_SAME, Q_E17_FIRST], reading: &[R_TEXT] });
    let wy = w("another agreement Y");
    let y = terms_act("terms/another agreement Y, naming A and B", &a, first_terms(&a.id, &wy.id, &reader).set(tk::PARTIES, arr(vec![party_signer(&a.id), party_signer(&bb.id)])));
    let m3 = statement_act("statement/B's assent to Y, previous his assent to the root", &bb, stmt(&y.id, kind::ASSENT, Some(&b_assent.id)));
    push(&mut inv, Case { name: "held: B's assent to Y whose `previous` names his assent within another agreement (its key 1 names the root): another agreement, by key 1", origin: "part 3, E23 by key 1", mark: "new", differs: None, acts: vec![&root, &b_assent, &y, &m3], want: invalid(&["5.7.1"]), decides: &[Q_E23_SAME, Q_E23_OTHER, Q_571], reading: &[R_TEXT] });

    // ---------------------------------------------------------------- E6: a keeper's identifier, the operator's identity hash
    let op = tid("operator 1 (a relay's operator, stand-in)");
    let op2 = tid("operator 2 (a relay's operator, stand-in)");
    let wk = w("keeper by its operator");
    let m = terms_act("terms/one keeper, its operator's identity hash", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPER, keeper(&[op.id])));
    push(&mut valid, Case { name: "terms: one keeper, named by its identifier, the identity hash of the relay's operator", origin: "part 3, E6, a keeper's identifier", mark: "new", differs: None, acts: vec![&m], want: PASS, decides: &[Q_E6_STANDIN, Q_E6], reading: &[R_STANDIN_OP, R_LEAD_1212_KEEPER] });
    let wk = w("two relays two operators");
    let m = terms_act("terms/two keepers, two operators", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPER, keeper(&[op.id, op2.id])));
    push(&mut valid, Case { name: "terms: two keepers, relays of two operators, each named by its identifier, its operator's identity hash", origin: "part 3, E6, a keeper's identifier", mark: "new", differs: None, acts: vec![&m], want: PASS, decides: &[Q_E6_STANDIN, Q_E18_SORTED], reading: &[R_STANDIN_OP, R_LEAD_1212_KEEPER] });
    let wk = w("two relays one operator");
    let m = terms_act("terms/two relays of one operator, the stand-in twice", &a, first_terms(&a.id, &wk.id, &reader).set(tk::KEEPER, arr(vec![b(&op.id), b(&op.id)])));
    push(&mut inv, Case { name: "terms: two keepers that are two relays of one operator, each written by its identifier, the operator's identity hash: the same 32 bytes twice", origin: "part 3, E6, two relays of one operator", mark: "new", differs: None, acts: vec![&m], want: rejected("E18"), decides: &[Q_E6_TWO, Q_E6_TWO_KEEPERS, Q_E18_SET], reading: &[R_STANDIN_OP, R_LEAD_1212_KEEPER, "what the identifier cannot say: two relays of one operator are two keepers, and these bytes cannot name both: a stated cost (the MOR lead's reading of 12 December, \"The keeper's identifier\", to check: \"That two relays of one operator cannot both be keepers (E18) stands as a stated cost, for the closing pass to see written.\")"] });


    // ================================================================ after P18 and P19: `under` gone, `for` an agreement's root, the pair
    // ---------------------------------------------------------------- Statement key 5 (`under`), retired
    let m = statement_act("statement/B's assent carrying key 5, under", &bb, stmt(&root.id, kind::ASSENT, None).set(sk::UNDER, b(&root.id)));
    push(&mut inv, Case { name: "statement: B's assent carrying a Statement's key 5, `under` (retired after P18), alone", origin: "P19, item 6 of P18 for the codemeister: key 5 on a Statement", mark: "new", differs: None, acts: vec![&m], want: rejected("E4"), decides: &[Q_S5_UNDER, Q_D26_NO_UNDER, Q_E4], reading: &[R_CM_P18] });
    let wx = w("an agreement X acted for");
    let xr = terms_act("terms/an agreement X, its root", &a, first_terms(&a.id, &wx.id, &reader));
    let m = statement_act("statement/B's assent for X, under X", &bb, stmt(&root.id, kind::ASSENT, None).for_(&xr.id).set(sk::UNDER, b(&xr.id)));
    push(&mut inv, Case { name: "statement: B's assent made for X, `for` at the inside's key 11, with key 5, `under`, naming X's Terms, as encoding 3 wrote it before P18", origin: "P19, item 6 of P18 for the codemeister: key 5 on a Statement; `for` moved to the inside's key 11 on the MIR's Agreements part (4b21bc72)", mark: "new", differs: None, acts: vec![&m], want: rejected("E4"), decides: &[Q_S5_UNDER, Q_D26_NO_UNDER, Q_E4], reading: &[R_CM_P18, R_FOR_INSIDE, "one fault only: `for` is at the inside's key 11, its one place, so key 5 alone is at fault"] });
    // ---------------------------------------------------------------- `for`: the inside's key 11 (the MIR at 4b21bc72; encoding 3's E11 before)
    let m = statement_act("statement/B's assent for X", &bb, stmt(&root.id, kind::ASSENT, None).for_(&xr.id));
    push(&mut valid, Case { name: "statement: B's assent made for the agreement X, `for` at the inside's key 11 (X's root), no key 5", origin: "P19: `for` in its one form; moved to the inside's key 11 on the MIR's Agreements part (4b21bc72)", mark: "new", differs: None, acts: vec![&m], want: PASS, decides: &[M_FOR_ONE, M_STMT_FOR_ROW, M_ENV_CDDL_FOR], reading: &[R_FOR_INSIDE, "whether it counts in X's name is the grammar's (5.1.2, 5.6.1(b)); the checker reads only the form"] });
    let m = statement_act("statement/B's assent for A, a signer", &bb, stmt(&root.id, kind::ASSENT, None).set(sk::FOR, arr(vec![u(0), b(&a.id)])));
    push(&mut inv, Case { name: "statement: B's assent carrying payload key 4, `for` written `[0, A]`, naming a signer (retired: `for` is the inside's key 11)", origin: "P19: `for` naming a signer; on the MIR's Agreements part (4b21bc72), payload key 4 retired: E11 before, E4 now", mark: "new", differs: None, acts: vec![&m], want: rejected("E4"), decides: &[M_STMT_RETIRED, M_PRESENCE_E4, M_FOR_RETIRED], reading: &["the rule before (encoding 3 at 6c4d9125): rejected, E11 (\"`[0, signer: hash]` among it\"); now payload key 4 is retired, whatever it holds, and its form is never read: rejected, E4", "its payload is unchanged, byte for byte; its bytes and id move only because B's act before it in his sequence moved (`prev`, running summary)"] });
    // ---------------------------------------------------------------- a power's sort as the pair (E14, E28)
    let spec_other = fixed("another layer's specification (stand-in)");
    let k3 = |l: &str| socket(&fixed(&format!("cMIP: power, {l} (stand-in)")), Value::Null);
    let pair_terms = |label: &str, sort: Value| {
        let wp = w(label);
        let m = terms_act(&format!("terms/{label}"), &a, first_terms(&a.id, &wp.id, &reader).set(tk::POWERS, arr(vec![arr(vec![sort, k3("an act of another layer")])])));
        (wp, m)
    };
    let (_, m) = pair_terms("a power, its sort the pair", arr(vec![b(&spec_other), u(7)]));
    push(&mut valid, Case { name: "terms: one power, its sort the pair `[spec, 7]` naming another layer's act type, handed alone", origin: "P19: the pair (E14)", mark: "new", differs: None, acts: vec![&m], want: PASS, decides: &[Q_E14_PAIR, Q_E14_MAJOR, Q_D26_POWERS_PAIR], reading: &[R_CM_P18, R_STANDIN_SPEC, "handed alone: the checker reads nothing among acts held and gives no note (encoding 3, section 7)"] });
    for (label, sort) in [
        ("a pair of three items", arr(vec![b(&spec_other), u(7), u(0)])),
        ("a pair whose first item is 31 bytes", arr(vec![Value::Bytes(spec_other[..31].to_vec()), u(7)])),
        ("a pair whose second item is text", arr(vec![b(&spec_other), txt("7")])),
    ] {
        let (_, m) = pair_terms(&format!("a power, its sort {label}"), sort);
        let name = format!("terms: one power, its sort {label}");
        push(&mut inv, Case { name: Box::leak(name.into_boxed_str()), origin: "P19: the pair at fault (E14)", mark: "new", differs: None, acts: vec![&m], want: rejected("E14"), decides: &[Q_E14_PAIR_FAULT, Q_E14_PAIR], reading: &[R_CM_P18] });
    }
    let (_, m) = pair_terms("a power, its pair naming this text", arr(vec![b(&SPEC_DRAFT_26), u(7)]));
    push(&mut inv, Case { name: "terms: one power, its sort a pair whose `spec` is `SPEC_DRAFT_26` itself", origin: "P19: the pair naming this text (E28)", mark: "new", differs: None, acts: vec![&m], want: rejected("E28"), decides: &[Q_E28_SELF], reading: &[R_CM_P18] });
    // among the acts held
    let (wp, m) = pair_terms("a power, its pair's spec not held", arr(vec![b(&spec_other), u(7)]));
    push(&mut valid, Case { name: "held: Terms whose power's pair names in `spec` an act not held, its words held beside them: a note naming 5.2.6, unchecked", origin: "P19: the pair's spec not held (E28)", mark: "new", differs: None, acts: vec![&wp, &m], want: noted(&["5.2.6"]), decides: &[Q_E28_NOTE], reading: &[R_CM_P18, R_STANDIN_SPEC, "the note names the 32 bytes of `spec` (another layer's specification, stand-in), not held"] });
    let spec_priv = text_act("spec/a private Text act", &a, t11, "Another layer's specification, private (test).", false);
    let (wp, m) = pair_terms("a power, its pair's spec held and not opened", arr(vec![b(&spec_priv.id), u(7)]));
    let held = spec_priv.without_key();
    push(&mut valid, Case { name: "held: Terms whose power's pair names in `spec` a private Text act held without its key: a note naming 5.2.6, unchecked", origin: "P19: the pair's spec held and not opened (E28)", mark: "new", differs: None, acts: vec![&wp, &held, &m], want: noted(&["5.2.6"]), decides: &[Q_E28_NOTE], reading: &[R_CM_P18, "the note names `spec/a private Text act`, held and not opened"] });
    let spec_text = text_act("spec/a Text act", &a, t11, "Another layer's specification (test).", true);
    let (wp, m) = pair_terms("a power, its pair's spec a Text act held", arr(vec![b(&spec_text.id), u(7)]));
    push(&mut valid, Case { name: "held: Terms whose power's pair names in `spec` a Text act held: nothing found", origin: "P19: the pair's spec a Text act (E28, 5.2.6)", mark: "new", differs: None, acts: vec![&wp, &spec_text, &m], want: PASS, decides: &[Q_E28_TEXT, Q_526], reading: &[R_CM_P18] });
    let (wp, m) = pair_terms("a power, its pair's spec a Statement held", arr(vec![b(&b_assent.id), u(7)]));
    push(&mut inv, Case { name: "held: Terms whose power's pair names in `spec` a Statement held (B's assent), opened, not a Text act: invalid, 5.2.6", origin: "P19: the pair's spec held, opened, not a Text act (5.2.6)", mark: "new", differs: None, acts: vec![&wp, &b_assent, &m], want: invalid(&["5.2.6"]), decides: &[Q_526, Q_CASE2], reading: &[R_526] });
    let m = terms_act("terms/body and a pair's spec both a Statement", &a, first_terms(&a.id, &b_assent.id, &reader).set(tk::POWERS, arr(vec![arr(vec![arr(vec![b(&b_assent.id), u(7)]), k3("an act of another layer")])])));
    push(&mut inv, Case { name: "held: Terms whose body and whose power's pair both name a Statement held (B's assent): two faults of case 2, 5.2.2 first, then 5.2.6", origin: "P19: two faults of case 2 in one act", mark: "new", differs: None, acts: vec![&b_assent, &m], want: invalid(&["5.2.2", "5.2.6"]), decides: &[Q_CASE2, Q_522, Q_526, Q_44_ORDER, Q_SEVERAL], reading: &[R_526, "case 2's order: \"then the act `body` names (5.2.2), and the act each power's pair names as a specification (5.2.6)\""] });

    // PR 518's 9: `amount` written `[]`, an empty list: E19 (the rule of
    // `amount`'s form), not E18. Made last, so that no other act's bytes move
    // (each signer's acts are one sequence).
    let m = am("amount, an empty list", arr(vec![]));
    push(&mut inv, Case { name: "terms: `amount` written as an empty list, `[]`", origin: "PR 518's answer 9 (on P20)", mark: "new", differs: None, acts: vec![&m], want: rejected("E19"), decides: &[Q_K22_FAULT], reading: &[R_LEAD_6, R_518_9] });

    // On the MIR's Agreements part (4b21bc72): `for` at the inside's key 11.
    // Made last, so that no other act's bytes move.
    let wt = w("Terms made for X");
    let m = terms_act("terms/Terms by A made for X, `for` at the inside's key 11", &a, first_terms(&a.id, &wt.id, &reader).for_(&xr.id));
    push(&mut valid, Case { name: "terms: Terms by A carrying `for` at the inside's key 11, the root of X (an agreement authoring them): passing in form", origin: "the MIR's Agreements part (4b21bc72): Terms may carry `for`", mark: "new", differs: None, acts: vec![&wt, &m], want: PASS, decides: &[M_TERMS_FOR_ROW, M_511, M_FOR_ONE], reading: &[R_LEAD_1212_4, R_FOR_INSIDE, "whether these Terms are X's is the cMIP's in their `completion` socket (task 19; 5.1.1): no grammar case is written, there being nothing of the core's to compute; the checker reads the form only, and these Terms carry no `completion`"] });
    let m = statement_act("statement/B's assent carrying payload key 4 [2, X]", &bb, stmt(&root.id, kind::ASSENT, None).set(sk::FOR, arr(vec![u(2), b(&xr.id)])));
    push(&mut inv, Case { name: "statement: B's assent carrying payload key 4 in its old form, `[2, X's root]`, and no `for` in the inside", origin: "the MIR's Agreements part (4b21bc72): payload key 4 retired", mark: "new", differs: None, acts: vec![&m], want: rejected("E4"), decides: &[M_FOR_RETIRED, M_STMT_RETIRED, M_PRESENCE_E4], reading: &["encoding 3 at 6c4d9125 passed these bytes (E11's one form, `[2, root]`); the part retires the key, whatever it holds: rejected, E4"] });
    let m = statement_act("statement/B's assent carrying payload key 4 [2, X] and for at key 11", &bb, stmt(&root.id, kind::ASSENT, None).set(sk::FOR, arr(vec![u(2), b(&xr.id)])).for_(&xr.id));
    push(&mut inv, Case { name: "statement: B's assent carrying both payload key 4, `[2, X's root]`, and `for` at the inside's key 11, X's root", origin: "the MIR's Agreements part (4b21bc72): payload key 4 retired", mark: "new", differs: None, acts: vec![&m], want: rejected("E4"), decides: &[M_FOR_ONE, M_FOR_RETIRED, M_STMT_RETIRED, M_PRESENCE_E4], reading: &[R_FOR_INSIDE, "one fault only: a retired key; the inside's key 11 is in its one form, and naming the same root twice does not make the retired key read"] });

    let _ = (Q_ONE_ACT, Q_E19_AT, Q_S6, Q_D26_REPORT);
    let _ = Q_E28_STANDIN;
    write_file(dir, "valid.json", &json!({
        "about": "Acts of Agreements draft 26, in the bytes of encoding 3 (both at commit 6c4d9125, draft 26 as the scribe's session P20 left it), that the checker must pass, some with notes. Each case lists the acts handed to the checker, in order (label, id, complete bytes in hex, content key where it is private and given, payload); the answer is about the last act. Every answer is the texts', quoted in `decides`, never code's: no checker of encoding 3 exists yet. `origin` and `mark` say where the case comes from and its mark on the impact sheet on the form pass (kept, rewritten, new). TEST DATA: every identity, key, cMIP, keeper, operator and root is a stand-in derived from a label.",
        "spec": spec_json(),
        "cases": valid,
    }));
    write_file(dir, "invalid.json", &json!({
        "about": "Acts the checker must not pass: rejected (not an Agreements act, encoding 3's rule named), invalid (draft 26's rule named; every case found listed in `invalid`, the first in `rule`), or not this encoding. The shape is valid.json's. TEST DATA, as there.",
        "spec": spec_json(),
        "cases": inv,
    }));
}

// ================================================================ the reference payloads

/// One reference payload, and the answer of a checker handed the act that
/// carries it alone, signed as `signer` says.
fn reference(name: &str, about: &str, type_: u64, p: &P, signer: &str, answer: J, notes: &[&str]) -> J {
    let bytes = p.bytes();
    json!({
        "name": name,
        "about": about,
        "type": type_,
        "payload": hx(&bytes),
        "payload_sha256": hx(&sha256(&bytes)),
        "signed_by": signer,
        "answer_alone": answer,
        "notes": notes,
    })
}

/// A reference payload made for an agreement, or written beside one (Z5 to
/// Z7): `for` is no longer in the payload but at the inside's key 11 (the
/// MIR at 4b21bc72, Agreements, §3), so the inside's bytes are given beside
/// the payload's, labelled, for a stranger to compare both. The inside is a
/// reference inside, not one taken from an act: `spec` `SPEC_DRAFT_26`, the
/// type, `prev` `[]`, the payload, position 1, the running summary of an
/// empty sequence (the core's `Sequence::summary`), the salt the first 16
/// bytes of the SHA-256 of `test:salt-1`, and `for` where the example
/// carries it; no `objects`, `acks`, `refs` or hint. Test data.
fn reference_inside(name: &str, about: &str, type_: u64, p: &P, signer: &str, answer: J, notes: &[&str]) -> J {
    let inside = Inside {
        spec: SPEC_DRAFT_26,
        type_,
        prev: Some(vec![]),
        objects: None,
        payload: p.entries(),
        position: Some(1),
        summary: Some(Sequence::new().summary()),
        acks: None,
        refs: None,
        hint: None,
        salt: test_fp("test:salt-1")[..16].try_into().unwrap(),
        for_: p.inside_for(),
    };
    let bytes = inside.encode();
    let mut r = reference(name, about, type_, p, signer, answer, notes);
    let m = r.as_object_mut().unwrap();
    m.insert("inside".into(), json!({
        "about": "a reference inside around this payload, labelled: 0 spec SPEC_DRAFT_26; 1 the type; 2 prev []; 4 this payload, byte for byte; 5 position 1; 6 the running summary of an empty sequence; 10 salt, the first 16 bytes of the SHA-256 of test:salt-1; 11 `for`, where present. Not an act's: the act around it (outside, lock, signature) is not given. TEST DATA",
        "for": p.inside_for().map(|h| hx(&h)),
        "bytes": hx(&bytes),
        "sha256": hx(&sha256(&bytes)),
        "commitment": hx(&inside.commitment()),
    }));
    r
}

fn ans(verdict: &str, rule: Option<&str>, says: &[&str]) -> J {
    json!({ "verdict": verdict, "rule": rule, "decides": says })
}

/// The reference payloads: X1, X2 (twice), X3, X6 and X8 kept; Y1 to Y9
/// new, as the codemeister's prompt of 30 November gives them. Payload
/// bytes only, before signing, without the act around them. Every
/// fingerprint is the SHA-256 of the ASCII label given. Test data.
pub fn write_reference(dir: &Path) {
    let t = test_fp;
    let ana = t("test:ana");
    let ben = t("test:ben");
    let words = t("test:words-1");
    let cmip = t("test:cmip-in-force");
    let k1 = t("test:keeper-1");
    let k2 = t("test:keeper-2");
    let v1 = t("test:terms-v1");
    let x1 = first_terms(&ana, &words, &cmip).set(tk::KEEPER, keeper(&[k1]));
    let socket_note = "the one socket is the body's (key 4: [words, [cmip, null]]), as stage one read X1; written again unchanged";
    let pass_x = ans("pass", None, &[]);
    let mut out = vec![
        reference("X1", "first Terms: one party, a signer, test:ana; its authors, that party; the words, act test:words-1; one socket naming cMIP test:cmip-in-force, no parameters (null); one keeper, test:keeper-1; previous []", TERMS, &x1, "test:ana", pass_x.clone(), &[socket_note, "kept (sheet 6.4)"]),
        reference("X2", "as X1, with two keepers, test:keeper-2 then test:keeper-1 as the writer gives them: written sorted", TERMS, &x1.clone().set(tk::KEEPER, keeper(&[k2, k1])), "test:ana", pass_x.clone(), &[socket_note, "kept (sheet 6.4)"]),
        reference("X2 (the writer's order unsorted)", "as X1, with two keepers given by the writer in the order test:keeper-1 then test:keeper-2: written sorted", TERMS, &x1.clone().set(tk::KEEPER, keeper(&[k1, k2])), "test:ana", pass_x.clone(), &[socket_note, "kept (sheet 6.4, with X2)"]),
        reference("X3", "as X1, with an anchoring, test:anchoring-1 (key 9, 32 bytes)", TERMS, &x1.clone().set(tk::ANCHORING, b(&t("test:anchoring-1"))), "test:ana", pass_x.clone(), &[socket_note, "kept (sheet 6.4)"]),
        reference("X6 (a party's first act)", "a Statement assenting to Terms test:terms-v1, by a party with no act in the agreement yet: previous []; key 0 (`agreement`) no longer written (retired)", STATEMENT, &stmt(&v1, kind::ASSENT, None), "a party of test:terms-v1 (not given)", pass_x.clone(), &["kept (sheet 6.4); its key 0 goes, as the sheet's row says (\"its key 0 goes when the codemeister retires it\")"]),
        reference("X8", "as X1, relying on act test:payment-1 (key 5)", TERMS, &x1.clone().set(tk::RELIES_ON, arr(vec![b(&t("test:payment-1"))])), "test:ana", pass_x.clone(), &[socket_note, "kept (sheet 6.4)"]),
    ];
    // Y1 to Y9.
    let k9 = t("test:cmip-k9");
    let y1 = P::new()
        .set(tk::PARTIES, arr(vec![party_signer(&ana), party_signer(&ben)]))
        .set(tk::AUTHORS, arr(vec![u(0)]))
        .set(tk::BODY, body(&words, socket(&t("test:cmip-k1"), Value::Null)))
        .set(tk::KEEPER, keeper(&[k2, k1]))
        .set(tk::KEEPERS_CMIP, socket(&k9, Value::Null))
        .set(tk::PREVIOUS, previous(None));
    let no20 = y1.clone().drop(tk::KEEPERS_CMIP);
    let (ra, rb) = (t("test:root-a"), t("test:root-b"));
    let y3 = no20.clone().set(tk::CLOSING_POINTER, sorted_set(vec![b(&rb), b(&ra)]));
    let y5 = stmt(&t("test:terms-1"), kind::ASSENT, None).set(sk::ROLE, u(1));
    let y6 = stmt(&t("test:terms-1"), kind::COUNTER_SIGNATURE, None).set(sk::ROLE, u(1));
    let op = t("test:operator-1");
    let y8 = y1.clone().set(tk::KEEPER, arr(vec![b(&op), b(&op)]));
    let y9 = y1.clone().set(tk::RECEIVER, arr(vec![u(0), u(1)]));
    out.extend([
        reference("Y1", "a first Terms act: parties ana and ben, each a signer by identity hash test:ana, test:ben; authors: ana (position 0); body: the words test:words-1, read by cMIP test:cmip-k1, no parameters (null); keepers test:keeper-2 then test:keeper-1 as the writer lists them (written sorted); the keepers' socket: cMIP test:cmip-k9, no parameters (null); previous []", TERMS, &y1, "test:ana", ans("pass", None, &[Q_KEEPER_CDDL, Q_K20]), &["key 8 written sorted, each keeper once (E18); key 20 beside it (section 4)"]),
        reference("Y2", "Y1 without the keepers (key 8 left out), the keepers' socket (key 20) still written", TERMS, &y1.clone().drop(tk::KEEPER), "test:ana", ans("rejected", Some("E19"), &[Q_K20_ONLY]), &["read as written: Y1 less key 8 only. Key 20 is written only beside key 8; without it, rejected under E19. A writer that drops both writes Y1 less keys 8 and 20, which passes (a question in the build log)"]),
        reference("Y3", "Y1 without the keepers' socket (key 20), with a closing pointer naming the roots test:root-b then test:root-a as the writer lists them (written sorted)", TERMS, &y3, "test:ana", ans("pass", None, &[Q_K21]), &["key 21 written sorted, each root once (E18)"]),
        reference("Y4", "Y1 without the keepers' socket (key 20), with a price: unit test:unit-1, value 1500", TERMS, &no20.clone().set(tk::AMOUNT, amount(&t("test:unit-1"), 1500)), "test:ana", ans("pass", None, &[Q_K22]), &["key 22: Money draft 15's form, `[unit, value]`"]),
        reference("Y5", "an assent by ben, within the Terms test:terms-1, filling the role at position 1; previous []", STATEMENT, &y5, "test:ben", ans("pass", None, &[Q_K12]), &["handed alone, test:terms-1 not held: the checker reads nothing among acts held and gives no note (encoding 3, section 7: \"A checker handed several acts reads them as the acts a verifier holds.\"). Handed among other acts that do not hold test:terms-1, it passes with a note naming 5.2.4 (E27)"]),
        reference("Y6", "Y5, a counter signature (kind 1) instead of an assent, `role` 1 still written", STATEMENT, &y6, "test:ben", ans("rejected", Some("E20"), &[Q_K12_KIND]), &[]),
        reference("Y7", "Y3, with relies_on naming test:root-a", TERMS, &y3.clone().set(tk::RELIES_ON, arr(vec![b(&ra)])), "test:ana", ans("rejected", Some("E18"), &[Q_K21_REL, Q_E18_CLOSED]), &["test:root-a both in closing_pointer and in relies_on"]),
        reference("Y8", "Y1 whose two keepers are two relays run by one operator, test:operator-1: each keeper written by its identifier, the operator's identity hash, so the same 32 bytes twice", TERMS, &y8, "test:ana", ans("rejected", Some("E18"), &[Q_E6_STANDIN, Q_E6_TWO]), &["the writer cannot name both relays with that identifier: written as the two keepers are, the list repeats an entry. Written as a set (each once), it names one keeper, which is not what the example says"]),
        reference("Y9", "Y1 with a receiver, ben, written as encoding 3 wrote it before pull request 516: key 10, `[0, position]`, ben at position 1", TERMS, &y9, "test:ana", ans("rejected", Some("E4"), &[Q_RETIRED, Q_E4]), &["E12's form before pull request 516 was `[0, position]` or `[2, root]`: a signer is named by position in `parties`, not by identity hash; key 10 is retired"]),
    ]);
    // Z1 to Z7: the codemeister's examples after P18 and P19 (2 December), Z5 to Z7 as corrected (on Y5).
    let k3 = socket(&t("test:cmip-k3"), Value::Null);
    let z1 = y1.clone().set(tk::POWERS, arr(vec![arr(vec![arr(vec![b(&t("test:spec-other")), u(7)]), k3.clone()])]));
    let z2 = y1.clone().set(tk::POWERS, arr(vec![arr(vec![arr(vec![b(&SPEC_DRAFT_26), u(7)]), k3.clone()])]));
    let z3 = y1.clone().set(tk::POWERS, arr(vec![arr(vec![arr(vec![b(&t("test:spec-other")), u(7), u(0)]), k3.clone()])]));
    let z4 = y1.clone().set(tk::POWERS, arr(vec![arr(vec![b(&t("test:cmip-k7")), k3.clone()])]));
    // Z5 to Z7 on the MIR's Agreements part (4b21bc72): `for` is the
    // inside's key 11, not in the payload; each gives the inside's bytes
    // beside the payload's ([`reference_inside`]).
    let z5 = y5.clone().for_(&ra);
    let z6 = y5.clone().set(sk::FOR, arr(vec![u(0), b(&ben)]));
    let z7 = z5.clone().set(sk::UNDER, b(&t("test:terms-1")));
    out.extend([
        reference("Z1", "Y1, with one power (key 7): its sort the pair naming the specification test:spec-other and the act type 7; its rule the cMIP test:cmip-k3, no parameters (null)", TERMS, &z1, "test:ana", ans("pass", None, &[Q_E14_PAIR, Q_E14_MAJOR, Q_D26_POWERS_PAIR]), &["the pair `[spec, type]`, an array of two items (E14); handed alone, the checker looks for no act its `spec` names (E28 reads acts held only when handed several)", "test:spec-other stands for another layer's spec hash, as E28's stand-in has a writer put it"]),
        reference("Z2", "Z1, the pair naming this text's own specification (SPEC_DRAFT_26, the 32 bytes encoding 3's E2 gives) in place of test:spec-other", TERMS, &z2, "test:ana", ans("rejected", Some("E28"), &[Q_E28_SELF]), &["SPEC_DRAFT_26 is not a test label: it is E2's value at d6bc1337, given in `spec` of valid.json"]),
        reference("Z3", "Z1, the pair written with a third item, 0: `[spec, 7, 0]`", TERMS, &z3, "test:ana", ans("rejected", Some("E14"), &[Q_E14_PAIR_FAULT]), &[]),
        reference("Z4", "Y1, with one power: its sort the K7 kind test:cmip-k7 (a bare 32-byte fingerprint); its rule the cMIP test:cmip-k3, no parameters (null)", TERMS, &z4, "test:ana", ans("pass", None, &[Q_E14_MAJOR]), &["a byte string is a K7 kind's cMIP, an array the pair (E14)"]),
        reference_inside("Z5", "Y5 (an assent by ben, within the Terms test:terms-1, filling the role at position 1; previous []), made for the agreement whose root is test:root-a: `for` at the inside's key 11, test:root-a; the payload is Y5's, byte for byte", STATEMENT, &z5, "test:ben", ans("pass", None, &[M_FOR_ONE, M_ASSENT_FOR, M_D41_KIND]), &["written again on the MIR's Agreements part (4b21bc72): before, `for` was payload key 4, `[2, test:root-a]` (encoding 3, E11); now it is the inside's key 11, so the payload is Y5's and the inside carries 11: test:root-a", "an assent may carry `for` (the part's \"Presence, in a Statement\"); §4.1's table names the fields a Statement of one kind does not carry (`resolves`, `continues`, `role`), not `for`", "handed alone, test:terms-1 not held: no note (as Y5)"]),
        reference_inside("Z6", "Y5, carrying payload key 4 as encoding 3 wrote `for` before P18, naming the signer test:ben: `[0, test:ben]`; the inside carries no `for`", STATEMENT, &z6, "test:ben", ans("rejected", Some("E4"), &[M_STMT_RETIRED, M_PRESENCE_E4, M_FOR_RETIRED]), &["written again on the MIR's Agreements part (4b21bc72): the payload is unchanged, byte for byte; the answer moves from rejected, E11 (encoding 3: `for` in another form than `[2, root]`) to rejected, E4 (payload key 4 retired, whatever it holds)", "one fault only: a retired key"]),
        reference_inside("Z7", "Z5, with key 5 (`under`) holding the bare hash test:terms-1, as encoding 3 wrote it before P18; `for` at the inside's key 11, test:root-a", STATEMENT, &z7, "test:ben", ans("rejected", Some("E4"), &[M_STMT_RETIRED, M_PRESENCE_E4]), &["written again on the MIR's Agreements part (4b21bc72): `for` leaves the payload for the inside's key 11, so the payload is Y5's with key 5; the answer holds", "one fault only: key 5, retired; `for` is at the inside's key 11, its one place"]),
    ]);
    let labels: Vec<J> = [
        "test:ana", "test:ben", "test:words-1", "test:cmip-in-force", "test:keeper-1", "test:keeper-2", "test:anchoring-1", "test:terms-v1", "test:payment-1", "test:cmip-k1", "test:cmip-k9", "test:root-a", "test:root-b", "test:unit-1", "test:terms-1", "test:operator-1", "test:spec-other", "test:cmip-k3", "test:cmip-k7", "test:salt-1",
    ]
    .iter()
    .map(|l| json!({ "label": l, "sha256": hx(&test_fp(l)) }))
    .collect();
    write_file(dir, "reference-payloads.json", &json!({
        "about": "Reference payloads, for comparing a stranger's encoder with this one: each payload's deterministic CBOR bytes, before signing, without the act around it, and their plain SHA-256; with the answer of a checker of encoding 3 (at 6c4d9125) handed the act that carries it alone, signed by `signed_by`, under draft 26's spec hash. X1, X2 (twice), X3, X6 and X8 are stage one's, kept; X4, X5, X6 (an author's assent) and X7 are retired (retired/reference-26-retired.json). Y1 to Y9: the codemeister's examples of 30 November. Z1 to Z7: the codemeister's examples after P18 and P19 (2 December), Z5 to Z7 written on Y5 as he corrected them, and written again on the MIR's Agreements part (4b21bc72): `for` is no longer in a payload but at the inside's key 11, so Z5 to Z7 give, beside the payload, `inside`: a reference inside around it (its fields listed there, labelled), its bytes, their plain SHA-256, and its commitment, `tagged_hash(\"MOR/inside\", inside)` (Envelopes, §3). Every fingerprint is the SHA-256 of the ASCII label given. TEST DATA.",
        "labels": labels,
        "payloads": out,
    }));
}

// ================================================================ verifier 2's records

/// The checker vectors of verifier 2 the earlier sheet retired, copied whole
/// from `core/vectors/agreements-new/`, with the rule that retires each,
/// quoted again from encoding 3 and draft 26 at df056f6d (the impact sheet
/// on the form pass, part B, 6.5: r 0 to r 11 rewritten, r 12 kept).
pub fn write_retired(dir: &Path) {
    let read = |f: &str| -> J {
        let p = repo_root().join("core/vectors/agreements-new").join(f);
        serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap()
    };
    let valid = read("valid.json");
    let inv = read("invalid.json");
    let report = json!({
        "rule": "E2",
        "says": [Q_E2_REPORT, Q_S6, Q_D26_REPORT],
        "sheet": "docs/code/impact-form-pass.md (branch claude/agreements-impact-sheet-4czo79), part B, 6.5: rewritten, \"the retirement stands; two of its three quotations of encoding 3 are no longer found in it\": quoted again from encoding 3 and draft 26 at df056f6d",
    });
    let mut cases = vec![];
    for (file, data, idx) in [("valid.json", &valid, vec![34usize, 35, 36]), ("invalid.json", &inv, (103usize..=111).collect())] {
        for i in idx {
            cases.push(json!({ "from": format!("core/vectors/agreements-new/{file}"), "index": i, "mark": "rewritten", "retired_by": report, "case": data["cases"][i] }));
        }
    }
    cases.push(json!({
        "from": "core/vectors/agreements-new/valid.json",
        "index": 7,
        "mark": "kept",
        "retired_by": {
            "rule": "5.3.1",
            "says": [Q_531_MUST, Q_531_INVALID],
            "sheet": "docs/code/impact-form-pass.md, part B, 6.5, r 12: kept, \"the retirement stands (its quotation of 5.3.1 is found as it is); the case is written again as invalid on the encoding-3 branch\"",
        },
        "case": valid["cases"][7],
    }));
    write_file(dir, "retired/retired.json", &json!({
        "about": "Verifier 2's checker vectors retired under draft 26 and encoding 3, each copied whole from core/vectors/agreements-new/ (which stays as it is), with the rule that retires it and the sentences of draft 26 and encoding 3 at df056f6d that say so. These answers are encoding 2's; they are kept as a record, and no checker of encoding 3 is tested against them.",
        "cases": cases,
    }));
}
