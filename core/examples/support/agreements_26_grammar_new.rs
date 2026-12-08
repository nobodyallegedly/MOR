//! The grammar vectors written new on the form pass: the stories the impact
//! sheet marks rewritten whose acts change (its cases 69, 70 and 172; and,
//! with their answers retired, 80 and 182), and the rules with no vector
//! (part B, section 10.3), rule by rule, each with the sentence of draft 26
//! that decides it, quoted.
//!
//! Stand-ins, each labelled so in the case (part B, section 10.2): a
//! keeper's fetch answer (holds, does not hold, cannot be reached), written
//! as the keepers' table; an act's anchoring (`layers.anchorings`, its
//! `anchorings`); the stubs K1, K4, K5, K7 and K9 (`grammar.json`, `stubs`);
//! K1's payment-side stand-in in its parameters (§3.1); a table of what a
//! cMIP declares it needs (5.8.4), and an identity's key change (5.2.5), in
//! `layers.stand_ins`. **Test data, for tests only.**

use super::*;

const Q552_VALID: &str = "draft 26, 5.5.2(d): \"Where the cMIP answers valid, the verifier answers **valid**, named and qualified in the same way, and the ending condition is met; whether the agreement is dissolved is 5.5.3's.\"";
const Q552_NOT: &str = "draft 26, 5.5.2(c): \"Where the cMIP answers not valid, those acts do not meet it, whoever signed them. A verifier MUST answer **not valid**, and MUST name the condition's cMIP as what it was checked under, with the ground the cMIP gives\"";
const Q552E_DEF: &str = "draft 26, 5.5.2(e): \"Where Terms name no ending condition, it is met where every known party (§3.2) has signed an act that would dissolve the agreement (5.5.4; (a)).\"";
const Q552E_ANS: &str = "draft 26, 5.5.2(e): \"A verifier answers **valid**, naming the default as what it was checked under, with the words \"by default\", where an act in the name of each of them is held; where one is lacking it answers **not shown**, naming the default in the same way, and never **not valid**: the missing act may exist.\"";
const Q552E_K7: &str = "draft 26, 5.5.2(e): \"These grammar rules name no Statement kind that would dissolve an agreement: a kind that does is a K7 cMIP's, and an agreement dissolved without a new agreement is dissolved by a Statement of such a kind.\"";
const Q552G: &str = "draft 26, 5.5.2(g): \"Where the verifier lacks the cMIP, whether the ending condition is met is **unchecked** (§3.6), and so is every answer that rests on it.\"";
const Q36_ANSWERS: &str = "draft 26, §3.6, **Answers**: \"a verifier's answer is one of: **shown**, **not shown**, **unchecked**, **invalid**, **valid** or **not valid** (below); **fork** (of competing acts) (§3.3); and, of an agreement, dissolved or not dissolved (§3.3), where 5.5.3 gives it, and of an obligation, met or not met (5.5.3).\"";
const Q553_DISS: &str = "draft 26, 5.5.3: \"It is dissolved once its ending condition answers valid (5.5.2) and no open obligation under it is not met.\"";
const Q553_NOTMET: &str = "draft 26, 5.5.3: \"where K1 answers not met, a verifier answers **not dissolved**, with the reason \"an open obligation is not met\".\"";
const Q553_NOPART: &str = "draft 26, 5.5.3: \"where it gives no part about obligations, a verifier answers **not shown** for the dissolution, with the reason that the body gives no such part;\"";
const Q553_UNCH: &str = "draft 26, 5.5.3: \"Without that cMIP, whether an obligation is met is **unchecked**;\"";
const Q553_ABS: &str = "draft 26, 5.5.3: \"That an agreement is not dissolved, that no act that would dissolve it exists, that no open obligation is not met: each is given as far as the acts held show, **as shown**, naming how many keepers it rests on, and never as a proof that nothing came after (§3.6).\"";
const Q554_DISS: &str = "draft 26, 5.5.4: \"A closing pointer dissolves the agreement it names only where its signatures meet that agreement's ending condition (5.5.2), and as 5.5.3 says\"";
const Q554_SIG: &str = "draft 26, 5.5.4: \"its signatures are the assents to the Terms that carry it, each counted in the name 5.6.1 counts it in, the Terms act being its signer's (5.4.1); its signers are the parties those Terms name as signers or as agreements, never a filling.\"";
const Q554_COMPLETE: &str = "draft 26, 5.5.4: \"It counts once those Terms are complete (5.4.1), and not before.\"";
const Q554_EACH: &str = "draft 26, 5.5.4: \"Each pointer meets its own agreement's ending condition, and dissolves that agreement alone.\"";
const Q552A_ALONE: &str = "draft 26, 5.5.2(a): \"Each closing pointer is one attempt, read alone; Statements of every kind that would dissolve it are read together.\"";
const Q555_FIRST: &str = "draft 26, 5.5.5: \"whichever can be proven to be first, respecting all signatures and conditions, is the official one; the later dissolves nothing\"";
const Q555_KNOTS: &str = "draft 26, 5.5.5: \"Where they name none, knots alone order them (§5.13): the later is shown after the earlier where, counting only its signatures not shown after the earlier's acts, it does not meet the ending condition.\"";
const Q555_FORK: &str = "draft 26, 5.5.5: \"Where neither is proven first, the two are a fork (§5.12): neither dissolves the agreement until the fork is resolved (5.12.4, 5.12.5).\"";
const Q555_ANCH: &str = "draft 26, 5.5.5: \"Where the Terms name an anchoring, an act that would dissolve the agreement counts only once anchored to it, and the anchoring orders two such acts: they are no fork (5.8.5).\"";
const Q555_UNCH: &str = "draft 26, 5.5.5: \"Where the acts that could show the order need an act named in a field of an act held, and the verifier does not hold it, the order is **unchecked** (5.13.3).\"";
const Q561C: &str = "draft 26, 5.6.1: \"the act would dissolve an agreement of which they are a known party (§3.2), meeting its ending condition (5.5.2): it counts in their name as that, as that agreement's ending condition says, and as nothing else in the act: Terms that carry a closing pointer count only in their own signers' names (5.5.4).\"";
const Q561C_UNKNOWN: &str = "draft 26, 5.6.1: \"No such act counts in an unknown party's name (5.10.6).\"";
const Q572_KEEP: &str = "draft 26, 5.7.2: \"Where the Terms name keepers, an act that is not at the stated where is no act of the agreement and no tip: it makes no fork (5.8.2)\"";
const Q585_NOT: &str = "draft 26, 5.8.5: \"until then, a verifier answers **not shown** for them as anchored, with the reason \"not yet anchored\", and nothing counts under them\"";
const Q585_NAMES: &str = "draft 26, 5.8.5: \"**An act that names an anchoring is anchored to it.**\"";
const Q585_PLACE: &str = "draft 26, 5.8.5: \"An act's place against a time is shown only by its own anchoring to it; an act not anchored is not shown as before or after a time.\"";
const Q592: &str = "draft 26, 5.9.2: \"Terms MAY carry, in `amount`, the price, in Money's own terms: a value in Money's value form, in its unit, named by fingerprint (Money, §2).\"";
const Q592_ONCE: &str = "draft 26, 5.9.2: \"It is held once, in the Terms\"";
const Q31_STANDIN: &str = "draft 26, §3.1, **Task**: \"One exception, until Money's socket for payments is written: K1's parameters may name a payment-side cMIP, labelled as a stand-in.\"";
const Q5102_ORDER: &str = "draft 26, 5.10.2: \"An assent that fills a spot, with no order shown against the acts that would dissolve the agreement, is read as a filling, **as shown**.\"";
const Q5106_NOREACH: &str = "draft 26, 5.10.6: \"No new agreement, no closing pointer, no act that would dissolve the agreement, and no fork of a known party's line reaches a filling in any way (5.12.3)\"";
const Q5106_OBL: &str = "draft 26, 5.10.6: \"What they owe toward the holder are obligations under the agreement: while they are not met, it cannot be dissolved (5.5.3).\"";
const Q5123_BACK: &str = "draft 26, 5.12.3: \"A fork of a signer's line made after the acts that meet an agreement's ending condition does not reach back: those acts stand, and the fork is that signer's, resolved in that signer's line (5.7.2).\"";
const Q5123_NOORDER: &str = "draft 26, 5.12.3: \"where nothing shows that, the agreement is **not shown** as dissolved, with the reason that a line whose act it counts forked, no order being shown.\"";
const Q5124_TWO: &str = "draft 26, 5.12.4: \"For two attempts to dissolve, it is made within the agreement under a power to resolve its Terms give (5.12.5), its `for` naming the agreement by its root (5.1.2); with no such power, the fork stands.\"";
const Q5126: &str = "draft 26, 5.12.6: \"An act signed by someone who signed none of the acts of a branch whose tip is set aside, and that rests on an act of that branch (it names it, in `terms`, `for` or `relies_on`, or was made within or for an agreement of that branch), stands\"";
const Q5126_SHOW: &str = "draft 26, 5.12.6: \"A verifier MUST show that act, and every answer resting on it, as **relied on, set aside**.\"";
const Q5141_COUNTS: &str = "draft 26, 5.14.1: \"A contest counts, as an act of the agreement that cMIPs read, only where the one in whose name it is made, its signer or the agreement its `for` names (5.1.2, 5.6.1(b)), is a known party of the agreement (§3.2), or holds a filling of one of its spots that the spot's cMIP answers **valid** (K5, its proof named, §5.10); without that cMIP, whether it counts is **unchecked**.\"";
const Q5141_ELSE: &str = "draft 26, 5.14.1: \"A contest by anyone else is shown as its signer's act, and a verifier answers **not shown** for it as an act of the agreement, naming 5.14.1.\"";
const Q5141_EITHER: &str = "draft 26, 5.14.1: \"its `terms` names that agreement's Terms, whether the agreement is dissolved or not, and it is shown either way.\"";
const Q524: &str = "draft 26, 5.2.4: \"An act whose fields reach no text is **invalid**; one whose route runs through an act the verifier does not hold is **unchecked** (§3.6).\"";
const Q525_KEY: &str = "draft 26, 5.2.5: \"Where that act is disowned by its signer's key change (Identity, rule 34), the Terms stand, and they are **unchecked** as to their words.\"";
const Q584: &str = "draft 26, 5.8.4: \"Terms that do not supply what a cMIP they name, in any socket, declares it needs (an anchoring, a keeper) are **invalid** (§4.4, case 7).\"";
const Q584_READ: &str = "draft 26, 5.8.4: \"A cMIP declares what it needs in its own published text, in the form Development gives (§2, §7), and a verifier reads it from that act; where the verifier lacks the cMIP, this rule is **unchecked** for it.\"";
const Q583_LACK: &str = "draft 26, 5.8.3: \"Where the verifier lacks the cMIP, the answer is **unchecked** (§3.6).\"";
const Q5124_RES: &str = "draft 26, 5.12.4: \"A resolve that resolves is answered **shown**, naming this rule, for what it does; one made under a power to resolve is also answered **valid** for that power's check (5.12.5).\"";
const E24: &str = "encoding 3, E24: \"Statements whose payloads have the same bytes under the keys 1 (`terms`), 2 (`kind`), 3 (`content`), 4 (`for`), 9 (`settlement`), 10 (`resolves`), 11 (`continues`) and 12 (`role`), a key absent in one being absent in the other; their `previous` and `relies_on` may differ.\"";

const D_FORK_TWO: &str = "draft 26, §3.3, **Fork**: \"two competing attempts to dissolve one agreement, each respecting all signatures and conditions, neither proven first (5.5.5)\"";
const D_CASE9: &str = "draft 26, §4.4, case 9: \"under 5.2.4: a Statement whose route reaches no text.\"";
const R_ANCH: &str = "the anchoring T is a stand-in (layers.anchorings, its `anchorings`: the point each act is anchored at), labelled so, until the anchoring task gives its form (draft 26, §7, \"How an act is anchored\"; Development, task 11)";
const R_K7D: &str = "a kind that would dissolve the agreement is the K7 stub's (`K7 dissolve`), test data: draft 26 names no such kind";
const R_NEEDS: &str = "what a cMIP declares it needs is a stand-in table (layers.stand_ins, `declared needs`), labelled so, until Development gives its form (draft 26, §7)";

const D4_OPENING: &str = "draft 26, §4: \"An act of another layer, of a type a power's sort names (§4.2), is read by these grammar rules for its `for` only (§4.3): its other fields and its form are its own layer's; made for an agreement, it counts in the agreement's name where 5.6.1(b) says so, and is that layer's act, not one of the agreement's acts (§3.1, **Agreement**).\"";
const D42_PAIR_FOR: &str = "draft 26, §4.2, `powers`: \"A power whose sort is another layer's act type is for every act of that type made for this agreement (§4, its opening; 5.1.2, 5.6.1(b)).\"";
const D561B_TYPE: &str = "draft 26, 5.6.1: \"the act's `for` names an agreement whose Terms carry their own assent, counted in their name, as a known party of them (5.1.2); those Terms were complete (5.4.1) and not dissolved when the act was made, as 5.6.4 places it (§5.5); they give a power for acts of this kind, or of this type (§4.2); and the cMIP in that power's socket (K3), applied to the acts held, answers valid\"";
const D561B_NOPOWER: &str = "draft 26, 5.6.1: \"An act of another layer made for an agreement whose Terms give no power for an act of its type counts in no name: the answer is **not valid**, naming the Terms as what it was checked under, with the reason \"these Terms give no power for an act of this type\" (§3.6)\"";
const D36_NOPOWER: &str = "draft 26, §3.6, *A task's output*: \"Where Terms give no power for an act of another layer's type made for the agreement, the answer is **not valid**, naming the Terms as what it was checked under, with the reason \"these Terms give no power for an act of this type\", and no qualifier: it rests on the Terms' own `powers` (5.6.1(b)).\"";
const D36_TASK: &str = "draft 26, §3.6, *A task's output*: \"A verifier answers it ... **valid** or **not valid** for every other check under a socket, naming that cMIP, or, where the socket is empty, the default these grammar rules give it, with the words \"by default\", and the ground the check gives\"";
const D512_LAYER: &str = "draft 26, 5.1.2: \"That is for Statements: an act of another layer is x's only under a power, and where x's Terms give none for its type it is not x's\"";
const D563_AGR: &str = "draft 26, 5.6.3: \"An act with `for` is made for the agreement its `for` names, acting through the powers its Terms give (5.1.2), and counts only as 5.6.1(b) says: in that agreement's name, as its Terms say, and so in the names of the parties whose assents those Terms carry; never in its signer's own name, and never in the name of a person.\"";
const R_K7D_NONE: &str = "no keeper is named: the act counts wherever the verifier holds it (draft 26, 5.8.2); the qualifier of a check from the Terms' own bytes is the codemeister's session's reading (a question in the build log)";
const R_LAYER: &str = "the act of another layer is a stand-in table entry (layers.stand_ins, `an act of another layer`): its `spec`, `type`, `for` and signer, held by the verifier, never bytes of that layer (encoding 3, E2: an act of another layer is not this encoding; E28: \"An act of another layer never reaches this checker\"), test data";
const R_MATCH: &str = "\"of that type\" matched as encoding 3's E28 says: the act's own `spec` and `type` against the pair, the pair's `spec` compared byte for byte with the act's `spec` field, a spec hash, a stand-in labelled so until Development names a specification by its Text act id";

// On P20 (draft 26 at 6c4d9125): the vectors owed.
const D561B_CMIP: &str = "draft 26, 5.6.1: \"Where they give a power for its type and no cMIP of such a power answers valid for it, the answer is **not valid**, naming the cMIP (§3.6)\"";
const D512_NOTX: &str = "draft 26, 5.1.2: \"That is for Statements: an act of another layer is x's only under a power, and where x's Terms give none for its type it is not x's: **not valid**, naming x's Terms, with no qualifier (5.6.1(b)).\"";
const D36_VALID_TWO: &str = "draft 26, §3.6, **Valid**, **not valid**: \"and, beyond those checks, of nothing else but an act of another layer for whose type the Terms give no power (5.6.1(b)) and an act shown after its agreement's dissolution (5.6.4).\"";
const D564_RULE: &str = "draft 26, 5.6.4: \"Where an act counts in a name through `for` only through Terms whose agreement is dissolved (5.5.3), it counts if it was made before the agreement was dissolved, and not if it was made after\"";
const D564_KNOTS: &str = "draft 26, 5.6.4: \"A verifier MUST answer from knots (§5.13), **as shown**: the act counts where acts enough for the agreement to be dissolved (5.5.3) are shown after it; it does not count where it is shown after such acts, and the answer is **not valid**, naming 5.6.4\"";
const D564_ANCH: &str = "draft 26, 5.6.4: \"for an ending by an anchoring, the act's place against the time is shown only by its own anchoring to the anchoring the Terms name (5.8.5), **as anchored**.\"";
const D564_NONE: &str = "draft 26, 5.6.4: \"Only where nothing shows their order is the act **not shown** as counting through those Terms, and nothing more.\"";
const D553_STANDS: &str = "draft 26, 5.5.3: \"A dissolution stands at the later of the acts that meet the ending condition and the ground K1 gives for the last obligation met; where the Terms name an anchoring, as anchored to it (5.5.5).\"";
const D5125_LINE: &str = "draft 26, 5.12.5: \"For a fork in one signer's line, it is in Terms that carry that signer's assent: a power to make that act for the agreement (5.6.1(b)): the resolve then stands in the line of whoever signed it, its `previous` is that signer's own, its `for` names the agreement by its root, it counts in the name of the signer whose line forked as 5.6.1(b) says, and it resolves by naming the tips.\"";
const D5125_VALID: &str = "draft 26, 5.12.5: \"Its answer about the power's check is **valid**, naming the cMIP of the power's socket (K3) it was checked under, and the signer; what the resolve then does is answered **shown**, under 5.12.4; the ending condition is not asked of it.\"";
const D561B_FALLBACK: &str = "draft 26, 5.6.1: \"Where the agreement's Terms give no power and it signs by every one of its signers (5.1.2), each of those acts counts in its signer's name as their signature of the agreement's act.\"";
const D563_FALLBACK: &str = "draft 26, 5.6.3: \"Where that agreement signs by every one of its signers (5.1.2), each of those acts counts in its signer's name as 5.6.1(b) says.\"";
const D36_MET: &str = "draft 26, §3.6, *A task's output*: \"A verifier answers it **met** or **not met** where it asks whether an obligation is met, as it answers **dissolved** or **not dissolved** of the agreement\"";
const D553_MET: &str = "draft 26, 5.5.3: \"Obligations under it are met or not met, as the body's cMIP answers (task K1).\"";
const D585_PROV_ALL: &str = "draft 26, 5.8.5: \"Terms that state an anchoring are provisional until their anchoring to it is shown: until then, a verifier answers **not shown** for them as anchored, with the reason \"not yet anchored\", and nothing counts under them; once anchored, they are read from their anchoring, and an act made while they were provisional is counted from the later of its own anchoring and theirs.\"";
const D585_NOANSWER: &str = "draft 26, 5.8.5: \"Where the reader accepts an anchoring from which the verifier holds no answer, or holds two that contradict each other, every answer that rests on it is **unchecked** (§3.6), and not **as shown**.\"";
const D585_EVERY: &str = "draft 26, 5.8.5: \"The anchoring the Terms name is the one every reader uses for that agreement's answers in time, whether a party to it or not, except for a filling (below), qualified **as anchored**\"";
const R_EVE_1: &str = "the MOR lead's answer 1 to the codemeister's six on PR 551, 2 December, to check (docs/lead/notes/2026-12-08-answers-evening-of-2-december.md): \"**An act of another layer under a power of its type, whose K3 cMIP answers no:** **not valid**, naming the cMIP (§3.6).\"";
const R_EVE_2: &str = "the MOR lead's answers 2 and 3 to the codemeister's six on PR 551, 2 December, to check (docs/lead/notes/2026-12-08-answers-evening-of-2-december.md): \"**`signature_of` where the Terms give no power of the act's type:** **not valid**, naming the Terms, the scribe writing 5.1.2's word as 5.6.1(b) has it.\" and \"**The qualifier on that \"not valid\":** none; it rests on the Terms' own `powers`.\"";
const R_EVE_6: &str = "the MOR lead's answer 6 to the codemeister's six on PR 551, 2 December, to check (docs/lead/notes/2026-12-08-answers-evening-of-2-december.md): \"**Rules with no live vector** (5.6.4; 5.12.5's resolve for a forked line; the fallback acts of 5.6.1(b)): written fresh in the small session, with `for` naming an agreement.\"";
const R_564_ORDER: &str = "the MOR lead's answer 2 to the Dubsar Suite lead's batch of 17:36, 2 December, to check (docs/lead/notes/2026-12-08-answers-evening-of-2-december.md): \"**5.6.4's \"does not count\", where the order is shown:** **not valid**, naming 5.6.4. **Not shown** only where nothing shows the order.\"";
const R_P18_3: &str = "the MOR lead's answer 3 to P18's nine, to check (docs/lead/notes/2026-11-30-answers-p15.md): \"And the fallback's acts count in each signer's name as their signature of the agreement's act (5.6.1).\"";
const R_ANCH_NONE: &str = "the anchoring T is a stand-in (layers.anchorings): here an entry that says the verifier holds no answer from it, labelled so, until the anchoring task gives its form (draft 26, §7; Development, task 11)";

// ---------------------------------------------------------------- helpers

fn nc(name: &str, tests: &'static str, decides: Vec<&'static str>, reading: &[&str], sc: &Sc, ask: &'static str, args: Vec<Hash>, stubs: Vec<Asked>, answer: Ans, also: Vec<Ans>) -> G {
    G { name: name.into(), part: "form pass", v2: None, sheet: None, status: "new", against_sheet: None, tests, decides, reading: reading.iter().map(|s| s.to_string()).collect(), choices: vec![], sc: sc.clone(), ask, args, stubs, answer, also }
}

fn st_k(terms: &Hash, kind: Value) -> P {
    P::new().set(sk::TERMS, b(terms)).set(sk::KIND, kind)
}

/// A Statement of the K7 stub kind that would dissolve the agreement.
fn dissolve(s: &mut Sc, label: &str, who: &Tid, root: &Hash) -> Hash {
    s.st(label, who, st_k(root, stub_socket(stub::K7D, Value::Null)))
}

/// A body whose K1 stub answers the obligation met (`true`) or not met.
fn k1(met: bool) -> Value {
    Value::Map(vec![(u(1), Value::Bool(met))])
}

fn ab() -> (Tid, Tid) {
    (tid("A"), tid("B"))
}

fn anchorings(s: &mut Sc, anchoring: &Hash, rows: &[(Hash, u64)]) {
    let rows: Vec<J> = rows.iter().map(|(h, t)| json!({ "act": v::hx(h), "label": s.label(h), "point": t })).collect();
    s.anchorings.push(json!({ "anchoring": v::hx(anchoring), "label": "anchoring T (test)", "stand_in": "an act's anchoring, labelled a stand-in: the point by which the Module named under the anchoring task places each act", "anchorings": rows }));
}

/// A role whose spot is the K5 stub, listing who may fill it.
fn spot(fillers: &[&Hash], takes_new: bool) -> Value {
    v::role(stub_socket(stub::K5, arr(vec![arr(fillers.iter().map(|h| b(h)).collect()), Value::Bool(takes_new)])))
}

fn power(sort: Value, signers: &[&Hash]) -> Value {
    arr(vec![sort, stub_socket(stub::K3, arr(signers.iter().map(|h| b(h)).collect()))])
}

/// The stories the sheet marks rewritten whose acts change: 69, 70 (an
/// offer with no second version, the assent naming its role), 172 (the
/// maker's act for the filler made to Terms of a new agreement).
pub fn stories() -> Vec<(usize, G)> {
    let m = tid("M");
    let uu = tid("U");
    let mut s = Sc::new();
    s.who(&m, "M");
    s.who(&uu, "U");
    let o = s.root("form pass/spot/offer O", &m, terms(vec![v::party_signer(&m.id), spot(&[&uu.id], true)]).set(tk::IN_FORCE, stub_socket(stub::K2, arr(vec![who_signer(&m.id)]))));
    s.st("form pass/spot/U's assent to O, role 1 (the proof)", &uu, v::stmt(&o, v::kind::ASSENT, None).set(sk::ROLE, u(1)));
    let c69 = nc("v2 71 (form pass): a spot filled: each filling with its proof", "5.10.2", vec![], &[], &s, "fillings", vec![o],
        vec![asked("K5", stub::K5, "who fills the spot at position 1 of O, by which proof? (parameters [[U], true])", "one filling: U, by her assent to O, which names position 1 in `role`")],
        ans("valid", "5.10.2", "as shown", "the K5 stub names U, on the strength of her assent to O, which names the role's position in `role`: one filling, its proof that assent, read from O").who(&uu.id), vec![]);
    let c70 = nc("v2 72 (form pass): whether a spot still takes new identities: its cMIP's", "5.10.2", vec![], &[], &s, "takes_new", vec![o],
        vec![asked("K2", stub::K2, "is O complete? (parameters: M's name)", "yes: the assent counted in M's name, the Terms act"), asked("K5", stub::K5, "does the spot at position 1 still take new identities? (parameters [[U], true])", "yes")],
        ans("valid", "5.10.2", "as shown", "the K5 stub answers that the spot still takes new identities, as its parameters say; O is not shown dissolved (no act that would dissolve it is held)"), vec![]);

    let mut out = vec![(69, c69), (70, c70)];
    out.extend(line_fork());
    out.extend(no_versions());
    out
}

const R_518_4: &str = "the tips are two notes of A's (Statements of the K7 stub's kind), each naming the Terms act in `previous`: written again as other acts of hers, A's later assents to her own Terms leaving the story (draft 26, §4.3: \"the signer does not assent to them again\"); the MOR lead's answer 4 to PR 518, 30 November, to check (docs/lead/notes/2026-11-30-answers-impact-sheet.md): \"As leaned: the tips written again as other acts of hers.\"";
const D572_FORK: &str = "draft 26, 5.7.2: \"Two acts by one signer within one agreement that name the same `previous` (or that both name none) are a fork (§3.3). A verifier holding both MUST answer **fork** for that signer.\"";
const D5123_TIPS: &str = "draft 26, 5.12.3: \"While a fork stands, neither tip counts, and nothing built on either tip counts: no act that follows a tip in the line, and no act that rests on a tip or on an act built on it\"";
const D5124_SIGNER: &str = "draft 26, 5.12.4: \"For a fork of one signer's line, it is an act of that line whose `previous` names the shared act, and it resolves the fork only when that signer signs it (§5.7)\"";
const D5124_SHOWN: &str = "draft 26, 5.12.4: \"A resolve that resolves is answered **shown**, naming this rule, for what it does\"";

/// A story written again beside the old case it replaces (its name, part
/// and marks kept).
#[allow(clippy::too_many_arguments)]
fn again(name: &str, part: &'static str, v2: Option<usize>, sheet: Option<&'static str>, status: &'static str, tests: &'static str, decides: Vec<&'static str>, reading: &[&str], sc: &Sc, ask: &'static str, args: Vec<Hash>, answer: Ans) -> G {
    G { name: name.into(), part, v2, sheet, status, against_sheet: None, tests, decides, reading: reading.iter().map(|s| s.to_string()).collect(), choices: vec![], sc: sc.clone(), ask, args, stubs: vec![], answer, also: vec![] }
}

/// PR 518's 4: cases 38 to 42 (v2 38 to 42), A's line forked by two notes
/// of hers, each naming her Terms act in `previous`, and resolved by her.
fn line_fork() -> Vec<(usize, G)> {
    let a = tid("A");
    let mut s = Sc::new();
    s.who(&a, "A");
    let root = s.root("v2/line/root", &a, terms(signers(&[&a])));
    let note = |p: Option<&str>| {
        let x = P::new().set(sk::TERMS, b(&root)).set(sk::KIND, stub_socket(stub::K7, Value::Null)).set(sk::PREVIOUS, previous(Some(&root)));
        match p {
            Some(c) => x.set(sk::CONTENT, txt(c)),
            None => x,
        }
    };
    let n1 = s.st_raw("v2/line/A's first note", &a, note(None));
    let n2 = s.st_raw("v2/line/A's second note, naming the same previous", &a, note(Some("the other")));
    let mut s2 = s.clone();
    s2.st_raw("v2/line/A's resolve", &a, v::stmt(&root, v::kind::RESOLVE, Some(&root)).set(sk::RESOLVES, v::sorted_set(vec![b(&n1), b(&n2)])).set(sk::CONTINUES, b(&n1)));
    let r = [R_518_4];
    vec![
        (38, again("v2 38: a fork in a signer's line: two acts that name the same previous act", "4.1", Some(38), None, "rewritten", "5.7.2", vec![D572_FORK], &r, &s, "line", vec![a.id, root],
            ans("fork", "5.7.2", "as shown", "A's two notes both name the Terms act in `previous`"))),
        (39, again("v2 39: both tips of a signer's fork stop: neither counts, and the completion does not need them", "4.1", Some(39), None, "rewritten", "5.12.3", vec![D572_FORK, D5123_TIPS], &r, &s, "completion", vec![root],
            ans("valid", "5.4.1", "as shown", "complete, by default"))),
        (40, again("v2 40: an act that is a tip of a signer's fork: not shown, it does not count", "4.1", Some(40), None, "rewritten", "5.12.3", vec![D5123_TIPS], &r, &s, "counts_in_name", vec![a.id, n1],
            ans("not shown", "5.12.3", "as shown", "it is a tip of a fork in A's line: while the fork stands, neither tip counts").who(&a.id))),
        (41, again("v2 41: a signer's fork resolved by that signer's resolve: the line goes on from the tip continued", "4.1", Some(41), None, "rewritten", "5.12.4", vec![D5124_SIGNER, D5124_SHOWN], &r, &s2, "line", vec![a.id, root],
            ans("shown", "5.12.4", "as shown", "A's resolve, signed by A, its `previous` the shared act (her Terms act), names both tips and continues her first note"))),
        (42, again("v2 42: after the resolution, the continued note counts; the Terms are complete", "4.1", Some(42), None, "rewritten", "5.4.1", vec![], &r, &s2, "completion", vec![root],
            ans("valid", "5.4.1", "as shown", "complete, by default"))),
    ]
}

/// PR 518's 3: lines 72 and 76 (cases 163 and 168) written again without
/// Terms keys 0 and 1: what were updates are Terms acts of their own.
fn no_versions() -> Vec<(usize, G)> {
    let (a, bb) = ab();
    let named = |s: &mut Sc| {
        s.who(&a, "A");
        s.who(&bb, "B");
    };
    let mut s = Sc::new();
    named(&mut s);
    let root = s.root("line 72/root, naming A and B", &a, terms(signers(&[&a, &bb])));
    s.assent("line 72/B's assent", &bb, &root, &root);
    let v2a = s.root("line 72/v2a, by A (Terms of their own, naming A and B)", &a, terms(signers(&[&a, &bb])));
    let v2b = s.root("line 72/v2b, by B (Terms of their own, naming A and B)", &bb, terms(signers(&[&a, &bb])));
    let r = s.st("line 72/A's resolve, naming v2a and v2b", &a, v::stmt(&root, v::kind::RESOLVE, None).set(sk::RESOLVES, v::sorted_set(vec![b(&v2a), b(&v2b)])).set(sk::CONTINUES, b(&v2a)));
    let c163 = again("line 72: A's resolve names two Terms acts in `resolves`, her own line not forked: not shown, nothing to resolve", "4.4", None, Some("72"), "new", "5.12.4", vec![], &[TEXT_ALONE], &s, "resolution", vec![r],
        ans("not shown", "5.12.7", "as shown", "nothing to resolve"));
    let mut s = Sc::new();
    named(&mut s);
    let y = s.root("line 76/Y, by A (A and B)", &a, terms(signers(&[&a, &bb])));
    let words = s.acts.iter().find(|m| m.label == "line 76/Y, by A (A and B)/its words").map(|m| m.id).unwrap();
    let by = s.assent("line 76/B's assent to Y", &bb, &y, &y);
    let c168 = again("line 76: B's assent names Y, whose `body` names Text act T: the assent is shown after T", "4.4", None, Some("76"), "new", "5.13.1", vec![], &["the ledger, \"Knots are knots: one reading, \\\"shown after\\\"\" (27 November, 07:38–07:49): \"Knots a cross acts by nature, and possibly cross layer.\""], &s, "order", vec![by, words],
        ans("shown", "5.13.4", "none", "B's assent names Y in `terms`, and Y names T in `body`"));
    vec![(163, c163), (168, c168)]
}

/// The new grammar vectors, rule by rule (the sheet's part B, 10.3).
pub fn cases() -> Vec<G> {
    let mut out = vec![];
    let (a, bb) = ab();
    let c = tid("C");
    let e = tid("E (no party)");
    let uu = tid("U");
    let named = |s: &mut Sc| {
        s.who(&a, "A");
        s.who(&bb, "B");
    };

    // ================================================================ 5.5.2: the ending condition
    let base = |label: &str, cond: Option<Value>, k1v: Value| {
        let mut s = Sc::new();
        named(&mut s);
        let mut t = terms(signers(&[&a, &bb]));
        if let Some(cd) = cond {
            t = t.set(tk::CONDITION, cd);
        }
        let x = s.root_body(&format!("{label}/X, by A (A and B)"), &a, t, k1v);
        s.assent(&format!("{label}/B's assent to X"), &bb, &x, &x);
        (s, x)
    };
    // the default, met
    let (mut s, x) = base("5.5.2/default", None, k1(true));
    dissolve(&mut s, "5.5.2/default/A's act that would dissolve X", &a, &x);
    dissolve(&mut s, "5.5.2/default/B's act that would dissolve X", &bb, &x);
    out.push(nc("5.5.2(e): no ending condition named; A and B, its known parties, each sign an act of a kind that would dissolve X: valid, by default", "5.5.2(e)", vec![Q552E_DEF, Q552E_ANS, Q552E_K7], &[R_K7D], &s, "ending", vec![x], vec![],
        ans("valid", "5.5.2(e)", "as shown", "met, by default: an act that would dissolve X is held in the name of each known party, A and B"), vec![]));
    let (mut s, x) = base("5.5.2/default, one lacking", None, k1(true));
    dissolve(&mut s, "5.5.2/default, one lacking/A's act that would dissolve X", &a, &x);
    out.push(nc("5.5.2(e): no ending condition named; only A signs an act that would dissolve X: not shown, by default, never not valid", "5.5.2(e)", vec![Q552E_DEF, Q552E_ANS], &[R_K7D], &s, "ending", vec![x], vec![],
        ans("not shown", "5.5.2(e)", "as shown", "not shown as met, by default: no act that would dissolve X is held in B's name; the missing act may exist"), vec![]));
    let (mut s, x) = base("5.5.2/K4 two", Some(stub_socket(stub::K4, arr(vec![u(0), u(2)]))), k1(true));
    dissolve(&mut s, "5.5.2/K4 two/A's act that would dissolve X", &a, &x);
    dissolve(&mut s, "5.5.2/K4 two/B's act that would dissolve X", &bb, &x);
    out.push(nc("5.5.2(d): the K4 stub asks two known parties; A and B sign acts that would dissolve X: valid, naming the K4 stub", "5.5.2(d)", vec![Q552_VALID], &[R_K7D], &s, "ending", vec![x],
        vec![asked("K4", stub::K4, "do these acts meet X's ending condition? (parameters [0, 2])", "valid: acts in A's and B's names")],
        ans("valid", "5.5.2(d)", "as shown", "met: the K4 stub in `condition` answers valid, its ground A's and B's acts"), vec![]));
    let (mut s, x) = base("5.5.2/K4 never", Some(stub_socket(stub::K4, arr(vec![u(1)]))), k1(true));
    dissolve(&mut s, "5.5.2/K4 never/A's act that would dissolve X", &a, &x);
    dissolve(&mut s, "5.5.2/K4 never/B's act that would dissolve X", &bb, &x);
    out.push(nc("5.5.2(c): the K4 stub answers never; A and B both sign: not valid, whoever signed, naming the K4 stub", "5.5.2(c)", vec![Q552_NOT], &[R_K7D], &s, "ending", vec![x],
        vec![asked("K4", stub::K4, "do these acts meet X's ending condition? (parameters [1])", "not valid: never")],
        ans("not valid", "5.5.2(c)", "as shown", "not met: the K4 stub in `condition` answers not valid, whoever signed; its ground: its parameters say never"), vec![]));
    let (mut s, x) = base("5.5.2/K4 not held", Some(socket(&g("an ending condition cMIP not held"), Value::Null)), k1(true));
    dissolve(&mut s, "5.5.2/K4 not held/A's act that would dissolve X", &a, &x);
    dissolve(&mut s, "5.5.2/K4 not held/B's act that would dissolve X", &bb, &x);
    out.push(nc("5.5.2(g): X names an ending condition cMIP the verifier lacks: unchecked, and so is the dissolution", "5.5.2(g)", vec![Q552G], &[R_K7D], &s, "ending", vec![x], vec![],
        ans("unchecked", "5.5.2(g)", "none", "the cMIP in `condition` (task K4) is not held"),
        vec![ans("unchecked", "5.5.2(g)", "none", "dissolved or not: rests on the ending condition, unchecked")]));

    // ================================================================ 5.5.3: dissolved or not dissolved
    let (mut s, x) = base("5.5.3/met", None, k1(true));
    dissolve(&mut s, "5.5.3/met/A's act", &a, &x);
    dissolve(&mut s, "5.5.3/met/B's act", &bb, &x);
    out.push(nc("5.5.3: the ending condition valid by default, and the K1 stub answers every obligation met: X dissolved", "5.5.3", vec![Q553_DISS, Q552E_DEF, Q36_ANSWERS], &[R_K7D], &s, "dissolved", vec![x],
        vec![asked("K1", stub::K1, "X's words: is every open obligation met? (parameters {1: true})", "met")],
        ans("dissolved", "5.5.3", "as shown", "dissolved: its ending condition answers valid, by default, and the K1 stub answers that no open obligation is not met"), vec![]));
    let (mut s, x) = base("5.5.3/not met", None, k1(false));
    dissolve(&mut s, "5.5.3/not met/A's act", &a, &x);
    dissolve(&mut s, "5.5.3/not met/B's act", &bb, &x);
    out.push(nc("5.5.3: the ending condition valid by default, the K1 stub answers an obligation not met: not dissolved", "5.5.3", vec![Q553_NOTMET, Q553_DISS], &[R_K7D], &s, "dissolved", vec![x],
        vec![asked("K1", stub::K1, "X's words: is every open obligation met? (parameters {1: false})", "not met")],
        ans("not dissolved", "5.5.3", "as shown", "an open obligation is not met"), vec![]));
    let (mut s, x) = base("5.5.3/no part", None, Value::Null);
    dissolve(&mut s, "5.5.3/no part/A's act", &a, &x);
    dissolve(&mut s, "5.5.3/no part/B's act", &bb, &x);
    out.push(nc("5.5.3: the ending condition valid by default; the K1 stub's parameters give no part about obligations: not shown", "5.5.3", vec![Q553_NOPART], &[R_K7D], &s, "dissolved", vec![x],
        vec![asked("K1", stub::K1, "X's words: any part about obligations? (parameters null)", "no such part")],
        ans("not shown", "5.5.3", "as shown", "the body gives no part about obligations"), vec![]));
    let mut s = Sc::new();
    named(&mut s);
    let w = s.words(&a, "5.5.3/K1 not held/X");
    let x = s.terms_raw("5.5.3/K1 not held/X", &a, None, terms(signers(&[&a, &bb])).set(tk::BODY, v::body(&w, socket(&g("a body cMIP not held"), Value::Null))).set(tk::PREVIOUS, previous(None)));
    s.assent("5.5.3/K1 not held/B's assent to X", &bb, &x, &x);
    dissolve(&mut s, "5.5.3/K1 not held/A's act", &a, &x);
    dissolve(&mut s, "5.5.3/K1 not held/B's act", &bb, &x);
    out.push(nc("5.5.3: the ending condition valid by default; the body's cMIP (K1) not held: whether an obligation is met is unchecked", "5.5.3", vec![Q553_UNCH], &[R_K7D], &s, "dissolved", vec![x], vec![],
        ans("unchecked", "5.5.3", "none", "the cMIP that reads X's words (task K1) is not held: whether an open obligation is met is unchecked"), vec![]));
    let (s, x) = base("5.5.3/nothing", None, k1(true));
    out.push(nc("5.5.3: no act that would dissolve X is held: not dissolved, as shown, never a proof that nothing came after", "5.5.3", vec![Q553_ABS, Q552E_ANS], &[], &s, "dissolved", vec![x], vec![],
        ans("not dissolved", "5.5.3", "as shown", "as far as the acts held show: no act that would dissolve X is held; no keeper is named"), vec![]));

    // ================================================================ 5.5.4: the closing pointer
    let pointer = |label: &str, b_assents: bool, k1v: Value| {
        let mut s = Sc::new();
        named(&mut s);
        let x = s.root_body(&format!("{label}/X, by A (A and B)"), &a, terms(signers(&[&a, &bb])), k1v);
        s.assent(&format!("{label}/B's assent to X"), &bb, &x, &x);
        let n = s.root(&format!("{label}/N, by A, its closing pointer naming X"), &a, terms(signers(&[&a, &bb])).set(tk::CLOSING_POINTER, arr(vec![b(&x)])));
        if b_assents {
            s.assent(&format!("{label}/B's assent to N"), &bb, &n, &n);
        }
        (s, x, n)
    };
    let (s, x, _n) = pointer("five 2b (form pass)", true, k1(true));
    out.push(nc("five 2b (form pass): the old agreement, closed by a pointer: A and B make N, whose closing pointer names X; N complete; X dissolved", "5.5.4", vec![Q554_DISS, Q554_SIG, Q554_COMPLETE, Q552E_DEF, Q553_DISS, Q36_ANSWERS], &[R_PRINCIPLE], &s, "dissolved", vec![x],
        vec![asked("K1", stub::K1, "X's words: is every open obligation met? (parameters {1: true})", "met")],
        ans("dissolved", "5.5.3", "as shown", "dissolved: N's closing pointer meets X's ending condition, by default (N's signatures: A's Terms act and B's assent, both X's known parties, N complete), and the K1 stub answers no open obligation not met"),
        vec![ans("valid", "5.5.4", "as shown", "X's ending condition, by default, met by N's closing pointer")]));
    let (s, x, _n) = pointer("5.5.4/not complete", false, k1(true));
    out.push(nc("5.5.4: N carries a closing pointer naming X; B has not assented to N: the pointer does not count yet; X's ending condition not shown", "5.5.4", vec![Q554_COMPLETE, Q552E_ANS], &[], &s, "ending", vec![x], vec![],
        ans("not shown", "5.5.4", "as shown", "N is not complete (no assent in B's name), so its closing pointer does not count; by default, no act in B's name that would dissolve X is held"), vec![]));
    {
        let mut s = Sc::new();
        named(&mut s);
        s.who(&c, "C");
        let x = s.root("5.5.4/two pointers/X, by A (A and B)", &a, terms(signers(&[&a, &bb])));
        s.assent("5.5.4/two pointers/B's assent to X", &bb, &x, &x);
        let w = s.root("5.5.4/two pointers/W, by A (A and C)", &a, terms(signers(&[&a, &c])));
        s.assent("5.5.4/two pointers/C's assent to W", &c, &w, &w);
        let n = s.root("5.5.4/two pointers/N, by A, its closing pointer naming X and W", &a, terms(signers(&[&a, &bb])).set(tk::CLOSING_POINTER, v::sorted_set(vec![b(&x), b(&w)])));
        s.assent("5.5.4/two pointers/B's assent to N", &bb, &n, &n);
        out.push(nc("5.5.4: N's two closing pointers, naming X and W, each read alone: N's signers, A and B, meet X's default; W's known party C signed nothing: W's ending condition not shown", "5.5.4", vec![Q554_EACH, Q552A_ALONE, Q552E_ANS], &[], &s, "ending", vec![w], vec![],
            ans("not shown", "5.5.2(e)", "as shown", "by default, no act in C's name that would dissolve W is held; the pointer to W is read alone, and N's signers are A and B"),
            vec![ans("valid", "5.5.4", "as shown", "X's ending condition, by default: N's signatures, A's Terms act and B's assent, are in the name of each of X's known parties")]));
    }

    // ================================================================ 5.5.5: two attempts to dissolve
    // X names A and B, its K4 stub asking one known party: each attempt is
    // signed by one of them alone (N1 by A, N2 by B, each its Terms' one
    // party), so no signer's own sequence orders the two (a `prev` is a
    // knot, 5.13.1).
    let one = || stub_socket(stub::K4, arr(vec![u(0), u(1)]));
    let k4one = || vec![asked("K4", stub::K4, "do these acts meet X's ending condition? (parameters [0, 1])", "valid with either attempt alone: one known party")];
    let two = |label: &str, ordered: bool, anchoring: Option<Hash>, gone: bool| {
        let mut s = Sc::new();
        named(&mut s);
        let mut tx = terms(signers(&[&a, &bb])).set(tk::CONDITION, one());
        if let Some(c) = anchoring {
            tx = tx.set(tk::ANCHORING, b(&c));
        }
        let x = s.root(&format!("{label}/X, by A (A and B), K4: one known party"), &a, tx);
        let bx = s.assent(&format!("{label}/B's assent to X"), &bb, &x, &x);
        let n1 = s.root(&format!("{label}/N1, by A alone, closing X"), &a, terms(signers(&[&a])).set(tk::CLOSING_POINTER, arr(vec![b(&x)])));
        let mut t2 = terms(signers(&[&bb])).set(tk::CLOSING_POINTER, arr(vec![b(&x)]));
        if ordered {
            t2 = t2.set(tk::RELIES_ON, arr(vec![b(&n1)]));
        }
        if gone {
            let m = s.missing(&format!("{label}/an act N2 relies on"));
            t2 = t2.set(tk::RELIES_ON, arr(vec![b(&m)]));
        }
        let n2 = s.root(&format!("{label}/N2, by B alone, closing X"), &bb, t2);
        if let Some(c) = anchoring {
            anchorings(&mut s, &c, &[(x, 10), (bx, 20), (n1, 100), (n2, 200)]);
        }
        (s, x, n1, n2)
    };
    let (s, x, n1, n2) = two("5.5.5/no order", false, None, false);
    out.push(nc("5.5.5: two attempts to dissolve X, N1 by A and N2 by B, each meeting X's condition (one known party) with the other left out, neither shown after the other: a fork", "5.5.5", vec![Q555_FORK, D_FORK_TWO], &[], &s, "ending", vec![x], k4one(),
        ans("fork", "5.5.5", "as shown", "N1 and N2 each meet X's ending condition with the other left out, and neither is shown after the other: neither dissolves X until the fork is resolved").who(&n1),
        vec![ans("fork", "5.5.5", "as shown", "the other tip").who(&n2)]));
    let (s, _x, n1, n2) = two("5.5.5/ordered", true, None, false);
    out.push(nc("5.5.5: N2, by B, names N1, by A, in `relies_on`: N2's one signature is shown after N1; N1 is the official one, N2 dissolves nothing", "5.5.5", vec![Q555_KNOTS, Q555_FIRST], &[], &s, "attempt", vec![n2], k4one(),
        ans("not shown", "5.5.5", "as shown", "N2 is shown after N1: counting only its signatures not shown after N1's acts (none), it does not meet X's ending condition; the later dissolves nothing"),
        vec![ans("shown", "5.5.5", "as shown", "N1, proven first, is the official attempt").who(&n1)]));
    let (s, _x, _n1, n2) = two("5.5.5/anchoring", false, Some(g("anchoring T")), false);
    out.push(nc("5.5.5: X names anchoring T; N1 anchored before N2: the anchoring orders them, no fork; N2 dissolves nothing", "5.5.5", vec![Q555_ANCH, Q555_FIRST, Q585_PLACE], &[R_ANCH], &s, "attempt", vec![n2], k4one(),
        ans("not shown", "5.5.5", "as anchored", "N1 is anchored to anchoring T before N2: N1 is the official attempt, and N2, the later, dissolves nothing; no fork"), vec![]));
    let (s, _x, _n1, n2) = two("5.5.5/missing", false, None, true);
    out.push(nc("5.5.5: two attempts to dissolve X; N2 names in `relies_on` an act not held, which could show N2 after N1: the order is unchecked", "5.5.5", vec![Q555_UNCH], &[], &s, "attempt", vec![n2], k4one(),
        ans("unchecked", "5.5.5", "none", "the acts that could show N2 after N1 need an act named in N2's `relies_on` and not held"), vec![]));

    // ================================================================ 5.6.1(c)
    {
        let mut s = Sc::new();
        named(&mut s);
        s.who(&c, "C");
        s.who(&uu, "U");
        let x = s.root("5.6.1(c)/X, by A (A, B, C, and a role U fills); K4: two known parties", &a, terms(vec![v::party_signer(&a.id), v::party_signer(&bb.id), v::party_signer(&c.id), spot(&[&uu.id], true)]).set(tk::CONDITION, stub_socket(stub::K4, arr(vec![u(0), u(2)]))));
        s.assent("5.6.1(c)/B's assent to X", &bb, &x, &x);
        s.assent("5.6.1(c)/C's assent to X", &c, &x, &x);
        s.st("5.6.1(c)/U's assent to X, role 3", &uu, v::stmt(&x, v::kind::ASSENT, None).set(sk::ROLE, u(3)));
        let n = s.root("5.6.1(c)/N, by A (A and B), closing X", &a, terms(signers(&[&a, &bb])).set(tk::CLOSING_POINTER, arr(vec![b(&x)])));
        s.assent("5.6.1(c)/B's assent to N", &bb, &n, &n);
        let st = vec![asked("K4", stub::K4, "do N's signatures meet X's ending condition? (parameters [0, 2])", "valid: A's and B's")];
        out.push(nc("5.6.1(c): N, signed by A and B, meets X's ending condition (two known parties): it counts in C's name, X's known party, as X's dissolution, and as nothing else", "5.6.1(c)", vec![Q561C, Q554_SIG], &[], &s, "counts_in_name", vec![c.id, n], st,
            ans("shown", "5.6.1(c)", "as shown", "N meets X's ending condition, which C signed: it counts in C's name as an act that dissolves X, as X's condition says").who(&c.id),
            vec![ans("not shown", "5.6.1(c)", "as shown", "as Terms, N counts only in its own signers' names, A's and B's; not in C's").who(&c.id)]));
        let st = vec![asked("K4", stub::K4, "do N's signatures meet X's ending condition? (parameters [0, 2])", "valid: A's and B's")];
        out.push(nc("5.6.1(c): the same: N does not count in the name of U, who fills X's spot, an unknown party", "5.6.1(c)", vec![Q561C_UNKNOWN, Q5106_NOREACH], &[], &s, "counts_in_name", vec![uu.id, n], st,
            ans("not shown", "5.6.1(c)", "as shown", "no act that would dissolve X counts in an unknown party's name; U holds a filling, and no closing pointer reaches it").who(&uu.id), vec![]));
    }

    // 5.6.4: its three cases (G's assent for A, under D) retired on P19:
    // retired/grammar-26-retired-p19.json.

    // ================================================================ 5.8.2, 5.8.3
    {
        let mut s = Sc::new();
        named(&mut s);
        let k = keeper_id("K");
        let x = s.root("5.8.2/X, by A (A and B), keeper K", &a, terms(signers(&[&a, &bb])).set(tk::KEEPER, keepers(&[k])));
        let bx = s.assent("5.8.2/B's assent to X", &bb, &x, &x);
        let n1 = s.note("5.8.2/B's note", &bb, &x, &x, &[]);
        s.keeper("K", "live", vec![vec![x, bx]]);
        out.push(nc("5.8.2: an act not at the where: keeper K, the one keeper named, does not hold B's note: not valid, by default; it is no act of the agreement", "5.8.2", vec![D582, D583_VALID], &[R_FETCH], &s, "at_the_where", vec![n1, x], vec![],
            ans("not valid", "5.8.3", "as shown", "not at the where, by default (every keeper named): K does not hold B's note, so it is no act of the agreement").not_showing(&[k]), vec![]));
        let mut s2 = s.clone();
        let n2 = s2.st_raw("5.8.2/B's other note, naming the same previous", &bb, P::new().set(sk::TERMS, b(&x)).set(sk::KIND, stub_socket(stub::K7, Value::Null)).set(sk::PREVIOUS, previous(Some(&bx))));
        s2.keeper("K", "live", vec![vec![x, bx, n2]]);
        out.push(nc("5.7.2, 5.8.2: B's two notes name his assent in `previous`; K holds one of them only: the other is no tip, and B's line makes no fork", "5.8.2", vec![Q572_KEEP, D582], &[R_FETCH], &s2, "line", vec![bb.id, x], vec![],
            ans("shown", "5.7.1", "as shown", "B's line: his assent, then his note held at K; the note K does not hold is not at the where, no act of the agreement and no tip").counted(&[k]), vec![]));
    }
    {
        let mut s = Sc::new();
        named(&mut s);
        let k1_ = keeper_id("K1");
        let k2_ = keeper_id("K2");
        let x = s.root("5.8.3/K9 lacking/X, by A (A and B), keepers K1 and K2, a K9 cMIP not held", &a, terms(signers(&[&a, &bb])).set(tk::KEEPER, keepers(&[k1_, k2_])).set(tk::KEEPERS_CMIP, socket(&g("a keepers cMIP not held"), Value::Null)));
        let bx = s.assent("5.8.3/K9 lacking/B's assent", &bb, &x, &x);
        s.keeper("K1", "live", vec![vec![x, bx]]);
        s.keeper("K2", "live", vec![vec![x]]);
        out.push(nc("5.8.3: the keepers' cMIP (key 20) is not held: whether B's assent is at enough of the keepers is unchecked", "5.8.3", vec![Q583_LACK, D583_K9], &[R_FETCH], &s, "at_the_where", vec![bx, x], vec![],
            ans("unchecked", "5.8.3", "none", "the cMIP beside the keepers (task K9) is not held"), vec![]));
        let mut s = Sc::new();
        named(&mut s);
        let x = s.root("5.8.3/unreachable/X, by A (A and B), keepers K1 and K2", &a, terms(signers(&[&a, &bb])).set(tk::KEEPER, keepers(&[k1_, k2_])));
        let bx = s.assent("5.8.3/unreachable/B's assent", &bb, &x, &x);
        s.keeper("K1", "live", vec![vec![x, bx]]);
        s.keeper("K2", "live", vec![]);
        out.push(nc("5.8.3: K2 cannot be reached, and every keeper named is needed: whether B's assent is at the where is unchecked, the acts held shown beside it", "5.8.3", vec![D583_UNREACH], &[R_FETCH], &s, "at_the_where", vec![bx, x], vec![],
            ans("unchecked", "5.8.3", "none", "K2, a keeper whose answer the act needs, cannot be reached; K1 holds B's assent; every signed act held that bears on it is shown beside the answer as evidence").counted(&[k1_]), vec![]));
    }

    // ================================================================ 5.8.4: what a cMIP declares it needs
    for (with_anchoring, label) in [(false, "no anchoring"), (true, "an anchoring")] {
        let mut s = Sc::new();
        named(&mut s);
        let cm = stub(stub::K4);
        let mut t = terms(signers(&[&a, &bb])).set(tk::CONDITION, stub_socket(stub::K4, arr(vec![u(3), u(1000)])));
        if with_anchoring {
            t = t.set(tk::ANCHORING, b(&g("anchoring T")));
        }
        let x = s.root(&format!("5.8.4/{label}/X, by A, its K4 stub declaring it needs an anchoring"), &a, t);
        s.stand_ins.push(("declared needs".into(), json!([{ "cmip": v::hx(&cm), "stub": stub::K4, "needs": ["an anchoring"], "with_parameters": "[3, t]", "stand_in": "what a cMIP declares it needs in its own published text, labelled a stand-in: the form is Development's (draft 26, §7)" }])));
        if with_anchoring {
            out.push(nc("5.8.4: X's K4 stub declares, with parameters [3, t], that it needs an anchoring; X names one: no case", "5.8.4", vec![Q584, Q584_READ], &[R_NEEDS], &s, "act", vec![x], vec![],
                ans("shown", "5.8.4", "none", "X supplies what its K4 cMIP declares it needs: an anchoring (key 9)"), vec![]));
        } else {
            out.push(nc("5.8.4: X's K4 stub declares, with parameters [3, t], that it needs an anchoring; X names none: invalid, case 7", "5.8.4", vec![Q584, Q584_READ], &[R_NEEDS], &s, "act", vec![x], vec![],
                ans("invalid", "5.8.4", "none", "X does not supply what the cMIP in `condition` declares it needs: an anchoring"), vec![]));
        }
    }

    // ================================================================ 5.8.5: provisional until anchored
    for anchored in [false, true] {
        let mut s = Sc::new();
        named(&mut s);
        let anchoring = g("anchoring T");
        let label = if anchored { "anchored" } else { "not anchored" };
        let x = s.root(&format!("5.8.5/{label}/X, by A (A and B), anchoring T"), &a, terms(signers(&[&a, &bb])).set(tk::ANCHORING, b(&anchoring)));
        let bx = s.assent(&format!("5.8.5/{label}/B's assent to X"), &bb, &x, &x);
        if anchored {
            anchorings(&mut s, &anchoring, &[(x, 10), (bx, 20)]);
            out.push(nc("5.8.5: Terms that state anchoring T, anchored to it: shown, as anchored", "5.8.5", vec![Q585_NAMES, D585_PROV], &[R_ANCH], &s, "anchored", vec![x], vec![],
                ans("shown", "5.8.5", "as anchored", "X's anchoring to anchoring T is held (point 10): X is read from its anchoring"), vec![]));
        } else {
            anchorings(&mut s, &anchoring, &[]);
            out.push(nc("5.8.5: Terms that state anchoring T, no anchoring of them held: not shown, not yet anchored; nothing counts under them", "5.8.5", vec![Q585_NOT, D585_PROV], &[R_ANCH], &s, "anchored", vec![x], vec![],
                ans("not shown", "5.8.5", "as anchored", "not yet anchored"), vec![]));
        }
    }

    // ================================================================ 5.9.2: the price
    {
        let mut s = Sc::new();
        named(&mut s);
        let unit = g("a unit's Text act (stand-in)");
        let pay = g("a payment-side cMIP (stand-in)");
        let k1p = Value::Map(vec![(u(2), arr(vec![txt("stand-in: a payment-side cMIP, until Money's socket for payments is written"), b(&pay)]))]);
        let x = s.root_body("5.9.2/X, by A (A and B), a price", &a, terms(signers(&[&a, &bb])).set(tk::AMOUNT, v::amount(&unit, 1500)), k1p);
        out.push(nc("5.9.2: Terms carrying a price, `amount` [unit, 1500], held once; K1's parameters name a payment-side cMIP, labelled a stand-in", "5.9.2", vec![Q592, Q592_ONCE, Q31_STANDIN], &[], &s, "price", vec![x], vec![],
            ans("shown", "5.9.2", "none", "the price: 1500 in the smallest part of the unit its fingerprint names, held once; how it is settled is Money's sockets', which K1's parameters stand in for, labelled so"), vec![]));
    }

    // ================================================================ 5.10.2, 5.10.6
    {
        let m = tid("M");
        let mut s = Sc::new();
        s.who(&m, "M");
        s.who(&uu, "U");
        let o = s.root("5.10.2/role 0/offer O, by M (M, and a role U may fill)", &m, terms(vec![v::party_signer(&m.id), spot(&[&uu.id], true)]));
        s.st("5.10.2/role 0/U's assent to O, role 0 (M's position)", &uu, v::stmt(&o, v::kind::ASSENT, None).set(sk::ROLE, u(0)));
        out.push(nc("5.10.2: U's assent names position 0 in `role`, a party named as a signer, not a role: the K5 cMIP's, not valid", "5.10.2", vec![D5102_FILL, D5102_ROLE], &["the MOR lead's answer 3 of 30 November, to check: \"As leaned: the K5 cMIP's, answered not valid.\""], &s, "fillings", vec![o, uu.id],
            vec![asked("K5", stub::K5, "does U's assent fill a spot of O? (it names position 0)", "not valid: position 0 names no role")],
            ans("not valid", "5.10.2", "as shown", "the K5 stub answers not valid: U's assent names position 0, a party named as a signer, no role").who(&uu.id), vec![]));
        let mut s = Sc::new();
        named(&mut s);
        s.who(&uu, "U");
        let x = s.root_body("5.10.6/X, by A (A, B, and a role U fills); K1: an obligation toward U not met", &a, terms(vec![v::party_signer(&a.id), v::party_signer(&bb.id), spot(&[&uu.id], true)]), k1(false));
        s.assent("5.10.6/B's assent to X", &bb, &x, &x);
        s.st("5.10.6/U's assent to X, role 2", &uu, v::stmt(&x, v::kind::ASSENT, None).set(sk::ROLE, u(2)));
        let n = s.root("5.10.6/N, by A (A and B), closing X", &a, terms(signers(&[&a, &bb])).set(tk::CLOSING_POINTER, arr(vec![b(&x)])));
        s.assent("5.10.6/B's assent to N", &bb, &n, &n);
        out.push(nc("5.10.6: A and B close X by a pointer, meeting its default; the K1 stub answers an obligation toward U, who fills X's spot, not met: X not dissolved", "5.10.6", vec![Q5106_OBL, Q553_NOTMET], &[], &s, "dissolved", vec![x],
            vec![asked("K1", stub::K1, "X's words: is every open obligation met? (parameters {1: false})", "not met: the obligation toward U")],
            ans("not dissolved", "5.5.3", "as shown", "an open obligation is not met: toward U, the holder of a filling"), vec![ans("valid", "5.5.4", "as shown", "X's ending condition, by default, met by N's closing pointer (A and B)")]));
        out.push(nc("5.10.6, 5.10.2: the same acts: U's filling stands; no closing pointer reaches it, and no order is shown against the acts that would dissolve X", "5.10.6", vec![Q5106_NOREACH, Q5102_ORDER], &[], &s, "fillings", vec![x, uu.id],
            vec![asked("K5", stub::K5, "who fills the spot at position 2 of X? (parameters [[U], true])", "one filling: U, by her assent to X, which names position 2 in `role`")],
            ans("valid", "5.10.2", "as shown", "U's filling, its proof her assent to X; no closing pointer reaches it").who(&uu.id), vec![]));
    }

    // ================================================================ 5.12.3: a fork after the ending
    for after in [true, false] {
        let mut s = Sc::new();
        named(&mut s);
        let label = if after { "after" } else { "no order" };
        let x = s.root(&format!("5.12.3/{label}/X, by A (A and B)"), &a, terms(signers(&[&a, &bb])));
        let bx = s.assent(&format!("5.12.3/{label}/B's assent to X"), &bb, &x, &x);
        let da = dissolve(&mut s, &format!("5.12.3/{label}/A's act that would dissolve X"), &a, &x);
        let db = dissolve(&mut s, &format!("5.12.3/{label}/B's act that would dissolve X"), &bb, &x);
        if after {
            let p = P::new().set(sk::TERMS, b(&x)).set(sk::KIND, stub_socket(stub::K7, Value::Null)).set(sk::RELIES_ON, arr(vec![b(&da)]));
            s.st_raw("5.12.3/after/B's note, naming his dissolving act", &bb, p.clone().set(sk::PREVIOUS, previous(Some(&db))));
            s.st_raw("5.12.3/after/B's other note, naming the same previous", &bb, p.set(sk::PREVIOUS, previous(Some(&db))).set(sk::CONTENT, txt("the other")));
            out.push(nc("5.12.3: A and B sign acts that would dissolve X; B's line then forks, both tips shown after those acts: the fork does not reach back; X's ending condition stays met", "5.12.3", vec![Q5123_BACK], &[R_K7D], &s, "ending", vec![x], vec![],
                ans("valid", "5.5.2(e)", "as shown", "met, by default: A's and B's acts that would dissolve X stand; B's later fork is shown after them and does not reach back"), vec![]));
        } else {
            s.st_raw("5.12.3/no order/B's note, naming his assent", &bb, P::new().set(sk::TERMS, b(&x)).set(sk::KIND, stub_socket(stub::K7, Value::Null)).set(sk::PREVIOUS, previous(Some(&bx))));
            out.push(nc("5.12.3: A and B sign acts that would dissolve X; B's act and another of his both name his assent in `previous`, nothing ordering the fork against the ending: X not shown dissolved", "5.12.3", vec![Q5123_NOORDER], &[R_K7D], &s, "dissolved", vec![x], vec![],
                ans("not shown", "5.12.3", "as shown", "a line whose act it counts forked, no order being shown"), vec![]));
        }
    }

    // ================================================================ 5.12.4, 5.12.5, 5.12.6: two attempts resolved under a power; what others relied on
    {
        let mut s = Sc::new();
        named(&mut s);
        s.who(&c, "C");
        let x = s.root("5.12.4/X, by A (A and B), K4: one known party; a power to resolve for A", &a, terms(signers(&[&a, &bb])).set(tk::CONDITION, one()).set(tk::POWERS, arr(vec![power(u(3), &[&a.id])])));
        s.assent("5.12.4/B's assent to X", &bb, &x, &x);
        let n1 = s.root("5.12.4/N1, by A alone, closing X", &a, terms(signers(&[&a])).set(tk::CLOSING_POINTER, arr(vec![b(&x)])));
        let n2 = s.root("5.12.4/N2, by B alone, closing X", &bb, terms(signers(&[&bb])).set(tk::CLOSING_POINTER, arr(vec![b(&x)])));
        let cm = s.root("5.12.6/M, by C (C alone), relying on N2", &c, terms(signers(&[&c])).set(tk::RELIES_ON, arr(vec![b(&n2)])));
        let r = s.st("5.12.4/A's resolve for X: N1 continues", &a, v::stmt(&x, v::kind::RESOLVE, None).set(sk::RESOLVES, v::sorted_set(vec![b(&n1), b(&n2)])).set(sk::CONTINUES, b(&n1)).set(sk::FOR, who_agreement(&x)));
        let k3 = || vec![asked("K3", stub::K3, "X's power of sort resolves: A's resolve", "yes: A is listed"), asked("K4", stub::K4, "do these acts meet X's ending condition? (parameters [0, 1])", "valid with either attempt alone: one known party")];
        out.push(nc("5.12.4, 5.12.5: two attempts to dissolve X resolved by a resolve made under X's power to resolve, its `for` naming X by its root: N1 continues", "5.12.4", vec![Q5124_TWO, Q5124_RES, D5125_ANS], &[], &s, "resolution", vec![r], k3(),
            ans("shown", "5.12.4", "as shown", "the resolve names both tips and continues N1, made under X's power to resolve, its `for` naming X by its root, the power read from X's own Terms: N1 counts as the attempt, N2 is set aside").who(&n1),
            vec![ans("valid", "5.12.5", "as shown", "the power's check: the K3 stub of X's power of sort resolves answers yes, A being listed")]));
        out.push(nc("5.12.6: C, who signed no act of N2's branch, made M relying on N2; N2 is set aside: M stands, relied on, set aside", "5.12.6", vec![Q5126, Q5126_SHOW], &[], &s, "act_stands", vec![cm], k3(),
            ans("shown", "5.12.6", "relied on, set aside", "M rests on N2, a tip set aside; C signed none of N2's branch: M stands, with the effect these rules gave it had N2 stood alone"), vec![]));
    }

    // ================================================================ 5.14.1: the contest
    let contest = |label: &str, who: &Tid, k5: Value, dissolved: bool| {
        let mut s = Sc::new();
        named(&mut s);
        s.who(&uu, "U");
        s.who(&e, "E");
        let x = s.root(&format!("{label}/X, by A (A, B, and a role)"), &a, terms(vec![v::party_signer(&a.id), v::party_signer(&bb.id), v::role(k5)]));
        s.assent(&format!("{label}/B's assent to X"), &bb, &x, &x);
        if who.id == uu.id {
            s.st(&format!("{label}/U's assent to X, role 2"), &uu, v::stmt(&x, v::kind::ASSENT, None).set(sk::ROLE, u(2)));
        }
        if dissolved {
            dissolve(&mut s, &format!("{label}/A's act that would dissolve X"), &a, &x);
            dissolve(&mut s, &format!("{label}/B's act that would dissolve X"), &bb, &x);
        }
        let ct = s.st(&format!("{label}/the contest"), who, v::stmt(&x, v::kind::CONTEST, None).set(sk::CONTENT, txt("a contest (test)")));
        (s, ct)
    };
    let k5u = stub_socket(stub::K5, arr(vec![arr(vec![b(&uu.id)]), Value::Bool(true)]));
    let (s, ct) = contest("v2 95 (form pass)", &bb, k5u.clone(), false);
    out.push(nc("v2 95 (form pass): a contest by a known party, within the agreement: B, a party named as a signer, contests: it counts as an act of the agreement", "5.14.1", vec![Q5141_COUNTS], &[], &s, "contest", vec![ct], vec![],
        ans("shown", "5.14.1", "as shown", "B, in whose name it is made, is a known party of X; what it does, and whom it reaches, are a cMIP's"), vec![]));
    let (s, ct) = contest("5.14.1/stranger", &e, k5u.clone(), false);
    out.push(nc("5.14.1: a contest by E, no party and no filling: shown as E's act, not shown as an act of the agreement", "5.14.1", vec![Q5141_ELSE], &[], &s, "contest", vec![ct], vec![],
        ans("not shown", "5.14.1", "as shown", "E is no known party of X and holds no filling of its spots"), vec![]));
    let (s, ct) = contest("5.14.1/filling", &uu, k5u.clone(), false);
    out.push(nc("5.14.1: a contest by U, whose filling of X's spot the K5 stub answers valid: it counts", "5.14.1", vec![Q5141_COUNTS], &[], &s, "contest", vec![ct],
        vec![asked("K5", stub::K5, "who fills the spot at position 2 of X?", "valid: U, by her assent to X, role 2")],
        ans("shown", "5.14.1", "as shown", "U holds a filling of X's spot, which the K5 stub answers valid, its proof her assent"), vec![]));
    let (s, ct) = contest("5.14.1/spot cMIP not held", &uu, socket(&g("a spot cMIP not held"), Value::Null), false);
    out.push(nc("5.14.1: a contest by U, X's spot cMIP not held: whether it counts is unchecked", "5.14.1", vec![Q5141_COUNTS], &[], &s, "contest", vec![ct], vec![],
        ans("unchecked", "5.14.1", "none", "without the spot's cMIP (task K5), whether U holds a filling is unchecked"), vec![]));
    let (s, ct) = contest("5.14.1/dissolved", &bb, k5u.clone(), true);
    out.push(nc("5.14.1: a contest by B within X after A and B dissolve it: shown either way", "5.14.1", vec![Q5141_EITHER, Q5141_COUNTS], &[R_K7D], &s, "contest", vec![ct], vec![],
        ans("shown", "5.14.1", "as shown", "its `terms` names X's Terms, dissolved or not; B is a known party of X"), vec![]));

    // ================================================================ 5.2.4, 5.2.5
    {
        let mut s = Sc::new();
        named(&mut s);
        let x = s.root("5.2.4/X, by A (A and B)", &a, terms(signers(&[&a, &bb])));
        let bx = s.assent("5.2.4/B's assent to X", &bb, &x, &x);
        let bad = s.st_raw("5.2.4/A's contest whose terms names B's assent", &a, P::new().set(sk::TERMS, b(&bx)).set(sk::KIND, u(v::kind::CONTEST)).set(sk::PREVIOUS, previous(Some(&x))));
        out.push(nc("5.2.4: a Statement whose `terms` names a Statement held (B's assent): its route reaches no text: invalid, case 9", "5.2.4", vec![Q524, D_CASE9], &[], &s, "act", vec![bad], vec![],
            ans("invalid", "5.2.4", "none", "its `terms` names B's assent, a Statement: its route reaches no text"), vec![]));
        let gone = s.missing("5.2.4/Terms not held");
        let unch = s.st_raw("5.2.4/B's contest whose terms names Terms not held", &bb, P::new().set(sk::TERMS, b(&gone)).set(sk::KIND, u(v::kind::CONTEST)).set(sk::PREVIOUS, previous(None)));
        out.push(nc("5.2.4: a Statement whose `terms` names Terms not held: its route runs through an act not held: unchecked", "5.2.4", vec![Q524], &[], &s, "act", vec![unch], vec![],
            ans("unchecked", "5.2.4", "none", "its route to a text runs through Terms the verifier does not hold"), vec![]));
        let mut s = Sc::new();
        named(&mut s);
        let x = s.root("5.2.5/X, by A, its words disowned by A's key change", &a, terms(signers(&[&a, &bb])));
        let words = s.acts.iter().find(|m| m.label.ends_with("/its words")).unwrap().id;
        s.stand_ins.push(("identity: key change".into(), json!([{ "signer": v::hx(&a.id), "disowns": [v::hx(&words)], "stand_in": "an identity's key change disowning an act (Identity, rule 34), labelled a stand-in: the identity chain is not held here" }])));
        out.push(nc("5.2.5: X's words, a Text act, disowned by A's key change (a stand-in): the Terms stand, unchecked as to their words", "5.2.5", vec![Q525_KEY], &["the key change is a stand-in table (layers.stand_ins, `identity: key change`), labelled so"], &s, "words", vec![x], vec![],
            ans("unchecked", "5.2.5", "none", "the Terms stand; their words are disowned by A's key change, so they are unchecked as to their words"), vec![]));
    }

    // ================================================================ 5.1.2: complete and not dissolved; one signing
    {
        let j = tid("J");
        let k = tid("K");
        let mut s = Sc::new();
        s.who(&a, "A");
        s.who(&j, "J");
        let x = s.root_body("5.1.2/dissolved/X, by J (J alone), a power of sort assent for J", &j, terms(signers(&[&j])).set(tk::POWERS, arr(vec![power(u(0), &[&j.id])])), k1(true));
        let dj = dissolve(&mut s, "5.1.2/dissolved/J's act that would dissolve X", &j, &x);
        let y = s.root("5.1.2/dissolved/Y, by A (A, and X as a party)", &a, terms(vec![v::party_signer(&a.id), arr(vec![u(2), b(&x)])]));
        let ja = s.st("5.1.2/dissolved/J's assent to Y for X, after X is dissolved", &j, v::stmt(&y, v::kind::ASSENT, None).set(sk::FOR, who_agreement(&x)).set(sk::RELIES_ON, arr(vec![b(&dj)])));
        out.push(nc("5.1.2: J's act for X, shown after the act that dissolves X: X's Terms are dissolved: not X's signature", "5.1.2", vec![D512_SIG, D512_OWN, Q553_DISS], &[R_K7D], &s, "signature_of", vec![ja],
            vec![asked("K1", stub::K1, "X's words: is every open obligation met? (parameters {1: true})", "met")],
            ans("not shown", "5.1.2", "as shown", "its `for` names X by its root, and X's Terms, which that root names, are dissolved: J's act that would dissolve X meets its default (J, its one known party), and the K1 stub answers no open obligation not met; J's act is shown after it"), vec![]));
        for (same, label) in [(true, "the same role"), (false, "two roles")] {
            let mut s = Sc::new();
            s.who(&a, "A");
            s.who(&j, "J");
            s.who(&k, "K");
            let x2 = s.root(&format!("5.1.2/one signing, {label}/X2, by J (J and K), no power"), &j, terms(signers(&[&j, &k])));
            s.assent(&format!("5.1.2/one signing, {label}/K's assent to X2"), &k, &x2, &x2);
            let y = s.root(&format!("5.1.2/one signing, {label}/Y, by A (A, X2 as a party, and two roles)"), &a, terms(vec![v::party_signer(&a.id), arr(vec![u(2), b(&x2)]), v::role(stub_socket(stub::K5, arr(vec![arr(vec![]), Value::Bool(true)]))), v::role(stub_socket(stub::K5, arr(vec![arr(vec![b(&j.id)]), Value::Bool(true)])))]));
            let ja = s.st(&format!("5.1.2/one signing, {label}/J's assent to Y for X2, role 2"), &j, v::stmt(&y, v::kind::ASSENT, None).set(sk::FOR, who_agreement(&x2)).set(sk::ROLE, u(2)));
            s.st(&format!("5.1.2/one signing, {label}/K's assent to Y for X2, role {}", if same { 2 } else { 3 }), &k, v::stmt(&y, v::kind::ASSENT, None).set(sk::FOR, who_agreement(&x2)).set(sk::ROLE, u(if same { 2 } else { 3 })));
            if same {
                out.push(nc("5.1.2 (E24): J's and K's assents to Y for X2 carry the same `role`: one signing; X2 has signed", "5.1.2", vec![D512_ONE, E24], &[], &s, "signature_of", vec![ja], vec![],
                    ans("shown", "5.1.2", "as shown", "the two acts are the same act but for their signer and place in line, `role` included; X2 is complete, by default (J's Terms act, K's assent)"), vec![]));
                // On P20: the fallback's acts (the lead's answer 6 on PR 551).
                out.push(nc("5.6.1(b): the fallback: X2 gives no power and signs by every one of its signers; J's assent, one of that signing, counts in J's name as J's signature of X2's act", "5.6.1(b)", vec![D561B_FALLBACK, D563_FALLBACK, D512_ONE], &[R_EVE_6, R_P18_3], &s, "counts_in_name", vec![j.id, ja], vec![],
                    ans("shown", "5.6.1(b)", "as shown", "X2's Terms give no power, and X2 has signed by every one of its signers (J's and K's assents to Y, for X2, one signing): J's assent counts in J's name as J's signature of X2's act").who(&j.id), vec![]));
            } else {
                out.push(nc("5.1.2 (E24): J's and K's assents to Y for X2 name different roles (2 and 3): not one signing; X2 has not signed", "5.1.2", vec![D512_ONE, E24], &[], &s, "signature_of", vec![ja], vec![],
                    ans("not shown", "5.1.2", "as shown", "the two acts differ in `role` (key 12): no act of K's matches J's"), vec![]));
            }
        }
    }
    // ================================================================ after P18: an act of another layer made for an agreement (stand-ins)
    {
        let gg = tid("G (no party)");
        let spec_other = g("another layer's specification (stand-in)");
        let other_layer = |s: &mut Sc, label: &str, x: &Hash, signer: &Tid, type_: u64| -> Hash {
            let id = g(&format!("another layer/{label}"));
            s.names.insert(id, format!("{label} (an act of another layer, stand-in)"));
            s.stand_ins.push(("an act of another layer".into(), json!([{
                "act": v::hx(&id), "label": s.label(&id), "held": true,
                "spec": v::hx(&spec_other), "type": type_, "for": [2, v::hx(x)], "signer": v::hx(&signer.id),
                "stand_in": "an act of another layer, made for the agreement whose root `for` names: only its `spec`, `type`, `for` and signer are given; its bytes are its own layer's, never written here",
            }])));
            id
        };
        let story = |label: &str, powers: Option<Value>| {
            let mut s = Sc::new();
            named(&mut s);
            s.who(&gg, "G");
            let mut t = terms(signers(&[&a, &bb]));
            if let Some(p) = powers {
                t = t.set(tk::POWERS, p);
            }
            let x = s.root(&format!("{label}/X, by A (A and B)"), &a, t);
            s.assent(&format!("{label}/B's assent to X"), &bb, &x, &x);
            let act = other_layer(&mut s, &format!("{label}/G's act of type 7, for X"), &x, &gg, 7);
            (s, x, act)
        };
        let pair = |t: u64| arr(vec![arr(vec![b(&spec_other), u(t)]), stub_socket(stub::K3, arr(vec![b(&gg.id)]))]);
        let k3 = || vec![asked("K3", stub::K3, "X's power whose sort is the pair (another layer's specification, type 7): G's act of type 7, for X", "yes: G is listed")];
        let (s, x, act) = story("another layer/a power of its type", Some(pair(7)));
        out.push(nc("5.6.1(b): an act of another layer, of type 7, made for X by G; X's power, its sort the pair naming that type, its K3 stub listing G: it counts in B's name, a known party whose assent X carries", "5.6.1(b)",
            vec![D4_OPENING, D42_PAIR_FOR, D561B_TYPE, D563_AGR, D36_TASK], &[R_LAYER, R_MATCH, R_K7D_NONE], &s, "counts_in_name", vec![bb.id, act], k3(),
            ans("shown", "5.6.1(b)", "as shown", "its `for` names X; X's Terms carry B's own assent, are complete, by default (A's Terms act, B's assent), and not dissolved; they give a power for acts of this type (the pair names its `spec` and type 7); and the K3 stub answers yes, G being listed").who(&bb.id),
            vec![ans("valid", "5.6.1(b)", "as shown", "the power's check: the K3 stub of X's power whose sort is the pair answers yes, G being listed").who(&x)]));
        out.push(nc("5.1.2: the same act of another layer, made for X under X's power of its type: X's", "5.1.2",
            vec![D512_SIG, D512_OWN, D512_LAYER, D4_OPENING], &[R_LAYER, R_MATCH, R_K7D_NONE], &s, "signature_of", vec![act], k3(),
            ans("shown", "5.1.2", "as shown", "its `for` names X by its root; X's Terms are complete, by default, not dissolved, and give a power for acts of this type, whose K3 stub answers yes (G listed): the act is X's, under that power").who(&x),
            vec![ans("valid", "5.1.2", "as shown", "the power's check: the K3 stub answers yes, G being listed")]));
        let (s, x, act) = story("another layer/no power", None);
        out.push(nc("5.6.1(b), §3.6: an act of another layer, of type 7, made for X, whose Terms give no power: not valid, naming X's Terms", "5.6.1(b)",
            vec![D561B_NOPOWER, D36_NOPOWER, D512_LAYER], &[R_LAYER, R_K7D_NONE], &s, "counts_in_name", vec![bb.id, act], vec![],
            ans("not valid", "5.6.1(b)", "none", "these Terms give no power for an act of this type: X's Terms, which its `for` names, carry no power; it counts in no name").who(&x), vec![]));
        let (s, x, act) = story("another layer/a power of another type", Some(pair(8)));
        out.push(nc("5.6.1(b), §3.6: an act of another layer, of type 7, made for X, whose one power's pair names type 8: not valid, naming X's Terms", "5.6.1(b)",
            vec![D561B_NOPOWER, D36_NOPOWER, D42_PAIR_FOR], &[R_LAYER, R_MATCH, R_K7D_NONE], &s, "counts_in_name", vec![bb.id, act], vec![],
            ans("not valid", "5.6.1(b)", "none", "these Terms give no power for an act of this type: X's one power's pair names type 8, not 7; it counts in no name").who(&x), vec![]));
        // On P20: the lead's answers 1 to 3 on PR 551.
        let (s, x, act) = story("another layer/no power, its signature", None);
        out.push(nc("5.1.2: an act of another layer, of type 7, made for X, whose Terms give no power: not X's; not valid, naming X's Terms, with no qualifier", "5.1.2",
            vec![D512_NOTX, D36_NOPOWER, D36_VALID_TWO], &[R_EVE_2, R_LAYER, R_K7D_NONE], &s, "signature_of", vec![act], vec![],
            ans("not valid", "5.1.2", "none", "these Terms give no power for an act of this type: X's Terms, which its `for` names, carry no power, so the act is not X's; the fallback, every signer signing, is for Statements").who(&x), vec![]));
        let pair_a = arr(vec![arr(vec![b(&spec_other), u(7)]), stub_socket(stub::K3, arr(vec![b(&a.id)]))]);
        let (s, x, act) = story("another layer/a power of its type, G not listed", Some(arr(vec![pair_a])));
        out.push(nc("5.6.1(b): an act of another layer, of type 7, made for X by G; X's one power of that type, its K3 stub listing only A, answers no: not valid, naming the cMIP", "5.6.1(b)",
            vec![D561B_CMIP, D36_TASK, D42_PAIR_FOR], &[R_EVE_1, R_LAYER, R_MATCH, R_K7D_NONE], &s, "counts_in_name", vec![bb.id, act],
            vec![asked("K3", stub::K3, "X's power whose sort is the pair (another layer's specification, type 7): G's act of type 7, for X", "no: G is not listed (the stub lists A)")],
            ans("not valid", "5.6.1(b)", "as shown", "X's Terms give a power for acts of this type, and the cMIP of that power, the K3 stub, answers no: G is not listed; no other power of this type; the answer names that cMIP, and the act counts in no name").who(&x), vec![]));
    }

    // ================================================================ 5.6.4: an act under a power whose agreement is dissolved (on P20, the lead's answer 6 on PR 551)
    // D, by A (A and B), gives a power of sort assent whose K3 stub lists G;
    // G assents to Y, C's Terms naming D as a party, `for` naming D.
    let gg = tid("G (no party)");
    let k3_564 = || vec![
        asked("K3", stub::K3, "D's power of sort assent: G's assent to Y, for D", "yes: G is listed"),
        asked("K1", stub::K1, "D's words: is every open obligation met? (parameters {1: true})", "met"),
    ];
    for order in ["after", "before", "no order"] {
        let mut s = Sc::new();
        named(&mut s);
        s.who(&c, "C");
        s.who(&gg, "G");
        let l = format!("5.6.4/{order}");
        let d = s.root_body(&format!("{l}/D, by A (A and B), a power of sort assent for G"), &a, terms(signers(&[&a, &bb])).set(tk::POWERS, arr(vec![power(u(0), &[&gg.id])])), k1(true));
        s.assent(&format!("{l}/B's assent to D"), &bb, &d, &d);
        let y = s.root(&format!("{l}/Y, by C (C, and D as a party)"), &c, terms(vec![v::party_signer(&c.id), arr(vec![u(2), b(&d)])]));
        let ga_p = |rel: Option<Value>| {
            let p = v::stmt(&y, v::kind::ASSENT, None).set(sk::FOR, who_agreement(&d));
            match rel {
                Some(r) => p.set(sk::RELIES_ON, r),
                None => p,
            }
        };
        let (ga, reason, word) = match order {
            "after" => {
                let da = dissolve(&mut s, &format!("{l}/A's act that would dissolve D"), &a, &d);
                let db = dissolve(&mut s, &format!("{l}/B's act that would dissolve D"), &bb, &d);
                let ga = s.st(&format!("{l}/G's assent to Y, for D, naming A's and B's acts that would dissolve D"), &gg, ga_p(Some(v::sorted_set(vec![b(&da), b(&db)]))));
                (ga, "G's assent is shown after A's and B's acts that would dissolve D, enough for D to be dissolved (its default ending condition met, the K1 stub answering met): made after D was dissolved, it does not count through D's Terms", "not valid")
            }
            "before" => {
                let ga = s.st(&format!("{l}/G's assent to Y, for D"), &gg, ga_p(None));
                for (who, wn) in [(&a, "A"), (&bb, "B")] {
                    s.st(&format!("{l}/{wn}'s act that would dissolve D, naming G's assent"), who, st_k(&d, stub_socket(stub::K7D, Value::Null)).set(sk::RELIES_ON, arr(vec![b(&ga)])));
                }
                (ga, "A's and B's acts that would dissolve D, enough for D to be dissolved, are both shown after G's assent: made before D was dissolved, it counts in A's name through D's Terms, under D's power of sort assent, the K3 stub answering yes", "shown")
            }
            _ => {
                let ga = s.st(&format!("{l}/G's assent to Y, for D"), &gg, ga_p(None));
                dissolve(&mut s, &format!("{l}/A's act that would dissolve D"), &a, &d);
                dissolve(&mut s, &format!("{l}/B's act that would dissolve D"), &bb, &d);
                (ga, "nothing shows the order of G's assent and A's and B's acts that would dissolve D: not shown as counting through D's Terms, and nothing more", "not shown")
            }
        };
        let decides = match order {
            "after" => vec![D564_RULE, D564_KNOTS, D36_VALID_TWO],
            "before" => vec![D564_RULE, D564_KNOTS, D561B_TYPE],
            _ => vec![D564_NONE, D564_KNOTS],
        };
        let what = match order {
            "after" => "shown after the acts that dissolve D: not valid, naming 5.6.4",
            "before" => "the acts that dissolve D shown after it: it counts",
            _ => "nothing shows the order: not shown",
        };
        out.push(nc(&format!("5.6.4: G's assent to Y, for D, under D's power of sort assent; D dissolved by A and B (default, K1 met); {what}"), "5.6.4", decides, &[R_EVE_6, R_564_ORDER, R_K7D], &s, "counts_in_name", vec![a.id, ga], k3_564(),
            ans(word, "5.6.4", "as shown", reason).who(&a.id), vec![]));
    }
    // An ending by an anchoring: D names anchoring T, its K4 stub valid from
    // point 100 as anchored; G's assent anchored at 150 (after) or 50.
    for (after, at) in [(true, 150u64), (false, 50u64)] {
        let mut s = Sc::new();
        named(&mut s);
        s.who(&c, "C");
        s.who(&gg, "G");
        let anchoring = g("anchoring T");
        let l = if after { "5.6.4/anchored after" } else { "5.6.4/anchored before" };
        let d = s.root_body(&format!("{l}/D, by A (A and B), anchoring T, K4: from point 100, a power of sort assent for G"), &a, terms(signers(&[&a, &bb])).set(tk::ANCHORING, b(&anchoring)).set(tk::CONDITION, stub_socket(stub::K4, arr(vec![u(3), u(100)]))).set(tk::POWERS, arr(vec![power(u(0), &[&gg.id])])), k1(true));
        let bd = s.assent(&format!("{l}/B's assent to D"), &bb, &d, &d);
        let y = s.root(&format!("{l}/Y, by C (C, and D as a party), anchoring T"), &c, terms(vec![v::party_signer(&c.id), arr(vec![u(2), b(&d)])]).set(tk::ANCHORING, b(&anchoring)));
        let ga = s.st(&format!("{l}/G's assent to Y, for D"), &gg, v::stmt(&y, v::kind::ASSENT, None).set(sk::FOR, who_agreement(&d)));
        anchorings(&mut s, &anchoring, &[(d, 10), (bd, 20), (y, 30), (ga, at)]);
        s.stand_ins.push(("declared needs".into(), json!([{ "cmip": v::hx(&stub(stub::K4)), "stub": stub::K4, "needs": ["an anchoring"], "with_parameters": "[3, t]", "stand_in": "what a cMIP declares it needs in its own published text, labelled a stand-in: the form is Development's (draft 26, §7)" }])));
        let stubs = vec![
            asked("K3", stub::K3, "D's power of sort assent: G's assent to Y, for D", "yes: G is listed"),
            asked("K4", stub::K4, "does D's ending condition answer valid? (parameters [3, 100])", "valid from point 100, as anchored to anchoring T"),
            asked("K1", stub::K1, "D's words: is every open obligation met? (parameters {1: true})", "met"),
        ];
        if after {
            out.push(nc("5.6.4: D ended by an anchoring (its K4 stub valid from point 100 of anchoring T); G's assent to Y, for D, anchored at 150: not valid, naming 5.6.4, as anchored", "5.6.4", vec![D564_RULE, D564_ANCH, D553_STANDS, D36_VALID_TWO], &[R_EVE_6, R_564_ORDER, R_ANCH, R_NEEDS], &s, "counts_in_name", vec![a.id, ga], stubs,
                ans("not valid", "5.6.4", "as anchored", "D's dissolution stands at point 100 of anchoring T, the ground of its ending condition (the K1 stub answering met); G's assent is anchored to T at 150: made after D was dissolved, it does not count through D's Terms").who(&a.id), vec![]));
        } else {
            out.push(nc("5.6.4: D ended by an anchoring (its K4 stub valid from point 100 of anchoring T); G's assent to Y, for D, anchored at 50: it counts, as anchored", "5.6.4", vec![D564_RULE, D564_ANCH, D553_STANDS], &[R_EVE_6, R_ANCH, R_NEEDS], &s, "counts_in_name", vec![a.id, ga], stubs,
                ans("shown", "5.6.4", "as anchored", "D's dissolution stands at point 100 of anchoring T; G's assent is anchored to T at 50: made before D was dissolved, it counts in A's name through D's Terms, under D's power of sort assent, the K3 stub answering yes").who(&a.id), vec![]));
        }
    }

    // ================================================================ 5.12.5: a resolve for a forked line, under a power (on P20, the lead's answer 6 on PR 551)
    {
        let mut s = Sc::new();
        named(&mut s);
        s.who(&gg, "G");
        let m = s.root("5.12.5/line/M, by B (B alone), a power to resolve for G", &bb, terms(signers(&[&bb])).set(tk::POWERS, arr(vec![power(u(3), &[&gg.id])])));
        let x = s.root("5.12.5/line/X, by A (A and B)", &a, terms(signers(&[&a, &bb])));
        let bx = s.assent("5.12.5/line/B's assent to X", &bb, &x, &x);
        let note = |c: &str| P::new().set(sk::TERMS, b(&x)).set(sk::KIND, stub_socket(stub::K7, Value::Null)).set(sk::PREVIOUS, previous(Some(&bx))).set(sk::CONTENT, txt(c));
        let n1 = s.st_raw("5.12.5/line/B's note", &bb, note("one"));
        let n2 = s.st_raw("5.12.5/line/B's other note, naming the same previous", &bb, note("the other"));
        let r = s.st("5.12.5/line/G's resolve of B's line, for M: B's note continues", &gg, v::stmt(&x, v::kind::RESOLVE, None).set(sk::RESOLVES, v::sorted_set(vec![b(&n1), b(&n2)])).set(sk::CONTINUES, b(&n1)).set(sk::FOR, who_agreement(&m)));
        let k3 = || vec![asked("K3", stub::K3, "M's power of sort resolves: G's resolve of B's line in X", "yes: G is listed")];
        out.push(nc("5.12.5: B's line in X forks (two notes naming his assent); G resolves it under M's power to resolve, M being B's Terms, its `for` naming M: shown, and valid for the power's check, naming its K3 cMIP and G", "5.12.5", vec![D5125_LINE, D5125_VALID, D5124_SHOWN], &[R_EVE_6], &s, "resolution", vec![r], k3(),
            ans("shown", "5.12.4", "as shown", "the resolve names both tips of B's line and continues his first note; made under M's power to resolve, M carrying B's assent (his Terms act), its `for` naming M by its root, its `previous` G's own (none: G's first act within X)").who(&n1),
            vec![ans("valid", "5.12.5", "as shown", "the power's check: the K3 stub of M's power of sort resolves answers yes, G being listed; signed by G").who(&gg.id)]));
        out.push(nc("5.12.5, 5.6.1(b): the same resolve counts in the name of B, whose line forked", "5.12.5", vec![D5125_LINE, D561B_TYPE], &[R_EVE_6], &s, "counts_in_name", vec![bb.id, r], k3(),
            ans("shown", "5.6.1(b)", "as shown", "its `for` names M, whose Terms carry B's own assent (his Terms act), complete, by default, and not dissolved; M gives a power of sort resolves, whose K3 stub answers yes, G being listed").who(&bb.id), vec![]));
    }

    // ================================================================ on P20: met and not met; provisional until anchored
    for met in [true, false] {
        let mut s = Sc::new();
        named(&mut s);
        let l = if met { "met" } else { "not met" };
        let x = s.root_body(&format!("§3.6 {l}/X, by A (A and B)"), &a, terms(signers(&[&a, &bb])), k1(met));
        s.assent(&format!("§3.6 {l}/B's assent to X"), &bb, &x, &x);
        out.push(nc(&format!("§3.6, 5.5.3: whether the obligations under X are met: the K1 stub answers {l}: {l}"), "5.5.3", vec![D36_MET, D553_MET], &[], &s, "obligation_met", vec![x, bb.id],
            vec![asked("K1", stub::K1, &format!("X's words: is every open obligation met? (parameters {{1: {met}}})"), l)],
            ans(if met { "met" } else { "not met" }, "5.5.3", "as shown", &format!("{l}, as the body's cMIP, the K1 stub, answers; X names no anchoring")), vec![]));
    }
    {
        let mut s = Sc::new();
        named(&mut s);
        let anchoring = g("anchoring T");
        let x = s.root("5.8.5/provisional/X, by A (A and B), anchoring T", &a, terms(signers(&[&a, &bb])).set(tk::ANCHORING, b(&anchoring)));
        let bx = s.assent("5.8.5/provisional/B's assent to X", &bb, &x, &x);
        anchorings(&mut s, &anchoring, &[]);
        out.push(nc("5.8.5: Terms that state anchoring T, no anchoring of them held: provisional, nothing counts under them: B's assent not shown as counting", "5.8.5", vec![D585_PROV_ALL], &[R_ANCH], &s, "assent", vec![bx], vec![],
            ans("not shown", "5.8.5", "as anchored", "not yet anchored: X states anchoring T and its anchoring to it is not shown, so nothing counts under it").who(&bb.id), vec![]));
        let mut s = Sc::new();
        named(&mut s);
        let x = s.root("5.8.5/counted from/X, by A (A and B), anchoring T", &a, terms(signers(&[&a, &bb])).set(tk::ANCHORING, b(&anchoring)));
        let bx = s.assent("5.8.5/counted from/B's assent to X, anchored before X", &bb, &x, &x);
        anchorings(&mut s, &anchoring, &[(x, 20), (bx, 10)]);
        out.push(nc("5.8.5: X states anchoring T, anchored at 20; B's assent, made while X was provisional, anchored at 10: counted from point 20, the later", "5.8.5", vec![D585_PROV_ALL, D585_EVERY], &[R_ANCH], &s, "counted_from", vec![bx], vec![],
            ans("shown", "5.8.5", "as anchored", "counted from point 20 of anchoring T: the later of its own anchoring (10) and X's (20)").who(&bb.id), vec![]));
        let mut s = Sc::new();
        named(&mut s);
        let x = s.root("5.8.5/no answer/X, by A (A and B), anchoring T", &a, terms(signers(&[&a, &bb])).set(tk::ANCHORING, b(&anchoring)));
        s.assent("5.8.5/no answer/B's assent to X", &bb, &x, &x);
        s.anchorings.push(json!({ "anchoring": v::hx(&anchoring), "label": "anchoring T (test)", "stand_in": "an act's anchoring, labelled a stand-in: here the verifier holds no answer from anchoring T", "answers_held": false, "anchorings": [] }));
        out.push(nc("5.8.5: X states anchoring T, from which the verifier holds no answer: whether X is anchored is unchecked, not as shown", "5.8.5", vec![D585_NOANSWER], &[R_ANCH_NONE], &s, "anchored", vec![x], vec![],
            ans("unchecked", "5.8.5", "none", "the verifier holds no answer from anchoring T, the anchoring X names"), vec![]));
    }
    out
}
