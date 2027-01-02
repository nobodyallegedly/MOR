//! The vectors of Identity (`core/vectors/identity.json`), from the text
//! (`docs/mir/next/MIR.md`): the formats of its §3, that is its fourteen types
//! and the forms they are made of; and what an act's own bytes are answered, by
//! its signature and by Identity's rules.
//!
//! Every case states, here, the answer it must get and, of a format, where the
//! fault lies; it is written only once the library gives that answer. Each case
//! outside a format has one fault. A case within its format is not said to be
//! valid; the rules' cases are apart, each with every answer against it.
//!
//! The acts are complete and signed, each as its type asks: a genesis by the
//! signing key it declares, a rotation by the chain key the owner's genesis
//! committed, any other by the signing key that genesis declares. No case rests
//! on another: each rotation is at position 1, and each everyday act begins a
//! sequence.
//!
//! Where the text gives a case no word, there is no case here. A few of these get
//! one of two words the text can be read to give.
//! `docs/mir/next/report-identity-formats.md`, part 5, lists both.

#[path = "../../tests/common/identity_reads.rs"]
mod reads;

use crate::common::{
    commit, content_key_for, identity_spec, own_home, schnorr, signing_key, slh, text_spec,
};
use mor_core::act::{self, Act, Addressing, Inside, Object, Outside, Ref, Scheme, Signature};
use mor_core::cbor::{self, Value};
use mor_core::envelopes::Version;
use mor_core::hash::{sha256, Hash, ZERO_HASH};
use mor_core::identity::{
    read_act, types, Absence, At, Audit, ChainKeyCommit, Declaration, End, Endorsement, Genesis,
    Home, HomeRule, IdentityAct, KeptTip, LinkClaim, LogSummary, Name, Objection, OtherSide,
    Receipt, Rotation, Route, Routes, SigningKey,
};
use mor_core::lock::ContentKey;
use mor_core::mmr::Mmr;
use mor_core::sig::{self, SchnorrKey, SlhKey};
use serde_json::{json, Value as J};

type Map = Vec<(Value, Value)>;

fn stand_in(label: &str) -> Hash {
    sha256(format!("mor-core identity vector: {label}").as_bytes())
}

fn h(x: &Hash) -> Value {
    Value::Bytes(x.to_vec())
}

fn short() -> Value {
    Value::Bytes(vec![0x11; 31])
}

fn list(items: &[Value]) -> Value {
    Value::Array(items.to_vec())
}

fn text(s: &str) -> Value {
    Value::Text(s.into())
}

/// The payload with field `k` holding `v`, written there if it was absent.
fn with(m: &Map, k: u64, v: Value) -> Map {
    let mut m = without(m, k);
    m.push((Value::Uint(k), v));
    m
}

fn without(m: &Map, k: u64) -> Map {
    m.iter()
        .filter(|(x, _)| *x != Value::Uint(k))
        .cloned()
        .collect()
}

/// `make` of each, in their order, made side by side: a chain key's signature
/// takes a quarter of a second. The cases are dealt in turn, since the rotations
/// stand together.
fn side_by_side<T: Sync>(all: &[T], make: impl Fn(&T) -> J + Sync) -> J {
    const THREADS: usize = 4;
    let dealt = |to| all.iter().skip(to).step_by(THREADS).map(&make);
    let dealt = &dealt;
    let mut made: Vec<_> = std::thread::scope(|s| {
        let running: Vec<_> = (0..THREADS)
            .map(|to| s.spawn(move || dealt(to).collect::<Vec<J>>()))
            .collect();
        running
            .into_iter()
            .map(|made| made.join().unwrap().into_iter())
            .collect()
    });
    (0..all.len())
        .map(|i| made[i % THREADS].next().unwrap())
        .collect()
}

// ---------------------------------------------------------------- the acts

/// An act to be made: what it carries, inside and outside, and who signs it.
#[derive(Clone)]
struct Draft {
    inside: Inside,
    outside: Addressing,
    key: Key,
    /// What becomes of the signature once it is made.
    then: Option<fn(&mut Signature)>,
}

#[derive(Clone)]
enum Key {
    Signing(SchnorrKey),
    Chain(SlhKey),
}

impl Draft {
    /// The draft with something of it changed.
    fn but(&self, change: impl FnOnce(&mut Draft)) -> Draft {
        let mut d = self.clone();
        change(&mut d);
        d
    }

    fn private(&self) -> Draft {
        self.but(|d| d.outside.public = false)
    }

    fn signed_by(&self, key: Key) -> Draft {
        self.but(|d| d.key = key)
    }

    fn then(&self, then: fn(&mut Signature)) -> Draft {
        self.but(|d| d.then = Some(then))
    }

    /// The draft locked, over the inside's bytes given.
    fn lock(&self, inside: &[u8]) -> (Outside, Vec<u8>, ContentKey) {
        let (key, nonce) = content_key_for(&self.inside, self.outside.signer, self.outside.binding);
        let (outside, locked) = act::seal_encoded(inside, &key, &nonce, &self.outside);
        (outside, locked, key)
    }

    fn id(&self) -> Hash {
        self.lock(&self.inside.encode()).0.act_id()
    }

    /// The act, and the key that opens it.
    fn make(&self) -> (Act, ContentKey) {
        self.make_over(&self.inside.encode())
    }

    fn make_over(&self, inside: &[u8]) -> (Act, ContentKey) {
        let (outside, locked, key) = self.lock(inside);
        let id = outside.act_id();
        let mut signature = match &self.key {
            Key::Signing(k) => k.sign(&id, &[0; 32]),
            Key::Chain(k) => k.sign(&id, None),
        };
        if let Some(then) = self.then {
            then(&mut signature);
        }
        let act = Act {
            outside,
            locked,
            signature,
        };
        (act, key)
    }
}

/// The one test identity: the signing key its genesis binds, and the chain key it
/// commits.
struct Owner {
    id: Hash,
    signing: SchnorrKey,
    chain: SlhKey,
}

/// Its keys of generation 0 are its genesis's, those of generation 1 every
/// rotation's.
const OWNER: &str = "identity vectors: an owner";

impl Owner {
    /// The identity, and its genesis.
    fn new() -> (Self, Act) {
        let mut owner = Owner {
            id: ZERO_HASH,
            signing: schnorr(OWNER, 0),
            chain: slh(OWNER, 0),
        };
        let genesis = IdentityAct::Genesis(owner.genesis());
        let (genesis, _) = owner.act("the owner's genesis", &genesis).make();
        owner.id = genesis.id();
        (owner, genesis)
    }

    /// An act as its type asks it to be made, but for its payload.
    fn draft(&self, name: &str, type_: u64, payload: Map) -> Draft {
        let everyday = !matches!(type_, types::GENESIS | types::ROTATION);
        Draft {
            inside: Inside {
                spec: identity_spec(),
                type_,
                prev: everyday.then(Vec::new),
                objects: None,
                payload,
                position: everyday.then_some(1),
                summary: everyday.then_some(ZERO_HASH),
                acks: None,
                refs: None,
                hint: None,
                salt: stand_in(&format!("salt, {name}"))[..16].try_into().unwrap(),
                for_: None,
            },
            outside: Addressing {
                signer: (type_ != types::GENESIS).then_some(self.id),
                binding: everyday.then_some(self.id),
                public: true,
                to: None,
            },
            key: if type_ == types::ROTATION {
                Key::Chain(self.chain.clone())
            } else {
                Key::Signing(self.signing.clone())
            },
            then: None,
        }
    }

    fn act(&self, name: &str, act: &IdentityAct) -> Draft {
        self.draft(name, act.type_(), act.to_map().unwrap())
    }

    /// A genesis of the fields it must have.
    fn genesis(&self) -> Genesis {
        Genesis {
            signing_key: signing_key(&self.signing),
            chain_key: commit(&self.chain),
            homes: vec![own_home()],
            rule: None,
            declarations: None,
            audit: None,
        }
    }

    /// The first rotation, of the fields it must have, keeping nothing.
    fn rotation(&self) -> Rotation {
        Rotation {
            prev: self.id,
            position: 1,
            signing_key: signing_key(&schnorr(OWNER, 1)),
            chain_key: commit(&slh(OWNER, 1)),
            kept: vec![],
            disowned: None,
            homes: None,
            rule: None,
            declarations: None,
            audit: None,
            homeless: false,
            closure: false,
        }
    }
}

/// One entry of `objects`.
fn one(chain: Hash, predecessor: Hash) -> Option<Vec<Object>> {
    Some(vec![Object { chain, predecessor }])
}

/// A home of the operator named.
fn home_of(operator: &str) -> Home {
    Home {
        operator: Some(stand_in(operator)),
        hint: "https://home.example".into(),
    }
}

fn account() -> OtherSide {
    OtherSide {
        protocol: "example".into(),
        identifier: b"an account".to_vec(),
    }
}

fn declared(kind: u64, value: Option<Value>) -> Declaration {
    Declaration {
        spec: stand_in("a specification"),
        kind,
        value,
    }
}

// ---------------------------------------------------------------- the formats

/// A case of the formats, and where its one fault lies, if it has one.
struct Format {
    name: String,
    draft: Draft,
    fault: Option<At>,
}

/// A field as the text's table has it: its number, its name, its kind, and
/// whether it is required.
type Field = (u64, &'static str, Kind, bool);

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Hash,
    Uint,
    Bytes,
    Text,
    /// A form of §3, or a list.
    Form,
    /// The same, or `null`.
    FormOrNull,
    /// The value true alone.
    True,
}
use Kind::*;

impl Kind {
    /// Values of another kind or, of a hash, of another length.
    fn not(self) -> Vec<(&'static str, Value)> {
        let other = |v| ("of the wrong kind", v);
        match self {
            Hash => vec![other(Value::Uint(7)), ("of 31 bytes", short())],
            Uint => vec![other(Value::Nint(0))],
            Bytes => vec![other(text("a text string"))],
            Text => vec![other(Value::Bytes(b"a byte string".to_vec()))],
            Form | FormOrNull => vec![other(h(&stand_in("a hash where a form is asked")))],
            True => vec![("written as false", Value::Bool(false))],
        }
    }
}

struct Formats<'a> {
    owner: &'a Owner,
    all: Vec<Format>,
}

impl Formats<'_> {
    fn within(&mut self, name: &str, act: IdentityAct, objects: Option<Vec<Object>>) -> Hash {
        let draft = self.owner.act(name, &act);
        self.push(name, draft, objects, None)
    }

    fn outside(
        &mut self,
        name: &str,
        type_: u64,
        payload: Map,
        objects: &Option<Vec<Object>>,
        at: At,
    ) {
        let draft = self.owner.draft(name, type_, payload);
        self.push(name, draft, objects.clone(), Some(at));
    }

    fn push(
        &mut self,
        name: &str,
        draft: Draft,
        objects: Option<Vec<Object>>,
        fault: Option<At>,
    ) -> Hash {
        let draft = draft.but(|d| d.inside.objects = objects);
        let id = draft.id();
        self.all.push(Format {
            name: name.into(),
            draft,
            fault,
        });
        id
    }

    /// The ways of falling outside that every type has: a required field missing,
    /// an optional one `null` where its form is not `/ null`, a field of another
    /// kind, and keys the format does not list. `full` writes every field.
    fn closed(
        &mut self,
        what: &str,
        full: &IdentityAct,
        objects: &Option<Vec<Object>>,
        fields: &[Field],
        unlisted: &[u64],
    ) {
        let (type_, m) = (full.type_(), full.to_map().unwrap());
        for &(k, name, kind, required) in fields {
            let at = At::Field(k);
            let field = |how: &str| format!("{what}: `{name}` {how}");
            if required {
                self.outside(&field("missing"), type_, without(&m, k), objects, at);
            } else if kind != FormOrNull {
                let m = with(&m, k, Value::Null);
                self.outside(&field("written as null"), type_, m, objects, at);
            }
            for (how, v) in kind.not() {
                self.outside(&field(how), type_, with(&m, k, v), objects, at);
            }
        }
        for &k in unlisted {
            let name = format!("{what}: a key the format does not list, {k}");
            let m = with(&m, k, h(&stand_in("a value at an unlisted key")));
            self.outside(&name, type_, m, objects, At::Field(k));
        }
        for (kind, key) in [
            ("a text string", text("text")),
            ("a negative integer", Value::Nint(0)),
        ] {
            let mut m = m.clone();
            m.push((key, Value::Uint(0)));
            let name = format!("{what}: a key that is {kind}");
            self.outside(&name, type_, m, objects, At::Key);
        }
    }
}

fn formats(owner: &Owner) -> J {
    let mut f = Formats { owner, all: vec![] };
    let none = &None;
    let operator = stand_in("an operator's identity");
    let rotation = one(owner.id, stand_in("a homeless rotation"));

    // ---- genesis
    let full = IdentityAct::Genesis(Genesis {
        homes: vec![
            own_home(),
            home_of("an operator"),
            home_of("another operator"),
        ],
        rule: Some(HomeRule::Threshold(2)),
        declarations: Some(vec![
            declared(0, Some(Value::Uint(7))),
            declared(
                1,
                Some(list(&[Value::Bool(true), text("a value of any kind")])),
            ),
        ]),
        audit: Some(Audit {
            threshold: 1,
            auditors: vec![stand_in("an auditor"), stand_in("another auditor")],
        }),
        ..owner.genesis()
    });
    f.within(
        "genesis: the three fields it must have",
        IdentityAct::Genesis(owner.genesis()),
        None,
    );
    f.within("genesis: every field", full.clone(), None);
    let fields = [
        (0, "signing key", Form, true),
        (1, "chain key", Form, true),
        (2, "homes", Form, true),
        (3, "home rule", Form, false),
        (4, "declarations", Form, false),
        (5, "audit", Form, false),
    ];
    f.closed("genesis", &full, none, &fields, &[6]);
    let twice = |a: Option<Value>, b: Option<Value>| {
        list(&[
            declared(0, a).to_value(),
            declared(1, None).to_value(),
            declared(0, b).to_value(),
        ])
    };
    let m = full.to_map().unwrap();
    for (name, k, v) in [
        ("`homes` empty", 2, list(&[])),
        ("`declarations` empty", 4, list(&[])),
        (
            "one pair of specification and kind twice, with two values",
            4,
            twice(Some(Value::Uint(1)), Some(Value::Uint(2))),
        ),
        (
            "one pair of specification and kind twice, once as null",
            4,
            twice(Some(Value::Uint(1)), None),
        ),
        (
            "its second home outside `home`",
            2,
            list(&[own_home().to_value(), list(&[Value::Null])]),
        ),
    ] {
        let name = format!("genesis: {name}");
        f.outside(&name, types::GENESIS, with(&m, k, v), none, At::Field(k));
    }

    // ---- home receipt
    let receipt = Receipt {
        identity: owner.id,
        act: owner.id,
        position: 0,
        log_position: 12,
    };
    f.within(
        "home receipt: of a genesis",
        IdentityAct::Receipt(receipt),
        None,
    );
    let of_rotation = IdentityAct::Receipt(Receipt {
        act: stand_in("a rotation"),
        position: 1,
        log_position: 13,
        ..receipt
    });
    f.within("home receipt: of a rotation", of_rotation.clone(), None);
    let fields = [
        (0, "identity", Hash, true),
        (1, "act", Hash, true),
        (2, "position", Uint, true),
        (3, "log position", Uint, true),
    ];
    f.closed("home receipt", &of_rotation, none, &fields, &[4]);

    // ---- routes
    let route = |scope, hint: &str, kind| Route {
        scope,
        hints: vec![hint.into()],
        kind,
    };
    let first = f.within(
        "routes: version 1, an outbox for everything",
        IdentityAct::Routes(Routes {
            version: Version {
                version: 1,
                previous: None,
            },
            routes: vec![route(None, "https://out.example", 0)],
        }),
        None,
    );
    let spec = Some(stand_in("a specification"));
    let second = IdentityAct::Routes(Routes {
        version: Version {
            version: 2,
            previous: Some(first),
        },
        routes: vec![
            route(spec, "https://out.example", 0),
            route(spec, "https://in.example", 1),
            Route {
                hints: vec![
                    "https://in.example".into(),
                    "https://also-in.example".into(),
                ],
                ..route(None, "", 1)
            },
        ],
    });
    f.within(
        "routes: version 2, naming the one it replaces, with inboxes",
        second.clone(),
        None,
    );
    f.within(
        "routes: no route",
        IdentityAct::Routes(Routes {
            version: Version {
                version: 1,
                previous: None,
            },
            routes: vec![],
        }),
        None,
    );
    let fields = [
        (0, "version", Uint, true),
        (1, "previous", Hash, false),
        (2, "routes", Form, true),
    ];
    f.closed("routes", &second, none, &fields, &[3]);
    let hints = list(&[text("https://out.example")]);
    let m = second.to_map().unwrap();
    for (name, entry) in [
        (
            "the outbox kind written, as 0",
            list(&[Value::Null, hints.clone(), Value::Uint(0)]),
        ),
        (
            "a kind of route that is not given, 2",
            list(&[Value::Null, hints, Value::Uint(2)]),
        ),
        (
            "a route with no hint",
            list(&[Value::Null, list(&[]), Value::Uint(1)]),
        ),
    ] {
        let name = format!("routes: {name}");
        let m = with(&m, 2, list(&[entry]));
        f.outside(&name, types::ROUTES, m, none, At::Field(2));
    }

    // ---- name, name withdrawal
    let claimed = IdentityAct::Name(Name {
        name: "Nobody, allegedly".into(),
        naming: stand_in("a naming cMIP"),
    });
    let name = f.within("name", claimed.clone(), None);
    let fields = [(0, "name", Text, true), (1, "naming", Hash, true)];
    f.closed("name", &claimed, none, &fields, &[2]);
    let act = IdentityAct::NameWithdrawal;
    let of_name = one(owner.id, name);
    f.within("name withdrawal", act.clone(), of_name.clone());
    f.closed("name withdrawal", &act, &of_name, &[], &[0]);

    // ---- link claim, confirmation, termination
    let claim = f.within(
        "link claim: to a MOR identity, with no proof",
        IdentityAct::LinkClaim(LinkClaim {
            other_side: OtherSide {
                protocol: OtherSide::MOR.into(),
                identifier: stand_in("another identity").to_vec(),
            },
            proof: None,
        }),
        None,
    );
    let proven = IdentityAct::LinkClaim(LinkClaim {
        other_side: account(),
        proof: Some(b"a proof, test bytes".to_vec()),
    });
    f.within(
        "link claim: to an account on another protocol, with its proof",
        proven.clone(),
        None,
    );
    let fields = [(0, "other side", Form, true), (1, "proof", Bytes, false)];
    f.closed("link claim", &proven, none, &fields, &[2]);
    let of_claim = one(owner.id, claim);
    for (what, act) in [
        ("link confirmation", IdentityAct::LinkConfirmation),
        ("link termination", IdentityAct::LinkTermination),
    ] {
        f.within(what, act.clone(), of_claim.clone());
        f.closed(what, &act, &of_claim, &[], &[0]);
    }

    // ---- log summary, cosignature
    let size = 13;
    let root = stand_in("the root of a home's log");
    let summary = f.within(
        "log summary: the first",
        IdentityAct::LogSummary(LogSummary {
            size,
            root,
            prev: None,
        }),
        None,
    );
    let later = IdentityAct::LogSummary(LogSummary {
        size: size + 1,
        root: stand_in("the root of a longer log"),
        prev: Some(summary),
    });
    f.within("log summary: naming the one before it", later.clone(), None);
    let fields = [
        (0, "size", Uint, true),
        (1, "root", Hash, true),
        (2, "prev", Hash, false),
    ];
    f.closed("log summary", &later, none, &fields, &[3]);
    let act = IdentityAct::Cosignature;
    let of_summary = one(owner.id, summary);
    f.within("cosignature", act.clone(), of_summary.clone());
    f.closed("cosignature", &act, &of_summary, &[], &[0]);

    // ---- objection, absence statement, escape endorsement
    let objection = IdentityAct::Objection(Objection { identity: owner.id });
    f.within("objection", objection.clone(), rotation.clone());
    let fields = [(0, "identity", Hash, true)];
    f.closed("objection", &objection, &rotation, &fields, &[1]);
    let absence = |last_summary| {
        IdentityAct::Absence(Absence {
            operator,
            last_summary,
        })
    };
    f.within(
        "absence statement: no summary of the home seen",
        absence(None),
        rotation.clone(),
    );
    let seen = absence(Some(summary));
    f.within(
        "absence statement: naming the last summary seen",
        seen.clone(),
        rotation.clone(),
    );
    let fields = [
        (0, "operator", Hash, true),
        (1, "last summary", Hash, false),
    ];
    f.closed("absence statement", &seen, &rotation, &fields, &[2]);
    f.within(
        "escape endorsement: abandoning nothing",
        IdentityAct::Endorsement(Endorsement { abandoned: None }),
        rotation.clone(),
    );
    let endorsement = IdentityAct::Endorsement(Endorsement {
        abandoned: Some(vec![stand_in("a rotation"), stand_in("its rival")]),
    });
    f.within(
        "escape endorsement: abandoning two rotations",
        endorsement.clone(),
        rotation.clone(),
    );
    let fields = [(0, "abandoned", Form, false)];
    f.closed("escape endorsement", &endorsement, &rotation, &fields, &[1]);
    f.outside(
        "escape endorsement: `abandoned` empty",
        types::ESCAPE_ENDORSEMENT,
        vec![(Value::Uint(0), list(&[]))],
        &rotation,
        At::Field(0),
    );
    let two = rotation.iter().flatten().chain(rotation.iter().flatten());
    let two = Some(two.copied().collect::<Vec<_>>());
    for (what, act) in [
        ("objection", &objection),
        ("absence statement", &seen),
        ("escape endorsement", &endorsement),
    ] {
        for (how, objects) in [("no entry", none), ("two entries", &two)] {
            let name = format!("{what}: {how} in `objects`");
            let m = act.to_map().unwrap();
            f.outside(&name, act.type_(), m, objects, At::Objects);
        }
    }

    // ---- rotation
    let full = IdentityAct::Rotation(Rotation {
        kept: vec![KeptTip {
            act: name,
            position: 1,
            summary: Mmr::from_ids(&[name]).root(),
        }],
        disowned: Some(vec![name]),
        homes: Some(vec![home_of("an operator"), home_of("another operator")]),
        rule: Some(Some(HomeRule::Authoritative(1))),
        declarations: Some(vec![
            declared(0, None),
            declared(1, Some(Value::Uint(7))),
            End::Transfer(account()).to_declaration(&identity_spec()),
        ]),
        audit: Some(Some(Audit {
            threshold: 1,
            auditors: vec![stand_in("an auditor")],
        })),
        homeless: true,
        closure: true,
        ..owner.rotation()
    });
    f.within(
        "rotation: the five fields it must have",
        IdentityAct::Rotation(owner.rotation()),
        None,
    );
    f.within("rotation: every field", full.clone(), None);
    f.within(
        "rotation: `home rule` and `audit` written as null, which removes them",
        IdentityAct::Rotation(Rotation {
            rule: Some(None),
            audit: Some(None),
            ..owner.rotation()
        }),
        None,
    );
    let fields = [
        (0, "prev", Hash, true),
        (1, "position", Uint, true),
        (2, "signing key", Form, true),
        (3, "chain key", Form, true),
        (4, "kept", Form, true),
        (5, "disowned", Form, false),
        (6, "homes", Form, false),
        (7, "home rule", FormOrNull, false),
        (8, "declarations", Form, false),
        (10, "audit", FormOrNull, false),
        (11, "homeless", True, false),
        (12, "closure", True, false),
    ];
    f.closed("rotation", &full, none, &fields, &[13]);
    let m = full.to_map().unwrap();
    for (name, k, v) in [
        (
            "a key the format does not list, 9, holding a successor as an older draft wrote it",
            9,
            account().to_value(),
        ),
        ("`disowned` empty", 5, list(&[])),
        ("`homes` empty", 6, list(&[])),
        ("`declarations` empty", 8, list(&[])),
        (
            "one pair of specification and kind twice",
            8,
            twice(Some(Value::Uint(1)), Some(Value::Uint(1))),
        ),
    ] {
        let name = format!("rotation: {name}");
        f.outside(&name, types::ROTATION, with(&m, k, v), none, At::Field(k));
    }

    // ---- types that are not written, and one Identity does not define
    // As an older draft wrote a chain signature: the chain act before it, its
    // position, the commitment of the next chain key, and the act it signs.
    let r = owner.rotation();
    let chain_signature = vec![
        (Value::Uint(0), h(&r.prev)),
        (Value::Uint(1), Value::Uint(r.position)),
        (Value::Uint(2), r.chain_key.to_value()),
        (Value::Uint(3), h(&stand_in("an act a chain key signs"))),
    ];
    for (t, why, payload) in [
        (11, "not written, and never reused", vec![]),
        (types::WITNESS, "not written, and never reused", vec![]),
        (
            types::CHAIN_SIGNATURE,
            "not written, and never reused, holding what an older draft wrote",
            chain_signature,
        ),
        (17, "which Identity does not define", vec![]),
    ] {
        f.outside(&format!("type {t}, {why}"), t, payload, none, At::Type(t));
    }

    let mut out = side_by_side(&f.all, |Format { name, draft, fault }| {
        let (act, _) = draft.make();
        let inside = act.open(None).unwrap();
        let got = read_act(&identity_spec(), &inside).unwrap();
        assert_eq!(got.as_ref().err().map(|e| e.at), *fault, "{name}: {got:?}");
        let mut case = case(name, draft, &act);
        match got {
            Ok(read) => {
                case["verdict"] = json!("within its format");
                case["reads"] = reads::act(&read);
            }
            Err(e) => {
                case["verdict"] = json!("not an Identity act");
                case["at"] = reads::at(&e);
            }
        }
        case
    });

    // ---- no act at all: refused before any format is read
    let mut no_act = |name: &str, draft: &Draft, act: &Act| {
        let mut case = case(name, draft, act);
        case["verdict"] = json!("not an act");
        out.as_array_mut().unwrap().push(case);
    };
    let name = "home receipt: field 1 written twice";
    let twice = owner.act(name, &of_rotation);
    let mut bytes = twice.inside.encode();
    let field = [&[0x00, 0x58, 0x20][..], &owner.id[..]].concat();
    let at = bytes.windows(field.len()).position(|x| x == field).unwrap();
    bytes[at] = 1;
    let (act, _) = twice.make_over(&bytes);
    let duplicate = act::ActError::Cbor(cbor::CborError::DuplicateMapKey);
    assert_eq!(act.open(None), Err(duplicate));
    no_act(name, &twice, &act);
    let name = "home receipt: its inside carries field 7";
    let seventh = owner
        .act(name, &of_rotation)
        .but(|d| d.inside.acks = Some(vec![owner.id]));
    let (act, _) = seventh.make();
    assert!(matches!(act.open(None), Err(act::ActError::Shape(_))));
    no_act(name, &seventh, &act);
    out
}

fn case(name: &str, draft: &Draft, act: &Act) -> J {
    json!({
        "name": name,
        "type": draft.inside.type_,
        "act": hex::encode(act.encode()),
        "id": hex::encode(act.id()),
    })
}

/// The forms on their own: the bytes of one value each.
fn forms() -> J {
    let u = Value::Uint;
    let b = |b: &[u8]| Value::Bytes(b.to_vec());
    let null = Value::Null;
    let x = h(&stand_in("a hash"));
    let y = h(&stand_in("another hash"));
    let key = b(&[0x22; 32]);
    let hint = text("https://home.example");
    let hints = list(std::slice::from_ref(&hint));
    let v = |items: &[&Value]| Value::Array(items.iter().map(|v| (*v).clone()).collect());
    let cases: Vec<(&str, &str, Value, bool)> = vec![
        ("signing-key", "a key of scheme 1", v(&[&u(1), &key]), true),
        ("signing-key", "a key of scheme 2", v(&[&u(2), &key]), true),
        ("signing-key", "a key of scheme 3", v(&[&u(3), &key]), true),
        (
            "signing-key",
            "a key of a scheme named by a hash",
            v(&[&x, &key]),
            true,
        ),
        (
            "signing-key",
            "a key of 31 bytes",
            v(&[&u(1), &short()]),
            true,
        ),
        (
            "signing-key",
            "a scheme of 31 bytes",
            v(&[&short(), &key]),
            false,
        ),
        (
            "signing-key",
            "a scheme that is a text string",
            v(&[&text("1"), &key]),
            false,
        ),
        (
            "signing-key",
            "a scheme that is a negative integer",
            v(&[&Value::Nint(0), &key]),
            false,
        ),
        (
            "signing-key",
            "a key that is a text string",
            v(&[&u(1), &text("a key")]),
            false,
        ),
        ("signing-key", "the scheme alone", v(&[&u(1)]), false),
        (
            "signing-key",
            "three items",
            v(&[&u(1), &key, &null]),
            false,
        ),
        ("signing-key", "a bare key", key.clone(), false),
        ("chain-key-commit", "of scheme 2", v(&[&u(2), &x]), true),
        ("chain-key-commit", "of scheme 1", v(&[&u(1), &x]), true),
        ("chain-key-commit", "of scheme 3", v(&[&u(3), &x]), true),
        (
            "chain-key-commit",
            "of a scheme named by a hash",
            v(&[&y, &x]),
            true,
        ),
        (
            "chain-key-commit",
            "a commitment of 31 bytes",
            v(&[&u(2), &short()]),
            false,
        ),
        (
            "chain-key-commit",
            "a scheme of 31 bytes",
            v(&[&short(), &x]),
            false,
        ),
        ("chain-key-commit", "the commitment alone", v(&[&x]), false),
        (
            "chain-key-commit",
            "three items",
            v(&[&u(2), &x, &x]),
            false,
        ),
        ("home", "an operator and a hint", v(&[&x, &hint]), true),
        (
            "home",
            "null and a hint: the identity itself",
            v(&[&null, &hint]),
            true,
        ),
        (
            "home",
            "an operator of 31 bytes",
            v(&[&short(), &hint]),
            false,
        ),
        (
            "home",
            "an operator that is a number",
            v(&[&u(0), &hint]),
            false,
        ),
        (
            "home",
            "a hint that is a byte string",
            v(&[&x, &b(b"https://home.example")]),
            false,
        ),
        ("home", "a hint that is null", v(&[&x, &null]), false),
        ("home", "the operator alone", v(&[&x]), false),
        ("home", "three items", v(&[&x, &hint, &hint]), false),
        ("home-rule", "form 0, an index", v(&[&u(0), &u(0)]), true),
        ("home-rule", "form 1, a threshold", v(&[&u(1), &u(2)]), true),
        ("home-rule", "a third form", v(&[&u(2), &u(1)]), false),
        (
            "home-rule",
            "a negative index",
            v(&[&u(0), &Value::Nint(0)]),
            false,
        ),
        (
            "home-rule",
            "the home itself in place of its index",
            v(&[&u(0), &x]),
            false,
        ),
        ("home-rule", "the form alone", v(&[&u(1)]), false),
        ("home-rule", "three items", v(&[&u(1), &u(2), &u(3)]), false),
        (
            "audit",
            "a threshold and two auditors",
            v(&[&u(1), &v(&[&x, &y])]),
            true,
        ),
        ("audit", "a threshold of 0", v(&[&u(0), &v(&[&x])]), true),
        ("audit", "no auditor", v(&[&u(0), &v(&[])]), false),
        (
            "audit",
            "an auditor of 31 bytes",
            v(&[&u(1), &v(&[&short()])]),
            false,
        ),
        ("audit", "an auditor in no list", v(&[&u(1), &x]), false),
        (
            "audit",
            "a negative threshold",
            v(&[&Value::Nint(0), &v(&[&x])]),
            false,
        ),
        ("audit", "the threshold alone", v(&[&u(1)]), false),
        ("audit", "three items", v(&[&u(1), &v(&[&x]), &u(1)]), false),
        ("declaration", "a value", v(&[&x, &u(3), &u(1500)]), true),
        (
            "declaration",
            "null, which removes the kind",
            v(&[&x, &u(3), &null]),
            true,
        ),
        (
            "declaration",
            "a floating-point value, which `any` allows",
            v(&[&x, &u(3), &Value::Float(1.5f64.to_bits())]),
            true,
        ),
        (
            "declaration",
            "a specification of 31 bytes",
            v(&[&short(), &u(3), &null]),
            false,
        ),
        (
            "declaration",
            "a kind that is a text string",
            v(&[&x, &text("a kind"), &null]),
            false,
        ),
        ("declaration", "the value left out", v(&[&x, &u(3)]), false),
        (
            "declaration",
            "four items",
            v(&[&x, &u(3), &null, &null]),
            false,
        ),
        (
            "other-side",
            "an account on a protocol",
            v(&[&text("example"), &b(b"an account")]),
            true,
        ),
        ("other-side", "a MOR identity", v(&[&text("mor"), &x]), true),
        (
            "other-side",
            "a `mor` identifier of 31 bytes, which names no MOR identity",
            v(&[&text("mor"), &short()]),
            true,
        ),
        (
            "other-side",
            "a protocol that is a byte string",
            v(&[&b(b"example"), &b(b"an account")]),
            false,
        ),
        (
            "other-side",
            "an identifier that is a text string",
            v(&[&text("example"), &text("an account")]),
            false,
        ),
        (
            "other-side",
            "the protocol alone",
            v(&[&text("example")]),
            false,
        ),
        (
            "other-side",
            "three items",
            v(&[&text("example"), &b(b"an account"), &null]),
            false,
        ),
        (
            "kept-tip",
            "an act, its position and the summary",
            v(&[&x, &u(4), &y]),
            true,
        ),
        (
            "kept-tip",
            "an act of 31 bytes",
            v(&[&short(), &u(4), &y]),
            false,
        ),
        (
            "kept-tip",
            "a negative position",
            v(&[&x, &Value::Nint(0), &y]),
            false,
        ),
        (
            "kept-tip",
            "a summary of 31 bytes",
            v(&[&x, &u(4), &short()]),
            false,
        ),
        ("kept-tip", "no summary", v(&[&x, &u(4)]), false),
        ("kept-tip", "four items", v(&[&x, &u(4), &y, &y]), false),
        (
            "route",
            "an outbox for a specification, its kind absent",
            v(&[&x, &hints]),
            true,
        ),
        (
            "route",
            "an inbox for everything else",
            v(&[&null, &hints, &u(1)]),
            true,
        ),
        ("route", "two hints", v(&[&null, &v(&[&hint, &hint])]), true),
        ("route", "kind 0 written", v(&[&x, &hints, &u(0)]), false),
        ("route", "a kind of 2", v(&[&x, &hints, &u(2)]), false),
        (
            "route",
            "a kind that is null",
            v(&[&x, &hints, &null]),
            false,
        ),
        ("route", "no hint", v(&[&x, &v(&[])]), false),
        ("route", "a hint in no list", v(&[&x, &hint]), false),
        (
            "route",
            "a hint that is a byte string",
            v(&[&x, &v(&[&b(b"https://home.example")])]),
            false,
        ),
        (
            "route",
            "a scope of 31 bytes",
            v(&[&short(), &hints]),
            false,
        ),
        ("route", "the scope alone", v(&[&x]), false),
        ("route", "four items", v(&[&x, &hints, &u(1), &u(1)]), false),
    ];
    let one = |(form, name, v, good): (&str, &str, Value, bool)| {
        let got = reads::form(form, &v);
        assert_eq!(got.is_ok(), good, "{form}, {name}: {got:?}");
        let mut case = json!({
            "form": form,
            "name": name,
            "bytes": hex::encode(cbor::encode(&v)),
            "verdict": if good { "within the form" } else { "outside the form" },
        });
        if let Ok((reads, _)) = got {
            case["reads"] = reads;
        }
        case
    };
    cases.into_iter().map(one).collect()
}

// ---------------------------------------------------------------- the rules

/// A case of the rules, and the rules that answer it, each invalid.
struct Asked {
    name: String,
    draft: Draft,
    invalid_by: Vec<&'static str>,
}

/// The spoiling of signatures.
fn under_3(s: &mut Signature) {
    s.scheme = Scheme::Founding(3);
}
fn under_a_hash(s: &mut Signature) {
    s.scheme = Scheme::Spec(stand_in("a scheme's specification"));
}
fn altered(s: &mut Signature) {
    s.sig[0] ^= 1;
}
fn a_byte_short(s: &mut Signature) {
    s.sig.pop();
}
fn a_byte_long(s: &mut Signature) {
    s.sig.push(0);
}
fn key_a_byte_long(s: &mut Signature) {
    s.key.insert(0, 2);
}

const FRAME: &str = "the frame, §3";

fn rules(owner: &Owner) -> J {
    let mut all: Vec<Asked> = vec![];
    let mut push = |name: &str, draft: Draft, invalid_by: &[&'static str]| {
        // The salt is the case's own.
        let salt = stand_in(&format!("salt, rules, {name}"))[..16].try_into();
        all.push(Asked {
            name: name.into(),
            draft: draft.but(|d| d.inside.salt = salt.unwrap()),
            invalid_by: invalid_by.to_vec(),
        });
    };
    let signing = || Key::Signing(owner.signing.clone());
    let chain = || Key::Chain(owner.chain.clone());
    let hash = Scheme::Spec(stand_in("a scheme's specification"));
    let commitment = |scheme| ChainKeyCommit {
        scheme,
        ..commit(&owner.chain)
    };
    let (a, b) = (home_of("an operator"), home_of("another operator"));
    let auditor = stand_in("an auditor");
    let ending = |end: End| Some(vec![end.to_declaration(&identity_spec())]);

    // ---- genesis
    let of = |change: &dyn Fn(&mut Genesis)| {
        let mut g = owner.genesis();
        change(&mut g);
        owner.act("", &IdentityAct::Genesis(g))
    };
    let genesis = of(&|_| {});
    push("genesis: nothing against it", genesis.clone(), &[]);
    push(
        "genesis: several homes, a rule that fits them, and an audit its auditors can meet",
        of(&|g| {
            g.homes = vec![own_home(), a.clone(), b.clone()];
            g.rule = Some(HomeRule::Threshold(2));
            g.audit = Some(Audit {
                threshold: 1,
                auditors: vec![auditor],
            });
        }),
        &[],
    );
    push(
        "genesis: `signer` on its outside",
        genesis.but(|d| d.outside.signer = Some(owner.id)),
        &["rule 1"],
    );
    push(
        "genesis: `binding` on its outside",
        genesis.but(|d| d.outside.binding = Some(owner.id)),
        &["rule 1"],
    );
    push(
        "genesis: `prev` in its inside, though empty",
        genesis.but(|d| d.inside.prev = Some(vec![])),
        &["rule 1"],
    );
    push(
        "genesis: `objects` in its inside",
        genesis.but(|d| d.inside.objects = one(owner.id, owner.id)),
        &["rule 1"],
    );
    push(
        "genesis: signed with a signing key it does not declare",
        genesis.signed_by(Key::Signing(schnorr(OWNER, 1))),
        &["rule 1"],
    );
    let declaring = |scheme, key: Vec<u8>| {
        of(&|g| {
            g.signing_key = SigningKey {
                scheme,
                key: key.clone(),
            }
        })
    };
    let chain_key = owner.chain.public().to_vec();
    push(
        "genesis: declaring a signing key of scheme 2, and signed with it",
        declaring(sig::SLH_128S, chain_key.clone()).signed_by(chain()),
        &["rule 7", "rule 1"],
    );
    push(
        "genesis: declaring a signing key of scheme 3, and signed under it",
        declaring(Scheme::Founding(3), chain_key)
            .signed_by(chain())
            .then(under_3),
        &[FRAME, "rule 1"],
    );
    push(
        "genesis: declaring a signing key of a scheme named by a hash, and signed under it",
        declaring(hash, owner.signing.public().to_vec()).then(under_a_hash),
        &[FRAME, "rule 1"],
    );
    for (what, scheme) in [
        ("scheme 1", sig::SCHNORR),
        ("scheme 3", Scheme::Founding(3)),
        ("a scheme named by a hash", hash),
    ] {
        push(
            &format!("genesis: committing a chain key of {what}"),
            of(&|g| g.chain_key = commitment(scheme)),
            &["rule 1"],
        );
    }
    for (what, homes, rule) in [
        (
            "a home rule where its homes are of one operator",
            vec![a.clone(), a.clone()],
            HomeRule::Threshold(1),
        ),
        (
            "a home rule whose index is the number of its homes",
            vec![a.clone(), b.clone()],
            HomeRule::Authoritative(2),
        ),
        (
            "a home rule whose threshold is half its operators",
            vec![a.clone(), b.clone()],
            HomeRule::Threshold(1),
        ),
        (
            "a home rule whose threshold is above its operators, one counted twice",
            vec![a.clone(), b.clone(), b.clone()],
            HomeRule::Threshold(3),
        ),
    ] {
        push(
            &format!("genesis: {what}"),
            of(&|g| {
                g.homes = homes.clone();
                g.rule = Some(rule);
            }),
            &["rule 1"],
        );
    }
    for (what, threshold, auditors) in [
        ("an audit of threshold 0", 0, vec![auditor]),
        (
            "an audit whose threshold is above its auditors, one named twice",
            2,
            vec![auditor, auditor],
        ),
    ] {
        push(
            &format!("genesis: {what}"),
            of(&|g| {
                g.audit = Some(Audit {
                    threshold,
                    auditors: auditors.clone(),
                })
            }),
            &["rule 37"],
        );
    }
    push(
        "genesis: an end",
        of(&|g| g.declarations = ending(End::NoPointer)),
        &["rule 14, The end"],
    );
    let long = [&[2][..], &owner.signing.public()].concat();
    push(
        "genesis: declaring a signing key of 33 bytes, and signed with it",
        declaring(sig::SCHNORR, long).then(key_a_byte_long),
        &["§3", "§3"],
    );
    push(
        "genesis: its signature a byte short",
        genesis.then(a_byte_short),
        &["§3"],
    );
    push(
        "genesis: its signature altered",
        genesis.then(altered),
        &["rule 5"],
    );
    push("genesis: private", genesis.private(), &["rule 56"]);
    push(
        "genesis: `signer` on its outside, and an audit of threshold 0",
        of(&|g| {
            g.audit = Some(Audit {
                threshold: 0,
                auditors: vec![auditor],
            })
        })
        .but(|d| d.outside.signer = Some(owner.id)),
        &["rule 1", "rule 37"],
    );

    // ---- rotation
    let of = |change: &dyn Fn(&mut Rotation)| {
        let mut r = owner.rotation();
        change(&mut r);
        owner.act("", &IdentityAct::Rotation(r))
    };
    let rotation = of(&|_| {});
    push("rotation: nothing against it", rotation.clone(), &[]);
    push(
        "rotation: what is not read on one: `objects`, a position, a summary, `refs`, a hint and `to`",
        rotation.but(|d| {
            d.inside.objects = one(owner.id, owner.id);
            d.inside.position = Some(5);
            d.inside.summary = Some(stand_in("a summary"));
            d.inside.refs = Some(vec![Ref::Act(stand_in("an act referred to"))]);
            d.inside.hint = Some("a hint".into());
            d.outside.to = Some(vec![stand_in("a recipient")]);
        }),
        &[],
    );
    push(
        "rotation: no `signer`",
        rotation.but(|d| d.outside.signer = None),
        &["rule 8"],
    );
    push(
        "rotation: `binding` on its outside",
        rotation.but(|d| d.outside.binding = Some(owner.id)),
        &["rule 8"],
    );
    push(
        "rotation: `prev` in its inside",
        rotation.but(|d| d.inside.prev = Some(vec![owner.id])),
        &["rule 8"],
    );
    push("rotation: position 0", of(&|r| r.position = 0), &["rule 8"]);
    push(
        "rotation: signed with the signing key",
        rotation.signed_by(signing()),
        &["rule 6", "rule 8"],
    );
    push(
        "rotation: signed under scheme 3",
        rotation.then(under_3),
        &[FRAME, "rule 8"],
    );
    push(
        "rotation: signed under a scheme named by a hash",
        rotation.then(under_a_hash),
        &[FRAME, "rule 8"],
    );
    for (what, scheme) in [
        ("scheme 2", sig::SLH_128S),
        ("scheme 3", Scheme::Founding(3)),
        ("a scheme named by a hash", hash),
    ] {
        push(
            &format!("rotation: binding a signing key of {what}"),
            of(&|r| r.signing_key.scheme = scheme),
            &["rule 8"],
        );
    }
    for (what, scheme) in [
        ("scheme 1", sig::SCHNORR),
        ("scheme 3", Scheme::Founding(3)),
        ("a scheme named by a hash", hash),
    ] {
        push(
            &format!("rotation: committing a chain key of {what}"),
            of(&|r| r.chain_key.scheme = scheme),
            &["rule 8"],
        );
    }
    let itself = Home {
        operator: Some(owner.id),
        ..a.clone()
    };
    for (what, homes, rule, by) in [
        (
            "new homes and a home rule that fits them",
            vec![a.clone(), b.clone()],
            HomeRule::Threshold(2),
            &[][..],
        ),
        (
            "new homes and a home rule that does not fit them",
            vec![a.clone(), b.clone()],
            HomeRule::Threshold(1),
            &["rule 8"],
        ),
        (
            "a home rule where null and the identity itself are its homes, one operator",
            vec![own_home(), itself],
            HomeRule::Authoritative(0),
            &["rule 8"],
        ),
    ] {
        push(
            &format!("rotation: {what}"),
            of(&|r| {
                r.homes = Some(homes.clone());
                r.rule = Some(Some(rule));
            }),
            by,
        );
    }
    push(
        "rotation: homeless, with new homes",
        of(&|r| {
            r.homeless = true;
            r.homes = Some(vec![a.clone()]);
        }),
        &[],
    );
    push(
        "rotation: homeless, with no new homes",
        of(&|r| r.homeless = true),
        &["rule 8"],
    );
    push(
        "rotation: an audit of threshold 0",
        of(&|r| {
            r.audit = Some(Some(Audit {
                threshold: 0,
                auditors: vec![auditor],
            }))
        }),
        &["rule 37"],
    );
    push(
        "rotation: binding a signing key of 31 bytes",
        of(&|r| r.signing_key.key.truncate(31)),
        &["§3"],
    );
    for (what, end) in [
        ("an end with no pointer", End::NoPointer),
        ("an end, the transfer", End::Transfer(account())),
        (
            "an end whose protocol is MOR",
            End::Transfer(OtherSide {
                protocol: OtherSide::MOR.into(),
                identifier: stand_in("another identity").to_vec(),
            }),
        ),
    ] {
        push(
            &format!("rotation: {what}"),
            of(&|r| r.declarations = ending(end.clone())),
            &[],
        );
    }
    for (what, value) in [
        ("false", Value::Bool(false)),
        ("a number", Value::Uint(1)),
        (
            "an account of three items",
            list(&[text("example"), Value::Bytes(vec![1]), Value::Uint(0)]),
        ),
    ] {
        push(
            &format!("rotation: an end whose value is {what}"),
            of(&|r| {
                let mut end = End::NoPointer.to_declaration(&identity_spec());
                end.value = Some(value.clone());
                r.declarations = Some(vec![end]);
            }),
            &["type 1"],
        );
    }
    push(
        "rotation: its signature a byte short",
        rotation.then(a_byte_short),
        &["§3"],
    );
    push(
        "rotation: signed with a chain key of 33 bytes",
        rotation.then(key_a_byte_long),
        &["§3"],
    );
    push(
        "rotation: its signature altered",
        rotation.then(altered),
        &["rule 5"],
    );
    push("rotation: private", rotation.private(), &["rule 56"]);

    // ---- every other type
    let of_genesis = IdentityAct::Receipt(Receipt {
        identity: owner.id,
        act: owner.id,
        position: 0,
        log_position: 0,
    });
    let receipt = owner.act("", &of_genesis);
    push("home receipt: nothing against it", receipt.clone(), &[]);
    push(
        "home receipt: no `signer`",
        receipt.but(|d| d.outside.signer = None),
        &["§3"],
    );
    push(
        "home receipt: no `binding`",
        receipt.but(|d| d.outside.binding = None),
        &["§3"],
    );
    push(
        "home receipt: no `prev`",
        receipt.but(|d| d.inside.prev = None),
        &["§3"],
    );
    push(
        "home receipt: signed with the chain key",
        receipt.signed_by(chain()),
        &["rule 7"],
    );
    push(
        "home receipt: signed under scheme 3",
        receipt.then(under_3),
        &[FRAME],
    );
    push(
        "home receipt: signed under a scheme named by a hash",
        receipt.then(under_a_hash),
        &[FRAME],
    );
    push(
        "home receipt: signed with a key of 33 bytes",
        receipt.then(key_a_byte_long),
        &["§3"],
    );
    push(
        "home receipt: its signature a byte long",
        receipt.then(a_byte_long),
        &["§3"],
    );
    push(
        "home receipt: its signature altered",
        receipt.then(altered),
        &["rule 5"],
    );
    let routes = |version, previous| {
        IdentityAct::Routes(Routes {
            version: Version { version, previous },
            routes: vec![],
        })
    };
    let before = Some(stand_in("the routes act before"));
    for (what, version, previous, by) in [
        ("version 1", 1, None, &[][..]),
        ("version 2, naming the one it replaces", 2, before, &[]),
        ("version 0", 0, None, &["type 3"]),
        ("version 1 with `previous`", 1, before, &["type 3"]),
        ("version 2 without `previous`", 2, None, &["type 3"]),
    ] {
        let draft = owner.act("", &routes(version, previous));
        push(&format!("routes: {what}"), draft, by);
    }
    let homeless = one(owner.id, stand_in("a homeless rotation"));
    for (what, act, objects, by) in [
        ("home receipt", of_genesis, &None, &["rule 56"][..]),
        ("routes", routes(1, None), &None, &["rule 56"]),
        (
            "name",
            IdentityAct::Name(Name {
                name: "Nobody, allegedly".into(),
                naming: stand_in("a naming cMIP"),
            }),
            &None,
            &["rule 56"],
        ),
        (
            "name withdrawal",
            IdentityAct::NameWithdrawal,
            &one(owner.id, stand_in("a name act")),
            &["rule 56"],
        ),
        (
            "link claim",
            IdentityAct::LinkClaim(LinkClaim {
                other_side: account(),
                proof: None,
            }),
            &None,
            &[],
        ),
        (
            "link confirmation",
            IdentityAct::LinkConfirmation,
            &one(owner.id, stand_in("a link claim")),
            &[],
        ),
        (
            "link termination",
            IdentityAct::LinkTermination,
            &one(owner.id, stand_in("a link claim")),
            &[],
        ),
        (
            "log summary",
            IdentityAct::LogSummary(LogSummary {
                size: 1,
                root: stand_in("the root of a home's log"),
                prev: None,
            }),
            &None,
            &["rule 56"],
        ),
        (
            "cosignature",
            IdentityAct::Cosignature,
            &one(owner.id, stand_in("a log summary")),
            &["rule 56"],
        ),
        (
            "objection",
            IdentityAct::Objection(Objection { identity: owner.id }),
            &homeless,
            &["rule 56"],
        ),
        (
            "absence statement",
            IdentityAct::Absence(Absence {
                operator: stand_in("an operator's identity"),
                last_summary: None,
            }),
            &homeless,
            &["rule 56"],
        ),
        (
            "escape endorsement",
            IdentityAct::Endorsement(Endorsement { abandoned: None }),
            &homeless,
            &["rule 56"],
        ),
    ] {
        let draft = owner
            .act("", &act)
            .private()
            .but(|d| d.inside.objects = objects.clone());
        push(&format!("{what}: private"), draft, by);
    }

    // ---- an act of another specification
    let of_text = owner
        .draft("", 0, vec![(Value::Uint(0), text("Hello."))])
        .but(|d| {
            d.inside.spec = text_spec();
            d.inside.prev = Some(vec![]);
            d.inside.position = Some(1);
            d.inside.summary = Some(ZERO_HASH);
            d.outside.signer = Some(owner.id);
            d.outside.binding = Some(owner.id);
        });
    push(
        "an act of Text: signed with the signing key",
        of_text.clone(),
        &[],
    );
    push(
        "an act of Text: signed with the chain key",
        of_text.signed_by(chain()),
        &["rule 7"],
    );

    side_by_side(&all, |asked| {
        let Asked {
            name,
            draft,
            invalid_by,
        } = asked;
        let (act, key) = draft.make();
        let private = !draft.outside.public;
        let inside = act.open(private.then_some(&key)).unwrap();
        let got = reads::answers(&identity_spec(), &act, &inside);
        let want = |rule: &&str| json!({ "word": "invalid", "rule": rule });
        let want: Vec<J> = invalid_by.iter().map(want).collect();
        assert_eq!(got, want, "{name}");
        let mut case = case(name, draft, &act);
        if private {
            case["key"] = json!(hex::encode(key));
        }
        case["answers"] = J::Array(got);
        if let Some(Ok(IdentityAct::Rotation(r))) = read_act(&identity_spec(), &inside) {
            if let Some(end) = reads::end(&identity_spec(), &r) {
                case["end"] = end;
            }
        }
        case
    })
}

pub fn identity_formats() -> J {
    let (owner, genesis) = Owner::new();
    json!({
        "about": "Identity, from docs/mir/next/MIR.md: the formats of its section 3, and what an act's own bytes are answered, by its signature and by Identity's rules. `acts`: complete signed acts, every one public, of the identity whose genesis is `genesis`; the geneses among them declare its signing key and commit its chain key, the rotations are signed with that chain key, every other act with that signing key, the first of a sequence of its own. No case rests on another, and which rotation counts is not asked. `verdict` is `within its format`, which says nothing of validity; `not an Identity act`; or `not an act`. `at` is where the one fault lies: a field's number (missing, not listed, or holding what the format does not admit), `type`, `key` (a key that is no unsigned integer) or `objects`. `forms`: the forms of section 3 on their own, each the bytes of one value. `reads` is what the bytes say, by the names the text gives: an absent field is not written, and a route with no `kind` is of kind 0; a scheme is a number or a fingerprint; a declaration's `value` is its CBOR, or null, which removes the kind. `rules`: acts within their formats, each with every answer its own bytes give against it: of its signature (the frame, section 3; Identity, section 3 and rule 5), and of the rules of Identity that read no other act: rule 1, and in it rule 2; rules 6 and 7, by the scheme of the signature; rule 8, as far as the rotation's own bytes go; rule 14, The end, of a genesis; rules 37 and 56; type 1's sentence on the value of an end; type 3's on its version; and section 3's on what an act carries outside and inside, and on the length of a key it declares. Each answer is one word of the frame's and the rule it is given under. Their order says nothing. An empty list is not `valid`, which these rules never say: what reads another act is not asked, nor what the frame asks of every act's `prev`. Two of the acts are of Text, whose format is not read here. `end` is what the end a rotation declares says: `no pointer`, the account it points to, or the answer it is given, which is the end's and not the rotation's. `key` opens a private act. `identity` and `text` are stand-ins, SHA-256 of a label, until the freeze; every hash that names nothing in this file is SHA-256 of a label, and every key is test data derived from a name.",
        "identity": hex::encode(identity_spec()),
        "text": hex::encode(text_spec()),
        "genesis": hex::encode(genesis.encode()),
        "acts": formats(&owner),
        "forms": forms(),
        "rules": rules(&owner),
    })
}
