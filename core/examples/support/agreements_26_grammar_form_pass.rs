//! The grammar cases on the form pass: the 193 cases written on draft 26 at
//! b58e417 (commit 2cff1a12), carried to draft 26 and encoding 3 at
//! df056f6d by the marks of the impact sheet on the form pass
//! (`docs/code/impact-form-pass.md`, branch
//! `claude/agreements-impact-sheet-4czo79`, part B, section 7.2), one by one.
//!
//! In plain words: each old case has two marks, one for its story (the acts
//! held and the layers beside them) and one for its answer. A case whose
//! story and answer are both retired, or that waits for Money draft 15, is
//! not written here: it is in `retired/grammar-26-retired.json` or
//! `waiting/grammar-26-waiting.json`, copied whole, written once. Every
//! other case is written again under the present spec hash:
//!
//! - **kept** answer: the answer as it was, its words brought to draft 26's
//!   (no "disputed"; the keepers it rests on, and those that do not hold the
//!   act);
//! - **rewritten** answer: the answer given here, read from draft 26 and
//!   quoted in `decides`, never from code, never from the sheet's prediction
//!   alone (where it differs from the prediction, `form_pass.differs` says
//!   so);
//! - **rewritten** story: the question asked again, an act left out, a
//!   keeper's records turned into its fetch answer, or (cases 69, 70, 172)
//!   the acts written again ([`stories`]).
//!
//! Every quotation is checked word for word against draft 26 at df056f6d.
//! A quotation of the old case no longer found in draft 26 is moved to
//! `quoted_before` (draft 26 at b58e417), never kept in `decides`.

use super::*;

#[path = "agreements_26_grammar_new.rs"]
pub mod newcases;

// ================================================================ draft 26's sentences

const D541_DEF: &str = "draft 26, 5.4.1: \"Where they carry no `completion`, they are complete when there is an assent to them in the name of every party they name as a signer, the Terms act itself being its signer's (§4.3), and a party named as an agreement is not counted; the answer names the default, with the words \"by default\"\"";
const D541_LACK: &str = "draft 26, 5.4.1: \"where one is lacking, the Terms are **not shown** as complete, naming the default in the same way, and never **not valid**: the missing assent may exist.\"";
const D541_K2: &str = "draft 26, 5.4.1: \"Terms are **complete** when the assents their `completion` socket requires are present: the check made under its cMIP (task K2) answers valid, naming it (§3.6).\"";
const D36_DEFAULT: &str = "draft 26, §3.6, *A task's output*: \"A verifier answers it **valid** or **not valid**, naming that cMIP, or, where the socket is empty, the default these grammar rules give it, with the words \"by default\", and the ground the check gives\"";
const D36_ASSHOWN: &str = "draft 26, §3.6, *A task's output*: \"Where the check rests on the acts held, its answer is given **as shown**.\"";
const D36_LACK: &str = "draft 26, §3.6, *A task's output*: \"Where it lacks the cMIP, the answer is **unchecked**.\"";
const D36_UNCH: &str = "draft 26, §3.6: \"**Unchecked**: the verifier lacks something it needs to apply a grammar rule: a cMIP the Terms name, an act named in a field that it does not hold, or the answer of a keeper the Terms name, which cannot be reached.\"";
const D36_KEEPERS: &str = "draft 26, §3.6: \"**as shown** (meaning: as far as the acts this verifier holds show), naming how many keepers the answer rests on, and which\"";
const D36_PERANCH: &str = "draft 26, §3.6: \"or **per anchoring**, with the anchoring named (§5.8), written **per clock** where it is the clock the Terms name.\"";
const D36_INVALID: &str = "draft 26, §3.6: \"An invalid act counts for nothing, for anything: no answer of these grammar rules rests on it, and no act counts through it.\"";
const D43_FIRST: &str = "draft 26, §4.3, **An author's first act**: \"The act that publishes Terms is its signer's assent to them: it is the assent counted in that signer's name, and the signer does not assent to them again.\"";
const D531_FIRST: &str = "draft 26, 5.3.1: \"The signer of a Terms act is its first author, whether or not `authors` names them\"";
const D543: &str = "draft 26, 5.4.3: \"An assent counts in its signer's name only while the Terms it names are complete (5.4.1) and the agreement is not dissolved (5.5.3).\"";
const D545_DEF: &str = "draft 26, 5.4.5: \"A counter signature is a Statement of kind `counter_signature` whose `terms` names the Terms an assent names, and which cancels that assent, and no one else's: an assent so cancelled is not counted by 5.4.1.\"";
const D545_ONLY: &str = "draft 26, 5.4.5: \"It cancels only where it is not shown after the assents that complete the Terms (5.4.1): one shown after them comes after the completion, and cancels nothing.\"";
const D545_NOT: &str = "draft 26, 5.4.5: \"Where it cancels, the Terms are **not shown** as complete until a new assent.\"";
const D512_SIG: &str = "draft 26, 5.1.2: \"An act is signed by an agreement x when its `for` names x, by its root; its `under` names x's Terms, complete (5.4.1) and not dissolved (5.5.3), which give a power for acts of that kind; and the cMIP in that power's socket (K3), applied to the acts held, answers valid\"";
const D512_EVERY: &str = "draft 26, 5.1.2: \"Where x's Terms give no such power, x signs by every one of its signers: one act by each of them, its `for` naming x and its `under` naming x's Terms, complete (5.4.1) and not dissolved (5.5.3).\"";
const D512_ONE: &str = "draft 26, 5.1.2: \"Those acts are one signing of x where they are the same act but for their signer and their place in that signer's own line; their `previous` and `relies_on` may differ. x has signed once an act so matched is held from every one of its signers.\"";
const D561A: &str = "draft 26, 5.6.1: \"they signed it in their own name (an act made for another under a power is not made in its signer's own name: 5.6.3)\"";
const D561B: &str = "draft 26, 5.6.1: \"the act's `for` names them, or names an agreement whose Terms carry their assent (5.1.2); its `under` names Terms that carry their own assent, counted in their name, as a known party of them, and that were complete (5.4.1) and not dissolved when the act was made\"";
const D563: &str = "draft 26, 5.6.3: \"An act with no `for` is made in its signer's own name only.\"";
const D563_FOR: &str = "draft 26, 5.6.3: \"An act with `for` and `under` is made in the name its `for` names, and counts only as 5.6.1(b) says: in the name of the one its `for` names, who gave the power, and never in its signer's own name.\"";
const D551: &str = "draft 26, 5.5.1: \"Terms are never replaced. An agreement has one Terms act, and is dissolved or not dissolved (5.5.3).\"";
const D571_UNCH: &str = "draft 26, 5.7.1: \"Where `previous` names nothing the verifier holds, the act counts, and the verifier shows that signer's line as **unchecked** before it.\"";
const D571_INV: &str = "draft 26, 5.7.1: \"An act whose `previous` names, among the acts held, anything that is not an act of the same signer within the same agreement (an act of another signer, or of another agreement; a report; a payment; any record that is no Terms act and no Statement) is **invalid** (§3.6).\"";
const D572: &str = "draft 26, 5.7.2: \"Where the two acts are assents, neither counts toward the ending condition (5.5.2), nor for the completion of Terms (5.4.1), until that signer's line is resolved, by a resolve in it (§5.12).\"";
const D5124_CONT: &str = "draft 26, 5.12.4: \"The tip it names in `continues` then counts: for a line, as the next act of the line, which goes on from that branch; for two attempts to dissolve, as the attempt that counts.\"";
const D5125_FOR: &str = "draft 26, 5.12.5: \"For a fork in one signer's line, it is in Terms that carry that signer's assent: a power to make that act for the signer (5.6.1(b)): the resolve then stands in the line of whoever signed it, its `previous` is that signer's own, its `for` names the signer whose line forked, and it resolves by naming the tips.\"";
const D5125_ANS: &str = "draft 26, 5.12.5: \"Its answer about the power's check is **valid**, naming the cMIP of the power's socket (K3) it was checked under, and the signer; what the resolve then does is answered **shown**, under 5.12.4; the ending condition is not asked of it.\"";
const D5127: &str = "draft 26, 5.12.7: \"Where what it names in `resolves` are not the tips of a fork, a verifier answers **not shown** for it as a resolve, with the reason: nothing to resolve;\"";
const D5133_MISS: &str = "draft 26, 5.13.3: \"Where the acts that could show B after A need an act that is named in a field of an act held, and the verifier does not hold it, the answer is **unchecked** (§3.6): never a yes, and never a no.\"";
const D5132_EVID: &str = "draft 26, 5.13.2: \"Where the verifier cannot reach the where an act it relies on was at, that reliance is evidence beside the answer (5.8.3), and no more.\"";
const D582: &str = "draft 26, 5.8.2: \"Where the Terms name keepers, an act counts for the agreement where it is at the where they state, at as many of them as 5.8.3 asks. An act that is not there is no act of the agreement: it counts for no answer, and makes no fork (5.5.5, 5.7.2).\"";
const D583_EMPTY: &str = "draft 26, 5.8.3: \"Where that socket is empty, an act must be at every keeper named.\"";
const D583_VALID: &str = "draft 26, 5.8.3: \"Whether an act is at enough of them is answered **valid** or **not valid**, naming that cMIP or the default (§3.6); where it is not valid, the act is no act of the agreement (5.8.2), and the verifier names the keepers that do not hold it.\"";
const D583_FETCH: &str = "draft 26, 5.8.3: \"What a keeper holds, does not hold, or cannot be reached for, is the MICS's fetch answer (§2).\"";
const D583_UNREACH: &str = "draft 26, 5.8.3: \"Where a keeper whose answer an act needs cannot be reached, whether the act is at the where is **unchecked**, and every signed act the verifier holds that bears on it is shown beside that answer as evidence.\"";
const D583_K9: &str = "draft 26, 5.8.3: \"Where the Terms name several keepers, at how many of them an act must be is said by the cMIP the same Terms name beside them (task K9): a count or a set of the keepers named, never an order.\"";
const D581: &str = "draft 26, 5.8.1: \"A keeper gives no order and vouches for nothing: every verifier checks each act for itself, and knots order acts (§5.13).\"";
const D585_READER: &str = "draft 26, 5.8.5: \"A keeper or an anchoring of the reader's own choosing, or one named only by a rule the parties never signed, gives an answer only as that reader's, named so, and never the Terms' own.\"";
const D585_PROV: &str = "draft 26, 5.8.5: \"**Provisional until anchored.** Terms that state a clock are provisional until their anchoring to it is shown\"";
const D585_CLOCK: &str = "draft 26, 5.8.5: \"The clock the Terms name is the one every reader uses for that agreement's answers in time, whether a party to it or not, except for a filling (below), qualified **per clock**\"";
const D5102_FILL: &str = "draft 26, 5.10.2: \"A spot is filled, by a signer, when its K5 cMIP, applied to the acts held, names that signer on the strength of a **proof**: the acts that cMIP reads to name them; the check is answered **valid**, naming that cMIP (§3.6).\"";
const D5102_ROLE: &str = "draft 26, 5.10.2: \"an assent that fills a spot names the role's position in `role` (§4.3)\"";
const D5102_NEW: &str = "draft 26, 5.10.2: \"Whether a spot still takes new identities is its cMIP's, by the spot's conditions; a dissolved agreement's spots take none.\"";
const D5106_UNREACH: &str = "draft 26, 5.10.6: \"Where a keeper the agreement names cannot be reached, whether such a filling stands is **unchecked**, with every signed act that bears on it shown beside that answer as evidence (5.8.3), at as many keepers as 5.8.3 asks.\"";
const D5107_POWER: &str = "draft 26, 5.10.7: \"An assent that fills an unknown party's spot gives no power: a power the Terms carry is given by their known parties and counts only in their names.\"";
const D553_MET: &str = "draft 26, 5.5.3: \"Obligations under it are met or not met, as the body's cMIP answers (task K1).\"";
const D553_UNCH: &str = "draft 26, 5.5.3: \"Without that cMIP, whether an obligation is met is **unchecked**;\"";
const D6_K1: &str = "draft 26, §6, K1: \"among them, for each obligation, met or not met, with its ground, on the clock its Terms name (5.5.3, 5.10.6)\"";

const R_LEAD_7: &str = "the MOR lead's answer 7 of 30 November, to check (docs/lead/notes/2026-11-30-answers-impact-sheet.md): \"As leaned: \"valid, by default\", naming the default.\"";
const R_LEAD_8: &str = "the MOR lead's answer 8 of 30 November, to check: \"As leaned: \"shown\" (cancelled), its reason rewritten.\"";
const R_FETCH: &str = "the keeper's fetch answer is a stand-in (layers.keepers: holds, does not hold, cannot be reached), labelled so, until the MICS gives its form (draft 26, 5.8.3)";
const R_PRINCIPLE: &str = "docs/lead/principles.md: \"Nothing is ever updated, it’s new acts.\"";

// ================================================================ a new answer

/// A new answer: word, rule, qualifier, reason; the keepers it rests on and
/// those that do not hold the act, by their labels in the case.
#[derive(Clone)]
pub struct NA {
    pub word: &'static str,
    pub rule: &'static str,
    pub qual: &'static str,
    pub reason: &'static str,
    pub rested: &'static [&'static str],
    pub not_holding: &'static [&'static str],
    pub cmip: Option<&'static str>,
}

const fn na(word: &'static str, rule: &'static str, qual: &'static str, reason: &'static str) -> NA {
    NA { word, rule, qual, reason, rested: &[], not_holding: &[], cmip: None }
}

impl NA {
    const fn keepers(mut self, rested: &'static [&'static str], not_holding: &'static [&'static str]) -> NA {
        self.rested = rested;
        self.not_holding = not_holding;
        self
    }
    const fn cmip(mut self, c: &'static str) -> NA {
        self.cmip = Some(c);
        self
    }
}

/// The form pass of one old case.
pub struct Fp {
    pub story: &'static str,
    pub answer: &'static str,
    /// The sheet's rule and quoted sentence for the row.
    pub sheet_rule: &'static str,
    pub sheet_quoted: &'static str,
    pub sheet_changes: &'static str,
    pub ask: Option<&'static str>,
    pub new: Option<NA>,
    /// `Some(vec![])` clears `also`.
    pub also: Option<Vec<NA>>,
    pub decides: &'static [&'static str],
    pub reading: &'static [&'static str],
    pub differs: Option<&'static str>,
    /// Acts left out of the story, by label (each with its words).
    pub drop_acts: &'static [&'static str],
    /// Stub answers added, as (task, stub, asked, answered).
    pub stubs_add: Vec<(&'static str, &'static str, &'static str, &'static str)>,
    /// A new name, for a story written again beside a retired answer.
    pub rename: Option<&'static str>,
}

fn fp(story: &'static str, answer: &'static str, sheet_rule: &'static str, sheet_quoted: &'static str, sheet_changes: &'static str) -> Fp {
    Fp { story, answer, sheet_rule, sheet_quoted, sheet_changes, ask: None, new: None, also: None, decides: &[], reading: &[], differs: None, drop_acts: &[], stubs_add: vec![], rename: None }
}

impl Fp {
    fn ask(mut self, a: &'static str) -> Fp {
        self.ask = Some(a);
        self
    }
    fn new(mut self, a: NA) -> Fp {
        self.new = Some(a);
        self
    }
    fn also(mut self, a: Vec<NA>) -> Fp {
        self.also = Some(a);
        self
    }
    fn decides(mut self, d: &'static [&'static str]) -> Fp {
        self.decides = d;
        self
    }
    fn reading(mut self, r: &'static [&'static str]) -> Fp {
        self.reading = r;
        self
    }
    fn differs(mut self, d: &'static str) -> Fp {
        self.differs = Some(d);
        self
    }
    fn drop(mut self, d: &'static [&'static str]) -> Fp {
        self.drop_acts = d;
        self
    }
    fn rename(mut self, n: &'static str) -> Fp {
        self.rename = Some(n);
        self
    }
    fn stub(mut self, task: &'static str, stub: &'static str, asked: &'static str, answered: &'static str) -> Fp {
        self.stubs_add.push((task, stub, asked, answered));
        self
    }
}

const COMPLETE_BY_DEFAULT: &str = "complete, by default: an assent is held in the name of every party the Terms name as a signer, the Terms act being its signer's";

/// The sheet's marks for the surviving cases, and the answers given here.
/// `None`: retired or waiting (not written here).
pub fn mark(i: usize) -> Option<Fp> {
    let d = |r, q, c| fp("kept", "rewritten", r, q, c);
    let kk = |r, q| fp("kept", "kept", r, q, "stands");
    let rr = |r, q, c| fp("rewritten", "rewritten", r, q, c);
    let completion_valid = |reason: &'static str| na("valid", "5.4.1", "as shown", reason);
    Some(match i {
        0 => d("draft 26, 5.4.1", "where one is lacking, the Terms are **not shown** as complete, naming the default in the same way, and never **not valid**: the missing assent may exist.", "\"not shown as in force\" becomes \"not shown as complete, by default\"")
            .ask("completion").new(na("not shown", "5.4.1", "as shown", "not shown as complete, by default: no assent is held in B's name; the default asks one in the name of every party named as a signer, and the missing assent may exist")).decides(&[D541_DEF, D541_LACK]),
        1 => d("draft 26, 5.4.1", "Where they carry no `completion`, they are complete when there is an assent to them in the name of every party they name as a signer, the Terms act itself being its signer's (§4.3), and a party named as an agreement is not counted; the answer names the default, with the words \"by default\"", "no pin: every assent is held, so the answer becomes \"valid, by default\" for the completion (question 4)")
            .ask("completion").new(completion_valid("complete, by default: A's assent (the Terms act) and B's are held")).decides(&[D541_DEF, D36_DEFAULT, D36_ASSHOWN]).reading(&[R_LEAD_7]),
        2 => d("draft 26, 5.4.3", "An assent counts in its signer's name only while the Terms it names are complete (5.4.1) and the agreement is not dissolved (5.5.3).", "the Terms are complete with both assents held: B's assent counts, \"shown\" (no pin)")
            .new(na("shown", "5.4.3", "as shown", "B's assent counts in his name: the Terms are complete, by default (A's Terms act and B's assent), and no act held would dissolve the agreement")).decides(&[D543, D541_DEF]).reading(&[R_LEAD_7]),
        3 => kk("draft 26, 5.13.4", "An act that names another, directly or through acts that name it, came after it. A verifier MAY give that order as **shown**, from the acts alone, with no keeper and no qualifier."),
        4 => kk("draft 26, 5.13.4", "Between two acts of which neither so names the other, no order is shown from the acts alone."),
        5 => d("draft 26, 5.4.1", "Terms are **complete** when the assents their `completion` socket requires are present: the check made under its cMIP (task K2) answers valid, naming it (§3.6).", "no pin: the K2 stub's answer is the answer, \"valid\", naming it")
            .ask("completion").new(na("valid", "5.4.1", "as shown", "complete: the K2 stub in `completion` answers that the assent it requires, A's (the Terms act), is present").cmip("K2")).decides(&[D541_K2, D36_ASSHOWN]),
        6 => rr("draft 26, §3.6", "Where it lacks the cMIP, the answer is **unchecked**.", "asked as the completion (no last version): unchecked stands, the K2 cMIP lacking")
            .ask("completion").new(na("unchecked", "§3.6", "none", "the cMIP in `completion` (task K2) is not held: whether the Terms are complete is unchecked")).decides(&[D36_LACK, D541_K2]),
        10 => fp("rewritten", "retired", "what-stands-now, Agreements", "is the one word for every check, naming the cMIP it was checked under; no pin, no \"in force\".", "\"which version is in force\" has no ground; the acts can serve a completion question")
            .ask("completion").new(completion_valid("complete, by default: A's assent (the Terms act) and B's assent to it are held; the update and B's assent to it leave the story, Terms being never replaced"))
            .decides(&[D551, D541_DEF, D36_DEFAULT]).reading(&[R_LEAD_7, R_PRINCIPLE, "the answer of the old case (which version is in force) is retired, in retired/grammar-26-retired.json; its story is written again here, asked as the completion"])
            .drop(&["v2/update/v2", "v2/update/B's assent to v2"]).rename("v2 10 (form pass): the root and B's assent: complete, by default"),
        9 | 14 => rr("draft 26, 5.5.1", "Terms are never replaced. An agreement has one Terms act, and is dissolved or not dissolved (5.5.3).", "the update leaves the story; the root's completion is asked alone")
            .ask("completion").new(completion_valid("complete, by default: A's assent (the Terms act) and B's assent to it are held; the update and B's assent to it leave the story, Terms being never replaced"))
            .decides(&[D551, D541_DEF, D36_DEFAULT]).reading(&[R_LEAD_7, R_PRINCIPLE])
            .drop(if i == 9 { &["v2/update/v2", "v2/update/B's assent to v2"] } else { &["v2/never/v2", "v2/never/B's assent to v2"] }),
        32 => d("draft 26, 5.4.5", "It cancels only where it is not shown after the assents that complete the Terms (5.4.1): one shown after them comes after the completion, and cancels nothing.", "word and rule stand; its reason says \"come into force\": complete")
            .new(na("shown", "5.4.5", "as shown", "it cancels A's assent, the Terms act: it is not shown after the assents that complete the Terms (B's assent names it, and so came after it)")).decides(&[D545_DEF, D545_ONLY]),
        33 => d("draft 26, 5.4.1", "where one is lacking, the Terms are **not shown** as complete, naming the default in the same way, and never **not valid**: the missing assent may exist.", "\"in force\" becomes complete: \"not shown as complete\"")
            .ask("completion").new(na("not shown", "5.4.1", "as shown", "not shown as complete, by default: A's assent, the Terms act, is cancelled by her counter signature, which is not shown after the completing assents; until a new assent")).decides(&[D545_NOT, D545_DEF, D541_LACK]),
        34 => d("draft 26, 5.4.5", "one shown after them comes after the completion, and cancels nothing.", "\"late\" leaves: shown after the completion, it cancels nothing; word stands")
            .new(na("not shown", "5.4.5", "as shown", "it is shown after the assents that complete the Terms (it names B's assent, and B's assent and the Terms act are all the default asks): it comes after the completion, and cancels nothing")).decides(&[D545_ONLY]),
        35 => d("draft 26, 5.4.1", "Where they carry no `completion`, they are complete when there is an assent to them in the name of every party they name as a signer, the Terms act itself being its signer's (§4.3)", "no pin: the completion answers \"valid, by default\" with the assent counted (question 4)")
            .ask("completion").new(completion_valid("complete, by default: A's counter signature is shown after the completing assents and cancels nothing, so A's assent (the Terms act) and B's are counted")).decides(&[D541_DEF, D545_ONLY, D36_DEFAULT]).reading(&[R_LEAD_7]),
        36 => d("draft 26, 5.4.5", "It cancels only where it is not shown after the assents that complete the Terms", "no fork of a counter signature: not shown after the completion, it cancels: \"shown\"")
            .new(na("shown", "5.4.5", "as shown", "it cancels A's assent, the Terms act: it is not shown after the assents that complete the Terms (neither it nor B's assent names the other); a counter signature and an assent are no fork")).decides(&[D545_DEF, D545_ONLY]),
        37 => d("draft 26, 5.4.1", "where one is lacking, the Terms are **not shown** as complete", "no fork: A's assent cancelled, \"not shown as complete\"")
            .ask("completion").new(na("not shown", "5.4.1", "as shown", "not shown as complete, by default: A's assent, the Terms act, is cancelled by her counter signature, not shown after the completing assents; until a new assent")).also(vec![]).decides(&[D545_NOT, D545_ONLY, D541_LACK]),
        38 => kk("draft 26, 5.7.2", "Two acts by one signer within one agreement that name the same `previous` (or that both name none) are a fork (§3.3)."),
        39 => d("draft 26, 5.7.2", "Where the two acts are assents, neither counts toward the ending condition (5.5.2), nor for the completion of Terms (5.4.1), until that signer's line is resolved", "neither tip counts for the completion; \"pins\" leaves the reason")
            .ask("completion").new(completion_valid("complete, by default: A, the one party named as a signer, has her assent, the Terms act, which is no tip; her two later assents are the tips of a fork in her line and count for nothing while it stands, and the completion does not need them"))
            .decides(&[D541_DEF, D43_FIRST, D572]).reading(&[R_LEAD_7])
            .differs("the sheet keeps the tips out of the completion and names 5.7.2, leaving the word as it was (not shown); the completion needs only A's Terms act, which is no tip, so the text gives valid, by default"),
        40 => kk("draft 26, 5.12.3", "While a fork stands, neither tip counts, and nothing built on either tip counts"),
        41 => kk("draft 26, 5.12.4", "A fork is resolved by a Statement of kind `resolve` that names every tip in `resolves`, by the list of the tips' ids (§4.3), and one of them in `continues`."),
        42 => d("draft 26, 5.4.1", "Where they carry no `completion`, they are complete when there is an assent to them in the name of every party they name as a signer", "the continued assent counts: \"valid, by default\" (no pin)")
            .ask("completion").new(completion_valid("complete, by default: A's assent, the Terms act; her continued later assent is not needed")).decides(&[D541_DEF, D5124_CONT]).reading(&[R_LEAD_7]),
        43 => d("draft 26, 5.12.5", "For a fork in one signer's line, it is in Terms that carry that signer's assent: a power to make that act for the signer (5.6.1(b))", "no pin: D is complete with J's assent, so the resolve under D may resolve A's fork")
            .new(na("shown", "5.12.4", "as shown", "J's resolve, made for A under the power to resolve D gives (D complete, by default: A's Terms act and J's assent; A a known party of D), names both tips and continues one: A's line goes on from the tip continued"))
            .also(vec![na("valid", "5.12.5", "as shown", "the power's check: the K3 stub of D's power of sort `resolves` answers yes, J being listed").cmip("K3")])
            .decides(&[D5125_FOR, D5125_ANS, D561B, D541_DEF]).stub("K3", stub::K3, "D's power of sort resolves: J's resolve for A", "yes: J is listed"),
        44 => d("draft 26, 5.7.2", "Where the two acts are assents, neither counts toward the ending condition (5.5.2), nor for the completion of Terms (5.4.1)", "follows case 43's answer: the completion turns on the resolve, not on a pin")
            .ask("completion").new(completion_valid("complete, by default: A, Y's one party named as a signer, has her assent, the Terms act; the tips of her fork are not needed")).decides(&[D541_DEF, D43_FIRST]).reading(&[R_LEAD_7])
            .differs("the sheet ties the completion to the resolve; Y names one party, A, whose assent is the Terms act itself, so the completion needs no act of her line after it"),
        45 => kk("draft 26, 5.7.1", "Where `previous` names nothing the verifier holds, the act counts, and the verifier shows that signer's line as **unchecked** before it."),
        46 => d("draft 26, 5.4.1", "the answer names the default, with the words \"by default\"", "no pin: \"valid, by default\" where every assent is held")
            .ask("completion").new(completion_valid("complete, by default: A's assent (the Terms act) and B's assent, which counts though his line is unchecked before it")).decides(&[D541_DEF, D571_UNCH]).reading(&[R_LEAD_7]),
        47 => kk("draft 26, 5.7.1", "An act whose `previous` names, among the acts held, anything that is not an act of the same signer within the same agreement"),
        48 => d("draft 26, 5.4.1", "where one is lacking, the Terms are **not shown** as complete", "\"in force\" becomes complete: \"not shown as complete\"")
            .ask("completion").new(na("not shown", "5.4.1", "as shown", "not shown as complete, by default: no assent counts in B's name, his being invalid (5.7.1)")).decides(&[D541_LACK, D36_INVALID, D571_INV]),
        49 => d("draft 26, 5.1.2", "An act is signed by an agreement x when its `for` names x, by its root; its `under` names x's Terms, complete (5.4.1) and not dissolved (5.5.3)", "X is complete (J, its one signer): the act is X's signature, \"shown\"")
            .new(na("shown", "5.1.2", "as shown", "X's signature: its `for` names X and its `under` X's Terms, complete by default (J's Terms act) and not dissolved, which give a power of sort assent whose K3 stub answers yes (J listed)"))
            .decides(&[D512_SIG, D541_DEF]).stub("K3", stub::K3, "X's power of sort assent: J's assent to Y for X", "yes: J is listed"),
        50 => d("draft 26, 5.4.1", "Terms are **complete** when the assents their `completion` socket requires are present", "\"in force\" becomes complete: the K2 stub's answer, named")
            .ask("completion").new(na("valid", "5.4.1", "as shown", "complete: the K2 stub asks for assents counted in A's and X's names; A's is the Terms act, X's is J's assent for X under X, X's signature (5.1.2)").cmip("K2"))
            .decides(&[D541_K2, D512_SIG]).stub("K2", stub::K2, "Y's completion, asking [A, X]", "yes: an assent is counted in A's name (the Terms act) and in X's (J's assent for X, X's signature)"),
        51 => d("draft 26, 5.1.2", "Where x's Terms give no such power, x signs by every one of its signers", "word stands (no matching act of K's); the reason \"X2 is not in force\" leaves")
            .new(na("not shown", "5.1.2", "as shown", "X2 gives no power, so it signs by every one of its signers, one act of each; no matching act of K's is held")).decides(&[D512_EVERY, D512_ONE]),
        52 => d("draft 26, 5.1.2", "x has signed once an act so matched is held from every one of its signers.", "the two acts match and X2 is complete: \"shown\"")
            .new(na("shown", "5.1.2", "as shown", "X2 has signed: J's and K's acts are the same act but for their signer and place in line, and X2 is complete, by default (J's Terms act and K's assent), and not dissolved")).decides(&[D512_EVERY, D512_ONE, D541_DEF]),
        53 => d("draft 26, 5.4.1", "a party named as an agreement is not counted", "no pin: the default does not count the agreement; \"valid, by default\" where the signers' assents are held")
            .ask("completion").new(completion_valid("complete, by default: A, the one party named as a signer, has her assent, the Terms act; X3, named as an agreement, is not counted")).decides(&[D541_DEF]).reading(&[R_LEAD_7]),
        54 => kk("draft 26, 5.1.2", "Where an act's `for` names an agreement, its `under` MUST name Terms of that agreement: an act made for an agreement under any other Terms is not that agreement's signature."),
        55 => d("draft 26, 5.6.1(b)", "its `under` names Terms that carry their own assent, counted in their name, as a known party of them, and that were complete (5.4.1) and not dissolved when the act was made", "\"bound\" becomes \"counts in the name of\"; complete, not pinned")
            .ask("counts_in_name").new(na("shown", "5.6.1(b)", "as shown", "G's assent to Y for A, under D, counts in A's name: D carries A's own assent (its Terms act), is complete by default (G's assent) and not dissolved, and gives a power of sort assent whose K3 stub answers yes (G listed)"))
            .decides(&[D561B, D541_DEF]).stub("K3", stub::K3, "D's power of sort assent: G's assent to Y for A", "yes: G is listed"),
        56 => d("draft 26, 5.6.1(a)", "they signed it in their own name", "\"bound\" becomes \"counts in the name of\"; Y is not complete (no assent counted in A's name) — no pin")
            .ask("counts_in_name").new(na("shown", "5.6.1(a)", "as shown", "Y counts in B's name: he signed it in his own name (the Terms act, his assent), and Y is complete, by default: A's assent through G, under D (5.6.1(b)), and B's"))
            .decides(&[D561A, D543, D561B, D541_DEF]).stub("K3", stub::K3, "D's power of sort assent: G's assent to Y for A", "yes: G is listed")
            .differs("the sheet reads Y not complete (no assent counted in A's name); D is complete with G's assent (A signed D), so G's assent for A counts in A's name and Y is complete"),
        57 => d("draft 26, 5.6.3", "An act with no `for` and no `under` is made in its signer's own name only.", "\"bound\" becomes \"counts in the name of\"; stands otherwise")
            .ask("counts_in_name").new(na("not shown", "5.6.3", "none", "Y is B's act, with no `for` and no `under`: it counts in B's own name only, never in A's")).decides(&[D563]),
        58 => d("draft 26, 5.6.1(b)", "and that were complete (5.4.1) and not dissolved when the act was made", "\"bound\" becomes \"counts in the name of\"; complete when made, not pinned")
            .ask("counts_in_name").new(na("shown", "5.6.1(b)", "as shown", "G's assent for A, under D, counts in A's name: D was complete (A's Terms act, G's assent) and not dissolved when it was made; D2 carries `replaces` and `agreement`, retired keys, so it is not an Agreements act (encoding 3, E4), and no act changes D's Terms"))
            .decides(&[D561B, D551]).stub("K3", stub::K3, "D's power of sort assent: G's assent to Y for A", "yes: G is listed")
            .reading(&["the story keeps D2, an update of D, as it was written: its bytes carry Terms keys 0 and 1, retired, so a checker rejects it (E4) and it never reaches the grammar rules; the case is about the act made after it (a question in the build log)"]),
        59 | 108 => rr("draft 26, 5.8.2", "Where the Terms name keepers, an act counts for the agreement where it is at the where they state, at as many of them as 5.8.3 asks.", "no keeper's record: an act is at the where or not (the fetch answer); K9 answers valid or not valid; \"per keeper\" leaves; complete, as shown, naming the keepers")
            .ask("completion").new(completion_valid("complete, by default, as shown at the one keeper named: it holds A's Terms act and B's assent (its fetch answer), so both are at the where (every keeper named, by default)").keepers(if i == 59 { &["keeper K (test)"] } else { &["keeper K1 (test)"] }, &[]))
            .decides(&[D582, D583_EMPTY, D541_DEF, D36_KEEPERS]).reading(&[R_FETCH, R_LEAD_7]),
        60 => rr("draft 26, 5.8.2", "An act that is not there is no act of the agreement", "the assent not at the keeper is no act of the agreement: \"not shown as complete\", as shown, naming the keeper")
            .ask("completion").new(na("not shown", "5.4.1", "as shown", "not shown as complete, by default: K, the one keeper named, answers that it does not hold B's assent, so B's assent is not at the where and is no act of the agreement").keepers(&[], &["keeper K (test)"]))
            .also(vec![na("not valid", "5.8.3", "as shown", "B's assent at the where: not valid, by default (every keeper named); K does not hold it").keepers(&[], &["keeper K (test)"])])
            .decides(&[D582, D583_VALID, D541_LACK]).reading(&[R_FETCH]),
        61 => rr("draft 26, 5.8.3", "Where a keeper whose answer an act needs cannot be reached, whether the act is at the where is **unchecked**", "no records: the keeper cannot be reached; asked as completion, \"unchecked\"")
            .ask("completion").new(na("unchecked", "5.8.3", "none", "keeper K, the one keeper named, cannot be reached: whether the Terms act and B's assent are at the where is unchecked, and so is the completion; both acts are shown beside the answer as evidence"))
            .decides(&[D583_UNREACH, D36_UNCH]).reading(&[R_FETCH]),
        83 => kk("draft 26, 5.2.3", "An entry of `relies_on` that is not a fingerprint is not read, and does not make the Terms invalid; a verifier says of each that it left it unread."),
        85 => kk("draft 26, 5.3.1", "Terms whose `authors` name a party named by role or as an agreement, or one who is not one of their parties, are **invalid**"),
        86 => kk("draft 26, 5.2.1", "The `body`, every piece in `relies_on`, and every cMIP named anywhere in a Terms act MUST be named by fingerprint.").ask("completion"),
        87 => kk("draft 26, §3.6", "Where it lacks the cMIP, the answer is **unchecked**."),
        88 => d("draft 26, §3.6", "a cMIP the Terms name, an act named in a field that it does not hold", "asked as the completion: unchecked stands, the reason's \"in force\" leaves")
            .ask("completion").new(na("unchecked", "§3.6", "none", "whether an assent is counted in B's name rests on Terms not held: G's assent for B names them in `under`")).decides(&[D36_UNCH]),
        96 => kk("encoding 3, E25", "Where the act it names is held, opens, and is a **Text act**, nothing is found."),
        97 => kk("draft 26, 5.2.2", "Where the act `body` names is held and is not a Text act, the Terms are **invalid**: they lack what they need."),
        100 | 102 => kk("draft 26, 5.3.1", "Terms whose `authors` name a party named by role or as an agreement, or one who is not one of their parties, are **invalid**; so are Terms whose signer is not one of the parties they name as signers."),
        101 => d("draft 26, 5.3.1", "The signer of a Terms act is its first author, whether or not `authors` names them", "\"in force\" becomes complete: \"valid, by default\"")
            .ask("completion").new(completion_valid("complete, by default: B's Terms act, his assent (B is its first author though `authors` names A only), and A's assent; the later acts carry no weight for it")).decides(&[D531_FIRST, D541_DEF]).reading(&[R_LEAD_7]),
        103 | 104 | 105 => d("draft 26, 5.4.1", "Where they carry no `completion`, they are complete when there is an assent to them in the name of every party they name as a signer", "no pin: \"valid, by default\"")
            .ask("completion").new(completion_valid("complete, by default: A's Terms act (her assent) and B's assent; later acts carry no weight for it")).decides(&[D541_DEF, D36_DEFAULT]).reading(&[R_LEAD_7]),
        106 | 115 => d("draft 26, 5.4.5", "one shown after them comes after the completion, and cancels nothing.", "\"late\" leaves: shown after the completion, it cancels nothing")
            .new(na("not shown", "5.4.5", "as shown", "it is shown after the assents that complete the Terms: it comes after the completion, and cancels nothing")).decides(&[D545_ONLY]),
        107 => d("draft 26, 5.4.1", "Where they carry no `completion`, they are complete", "\"pins\" leaves: \"valid, by default\"")
            .ask("completion").new(completion_valid("complete, by default: A's Terms act and B's assent; B's counter signature is shown after them and cancels nothing")).decides(&[D541_DEF, D545_ONLY]).reading(&[R_LEAD_7]),
        109 | 178 | 187 => rr("draft 26, 5.8.3", "Where that socket is empty, an act must be at every keeper named.", "no record: B's assent is not at every keeper, so it is no act of the agreement; K9 by default \"not valid\"; \"per keeper\" leaves")
            .ask("completion").new(match i {
                109 => na("not shown", "5.4.1", "as shown", "not shown as complete, by default: every keeper named is needed (K9's socket empty); K2 answers that it holds neither the Terms act nor B's assent, so neither is at the where").keepers(&["keeper K1 (test)"], &["keeper K2 (test)"]),
                178 => na("not shown", "5.4.1", "as shown", "not shown as complete, by default: every keeper named is needed (K9's socket empty); K3 answers that it holds neither the Terms act nor B's assent, so neither is at the where").keepers(&["keeper K1 (test)", "keeper K2 (test)"], &["keeper K3 (test)"]),
                _ => na("not shown", "5.4.1", "as shown", "not shown as complete, by default: every keeper named is needed (K9's socket empty); K2 answers that it holds the Terms act and not B's assent, so B's assent is not at the where").keepers(&["keeper K1 (test)"], &["keeper K2 (test)"]),
            })
            .also(vec![match i {
                109 => na("not valid", "5.8.3", "as shown", "B's assent at the where: not valid, by default (every keeper named); K2 does not hold it").keepers(&[], &["keeper K2 (test)"]),
                178 => na("not valid", "5.8.3", "as shown", "B's assent at the where: not valid, by default (every keeper named); K3 does not hold it").keepers(&[], &["keeper K3 (test)"]),
                _ => na("not valid", "5.8.3", "as shown", "B's assent at the where: not valid, by default (every keeper named); K2 does not hold it").keepers(&[], &["keeper K2 (test)"]),
            }])
            .decides(&[D583_EMPTY, D583_VALID, D582, D541_LACK]).reading(&[R_FETCH]),
        113 => kk("draft 26, §3.1, Counter signature", "a Statement by which an earlier assent to one Terms act is cancelled: its signer's own, or one made in the same party's name (5.4.5)"),
        114 => d("draft 26, 5.4.5", "A counter signature is a Statement of kind `counter_signature` whose `terms` names the Terms an assent names, and which cancels that assent", "the old \"stand as one\" sentence is gone: each counter signature is read as 5.4.5 says")
            .new(na("shown", "5.4.5", "as shown", "each counter signature in A's name is read as 5.4.5 says: neither is shown after the assents that complete the Terms (C's completing assent names both), so each cancels A's assent, which is shown as cancelled")).decides(&[D545_DEF, D545_ONLY]).reading(&[R_LEAD_8]),
        116 => d("draft 26, 5.4.5", "one shown after them comes after the completion, and cancels nothing.", "\"late\" leaves; `in_force` becomes `completion`")
            .new(na("not shown", "5.4.5", "as shown", "it is shown after A's Terms act and B's assent, the assents the K2 stub in `completion` requires: it comes after the completion, and cancels nothing")).decides(&[D545_ONLY, D541_K2]),
        122 => d("draft 26, 5.8.5", "A keeper or an anchoring of the reader's own choosing, or one named only by a rule the parties never signed, gives an answer only as that reader's, named so, and never the Terms' own.", "\"in force\" becomes complete; the reader's anchoring gives the reader's answer only, named so")
            .ask("completion").new(completion_valid("complete, by default: A's Terms act and B's assent are held; no keeper is named"))
            .also(vec![na("valid", "5.8.5", "per anchoring", "the reader's own answer, from an anchoring of the reader's own choosing, named as the reader's, beside the Terms' answer and never in its place")])
            .decides(&[D541_DEF, D585_READER, D36_PERANCH]).reading(&[R_LEAD_7]),
        140 => d("draft 26, 5.6.1(b)", "its `under` names Terms that carry their own assent, counted in their name, as a known party of them", "\"bound\" becomes \"counts in the name of\"; \"in force\" becomes complete; the pinning acts carry no weight")
            .ask("counts_in_name").new(na("shown", "5.6.1(b)", "as shown", "the act counts in A's name: its `for` names A; its `under` names D, which carries her assent (the Terms act), is complete by default (G's assent) and was not dissolved when the act was made; D gives a power of sort assent, and its K3 stub answers yes (G listed)")).decides(&[D561B, D541_DEF]),
        141 => d("draft 26, 5.6.3", "never in its signer's own name.", "\"binds the grantor\" becomes \"counts in the name of the one its `for` names\"")
            .ask("counts_in_name").new(na("not shown", "5.6.3", "none", "made for A under a power, the act counts in the name of the one its `for` names, A, and never in its signer's own name, G's")).decides(&[D563_FOR]),
        147 | 148 | 174 => rr("draft 26, 5.8.2", "Where the Terms name keepers, an act counts for the agreement where it is at the where they state", "no keeper's record: an act is at the where or not (the fetch answer); K9 answers valid or not valid; \"per keeper\" leaves; complete, as shown, naming the keepers")
            .ask("completion").new(match i {
                147 => completion_valid("complete, by default, as shown at the one keeper named: K holds A's Terms act and B's assent; R, a relay the Terms do not name, gives no order for the agreement: its order is evidence the reader may show, labelled as the reader's").keepers(&["keeper K (test)"], &[]),
                148 => completion_valid("complete, by default, as shown at the two keepers named: K and M each hold A's Terms act and B's assent (every keeper named, by default)").keepers(&["keeper K (test)", "keeper M (test)"], &[]),
                _ => completion_valid("complete, by default, as shown at the two keepers named: K1 and K2 each hold A's Terms act and B's assent; a keeper gives no order, so the order of the notes X and Y is no keeper's to give, and this answer does not rest on it").keepers(&["keeper K1 (test)", "keeper K2 (test)"], &[]),
            })
            .decides(if i == 147 { &[D582, D583_EMPTY, D541_DEF, D585_READER] } else { &[D582, D583_EMPTY, D541_DEF, D581] }).reading(&[R_FETCH, R_LEAD_7]),
        156 | 157 => rr("draft 26, §6, K1", "among them, for each obligation, met or not met, with its ground, on the clock its Terms name (5.5.3, 5.10.6)", "\"still applies\" becomes K1's \"met or not met\", answered valid or not valid, per clock; the keeper's records leave")
            .ask("obligation_met").new(if i == 156 {
                na("valid", "5.5.3", "per clock", "the K1 stub of v1's body answers that the obligation toward C is met, on clock T, from the anchorings of v1 and of her assent (the stand-in clock's table)").cmip("K1")
            } else {
                na("not valid", "5.5.3", "per clock", "the K1 stub of v1's body answers that the obligation toward C is not met, on clock T: an open obligation not met, so the agreement cannot be dissolved (5.5.3)").cmip("K1")
            })
            .decides(&[D553_MET, D6_K1, D585_CLOCK, D585_PROV, D36_DEFAULT])
            .reading(&[R_FETCH, "the clock's table is a stand-in (layers.clocks): an anchoring of v1 to clock T is added to it, so v1 is not provisional (5.8.5); a question in the build log"]),
        158 => rr("draft 26, 5.5.3", "Without that cMIP, whether an obligation is met is **unchecked**;", "unchecked stands for an obligation (5.5.3); the rule named changes")
            .ask("obligation_met").new(na("unchecked", "5.5.3", "none", "the cMIP that reads v1's words (task K1) is not held: whether the obligation toward C is met is unchecked")).decides(&[D553_UNCH, D36_LACK]).reading(&[R_FETCH]),
        160 => rr("draft 26, 5.7.2", "Two acts by one signer within one agreement that name the same `previous` (or that both name none) are a fork (§3.3).", "no records; B's two notes fork his line, and the completion (A's and B's assents) stands: \"valid, by default\"")
            .ask("completion").new(completion_valid("complete, by default, as shown at the one keeper named: K holds A's Terms act and B's assent; B's two later notes fork his line, and the completion needs neither").keepers(&["keeper K (test)"], &[]))
            .decides(&[D541_DEF, D582, D583_EMPTY]).reading(&[R_FETCH, R_LEAD_7]),
        161 => fp("rewritten", "kept", "draft 26, 5.7.2", "A verifier holding both MUST answer **fork** for that signer.", "no records; fork stands").reading(&[R_FETCH]),
        162 | 163 => d("draft 26, 5.12.7", "Where what it names in `resolves` are not the tips of a fork, a verifier answers **not shown** for it as a resolve, with the reason: nothing to resolve;", "the rule named is 5.12.7, and \"resolving update\" becomes \"resolve\"")
            .reading(if i == 163 { &["the story keeps v2a and v2b, updates, as written: their bytes carry Terms keys 0 and 1, retired, so a checker rejects them (E4); what the resolve names are no tips of a fork either way (a question in the build log)"] } else { &[] })
            .new(na("not shown", "5.12.7", "as shown", if i == 162 { "not shown as a resolve: what it names in `resolves` is no tip of a fork in its signer's line: nothing to resolve" } else { "not shown as a resolve: A's line holds no fork, and what it names in `resolves` are not the tips of a fork: nothing to resolve" })).decides(&[D5127]),
        165 => d("draft 26, 5.13.3", "Where the acts that could show B after A need an act that is named in a field of an act held, and the verifier does not hold it, the answer is **unchecked** (§3.6): never a yes, and never a no.", "unchecked stands; the rule named is 5.13.3's missing act")
            .new(na("unchecked", "5.13.3", "none", "whether what it names in `resolves` are the tips of a fork in A's line needs the act not held: it might be an act of A's naming the same `previous`")).decides(&[D5133_MISS]),
        168 => kk("draft 26, 5.13.4", "An act that names another, directly or through acts that name it, came after it.").reading(&["the story keeps v2, an update, as written: its bytes carry Terms keys 0 and 1, retired, so a checker rejects it (E4); it is still an act whose fields are knots (5.13.1), and the order stands (a question in the build log)"]),
        169 => kk("draft 26, 5.13.1", "the layer below's `prev` and `refs`"),
        170 => rr("draft 26, 5.8.5", "A keeper or an anchoring of the reader's own choosing", "no records: complete, as shown, naming K; the reader's anchoring X is the reader's answer, named so")
            .ask("completion").new(completion_valid("complete, by default, as shown at the one keeper named: K holds A's Terms act and B's assent").keepers(&["keeper K (test)"], &[]))
            .also(vec![na("not shown", "5.8.5", "per anchoring", "the reader's own answer, from anchoring X, of the reader's own choosing, named as the reader's, beside the Terms' answer: X shows neither act")])
            .decides(&[D582, D541_DEF, D585_READER, D36_PERANCH]).reading(&[R_FETCH, R_LEAD_7]),
        181 => rr("draft 26, 5.8.3", "Where a keeper whose answer an act needs cannot be reached", "no records: a dead keeper cannot be reached; \"in force\" becomes \"unchecked\", the held acts shown beside it as evidence")
            .ask("completion").new(completion_valid("the new first act's agreement is complete, by default, as shown at its one keeper, K2, which holds A's Terms act and B's assent; its `relies_on` names the old agreement's root, whose keeper K1 cannot be reached: that reliance is evidence beside the answer, and no more").keepers(&["keeper K2 (test)"], &[]))
            .decides(&[D541_DEF, D582, D5132_EVID]).reading(&[R_FETCH, R_LEAD_7])
            .differs("the sheet gives unchecked (the dead keeper cannot be reached); the question is the new agreement's, whose keeper K2 answers, and draft 26 makes the unreachable where of an act relied on evidence beside the answer (5.13.2), not an unchecked answer"),
        183 | 184 => rr("draft 26, 5.8.3", "Where a keeper whose answer an act needs cannot be reached, whether the act is at the where is **unchecked**", "no records: a dead keeper cannot be reached; unchecked, the held acts shown beside it as evidence; \"per keeper\" leaves")
            .ask("completion").new(na("unchecked", "5.8.3", "none", if i == 183 { "K, the one keeper named, cannot be reached: whether the Terms act and B's assent are at the where is unchecked, and so is the completion; every signed act held that bears on them (A's Terms act, B's assent) is shown beside the answer as evidence" } else { "K, the one keeper named, cannot be reached: whether the Terms act and B's assent are at the where is unchecked, and so is the completion; the acts held are shown beside the answer as evidence" }))
            .decides(&[D583_UNREACH, D36_UNCH]).reading(&[R_FETCH]),
        185 | 186 => rr("draft 26, 5.10.6", "Where a keeper the agreement names cannot be reached, whether such a filling stands is **unchecked**", "\"shown\" becomes \"unchecked\", every signed act shown beside it; no records")
            .new(na("unchecked", "5.10.6", "none", if i == 185 { "K, the keeper the offer names, cannot be reached: whether U's filling stands is unchecked; the K5 stub names U by her assent, and that assent and the offer are shown beside the answer as evidence" } else { "K, the keeper the offer names, cannot be reached: whether U's filling stands is unchecked; her assent and the offer are shown beside the answer as evidence" }))
            .decides(&[D5106_UNREACH, D583_UNREACH]).reading(&[R_FETCH]),
        188 => rr("draft 26, 5.8.3", "Where a keeper whose answer an act needs cannot be reached, whether the act is at the where is **unchecked**", "unchecked stands; \"per keeper\" leaves")
            .ask("completion").new(na("unchecked", "5.8.3", "none", "every keeper named is needed (K9's socket empty); K2 cannot be reached, so whether the Terms act and B's assent are at the where is unchecked, and so is the completion; K1 holds both").keepers(&["keeper K1 (test)"], &[]))
            .decides(&[D583_UNREACH, D583_EMPTY]).reading(&[R_FETCH]),
        189 | 190 => rr("draft 26, §6, K9", "yes or no: whether the act is at enough of them, a count or a set, never an order (5.8.3)", "no records; K9's stub answers \"valid\", named; the socket has no key yet (item 15)")
            .ask("completion").new(if i == 189 {
                completion_valid("complete, by default: A's Terms act and B's assent are at the where, the K9 stub (any one of the two keepers) answering valid for each, K1 holding them").keepers(&["keeper K1 (test)"], &["keeper K2 (test)"])
            } else {
                completion_valid("complete, by default: A's Terms act and B's assent are at the where, the K9 stub (any one of the two keepers) answering valid for each, K2 holding them").keepers(&["keeper K2 (test)"], &["keeper K1 (test)"])
            })
            .also(vec![na("valid", "5.8.3", "as shown", "B's assent at the where: the K9 stub answers valid (one of the two keepers holds it)").cmip("K9")])
            .decides(&[D583_K9, D583_VALID, D541_DEF]).reading(&[R_FETCH, R_LEAD_7, "the keepers' socket is written under key 20, as encoding 3 at df056f6d gives it"]),
        191 => d("draft 26, 5.4.1", "the Terms act itself being its signer's (§4.3)", "\"in force\" becomes \"valid, by default\"")
            .ask("completion").new(completion_valid(COMPLETE_BY_DEFAULT)).decides(&[D541_DEF, D43_FIRST]).reading(&[R_LEAD_7]),
        192 => d("draft 26, 5.4.3", "An assent counts in its signer's name only while the Terms it names are complete (5.4.1) and the agreement is not dissolved (5.5.3).", "\"in force\" becomes complete: the reason's \"in force\" leaves; \"shown\" stands")
            .new(na("shown", "5.4.3", "as shown", "the Terms act is the assent counted in A's name, and the Terms are complete, by default")).decides(&[D43_FIRST, D543]),
        // Stories written again: their acts change ([`stories`]).
        69 => rr("draft 26, 5.10.2", "A spot is filled, by a signer, when its K5 cMIP, applied to the acts held, names that signer on the strength of a **proof**", "O v2 leaves (no versions); the filling and its proof stand")
            .decides(&[D5102_FILL, D5102_ROLE]).reading(&["the story written again: O has no second version; U's assent names the role's position in `role` (Statement key 12), as 5.10.2 asks; the K5 stub's answer \"one filling\" is the check answered valid"]),
        70 => rr("draft 26, §3.6, A task's output", "A verifier answers it **valid** or **not valid**, naming that cMIP, or, where the socket is empty, the default these grammar rules give it, with the words \"by default\"", "\"yes (the task's output)\" becomes \"valid\", naming K5; \"from the version in force\" leaves")
            .decides(&[D36_DEFAULT, D5102_NEW]).reading(&["the story written again: O has no second version"]),
        172 => fp("rewritten", "kept", "draft 26, 5.10.7", "a power the Terms carry is given by their known parties and counts only in their names.", "O v2 leaves (no versions): M's act for U is made to Terms of a new agreement; the answer stands")
            .ask("counts_in_name").decides(&[D561B, D5107_POWER]).reading(&["the story written again: M's act for U is an assent, under O, to N, Terms of a new agreement naming M and U, in place of O's second version"]),
        _ => return None,
    })
}

const ASK_RENAME: &[(&str, &str)] = &[("in_force", "completion"), ("bound", "counts_in_name"), ("still_applies", "obligation_met"), ("last_version", "completion")];

fn kname(case: &J, label: &str) -> J {
    for k in case["layers"]["keepers"].as_array().unwrap() {
        if k["label"] == label {
            return json!({ "keeper": k["keeper"], "label": label });
        }
    }
    panic!("no keeper {label}")
}

fn answer_json(case: &J, a: &NA) -> J {
    let stub_name = a.cmip.map(|t| stub::ALL.iter().find(|(k, _, _)| *k == t).unwrap().1);
    json!({
        "word": a.word,
        "rule": a.rule,
        "qualifier": a.qual,
        "keepers_rested_on": a.rested.iter().map(|l| kname(case, l)).collect::<Vec<_>>(),
        "keepers_not_holding": a.not_holding.iter().map(|l| kname(case, l)).collect::<Vec<_>>(),
        "who": J::Null,
        "named_cmip": stub_name.map(|n| json!({ "cmip": v::hx(&stub(n)), "stub": n })),
        "reason": a.reason,
    })
}

/// An old answer brought to draft 26's words: no "disputed"; the keepers it
/// rests on, and those that do not hold the act.
fn old_answer(a: &J) -> J {
    let mut a = a.clone();
    let m = a.as_object_mut().unwrap();
    m.remove("disputed");
    let c = m.remove("keepers_counted").unwrap_or(json!([]));
    let n = m.remove("keepers_not_showing").unwrap_or(json!([]));
    m.insert("keepers_rested_on".into(), c);
    m.insert("keepers_not_holding".into(), n);
    if m.get("qualifier") == Some(&json!("per keeper")) {
        m.insert("qualifier".into(), json!("as shown"));
    }
    a
}

/// The keepers' layer as fetch answers (a stand-in, draft 26, 5.8.3): a
/// keeper whose records the verifier held answers, holding the acts those
/// records placed; one none of whose records was held, or a dead one,
/// cannot be reached, and a held copy of a dead keeper's record is shown as
/// evidence.
fn fetch_layer(old: &J) -> J {
    let mut out = vec![];
    for k in old.as_array().unwrap() {
        let records = k["records_held"].as_array().unwrap();
        let dead = k["state"].as_str().unwrap().starts_with("dead");
        let mut held: Vec<J> = vec![];
        for r in records {
            for p in r["places"].as_array().unwrap() {
                let e = json!({ "act": p["act"], "label": p["label"] });
                if !held.contains(&e) {
                    held.push(e);
                }
            }
        }
        if dead || records.is_empty() {
            out.push(json!({ "keeper": k["keeper"], "label": k["label"], "fetch": "cannot be reached", "holds": [], "evidence": if dead { held } else { vec![] } }));
        } else {
            out.push(json!({ "keeper": k["keeper"], "label": k["label"], "fetch": "answers", "holds": held, "evidence": [] }));
        }
    }
    J::Array(out)
}

/// Replace old words in a stub's description.
fn stub_words(s: &str) -> String {
    s.replace("in force", "complete").replace("a version naming", "Terms naming").replace("earned under", "read from").replace("still applies", "is met").replace("shows it", "holds it").replace("show it", "hold it")
}

/// Apply the form pass to the old cases, in order; the stories written
/// again replace their cases. Returns the cases kept and rewritten.
pub fn apply(old: Vec<J>, stories: HashMap<usize, J>, draft: &str) -> Vec<J> {
    let mut out = vec![];
    for (i, c) in old.into_iter().enumerate() {
        let Some(f) = mark(i) else { continue };
        let mut c = match stories.get(&i) {
            Some(s) => s.clone(),
            None => c,
        };
        let m = c.as_object_mut().unwrap();
        if let Some(n) = f.rename {
            m.insert("name".into(), json!(n));
        }
        // the story
        if !f.drop_acts.is_empty() {
            let drop: Vec<String> = f.drop_acts.iter().flat_map(|l| [l.to_string(), format!("{l}/its words")]).collect();
            let acts: Vec<J> = m["acts"].as_array().unwrap().iter().filter(|a| !drop.contains(&a["label"].as_str().unwrap().to_string())).cloned().collect();
            for l in f.drop_acts {
                assert!(m["acts"].as_array().unwrap().iter().any(|a| a["label"] == *l), "case {i}: no act {l} to leave out");
            }
            m.insert("acts".into(), J::Array(acts));
        }
        let keepers = fetch_layer(&m["layers"]["keepers"]);
        let layers = m.get_mut("layers").unwrap().as_object_mut().unwrap();
        layers.insert("keepers".into(), keepers);
        // the question
        let ask = m["question"]["ask"].as_str().unwrap().to_string();
        let ask = f.ask.map(str::to_string).or_else(|| ASK_RENAME.iter().find(|(a, _)| *a == ask).map(|(_, b)| b.to_string())).unwrap_or(ask);
        m.get_mut("question").unwrap()["ask"] = json!(ask);
        // the stubs
        let mut stubs: Vec<J> = m["stubs_asked"].as_array().unwrap().iter().map(|s| {
            let mut s = s.clone();
            for k in ["asked", "answered"] {
                s[k] = json!(stub_words(s[k].as_str().unwrap()));
            }
            s
        }).collect();
        for (task, name, asked, answered) in &f.stubs_add {
            stubs.push(json!({ "task": task, "cmip": v::hx(&stub(name)), "stub": name, "asked": asked, "answered": answered }));
        }
        m.insert("stubs_asked".into(), J::Array(stubs));
        // the answer
        let snapshot = J::Object(m.clone());
        let answer = match &f.new {
            Some(a) => answer_json(&snapshot, a),
            None => old_answer(&m["answer"]),
        };
        m.insert("answer".into(), answer);
        let also: Vec<J> = match &f.also {
            Some(v) => v.iter().map(|a| answer_json(&snapshot, a)).collect(),
            None => m["also"].as_array().unwrap().iter().map(old_answer).collect(),
        };
        m.insert("also".into(), J::Array(also));
        // the quotations
        let old_decides: Vec<String> = m["decides"].as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect();
        let mut decides: Vec<String> = vec![];
        let mut before: Vec<String> = vec![];
        let sheet = format!("{}: \"{}\"", f.sheet_rule, f.sheet_quoted);
        // Stage 1 of the re-signing on P19: a case whose acts carry Statement
        // key 5 (`under`, retired after P18) keeps the sentences of
        // [`STALE_P17`] it quoted; stage 2 retires it or writes it again.
        let under = carries_under(&J::Object(m.clone()));
        // The sheet's quotation is the sheet's record (`form_pass.sheet`); it
        // decides the case only where draft 26 still holds it word for word.
        if !f.sheet_rule.is_empty() && f.sheet_rule.starts_with("draft 26") && stands(&sheet, draft, under) {
            decides.push(sheet.clone());
        }
        for d in f.decides {
            decides.push(d.to_string());
        }
        for d in old_decides {
            if stands(&d, draft, under) {
                decides.push(d);
            } else {
                before.push(d);
            }
        }
        let mut seen = vec![];
        decides.retain(|d| if seen.contains(d) { false } else { seen.push(d.clone()); true });
        for d in &decides {
            if d.starts_with("draft 26") {
                assert!(stands(d, draft, under), "case {i}: not found in draft 26: {d}");
            }
        }
        m.insert("decides".into(), json!(decides));
        m.insert("quoted_before".into(), json!({ "about": "quotations of draft 26 at b58e417 that this case carried when written, no longer found word for word in draft 26 at df056f6d: a record, not what decides it", "quotes": before }));
        let mut reading: Vec<J> = m["reading"].as_array().unwrap().clone();
        for r in f.reading {
            reading.push(json!(r));
        }
        m.insert("reading".into(), J::Array(reading));
        m.insert("form_pass".into(), json!({
            "case_on_2cff1a12": i,
            "story": f.story,
            "answer": f.answer,
            "sheet": if f.sheet_rule.is_empty() { J::Null } else { json!({ "row": i, "rule": f.sheet_rule, "quoted": f.sheet_quoted, "what_changes": f.sheet_changes }) },
            "differs": f.differs,
        }));
        out.push(J::Object(m.clone()));
    }
    out
}

/// Stage 1 of the re-signing on P19 only: the sentences of draft 26 as
/// P17 left it (927ac990) that P18 and P19 removed, each quoted by a case
/// whose acts carry Statement key 5 (`under`, retired after P18). Such a
/// case keeps them as they were until stage 2 retires it or writes it again.
pub const STALE_P17: &[&str] = &[
    "draft 26, 5.12.5: \"For a fork in one signer's line, it is in Terms that carry that signer's assent: a power to make that act for the signer (5.6.1(b))\"",
    "draft 26, 5.12.5: \"For a fork in one signer's line, it is in Terms that carry that signer's assent: a power to make that act for the signer (5.6.1(b)): the resolve then stands in the line of whoever signed it, its `previous` is that signer's own, its `for` names the signer whose line forked, and it resolves by naming the tips.\"",
    "draft 26, 5.6.1: \"the act's `for` names them, or names an agreement whose Terms carry their assent (5.1.2); its `under` names Terms that carry their own assent, counted in their name, as a known party of them, and that were complete (5.4.1) and not dissolved when the act was made\"",
    "draft 26, 5.1.2: \"An act is signed by an agreement x when its `for` names x, by its root; its `under` names x's Terms, complete (5.4.1) and not dissolved (5.5.3)\"",
    "draft 26, 5.1.2: \"An act is signed by an agreement x when its `for` names x, by its root; its `under` names x's Terms, complete (5.4.1) and not dissolved (5.5.3), which give a power for acts of that kind; and the cMIP in that power's socket (K3), applied to the acts held, answers valid\"",
    "draft 26, 5.1.2: \"Where x's Terms give no such power, x signs by every one of its signers: one act by each of them, its `for` naming x and its `under` naming x's Terms, complete (5.4.1) and not dissolved (5.5.3).\"",
    "draft 26, 5.1.2: \"Where an act's `for` names an agreement, its `under` MUST name Terms of that agreement: an act made for an agreement under any other Terms is not that agreement's signature.\"",
    "draft 26, 5.6.1(b): \"its `under` names Terms that carry their own assent, counted in their name, as a known party of them, and that were complete (5.4.1) and not dissolved when the act was made\"",
    "draft 26, 5.6.1: \"they signed it in their own name (an act made for another under a power is not made in its signer's own name: 5.6.3)\"",
    "draft 26, 5.6.1(b): \"and that were complete (5.4.1) and not dissolved when the act was made\"",
    "draft 26, 5.6.1(b): \"its `under` names Terms that carry their own assent, counted in their name, as a known party of them\"",
    "draft 26, 5.6.3: \"never in its signer's own name.\"",
    "draft 26, 5.6.3: \"An act with `for` and `under` is made in the name its `for` names, and counts only as 5.6.1(b) says: in the name of the one its `for` names, who gave the power, and never in its signer's own name.\"",
    "draft 26, 5.6.4: \"the act counts where acts enough for the ending condition to answer valid are shown after it; it does not count where it is shown after such acts;\"",
    "draft 26, 5.12.4: \"For two attempts to dissolve, it is made within the agreement under a power to resolve its Terms give (5.12.5), its `for` naming the agreement by its root and its `under` the agreement's own Terms (5.1.2); with no such power, the fork stands.\"",
    "draft 26, 5.12.6: \"An act signed by someone who signed none of the acts of a branch whose tip is set aside, and that rests on an act of that branch (it names it, in `terms`, `under` or `relies_on`, or was made within or under Terms of that branch), stands\"",
];

/// Whether a quotation stands for a case: found in draft 26, or, in stage 1
/// only, one of [`STALE_P17`] in a case whose acts carry `under`.
fn stands(d: &str, draft: &str, under: bool) -> bool {
    quoted_in(d, draft) || (under && STALE_P17.contains(&d))
}

/// Whether any act of a case is a Statement carrying key 5, `under`
/// (retired after P18: encoding 3, section 2). Stage 1 of the re-signing on
/// P19 only.
pub fn carries_under(case: &J) -> bool {
    case["acts"].as_array().unwrap().iter().any(|a| {
        let p = hex::decode(a["payload"].as_str().unwrap()).unwrap();
        match mor_core::cbor::decode(&p) {
            Ok(x @ Value::Map(_)) => x.map_get(5).is_some() && x.map_get(1).is_some() && x.map_get(2).is_some() && x.map_get(6).is_some() && x.map_get(19).is_none(),
            _ => false,
        }
    })
}

/// Whether a quotation (`draft 26, ...: "..."`) is found word for word in
/// draft 26 (" ... " joins two pieces).
pub fn quoted_in(d: &str, draft: &str) -> bool {
    let Some(start) = d.find(": \"") else { return false };
    if !d.starts_with("draft 26") || !d.ends_with('"') {
        return false;
    }
    let q = &d[start + 3..d.len() - 1];
    q.split(" ... ").all(|p| draft.contains(p))
}

/// A case written new on the form pass, brought to the same shape as the
/// cases carried over: answers in draft 26's words, keepers as fetch
/// answers, every quotation of draft 26 found.
pub fn new_case(c: J, draft: &str) -> J {
    let mut c = c;
    let m = c.as_object_mut().unwrap();
    let keepers = fetch_layer(&m["layers"]["keepers"]);
    m.get_mut("layers").unwrap().as_object_mut().unwrap().insert("keepers".into(), keepers);
    let a = old_answer(&m["answer"]);
    m.insert("answer".into(), a);
    let also: Vec<J> = m["also"].as_array().unwrap().iter().map(old_answer).collect();
    m.insert("also".into(), J::Array(also));
    let under = carries_under(&J::Object(m.clone()));
    for d in m["decides"].as_array().unwrap() {
        let d = d.as_str().unwrap();
        if d.starts_with("draft 26") {
            assert!(stands(d, draft, under), "{}: not found in draft 26: {d}", m["name"]);
        }
    }
    m.insert("form_pass".into(), json!({ "case_on_2cff1a12": J::Null, "story": "new", "answer": "new", "sheet": { "where": "part B, section 10.3 (rules with no vector)" }, "differs": J::Null }));
    c
}
