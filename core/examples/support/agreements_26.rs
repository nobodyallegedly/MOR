//! The builder of verifier 3's vectors: acts of Agreements draft 26 in the
//! bytes of encoding 3 (`docs/agreements-from-scratch/draft-26.md`,
//! `docs/agreements-from-scratch/encoding-3.md`), and the checker's vectors
//! written with it (`core/vectors/agreements-26/`).
//!
//! In plain words: this file writes acts as bytes. It does not check them.
//! No verifier of encoding 3 exists yet, and none is written here: every
//! answer a vector states is taken from the texts (encoding 3, draft 26, the
//! ledger, the lead's note), quoted beside it, never from code. The bytes
//! are the builder's; the answers are the texts'.
//!
//! Precisely:
//! - Every act is an everyday act of the act format in force (Envelopes,
//!   Part three), sealed and signed by the core's own functions
//!   (`act::make`, `SchnorrKey::sign`), in its signer's real sequence (`prev`,
//!   position, running summary), as verifier 2's builder does
//!   (`agreements_new.rs`), whose shape this file follows.
//! - Payloads are written as deterministic CBOR maps (`cbor::encode`), from
//!   the keys encoding 3 gives (sections 4 and 5). The builder writes any
//!   payload, so a vector can hold a fault on purpose.
//! - Every key, salt, nonce and content key is derived from a label: the
//!   files come out the same, byte for byte, each time they are written.
//!   **Test data**: every identity, binding, key, cMIP, keeper and anchoring here
//!   is a stand-in, the SHA-256 of a label beginning `agreements-26/` (or,
//!   for the reference payloads, `test:`). Nothing names a real identity,
//!   server or key.
//! - Draft 26 is not final. Its spec hash is one constant,
//!   [`SPEC_DRAFT_26`], checked against the file by a test
//!   (`core/tests/agreements_26_vectors.rs`) and again each time the vectors
//!   are written. When the file changes, change the constant and run
//!   `cargo run -q -p mor-core --example gen_vectors_26 --locked`: every file
//!   is written again. No answer depends on the hash's value.
//!
//! Where encoding 3 leaves a byte open (its section 11, "Open in this text,
//! not yet chosen"), the builder takes the codemeister's proposal
//! (`docs/code/impact-draft-26.md`, section 5) and says so beside the
//! choice, in the words "taken by the codemeister, to check: encoding 3,
//! section 11, item N". Each vector that rests on one says so too.

#![allow(dead_code)]

use mor_core::act::{self, Inside, Addressing, Sequence};
use mor_core::agreements_new as an;
use mor_core::cbor::{self, Value};
use mor_core::development::Spec;
use mor_core::hash::{sha256, tagged_hash_parts, Hash};
use mor_core::agreements::old_money as money;
use mor_core::sig::SchnorrKey;
use serde_json::{json, Value as J};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

// ================================================================ constants

const fn nib(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        _ => panic!("not lowercase hex"),
    }
}

const fn h32(s: &str) -> Hash {
    let b = s.as_bytes();
    assert!(b.len() == 64);
    let mut out = [0u8; 32];
    let mut i = 0;
    while i < 32 {
        out[i] = (nib(b[2 * i]) << 4) | nib(b[2 * i + 1]);
        i += 1;
    }
    out
}

/// Draft 26's spec hash (encoding 3, E2): `Spec::mir_file_hash` of
/// `docs/agreements-from-scratch/draft-26.md`, as the scribe's session P20
/// left it on branch `claude/draft-26-outline-vbtvu7` (copied from commit
/// 6c4d9125, after P20: no clock, anchoring; 311 lines, 82,327 bytes; plain
/// sha256 `44af221f…5b56`). The value encoding 3's E2 gives at 6c4d9125.
/// If the file changes again: change it here, and write the vectors again.
pub const SPEC_DRAFT_26: Hash = h32("7ddb3b1111b6beb6fc3ecc0c54a0ac291d7b7aa836670f67eb318d4cb5eb879a");

/// The file [`SPEC_DRAFT_26`] is the hash of, from the repository root.
pub const DRAFT_26_FILE: &str = "docs/agreements-from-scratch/draft-26.md";

/// The two types of draft 26 (encoding 3, E2).
pub const TERMS: u64 = 0;
pub const STATEMENT: u64 = 1;

/// The tag of a set of acts. Taken by the codemeister, to check: encoding 3,
/// section 11, item 1 (the set's label: `MOR/act-set`).
pub const SET_LABEL: &str = "MOR/act-set";

/// Every Text draft's spec hash is `TEXT`, listed (E25). Taken by the
/// codemeister, to check: encoding 3, section 11, item 10. The list is the
/// Text drafts held in `spec/` as MIR files, each hashed as a MIR from its
/// file (E2's recipe). Drafts before 6, and the two files named
/// `MIP-text-draft-6.md` and `MIP-text-draft-7.md`, are not in it: which
/// files make the list is a question the build log carries.
pub const TEXT_FILES: &[(&str, &str)] = &[
    ("Text draft 6", "spec/MIR-text-draft-6.md"),
    ("Text draft 7", "spec/MIR-text-draft-7.md"),
    ("Text draft 8", "spec/MIR-text-draft-8.md"),
    ("Text draft 9", "spec/MIR-text-draft-9.md"),
    ("Text draft 10", "spec/MIR-text-draft-10.md"),
    ("Text draft 11", "spec/MIR-text-draft-11.md"),
];

/// The Money draft a payment is written under, for the vector that holds
/// one (its payload is no concern of the checker's: an act of another
/// specification).
pub const MONEY_FILE: &str = "spec/MIR-money-draft-14.md";

pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// A MIR's spec hash from its file in the repository (E2's recipe,
/// `Spec::mir_file_hash`).
///
/// The vectors record each file by the path it had when they were written
/// (`spec/MIR-text-draft-6.md`, …). Older versions of a core text have since
/// moved, unchanged, into `spec/archive/` (`spec/README.md`); a path no
/// longer under `spec/` is read there, so that the recorded name, and every
/// byte resting on it, stays as written.
pub fn file_hash(rel: &str) -> Hash {
    let mut path = repo_root().join(rel);
    if !path.exists() {
        if let Some(name) = rel.strip_prefix("spec/") {
            path = repo_root().join("spec/archive").join(name);
        }
    }
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{rel}: {e}"));
    Spec::mir_file_hash(&text).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The spec hash of one Text draft of [`TEXT_FILES`], by its name.
pub fn text_hash(draft: &str) -> Hash {
    let (_, f) = TEXT_FILES.iter().find(|(n, _)| *n == draft).unwrap();
    file_hash(f)
}

pub fn text_11() -> Hash {
    text_hash("Text draft 11")
}

/// Panics, saying what to do, if [`SPEC_DRAFT_26`] is not the file's.
pub fn check_spec_hash() {
    let got = file_hash(DRAFT_26_FILE);
    assert_eq!(
        hex::encode(got),
        hex::encode(SPEC_DRAFT_26),
        "{DRAFT_26_FILE} has changed: set SPEC_DRAFT_26 in core/examples/support/agreements_26.rs to its new hash, then write the vectors again"
    );
}

// ================================================================ values

pub fn hx(b: &[u8]) -> String {
    hex::encode(b)
}

/// A stand-in fingerprint for the checker's vectors: test data.
pub fn fixed(label: &str) -> Hash {
    sha256(format!("agreements-26/{label}").as_bytes())
}

/// A stand-in fingerprint for the reference payloads: the SHA-256 of the
/// ASCII label as given (`test:ana`), test data.
pub fn test_fp(label: &str) -> Hash {
    sha256(label.as_bytes())
}

pub fn b(h: &Hash) -> Value {
    Value::Bytes(h.to_vec())
}

pub fn u(n: u64) -> Value {
    Value::Uint(n)
}

pub fn arr(v: Vec<Value>) -> Value {
    Value::Array(v)
}

pub fn txt(s: &str) -> Value {
    Value::Text(s.into())
}

/// A set written in a field (E18): entries in the bytewise order of their
/// deterministic encodings, each once.
pub fn sorted_set(mut v: Vec<Value>) -> Value {
    v.sort_by_key(cbor::encode);
    v.dedup_by(|x, y| cbor::encode(x) == cbor::encode(y));
    Value::Array(v)
}

/// A socket (E7): `[cmip, params]`; `null` for a cMIP that takes none.
pub fn socket(cmip: &Hash, params: Value) -> Value {
    arr(vec![b(cmip), params])
}

/// The body (E8): `[words, socket]`, the words the Text act's act id.
pub fn body(words: &Hash, sock: Value) -> Value {
    arr(vec![b(words), sock])
}

/// A party named as a signer (E9).
pub fn party_signer(id: &Hash) -> Value {
    arr(vec![u(0), b(id)])
}

/// A role's map as encoding 2 and encoding 3 before 30 November wrote it,
/// any of its three fields left out where `None`. Keys 0 (sort) and 1
/// (`what`) are retired (encoding 3, section 2): a payload of
/// `SPEC_DRAFT_26` carrying one is rejected, E4. The grammar builder strips
/// them before signing ([`strip_retired`]); [`role`] writes the role as
/// encoding 3 gives it now.
pub fn party_role(sort: Option<u64>, what: Option<&Hash>, spot: Option<Value>) -> Value {
    let mut m = vec![];
    if let Some(s) = sort {
        m.push((u(0), u(s)));
    }
    if let Some(w) = what {
        m.push((u(1), b(w)));
    }
    if let Some(s) = spot {
        m.push((u(2), s));
    }
    arr(vec![u(1), Value::Map(m)])
}

/// The keeper field, key 8 (encoding 3, section 4): a list always, a set
/// (sorted, each keeper once). Each entry is a keeper's identifier: the
/// identity hash of the relay's operator (the MIR at 4b21bc72, Agreements,
/// §3, E6; Envelopes, rule 26). Here, test identities.
pub fn keeper(ids: &[Hash]) -> Value {
    sorted_set(ids.iter().map(b).collect())
}

/// A party named as a role (E9, E10), as encoding 3 writes it now: its map
/// holds the spot socket (key 2) and nothing else.
pub fn role(spot: Value) -> Value {
    arr(vec![u(1), Value::Map(vec![(u(2), spot)])])
}

/// An amount (encoding 3, section 4, key 22; Money draft 15's form):
/// `[unit, value]`.
pub fn amount(unit: &Hash, value: u64) -> Value {
    arr(vec![b(unit), u(value)])
}

/// A payload of `SPEC_DRAFT_26` with every retired key and value taken out
/// (encoding 3, section 2): Terms keys 10, 14, 15, 16 (the receiver,
/// `control`, `calls`, `data`), a Statement's keys 0 and 7, and a role's
/// keys 0 and 1. Terms keys 0, 1, 17 and 18 (a version, a resolving update)
/// are left: the stories that carry them are retired, and the act that
/// carries them is rejected (E4), as encoding 3 says. A Statement's key 4,
/// `for` in the form `[2, root]`, is moved to the inside's key 11.
pub fn strip_retired(type_: u64, p: P) -> P {
    let mut p = p;
    if type_ == TERMS {
        for k in [tk::RECEIVER, tk::CONTROL, tk::CALLS, tk::DATA] {
            p = p.drop(k);
        }
        if let Some((_, Value::Array(parties))) = p.0.iter().find(|(k, _)| *k == tk::PARTIES).cloned() {
            let parties = parties
                .into_iter()
                .map(|x| match x {
                    Value::Array(v) if v.len() == 2 && v[0] == u(1) => match &v[1] {
                        Value::Map(m) => arr(vec![u(1), Value::Map(m.iter().filter(|(k, _)| *k != u(0) && *k != u(1)).cloned().collect())]),
                        _ => Value::Array(v),
                    },
                    other => other,
                })
                .collect();
            p = p.set(tk::PARTIES, Value::Array(parties));
        }
    } else if type_ == STATEMENT {
        for k in sk::RETIRED {
            p = p.drop(*k);
        }
        // `for` as the older builders write it, payload key 4 `[2, root]`
        // (encoding 3, E11), is the inside's key 11 now (the MIR at
        // 4b21bc72, Agreements, §3, "`for` is one field"): moved there. Any
        // other form stays where it is written; no case written holds one
        // (`agreements_26_grammar::write` checks it).
        if let Some((_, Value::Array(w))) = p.0.iter().find(|(k, _)| *k == sk::FOR).cloned() {
            if let [Value::Uint(2), Value::Bytes(root)] = w.as_slice() {
                let root: Hash = root.as_slice().try_into().unwrap();
                p = p.drop(sk::FOR).for_(&root);
            }
        }
    }
    p
}

/// The value of a set of acts (encoding 3, "The set of acts", steps 1 to 5):
/// the act ids sorted bytewise, repeats dropped, concatenated, and hashed
/// with the set's label. Taken by the codemeister, to check: encoding 3,
/// section 11, item 1 (the label `MOR/act-set`), item 2 (the members
/// concatenated, 32 bytes after 32 bytes, nothing between; the empty set
/// the label over no bytes) and item 3 (the rule its own E-rule, E26).
pub fn set_value(ids: &[Hash]) -> Hash {
    let mut v: Vec<Hash> = ids.to_vec();
    v.sort();
    v.dedup();
    let parts: Vec<&[u8]> = v.iter().map(|h| h.as_slice()).collect();
    tagged_hash_parts(SET_LABEL, &parts)
}

// ================================================================ payloads

/// The keys of a Terms payload (encoding 3, section 4).
pub mod tk {
    pub const REPLACES: u64 = 0;
    pub const AGREEMENT: u64 = 1;
    pub const PARTIES: u64 = 2;
    pub const AUTHORS: u64 = 3;
    pub const BODY: u64 = 4;
    pub const RELIES_ON: u64 = 5;
    pub const IN_FORCE: u64 = 6;
    pub const POWERS: u64 = 7;
    pub const KEEPER: u64 = 8;
    pub const ANCHORING: u64 = 9;
    pub const RECEIVER: u64 = 10;
    pub const ENVELOPE: u64 = 11;
    pub const ENVELOPE_AT: u64 = 12;
    pub const CONDITION: u64 = 13;
    pub const CONTROL: u64 = 14;
    pub const CALLS: u64 = 15;
    pub const DATA: u64 = 16;
    pub const RESOLVES: u64 = 17;
    pub const CONTINUES: u64 = 18;
    pub const PREVIOUS: u64 = 19;
    /// The keepers' cMIP (task K9), a socket beside key 8. Taken by the
    /// codemeister, to check: encoding 3, section 11, item 15 (key 20; an
    /// empty socket is the field left out; written only beside key 8, and
    /// never on a resolving update, E19).
    pub const KEEPERS_CMIP: u64 = 20;
    /// `closing_pointer` (encoding 3, section 4, key 21): the roots, a set.
    pub const CLOSING_POINTER: u64 = 21;
    /// `amount` (encoding 3, section 4, key 22): Money draft 15's form.
    pub const AMOUNT: u64 = 22;
    /// The keys encoding 3 retires (its section 2, "Retired keys and
    /// values"): never given again under `SPEC_DRAFT_26`. Written here only
    /// in a vector that holds one on purpose, or in a record.
    pub const RETIRED: &[u64] = &[REPLACES, AGREEMENT, RECEIVER, CONTROL, CALLS, DATA, RESOLVES, CONTINUES];
}

/// The keys of a Statement payload (encoding 3, section 5).
pub mod sk {
    pub const AGREEMENT: u64 = 0;
    pub const TERMS: u64 = 1;
    pub const KIND: u64 = 2;
    pub const CONTENT: u64 = 3;
    /// Payload key 4: `for` as encoding 3 wrote it, `[2, root]` (E11).
    /// Retired by the MIR's Agreements part at 4b21bc72 (§3, the Statement's
    /// CDDL: "retired, never given again under SPEC_DRAFT_26 (section 2): 0,
    /// 5, 7; and 4, `for`, moved to the inside's key 11"): written now only
    /// in a vector that holds it on purpose. An act made for an agreement
    /// carries `for` in the inside ([`super::P::for_`]).
    pub const FOR: u64 = 4;
    pub const UNDER: u64 = 5;
    pub const PREVIOUS: u64 = 6;
    pub const ANSWERS: u64 = 7;
    pub const RELIES_ON: u64 = 8;
    pub const SETTLEMENT: u64 = 9;
    pub const RESOLVES: u64 = 10;
    pub const CONTINUES: u64 = 11;
    /// `role` (encoding 3, section 5, key 12): the role's position, only in
    /// an assent.
    pub const ROLE: u64 = 12;
    /// Retired (encoding 3, section 2): keys 0 (`agreement`) and 7 (`answers`).
    pub const RETIRED: &[u64] = &[AGREEMENT, ANSWERS];
}

/// A Statement's kinds (E15).
pub mod kind {
    pub const ASSENT: u64 = 0;
    pub const COUNTER_SIGNATURE: u64 = 1;
    pub const CONTEST: u64 = 2;
    pub const RESOLVE: u64 = 3;
}

/// Not a payload key: where [`P::for_`] holds the root of the agreement an
/// act is made for, which the builder writes at the inside's key 11.
pub const INSIDE_FOR: u64 = u64::MAX;

/// A payload: a closed map of small unsigned keys (E4). `cbor::encode`
/// sorts the keys, so the order given here is not the order written.
#[derive(Clone, Debug, Default)]
pub struct P(pub Vec<(u64, Value)>);

impl P {
    pub fn new() -> Self {
        P(vec![])
    }

    /// Set one key (replacing it where it is already set).
    pub fn set(mut self, k: u64, v: Value) -> Self {
        self.0.retain(|(x, _)| *x != k);
        self.0.push((k, v));
        self
    }

    /// Take one key out.
    pub fn drop(mut self, k: u64) -> Self {
        self.0.retain(|(x, _)| *x != k);
        self
    }

    /// The act is made for the agreement whose root is `root`: `for`, the
    /// frame's common field, at the inside's key 11 (the MIR at 4b21bc72,
    /// the frame, §4; Envelopes, §3; Agreements, §3, "`for` is one field").
    /// It is held beside the payload's keys under [`INSIDE_FOR`] and written
    /// into the inside's `for_` by [`make_full`] and the grammar's `Sc::make`,
    /// never into the payload.
    pub fn for_(self, root: &Hash) -> Self {
        self.set(INSIDE_FOR, b(root))
    }

    /// The root `for` names, where [`P::for_`] set one.
    pub fn inside_for(&self) -> Option<Hash> {
        self.0.iter().find(|(k, _)| *k == INSIDE_FOR).map(|(_, v)| match v {
            Value::Bytes(x) => <Hash>::try_from(x.as_slice()).expect("`for` at the inside's key 11 is 32 bytes"),
            _ => unreachable!(),
        })
    }

    /// The payload's entries: every key set, but [`INSIDE_FOR`], which is
    /// the inside's.
    pub fn entries(&self) -> Vec<(Value, Value)> {
        self.0.iter().filter(|(k, _)| *k != INSIDE_FOR).map(|(k, v)| (u(*k), v.clone())).collect()
    }

    /// The payload's bytes, as they stand in the act's inside.
    pub fn bytes(&self) -> Vec<u8> {
        cbor::encode(&Value::Map(self.entries()))
    }
}

/// `previous` (E17): `[]` for none, `[h]` for one.
pub fn previous(h: Option<&Hash>) -> Value {
    arr(h.into_iter().map(b).collect())
}

/// A first Terms act: one party, a signer, who is its author; the words;
/// `previous` `[]` (the author's first act within the agreement, E17).
pub fn first_terms(signer: &Hash, words: &Hash, reader: &Hash) -> P {
    P::new()
        .set(tk::PARTIES, arr(vec![party_signer(signer)]))
        .set(tk::AUTHORS, arr(vec![u(0)]))
        .set(tk::BODY, body(words, socket(reader, Value::Null)))
        .set(tk::PREVIOUS, previous(None))
}

/// An update of `root` (its version replaced being `replaces`), naming the
/// signer's act before it within the agreement.
pub fn update(base: P, replaces: &Hash, root: &Hash, prev: &Hash) -> P {
    base.set(tk::REPLACES, b(replaces)).set(tk::AGREEMENT, b(root)).set(tk::PREVIOUS, previous(Some(prev)))
}

/// A Statement of one of the four kinds of E15, as encoding 3 wrote it
/// before 30 November, key 0 (`agreement`) included; the grammar builder
/// reads key 0 to find the agreement, then strips it ([`strip_retired`]).
pub fn statement(agreement: &Hash, terms: &Hash, k: u64, prev: Option<&Hash>) -> P {
    P::new().set(sk::AGREEMENT, b(agreement)).set(sk::TERMS, b(terms)).set(sk::KIND, u(k)).set(sk::PREVIOUS, previous(prev))
}

/// A Statement as encoding 3 writes it now (section 5): `terms`, `kind`,
/// `previous`; key 0 retired.
pub fn stmt(terms: &Hash, k: u64, prev: Option<&Hash>) -> P {
    P::new().set(sk::TERMS, b(terms)).set(sk::KIND, u(k)).set(sk::PREVIOUS, previous(prev))
}

/// A Text act's payload (Text draft 11, Part three): `{0: text}`.
pub fn text_payload(s: &str) -> P {
    P::new().set(0, txt(s))
}

// ================================================================ acts

thread_local! {
    /// Each test identity's sequence, as far as it has been written.
    static SEQUENCES: RefCell<HashMap<Hash, Sequence>> = RefCell::new(HashMap::new());
}

/// Start every sequence afresh (one run of the generator writes them once).
pub fn reset() {
    SEQUENCES.with(|s| s.borrow_mut().clear());
}

/// A test identity: a stand-in identity hash, a binding, and a signing key
/// derived from its label. Test data.
#[derive(Clone)]
pub struct Tid {
    pub id: Hash,
    pub binding: Hash,
    pub key: SchnorrKey,
}

pub fn tid(label: &str) -> Tid {
    Tid {
        id: fixed(&format!("test identity {label}")),
        binding: fixed(&format!("test identity {label}/binding")),
        key: SchnorrKey::from_secret(&fixed(&format!("test identity {label}/signing secret"))).unwrap(),
    }
}

/// How an act is written: the parts of the act format a vector varies.
pub struct Make<'a> {
    pub label: &'a str,
    pub who: &'a Tid,
    pub spec: Hash,
    pub type_: u64,
    pub payload: P,
    pub public: bool,
}

/// An act written: its bytes, its act id, its content key where it is
/// private, and its payload's bytes.
#[derive(Clone)]
pub struct Made {
    pub label: String,
    pub bytes: Vec<u8>,
    pub id: Hash,
    pub key: Option<[u8; 32]>,
    pub payload: Vec<u8>,
}

impl Made {
    /// The same act, handed over without its content key.
    pub fn without_key(&self) -> Made {
        Made { key: None, ..self.clone() }
    }
}

/// Seal and sign an everyday act, the next in its signer's sequence (E1):
/// `prev` its signer's act before it (`[]` for the first), its position
/// counting from 1, its running summary over every act before it.
pub fn make(m: Make) -> Made {
    make_full(m, None)
}

/// As [`make`], the act's inside carrying `acks` (for a Text act that its
/// own Text draft makes invalid: "A text act carrying `acks` is invalid",
/// Text draft 11, Part three).
pub fn make_full(m: Make, acks: Option<Vec<Hash>>) -> Made {
    let (prev, position, summary) = SEQUENCES.with(|s| {
        let s = s.borrow();
        let q = s.get(&m.who.id);
        (q.and_then(|q| q.last().copied()), q.map_or(0, Sequence::len) + 1, q.map_or([0; 32], Sequence::summary))
    });
    let inside = Inside {
        spec: m.spec,
        type_: m.type_,
        prev: Some(prev.into_iter().collect()),
        objects: None,
        payload: m.payload.entries(),
        position: Some(position),
        summary: Some(summary),
        acks,
        refs: None,
        hint: None,
        salt: fixed(&format!("{}/salt", m.label))[..16].try_into().unwrap(),
        for_: m.payload.inside_for(),
    };
    let key = fixed(&format!("{}/content key", m.label));
    let nonce: [u8; 24] = fixed(&format!("{}/nonce", m.label))[..24].try_into().unwrap();
    let addr = Addressing { signer: Some(m.who.id), binding: Some(m.who.binding), public: m.public, to: None };
    let aux = fixed(&format!("{}/aux", m.label));
    let a = act::make(&inside, &key, &nonce, &addr, |id| m.who.key.sign(id, &aux));
    SEQUENCES.with(|s| {
        let mut s = s.borrow_mut();
        let q = s.entry(m.who.id).or_default();
        q.check_next(&inside).expect("the act is the next of its signer's sequence");
        q.append(&a.id(), &inside).unwrap();
    });
    Made { label: m.label.into(), bytes: a.encode(), id: a.id(), key: (!m.public).then_some(key), payload: m.payload.bytes() }
}

/// A public act under draft 26's spec hash.
pub fn act26(label: &str, who: &Tid, type_: u64, payload: P) -> Made {
    make(Make { label, who, spec: SPEC_DRAFT_26, type_, payload, public: true })
}

pub fn terms_act(label: &str, who: &Tid, payload: P) -> Made {
    act26(label, who, TERMS, payload)
}

pub fn statement_act(label: &str, who: &Tid, payload: P) -> Made {
    act26(label, who, STATEMENT, payload)
}

/// A Text act: type 0 under a Text draft's spec hash, its payload `{0: text}`.
pub fn text_act(label: &str, who: &Tid, spec: Hash, words: &str, public: bool) -> Made {
    make(Make { label, who, spec, type_: 0, payload: text_payload(words), public })
}

/// A payment: a Money claim (type 3, signed by the payer) under Money draft
/// 14's spec hash, its payload written by the core library's Money builder.
/// The checker reads none of it: it is an act of another specification.
pub fn payment_act(label: &str, who: &Tid, payee: &Hash, fulfils: &Hash) -> Made {
    let claim = money::Payload::Claim(money::Claim {
        rail: fixed("a rail Module (stand-in)"),
        proof: fixed("a rail's proof (stand-in)").to_vec(),
        payee: *payee,
        amount: money::Amount { unit: fixed("a unit (stand-in)"), value: 1000 },
        fulfils: *fulfils,
        disagrees: None,
        referral: None,
        refund: None,
        purchase: None,
        previous: None,
    });
    let payload = P(claim.to_map().into_iter().map(|(k, v)| (if let Value::Uint(k) = k { k } else { unreachable!() }, v)).collect());
    make(Make { label, who, spec: file_hash(MONEY_FILE), type_: claim.type_(), payload, public: true })
}


// ================================================================ the vectors

#[path = "agreements_26_checker.rs"]
mod checker;
pub use checker::*;

/// A choice of encoding 3's section 11 that earlier vectors took as the
/// codemeister's proposal: at df056f6d, encoding 3 marks each Taken or
/// Retired, on the MOR lead's answers of 30 November (to check).
pub fn taken(item: u8) -> String {
    format!("encoding 3 at df056f6d, section 11, item {item}: marked Taken or Retired there, on the MOR lead's answers of 30 November (to check)")
}

/// Write every file of `core/vectors/agreements-26/` that the builder
/// writes, under `dir`. The records in `retired/` and `waiting/` copied from
/// commit 2cff1a12 are written once, not here (the README says how).
pub fn write(dir: &Path) {
    check_spec_hash();
    reset();
    let dir = dir.join("agreements-26");
    std::fs::create_dir_all(&dir).unwrap();
    write_checker(&dir);
    write_reference(&dir);
    write_retired(&dir);
    crate::agreements_26_grammar::write(&dir);
}
