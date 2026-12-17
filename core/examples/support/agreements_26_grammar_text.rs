//! The grammar vectors for what the MIR's text gained since the part at
//! e330f50e (`docs/mir/MIR.md` at b1c8382, plain sha256
//! b5854392…8b411): new cases, each built from complete acts signed by test
//! identities, its rule by number, and the sentences that decide it, quoted
//! word for word from that commit; and the live cases the text at b1c8382
//! answers otherwise, moved, each listing its old answer and its new in
//! `moved`.
//!
//! In plain words: the merged text says more than the part did. An act at
//! none of the keepers is an absence even where the Terms name one keeper;
//! a disputed answer is qualified **as shown**; words disowned by their
//! signer and relied on by another party's assent are disputed; a receipt
//! rests on the pointer it paid; where one answer would carry two
//! qualifiers, a second answer is given beside the first; a body's cMIP may
//! answer "none" about obligations; and the payer of a receipt is the one
//! the invoice names in `to`. Each is written here from the text's own
//! sentences. Where the text can be read two ways, nothing is written, and
//! the place is listed in `docs/code/verifier-3-build.md`, "Vectors for
//! what the text gained".
//!
//! Stand-ins, each labelled so in its case (test data), as in
//! [`super::part`]: a rotation, Money's acts (`layers.money`: a payee
//! pointer, an invoice, a receipt; never Money's bytes), an anchoring's
//! points, and two new stubs of task 18 below. **For tests only.**
//!
//! The acts name `SPEC_DRAFT_26`, a stand-in until `AGREEMENTS` has a value;
//! each new case is made last, in sequences of its own, so no other act's
//! bytes move. The moves change answers and quotations only, never an act.

use super::part::{ab, anchorings, cmip, dissolve, money, note, rotation, sides, PC};
use super::*;

/// The commit of the MIR every quotation here is taken from.
pub const AT: &str = "b1c8382";
/// `docs/mir/MIR.md` at b1c8382, plain sha256.
pub const MIR_SHA256: &str = "b58543924ad8c4eac84c258cbcb2c63a4d24ee3b77c60e603dd23b8e48411b99";

// ---------------------------------------------------------------- two new stubs of task 18

pub mod stub_text {
    pub const T18_NONE: &str = "task 18 body, none: its part about obligations is \"none\": no obligation under these Terms";
    pub const T18_INVOICE: &str = "task 18 body, by invoice: met where a valid receipt answering the invoice its parameters name meets the value; the payer is the identity that invoice names in `to`; where Money answers the purpose not shown, met is not shown from that receipt";
    pub const ALL: &[(&str, &str, &str)] = &[
        ("18", T18_NONE, "params: null; it gives the part about obligations, and that part is \"none\" (the MIR at b1c8382, Agreements, §5, task 18: \"the part about obligations, which a body's cMIP MUST give, \"none\" being an answer\")"),
        ("18", T18_INVOICE, "params: `[invoice, value]`: the invoice's act id (a stand-in entry of `layers.money`) and the amount's value. Met where a receipt answering that invoice is held, Money answers it valid, and its amount meets the value; the payer is the identity the invoice names in `to` (Money, rule 11); where Money answers the purpose of that receipt's payment not shown, met is not shown from that receipt (the MIR at b1c8382, Agreements, §5, task 18). It waits for no invoice end, a cost it states"),
    ];
}

// ---------------------------------------------------------------- the text's sentences, quoted at b1c8382

const A512_10: &str = r#"the MIR at b1c8382, Agreements, 5.12.10: "An act made within an agreement, or a payee pointer a party's receipt paid for it (Money, rules 4 and 5), that Identity answers **not valid** because its signer's rotation left it out or disowned it (Identity, rule 34), and on which another party's act rests (as 5.12.6 reads "rests on": it names it, in `terms`, `for` or `relies_on`, or, a receipt, in `paid` (Money, §3), or was made within or for an agreement of that act's branch), is **disputed**, **as shown**: the answer rests on the acts held, the rotation and the act relied on.""#;
const A512_10_BOTH: &str = r#"the MIR at b1c8382, Agreements, 5.12.10: "**Both names, always.** Every answer of disputed, of that act and of all that rests on it, names both sides: who disowned, the disowned act's signer, with the act and the rotation that left it out or disowned it; and who relied, the signer of the act that rests on it, with that act. It is never worded as one side's alone.""#;
const A512_10_BESIDE: &str = r#"the MIR at b1c8382, Agreements, 5.12.10: "Identity's answer, not valid, stands beside it, each answer marked as its layer's (the frame, §2).""#;
const A512_10_RESTS: &str = r#"the MIR at b1c8382, Agreements, 5.12.10: "What rests on a disputed act is disputed with it.""#;
const A512_10_POINTER: &str = r#"the MIR at b1c8382, Agreements, 5.12.10: "An obligation whose payment landed on a pointer its payee disowned is disputed: neither met nor not met.""#;
const I34: &str = r#"the MIR at b1c8382, Identity, rule 34, "Acts left out or disowned are not valid": "If it lies outside the kept ancestry, or within it but disowned, it is **not valid**, every answer about it naming this rule and the rotation.""#;
const F_DISPUTED: &str = r#"the MIR at b1c8382, the frame, "The answers": "**Disputed**: of an act in an agreement that its maker disowned and another party relied on, and of what rests on it; and of whether an agreement is dissolved, where its ending condition is met and an open obligation under it is disputed. Every such answer names who disowned and who relied: Agreements, rules 5.12.10 and 5.5.3.""#;
const F_AS_SHOWN: &str = r#"the MIR at b1c8382, the frame, "The answers": "**As shown**: as far as the acts this verifier holds show, naming what the answer rests on""#;
const A2_QUAL: &str = r#"the MIR at b1c8382, Agreements, §2: "and the qualifiers as shown, as anchored and per anchoring, and relied on, set aside, where 5.5.3, 5.8.5, 5.12.6 and 5.12.10 say.""#;
const A2_TWO: &str = r#"the MIR at b1c8382, Agreements, §2: "Where one answer would carry two qualifiers, a second answer is given beside the first, each with its own.""#;
const A2_TASK: &str = r#"the MIR at b1c8382, Agreements, §2, *A task's output*: "It is answered met or not met where it asks whether an obligation is met, dissolved or not dissolved of the agreement, and valid or not valid otherwise, naming the cMIP, or the default this part gives the socket, with the words "by default", and the ground the check gives; where it rests on the acts held, as shown; where the verifier lacks the cMIP, unchecked.""#;
const A2_REASON: &str = r#"the MIR at b1c8382, Agreements, §2: "Not shown is always given with its reason""#;
const M5_OBL: &str = r#"the MIR at b1c8382, Money, rule 5, "The payee accepts its rails": "Whether an obligation the payment was made for is met, not met or disputed is Agreements' answer (Agreements, rules 5.5.3 and 5.12.10), **shown**, naming the agreement (rule 4).""#;
const A553_DISP: &str = r#"the MIR at b1c8382, Agreements, 5.5.3: "**Disputed.** An obligation that is disputed (5.12.10) is neither met nor not met. Where the ending condition answers valid and an open obligation under the agreement is disputed, a verifier states that the ending condition is met, and by which signatures (5.5.2(d)); states that the obligation is disputed, naming who disowned, with the rotation, and who relied, with the act (5.12.10); and answers **disputed** for whether the agreement is dissolved.""#;
const A552E: &str = r#"the MIR at b1c8382, Agreements, 5.5.2(e): "**The default ending condition.** Where Terms name no ending condition, it is met where every known party has signed an act that would dissolve the agreement (5.5.4; (a)).""#;
const A552D: &str = r#"the MIR at b1c8382, Agreements, 5.5.2(d): "Where the cMIP answers valid, the verifier answers **valid**, named and qualified in the same way, and the ending condition is met; whether the agreement is dissolved is 5.5.3's.""#;
const A553_DISS: &str = r#"the MIR at b1c8382, Agreements, 5.5.3: "It is dissolved once its ending condition answers valid (5.5.2) and no open obligation under it is not met or disputed.""#;
const A553_NONE: &str = r#"the MIR at b1c8382, Agreements, 5.5.3: "where it gives no part about obligations, which task 18 asks of every body's cMIP, "none" being an answer, a verifier answers **not shown** for the dissolution, with the reason that the body gives no such part""#;
const A553_ABSENCE: &str = r#"the MIR at b1c8382, Agreements, 5.5.3: "**Answers of absence.** That an agreement is not dissolved, that no act that would dissolve it exists, that no open obligation is not met: each is given as far as the acts held show, **as shown**, naming how many keepers it rests on, and never as a proof that nothing came after (the frame, §5).""#;
const A553_MET: &str = r#"the MIR at b1c8382, Agreements, 5.5.3: "**Met or not met.** Obligations under it are met or not met, as the body's cMIP answers (task 18).""#;
const T18_NONE: &str = r#"the MIR at b1c8382, Agreements, §5, task 18, Produces: "among them, in every case, the part about obligations, which a body's cMIP MUST give, "none" being an answer""#;
const T18_PAYER: &str = r#"the MIR at b1c8382, Agreements, §5, task 18, Produces: "there, the payer is the identity the invoice names in `to` (Money, rule 11), and where Money answers the purpose not shown, met is not shown from that receipt.""#;
const T18_RECEIPT: &str = r#"the MIR at b1c8382, Agreements, §5, task 18, Produces: "met may be answered from a valid receipt that meets the amount, with no invoice end, and a cMIP that waits for the invoice end states that cost""#;
const M11_PAYER: &str = r#"the MIR at b1c8382, Money, rule 11, "Who brings a receipt in": "**The payer** is the MOR identity tied to the payment: the identity the invoice a receipt answers names in `to` (rule 8); a receipt the payer brings in is one that identity signs.""#;
const M11_DISAGREE: &str = r#"the MIR at b1c8382, Money, rule 11, "Who brings a receipt in": "**Where two receipts of one payment disagree** in payee (read from `paid`, whose pointer or vault names it), in the invoice they answer, or in amount:""#;
const M11_PURPOSE: &str = r#"the MIR at b1c8382, Money, rule 11, "Who brings a receipt in": "where the invoice names none in `to`, no receipt decides the purpose: the purpose is **not shown**, naming this rule, and no refund route counts (rule 16)""#;
const A525: &str = r#"the MIR at b1c8382, Agreements, 5.2.5: "Where that act is one its signer's rotation left out or disowned (Identity, rule 34), the Terms stand, and whether they are invalid under 5.2.2 is **unchecked**, with that reason; whether they are disputed is 5.12.10's, an answer of **disputed** naming both sides as 5.12.10 says: words whose signer's rotation left them out or disowned them, on which another party's assent rests (it names the Terms in `terms`, and the Terms name the words in `body`), are **disputed**, both sides named, by 5.12.10's own terms.""#;
const A583_NONE: &str = r#"the MIR at b1c8382, Agreements, 5.8.3: "**One keeper or several.** An act that is at none of the keepers named, one or several, is an absence, never a no: it is **not shown** at the where, naming the keepers asked; **not valid** is for an act at some of several keepers and not at as many as the socket asks.""#;
const A582: &str = r#"the MIR at b1c8382, Agreements, 5.8.2: "Where the Terms name keepers, an act counts for the agreement where it is at the where they state, at as many of them as 5.8.3 asks. An act that is not there is no act of the agreement: it counts for no answer, and makes no fork (5.5.5, 5.7.2).""#;
const A572: &str = r#"the MIR at b1c8382, Agreements, 5.7.2: "Two acts by one signer within one agreement that name the same `previous` (or that both name none) are a fork.""#;
const A5124: &str = r#"the MIR at b1c8382, Agreements, 5.12.4: "Every other tip is set aside, and no act that follows it in the line counts""#;
const A5126: &str = r#"the MIR at b1c8382, Agreements, 5.12.6: "An act signed by someone who signed none of the acts of a branch whose tip is set aside, and that rests on an act of that branch (it names it, in `terms`, `for` or `relies_on`, or was made within or for an agreement of that branch), stands: it has the effect these rules gave it, or would have given it had that tip stood alone.""#;
const A5126_SHOW: &str = r#"the MIR at b1c8382, Agreements, 5.12.6: "A verifier MUST show that act, and every answer resting on it, as **relied on, set aside**.""#;
const A585_COUNT: &str = r#"the MIR at b1c8382, Agreements, 5.8.5: "Where Terms name an anchoring, a verifier counts an act under them only once that act is anchored to it.""#;
const A585_EVERY: &str = r#"the MIR at b1c8382, Agreements, 5.8.5: "Every verifier uses the anchoring the Terms name for that agreement's answers that turn on an anchoring, for every reader, whether a party to it or not, and qualifies them **as anchored**""#;

/// Every quotation this module writes, for the check that finds each in the
/// MIR at b1c8382.
pub const QUOTES: &[&str] = &[
    A512_10, A512_10_BOTH, A512_10_BESIDE, A512_10_RESTS, A512_10_POINTER, I34, F_DISPUTED, F_AS_SHOWN, A2_QUAL, A2_TWO,
    A2_TASK, A2_REASON, M5_OBL, A553_DISP, A552E, A552D, A553_DISS, A553_NONE, A553_ABSENCE, A553_MET, T18_NONE, T18_PAYER,
    T18_RECEIPT, M11_PAYER, M11_DISAGREE, M11_PURPOSE, A525, A583_NONE, A582, A572, A5124, A5126, A5126_SHOW, A585_COUNT,
    A585_EVERY,
];

// ---------------------------------------------------------------- the readings

const R_PIECE_3: &str = "the MOR lead's note of 14 December, piece 3, to check (docs/lead/notes/2026-12-14-for-the-codemeister-after-the-merge.md), naming this story; the answer is the text's, quoted in `decides`";
const R_ROT: &str = "the rotation is a stand-in table (layers.stand_ins, `identity: rotation`): only what it leaves out or disowns is given, labelled so; the identity chain is not held here, and Identity's answer is taken from that table (test data)";
const R_MONEY: &str = "Money's acts (payee pointer, invoice, receipt) are stand-in table entries (layers.money), never Money's bytes: their signer, their fields as Money's part names them (Money, §3), and Money's own answer, labelled so (test data); Money's own vectors for rule 11 are not these";
const R_ANCH: &str = "the anchoring T is a stand-in (layers.anchorings, its `anchorings`: the point each act is anchored at), labelled so, until the anchoring task gives its form (Envelopes, task 11)";
const R_K7D: &str = "a kind that would dissolve the agreement is the K7 stub's (`K7 dissolve`), test data: the text names no such kind (5.5.2(e); task 23)";
const R_STUBS: &str = "the stubs of task 18 are stand-ins, for tests only (grammar.json, `stubs`)";
const R_ALSO: &str = "the second answer is in `also`, no new field: the vectors' form, not the text's (the MOR lead's answer 5 to the codemeister's six on PR 564, to check, docs/lead/notes/2026-11-30-answers-impact-sheet.md, as the build log's \"Vectors for what the part answers\", question 4, gives it)";

// ---------------------------------------------------------------- helpers

fn tc(name: &str, tests: &'static str, decides: Vec<&'static str>, reading: &[&str], sc: &Sc, ask: &'static str, args: Vec<Hash>, stubs: Vec<Asked>, answer: Ans, also: Vec<Ans>) -> PC {
    let n = also.len();
    PC {
        g: G { name: name.into(), part: "the text at b1c8382", v2: None, sheet: None, status: "new", against_sheet: None, tests, decides, reading: reading.iter().map(|s| s.to_string()).collect(), choices: vec![], sc: sc.clone(), ask, args, stubs, answer, also },
        answer_extra: vec![],
        also_extra: vec![vec![]; n],
    }
}

// ---------------------------------------------------------------- the new cases

pub fn cases() -> Vec<PC> {
    let mut out = vec![];
    let (a, bb) = ab();
    let named = |s: &mut Sc| {
        s.who(&a, "A");
        s.who(&bb, "B");
    };
    let unit = g("a unit (stand-in)");

    // ============================================================ B1. 5.2.5 with 5.12.10: disowned words an assent rests on
    // X, by A (A and B); B's assent to X (it names X in `terms`, X names
    // the words in `body`); A's rotation disowns X's words. The case with
    // no other party's assent is live (5.2.5, "X's words, a Text act, which
    // A's rotation disowns": unchecked); nothing is added for it.
    {
        let mut s = Sc::new();
        named(&mut s);
        let l = "text/5.2.5/assent rests";
        let x = s.root(&format!("{l}/X, by A (A and B)"), &a, terms(signers(&[&a, &bb])));
        let w = s.acts.iter().find(|m| m.label.ends_with("/its words")).unwrap().id;
        let ba = s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
        let rot = rotation(&mut s, &format!("{l}/A's rotation, disowning X's words"), &a, &[], &[w]);
        let sd = sides(&s, &a, &w, &rot, &[(&bb, ba)]);
        out.push(tc("5.2.5, 5.12.10: X's words, a Text act, which A's rotation disowns, and on which B's assent rests (it names X in `terms`, and X names the words in `body`): the words disputed, as shown, both sides named; Identity's not valid beside it; the Terms unchecked as to 5.2.2", "5.2.5",
            vec![A525, A512_10, A512_10_BOTH, A512_10_BESIDE, I34, A2_QUAL], &[R_PIECE_3, R_ROT], &s, "disputed", vec![w], vec![],
            ans("disputed", "5.12.10", "as shown", "X's words, a Text act, are answered not valid by Identity because A's rotation disowns them, and B's assent rests on them (it names X in `terms`, and X names the words in `body`): disputed, by 5.12.10's own terms. Who disowned: A, with X's words and the rotation; who relied: B, with B's assent"),
            vec![
                ans("not valid", "Identity, rule 34", "none", "Identity's answer: A's rotation disowns X's words"),
                ans("unchecked", "5.2.5", "none", "of X: the Terms stand; the act `body` names is one A's rotation disowned: whether they are invalid under 5.2.2 is unchecked, for that reason"),
            ])
            .extra("sides", sd).extra("layer", json!("Agreements")).also_extra(0, "layer", json!("Identity")).also_extra(1, "layer", json!("Agreements")));
    }

    // ============================================================ B2. 5.12.10: a receipt resting on the pointer it paid
    // X, by A (A and B): B owes A 100, its body's cMIP the task 18 stub
    // naming B's receipt R. R paid A's payee pointer P (R names P in
    // `paid`). A's rotation disowns P. No Statement names P.
    {
        let mut s = Sc::new();
        named(&mut s);
        let l = "text/5.12.10/receipt rests";
        let p = money(&mut s, &format!("{l}/A's payee pointer P"), "payee pointer", &a, json!({ "payee": v::hx(&a.id), "version": 1, "rails": ["a rail (stand-in)"] }), "Money shows P; A's rotation disowns it: Money states both and answers no more (Money, rule 5)");
        let r = money(&mut s, &format!("{l}/B's receipt R, paying P"), "receipt", &bb, json!({ "rail": "a rail (stand-in)", "amount": [v::hx(&unit), 100], "paid": v::hx(&p), "rail_module_answers": "valid" }), "the receipt states, by its rail Module, that the payment happened; the entry it paid, P, is one its owner's rotation disowned: Money states both and answers no more, and leaves whether the obligation is met, not met or disputed to Agreements (Money, rule 5)");
        let w = s.words(&a, &format!("{l}/X, by A (A and B), B owes A 100"));
        let t = terms(signers(&[&a, &bb])).set(tk::BODY, v::body(&w, stub_socket(super::part::stub_part::T18_RECEIPT, arr(vec![b(&r), u(100)])))).set(tk::PREVIOUS, previous(None));
        let x = s.root_raw(&format!("{l}/X, by A (A and B), B owes A 100"), &a, t);
        s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
        let rot = rotation(&mut s, &format!("{l}/A's rotation, disowning P"), &a, &[], &[p]);
        let sd = sides(&s, &a, &p, &rot, &[(&bb, r)]);
        out.push(tc("5.12.10: A's payee pointer P, which A's rotation disowns, paid by B's receipt R toward B's obligation under X (R names P in `paid`), no Statement naming P: disputed through the receipt alone, as shown, both sides named; Identity's not valid beside it", "5.12.10",
            vec![A512_10, A512_10_BOTH, A512_10_BESIDE, I34, A2_QUAL], &[R_PIECE_3, R_ROT, R_MONEY], &s, "disputed", vec![p], vec![],
            ans("disputed", "5.12.10", "as shown", "P, a payee pointer B's receipt R paid for X, is answered not valid by Identity because A's rotation disowns it, and R rests on it (a receipt, it names P in `paid`); no Statement names P: disputed through the receipt alone. Who disowned: A, with P and the rotation; who relied: B, with R"),
            vec![ans("not valid", "Identity, rule 34", "none", "Identity's answer: A's rotation disowns P")])
            .extra("sides", sd).extra("layer", json!("Agreements")).also_extra(0, "layer", json!("Identity")));
    }

    // ============================================================ B3. two qualifiers: 5.12.6 and 5.8.5
    // X, by A (A and B), anchoring T. A's line forks: two notes naming X in
    // `previous`. B's note M rests on A's second note (`relies_on`). A's
    // resolve continues the first. Every act anchored to T.
    {
        let mut s = Sc::new();
        named(&mut s);
        let anchoring = g("anchoring T");
        let l = "text/two qualifiers";
        let x = s.root(&format!("{l}/X, by A (A and B), anchoring T"), &a, terms(signers(&[&a, &bb])).set(tk::ANCHORING, b(&anchoring)));
        let ba = s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
        let n1 = s.st_raw(&format!("{l}/A's first note, naming X in previous"), &a, note(&x, "A's word (test)").set(sk::PREVIOUS, previous(Some(&x))));
        let n2 = s.st_raw(&format!("{l}/A's second note, naming X in previous"), &a, note(&x, "A's other word (test)").set(sk::PREVIOUS, previous(Some(&x))));
        let m = s.st(&format!("{l}/M, B's note, relying on A's second note"), &bb, note(&x, "B's word (test)").set(sk::RELIES_ON, arr(vec![b(&n2)])));
        let r = s.st_raw(&format!("{l}/A's resolve: the first note continues"), &a, v::stmt(&x, v::kind::RESOLVE, Some(&x)).set(sk::RESOLVES, v::sorted_set(vec![b(&n1), b(&n2)])).set(sk::CONTINUES, b(&n1)));
        anchorings(&mut s, &anchoring, &[(x, 10), (ba, 20), (n1, 30), (n2, 31), (m, 40), (r, 50)]);
        out.push(tc("5.12.6, 5.8.5, two qualifiers: X names anchoring T; A's line forks, B's note M rests on A's second note, which A's resolve sets aside; every act anchored: M stands, relied on, set aside, and, a second answer beside it, as anchored", "5.12.6",
            vec![A2_TWO, A5126, A5126_SHOW, A585_COUNT, A585_EVERY, A572, A5124, A2_QUAL], &[R_ALSO, R_ANCH], &s, "act_stands", vec![m], vec![],
            ans("shown", "5.12.6", "relied on, set aside", "M rests on A's second note, a tip set aside by A's resolve; B signed none of that branch: M stands, with the effect these rules gave it had that tip stood alone"),
            vec![ans("shown", "5.12.6", "as anchored", "the same answer, its second qualifier: X names anchoring T, so M counts under X only once anchored to it; M is anchored to T at 40 (X at 10)")]));
    }

    // ============================================================ B4. task 18: the obligations part "none"
    // X, by A (A and B), its body's cMIP the task 18 stub "none"; A and B
    // sign acts that would dissolve X (the default ending condition met).
    // The case where the body gives no such part is live (5.5.3, "the K1
    // stub's parameters give no part about obligations: not shown").
    {
        let mut s = Sc::new();
        named(&mut s);
        let l = "text/task 18/none";
        let w = s.words(&a, &format!("{l}/X, by A (A and B), no obligation"));
        let t = terms(signers(&[&a, &bb])).set(tk::BODY, v::body(&w, stub_socket(stub_text::T18_NONE, Value::Null))).set(tk::PREVIOUS, previous(None));
        let x = s.root_raw(&format!("{l}/X, by A (A and B), no obligation"), &a, t);
        s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
        dissolve(&mut s, &format!("{l}/A's act that would dissolve X"), &a, &x);
        dissolve(&mut s, &format!("{l}/B's act that would dissolve X"), &bb, &x);
        out.push(tc("task 18, 5.5.3: X's ending condition met by default (A's and B's acts that would dissolve it); the body's cMIP (the task 18 stub, none) answers its part about obligations \"none\": X dissolved", "5.5.3",
            vec![A553_DISS, T18_NONE, A553_NONE, A552E, A553_ABSENCE], &[R_PIECE_3, R_K7D, R_STUBS], &s, "dissolved", vec![x],
            vec![asked("18", stub_text::T18_NONE, "X's words: what is the part about obligations? (parameters null)", "none: no obligation under X")],
            ans("dissolved", "5.5.3", "as shown", "dissolved: its ending condition answers valid, by default (A and B signed acts that would dissolve X), and the body's cMIP, the task 18 stub, gives its part about obligations, \"none\": no open obligation under X is not met or disputed"), vec![])
            .extra("named_cmip", cmip(stub_text::T18_NONE)));
    }

    // ============================================================ B5. Money's rule 11, on Agreements' side (task 18)
    // X, by A (A and B): B owes A 100; its body's cMIP the task 18 stub "by
    // invoice", naming A's invoice I. (a) I names B in `to`; B's receipt R
    // answers I: met. (b) I names none in `to`; two receipts of one
    // payment disagree in the invoice they answer, on a rail whose proof
    // binds no purpose: Money answers the purpose not shown; met is not
    // shown from that receipt.
    for with_to in [true, false] {
        let mut s = Sc::new();
        named(&mut s);
        let l = if with_to { "text/task 18/payer named" } else { "text/task 18/purpose not shown" };
        let x_label = format!("{l}/X, by A (A and B), B owes A 100");
        // The invoice serves X: its id is a stand-in from its label, so it
        // can name X, which names it in its body's parameters.
        let inv_id = g(&format!("money/{l}/A's invoice I"));
        let p = money(&mut s, &format!("{l}/A's payee pointer P"), "payee pointer", &a, json!({ "payee": v::hx(&a.id), "version": 1, "rails": ["a rail (stand-in)"] }), "Money shows P");
        let w = s.words(&a, &x_label);
        let t = terms(signers(&[&a, &bb])).set(tk::BODY, v::body(&w, stub_socket(stub_text::T18_INVOICE, arr(vec![b(&inv_id), u(100)])))).set(tk::PREVIOUS, previous(None));
        let x = s.root_raw(&x_label, &a, t);
        s.assent(&format!("{l}/B's assent to X"), &bb, &x, &x);
        let rail = json!({ "module": "a rail Module (stand-in)", "field_13_binds": ["payee"], "about": "a stand-in: its proof binds the payee and not the purpose (Money, §2, Rail Module: field 13)" });
        if with_to {
            let i = money(&mut s, &format!("{l}/A's invoice I"), "invoice", &a, json!({ "payee": v::hx(&a.id), "amount": [v::hx(&unit), 100], "to": v::hx(&bb.id), "serves": v::hx(&x) }), "Money shows I, addressed to B; an invoice alone binds nobody (Money, rule 8)");
            assert_eq!(i, inv_id);
            let r = money(&mut s, &format!("{l}/B's receipt R, answering I"), "receipt", &bb, json!({ "rail": rail, "amount": [v::hx(&unit), 100], "paid": v::hx(&p), "answers": v::hx(&i), "rail_module_answers": "valid" }), "valid (Money, rules 5, 9 and 11): the payer is B, the identity I names in `to`, and R is B's; no other receipt of this payment is held");
            out.push(tc("task 18, Money's rule 11: B's obligation to pay A 100 under X; A's invoice I names B in `to`; B's receipt R answers I and meets 100: the payer is B: met", "5.5.3",
                vec![T18_PAYER, M11_PAYER, T18_RECEIPT, A553_MET, A2_TASK], &[R_PIECE_3, R_MONEY, R_STUBS], &s, "obligation_met", vec![x, a.id],
                vec![asked("18", stub_text::T18_INVOICE, "X's words: is B's obligation to pay A 100 met? (parameters [I, 100])", "met: R answers I, Money answers it valid, it meets 100; the payer is B, the identity I names in `to`")],
                ans("met", "5.5.3", "as shown", &format!("met, as the body's cMIP, the task 18 stub by invoice, answers: R, a valid receipt answering I, meets 100; the payer is B, the identity I names in `to`; X names no anchoring (R: {})", s.label(&r))), vec![])
                .extra("named_cmip", cmip(stub_text::T18_INVOICE)));
        } else {
            let i = money(&mut s, &format!("{l}/A's invoice I"), "invoice", &a, json!({ "payee": v::hx(&a.id), "amount": [v::hx(&unit), 100], "serves": v::hx(&x) }), "Money shows I, addressed to no one (no `to`); an invoice alone binds nobody (Money, rule 8)");
            assert_eq!(i, inv_id);
            let i2 = money(&mut s, &format!("{l}/A's invoice I2, another"), "invoice", &a, json!({ "payee": v::hx(&a.id), "amount": [v::hx(&unit), 100], "text": "a Text act (stand-in)" }), "Money shows I2, addressed to no one (no `to`)");
            let pay = "one payment (stand-in): the rail Module's answer shows both receipts' proofs to be of the same payment, which reached P";
            let money_says = "the two receipts of this payment disagree in the invoice they answer; the rail's proof binds no purpose (field 13), and the invoice names none in `to`: no receipt decides the purpose: the purpose is not shown, naming Money, rule 11, and no refund route counts";
            money(&mut s, &format!("{l}/B's receipt R1, answering I"), "receipt", &bb, json!({ "rail": rail, "amount": [v::hx(&unit), 100], "paid": v::hx(&p), "answers": v::hx(&i), "rail_module_answers": "valid", "payment": pay }), money_says);
            money(&mut s, &format!("{l}/A's receipt R2, answering I2"), "receipt", &a, json!({ "rail": rail, "amount": [v::hx(&unit), 100], "paid": v::hx(&p), "answers": v::hx(&i2), "rail_module_answers": "valid", "payment": pay }), money_says);
            out.push(tc("task 18, Money's rule 11: B's obligation to pay A 100 under X; A's invoice I names none in `to`; two receipts of one payment, R1 answering I and R2 answering I2, on a rail whose proof binds no purpose: Money answers the purpose not shown: met not shown from that receipt", "5.5.3",
                vec![T18_PAYER, M11_DISAGREE, M11_PURPOSE, A2_REASON, A2_TASK], &[R_PIECE_3, R_MONEY, R_STUBS], &s, "obligation_met", vec![x, a.id],
                vec![asked("18", stub_text::T18_INVOICE, "X's words: is B's obligation to pay A 100 met? (parameters [I, 100])", "not shown from R1: Money answers the purpose of its payment not shown (rule 11); I names no payer in `to`")],
                ans("not shown", "5.5.3", "as shown", "Money answers the purpose of the payment R1 records not shown (rule 11: I names none in `to`, the rail's proof binds no purpose, and R2, of the same payment, answers I2): met is not shown from that receipt"), vec![])
                .extra("named_cmip", cmip(stub_text::T18_INVOICE)));
        }
    }
    out
}

/// The new cases as JSON, in the shape of the part's cases, each with its
/// own `form_pass` record naming this step.
pub fn json_cases(draft: &str, mir: &str) -> Vec<J> {
    check_quotes(mir);
    cases().into_iter().map(|c| {
        let mut j = form_pass::new_case(case_json(&c.g), draft);
        let m = j.as_object_mut().unwrap();
        for d in m["decides"].as_array().unwrap() {
            let d = d.as_str().unwrap();
            assert!(d.starts_with("the MIR at b1c8382, "), "{}: a sentence not quoted from the MIR at b1c8382: {d}", m["name"]);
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
        m.insert("form_pass".into(), json!({ "case_on_2cff1a12": J::Null, "story": "new", "answer": "new", "sheet": J::Null, "differs": J::Null, "written_on": format!("the MIR at {AT}: what the text gained since the part at e330f50e (docs/code/verifier-3-build.md, \"Vectors for what the text gained\")") }));
        j
    }).collect()
}

/// Every quotation found word for word in the MIR, where the file is still
/// the MIR at b1c8382 (its plain sha256); a later file is not asked.
pub fn check_quotes(mir: &str) {
    if v::hx(&sha256(mir.as_bytes())) != MIR_SHA256 {
        return;
    }
    for q in QUOTES {
        let start = q.find(": \"").unwrap_or_else(|| panic!("no quotation: {q}"));
        assert!(q.ends_with('"'), "{q}");
        let body = &q[start + 3..q.len() - 1];
        assert!(mir.contains(body), "not found in the MIR at b1c8382: {q}");
    }
}

// ---------------------------------------------------------------- the moves of live cases

const ON: &str = "the MIR at b1c8382 (docs/mir/MIR.md, plain sha256 b58543924ad8c4eac84c258cbcb2c63a4d24ee3b77c60e603dd23b8e48411b99): the vectors for what the text gained";
const BY_KEEPER: &str = "the MOR lead's note of 14 December, piece 3, to check (docs/lead/notes/2026-12-14-for-the-codemeister-after-the-merge.md): \"the one-keeper case, to not shown under 5.8.3\"";
const BY_QUAL: &str = "the MOR lead's note of 14 December, piece 3, to check (docs/lead/notes/2026-12-14-for-the-codemeister-after-the-merge.md): \"\u{201c}disputed\u{201d} qualified as shown\"";
const BY_PAID: &str = "the MOR lead's note of 14 December, piece 3, to check (docs/lead/notes/2026-12-14-for-the-codemeister-after-the-merge.md): \"a receipt resting on the pointer it paid (5.12.10's reading of `paid`)\"";
const R_QUAL_NONE_OLD: &str = "the qualifier: the part gives the qualifiers only where 5.5.3, 5.8.5 and 5.12.6 say (§2), and 5.12.10 names none for **disputed**; written `none`, the codemeister's session's reading (a question in the build log)";
const R_QUAL_152: &str = "the qualifiers, on the MIR at b1c8382: 5.12.10 answers the act disowned and relied on **disputed**, **as shown**, and the obligation's answer, in `also`, is moved to it; the dissolution's **disputed** (5.5.3) keeps `none`: neither 5.5.3 nor 5.12.10 names a qualifier for it in so many words (a question in the build log, \"Vectors for what the text gained\")";

fn find<'a>(cases: &'a mut [J], name: &str) -> &'a mut serde_json::Map<String, J> {
    let mut it = cases.iter_mut().filter(|c| c["name"] == json!(name));
    let c = it.next().unwrap_or_else(|| panic!("no live case named: {name}"));
    c.as_object_mut().unwrap()
}

fn requote(m: &mut serde_json::Map<String, J>, decides: &[&str]) -> J {
    let before = m.insert("decides".into(), json!(decides)).unwrap();
    before
}

fn drop_reading(m: &mut serde_json::Map<String, J>, r: &str, put: Option<&str>) {
    let reading = m.get_mut("reading").unwrap().as_array_mut().unwrap();
    let n = reading.len();
    reading.retain(|x| x != &json!(r));
    assert_eq!(reading.len() + 1, n, "{}: the reading to drop", m["name"]);
    if let Some(p) = put {
        reading.push(json!(p));
    }
}

fn qual(a: &mut J, old: &str, new: &str) {
    assert_eq!(a["qualifier"], json!(old));
    a["qualifier"] = json!(new);
}

fn word(a: &J) -> String {
    format!("{}, {}, {}", a["word"].as_str().unwrap(), a["rule"].as_str().unwrap(), a["qualifier"].as_str().unwrap())
}

/// The live cases the MIR at b1c8382 answers otherwise, moved in place:
/// their acts untouched; their answer, quotations and reading as the move
/// says; each lists old and new in `moved`.
pub fn apply_moves(cases: &mut [J]) {
    // A.1: the one-keeper case.
    {
        let m = find(cases, "5.8.2: an act not at the where: keeper K, the one keeper named, does not hold B's note: not valid, by default; it is no act of the agreement");
        let old = word(&m["answer"]);
        let old_reason = m["answer"]["reason"].clone();
        let a = m.get_mut("answer").unwrap();
        assert_eq!(a["word"], json!("not valid"));
        a["word"] = json!("not shown");
        a["reason"] = json!("B's note is at none of the keepers named (K, the one keeper named, answers and does not hold it): an absence, never a no: not shown at the where, naming the keeper asked, K; it is no act of the agreement");
        let new = word(&m["answer"]);
        let before = requote(m, &[A583_NONE, A582]);
        m.insert("moved".into(), json!({
            "on": ON, "old": old, "new": new, "by": BY_KEEPER,
            "why": "the MIR at b1c8382, 5.8.3, \"One keeper or several\": an act at none of the keepers named, one or several, is not shown at the where, naming the keepers asked; not valid is for an act at some of several keepers",
            "reason_before": old_reason,
            "decides_before": before,
        }));
    }
    // A.2: disputed, qualified as shown (5.12.10); A.3: 151's relied side.
    let five: [(&str, Vec<&str>); 5] = [
        ("5.12.10: A's note within X, which A's rotation disowns, and on which B's note rests (it names it in `relies_on`): disputed, both sides named; Identity's not valid beside it", vec![A512_10, A512_10_BOTH, A512_10_BESIDE, I34, F_DISPUTED, A2_QUAL]),
        ("5.12.10: B's note, which rests on A's note that A's rotation disowns: disputed with it, both sides named", vec![A512_10_RESTS, A512_10_BOTH, A512_10, A2_QUAL]),
        ("5.12.10: A's note within X, which A's rotation leaves out, and on which B's note rests (it names it in `relies_on`): disputed, both sides named; Identity's not valid beside it", vec![A512_10, A512_10_BOTH, A512_10_BESIDE, I34, F_DISPUTED, A2_QUAL]),
        ("5.12.10: B's payment toward X's obligation landed on A's payee pointer P, which A's rotation disowns: the obligation is disputed, neither met nor not met, both sides named", vec![A512_10_POINTER, A512_10, A512_10_BOTH, M5_OBL, F_AS_SHOWN, A2_QUAL]),
        ("5.12.10: A's payee pointer P, which A's rotation disowns, on which B's note within X rests (it names P in `relies_on`, and R in `settlement`): disputed, both sides named; Identity's not valid beside it", vec![A512_10, A512_10_BOTH, A512_10_BESIDE, I34, A2_QUAL]),
    ];
    for (name, decides) in five {
        let m = find(cases, name);
        let old = word(&m["answer"]);
        qual(m.get_mut("answer").unwrap(), "none", "as shown");
        let mut moved = json!({
            "on": ON, "old": old, "new": word(&m["answer"]), "by": BY_QUAL,
            "why": "the MIR at b1c8382, 5.12.10: the act disowned and relied on \"is **disputed**, **as shown**: the answer rests on the acts held, the rotation and the act relied on\"; §2 gives the qualifiers \"where 5.5.3, 5.8.5, 5.12.6 and 5.12.10 say\"",
        });
        if name.starts_with("5.12.10: A's payee pointer P") {
            // B's receipt R, held, names P in `paid`: on the MIR at b1c8382
            // it rests on P too, and is named among those who relied.
            let r = m["layers"]["money"].as_array().unwrap().iter().find(|e| e["type"] == json!("receipt")).unwrap().clone();
            let bb = tid("B");
            let a = m.get_mut("answer").unwrap();
            let relied_before = a["sides"]["relied"].clone();
            a["sides"]["relied"].as_array_mut().unwrap().push(json!({ "who": { "id": v::hx(&bb.id), "label": "identity B (test)" }, "act": { "id": r["act"], "label": r["label"] } }));
            let reason_before = a["reason"].clone();
            a["reason"] = json!("P, a payee pointer B's receipt R paid for X, is answered not valid by Identity because A's rotation disowns it, and B's note rests on it (it names it in `relies_on`), and so does R (a receipt, it names P in `paid`): disputed. Who disowned: A, with P and the rotation; who relied: B, with B's note, and B, with R");
            let o = moved.as_object_mut().unwrap();
            o.insert("also_moved".into(), json!({
                "what": "the side who relied: B's receipt R, held, names P in `paid`, and rests on P; it is named beside B's note",
                "by": BY_PAID,
                "why": "the MIR at b1c8382, 5.12.10: \"(as 5.12.6 reads \"rests on\": it names it, in `terms`, `for` or `relies_on`, or, a receipt, in `paid` (Money, §3), ...)\"; \"who relied, the signer of the act that rests on it, with that act\"",
                "relied_before": relied_before,
                "reason_before": reason_before,
            }));
        }
        let before = requote(m, &decides);
        drop_reading(m, R_QUAL_NONE_OLD, None);
        let o = moved.as_object_mut().unwrap();
        o.insert("decides_before".into(), before);
        o.insert("reading_before".into(), json!(R_QUAL_NONE_OLD));
        m.insert("moved".into(), moved);
    }
    // A.2, the one under 5.5.3: the obligation's disputed (5.12.10), in
    // `also`, moves; the dissolution's disputed (5.5.3) stays `none`.
    {
        let m = find(cases, "5.5.3: X's ending condition met by default (A's and B's acts that would dissolve it); B's obligation disputed (its payment, R, landed on A's pointer P, which A's rotation disowns): whether X is dissolved is disputed");
        assert_eq!(m["answer"]["qualifier"], json!("none"));
        let also = m.get_mut("also").unwrap().as_array_mut().unwrap();
        assert_eq!(also[1]["rule"], json!("5.12.10"));
        let old = word(&also[1]);
        qual(&mut also[1], "none", "as shown");
        let new = word(&also[1]);
        let before = requote(m, &[A553_DISP, A552E, A552D, A512_10_POINTER, A512_10, F_DISPUTED, A2_QUAL]);
        drop_reading(m, R_QUAL_NONE_OLD, Some(R_QUAL_152));
        m.insert("moved".into(), json!({
            "on": ON,
            "old": format!("also, the obligation: {old}"),
            "new": format!("also, the obligation: {new}"),
            "not_moved": "the answer, whether X is dissolved: disputed, 5.5.3, none, kept: the text gives it no qualifier in so many words (a question in the build log)",
            "by": BY_QUAL,
            "why": "the MIR at b1c8382, 5.12.10: \"is **disputed**, **as shown**\", and of the obligation: \"An obligation whose payment landed on a pointer its payee disowned is disputed: neither met nor not met.\"",
            "decides_before": before,
            "reading_before": R_QUAL_NONE_OLD,
        }));
    }
}
