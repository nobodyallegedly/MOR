//! What a Money act or declaration reads as, field by name, and what Money's
//! rules answer of an act, as `core/vectors/money.json` writes them: shared by
//! the generator and the test that reads the file back.

use mor_core::act::{Act, ActError, Inside};
use mor_core::answers::{Answer, Holdings, Holds, HoldsSpecification, Part};
use mor_core::cbor;
use mor_core::hash::Hash;
use mor_core::lock::ContentKey;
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

/// An answer of Money's: the word, the rule, and the act it names, if any.
pub fn answer(a: &Answer) -> J {
    assert_eq!(a.of, Part::Money.into());
    let rule = &a.word.ground().unwrap().rule;
    let mut one = json!({ "word": a.word.name(), "rule": rule.within(Part::Money) });
    let names = a.word.names();
    assert!(names.len() < 2);
    if let Some(id) = names.first() {
        one["names"] = hx(id);
    }
    one
}

/// The one act a verifier holds beside the act under check, if any, with its
/// inside where it opened it.
pub struct Beside(pub Option<(Act, Option<Inside>)>);

impl Beside {
    pub fn open(a: Act, key: Option<&ContentKey>) -> Self {
        let inside = match a.open(key) {
            Ok(x) => Some(x),
            Err(ActError::NoKey) => None,
            Err(e) => panic!("{e}"),
        };
        Beside(Some((a, inside)))
    }
}

impl Holdings for Beside {
    fn act(&self, id: &Hash) -> Holds<'_> {
        match &self.0 {
            Some((a, inside)) if a.id() == *id => match inside {
                Some(x) => Holds::Fully(&a.outside, x),
                None => Holds::InPart(&a.outside),
            },
            _ => Holds::No,
        }
    }

    fn specification(&self, _: &Hash) -> HoldsSpecification {
        HoldsSpecification::No
    }
}
