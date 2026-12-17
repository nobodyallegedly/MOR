//! The grammar vectors for what the MIR's Agreements part answers and no
//! vector covered (`docs/mir/MIR.md` at e330f50e, plain sha256
//! 657a5647…7bf9): each case built from complete acts signed by test
//! identities, its rule by number, and the sentences of the part that
//! decide it, quoted word for word from that commit.
//!
//! In plain words: the part answers some things draft 26 did not (an act
//! disowned and relied on is **disputed**, both sides named; a spot may be
//! filled by an agreement; an act at none of several keepers is an absence;
//! a payment's place in order; an obligation under Terms not yet anchored).
//! Each is written here as a case, from the part's own words; where the
//! part does not settle an answer, nothing is written, and the place is
//! listed in `docs/code/verifier-3-build.md`, "Vectors for what the part
//! answers".
//!
//! Stand-ins, each labelled so in its case (test data): a rotation and what
//! it leaves out or disowns (`layers.stand_ins`, `identity: rotation`); a
//! keeper's fetch answer (`layers.keepers`); an act's anchoring
//! (`layers.anchorings`); Money's payee pointer and receipt
//! (`layers.money`), never Money's bytes; and the stubs of tasks 18, 22 and
//! 23 below, beside the K-named stubs (`grammar.json`, `stubs`). **For tests
//! only**: no real Terms should name a stub.
//!
//! The acts name `SPEC_DRAFT_26`, a stand-in until `AGREEMENTS` has a value
//! (the MOR lead's answer 2 of 12 December, to check); each case is made
//! last, in sequences of its own, so no other act's bytes move.

use super::*;

/// The commit of the MIR every quotation here is taken from.
pub const AT: &str = "e330f50e";

// ---------------------------------------------------------------- the stubs of tasks 18, 22 and 23

pub mod stub_part {
    pub const T18_RECEIPT: &str = "task 18 body, by receipt: met where the receipt its parameters name is held, valid, and meets the amount its parameters give; it waits for no invoice end";
    pub const T22_AGREEMENT: &str = "task 22 spot, agreements: a filling for each agreement its parameters list that signs, as 5.1.2 has an agreement sign, an assent naming the role's position; it admits an agreement or not, by its parameters";
    pub const T23_CONTEST: &str = "task 23 kind, a contest: a Statement of this kind is a contest (5.14.1); its content is not read";
    pub const ALL: &[(&str, &str, &str)] = &[
        ("18", T18_RECEIPT, "params: `[receipt, value]`: the receipt's act id (a stand-in entry of `layers.money`) and the amount's value; met where that receipt is held, the rail Module's answer for it is valid, and its amount meets the value; it states the cost of not waiting for the invoice end (the MIR at e330f50e, Agreements, §5, task 18)"),
        ("22", T22_AGREEMENT, "params: `[admits, roots]`: true or false, and a list of roots. Where admits is true, each agreement listed whose every signer's assent to the Terms naming this role, made for it and naming the role's position in `role`, is held (one signing, 5.1.2) fills the spot: its proof is those assents. Where admits is false, the spot admits no agreement: any such filling is answered not valid. Takes new identities while the agreement is not dissolved"),
        ("23", T23_CONTEST, "params: null; it declares a Statement of this kind a contest (the MIR at e330f50e, Agreements, §5, task 23: \"or whether it is a contest (5.14.1)\")"),
    ];
}

// ---------------------------------------------------------------- the part's sentences, quoted at e330f50e

const F5_DISPUTED: &str = r#"the MIR at e330f50e, the frame, §5: "**Disputed**: of an act in an agreement that its maker disowned and another party relied on, and of what rests on it; and of whether an agreement is dissolved, where its ending condition is met and an open obligation under it is disputed. Every such answer names who disowned and who relied: Agreements, rules 5.12.10 and 5.5.3 (to check).""#;
const A512_10: &str = r#"the MIR at e330f50e, Agreements, 5.12.10: "An act made within an agreement, or a payee pointer a party's receipt paid for it (Money, rules 4 and 5), that Identity answers **not valid** because its signer's rotation left it out or disowned it (Identity, rule 34), and on which another party's act rests (as 5.12.6 reads "rests on": it names it, in `terms`, `for` or `relies_on`, or was made within or for an agreement of that act's branch), is **disputed**.""#;
const A512_10_BOTH: &str = r#"the MIR at e330f50e, Agreements, 5.12.10: "**Both names, always.** Every answer of disputed, of that act and of all that rests on it, names both sides: who disowned, the disowned act's signer, with the act and the rotation that left it out or disowned it; and who relied, the signer of the act that rests on it, with that act. It is never worded as one side's alone.""#;
const A512_10_BESIDE: &str = r#"the MIR at e330f50e, Agreements, 5.12.10: "Identity's answer, not valid, stands beside it, each answer marked as its layer's (the frame, §3).""#;
const A512_10_RESTS: &str = r#"the MIR at e330f50e, Agreements, 5.12.10: "What rests on a disputed act is disputed with it.""#;
const A512_10_POINTER: &str = r#"the MIR at e330f50e, Agreements, 5.12.10: "An obligation whose payment landed on a pointer its payee disowned is disputed: neither met nor not met.""#;
const A512_10_ALONE: &str = r#"the MIR at e330f50e, Agreements, 5.12.10: "Where no other party's act rests on it, it is Identity's answer alone: not valid.""#;
const I34: &str = r#"the MIR at e330f50e, Identity, rule 34: "**Rule 34. Acts left out or disowned are not valid.** If it lies outside the kept ancestry, or within it but disowned, it is **not valid**, every answer about it naming this rule and the rotation.""#;
const M5_OBL: &str = r#"the MIR at e330f50e, Money, rule 5: "Whether an obligation the payment was made for is met, not met or disputed is Agreements' answer (Agreements, rules 5.5.3 and 5.12.10), **shown**, naming the agreement (rule 4).""#;
const A2_QUAL: &str = r#"the MIR at e330f50e, Agreements, §2: "and the qualifiers as shown, as anchored and per anchoring, and relied on, set aside, where 5.5.3, 5.8.5 and 5.12.6 say.""#;
const A553_DISP: &str = r#"the MIR at e330f50e, Agreements, 5.5.3: "**Disputed.** An obligation that is disputed (5.12.10) is neither met nor not met. Where the ending condition answers valid and an open obligation under the agreement is disputed, a verifier states that the ending condition is met, and by which signatures (5.5.2(d)); states that the obligation is disputed, naming who disowned, with the rotation, and who relied, with the act (5.12.10); and answers **disputed** for whether the agreement is dissolved.""#;
const A553_STAYS: &str = r#"the MIR at e330f50e, Agreements, 5.5.3: "**Not dissolved** stays for an open obligation that is not met.""#;
const A553_NOTMET: &str = r#"the MIR at e330f50e, Agreements, 5.5.3: "where that cMIP answers not met, a verifier answers **not dissolved**, with the reason "an open obligation is not met".""#;
const A553_MET: &str = r#"the MIR at e330f50e, Agreements, 5.5.3: "**Met or not met.** Obligations under it are met or not met, as the body's cMIP answers (task 18).""#;
const A552E: &str = r#"the MIR at e330f50e, Agreements, 5.5.2(e): "**The default ending condition.** Where Terms name no ending condition, it is met where every known party has signed an act that would dissolve the agreement (5.5.4; (a)).""#;
const A552D: &str = r#"the MIR at e330f50e, Agreements, 5.5.2(d): "Where the cMIP answers valid, the verifier answers **valid**, named and qualified in the same way, and the ending condition is met; whether the agreement is dissolved is 5.5.3's.""#;
const A525: &str = r#"the MIR at e330f50e, Agreements, 5.2.5: "Where that act is one its signer's rotation left out or disowned (Identity, rule 34), the Terms stand, and whether they are invalid under 5.2.2 is **unchecked**, with that reason; whether they are disputed is 5.12.10's, an answer of **disputed** naming both sides as 5.12.10 says.""#;
const A5102: &str = r#"the MIR at e330f50e, Agreements, 5.10.2: "A spot is filled, by a signer or by an agreement, when its cMIP (task 22), applied to the acts held, names that signer, or that agreement by its root, on the strength of a proof; the check is answered **valid**, naming that cMIP. Whether a given spot admits an agreement is its cMIP's (task 22).""#;
const A5102_ACT: &str = r#"the MIR at e330f50e, Agreements, 5.10.2: "A filling rests on an act of its holder's own, the spot's cMIP naming which: an agreement's own act is one it signs as 5.1.2 has an agreement sign; an assent that fills a spot names the role's position in `role` (§3).""#;
const T22_ADMITS: &str = r#"the MIR at e330f50e, Agreements, §5, task 22, Produces: "whether the spot holds one filling or many; whether it admits an agreement; whether it still takes new identities, and why""#;
const A2_TASK: &str = r#"the MIR at e330f50e, Agreements, §2, *A task's output*: "It is answered met or not met where it asks whether an obligation is met, dissolved or not dissolved of the agreement, and valid or not valid otherwise, naming the cMIP, or the default this part gives the socket, with the words "by default", and the ground the check gives; where it rests on the acts held, as shown; where the verifier lacks the cMIP, unchecked.""#;
const A512_ONE: &str = r#"the MIR at e330f50e, Agreements, 5.1.2: "x has signed once an act so matched is held from every one of its signers; until then x is **not shown** as having signed, **as shown** (to check).""#;
const A512_FALLBACK: &str = r#"the MIR at e330f50e, Agreements, 5.1.2: "Where x's Terms give no such power, x signs by every one of its signers: one act by each of them, its `for` naming x, x's Terms complete and not dissolved.""#;
const A583_SOCKET: &str = r#"the MIR at e330f50e, Agreements, 5.8.3: "Where the Terms name several keepers, at how many of them an act must be is said by the cMIP the same Terms name beside them (task 24): a count or a set of the keepers named, never an order.""#;
const A583_VALID: &str = r#"the MIR at e330f50e, Agreements, 5.8.3: "Whether an act is at enough of them is answered **valid** or **not valid**, naming that cMIP or the default; where it is not valid, the act is no act of the agreement (5.8.2), and the verifier names the keepers that do not hold it.""#;
const A583_NONE: &str = r#"the MIR at e330f50e, Agreements, 5.8.3: "**One keeper or several.** An act that is at none of the keepers named, one or several, is an absence, never a no: it is **not shown** at the where, naming the keepers asked; **not valid** is for an act at some of several keepers and not at as many as the socket asks.""#;
const S_KIND: &str = r#"the MIR at e330f50e, Agreements, §3, the Statement's `kind`: "A Statement of such a kind whose cMIP declares it a contest is read by 5.14.1's standing""#;
const A512_10_CONTEST: &str = r#"the MIR at e330f50e, Agreements, 5.12.10: "a contest is a Statement of a kind whose cMIP declares it a contest (task 23).""#;
const T23_CONTEST: &str = r#"the MIR at e330f50e, Agreements, §5, task 23, Produces: "among them, whether a Statement of this kind would dissolve the agreement it is made within (5.5.2), or whether it is a contest (5.14.1)""#;
const A5141_COUNTS: &str = r#"the MIR at e330f50e, Agreements, 5.14.1: "A contest counts, as an act of the agreement that cMIPs read, only where the one in whose name it is made, its signer or the agreement its `for` names (5.1.2, 5.6.1(b)), is a known party of the agreement, or holds a filling of one of its spots that the spot's cMIP answers **valid** (task 22, its proof named); without that cMIP, whether it counts is **unchecked**.""#;
const A5141_ELSE: &str = r#"the MIR at e330f50e, Agreements, 5.14.1: "A contest by anyone else is shown as its signer's act, and a verifier answers **not shown** for it as an act of the agreement, naming 5.14.1.""#;
const A5_LACK: &str = r#"the MIR at e330f50e, Agreements, §5: "What an agreement does is always a cMIP's answer, given by the cMIP in its socket; where the verifier lacks that cMIP, the answer is **unchecked**.""#;
const A591: &str = r#"the MIR at e330f50e, Agreements, 5.9.1: "**A payment's place in order.** A payment takes its place in order through the anchored Statement that names its receipt in `settlement` (5.8.5), and through nothing the receipt itself carries.""#;
const A591_OUT: &str = r#"the MIR at e330f50e, Agreements, 5.9.1: "A payment out is placed as a payment in: by a Statement made for the agreement, naming the payout's receipt in `settlement`, anchored.""#;
const A585_PLACE: &str = r#"the MIR at e330f50e, Agreements, 5.8.5: "an act's place against the anchoring is shown only by its own anchoring to it, and an act not anchored to it is not shown as placed against it.""#;
const T18_RECEIPT: &str = r#"the MIR at e330f50e, Agreements, §5, task 18, Produces: "met may be answered from a valid receipt that meets the amount, with no invoice end, and a cMIP that waits for the invoice end states that cost""#;
const A564_ANCH: &str = r#"the MIR at e330f50e, Agreements, 5.6.4: "For an ending by the anchoring the Terms name, the act's place against it is shown only by its own anchoring to that anchoring (5.8.5), **as anchored**; an act not anchored to it is **not shown** as counting through those Terms, **as anchored**, with the reason that it is not anchored to the anchoring the Terms name (to check).""#;
const A585_OBL: &str = r#"the MIR at e330f50e, Agreements, 5.8.5: "**Provisional until anchored.** Terms that name an anchoring are provisional until their own anchoring to it is shown: until then, a verifier answers **not shown** for them as anchored, with the reason "not yet anchored", and nothing counts under them; an obligation under them is neither met nor not met but **not shown**, with that reason (task 18)""#;
const A2_REASONS: &str = r#"the MIR at e330f50e, Agreements, §2: "Not shown is always given with its reason: among them, that an act not held and named by none held might establish it; that there is nothing to resolve; that no order is shown; that the Terms are not yet anchored (5.8.5).""#;
const T18_PROV: &str = r#"the MIR at e330f50e, Agreements, §5, task 18, Produces: "among them, for each obligation, met or not met, with its ground, as anchored to the anchoring its Terms name (5.5.3, 5.10.6), or not shown where the Terms are not yet anchored (5.8.5)""#;

/// The part's §2 sentence on a task's output, for lines 66 and 67's move.
pub const LINES_66_67_DECIDES: &str = A2_TASK;

/// Every quotation this module writes, for the script that finds each in
/// the MIR at e330f50e.
pub const QUOTES: &[&str] = &[
    F5_DISPUTED, A512_10, A512_10_BOTH, A512_10_BESIDE, A512_10_RESTS, A512_10_POINTER, A512_10_ALONE, I34, M5_OBL, A2_QUAL,
    A553_DISP, A553_STAYS, A553_NOTMET, A553_MET, A552E, A552D, A525, A5102, A5102_ACT, T22_ADMITS, A2_TASK, A512_ONE,
    A512_FALLBACK, A583_SOCKET, A583_VALID, A583_NONE, S_KIND, A512_10_CONTEST, T23_CONTEST, A5141_COUNTS, A5141_ELSE,
    A5_LACK, A591, A591_OUT, A585_PLACE, T18_RECEIPT, A564_ANCH, A585_OBL, A2_REASONS, T18_PROV,
];

// ---------------------------------------------------------------- the readings (the lead's answers, to check)

const R_A1_1: &str = "the MOR lead's answer 1 of A1's ten, 12 December, to check (docs/lead/notes/2026-12-12-answers-agreements.md): \"**5.5.3 and a disputed open obligation:** his: not \"not dissolved\". Where the ending condition is met and an obligation is disputed, whether the agreement is dissolved is **disputed**.\"";
const R_A1_3: &str = "the MOR lead's answer 3 of A1's ten, 12 December, to check (docs/lead/notes/2026-12-12-answers-agreements.md): \"**Identity's not valid beside Agreements' disputed:** both, each marked as its layer's.\"";
const R_A2_2: &str = "the MOR lead's A2, item 2, 12 December, to check (docs/lead/notes/2026-12-12-answers-agreements.md): \"**Both names, always.** Every disputed answer names who disowned, with the rotation, and who relied, with the act; the text never says \"disputed by\".\"";
const R_A1_7: &str = "the MOR lead's answer 7 of A1's ten, 12 December, to check (docs/lead/notes/2026-12-12-answers-agreements.md): \"**Which cMIP settles:** task 23's: a contest is a Statement of a kind whose cMIP declares it a contest; the part says so in one clause.\"";
const R_A2_3: &str = "the MOR lead's A2, item 3, 12 December, to check (docs/lead/notes/2026-12-12-answers-agreements.md): \"**A spot may be filled by an agreement** (his): §3.2 and 5.10 say a spot is filled by a signer or by an agreement, which signs as 5.1.2 has an agreement sign; whether a given spot admits one is its cMIP's (task 22).\"";
const R_564_2: &str = "the MOR lead's answer 2 to the codemeister's six on PR 564, 9 December, to check (docs/lead/notes/2026-11-30-answers-impact-sheet.md): \"**5.6.4, an ending by an anchoring, the act not anchored:** as leaned: **not shown**, **as anchored**, the reason being that the act is not anchored to the anchoring the Terms name\"";
const R_564_3: &str = "the MOR lead's answer 3 to the codemeister's six on PR 564, 9 December, to check (docs/lead/notes/2026-11-30-answers-impact-sheet.md): \"**The fallback of 5.6.1(b) with only some signers' acts held:** as leaned: **not shown** as the agreement's signature until every signer's act is held, **as shown**, an absence.\"";
const R_564_4: &str = "the MOR lead's answer 4 to the codemeister's six on PR 564, 9 December, to check (docs/lead/notes/2026-11-30-answers-impact-sheet.md): \"So neither **met** nor **not met** is given: **not shown**, with that reason, as 5.8.5 answers for the Terms themselves\"";
const R_P20_2: &str = "the MOR lead's answer 2 to P20's eight, to check, as the build log's \"Vectors on P20\", \"Not written\" 1, gives it: an act at none of several keepers is **not shown**, naming the keepers asked";
const R_QUAL_NONE: &str = "the qualifier: the part gives the qualifiers only where 5.5.3, 5.8.5 and 5.12.6 say (§2), and 5.12.10 names none for **disputed**; written `none`, the codemeister's session's reading (a question in the build log)";
const R_ROT: &str = "the rotation is a stand-in table (layers.stand_ins, `identity: rotation`): only what it leaves out or disowns is given, labelled so; the identity chain is not held here, and Identity's answer is taken from that table (test data)";
const R_MONEY: &str = "Money's payee pointer and receipt are stand-in table entries (layers.money), never Money's bytes: their signer, their fields as Money's part names them, and Money's own answer, labelled so (test data)";
const R_ANCH: &str = "the anchoring T is a stand-in (layers.anchorings, its `anchorings`: the point each act is anchored at), labelled so, until the anchoring task gives its form (the MIR at e330f50e, Agreements, §6, \"How an act is anchored\"; Envelopes, task 11)";
const R_FETCH: &str = "each keeper's fetch answer is a stand-in (layers.keepers: holds, does not hold, cannot be reached), labelled so (the MIR at e330f50e, Agreements, 5.8.3: \"What a keeper holds, does not hold, or cannot be reached for, is the fetch's answer (the frame, §7).\")";
const R_K7D: &str = "a kind that would dissolve the agreement is the K7 stub's (`K7 dissolve`), test data: the part names no such kind (5.5.2(e); task 23)";
const R_STUBS: &str = "the stubs of tasks 18, 22 and 23 are stand-ins, for tests only (grammar.json, `stubs`)";

// ---------------------------------------------------------------- helpers

/// One case, before its JSON: the grammar case, and the fields its answers
/// carry beyond `Ans` (`sides`, `layer`, `named_cmip`, `signatures`).
pub struct PC {
    pub g: G,
    pub answer_extra: Vec<(&'static str, J)>,
    pub also_extra: Vec<Vec<(&'static str, J)>>,
}

fn pc(name: &str, tests: &'static str, decides: Vec<&'static str>, reading: &[&str], sc: &Sc, ask: &'static str, args: Vec<Hash>, stubs: Vec<Asked>, answer: Ans, also: Vec<Ans>) -> PC {
    let n = also.len();
    PC {
        g: G { name: name.into(), part: "the part", v2: None, sheet: None, status: "new", against_sheet: None, tests, decides, reading: reading.iter().map(|s| s.to_string()).collect(), choices: vec![], sc: sc.clone(), ask, args, stubs, answer, also },
        answer_extra: vec![],
        also_extra: vec![vec![]; n],
    }
}

impl PC {
    pub(super) fn extra(mut self, k: &'static str, v: J) -> PC {
        self.answer_extra.push((k, v));
        self
    }
    pub(super) fn also_extra(mut self, i: usize, k: &'static str, v: J) -> PC {
        self.also_extra[i].push((k, v));
        self
    }
}

pub(super) fn idl(sc: &Sc, h: &Hash) -> J {
    json!({ "id": v::hx(h), "label": sc.label(h) })
}

/// Both sides of a dispute (5.12.10): who disowned, with the act and the
/// rotation; who relied, with the act that rests on it.
pub(super) fn sides(sc: &Sc, disowner: &Tid, disowned: &Hash, rotation: &Hash, relied: &[(&Tid, Hash)]) -> J {
    json!({
        "disowned": { "who": idl(sc, &disowner.id), "act": idl(sc, disowned), "rotation": idl(sc, rotation) },
        "relied": relied.iter().map(|(t, a)| json!({ "who": idl(sc, &t.id), "act": idl(sc, a) })).collect::<Vec<_>>(),
    })
}

pub(super) fn cmip(name: &str) -> J {
    json!({ "cmip": v::hx(&stub(name)), "stub": name })
}

/// A rotation of `who`'s identity chain, a stand-in: what it leaves out and
/// what it disowns (Identity, rules 33 and 34).
pub(super) fn rotation(s: &mut Sc, label: &str, who: &Tid, leaves_out: &[Hash], disowns: &[Hash]) -> Hash {
    let id = g(&format!("{label} (stand-in)"));
    s.names.insert(id, format!("{label} (a rotation, stand-in)"));
    let row = json!({
        "rotation": v::hx(&id), "label": s.label(&id), "signer": v::hx(&who.id),
        "leaves_out": leaves_out.iter().map(|h| idl(s, h)).collect::<Vec<_>>(),
        "disowns": disowns.iter().map(|h| idl(s, h)).collect::<Vec<_>>(),
        "identity_answers": "not valid, naming Identity, rule 34, and this rotation, for each act it leaves out or disowns",
        "stand_in": "a rotation of the signer's identity chain, labelled a stand-in: only what it leaves out or disowns is given (Identity, rules 33 and 34); the chain is not held here",
    });
    s.stand_ins.push(("identity: rotation".into(), json!([row])));
    id
}

/// An act of Money, a stand-in entry (never Money's bytes).
pub(super) fn money(s: &mut Sc, label: &str, type_: &str, signer: &Tid, fields: J, money_answers: &str) -> Hash {
    let id = g(&format!("money/{label}"));
    s.names.insert(id, format!("{label} (an act of Money, stand-in)"));
    s.money.push(json!({
        "act": v::hx(&id), "label": s.label(&id), "type": type_, "signer": v::hx(&signer.id), "held": true,
        "fields": fields, "money_answers": money_answers,
        "stand_in": "an act of Money, labelled a stand-in: only its type, signer and the fields Money's part names (Money, §3) are given; its bytes are Money's, never written here",
    }));
    id
}

pub(super) fn anchorings(s: &mut Sc, anchoring: &Hash, rows: &[(Hash, u64)]) {
    let rows: Vec<J> = rows.iter().map(|(h, t)| json!({ "act": v::hx(h), "label": s.label(h), "point": t })).collect();
    s.anchorings.push(json!({ "anchoring": v::hx(anchoring), "label": "anchoring T (test)", "stand_in": "an act's anchoring, labelled a stand-in: the point by which the Module named under the anchoring task places each act", "anchorings": rows }));
}

pub(super) fn ab() -> (Tid, Tid) {
    (tid("A"), tid("B"))
}

/// A note: a Statement of the K7 stub's kind, made within `x`.
pub(super) fn note(x: &Hash, content: &str) -> P {
    P::new().set(sk::TERMS, b(x)).set(sk::KIND, stub_socket(stub::K7, Value::Null)).set(sk::CONTENT, txt(content))
}

pub(super) fn dissolve(s: &mut Sc, label: &str, who: &Tid, x: &Hash) -> Hash {
    s.st(label, who, P::new().set(sk::TERMS, b(x)).set(sk::KIND, stub_socket(stub::K7D, Value::Null)))
}

fn power(sort: Value, signers: &[&Hash]) -> Value {
    arr(vec![sort, stub_socket(stub::K3, arr(signers.iter().map(|h| b(h)).collect()))])
}

fn k1(met: bool) -> Value {
    Value::Map(vec![(u(1), Value::Bool(met))])
}

// ---------------------------------------------------------------- the cases

pub fn cases() -> Vec<PC> {
    let mut out = vec![];
    let (a, bb) = ab();
    let named = |s: &mut Sc| {
        s.who(&a, "A");
        s.who(&bb, "B");
    };

    // ============================================================ 1. 5.12.10: an act disowned, and relied on
    // X, by A (A and B); A's note within X; B's note names it in `relies_on`;
    // A's rotation disowns, or leaves out, A's note.
    for how in ["disowned", "left out"] {
        let mut s = Sc::new();
        named(&mut s);
        let l = format!("5.12.10/{how}");
        let x = s.root(&format!("{l}/X, by A (A and B)"), &a, terms(signers(&[&a, &bb])));
        s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
        let an = s.st(&format!("{l}/A's note within X"), &a, note(&x, "A's word (test)"));
        let bn = s.st(&format!("{l}/B's note, relying on A's note"), &bb, note(&x, "B's word (test)").set(sk::RELIES_ON, arr(vec![b(&an)])));
        let rot = if how == "disowned" {
            rotation(&mut s, &format!("{l}/A's rotation, disowning A's note"), &a, &[], &[an])
        } else {
            rotation(&mut s, &format!("{l}/A's rotation, leaving A's note out"), &a, &[an], &[])
        };
        let sd = sides(&s, &a, &an, &rot, &[(&bb, bn)]);
        let id_ans = ans("not valid", "Identity, rule 34", "none", &format!("Identity's answer: A's rotation {} A's note", if how == "disowned" { "disowns" } else { "leaves out" }));
        out.push(pc(&format!("5.12.10: A's note within X, which A's rotation {}, and on which B's note rests (it names it in `relies_on`): disputed, both sides named; Identity's not valid beside it", if how == "disowned" { "disowns" } else { "leaves out" }), "5.12.10",
            vec![A512_10, A512_10_BOTH, A512_10_BESIDE, I34, F5_DISPUTED, A2_QUAL], &[R_A2_2, R_A1_3, R_ROT, R_QUAL_NONE], &s, "disputed", vec![an], vec![],
            ans("disputed", "5.12.10", "none", &format!("A's note, made within X, is answered not valid by Identity because A's rotation {} it, and B's note rests on it (it names it in `relies_on`): disputed. Who disowned: A, with A's note and the rotation; who relied: B, with B's note", if how == "disowned" { "disowns" } else { "leaves out" })),
            vec![id_ans])
            .extra("sides", sd.clone()).extra("layer", json!("Agreements")).also_extra(0, "layer", json!("Identity")));
        if how == "disowned" {
            out.push(pc("5.12.10: B's note, which rests on A's note that A's rotation disowns: disputed with it, both sides named", "5.12.10",
                vec![A512_10_RESTS, A512_10_BOTH, A2_QUAL], &[R_A2_2, R_ROT, R_QUAL_NONE], &s, "disputed", vec![bn], vec![],
                ans("disputed", "5.12.10", "none", "B's note rests on A's note, which is disputed: what rests on a disputed act is disputed with it. Who disowned: A, with A's note and the rotation; who relied: B, with B's note"),
                vec![]).extra("sides", sd).extra("layer", json!("Agreements")));
        }
    }
    // Nothing of another party's rests on it: Identity's answer alone.
    for only_own in [false, true] {
        let mut s = Sc::new();
        named(&mut s);
        let l = if only_own { "5.12.10/only A relies" } else { "5.12.10/nothing rests" };
        let x = s.root(&format!("{l}/X, by A (A and B)"), &a, terms(signers(&[&a, &bb])));
        s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
        let an = s.st(&format!("{l}/A's note within X"), &a, note(&x, "A's word (test)"));
        if only_own {
            s.st(&format!("{l}/A's later note, relying on A's note"), &a, note(&x, "A's later word (test)").set(sk::RELIES_ON, arr(vec![b(&an)])));
        }
        rotation(&mut s, &format!("{l}/A's rotation, disowning A's note"), &a, &[], &[an]);
        let (name, why) = if only_own {
            ("5.12.10: A's note within X, which A's rotation disowns, relied on only by A's own later note: no other party's act rests on it: Identity's answer alone, not valid", "only A's own later note rests on it, and A is the one who disowned: no other party's act rests on it")
        } else {
            ("5.12.10: A's note within X, which A's rotation disowns, and on which no act rests: Identity's answer alone, not valid", "no act held rests on it")
        };
        out.push(pc(name, "5.12.10", vec![A512_10_ALONE, A512_10, I34], &[R_ROT], &s, "disputed", vec![an], vec![],
            ans("not valid", "Identity, rule 34", "none", &format!("{why}: it is Identity's answer alone, not valid, naming rule 34 and A's rotation; not disputed")), vec![])
            .extra("layer", json!("Identity")));
    }

    // ============================================================ 2 and 3. a payee pointer disowned; 5.5.3
    // X, by A (A and B): B owes A a payment of 100, its body's cMIP the task
    // 18 stub naming B's receipt R. R paid A's payee pointer P. A's rotation
    // disowns P. Where both A and B sign acts that would dissolve X, its
    // default ending condition is met.
    let unit = g("a unit (stand-in)");
    for dissolving in [false, true] {
        let mut s = Sc::new();
        named(&mut s);
        let l = if dissolving { "5.5.3/disputed" } else { "5.12.10/pointer" };
        let p = money(&mut s, &format!("{l}/A's payee pointer P"), "payee pointer", &a, json!({ "payee": v::hx(&a.id), "version": 1, "rails": ["a rail (stand-in)"] }), "Money shows P; A's rotation disowns it: Money states both and answers no more (Money, rule 5)");
        let r = money(&mut s, &format!("{l}/B's receipt R, paying P"), "receipt", &bb, json!({ "rail": "a rail (stand-in)", "amount": [v::hx(&unit), 100], "paid": v::hx(&p), "rail_module_answers": "valid" }), "the receipt states, by its rail Module, that the payment happened; the entry it paid, P, is one its owner's rotation disowned: Money states both and answers no more, and leaves whether the obligation is met, not met or disputed to Agreements (Money, rule 5)");
        let w = s.words(&a, &format!("{l}/X, by A (A and B), B owes A 100"));
        let t = terms(signers(&[&a, &bb])).set(tk::BODY, v::body(&w, stub_socket(stub_part::T18_RECEIPT, arr(vec![b(&r), u(100)])))).set(tk::PREVIOUS, previous(None));
        let x = s.root_raw(&format!("{l}/X, by A (A and B), B owes A 100"), &a, t);
        s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
        let rot = rotation(&mut s, &format!("{l}/A's rotation, disowning P"), &a, &[], &[p]);
        let k18 = asked("18", stub_part::T18_RECEIPT, "X's words: is B's obligation to pay A 100 met? (parameters [R, 100])", "met: R is held, its rail Module answers valid, and it meets 100, with no invoice end");
        let sd = sides(&s, &a, &p, &rot, &[(&bb, r)]);
        if !dissolving {
            out.push(pc("5.12.10: B's payment toward X's obligation landed on A's payee pointer P, which A's rotation disowns: the obligation is disputed, neither met nor not met, both sides named", "5.12.10",
                vec![A512_10_POINTER, A512_10, A512_10_BOTH, M5_OBL, A2_QUAL], &[R_A2_2, R_ROT, R_MONEY, R_STUBS, R_QUAL_NONE], &s, "obligation_met", vec![x, a.id], vec![k18],
                ans("disputed", "5.12.10", "none", "the payment for B's obligation, R, landed on P, a pointer its payee A disowned (A's rotation): the obligation is disputed, neither met nor not met, whatever the body's cMIP answers of R. Who disowned: A, with P and the rotation; who relied: B, with R"),
                vec![]).extra("sides", sd.clone()).extra("layer", json!("Agreements")));
            // B's Statement within X names R in `settlement` and P in `relies_on`.
            let bs = s.st(&format!("{l}/B's note naming R in settlement, relying on P"), &bb, note(&x, "paid (test)").set(sk::RELIES_ON, arr(vec![b(&p)])).set(sk::SETTLEMENT, b(&r)));
            let sd2 = sides(&s, &a, &p, &rot, &[(&bb, bs)]);
            out.push(pc("5.12.10: A's payee pointer P, which A's rotation disowns, on which B's note within X rests (it names P in `relies_on`, and R in `settlement`): disputed, both sides named; Identity's not valid beside it", "5.12.10",
                vec![A512_10, A512_10_BOTH, A512_10_BESIDE, I34, A2_QUAL], &[R_A2_2, R_A1_3, R_ROT, R_MONEY, R_QUAL_NONE], &s, "disputed", vec![p], vec![],
                ans("disputed", "5.12.10", "none", "P, a payee pointer B's receipt paid for X, is answered not valid by Identity because A's rotation disowns it, and B's note rests on it (it names it in `relies_on`): disputed. Who disowned: A, with P and the rotation; who relied: B, with B's note"),
                vec![ans("not valid", "Identity, rule 34", "none", "Identity's answer: A's rotation disowns P")])
                .extra("sides", sd2).extra("layer", json!("Agreements")).also_extra(0, "layer", json!("Identity")));
        } else {
            let da = dissolve(&mut s, &format!("{l}/A's act that would dissolve X"), &a, &x);
            let db = dissolve(&mut s, &format!("{l}/B's act that would dissolve X"), &bb, &x);
            let sigs = json!([idl(&s, &da), idl(&s, &db)]);
            out.push(pc("5.5.3: X's ending condition met by default (A's and B's acts that would dissolve it); B's obligation disputed (its payment, R, landed on A's pointer P, which A's rotation disowns): whether X is dissolved is disputed", "5.5.3",
                vec![A553_DISP, A552E, A552D, A512_10_POINTER, F5_DISPUTED, A2_QUAL], &[R_A1_1, R_A2_2, R_ROT, R_MONEY, R_K7D, R_STUBS, R_QUAL_NONE], &s, "dissolved", vec![x],
                vec![k18],
                ans("disputed", "5.5.3", "none", "the ending condition answers valid, by default, and an open obligation under X is disputed: whether X is dissolved is disputed. Who disowned: A, with P and the rotation; who relied: B, with R"),
                vec![
                    ans("valid", "5.5.2(d)", "as shown", "the ending condition is met, by default: every known party, A and B, has signed an act that would dissolve X; by the signatures of A's and B's acts that would dissolve X"),
                    ans("disputed", "5.12.10", "none", "B's obligation to pay A is disputed: its payment, R, landed on P, which A's rotation disowns; neither met nor not met. Who disowned: A, with P and the rotation; who relied: B, with R"),
                ])
                .extra("sides", sd.clone()).extra("layer", json!("Agreements"))
                .also_extra(0, "named_cmip", json!({ "default": "5.5.2(e)", "words": "by default" })).also_extra(0, "signatures", sigs)
                .also_extra(1, "sides", sd).also_extra(1, "layer", json!("Agreements")));
        }
    }
    // Beside it: an open obligation not met: not dissolved.
    {
        let mut s = Sc::new();
        named(&mut s);
        let l = "5.5.3/not met";
        let x = s.root_body(&format!("{l}/X, by A (A and B)"), &a, terms(signers(&[&a, &bb])), k1(false));
        s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
        dissolve(&mut s, &format!("{l}/A's act that would dissolve X"), &a, &x);
        dissolve(&mut s, &format!("{l}/B's act that would dissolve X"), &bb, &x);
        out.push(pc("5.5.3: beside the disputed case: X's ending condition met by default, and the K1 stub answers an open obligation not met, none disputed: not dissolved", "5.5.3",
            vec![A553_STAYS, A553_NOTMET], &[R_A1_1, R_K7D], &s, "dissolved", vec![x],
            vec![asked("K1", stub::K1, "X's words: is every open obligation met? (parameters {1: false})", "not met")],
            ans("not dissolved", "5.5.3", "as shown", "an open obligation is not met"), vec![]));
    }

    // ============================================================ 4. 5.2.5: the words disowned, or left out
    for how in ["disowned", "left out"] {
        let mut s = Sc::new();
        named(&mut s);
        let l = format!("5.2.5/{how}");
        let x = s.root(&format!("{l}/X, by A (A and B)"), &a, terms(signers(&[&a, &bb])));
        let w = s.acts.iter().find(|m| m.label.ends_with("/its words")).unwrap().id;
        if how == "disowned" {
            rotation(&mut s, &format!("{l}/A's rotation, disowning X's words"), &a, &[], &[w]);
        } else {
            rotation(&mut s, &format!("{l}/A's rotation, leaving X's words out"), &a, &[w], &[]);
        }
        out.push(pc(&format!("5.2.5: X's words, a Text act, which A's rotation {}: the Terms stand; whether they are invalid under 5.2.2 is unchecked, with that reason", if how == "disowned" { "disowns" } else { "leaves out" }), "5.2.5",
            vec![A525], &[R_ROT], &s, "words", vec![x], vec![],
            ans("unchecked", "5.2.5", "none", &format!("the Terms stand; the act `body` names is one A's rotation {}: whether they are invalid under 5.2.2 is unchecked, for that reason", if how == "disowned" { "disowned" } else { "left out" })), vec![]));
    }

    // ============================================================ 5. 5.10.2: a spot filled by an agreement
    {
        let j = tid("J");
        let k = tid("K");
        for admits in [true, false] {
            let mut s = Sc::new();
            s.who(&a, "A");
            s.who(&j, "J");
            s.who(&k, "K");
            let l = if admits { "5.10.2/admits" } else { "5.10.2/admits none" };
            let z = s.root(&format!("{l}/Z, by J (J and K), no power"), &j, terms(signers(&[&j, &k])));
            s.assent(&format!("{l}/K's assent to Z"), &k, &z, &z);
            let role = v::role(stub_socket(stub_part::T22_AGREEMENT, arr(vec![Value::Bool(admits), arr(vec![b(&z)])])));
            let x = s.root(&format!("{l}/X, by A (A, and a role whose spot is the task 22 stub)"), &a, terms(vec![v::party_signer(&a.id), role]));
            let ja = s.st(&format!("{l}/J's assent to X for Z, role 1"), &j, v::stmt(&x, v::kind::ASSENT, None).for_(&z).set(sk::ROLE, u(1)));
            let ka = s.st(&format!("{l}/K's assent to X for Z, role 1"), &k, v::stmt(&x, v::kind::ASSENT, None).for_(&z).set(sk::ROLE, u(1)));
            let st = vec![asked("22", stub_part::T22_AGREEMENT, &format!("who fills the spot at position 1 of X? (parameters [{admits}, [Z]])"), if admits { "valid: Z, by its one signing, J's and K's assents to X for Z naming position 1" } else { "not valid: this spot admits no agreement; Z's signing is held" })];
            let (word, reason) = if admits {
                ("valid", "the task 22 stub names Z, by its root, on the strength of a proof: J's and K's assents to X, each made for Z and naming position 1 in `role`, one signing by every one of Z's signers (Z's Terms give no power), Z complete by default and not dissolved")
            } else {
                ("not valid", "the task 22 stub answers that this spot admits no agreement: Z's signing (J's and K's assents to X for Z, naming position 1) fills nothing")
            };
            let _ = ka;
            out.push(pc(&format!("5.10.2: X's spot, its cMIP the task 22 stub, {}; Z signs an assent naming its position, by every one of its signers: {}", if admits { "admitting an agreement" } else { "admitting none" }, if admits { "a filling by Z, valid, naming the cMIP" } else { "not valid, naming the cMIP" }), "5.10.2",
                vec![A5102, A5102_ACT, T22_ADMITS, A2_TASK, A512_FALLBACK], &[R_A2_3, R_STUBS], &s, "fillings", vec![x], st,
                ans(word, "5.10.2", "as shown", reason).who(&z), vec![])
                .extra("named_cmip", cmip(stub_part::T22_AGREEMENT)));
            let _ = ja;
        }
    }

    // ============================================================ 6. 5.8.3: at none of several keepers, at some, at as many
    for (at, label) in [(0usize, "none"), (1, "some"), (2, "as many")] {
        let mut s = Sc::new();
        named(&mut s);
        let l = format!("5.8.3/at {label}");
        let ks: Vec<Hash> = ["K1", "K2", "K3"].iter().map(|n| keeper_id(&format!("{l}/{n}"))).collect();
        let x = s.root(&format!("{l}/X, by A (A and B), keepers K1, K2, K3, at 2 of them"), &a, terms(signers(&[&a, &bb])).set(tk::KEEPER, keepers(&ks)).set(tk::KEEPERS_CMIP, stub_socket(stub::K9, arr(vec![u(2)]))));
        let ba = s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
        let mut holding = vec![];
        let mut not_holding = vec![];
        for (i, n) in ["K1", "K2", "K3"].iter().enumerate() {
            let holds = i < at;
            let recs = if holds { vec![vec![x, ba]] } else { vec![vec![x]] };
            let id = s.keeper(&format!("{l}/{n}"), "live", recs);
            if holds { holding.push(id) } else { not_holding.push(id) }
        }
        let k9 = asked("K9", stub::K9, "is B's assent at enough of the keepers named? (parameters [2])", match at { 0 => "no: none of the three holds it", 1 => "no: K1 alone holds it", _ => "yes: K1 and K2 hold it" });
        let (name, decides, stubs, answer, extra) = match at {
            0 => ("5.8.3: B's assent at none of X's three keepers (each answers, none holds it): not shown at the where, naming the keepers asked", vec![A583_NONE], vec![],
                ans("not shown", "5.8.3", "as shown", "B's assent is at none of the keepers named: an absence, never a no: not shown at the where, naming the keepers asked, K1, K2 and K3").not_showing(&not_holding), false),
            1 => ("5.8.3: B's assent at K1 alone of X's three keepers, its keepers' cMIP asking 2: not valid, naming the cMIP and the keepers that do not hold it", vec![A583_NONE, A583_VALID, A583_SOCKET], vec![k9],
                ans("not valid", "5.8.3", "as shown", "B's assent is at some of the keepers named (K1) and not at as many as the socket asks (2): not valid, naming the K9 stub; K2 and K3 do not hold it; it is no act of the agreement").counted(&holding).not_showing(&not_holding), true),
            _ => ("5.8.3: B's assent at K1 and K2 of X's three keepers, its keepers' cMIP asking 2: valid, naming the cMIP", vec![A583_VALID, A583_SOCKET], vec![k9],
                ans("valid", "5.8.3", "as shown", "B's assent is at as many of the keepers named as the socket asks (2: K1 and K2), naming the K9 stub").counted(&holding).not_showing(&not_holding), true),
        };
        let mut c = pc(name, "5.8.3", decides, &[R_FETCH, R_P20_2], &s, "at_the_where", vec![ba, x], stubs, answer, vec![]);
        if extra {
            c = c.extra("named_cmip", cmip(stub::K9));
        }
        out.push(c);
    }

    // ============================================================ 7. 5.14.1 with task 23: a kind whose cMIP declares it a contest
    {
        let e = tid("E (no party)");
        for (who, label) in [("B", "by B"), ("E", "by E"), ("B, no cMIP", "its kind's cMIP not held")] {
            let mut s = Sc::new();
            named(&mut s);
            s.who(&e, "E");
            let l = format!("5.14.1/task 23/{label}");
            let x = s.root(&format!("{l}/X, by A (A and B)"), &a, terms(signers(&[&a, &bb])));
            s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
            let kind = if who == "B, no cMIP" { socket(&g("a kind cMIP not held"), Value::Null) } else { stub_socket(stub_part::T23_CONTEST, Value::Null) };
            let signer = if who == "E" { &e } else { &bb };
            let st = s.st(&format!("{l}/the Statement of that kind"), signer, P::new().set(sk::TERMS, b(&x)).set(sk::KIND, kind).set(sk::CONTENT, txt("a contest (test)")));
            let t23 = asked("23", stub_part::T23_CONTEST, "what does a Statement of this kind state?", "a contest (5.14.1)");
            out.push(match who {
                "B" => pc("5.14.1, task 23: B's Statement of a kind whose cMIP (the task 23 stub) declares it a contest: read by 5.14.1's standing: B is a known party: it counts", "5.14.1",
                    vec![S_KIND, A512_10_CONTEST, T23_CONTEST, A5141_COUNTS], &[R_A1_7, R_STUBS], &s, "contest", vec![st], vec![t23],
                    ans("shown", "5.14.1", "as shown", "its kind's cMIP declares it a contest, so it is read by 5.14.1's standing: B, in whose name it is made, is a known party of X").who(&bb.id), vec![]),
                "E" => pc("5.14.1, task 23: E's Statement of a kind whose cMIP declares it a contest, E no party and no filling: not shown as an act of the agreement, naming 5.14.1", "5.14.1",
                    vec![S_KIND, T23_CONTEST, A5141_ELSE], &[R_A1_7, R_STUBS], &s, "contest", vec![st], vec![t23],
                    ans("not shown", "5.14.1", "as shown", "its kind's cMIP declares it a contest; E is no known party of X and holds no filling of its spots: shown as E's act, not shown as an act of the agreement").who(&e.id), vec![]),
                _ => pc("5.14.1, task 23: B's Statement of a kind whose cMIP is not held: whether it is a contest, and so whether 5.14.1's standing reads it, is unchecked", "5.14.1",
                    vec![S_KIND, T23_CONTEST, A5_LACK], &[R_A1_7], &s, "contest", vec![st], vec![],
                    ans("unchecked", "5.14.1", "none", "the cMIP its kind names (task 23) is not held: whether a Statement of this kind is a contest is that cMIP's answer, unchecked").who(&bb.id), vec![]),
            });
        }
    }

    // ============================================================ 8. 5.9.1: a payment's place in order; task 18, met from a receipt alone
    {
        let anchoring = g("anchoring T");
        for anchored in [true, false] {
            let mut s = Sc::new();
            named(&mut s);
            let l = if anchored { "5.9.1/anchored" } else { "5.9.1/not anchored" };
            let p = money(&mut s, &format!("{l}/A's payee pointer P"), "payee pointer", &a, json!({ "payee": v::hx(&a.id), "version": 1, "rails": ["a rail (stand-in)"] }), "Money shows P");
            let r = money(&mut s, &format!("{l}/B's receipt R, paying P"), "receipt", &bb, json!({ "rail": "a rail (stand-in)", "amount": [v::hx(&unit), 100], "paid": v::hx(&p), "rail_module_answers": "valid", "rail_proof_states": "a point of its own on the rail (stand-in): what the receipt itself carries" }), "the receipt states, by its rail Module, that the payment happened (Money, rule 5)");
            let x = s.root(&format!("{l}/X, by A (A and B), anchoring T"), &a, terms(signers(&[&a, &bb])).set(tk::ANCHORING, b(&anchoring)));
            let ba = s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
            let bs = s.st(&format!("{l}/B's note naming R in settlement"), &bb, note(&x, "paid (test)").set(sk::SETTLEMENT, b(&r)));
            if anchored {
                anchorings(&mut s, &anchoring, &[(x, 10), (ba, 20), (bs, 40)]);
                out.push(pc("5.9.1: B's payment R takes its place in order through B's note naming it in `settlement`, anchored to T at 40: shown, as anchored, at 40; nothing R carries places it", "5.9.1",
                    vec![A591, A585_PLACE], &[R_ANCH, R_MONEY], &s, "payment_place", vec![r], vec![],
                    ans("shown", "5.9.1", "as anchored", "R takes its place in order at point 40 of anchoring T, through B's note, the anchored Statement that names R in `settlement`; the point R's own rail proof carries places nothing"), vec![]));
            } else {
                anchorings(&mut s, &anchoring, &[(x, 10), (ba, 20)]);
                out.push(pc("5.9.1: B's payment R, named in `settlement` by B's note, which is not anchored to T: not shown as placed against it; nothing R carries places it", "5.9.1",
                    vec![A591, A585_PLACE], &[R_ANCH, R_MONEY], &s, "payment_place", vec![r], vec![],
                    ans("not shown", "5.9.1", "as anchored", "the Statement that names R in `settlement`, B's note, is not anchored to anchoring T, the anchoring X names: R is not shown as placed against it; the point R's own rail proof carries places nothing"), vec![]));
            }
        }
        // A payment out: A's note for X, under X's power of the note's kind,
        // names the payout's receipt in `settlement`, anchored.
        {
            let c = tid("C");
            let mut s = Sc::new();
            named(&mut s);
            s.who(&c, "C");
            let l = "5.9.1/payout";
            let pc_ = money(&mut s, &format!("{l}/C's payee pointer"), "payee pointer", &c, json!({ "payee": v::hx(&c.id), "version": 1, "rails": ["a rail (stand-in)"] }), "Money shows it");
            let ro = money(&mut s, &format!("{l}/the payout's receipt RO, paying C's pointer"), "receipt", &c, json!({ "rail": "a rail (stand-in)", "amount": [v::hx(&unit), 30], "paid": v::hx(&pc_), "rail_module_answers": "valid", "rail_proof_states": "a point of its own on the rail (stand-in): what the receipt itself carries" }), "the receipt states, by its rail Module, that the payment happened (Money, rule 5)");
            let x = s.root(&format!("{l}/X, by A (A and B), anchoring T, a power of the note's kind for A"), &a, terms(signers(&[&a, &bb])).set(tk::ANCHORING, b(&anchoring)).set(tk::POWERS, arr(vec![power(b(&stub(stub::K7)), &[&a.id])])));
            let ba = s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
            let an = s.st(&format!("{l}/A's note for X, naming RO in settlement"), &a, note(&x, "paid out (test)").set(sk::SETTLEMENT, b(&ro)).for_(&x));
            anchorings(&mut s, &anchoring, &[(x, 10), (ba, 20), (an, 50)]);
            out.push(pc("5.9.1: a payment out, RO, placed as a payment in: A's note made for X (under X's power of the note's kind, the K3 stub listing A) names RO in `settlement`, anchored to T at 50: shown, as anchored, at 50", "5.9.1",
                vec![A591_OUT, A591, A585_PLACE], &[R_ANCH, R_MONEY], &s, "payment_place", vec![ro],
                vec![asked("K3", stub::K3, "X's power of the note's kind: A's note, for X", "yes: A is listed")],
                ans("shown", "5.9.1", "as anchored", "RO, the payout's receipt, takes its place in order at point 50 of anchoring T, through A's note, made for X and anchored, which names RO in `settlement`; the point RO's own rail proof carries places nothing"), vec![]));
        }
        // Task 18: met from a valid receipt that meets the amount, no invoice end.
        {
            let mut s = Sc::new();
            named(&mut s);
            let l = "task 18/met by receipt";
            let p = money(&mut s, &format!("{l}/A's payee pointer P"), "payee pointer", &a, json!({ "payee": v::hx(&a.id), "version": 1, "rails": ["a rail (stand-in)"] }), "Money shows P");
            let r = money(&mut s, &format!("{l}/B's receipt R, paying P"), "receipt", &bb, json!({ "rail": "a rail (stand-in)", "amount": [v::hx(&unit), 100], "paid": v::hx(&p), "rail_module_answers": "valid" }), "the receipt states, by its rail Module, that the payment happened; no invoice end is held (Money, rules 5 and 15)");
            let w = s.words(&a, &format!("{l}/X, by A (A and B), B owes A 100"));
            let t = terms(signers(&[&a, &bb])).set(tk::BODY, v::body(&w, stub_socket(stub_part::T18_RECEIPT, arr(vec![b(&r), u(100)])))).set(tk::PREVIOUS, previous(None));
            let x = s.root_raw(&format!("{l}/X, by A (A and B), B owes A 100"), &a, t);
            s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
            out.push(pc("task 18, 5.5.3: B's obligation to pay A 100 under X: the body's cMIP (the task 18 stub) answers met from R, a valid receipt meeting the amount, with no invoice end: met", "5.5.3",
                vec![T18_RECEIPT, A553_MET, A2_TASK], &[R_MONEY, R_STUBS], &s, "obligation_met", vec![x, a.id],
                vec![asked("18", stub_part::T18_RECEIPT, "X's words: is B's obligation to pay A 100 met? (parameters [R, 100])", "met: R is held, its rail Module answers valid, and it meets 100; no invoice end is waited for, a cost this cMIP states")],
                ans("met", "5.5.3", "as shown", "met, as the body's cMIP, the task 18 stub, answers: from R, a valid receipt that meets the amount, with no invoice end; X names no anchoring"), vec![])
                .extra("named_cmip", cmip(stub_part::T18_RECEIPT)));
        }
    }

    // ============================================================ 10. the lead's six on PR 564
    // 5.6.4, an ending by an anchoring, the act not anchored (his 2).
    {
        let c = tid("C");
        let gg = tid("G (no party)");
        let mut s = Sc::new();
        named(&mut s);
        s.who(&c, "C");
        s.who(&gg, "G");
        let anchoring = g("anchoring T");
        let l = "5.6.4/not anchored";
        let d = s.root_body(&format!("{l}/D, by A (A and B), anchoring T, K4: from point 100, a power of sort assent for G"), &a, terms(signers(&[&a, &bb])).set(tk::ANCHORING, b(&anchoring)).set(tk::CONDITION, stub_socket(stub::K4, arr(vec![u(3), u(100)]))).set(tk::POWERS, arr(vec![power(u(0), &[&gg.id])])), k1(true));
        let bd = s.assent(&format!("{l}/B's assent to D"), &bb, &d, &d);
        let y = s.root(&format!("{l}/Y, by C (C, and D as a party), anchoring T"), &c, terms(vec![v::party_signer(&c.id), arr(vec![u(2), b(&d)])]).set(tk::ANCHORING, b(&anchoring)));
        let ga = s.st(&format!("{l}/G's assent to Y, for D"), &gg, v::stmt(&y, v::kind::ASSENT, None).for_(&d));
        anchorings(&mut s, &anchoring, &[(d, 10), (bd, 20), (y, 30)]);
        s.stand_ins.push(("declared needs".into(), json!([{ "cmip": v::hx(&stub(stub::K4)), "stub": stub::K4, "needs": ["an anchoring"], "with_parameters": "[3, t]", "stand_in": "what a cMIP declares it needs in its own published text, labelled a stand-in: the form is Development's (the MIR at e330f50e, Agreements, 5.8.4; Development, §3, field 14)" }])));
        out.push(pc("5.6.4: D ended by an anchoring (its K4 stub valid from point 100 of anchoring T); G's assent to Y, for D, not anchored to T: not shown as counting through D's Terms, as anchored", "5.6.4",
            vec![A564_ANCH], &[R_564_2, R_ANCH], &s, "counts_in_name", vec![a.id, ga],
            vec![
                asked("K3", stub::K3, "D's power of sort assent: G's assent to Y, for D", "yes: G is listed"),
                asked("K4", stub::K4, "does D's ending condition answer valid? (parameters [3, 100])", "valid from point 100, as anchored to anchoring T"),
                asked("K1", stub::K1, "D's words: is every open obligation met? (parameters {1: true})", "met"),
            ],
            ans("not shown", "5.6.4", "as anchored", "it is not anchored to the anchoring the Terms name: G's assent has no anchoring to T, the anchoring D's Terms name, so its place against D's dissolution (point 100) is not shown").who(&a.id), vec![]));
    }
    // The fallback of 5.6.1(b), only some signers' acts held (his 3).
    {
        let j = tid("J");
        let k = tid("K");
        let mut s = Sc::new();
        s.who(&a, "A");
        s.who(&j, "J");
        s.who(&k, "K");
        let l = "5.1.2/one signer of two";
        let x2 = s.root(&format!("{l}/X2, by J (J and K), no power"), &j, terms(signers(&[&j, &k])));
        s.assent(&format!("{l}/K's assent to X2"), &k, &x2, &x2);
        let y = s.root(&format!("{l}/Y, by A (A, and X2 as a party)"), &a, terms(vec![v::party_signer(&a.id), arr(vec![u(2), b(&x2)])]));
        let ja = s.st(&format!("{l}/J's assent to Y for X2"), &j, v::stmt(&y, v::kind::ASSENT, None).for_(&x2));
        out.push(pc("5.1.2, 5.6.1(b): the fallback: X2 gives no power, and only J's assent to Y for X2 is held, none of K's: X2 not shown as having signed, as shown", "5.1.2",
            vec![A512_ONE, A512_FALLBACK], &[R_564_3], &s, "signature_of", vec![ja], vec![],
            ans("not shown", "5.1.2", "as shown", "X2's Terms give no power, so X2 signs by every one of its signers; an act so matched is held from J and not from K: X2 is not shown as having signed").who(&x2), vec![]));
    }
    // The K1 cMIP's answer under Terms not yet anchored (his 4).
    {
        let mut s = Sc::new();
        named(&mut s);
        let anchoring = g("anchoring T");
        let l = "5.8.5/obligation, not yet anchored";
        let x = s.root_body(&format!("{l}/X, by A (A and B), anchoring T"), &a, terms(signers(&[&a, &bb])).set(tk::ANCHORING, b(&anchoring)), k1(true));
        s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
        anchorings(&mut s, &anchoring, &[]);
        out.push(pc("5.8.5, task 18: X states anchoring T, no anchoring of X held: whether the obligations under X are met is neither met nor not met: not shown, the Terms are not yet anchored", "5.8.5",
            vec![A585_OBL, A2_REASONS, T18_PROV], &[R_564_4, R_ANCH], &s, "obligation_met", vec![x, bb.id], vec![],
            ans("not shown", "5.8.5", "as anchored", "the Terms are not yet anchored: X names anchoring T and its own anchoring to it is not shown; an obligation under them is neither met nor not met (the K1 stub's parameters, which would answer met, are not reached)"), vec![]));
    }
    out
}

/// The cases as JSON, in the shape of the cases written before (keepers as
/// fetch answers; answers in the part's words), with the fields their
/// answers carry beyond `Ans`, and their own `form_pass` record.
pub fn json_cases(draft: &str) -> Vec<J> {
    cases().into_iter().map(|c| {
        let mut j = form_pass::new_case(case_json(&c.g), draft);
        let m = j.as_object_mut().unwrap();
        for d in m["decides"].as_array().unwrap() {
            let d = d.as_str().unwrap();
            assert!(d.starts_with("the MIR at e330f50e, "), "{}: a sentence not quoted from the MIR at e330f50e: {d}", m["name"]);
        }
        {
            let a = m.get_mut("answer").unwrap().as_object_mut().unwrap();
            for (k, v) in &c.answer_extra {
                a.insert((*k).into(), v.clone());
            }
        }
        {
            let also = m.get_mut("also").unwrap().as_array_mut().unwrap();
            for (i, ex) in c.also_extra.iter().enumerate() {
                let a = also[i].as_object_mut().unwrap();
                for (k, v) in ex {
                    a.insert((*k).into(), v.clone());
                }
            }
        }
        m.insert("form_pass".into(), json!({ "case_on_2cff1a12": J::Null, "story": "new", "answer": "new", "sheet": J::Null, "differs": J::Null, "written_on": format!("the MIR's Agreements part at {AT}: what the part answers and no vector covered (docs/code/verifier-3-build.md, \"Vectors for what the part answers\")") }));
        j
    }).collect()
}
