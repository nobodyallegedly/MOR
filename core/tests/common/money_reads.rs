//! What a Money act or declaration reads as, field by name, as
//! `core/vectors/money.json` writes it: shared by the generator and the test
//! that reads the file back.

use mor_core::cbor;
use mor_core::money::{Amount, Declared, Named, Paid, Payload, Rail, VaultEntry};
use serde_json::{json, Map, Value as J};

fn hx(b: &[u8]) -> J {
    J::String(hex::encode(b))
}

pub fn amount(a: &Amount) -> J {
    json!({ "unit": hx(&a.unit), "value": a.value })
}

pub fn rail(r: &Rail) -> J {
    json!({ "module": hx(&r.module), "address": hx(&r.address) })
}

pub fn vault_entry(e: &VaultEntry) -> J {
    json!({ "unit": hx(&e.unit), "module": hx(&e.module), "source": hx(&e.source) })
}

pub fn paid(p: &Paid) -> J {
    match p {
        Paid::Pointer { pointer, rail } => json!({ "pointer": hx(pointer), "rail": rail }),
        Paid::Vault { chain_act, entry } => json!({ "chain_act": hx(chain_act), "entry": entry }),
        Paid::Refund { receipt } => json!({ "receipt": hx(receipt) }),
    }
}

pub fn named(n: &Named) -> J {
    json!({ "cmip": hx(&n.cmip), "params": hx(&cbor::encode(&n.params)) })
}

/// An absent field is not written.
fn object(fields: Vec<(&str, Option<J>)>) -> J {
    J::Object(
        fields
            .into_iter()
            .filter_map(|(k, v)| Some((k.to_string(), v?)))
            .collect::<Map<_, _>>(),
    )
}

pub fn payload(p: &Payload) -> J {
    let hash = |h: &Option<[u8; 32]>| h.map(|h| hx(&h));
    match p {
        Payload::PayeePointer(p) => object(vec![
            ("payee", Some(hx(&p.payee))),
            ("version", Some(json!(p.version))),
            ("previous", hash(&p.previous)),
            ("rails", Some(p.rails.iter().map(rail).collect())),
            ("text", Some(hx(&p.text))),
        ]),
        Payload::Receipt(p) => object(vec![
            ("rail module", Some(hx(&p.rail_module))),
            ("proof", Some(hx(&p.proof))),
            ("amount", Some(amount(&p.amount))),
            ("paid", Some(paid(&p.paid))),
            ("answers", hash(&p.answers)),
            ("text", hash(&p.text)),
            ("refund route", p.refund_route.as_ref().map(rail)),
        ]),
        Payload::Invoice(p) => object(vec![
            ("payee", Some(hx(&p.payee))),
            ("amount", Some(amount(&p.amount))),
            ("payer", hash(&p.payer)),
            ("serves", hash(&p.serves)),
            ("text", hash(&p.text)),
        ]),
        Payload::InvoiceEnd(p) => object(vec![
            ("closes", Some(hx(&p.closes))),
            ("settled by", hash(&p.settled_by)),
        ]),
    }
}

pub fn declared(d: &Declared) -> J {
    match d {
        Declared::Vault(e) => json!({ "entries": e.iter().map(vault_entry).collect::<J>() }),
        Declared::Routing(n) => json!({ "routing": named(n) }),
        Declared::Custody(n) => json!({ "custody": named(n) }),
    }
}
