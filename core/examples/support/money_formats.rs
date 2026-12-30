//! The vectors of Money (`core/vectors/money.json`), from the text
//! (`docs/mir/next/MIR.md`): the formats of its §3, that is the four types,
//! the three declarations and the forms they are made of; and the rules an
//! act's own bytes, its outside and the Text act its route names decide.
//!
//! Every case states, here, the answer it must get and, of a format, where
//! the fault lies; it is written only once the library gives that answer.
//! Each case outside a format has one fault. A case within its format is not
//! said to be valid; the rules' cases are apart, each with every answer those
//! rules give of it.
//!
//! The acts are complete and signed. Those of the formats are in one test
//! identity's one sequence, those of the rules in two others'; each
//! declaration rides on the genesis of a test identity of its own.

#[path = "../../tests/common/money_reads.rs"]
mod reads;

use crate::common::{
    commit, content_key_for, own_home, schnorr, signing_key, slh, text_spec, Person, World,
};
use mor_core::act::{self, Act, ActError, Addressing, Inside};
use mor_core::cbor::{self, Value};
use mor_core::hash::{sha256, Hash};
use mor_core::identity::{Declaration, Genesis, Payload as Id};
use mor_core::lock::ContentKey;
use mor_core::mmr::Mmr;
use mor_core::money::rules::{self, Holds, Parts, Word};
use mor_core::money::{
    kinds, read_act, read_declaration, types, Amount, At, Declared, Invoice, InvoiceEnd, Named,
    NotInForm, Paid, PayeePointer, Payload, Rail, Receipt, VaultEntry,
};
use mor_core::text::TEXT_ACT;
use serde_json::{json, Value as J};

const WITHIN: &str = "within its format";
const NOT_MONEY: &str = "not a Money act";
const NOT_AN_ACT: &str = "not an act";
const READ_AS_NONE: &str = "read as none";

/// `MONEY`'s stand-in. Its own label: the older verdict vectors hold acts of
/// an older draft's Money under another.
fn money() -> Hash {
    sha256(b"MONEY, test value until the freeze")
}

fn stand_in(label: &str) -> Hash {
    sha256(format!("mor-core money vector: {label}").as_bytes())
}

fn h(x: &Hash) -> Value {
    Value::Bytes(x.to_vec())
}

fn short() -> Value {
    Value::Bytes(vec![0x11; 31])
}

fn at_json(at: At) -> J {
    match at {
        At::Type(_) => json!("type"),
        At::Key => json!("key"),
        At::Field(n) => json!(n),
    }
}

type Map = Vec<(Value, Value)>;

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

/// The inside of an everyday act, at the next place of `p`'s sequence.
fn inside(
    p: &Person,
    name: &str,
    spec: Hash,
    type_: u64,
    payload: Map,
    for_: Option<Hash>,
) -> Inside {
    Inside {
        spec,
        type_,
        prev: Some(p.seq.last().copied().into_iter().collect()),
        objects: None,
        payload,
        position: Some(p.seq.len() as u64 + 1),
        summary: Some(Mmr::from_ids(&p.seq).root()),
        acks: None,
        refs: None,
        hint: None,
        salt: stand_in(&format!("salt, {name}"))[..16].try_into().unwrap(),
        for_,
    }
}

/// An act of `p`, sealed over `encoded`, and the key that opens it, which a
/// public act carries.
fn seal(p: &Person, inside: &Inside, encoded: &[u8], public: bool) -> (Act, ContentKey) {
    let (key, nonce) = content_key_for(inside, Some(p.id), Some(p.binding));
    let addr = Addressing {
        signer: Some(p.id),
        binding: Some(p.binding),
        public,
        to: None,
    };
    let (outside, locked) = act::seal_encoded(encoded, &key, &nonce, &addr);
    let signature = p.sign.sign(&outside.act_id(), &[0; 32]);
    let a = Act {
        outside,
        locked,
        signature,
    };
    (a, key)
}

/// The cases of the formats: every act public, so that anyone can read the
/// vector, though three of the types are private by default.
struct Acts {
    signer: Person,
    out: Vec<J>,
}

impl Acts {
    fn push(
        &mut self,
        name: &str,
        type_: u64,
        payload: Map,
        for_: Option<Hash>,
        want: Option<At>,
    ) -> Hash {
        let inside = inside(&self.signer, name, money(), type_, payload, for_);
        let (a, _) = seal(&self.signer, &inside, &inside.encode(), true);
        assert_eq!(
            a.open(None).as_ref(),
            Ok(&Inside {
                payload: ordered(&inside.payload),
                ..inside.clone()
            }),
            "{name}"
        );
        let got = read_act(&money(), &a.open(None).unwrap()).unwrap();
        assert_eq!(got.as_ref().err().map(|e| e.at), want, "{name}: {got:?}");
        let mut case = json!({
            "name": name,
            "type": type_,
            "act": hex::encode(a.encode()),
            "id": hex::encode(a.id()),
            "verdict": if want.is_none() { WITHIN } else { NOT_MONEY },
        });
        match want {
            None => case["reads"] = reads::payload(&got.unwrap()),
            Some(at) => case["at"] = at_json(at),
        }
        self.out.push(case);
        self.signer.seq.push(a.id());
        a.id()
    }

    fn within(&mut self, name: &str, p: Payload, for_: Option<Hash>) -> Hash {
        self.push(name, p.type_(), p.to_map().unwrap(), for_, None)
    }

    fn outside(&mut self, name: &str, type_: u64, payload: Map, at: At) {
        self.push(name, type_, payload, None, Some(at));
    }

    /// The ways of falling outside that every type has: each required field
    /// missing, each field of the wrong kind (and, a hash, of the wrong
    /// length), each optional field `null`, and keys the format does not list.
    fn closed(
        &mut self,
        what: &str,
        type_: u64,
        base: &Map,
        fields: &[(u64, &str, Kind)],
        required: &[u64],
        unlisted: &[u64],
    ) {
        for (k, name, kind) in fields {
            let at = At::Field(*k);
            if required.contains(k) {
                self.outside(
                    &format!("{what}: `{name}` missing"),
                    type_,
                    without(base, *k),
                    at,
                );
            } else {
                self.outside(
                    &format!("{what}: `{name}` written as null"),
                    type_,
                    with(base, *k, Value::Null),
                    at,
                );
            }
            let wrong = match kind {
                Kind::Hash => {
                    self.outside(
                        &format!("{what}: `{name}` of 31 bytes"),
                        type_,
                        with(base, *k, short()),
                        at,
                    );
                    Value::Uint(7)
                }
                Kind::Uint => Value::Nint(0),
                Kind::Bytes => Value::Text("a text string".into()),
                Kind::Form => h(&stand_in("a hash where a form is asked")),
            };
            self.outside(
                &format!("{what}: `{name}` of the wrong kind"),
                type_,
                with(base, *k, wrong),
                at,
            );
        }
        for k in unlisted {
            let m = with(base, *k, h(&stand_in("a value at an unlisted key")));
            self.outside(
                &format!("{what}: a key the format does not list, {k}"),
                type_,
                m,
                At::Field(*k),
            );
        }
        for (name, key) in [
            ("a text string", Value::Text("text".into())),
            ("a negative integer", Value::Nint(0)),
        ] {
            let mut m = base.clone();
            m.push((key, Value::Uint(0)));
            self.outside(&format!("{what}: a key that is {name}"), type_, m, At::Key);
        }
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Hash,
    Uint,
    Bytes,
    /// An `amount`, a `rail`, a `paid` or a list of rails.
    Form,
}

/// A map's entries as they come back from their encoding.
fn ordered(m: &Map) -> Map {
    match cbor::decode(&cbor::encode(&Value::Map(m.clone()))) {
        Ok(Value::Map(m)) => m,
        x => panic!("{x:?}"),
    }
}

fn acts(w: &mut World) -> J {
    let signer = w.genesis_with(
        "money vectors: a payee",
        vec![own_home()],
        None,
        None,
        None,
        2,
    );
    let genesis = w.log[0].0.encode();
    let mut a = Acts {
        signer,
        out: vec![],
    };
    let payee = a.signer.id;
    let agreement = stand_in("an agreement's root");
    let text = stand_in("a Text act");
    let payer = stand_in("a payer's identity");
    let terms = stand_in("the act of Agreements an invoice serves");
    let unit = stand_in("a unit's specification");
    let module = stand_in("a rail Module");
    let rail = |n: u8| Rail {
        module,
        address: vec![0xa0 + n; 4],
    };
    let amount = Amount { unit, value: 1500 };

    // ---- payee pointer
    let v1 = PayeePointer {
        payee,
        version: 1,
        previous: None,
        rails: vec![rail(1), rail(2)],
        text,
    };
    let first = a.within(
        "payee pointer: version 1, two rails",
        Payload::PayeePointer(v1.clone()),
        None,
    );
    let v2 = PayeePointer {
        version: 2,
        previous: Some(first),
        rails: vec![rail(3)],
        ..v1.clone()
    };
    a.within(
        "payee pointer: version 2, naming the one it replaces",
        Payload::PayeePointer(v2.clone()),
        None,
    );
    let made_for = PayeePointer {
        payee: agreement,
        ..v1.clone()
    };
    a.within(
        "payee pointer: made for an agreement, `payee` its root",
        Payload::PayeePointer(made_for),
        Some(agreement),
    );
    let t = types::PAYEE_POINTER;
    let (m1, m2) = (
        Payload::PayeePointer(v1.clone()).to_map().unwrap(),
        Payload::PayeePointer(v2).to_map().unwrap(),
    );
    let fields = [
        (0, "payee", Kind::Hash),
        (1, "version", Kind::Uint),
        (3, "rails", Kind::Form),
        (4, "text", Kind::Hash),
    ];
    a.closed("payee pointer", t, &m1, &fields, &[0, 1, 3, 4], &[5]);
    a.closed(
        "payee pointer, version 2",
        t,
        &m2,
        &[(2, "previous", Kind::Hash)],
        &[],
        &[],
    );
    for (name, version, previous) in [
        ("payee pointer: version 0", 0, None),
        ("payee pointer: version 1 with `previous`", 1, Some(first)),
        ("payee pointer: version 2 without `previous`", 2, None),
    ] {
        let p = PayeePointer {
            version,
            previous,
            ..v1.clone()
        };
        a.within(name, Payload::PayeePointer(p), None);
    }
    a.outside(
        "payee pointer: `rails` empty",
        t,
        with(&m1, 3, Value::Array(vec![])),
        At::Field(3),
    );
    let bad = Value::Array(vec![rail(1).to_value(), Value::Array(vec![h(&module)])]);
    a.outside(
        "payee pointer: its second rail outside `rail`",
        t,
        with(&m1, 3, bad),
        At::Field(3),
    );

    let twice = Value::Array([1, 2, 1].map(|n| rail(n).to_value()).to_vec());
    a.outside(
        "payee pointer: an entry twice in `rails`",
        t,
        with(&m1, 3, twice),
        At::Field(3),
    );

    // ---- invoice
    let i = Invoice {
        payee,
        amount,
        payer: Some(payer),
        serves: Some(terms),
        text: None,
    };
    let invoice = a.within(
        "invoice: to a payer, serving an act of Agreements, no `text`",
        Payload::Invoice(i),
        None,
    );
    a.within(
        "invoice: `text` alone",
        Payload::Invoice(Invoice {
            payer: None,
            serves: None,
            text: Some(text),
            ..i
        }),
        None,
    );
    a.within(
        "invoice: `text` beside `serves`",
        Payload::Invoice(Invoice {
            text: Some(text),
            ..i
        }),
        None,
    );
    a.within(
        "invoice: made for an agreement, `payee` its root",
        Payload::Invoice(Invoice {
            payee: agreement,
            ..i
        }),
        Some(agreement),
    );
    let t = types::INVOICE;
    let m = Payload::Invoice(Invoice {
        text: Some(text),
        ..i
    })
    .to_map()
    .unwrap();
    let fields = [
        (0, "payee", Kind::Hash),
        (1, "amount", Kind::Form),
        (2, "payer", Kind::Hash),
        (3, "serves", Kind::Hash),
        (4, "text", Kind::Hash),
    ];
    a.closed("invoice", t, &m, &fields, &[0, 1], &[5]);
    a.within(
        "invoice: neither `serves` nor `text`",
        Payload::Invoice(Invoice { serves: None, ..i }),
        None,
    );

    // ---- receipt
    let r = Receipt {
        rail_module: module,
        proof: b"a rail's proof, test bytes".to_vec(),
        amount,
        paid: Paid::Pointer {
            pointer: first,
            rail: 1,
        },
        answers: Some(invoice),
        text: None,
        refund_route: None,
    };
    let receipt = a.within(
        "receipt: answering an invoice, paid to a payee pointer's rail",
        Payload::Receipt(r.clone()),
        None,
    );
    let vault = Paid::Vault {
        chain_act: a.signer.binding,
        entry: 0,
    };
    a.within(
        "receipt: paid to a vault entry",
        Payload::Receipt(Receipt {
            paid: vault,
            ..r.clone()
        }),
        None,
    );
    let paid = Paid::Refund { receipt };
    a.within(
        "receipt: paid to a refund route, the receipt refunded named",
        Payload::Receipt(Receipt {
            paid,
            answers: None,
            text: Some(text),
            ..r.clone()
        }),
        None,
    );
    let full = Receipt {
        text: Some(text),
        refund_route: Some(rail(4)),
        ..r.clone()
    };
    a.within(
        "receipt: `text` beside `answers`, and a refund route",
        Payload::Receipt(full.clone()),
        None,
    );
    let t = types::RECEIPT;
    let m = Payload::Receipt(full).to_map().unwrap();
    let fields = [
        (0, "rail module", Kind::Hash),
        (1, "proof", Kind::Bytes),
        (4, "amount", Kind::Form),
        (10, "paid", Kind::Form),
        (11, "answers", Kind::Hash),
        (12, "text", Kind::Hash),
        (13, "refund route", Kind::Form),
    ];
    a.closed(
        "receipt",
        t,
        &m,
        &fields,
        &[0, 1, 4, 10],
        &[2, 3, 5, 6, 7, 8, 9, 14],
    );
    a.within(
        "receipt: neither `answers` nor `text`",
        Payload::Receipt(Receipt { answers: None, ..r }),
        None,
    );
    a.outside(
        "receipt: `paid` of a fourth case",
        t,
        with(&m, 10, Value::Array(vec![Value::Uint(3), h(&receipt)])),
        At::Field(10),
    );

    // ---- invoice end
    let e = InvoiceEnd {
        closes: invoice,
        settled_by: Some(receipt),
    };
    a.within(
        "invoice end: naming the receipt that settled the invoice",
        Payload::InvoiceEnd(e),
        None,
    );
    a.within(
        "invoice end: a close without a transaction",
        Payload::InvoiceEnd(InvoiceEnd {
            settled_by: None,
            ..e
        }),
        None,
    );
    let t = types::INVOICE_END;
    let m = Payload::InvoiceEnd(e).to_map().unwrap();
    a.closed(
        "invoice end",
        t,
        &m,
        &[(0, "closes", Kind::Hash), (1, "settled by", Kind::Hash)],
        &[0],
        &[2],
    );

    // ---- types Money does not define
    for t in [1, 3, 4, 5, 8] {
        a.outside(
            &format!("type {t}, which Money does not define"),
            t,
            m.clone(),
            At::Type(t),
        );
    }

    // ---- a key twice: refused by the encoding, before any format is read
    let name = "invoice end: field 0 written twice";
    let inside = inside(&a.signer, name, money(), t, m.clone(), None);
    let mut bytes = inside.encode();
    let end = [&[0x01, 0x58, 0x20][..], &receipt[..]].concat();
    let at = bytes.windows(end.len()).position(|x| x == end).unwrap();
    bytes[at] = 0;
    let (twice, _) = seal(&a.signer, &inside, &bytes, true);
    assert_eq!(
        twice.open(None),
        Err(act::ActError::Cbor(cbor::CborError::DuplicateMapKey))
    );
    a.out.push(json!({ "name": name, "type": t, "act": hex::encode(twice.encode()), "id": hex::encode(twice.id()), "verdict": NOT_AN_ACT }));

    json!({ "signer_genesis": hex::encode(genesis), "cases": a.out })
}

/// A genesis carrying one declaration, signed by the key it declares.
fn genesis(name: &str, d: Declaration) -> Act {
    let name = format!("money vectors, {name}");
    let (sign, chain) = (schnorr(&name, 0), slh(&name, 0, 2));
    let g = Id::Genesis(Genesis {
        signing_key: Some(signing_key(&sign)),
        chain_key: commit(&chain),
        homes: vec![own_home()],
        rule: None,
        declarations: Some(vec![d]),
        audit: None,
    });
    let inside = Inside {
        spec: crate::common::identity_spec(),
        type_: 0,
        prev: None,
        objects: None,
        payload: g.to_map(),
        position: None,
        summary: None,
        acks: None,
        refs: None,
        hint: None,
        salt: stand_in(&format!("salt, {name}"))[..16].try_into().unwrap(),
        for_: None,
    };
    let (key, nonce) = content_key_for(&inside, None, None);
    let addr = Addressing {
        signer: None,
        binding: None,
        public: true,
        to: None,
    };
    act::make(&inside, &key, &nonce, &addr, |id| sign.sign(id, &[0; 32]))
}

fn declarations() -> J {
    let mut out: Vec<J> = vec![];
    let mut push = |name: &str, kind: u64, value: Option<Value>, within: bool| {
        let d = Declaration {
            spec: money(),
            kind,
            value,
        };
        let got = read_declaration(&money(), &d).unwrap();
        assert_eq!(got.is_ok(), within, "{name}: {got:?}");
        let a = genesis(name, d);
        let mut case = json!({
            "name": name,
            "kind": kind,
            "act": hex::encode(a.encode()),
            "id": hex::encode(a.id()),
            "verdict": if within { WITHIN } else { READ_AS_NONE },
        });
        match got {
            Ok(Some(d)) => case["reads"] = reads::declared(&d),
            Ok(None) => case["reads"] = json!("removes the kind"),
            Err(e) => assert_eq!(e.kind, kind),
        }
        out.push(case);
    };
    let entry = |n: u8| VaultEntry {
        unit: stand_in("a unit's specification"),
        module: stand_in(&format!("rail Module {n}")),
        source: vec![0xb0 + n; 5],
    };
    let value = |d: Declared| d.to_declaration(&money()).unwrap().value;
    let list = |v: Vec<Value>| Some(Value::Array(v));
    let cmip = h(&stand_in("a cMIP"));

    push(
        "vault: one entry",
        kinds::VAULT,
        value(Declared::Vault(vec![entry(1)])),
        true,
    );
    push(
        "vault: two entries of one unit, on two rails",
        kinds::VAULT,
        value(Declared::Vault(vec![entry(1), entry(2)])),
        true,
    );
    push("vault: null, which removes it", kinds::VAULT, None, true);
    push("vault: no entry", kinds::VAULT, list(vec![]), false);
    push(
        "vault: an entry twice",
        kinds::VAULT,
        list([1, 2, 1].map(|n| entry(n).to_value()).to_vec()),
        false,
    );
    push(
        "vault: a map, not a list",
        kinds::VAULT,
        Some(Value::Map(vec![(
            Value::Uint(0),
            Value::Array(vec![entry(1).to_value()]),
        )])),
        false,
    );
    push(
        "vault: one entry, not in a list",
        kinds::VAULT,
        Some(entry(1).to_value()),
        false,
    );
    let mut four = vec![
        h(&entry(1).unit),
        h(&entry(1).module),
        Value::Bytes(entry(1).source),
    ];
    four.push(Value::Uint(0));
    push(
        "vault: its second entry of four items, an older draft's",
        kinds::VAULT,
        list(vec![entry(1).to_value(), Value::Array(four)]),
        false,
    );
    for (what, kind) in [
        ("routing declaration", kinds::ROUTING),
        ("custody declaration", kinds::CUSTODY),
    ] {
        let of = |params| {
            let n = Named {
                cmip: stand_in("a cMIP"),
                params,
            };
            value(if kind == kinds::ROUTING {
                Declared::Routing(n)
            } else {
                Declared::Custody(n)
            })
        };
        push(
            &format!("{what}: a cMIP that takes no parameters"),
            kind,
            of(Value::Null),
            true,
        );
        push(
            &format!("{what}: a cMIP and its parameters"),
            kind,
            of(Value::Map(vec![(
                Value::Text("limit".into()),
                Value::Uint(1000),
            )])),
            true,
        );
        push(&format!("{what}: null, which removes it"), kind, None, true);
        push(
            &format!("{what}: the parameters left out"),
            kind,
            list(vec![cmip.clone()]),
            false,
        );
        push(
            &format!("{what}: three items"),
            kind,
            list(vec![cmip.clone(), Value::Null, Value::Null]),
            false,
        );
        push(
            &format!("{what}: a cMIP named by 31 bytes"),
            kind,
            list(vec![short(), Value::Null]),
            false,
        );
        push(
            &format!("{what}: a cMIP named by a text string"),
            kind,
            list(vec![Value::Text("a cMIP".into()), Value::Null]),
            false,
        );
        push(
            &format!("{what}: a bare fingerprint"),
            kind,
            Some(cmip.clone()),
            false,
        );
    }
    for k in [1, 4] {
        push(
            &format!("kind {k}, which Money does not define"),
            k,
            list(vec![entry(1).to_value()]),
            false,
        );
        push(
            &format!("kind {k}, which Money does not define, null"),
            k,
            None,
            false,
        );
    }
    J::Array(out)
}

/// The forms on their own: the bytes of one value each.
fn forms() -> J {
    let mut out: Vec<J> = vec![];
    let read = |form: &str, v: &Value| -> Result<J, NotInForm> {
        match form {
            "amount" => Amount::decode(v).map(|x| reads::amount(&x)),
            "rail" => Rail::decode(v).map(|x| reads::rail(&x)),
            "vault-entry" => VaultEntry::decode(v).map(|x| reads::vault_entry(&x)),
            "paid" => Paid::decode(v).map(|x| reads::paid(&x)),
            _ => unreachable!(),
        }
    };
    let u = Value::Uint;
    let a = |items: &[Value]| Value::Array(items.to_vec());
    let bytes = |b: &[u8]| Value::Bytes(b.to_vec());
    let x = h(&stand_in("an act or a specification"));
    let y = h(&stand_in("a rail Module"));
    let act = x.clone();
    let cases: Vec<(&str, &str, Value, bool)> = vec![
        ("amount", "a value", a(&[x.clone(), u(1500)]), true),
        ("amount", "a value of 0", a(&[x.clone(), u(0)]), true),
        (
            "amount",
            "the largest value, 2^64 - 1",
            a(&[x.clone(), u(u64::MAX)]),
            true,
        ),
        (
            "amount",
            "a negative value",
            a(&[x.clone(), Value::Nint(0)]),
            false,
        ),
        (
            "amount",
            "a floating-point value",
            a(&[x.clone(), Value::Float(1.5f64.to_bits())]),
            false,
        ),
        (
            "amount",
            "a tagged value",
            a(&[x.clone(), Value::Tag(2, Box::new(bytes(&[1])))]),
            false,
        ),
        (
            "amount",
            "the value before the unit",
            a(&[u(1500), x.clone()]),
            false,
        ),
        (
            "amount",
            "a unit of 31 bytes",
            a(&[short(), u(1500)]),
            false,
        ),
        (
            "amount",
            "a unit named by a text string",
            a(&[Value::Text("sat".into()), u(1500)]),
            false,
        ),
        ("amount", "the unit alone", a(&[x.clone()]), false),
        (
            "amount",
            "three items",
            a(&[x.clone(), u(1500), u(0)]),
            false,
        ),
        (
            "amount",
            "a map",
            Value::Map(vec![(u(0), x.clone()), (u(1), u(1500))]),
            false,
        ),
        (
            "rail",
            "a Module and an address",
            a(&[y.clone(), bytes(b"an address")]),
            true,
        ),
        (
            "rail",
            "an empty address",
            a(&[y.clone(), bytes(b"")]),
            true,
        ),
        (
            "rail",
            "an address that is a text string",
            a(&[y.clone(), Value::Text("an address".into())]),
            false,
        ),
        (
            "rail",
            "a Module of 31 bytes",
            a(&[short(), bytes(b"an address")]),
            false,
        ),
        ("rail", "the Module alone", a(&[y.clone()]), false),
        (
            "rail",
            "three items",
            a(&[y.clone(), bytes(b"an address"), Value::Null]),
            false,
        ),
        (
            "vault-entry",
            "a unit, a Module and a source",
            a(&[x.clone(), y.clone(), bytes(b"a source")]),
            true,
        ),
        (
            "vault-entry",
            "an empty source",
            a(&[x.clone(), y.clone(), bytes(b"")]),
            true,
        ),
        (
            "vault-entry",
            "a source that is a map",
            a(&[x.clone(), y.clone(), Value::Map(vec![])]),
            false,
        ),
        (
            "vault-entry",
            "a unit of 31 bytes",
            a(&[short(), y.clone(), bytes(b"a source")]),
            false,
        ),
        (
            "vault-entry",
            "a Module of 31 bytes",
            a(&[x.clone(), short(), bytes(b"a source")]),
            false,
        ),
        (
            "vault-entry",
            "no source",
            a(&[x.clone(), y.clone()]),
            false,
        ),
        (
            "vault-entry",
            "four items",
            a(&[x.clone(), y.clone(), bytes(b"a source"), u(0)]),
            false,
        ),
        (
            "paid",
            "a payee pointer act and the rail in it",
            a(&[u(0), act.clone(), u(2)]),
            true,
        ),
        (
            "paid",
            "a chain act and the entry in it",
            a(&[u(1), act.clone(), u(0)]),
            true,
        ),
        (
            "paid",
            "the receipt refunded",
            a(&[u(2), act.clone()]),
            true,
        ),
        (
            "paid",
            "a payee pointer act and no rail",
            a(&[u(0), act.clone()]),
            false,
        ),
        (
            "paid",
            "a chain act and no entry",
            a(&[u(1), act.clone()]),
            false,
        ),
        (
            "paid",
            "a receipt refunded and a position",
            a(&[u(2), act.clone(), u(0)]),
            false,
        ),
        (
            "paid",
            "a fourth case",
            a(&[u(3), act.clone(), u(0)]),
            false,
        ),
        (
            "paid",
            "no first item telling the case",
            a(&[act.clone(), u(0)]),
            false,
        ),
        (
            "paid",
            "an act of 31 bytes",
            a(&[u(0), short(), u(0)]),
            false,
        ),
        (
            "paid",
            "a negative position",
            a(&[u(1), act.clone(), Value::Nint(0)]),
            false,
        ),
        (
            "paid",
            "the rail itself in place of its position",
            a(&[u(0), act.clone(), a(&[y.clone(), bytes(b"an address")])]),
            false,
        ),
        ("paid", "an empty array", a(&[]), false),
        ("paid", "a bare act id", act.clone(), false),
    ];
    for (form, name, v, good) in cases {
        let got = read(form, &v);
        assert_eq!(got.is_ok(), good, "{form}, {name}: {got:?}");
        let mut case = json!({
            "form": form,
            "name": name,
            "bytes": hex::encode(cbor::encode(&v)),
            "verdict": if good { "within the form" } else { "outside the form" },
        });
        if let Ok(r) = got {
            case["reads"] = r;
        }
        out.push(case);
    }
    J::Array(out)
}

/// An answer the rules must give: the word, the rule, and the act it names.
type Want = (Word, &'static str, Option<Hash>);

/// An act a verifier holds beside the one under check, with its key where it
/// is private and opened.
#[derive(Clone)]
struct Beside {
    act: Act,
    key: Option<ContentKey>,
}

/// How a rules' case is made; each case states what departs from the usual.
#[derive(Clone, Copy)]
struct How<'a> {
    by_another: bool,
    for_: Option<Hash>,
    public: bool,
    beside: Option<&'a Beside>,
}

struct Rules {
    parts: Parts,
    payee: Person,
    another: Person,
    beside: Vec<J>,
    out: Vec<J>,
}

impl Rules {
    /// An act of the payee's for the cases to hold.
    fn beside(&mut self, name: &str, spec: Hash, type_: u64, payload: Map, public: bool) -> Beside {
        let x = inside(&self.payee, name, spec, type_, payload, None);
        let (act, key) = seal(&self.payee, &x, &x.encode(), public);
        self.payee.seq.push(act.id());
        let key = (!public).then_some(key);
        let mut one = json!({
            "name": name,
            "act": hex::encode(act.encode()),
            "id": hex::encode(act.id()),
        });
        if let Some(key) = key {
            one["key"] = json!(hex::encode(key));
        }
        self.beside.push(one);
        Beside { act, key }
    }

    fn case(&mut self, name: &str, p: Payload, how: How, want: &[Want]) {
        let signer = if how.by_another {
            &mut self.another
        } else {
            &mut self.payee
        };
        let map = p.to_map().unwrap();
        let x = inside(signer, name, money(), p.type_(), map, how.for_);
        let (a, key) = seal(signer, &x, &x.encode(), how.public);
        signer.seq.push(a.id());

        let beside = how.beside.map(|b| (b.act.id(), b.act.open(b.key.as_ref())));
        let holds = |id: &Hash| match &beside {
            Some((held, Ok(x))) if held == id => Holds::Opened(x),
            Some((held, Err(ActError::NoKey))) if held == id => Holds::Unopened,
            _ => Holds::No,
        };
        let opened = a.open(Some(&key)).unwrap();
        let got = rules::check(&self.parts, &a.outside, &opened, holds);
        let got: Vec<Want> = got
            .unwrap()
            .unwrap()
            .iter()
            .map(|a| (a.word, a.rule, a.names))
            .collect();
        assert_eq!(got, want, "{name}");

        let mut case = json!({
            "name": name,
            "type": p.type_(),
            "act": hex::encode(a.encode()),
            "id": hex::encode(a.id()),
            "answers": [],
        });
        if !how.public {
            case["key"] = json!(hex::encode(key));
        }
        if let Some((id, x)) = &beside {
            case["holds"] = json!({ "id": hex::encode(id), "opened": x.is_ok() });
        }
        for (word, rule, names) in want {
            let mut answer = json!({ "word": word.as_str(), "rule": rule });
            if let Some(id) = names {
                answer["names"] = json!(hex::encode(id));
            }
            case["answers"].as_array_mut().unwrap().push(answer);
        }
        self.out.push(case);
    }
}

fn rules() -> J {
    let mut w = World::new();
    let [payee, another] = ["the payee", "another"].map(|who| {
        w.genesis_with(
            &format!("money vectors, the rules: {who}"),
            vec![own_home()],
            None,
            None,
            None,
            2,
        )
    });
    let geneses: Vec<J> = w
        .log
        .iter()
        .map(|(g, _)| json!(hex::encode(g.encode())))
        .collect();
    let id = payee.id;
    let parts = Parts {
        money: money(),
        text: text_spec(),
    };
    let mut c = Rules {
        parts,
        payee,
        another,
        beside: vec![],
        out: vec![],
    };

    let words = |s: &str| (Value::Uint(0), Value::Text(s.into()));
    let text = c.beside(
        "a Text act",
        parts.text,
        TEXT_ACT,
        vec![words("Where I am paid.")],
        true,
    );
    let private = c.beside(
        "a private Text act",
        parts.text,
        TEXT_ACT,
        vec![words("What this is for.")],
        false,
    );
    let unopened = Beside {
        key: None,
        ..private.clone()
    };
    let not_texts = [
        c.beside(
            "an act of another specification, its payload a Text act's",
            stand_in("another specification"),
            TEXT_ACT,
            vec![words("Where I am paid.")],
            true,
        ),
        c.beside(
            "an act of Text of type 1, which Text does not define",
            parts.text,
            1,
            vec![words("Where I am paid.")],
            true,
        ),
        c.beside(
            "an act of Text with a field its format does not list",
            parts.text,
            TEXT_ACT,
            vec![words("Where I am paid."), (Value::Uint(2), Value::Uint(0))],
            true,
        ),
    ];
    let no_text = &not_texts[0];

    const FRAME_4: &str = "the frame, §4";
    let invalid = |rule| (Word::Invalid, rule, None);
    let unchecked = |id| (Word::Unchecked, FRAME_4, Some(id));
    let not_valid = |id| (Word::NotValid, FRAME_4, id);

    let root = stand_in("an agreement's root");
    let not_held = stand_in("a Text act not held");
    let unit = stand_in("a unit's specification");
    let module = stand_in("a rail Module");
    let amount = Amount { unit, value: 1500 };

    // ---- payee pointer: public, its Text act held
    let how = How {
        by_another: false,
        for_: None,
        public: true,
        beside: Some(&text),
    };
    let base = PayeePointer {
        payee: id,
        version: 1,
        previous: None,
        rails: vec![Rail {
            module,
            address: vec![0xa1; 4],
        }],
        text: text.act.id(),
    };
    let pointer = Payload::PayeePointer(base.clone());
    let version = |version, previous| {
        Payload::PayeePointer(PayeePointer {
            version,
            previous,
            ..base.clone()
        })
    };
    let reaching = |text| {
        Payload::PayeePointer(PayeePointer {
            text,
            ..base.clone()
        })
    };
    let paying = |payee| {
        Payload::PayeePointer(PayeePointer {
            payee,
            ..base.clone()
        })
    };
    let previous = stand_in("the payee pointer replaced");
    c.case(
        "payee pointer: version 1, signed by its payee, its Text act held",
        pointer.clone(),
        how,
        &[],
    );
    c.case(
        "payee pointer: version 2, naming the one it replaces",
        version(2, Some(previous)),
        how,
        &[],
    );
    c.case(
        "payee pointer: version 0",
        version(0, None),
        how,
        &[invalid("type 0")],
    );
    c.case(
        "payee pointer: version 1 with `previous`",
        version(1, Some(previous)),
        how,
        &[invalid("type 0")],
    );
    c.case(
        "payee pointer: version 2 without `previous`",
        version(2, None),
        how,
        &[invalid("type 0")],
    );
    c.case(
        "payee pointer: private",
        pointer.clone(),
        How {
            public: false,
            ..how
        },
        &[invalid("type 0")],
    );
    c.case(
        "payee pointer: signed by another",
        pointer.clone(),
        How {
            by_another: true,
            ..how
        },
        &[invalid("rule 1")],
    );
    let for_ = Some(root);
    c.case(
        "payee pointer: made for the agreement its `payee` names",
        paying(root),
        How { for_, ..how },
        &[(Word::Shown, "rule 4", for_)],
    );
    c.case(
        "payee pointer: made for an agreement, its `payee` the signer",
        pointer.clone(),
        How { for_, ..how },
        &[invalid("rule 4")],
    );
    c.case(
        "payee pointer: made for an agreement, its `payee` neither the signer nor that agreement",
        pointer.clone(),
        How {
            for_,
            by_another: true,
            ..how
        },
        &[invalid("rule 1"), invalid("rule 4")],
    );
    c.case(
        "payee pointer: its Text act not held",
        reaching(not_held),
        How {
            beside: None,
            ..how
        },
        &[unchecked(not_held)],
    );
    c.case(
        "payee pointer: its Text act held and not opened",
        reaching(private.act.id()),
        How {
            beside: Some(&unopened),
            ..how
        },
        &[(Word::Unchecked, "§3", Some(private.act.id()))],
    );
    c.case(
        "payee pointer: its Text act private, and opened",
        reaching(private.act.id()),
        How {
            beside: Some(&private),
            ..how
        },
        &[],
    );
    for (what, x) in [
        "an act of another specification, its payload a Text act's",
        "an act of Text of a type Text does not define",
        "an act of Text outside its format",
    ]
    .iter()
    .zip(&not_texts)
    {
        c.case(
            &format!("payee pointer: `text` names {what}"),
            reaching(x.act.id()),
            How {
                beside: Some(x),
                ..how
            },
            &[not_valid(Some(x.act.id()))],
        );
    }
    c.case(
        "payee pointer: five faults, five answers",
        Payload::PayeePointer(PayeePointer {
            version: 0,
            text: not_held,
            ..base.clone()
        }),
        How {
            by_another: true,
            for_,
            public: false,
            beside: None,
        },
        &[
            invalid("type 0"),
            invalid("type 0"),
            invalid("rule 1"),
            invalid("rule 4"),
            unchecked(not_held),
        ],
    );

    // ---- invoice: private, as it is by default, and opened
    let how = How {
        public: false,
        ..how
    };
    let served = stand_in("the act of Agreements an invoice serves");
    let base = Invoice {
        payee: id,
        amount,
        payer: None,
        serves: None,
        text: Some(text.act.id()),
    };
    let invoice = Payload::Invoice(base);
    let reaching = |serves, text| {
        Payload::Invoice(Invoice {
            serves,
            text,
            ..base
        })
    };
    c.case(
        "invoice: signed by its payee, its Text act held",
        invoice.clone(),
        how,
        &[],
    );
    c.case(
        "invoice: signed by another",
        invoice.clone(),
        How {
            by_another: true,
            ..how
        },
        &[invalid("rule 7")],
    );
    c.case(
        "invoice: made for the agreement its `payee` names, by another signer",
        Payload::Invoice(Invoice {
            payee: root,
            ..base
        }),
        How {
            by_another: true,
            for_,
            ..how
        },
        &[(Word::Shown, "rules 4 and 7", for_)],
    );
    c.case(
        "invoice: made for an agreement, its `payee` the signer",
        invoice.clone(),
        How { for_, ..how },
        &[invalid("rule 4")],
    );
    c.case(
        "invoice: made for an agreement, its `payee` neither the signer nor that agreement",
        invoice,
        How {
            by_another: true,
            for_,
            ..how
        },
        &[invalid("rule 7"), invalid("rule 4")],
    );
    let nothing = How {
        beside: None,
        ..how
    };
    c.case(
        "invoice: neither `serves` nor `text`",
        reaching(None, None),
        nothing,
        &[not_valid(None)],
    );
    c.case(
        "invoice: `serves` alone, the act it names not held",
        reaching(Some(served), None),
        nothing,
        &[unchecked(served)],
    );
    c.case(
        "invoice: `text` beside `serves`, its Text act held",
        reaching(Some(served), base.text),
        how,
        &[],
    );
    c.case(
        "invoice: `text` beside `serves`, its Text act not held",
        reaching(Some(served), Some(not_held)),
        nothing,
        &[unchecked(not_held)],
    );
    c.case(
        "invoice: `text` beside `serves`, and naming no Text act",
        reaching(Some(served), Some(no_text.act.id())),
        How {
            beside: Some(no_text),
            ..how
        },
        &[not_valid(Some(no_text.act.id()))],
    );

    // ---- receipt: private, as it is by default, and opened
    let answered = stand_in("the invoice a receipt answers");
    let reaching = |answers, text| {
        Payload::Receipt(Receipt {
            rail_module: module,
            proof: b"a rail's proof, test bytes".to_vec(),
            amount,
            paid: Paid::Pointer {
                pointer: stand_in("the payee pointer paid"),
                rail: 0,
            },
            answers,
            text,
            refund_route: None,
        })
    };
    c.case(
        "receipt: `text` alone, its Text act held",
        reaching(None, Some(text.act.id())),
        how,
        &[],
    );
    c.case(
        "receipt: neither `answers` nor `text`",
        reaching(None, None),
        nothing,
        &[not_valid(None)],
    );
    c.case(
        "receipt: `answers` alone, the invoice not held",
        reaching(Some(answered), None),
        nothing,
        &[unchecked(answered)],
    );
    c.case(
        "receipt: `text` beside `answers`, its Text act held",
        reaching(Some(answered), Some(text.act.id())),
        how,
        &[],
    );
    c.case(
        "receipt: `text` beside `answers`, its Text act not held",
        reaching(Some(answered), Some(not_held)),
        nothing,
        &[unchecked(not_held)],
    );
    c.case(
        "receipt: `text` beside `answers`, and naming no Text act",
        reaching(Some(answered), Some(no_text.act.id())),
        How {
            beside: Some(no_text),
            ..how
        },
        &[not_valid(Some(no_text.act.id()))],
    );

    json!({
        "text": hex::encode(parts.text),
        "geneses": geneses,
        "beside": c.beside,
        "cases": c.out,
    })
}

pub fn money_formats() -> J {
    let mut w = World::new();
    let acts = acts(&mut w);
    json!({
        "about": "Money, from docs/mir/next/MIR.md: the formats of its section 3, and the rules an act's own bytes, its outside and the Text act its route names decide. `acts`: complete signed acts, every one public so that it can be read, in the one sequence of the identity whose genesis is `signer_genesis`; the last, refused by the encoding, lies on no sequence. `verdict` is `within its format`, which says nothing of validity; `not a Money act`; or `not an act`. `at` is where the one fault lies: a field's number (missing, not listed, or holding what the format does not admit), `type`, or `key` (a key that is no unsigned integer). `declarations`: each one the only declaration of a genesis, which is Identity's to judge; the verdict is on the declaration, under its kind: `within its format`, or `read as none`. `forms`: amount, rail, vault-entry and paid on their own, each the bytes of one value. `reads` is what the bytes say, by the names the text gives; an absent field is not written; positions count from 0; `params` is the CBOR of the parameters. `rules`: acts within their formats, in the sequences of the two identities whose geneses are `geneses`, the acts of `beside` first; `answers` is every answer of these rules on the act, and of no other rule: type 0's sentences on a private payee pointer and on its version, rule 1's first sentence, rule 4, rule 7, and the route to a text. Each answer is one word of the frame's, the rule it is given under and, in `names`, the act it names; their order says nothing, and an empty list is not `valid`, which these rules never say. `key` opens a private act. `holds` is the one act held beside the act under check, one of `beside`, and whether it is opened; where it is absent, the act the route names is not held. `money`, `identity` and `text` are stand-ins, SHA-256 of a label, until the freeze; every act and specification named that is not in this file is SHA-256 of a label, and every key is test data derived from a name.",
        "money": hex::encode(money()),
        "identity": hex::encode(crate::common::identity_spec()),
        "acts": acts,
        "declarations": declarations(),
        "forms": forms(),
        "rules": rules(),
    })
}
