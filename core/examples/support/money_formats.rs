//! The vectors of Money's formats (`core/vectors/money.json`): the four
//! types, the three declarations, and the forms they are made of, as
//! `docs/mir/next/money-encoding.md` gives them.
//!
//! Every case states, here, the answer it must get and where the fault lies;
//! it is written only once the library gives that answer. Each case outside
//! a format has one fault. A case within its format is not said to be valid:
//! no rule of Money's §4 is judged here.
//!
//! The acts are complete and signed, in one test identity's one sequence;
//! each declaration rides on the genesis of a test identity of its own.

#[path = "../../tests/common/money_reads.rs"]
mod reads;

use crate::common::{commit, content_key_for, own_home, schnorr, signing_key, slh, Person, World};
use mor_core::act::{self, Act, Addressing, Inside};
use mor_core::cbor::{self, Value};
use mor_core::hash::{sha256, Hash};
use mor_core::identity::{Declaration, Genesis, Payload as Id};
use mor_core::mmr::Mmr;
use mor_core::money::{
    kinds, read_act, read_declaration, types, Amount, At, Declared, Invoice, InvoiceEnd, Named,
    NotInForm, Paid, PayeePointer, Payload, Rail, Receipt, VaultEntry,
};
use serde_json::{json, Value as J};

const WITHIN: &str = "within its format";
const NOT_MONEY: &str = "not a Money act";
const NOT_AN_ACT: &str = "not an act";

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
        At::Kind(_) => json!("kind"),
        At::Key => json!("key"),
        At::Field(n) => json!(n),
        At::Value => json!("value"),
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

struct Acts {
    signer: Person,
    out: Vec<J>,
}

impl Acts {
    fn inside(&self, name: &str, type_: u64, payload: Map, for_: Option<Hash>) -> Inside {
        let seq = &self.signer.seq;
        Inside {
            spec: money(),
            type_,
            prev: Some(seq.last().copied().into_iter().collect()),
            objects: None,
            payload,
            position: Some(seq.len() as u64 + 1),
            summary: Some(Mmr::from_ids(seq).root()),
            acks: None,
            refs: None,
            hint: None,
            salt: stand_in(&format!("salt, {name}"))[..16].try_into().unwrap(),
            for_,
        }
    }

    /// Sealed as a public act, so that anyone can read the vector, though
    /// three of the types are private by default.
    fn seal(&self, inside: &Inside, encoded: &[u8]) -> Act {
        let p = &self.signer;
        let (key, nonce) = content_key_for(inside, Some(p.id), Some(p.binding));
        let addr = Addressing {
            signer: Some(p.id),
            binding: Some(p.binding),
            public: true,
            to: None,
        };
        let (outside, locked) = act::seal_encoded(encoded, &key, &nonce, &addr);
        let signature = p.sign.sign(&outside.act_id(), &[0; 32]);
        Act {
            outside,
            locked,
            signature,
        }
    }

    fn push(
        &mut self,
        name: &str,
        type_: u64,
        payload: Map,
        for_: Option<Hash>,
        want: Option<At>,
    ) -> Hash {
        let inside = self.inside(name, type_, payload, for_);
        let a = self.seal(&inside, &inside.encode());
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
        Payload::PayeePointer(v1).to_map().unwrap(),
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
    a.outside(
        "payee pointer: version 0",
        t,
        with(&m1, 1, Value::Uint(0)),
        At::Field(1),
    );
    a.outside(
        "payee pointer: version 1 with `previous`",
        t,
        with(&m1, 2, h(&first)),
        At::Field(2),
    );
    a.outside(
        "payee pointer: version 2 without `previous`",
        t,
        without(&m2, 2),
        At::Field(2),
    );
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

    // ---- invoice
    let i = Invoice {
        payee,
        amount,
        to: Some(payer),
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
            to: None,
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
        (2, "to", Kind::Hash),
        (3, "serves", Kind::Hash),
        (4, "text", Kind::Hash),
    ];
    a.closed("invoice", t, &m, &fields, &[0, 1], &[5]);
    a.outside(
        "invoice: neither `serves` nor `text`",
        t,
        without(&without(&m, 3), 4),
        At::Field(4),
    );

    // ---- receipt
    let r = Receipt {
        rail: module,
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
        (0, "rail", Kind::Hash),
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
    a.outside(
        "receipt: neither `answers` nor `text`",
        t,
        without(&without(&m, 11), 12),
        At::Field(12),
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
    let inside = a.inside(name, t, m.clone(), None);
    let mut bytes = inside.encode();
    let end = [&[0x01, 0x58, 0x20][..], &receipt[..]].concat();
    let at = bytes.windows(end.len()).position(|x| x == end).unwrap();
    bytes[at] = 0;
    let twice = a.seal(&inside, &bytes);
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
    let mut push = |name: &str, kind: u64, value: Option<Value>, want: Option<At>| {
        let d = Declaration {
            spec: money(),
            kind,
            value,
        };
        let got = read_declaration(&money(), &d).unwrap();
        assert_eq!(got.as_ref().err().map(|e| e.at), want, "{name}: {got:?}");
        let a = genesis(name, d);
        let mut case = json!({
            "name": name,
            "kind": kind,
            "act": hex::encode(a.encode()),
            "id": hex::encode(a.id()),
            "verdict": if want.is_none() { WITHIN } else { NOT_MONEY },
        });
        match (want, got) {
            (Some(at), _) => case["at"] = at_json(at),
            (None, Ok(Some(d))) => case["reads"] = reads::declared(&d),
            (None, _) => case["reads"] = json!("removes the kind"),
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
    let bad = Some(At::Value);

    push(
        "vault: one entry",
        kinds::VAULT,
        value(Declared::Vault(vec![entry(1)])),
        None,
    );
    push(
        "vault: two entries of one unit, on two rails",
        kinds::VAULT,
        value(Declared::Vault(vec![entry(1), entry(2)])),
        None,
    );
    push("vault: null, which removes it", kinds::VAULT, None, None);
    push("vault: no entry", kinds::VAULT, list(vec![]), bad);
    push(
        "vault: a map, not a list",
        kinds::VAULT,
        Some(Value::Map(vec![(
            Value::Uint(0),
            Value::Array(vec![entry(1).to_value()]),
        )])),
        bad,
    );
    push(
        "vault: one entry, not in a list",
        kinds::VAULT,
        Some(entry(1).to_value()),
        bad,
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
        bad,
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
            None,
        );
        push(
            &format!("{what}: a cMIP and its parameters"),
            kind,
            of(Value::Map(vec![(
                Value::Text("limit".into()),
                Value::Uint(1000),
            )])),
            None,
        );
        push(&format!("{what}: null, which removes it"), kind, None, None);
        push(
            &format!("{what}: the parameters left out"),
            kind,
            list(vec![cmip.clone()]),
            bad,
        );
        push(
            &format!("{what}: three items"),
            kind,
            list(vec![cmip.clone(), Value::Null, Value::Null]),
            bad,
        );
        push(
            &format!("{what}: a cMIP named by 31 bytes"),
            kind,
            list(vec![short(), Value::Null]),
            bad,
        );
        push(
            &format!("{what}: a cMIP named by a text string"),
            kind,
            list(vec![Value::Text("a cMIP".into()), Value::Null]),
            bad,
        );
        push(
            &format!("{what}: a bare fingerprint"),
            kind,
            Some(cmip.clone()),
            bad,
        );
    }
    for k in [1, 4] {
        push(
            &format!("kind {k}, which Money does not define"),
            k,
            list(vec![entry(1).to_value()]),
            Some(At::Kind(k)),
        );
        push(
            &format!("kind {k}, which Money does not define, null"),
            k,
            None,
            Some(At::Kind(k)),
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

pub fn money_formats() -> J {
    let mut w = World::new();
    let acts = acts(&mut w);
    json!({
        "about": "Money's formats, as docs/mir/next/money-encoding.md proposes them: the encoding is a proposal, and no rule of Money's section 4 is judged here. `acts`: complete signed acts, every one public so that it can be read, in the one sequence of the identity whose genesis is `signer_genesis`; the last, refused by the encoding, lies on no sequence. `verdict` is `within its format`, which says nothing of validity; `not a Money act`; or `not an act`. `declarations`: each one the only declaration of a genesis, which is Identity's to judge; the verdict is on the declaration under its kind. `at` is where the one fault lies: a field's number (missing, not listed, written where the format says it is absent, or of the wrong kind), `type`, `kind`, `key` (a key that is no unsigned integer) or `value` (a declaration's). `forms`: amount, rail, vault-entry and paid on their own, each the bytes of one value. `reads` is what the bytes say, by the names the text gives; an absent field is not written; positions count from 0; `params` is the CBOR of the parameters. `money` and `identity` are stand-ins, SHA-256 of a label, until the freeze; every act and specification named that is not in this file is SHA-256 of a label, and every key is test data derived from a name.",
        "money": hex::encode(money()),
        "identity": hex::encode(crate::common::identity_spec()),
        "acts": acts,
        "declarations": declarations(),
        "forms": forms(),
    })
}
