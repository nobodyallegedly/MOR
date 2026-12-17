//! The grammar vectors of verifier 3 (`core/vectors/agreements-26/grammar.json`):
//! cases of Agreements draft 26 in the bytes of encoding 3, each a set of
//! complete acts, the stand-in tables of the other layers, the reader, the
//! question, what the stub cMIPs were asked and answered, and the answer a
//! grammar verifier must give.
//!
//! In plain words: no grammar verifier of draft 26 exists yet, and none is
//! written here. Every answer below is read from draft 26 (at b58e417), with
//! the ledger and the lead's notes, and quoted beside it: never from code,
//! never from the codemeister's sheet's prediction. The bytes are the
//! builder's; the answers are the texts'.
//!
//! Precisely:
//! - Every act is an everyday act sealed and signed by the core's own
//!   functions (`act::make`), as the checker's vectors are
//!   ([`super::agreements_26`]), but each case keeps its own sequences
//!   ([`Sc`]): a case's acts are each signer's whole sequence, from its first
//!   act, so that no `prev` names an act the case does not hold (a `prev` is
//!   a knot, draft 26, 5.13.1, and an act named and not held leaves an order
//!   unchecked, 5.13.3).
//! - Every Terms act names its words: a Text act (Text draft 11) written by
//!   its signer just before it and held in the case.
//! - The other layers are tables, test data: each keeper's signed records
//!   (the copies the verifier holds of them; a dead keeper's stop), anchorings,
//!   Money's payments and settlements, an envelope's chain.
//! - The stub cMIPs (K1 to K9) answer from their own parameters; each case
//!   lists what each was asked and what it answered. **Stubs, for tests
//!   only**: no real Terms should name one.
//! - **Test data**: every identity, keeper, anchoring, key, cMIP and record
//!   signature is a stand-in derived from a fixed label
//!   (`agreements-26/...`). Nothing names a real identity, server or key.

#![allow(dead_code)]
#![allow(unused_imports)]

pub(crate) use crate::agreements_26::{self as v, arr, b, previous, socket, sk, tk, txt, u, P, SPEC_DRAFT_26, STATEMENT, TERMS};
pub use mor_core::act::{self, Addressing, Inside, Sequence};
pub use mor_core::cbor::Value;
pub use mor_core::hash::{sha256, Hash};
pub use serde_json::{json, Value as J};
pub use std::collections::HashMap;
pub use std::path::Path;

#[path = "agreements_26_grammar_v2.rs"]
mod from_v2;
#[path = "agreements_26_grammar_sheet_a.rs"]
mod sheet_a;
#[path = "agreements_26_grammar_sheet_b.rs"]
mod sheet_b;
#[path = "agreements_26_grammar_evening.rs"]
mod evening;
#[path = "agreements_26_grammar_form_pass.rs"]
pub mod form_pass;
#[path = "agreements_26_grammar_part.rs"]
pub mod part;
#[path = "agreements_26_grammar_text.rs"]
pub mod text;

// ================================================================ identities, stubs

/// A stand-in from a label, for the grammar vectors: test data.
pub fn g(label: &str) -> Hash {
    sha256(format!("agreements-26/grammar/{label}").as_bytes())
}

/// A test identity of the grammar vectors (the same derivation as the
/// checker's: `agreements-26/test identity X`), so the same test identities.
pub use crate::agreements_26::{tid, Tid};

/// A test keeper: its identifier is its operator's identity hash, here a
/// test identity's (the MIR at 4b21bc72, Agreements, §3, E6; Envelopes, rule
/// 26; earlier taken by the codemeister: encoding 3, section 11, item 7).
/// Test data.
pub fn keeper_id(label: &str) -> Hash {
    tid(&format!("keeper {label}")).id
}

/// The stubs, K1 to K9: each answers its socket's question from its own
/// parameters, as a table. **For tests only.**
pub mod stub {
    pub const K1: &str = "K1 body: parts, and whether every open obligation is met, from its parameters";
    pub const K2: &str = "K2 completion: the names its parameters list must each have an assent counted";
    pub const K3: &str = "K3 power: yes for an act signed by one of the signers its parameters list";
    pub const K4: &str = "K4 ending condition: valid where acts that would dissolve the agreement are signed in the names of k of its known parties, never, always, or from a point as anchored to the anchoring the Terms name";
    pub const K5: &str = "K5 spot: a filling for each assent naming the role's position, to the Terms naming the role, by a signer its parameters list";
    /// Retired with K6 (draft 26, §1, Numbering): kept only so that the old
    /// builders still compile; no case written carries it.
    pub const K6: &str = "K6 control: always yes";
    pub const K7: &str = "K7 kind: a note, stating nothing these grammar rules read";
    pub const K7D: &str = "K7 dissolve: a Statement of this kind would dissolve the agreement it is made within";
    /// Retired with K8 (draft 26, §1, Numbering), as K6.
    pub const K8: &str = "K8 data: yes for the readers its parameters list";
    pub const K9: &str = "K9 keepers: enough where k of the keepers named hold the act, by their fetch answers (k its parameter)";
    pub const ALL: &[(&str, &str, &str)] = &[
        ("K1", K1, "params: null: it gives no part about obligations; or a map: key 0, the positions of the parties given a part; key 1, true or false: every open obligation met, or one not met (as anchored to the anchoring the Terms name); key 2, a payment-side cMIP, labelled as a stand-in (draft 26, §3.1, Task)"),
        ("K2", K2, "params: a list of who (`[0, signer]` or `[2, root]`): yes where an assent is counted in each of those names; it names those assents as the ones it requires"),
        ("K3", K3, "params: a list of identity hashes: yes for an act whose signer is one of them"),
        ("K4", K4, "params: `[0, k]`: valid where acts that would dissolve the agreement are counted in the names of k of its known parties; `[1]`: never valid; `[2]`: always valid; `[3, t]`: valid from point t as anchored to the anchoring the Terms name, and it declares that it needs an anchoring (layers.stand_ins, `declared needs`)"),
        ("K5", K5, "params: `[signers, takes_new]`: a list of identity hashes, and true or false. Each assent held, by one of those signers, to the Terms naming this role and naming its position in `role`, is a filling: its proof is that assent. One filling or many: many. Takes new identities where takes_new is true, and the agreement is not dissolved. An assent whose `role` names no role is answered not valid"),
        ("K7", K7, "params: null; its content is not read"),
        ("K7", K7D, "params: null; a Statement of this kind would dissolve the agreement it is made within (draft 26, 5.5.2(e): such a kind is a K7 cMIP's)"),
        ("K9", K9, "params: `[k]`: yes where k of the keepers named hold the act, by their fetch answers"),
    ];
}

/// A stub's fingerprint: the SHA-256 of a label that says it is a stub.
pub fn stub(name: &str) -> Hash {
    sha256(format!("agreements-26/stub cMIP (for tests only): {name}").as_bytes())
}

pub fn stub_socket(name: &str, params: Value) -> Value {
    socket(&stub(name), params)
}

/// A who (E11): `[0, signer]`.
pub fn who_signer(id: &Hash) -> Value {
    arr(vec![u(0), b(id)])
}

/// A who (E11): `[2, root]`.
pub fn who_agreement(root: &Hash) -> Value {
    arr(vec![u(2), b(root)])
}

// ================================================================ a scenario

/// One keeper's tables: its signed records as the verifier holds them.
#[derive(Clone)]
pub struct KeeperT {
    pub id: Hash,
    pub label: String,
    /// "live", or "dead: it shows nothing after position n".
    pub state: String,
    /// Each signed record the verifier holds a copy of: the acts it places,
    /// in order, at positions counting from 1. Empty: none of its records
    /// is held.
    pub records: Vec<Vec<Hash>>,
}

/// A reader's own anchoring, or its own keeper: an order it accepts, never
/// the Terms' answer (5.13.5).
#[derive(Clone)]
pub struct AnchorT {
    pub id: Hash,
    pub label: String,
    pub order: Vec<Hash>,
}

/// A scenario: the acts of one case, each signer's sequence from its first
/// act, each signer's last act within each agreement (for `previous`), and
/// the stand-in tables.
#[derive(Clone, Default)]
pub struct Sc {
    pub acts: Vec<v::Made>,
    seqs: HashMap<Hash, Sequence>,
    last: HashMap<(Hash, Hash), Hash>,
    pub names: HashMap<Hash, String>,
    pub keepers: Vec<KeeperT>,
    pub anchorings: Vec<J>,
    pub money: Vec<J>,
    pub chain: Option<J>,
    pub anchoring: Option<AnchorT>,
    pub on_behalf_of: Option<Hash>,
    pub limits: Option<J>,
    pub not_held: Vec<Hash>,
    /// Other stand-in tables of the layers beside (a cMIP's declared needs,
    /// an identity's key change), by name: test data, labelled so.
    pub stand_ins: Vec<(String, J)>,
    words_n: usize,
}

impl Sc {
    pub fn new() -> Sc {
        Sc::default()
    }

    /// Name a test identity, for the vectors' readers.
    pub fn who(&mut self, t: &Tid, name: &str) {
        self.names.insert(t.id, format!("identity {name} (test)"));
    }

    /// Seal and sign the next act of `who`'s sequence in this case.
    /// Under draft 26's spec hash, every retired key and value is taken out
    /// before signing ([`v::strip_retired`]): encoding 3, section 2; and
    /// `for`, where the act is made for an agreement, is written at the
    /// inside's key 11 ([`P::for_`]; the MIR at 4b21bc72, Agreements, §3).
    pub fn make(&mut self, label: &str, who: &Tid, spec: Hash, type_: u64, payload: P, public: bool) -> Hash {
        let payload = if spec == SPEC_DRAFT_26 { v::strip_retired(type_, payload) } else { payload };
        let q = self.seqs.entry(who.id).or_default();
        let inside = Inside {
            spec,
            type_,
            prev: Some(q.last().copied().into_iter().collect()),
            objects: None,
            payload: payload.entries(),
            position: Some(q.len() + 1),
            summary: Some(q.summary()),
            acks: None,
            refs: None,
            hint: None,
            salt: g(&format!("{label}/salt"))[..16].try_into().unwrap(),
            for_: payload.inside_for(),
        };
        let key = g(&format!("{label}/content key"));
        let nonce: [u8; 24] = g(&format!("{label}/nonce"))[..24].try_into().unwrap();
        let addr = Addressing { signer: Some(who.id), binding: Some(who.binding), public, to: None };
        let aux = g(&format!("{label}/aux"));
        let a = act::make(&inside, &key, &nonce, &addr, |id| who.key.sign(id, &aux));
        q.check_next(&inside).expect("the next act of the signer's sequence");
        q.append(&a.id(), &inside).unwrap();
        let id = a.id();
        self.acts.push(v::Made { label: label.into(), bytes: a.encode(), id, key: (!public).then_some(key), payload: payload.bytes() });
        self.names.insert(id, label.into());
        id
    }

    /// The words of Terms: a Text act (Text draft 11) by `who`, written just
    /// before the Terms that name it (5.2.2: "The Text act comes first").
    pub fn words(&mut self, who: &Tid, label: &str) -> Hash {
        self.words_n += 1;
        let text = format!("The words of {label} (test).");
        self.make(&format!("{label}/its words"), who, v::text_11(), 0, v::text_payload(&text), true)
    }

    /// A first Terms act: its words written first; `previous` `[]`.
    pub fn root(&mut self, label: &str, who: &Tid, t: P) -> Hash {
        let w = self.words(who, label);
        let t = t.set(tk::BODY, v::body(&w, stub_socket(stub::K1, Value::Null))).set(tk::PREVIOUS, previous(None));
        let id = self.make(label, who, SPEC_DRAFT_26, TERMS, t, true);
        self.last.insert((who.id, id), id);
        id
    }

    /// A first Terms act whose body socket's parameters are given (K1).
    pub fn root_body(&mut self, label: &str, who: &Tid, t: P, k1: Value) -> Hash {
        let w = self.words(who, label);
        let t = t.set(tk::BODY, v::body(&w, stub_socket(stub::K1, k1))).set(tk::PREVIOUS, previous(None));
        let id = self.make(label, who, SPEC_DRAFT_26, TERMS, t, true);
        self.last.insert((who.id, id), id);
        id
    }

    /// A first Terms act whose payload is given whole (its words written
    /// first by [`Sc::words`], `body` and `previous` set by the caller): the
    /// signer's first act within the agreement it makes.
    pub fn root_raw(&mut self, label: &str, who: &Tid, t: P) -> Hash {
        let id = self.make(label, who, SPEC_DRAFT_26, TERMS, t, true);
        self.last.insert((who.id, id), id);
        id
    }

    /// A version replacing `replaces`, of the agreement `root`: its words
    /// first; `previous` the signer's last act within the agreement.
    pub fn version(&mut self, label: &str, who: &Tid, root: &Hash, replaces: &Hash, t: P) -> Hash {
        let w = self.words(who, label);
        let prev = self.last.get(&(who.id, *root)).copied();
        let t = t
            .set(tk::BODY, v::body(&w, stub_socket(stub::K1, Value::Null)))
            .set(tk::REPLACES, b(replaces))
            .set(tk::AGREEMENT, b(root))
            .set(tk::PREVIOUS, previous(prev.as_ref()));
        let id = self.make(label, who, SPEC_DRAFT_26, TERMS, t, true);
        self.last.insert((who.id, *root), id);
        id
    }

    /// A resolving update of Terms (§4.3: `replaces`, `agreement`,
    /// `resolves`, `continues`, `previous`, and nothing else): `previous`
    /// names the signer's act given (the shared act, 5.12.4).
    pub fn resolving(&mut self, label: &str, who: &Tid, root: &Hash, shared: &Hash, tips: &[Hash], continues: &Hash, prev: Option<&Hash>) -> Hash {
        let t = P::new()
            .set(tk::REPLACES, b(shared))
            .set(tk::AGREEMENT, b(root))
            .set(tk::RESOLVES, v::sorted_set(tips.iter().map(b).collect()))
            .set(tk::CONTINUES, b(continues))
            .set(tk::PREVIOUS, previous(prev));
        let id = self.make(label, who, SPEC_DRAFT_26, TERMS, t, true);
        self.last.insert((who.id, *root), id);
        id
    }

    /// Any Terms act whose payload is given whole (`previous` included).
    pub fn terms_raw(&mut self, label: &str, who: &Tid, root: Option<&Hash>, t: P) -> Hash {
        let id = self.make(label, who, SPEC_DRAFT_26, TERMS, t, true);
        if let Some(r) = root {
            self.last.insert((who.id, *r), id);
        }
        id
    }

    /// A Statement: `previous` the signer's last act within the agreement.
    pub fn st(&mut self, label: &str, who: &Tid, s: P) -> Hash {
        let root = agreement_of(&s);
        let prev = self.last.get(&(who.id, root)).copied();
        let s = s.set(sk::PREVIOUS, previous(prev.as_ref()));
        self.st_raw(label, who, s)
    }

    /// A Statement whose `previous` is given.
    pub fn st_raw(&mut self, label: &str, who: &Tid, s: P) -> Hash {
        let root = agreement_of(&s);
        let id = self.make(label, who, SPEC_DRAFT_26, STATEMENT, s, true);
        self.last.insert((who.id, root), id);
        id
    }

    /// An assent to `terms`, within `root`.
    pub fn assent(&mut self, label: &str, who: &Tid, root: &Hash, terms: &Hash) -> Hash {
        self.st(label, who, v::statement(root, terms, v::kind::ASSENT, None))
    }

    /// An assent naming acts in `relies_on`.
    pub fn assent_rel(&mut self, label: &str, who: &Tid, root: &Hash, terms: &Hash, rel: &[Hash]) -> Hash {
        self.st(label, who, v::statement(root, terms, v::kind::ASSENT, None).set(sk::RELIES_ON, v::sorted_set(rel.iter().map(b).collect())))
    }

    /// A note: a Statement of the stub K7 kind, in its signer's own name,
    /// within `root`, made within `terms`, naming `names` in `relies_on`.
    /// It is what pins a party's side where the Terms name no keeper (5.4.1:
    /// "an act in that same name within the agreement (a Terms act or a
    /// Statement of that agreement, and no other knot)").
    pub fn note(&mut self, label: &str, who: &Tid, root: &Hash, terms: &Hash, names: &[Hash]) -> Hash {
        let mut s = P::new().set(sk::AGREEMENT, b(root)).set(sk::TERMS, b(terms)).set(sk::KIND, stub_socket(stub::K7, Value::Null));
        if !names.is_empty() {
            s = s.set(sk::RELIES_ON, v::sorted_set(names.iter().map(b).collect()));
        }
        self.st(label, who, s)
    }

    /// A keeper, with the records of it the verifier holds.
    pub fn keeper(&mut self, label: &str, state: &str, records: Vec<Vec<Hash>>) -> Hash {
        let id = keeper_id(label);
        self.names.insert(id, format!("keeper {label} (test)"));
        self.keepers.retain(|k| k.id != id);
        self.keepers.push(KeeperT { id, label: label.into(), state: state.into(), records });
        id
    }

    /// An act named and not held: a stand-in id, listed so.
    pub fn missing(&mut self, label: &str) -> Hash {
        let id = g(&format!("not held/{label}"));
        self.names.insert(id, format!("{label} (not held)"));
        self.not_held.push(id);
        id
    }

    pub fn label(&self, h: &Hash) -> String {
        self.names.get(h).cloned().unwrap_or_else(|| v::hx(h))
    }
}

/// The agreement a Statement is made within, for its `previous`: the
/// retired key 0 where the builder wrote it (it is stripped before signing),
/// otherwise key 1, `terms` (encoding 3, E23: "For a Statement, \"the same
/// agreement\" is the Terms its key 1, `terms`, names").
pub fn agreement_of(s: &P) -> Hash {
    for k in [sk::AGREEMENT, sk::TERMS] {
        if let Some((_, Value::Bytes(x))) = s.0.iter().find(|(kk, _)| *kk == k) {
            return <Hash>::try_from(x.as_slice()).unwrap();
        }
    }
    panic!("a Statement names its Terms")
}

/// Terms' common fields: `parties`, `authors` (`[0]` unless given). The body
/// and `previous` are written by [`Sc::root`] and [`Sc::version`].
pub fn terms(parties: Vec<Value>) -> P {
    P::new().set(tk::PARTIES, arr(parties)).set(tk::AUTHORS, arr(vec![u(0)]))
}

pub fn signers(ids: &[&Tid]) -> Vec<Value> {
    ids.iter().map(|t| v::party_signer(&t.id)).collect()
}

pub fn keepers(ids: &[Hash]) -> Value {
    v::keeper(ids)
}

// ================================================================ the case

/// One answer: its word, the grammar rule named, its qualifier, the keepers
/// that counted and those named as not showing it (per keeper), who it
/// names, whether disputed, and its reason in words.
#[derive(Clone)]
pub struct Ans {
    pub word: &'static str,
    pub rule: &'static str,
    pub qualifier: &'static str,
    pub counted: Vec<Hash>,
    pub not_showing: Vec<Hash>,
    pub who: Option<Hash>,
    pub disputed: bool,
    pub reason: String,
}

pub fn ans(word: &'static str, rule: &'static str, qualifier: &'static str, reason: &str) -> Ans {
    Ans { word, rule, qualifier, counted: vec![], not_showing: vec![], who: None, disputed: false, reason: reason.into() }
}

impl Ans {
    pub fn who(mut self, h: &Hash) -> Ans {
        self.who = Some(*h);
        self
    }
    pub fn counted(mut self, k: &[Hash]) -> Ans {
        self.counted = k.to_vec();
        self
    }
    pub fn not_showing(mut self, k: &[Hash]) -> Ans {
        self.not_showing = k.to_vec();
        self
    }
    pub fn disputed(mut self) -> Ans {
        self.disputed = true;
        self
    }
}

/// What one stub was asked, and what it answered.
pub struct Asked {
    pub task: &'static str,
    pub stub: &'static str,
    pub asked: String,
    pub answered: String,
}

pub fn asked(task: &'static str, stub: &'static str, asked: &str, answered: &str) -> Asked {
    Asked { task, stub, asked: asked.into(), answered: answered.into() }
}

/// One grammar case.
pub struct G {
    pub name: String,
    /// Where it comes from: "4.1", "4.2", "4.3" (verifier 2's case, by the
    /// sheet's sections), "4.4" (the sheet's new lines), or "evening",
    /// "the lead's five", "K9", "the author's first act".
    pub part: &'static str,
    /// Verifier 2's case, by its position in `agreements-new/grammar.json`.
    pub v2: Option<usize>,
    /// The sheet's line (`docs/code/impact-draft-26.md`, section 4.4).
    pub sheet: Option<&'static str>,
    /// "rewritten" (answer kept), "changed" (answer changed from verifier
    /// 2's), "new".
    pub status: &'static str,
    /// Where the answer differs from the sheet's prediction: what the sheet
    /// said, and why the text wins.
    pub against_sheet: Option<String>,
    /// The grammar rule it tests.
    pub tests: &'static str,
    /// Sentences of draft 26 that decide it, quoted (`draft 26, 5.4.1: "..."`).
    pub decides: Vec<&'static str>,
    /// What it rests on: a ledger entry (title and time), or a row of a
    /// lead's note (path and row), or "the text alone".
    pub reading: Vec<String>,
    /// Items of encoding 3's section 11 it rests on, taken by the codemeister.
    pub choices: Vec<u8>,
    pub sc: Sc,
    pub ask: &'static str,
    pub args: Vec<Hash>,
    pub stubs: Vec<Asked>,
    pub answer: Ans,
    /// Further answers the same question gives (a second answer beside the
    /// first: "valid", then "not shown" as in force).
    pub also: Vec<Ans>,
}

pub const TEXT_ALONE: &str = "the text alone: no reading is needed";

fn ans_json(sc: &Sc, a: &Ans) -> J {
    json!({
        "word": a.word,
        "rule": a.rule,
        "qualifier": a.qualifier,
        "keepers_counted": a.counted.iter().map(|h| json!({ "keeper": v::hx(h), "label": sc.label(h) })).collect::<Vec<_>>(),
        "keepers_not_showing": a.not_showing.iter().map(|h| json!({ "keeper": v::hx(h), "label": sc.label(h) })).collect::<Vec<_>>(),
        "who": a.who.map(|h| json!({ "id": v::hx(&h), "label": sc.label(&h) })),
        "disputed": a.disputed,
        "reason": a.reason,
    })
}

pub fn case_json(c: &G) -> J {
    let sc = &c.sc;
    let mut reading = c.reading.clone();
    reading.extend(c.choices.iter().map(|&i| v::taken(i)));
    let mut identities: Vec<(String, String)> = sc.names.iter().filter(|(_, n)| n.starts_with("identity ")).map(|(h, n)| (n.clone(), v::hx(h))).collect();
    identities.sort();
    json!({
        "name": c.name,
        "part": c.part,
        "verifier_2_case": c.v2,
        "sheet_line": c.sheet,
        "status": c.status,
        "against_sheet": c.against_sheet,
        "tests": c.tests,
        "decides": c.decides,
        "reading": reading,
        "identities": identities.iter().map(|(n, h)| json!({ "label": n, "id": h })).collect::<Vec<_>>(),
        "acts": sc.acts.iter().map(v::act_json).collect::<Vec<_>>(),
        "not_held": sc.not_held.iter().map(|h| json!({ "id": v::hx(h), "label": sc.label(h) })).collect::<Vec<_>>(),
        "layers": {
            "keepers": sc.keepers.iter().map(|k| json!({
                "keeper": v::hx(&k.id),
                "label": format!("keeper {} (test)", k.label),
                "state": k.state,
                "records_held": k.records.iter().enumerate().map(|(i, r)| json!({
                    "signed_by": v::hx(&k.id),
                    "signature": v::hx(&g(&format!("keeper {}/record {i}/signature (stand-in)", k.label))),
                    "places": r.iter().enumerate().map(|(p, h)| json!({ "position": p + 1, "act": v::hx(h), "label": sc.label(h) })).collect::<Vec<_>>(),
                })).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "anchorings": sc.anchorings,
            "money": sc.money,
            "envelope_chain": sc.chain,
            "stand_ins": sc.stand_ins.iter().map(|(n, t)| json!({ "table": n, "rows": t })).collect::<Vec<_>>(),
        },
        "reader": {
            "anchoring": sc.anchoring.as_ref().map(|a| json!({ "id": v::hx(&a.id), "label": a.label, "order": a.order.iter().map(|h| json!({ "act": v::hx(h), "label": sc.label(h) })).collect::<Vec<_>>() })),
            "on_behalf_of": sc.on_behalf_of.map(|h| json!({ "id": v::hx(&h), "label": sc.label(&h) })),
        },
        "limits": sc.limits,
        "question": { "ask": c.ask, "args": c.args.iter().map(|h| json!({ "id": v::hx(h), "label": sc.label(h) })).collect::<Vec<_>>() },
        "stubs_asked": c.stubs.iter().map(|s| json!({ "task": s.task, "cmip": v::hx(&stub(s.stub)), "stub": s.stub, "asked": s.asked, "answered": s.answered })).collect::<Vec<_>>(),
        "answer": ans_json(sc, &c.answer),
        "also": c.also.iter().map(|a| ans_json(sc, a)).collect::<Vec<_>>(),
    })
}

/// A verifier 2 case retired: the rule that retires it, quoted.
pub struct Retired {
    pub v2: usize,
    pub rule: &'static str,
    pub says: Vec<&'static str>,
    pub reading: Vec<String>,
}

/// A case not written: waiting, with why.
pub struct Waiting {
    pub what: String,
    pub why: String,
}

#[derive(Default)]
pub struct Out {
    pub cases: Vec<G>,
    pub retired: Vec<Retired>,
    pub waiting: Vec<Waiting>,
}

pub const ASKS: &[(&str, &str)] = &[
    ("completion", "args: [Terms act]. Whether those Terms are complete (5.4.1): `valid` (naming the K2 cMIP, or the default, \"by default\"), `not shown` with the reason, `unchecked`; `invalid` where the act is"),
    ("assent", "args: [assent]. Whether it counts in its signer's name (5.4.3): `shown`, `not shown` with the reason, `unchecked`"),
    ("counter_signature", "args: [counter signature]. `shown` (it cancels), `not shown` (shown after the completion, it cancels nothing)"),
    ("counts_in_name", "args: [signer, act]. Whether that act counts in that signer's name (5.6.1): `shown`, `not shown`, `unchecked`"),
    ("signature_of", "args: [act]. Whether it is an agreement's signature (5.1.2): `shown`, or `not shown`"),
    ("line", "args: [signer, root]. That signer's line within the agreement: `shown`, `fork`, `unchecked` before an act"),
    ("resolution", "args: [resolve]. `shown` (what it does, 5.12.4), with `valid` for a power's check (5.12.5); `not shown` with the reason (5.12.7)"),
    ("order", "args: [B, A]. Whether B is shown after A (5.13.3, 5.13.4)"),
    ("fillings", "args: [root, position] or [root, signer]. Each filling of the spot (5.10.2): `valid`, naming the K5 cMIP, `not valid`, `unchecked`"),
    ("takes_new", "args: [root, position]. Whether the spot still takes new identities: its cMIP's, `valid` or `not valid` (5.10.2)"),
    ("obligation_met", "args: [Terms, signer]. Whether the obligations toward that signer are met: the body's cMIP's (K1, task 18), `met` or `not met` (§3.6, 5.5.3), as anchored where the Terms name an anchoring; `disputed` where the payment landed on a pointer its payee disowned (the MIR at e330f50e, Agreements, 5.12.10); `not shown` where the Terms are not yet anchored (5.8.5); lines 66 and 67 moved to `met` and `not met` on the MIR at e330f50e (`moved`)"),
    ("whole", "args: [Terms act]. What the verifier left unread (5.2.3)"),
    ("act", "args: [act]. Whether the act is invalid (§3.6, §4.4)"),
    ("ending", "args: [root]. Whether the agreement's ending condition is met (5.5.2): `valid`, `not valid`, `not shown`, `unchecked`, `fork`"),
    ("dissolved", "args: [root]. Dissolved or not dissolved (§3.6, 5.5.3): `dissolved`, `not dissolved`, `not shown`, `unchecked`; `disputed` where the ending condition is met and an open obligation is disputed (the MIR at e330f50e, Agreements, 5.5.3), the ending condition's answer and the obligation's in `also`"),
    ("attempt", "args: [Terms carrying a closing pointer]. Whether that attempt to dissolve is the official one (5.5.5): `shown`, `not shown`, `fork`, `unchecked`"),
    ("at_the_where", "args: [act, root]. Whether the act is at the where the Terms state (5.8.2, 5.8.3): `valid`, `not valid` (naming the keepers that do not hold it), `unchecked`"),
    ("counted_from", "args: [act]. From which point an act made while its Terms were provisional is counted (5.8.5): `shown`, as anchored, naming the point"),
    ("anchored", "args: [Terms act]. Whether Terms that state an anchoring are anchored to it (5.8.5): `shown`, `not shown` (\"not yet anchored\"), `unchecked` where the verifier holds no answer from the anchoring"),
    ("price", "args: [Terms act]. The price the Terms carry (5.9.2)"),
    ("contest", "args: [contest]. Whether it counts as an act of the agreement (5.14.1): `shown`, `not shown`, `unchecked`"),
    ("act_stands", "args: [act]. Whether an act resting on a tip set aside stands (5.12.6): `shown`, qualified \"relied on, set aside\""),
    ("words", "args: [Terms act]. Whether the Terms' words are checked (5.2.5)"),
    ("disputed", "args: [act]. Whether an act made within an agreement, or a payee pointer a party's receipt paid for it, which its signer's rotation left out or disowned, is disputed (the MIR at e330f50e, Agreements, 5.12.10): `disputed`, both sides named in `sides` (`disowned`: who, the act, the rotation; `relied`: who, the act that rests on it); Identity's `not valid` beside it in `also`; each answer marked by `layer`; where no other party's act rests on it, Identity's answer alone, `not valid`, naming Identity, rule 34"),
    ("payment_place", "args: [receipt]. A payment's place in order (the MIR at e330f50e, Agreements, 5.9.1): `shown`, as anchored, at the point of the anchored Statement that names the receipt in `settlement`; `not shown` where that Statement is not anchored"),
];

/// Every grammar case, in draft 26's order within each part.
pub fn all() -> Out {
    let mut out = Out::default();
    from_v2::cases(&mut out);
    sheet_a::cases(&mut out);
    sheet_b::cases(&mut out);
    evening::cases(&mut out);
    out
}

/// The verifier 2 grammar cases retired earlier, quoted again from draft
/// 26 at df056f6d (the impact sheet on the form pass, part B, 7.3: each
/// rewritten, "the retirement stands").
fn requote(v2: usize) -> (&'static str, Vec<&'static str>) {
    match v2 {
        58 => ("5.5.1", vec!["draft 26, 5.5.1: \"Terms are never replaced. An agreement has one Terms act, and is dissolved or not dissolved (5.5.3).\""]),
        64 => ("5.8.5", vec!["draft 26, 5.8.5: \"A keeper or an anchoring of the reader's own choosing, or one named only by a rule the parties never signed, gives an answer only as that reader's, named so, and never the Terms' own.\""]),
        _ => ("§2", vec!["draft 26, §2: \"MOR's shared language: the report block; the three verbs of a relay's actors (lodge, relay, fetch); client conformance;\""]),
    }
}

/// Write `grammar.json` and `retired/grammar-retired.json` under `dir`
/// (the `agreements-26` directory).
pub fn write(dir: &Path) {
    let out = all();
    assert_eq!(out.cases.len(), 193, "the old builders write the 193 cases of commit 2cff1a12 (those retired since are built and not written)");
    let draft = std::fs::read_to_string(v::repo_root().join(v::DRAFT_26_FILE)).unwrap();
    let old: Vec<J> = out.cases.iter().map(case_json).collect();
    let stories: HashMap<usize, J> = form_pass::newcases::stories().into_iter().map(|(i, g)| (i, case_json(&g))).collect();
    let mut cases = form_pass::apply(old, stories, &draft);
    for g in form_pass::newcases::cases() {
        cases.push(form_pass::new_case(case_json(&g), &draft));
    }
    // What the MIR's Agreements part (at e330f50e) answers and no vector
    // covered: made last, each in sequences of its own.
    cases.extend(part::json_cases(&draft));
    // What the MIR at b1c8382 gained since the part: the live cases it
    // answers otherwise, moved in place (no act touched); then its new
    // cases, made last, each in sequences of its own.
    let mir = std::fs::read_to_string(v::repo_root().join("docs/mir/MIR.md")).unwrap();
    text::apply_moves(&mut cases);
    cases.extend(text::json_cases(&draft, &mir));
    let mut names: Vec<&str> = cases.iter().map(|c| c["name"].as_str().unwrap()).collect();
    names.sort();
    let n = names.len();
    names.dedup();
    assert_eq!(n, names.len(), "two grammar cases share a name");
    // After P18 (encoding 3, section 2): no Statement written carries key 5,
    // `under`. After the MIR's Agreements part (at 4b21bc72, §3): no
    // Statement written carries key 4, `for` being the inside's key 11.
    for c in &cases {
        for a in c["acts"].as_array().unwrap() {
            let p = hex::decode(a["payload"].as_str().unwrap()).unwrap();
            if let Ok(x @ Value::Map(_)) = mor_core::cbor::decode(&p) {
                let statement = x.map_get(1).is_some() && x.map_get(2).is_some() && x.map_get(6).is_some() && x.map_get(19).is_none();
                if statement {
                    assert!(x.map_get(5).is_none(), "{}: a Statement carrying key 5, `under`", c["name"]);
                    assert!(x.map_get(4).is_none(), "{}: a Statement carrying payload key 4, `for` (retired)", c["name"]);
                }
            }
        }
    }
    // No case written carries a retired key, but for case 58's D2, kept
    // as written (its bytes rejected, E4: the case says so).
    for c in &cases {
        let text = c.to_string();
        for retired in [stub::K6, stub::K8] {
            assert!(!text.contains(retired), "{}: a retired stub", c["name"]);
        }
    }
    v::write_file(dir, "grammar.json", &json!({
        "about": "The grammar verifier's answers under Agreements draft 26, in the bytes of encoding 3 (both at commit 6c4d9125, draft 26 as the scribe's session P20 left it), each case built from complete acts signed by test identities. Each case lists the acts held (label, id, complete bytes in hex, payload), acts named and not held, the stand-in tables of the layers beside (each keeper's fetch answer: holds, does not hold, cannot be reached; an anchoring's points; Money; an envelope's chain; other stand-ins, each labelled), the reader, the question, what each stub cMIP was asked and answered, and the expected answer: its word, the grammar rule named, its qualifier, the keepers it rests on and those that do not hold the act, who it names, the cMIP named, and the reason. `also` gives further answers. `form_pass` gives the case's marks on the impact sheet on the form pass (story and answer: kept, rewritten; or new) and where the answer differs from the sheet's prediction. Every answer is read from draft 26, quoted in `decides` (each sentence found word for word in draft 26 at 6c4d9125; the sentences of the cases that moved with `for`, in the MIR at 4b21bc72, `spec.agreements_part`; the sentences of the cases written for what the part answers (`form_pass.written_on`), and of lines 66 and 67's move (`moved`), in the MIR at e330f50e, docs/mir/MIR.md, plain sha256 657a564762e55be2cf2db22d10857fbc3ebbdba725d07899f93312fb6e4b7bf9, each naming that commit; the sentences of the cases written for what the text gained (`form_pass.written_on`) and of the live cases moved on it (`moved`, old and new), in the MIR at b1c8382, plain sha256 b58543924ad8c4eac84c258cbcb2c63a4d24ee3b77c60e603dd23b8e48411b99, each naming that commit) and named in `reading`, never from code: no grammar verifier of draft 26 exists yet. TEST DATA: every identity, keeper, anchoring, key, cMIP and stand-in is derived from a fixed label.",
        "spec": v::spec_json(),
        "asks": ASKS.iter().map(|(a, d)| json!({ "ask": a, "about": d })).collect::<Vec<_>>(),
        "stubs": stub::ALL.iter().chain(part::stub_part::ALL.iter()).chain(text::stub_text::ALL.iter()).map(|(t, n, p)| json!({ "task": t, "stub": n, "cmip": v::hx(&stub(n)), "parameters": p, "for": "tests only: answers from its own parameters, as a table" })).collect::<Vec<_>>(),
        "words": "Answer words are draft 26's (§3.6): shown, not shown, unchecked, invalid; valid, not valid (every check under a socket, naming its cMIP or the default, \"by default\"); fork; dissolved, not dissolved (of an agreement, 5.5.3); met, not met (of an obligation, 5.5.3); and, in the cases written on the MIR at e330f50e, disputed (the frame, §5; Agreements, 5.12.10 and 5.5.3), both sides named in `sides`, and Identity's not valid beside it, each answer marked by `layer`. Qualifiers: as shown (naming the keepers it rests on), as anchored, per anchoring, relied on, set aside, none.",
        "cases": cases,
    }));
    let v2: J = serde_json::from_str(&std::fs::read_to_string(v::repo_root().join("core/vectors/agreements-new/grammar.json")).unwrap()).unwrap();
    v::write_file(dir, "retired/grammar-retired.json", &json!({
        "about": "Verifier 2's grammar cases retired under draft 26, each copied whole from core/vectors/agreements-new/grammar.json (which stays as it is), with the rule that retires it, quoted from draft 26 at df056f6d (the impact sheet on the form pass, part B, 7.3: the retirement stands, quoted again), and what the retirement rested on when written. These answers are draft 25's; they are kept as a record, and no verifier of draft 26 is tested against them.",
        "cases": out.retired.iter().map(|r| {
            let (rule, says) = requote(r.v2);
            json!({
                "from": "core/vectors/agreements-new/grammar.json",
                "index": r.v2,
                "mark": "rewritten",
                "retired_by": { "rule": rule, "says": says, "reading": r.reading, "quoted_before": { "rule": r.rule, "quotes": r.says, "about": "as written on draft 26 at b58e417, no longer found in draft 26 at df056f6d" } },
                "case": v2["cases"][r.v2],
            })
        }).collect::<Vec<_>>(),
    }));
}
