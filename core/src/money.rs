//! Money's formats (the MIR, Money, §3): the four types, the three
//! declarations and the forms they are made of, parsed and produced.
//!
//! The numbers and the forms are those of `docs/mir/next/money-encoding.md`,
//! a proposal until it enters the text.
//!
//! **What is here.** Whether bytes are within a format, and nothing else: the
//! check a verifier makes before any rule of Money's §4 (the frame, §3,
//! Closed formats). Every map is closed: a key the format does not list, a
//! required key missing, or a value of the wrong kind or length is outside
//! it, and so is a value where the format says there is none. The answer is
//! then "not a Money act" ([`NotMoney`]).
//!
//! **What is not here, and is no decision.** No rule of §4 is implemented:
//! not which payee pointer counts, nor whether `payee` is the signer, nor
//! the two pots, nor whether a receipt counts, what it answers, whether an
//! invoice is settled or a refund route counts. An act this module accepts
//! is within its format; whether it is valid is not said. Nothing here reads
//! an act's outside, so that a payee pointer is public is not checked; nor
//! whether an act named is held, or is of the kind its field asks for. The
//! chain verifier ([`crate::chain`]) does not call this module yet: it still
//! judges an older draft's Money ([`crate::agreements::old_money`]).
//!
//! The encoding's own rules (deterministic CBOR, a key twice among them) are
//! [`crate::cbor`]'s, and canonical text in every text string, a cMIP's
//! parameters included, is checked where an act is opened ([`crate::act`]).
//!
//! `MONEY`, this part's fingerprint, is fixed at the freeze: the caller gives
//! it.

use crate::act::Inside;
use crate::cbor::Value;
use crate::hash::Hash;
use crate::identity::Declaration;
use std::fmt;

/// The four types. 1, 3, 4 and 5 are not written, and never reused.
pub mod types {
    pub const PAYEE_POINTER: u64 = 0;
    pub const RECEIPT: u64 = 2;
    pub const INVOICE: u64 = 6;
    pub const INVOICE_END: u64 = 7;
}

/// The kinds of the three declarations, under `MONEY`. 1 is not written, and
/// never reused.
pub mod kinds {
    pub const VAULT: u64 = 0;
    pub const ROUTING: u64 = 2;
    pub const CUSTODY: u64 = 3;
}

// ---------------------------------------------------------------- the answer

/// Where bytes fall outside a format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    /// A type this part does not define.
    Type(u64),
    /// A declaration kind this part does not define.
    Kind(u64),
    /// A key that is no unsigned integer.
    Key,
    /// The field of this number: missing, not listed, written where the
    /// format says it is absent, or holding a value of the wrong kind.
    Field(u64),
    /// The value of a declaration.
    Value,
}

/// The bytes are outside Money's formats: "not a Money act" (the frame, §5).
/// Of a declaration, that its value is outside the form its kind gives; the
/// chain act that carries it is Identity's to judge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotMoney {
    pub at: At,
    pub why: &'static str,
}

impl fmt::Display for NotMoney {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a Money act: ")?;
        match self.at {
            At::Type(n) => write!(f, "type {n}: "),
            At::Kind(n) => write!(f, "declaration kind {n}: "),
            At::Field(n) => write!(f, "field {n}: "),
            At::Key | At::Value => Ok(()),
        }?;
        f.write_str(self.why)
    }
}

impl std::error::Error for NotMoney {}

type R<T> = Result<T, NotMoney>;

/// A value is outside the form asked of it; says how.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotInForm(pub &'static str);

impl fmt::Display for NotInForm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for NotInForm {}

type F<T> = Result<T, NotInForm>;

// ---------------------------------------------------------------- the forms

fn hash(v: &Value) -> F<Hash> {
    match v {
        Value::Bytes(b) => b
            .as_slice()
            .try_into()
            .map_err(|_| NotInForm("a hash is 32 bytes")),
        _ => Err(NotInForm("not a hash")),
    }
}

fn uint(v: &Value) -> F<u64> {
    match v {
        Value::Uint(n) => Ok(*n),
        _ => Err(NotInForm("not an unsigned integer")),
    }
}

fn bytes(v: &Value) -> F<Vec<u8>> {
    match v {
        Value::Bytes(b) => Ok(b.clone()),
        _ => Err(NotInForm("not a byte string")),
    }
}

/// `[+ x]`: one item or more.
fn several<T>(v: &Value, item: impl Fn(&Value) -> F<T>) -> F<Vec<T>> {
    match v {
        Value::Array(a) if a.is_empty() => Err(NotInForm("an empty list")),
        Value::Array(a) => a.iter().map(item).collect(),
        _ => Err(NotInForm("not a list")),
    }
}

fn hash_value(h: &Hash) -> Value {
    Value::Bytes(h.to_vec())
}

/// `amount = [ unit: hash, value: uint ]`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Amount {
    /// The act id of the unit's specification.
    pub unit: Hash,
    /// In the unit's smallest parts.
    pub value: u64,
}

impl Amount {
    pub fn decode(v: &Value) -> F<Self> {
        match v {
            Value::Array(a) if a.len() == 2 => Ok(Amount {
                unit: hash(&a[0])?,
                value: uint(&a[1])?,
            }),
            _ => Err(NotInForm("an amount is [unit, value]")),
        }
    }

    pub fn to_value(&self) -> Value {
        Value::Array(vec![hash_value(&self.unit), Value::Uint(self.value)])
    }
}

/// `rail = [ module: hash, address: bstr ]`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rail {
    pub module: Hash,
    /// Only the rail Module reads it.
    pub address: Vec<u8>,
}

impl Rail {
    pub fn decode(v: &Value) -> F<Self> {
        match v {
            Value::Array(a) if a.len() == 2 => Ok(Rail {
                module: hash(&a[0])?,
                address: bytes(&a[1])?,
            }),
            _ => Err(NotInForm("a rail is [module, address]")),
        }
    }

    pub fn to_value(&self) -> Value {
        Value::Array(vec![
            hash_value(&self.module),
            Value::Bytes(self.address.clone()),
        ])
    }
}

/// `vault-entry = [ unit: hash, module: hash, source: bstr ]`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultEntry {
    pub unit: Hash,
    pub module: Hash,
    /// What the rail Module needs to obtain a fresh receiving address; only
    /// that Module reads it.
    pub source: Vec<u8>,
}

impl VaultEntry {
    pub fn decode(v: &Value) -> F<Self> {
        match v {
            Value::Array(a) if a.len() == 3 => Ok(VaultEntry {
                unit: hash(&a[0])?,
                module: hash(&a[1])?,
                source: bytes(&a[2])?,
            }),
            _ => Err(NotInForm("a vault entry is [unit, module, source]")),
        }
    }

    pub fn to_value(&self) -> Value {
        Value::Array(vec![
            hash_value(&self.unit),
            hash_value(&self.module),
            Value::Bytes(self.source.clone()),
        ])
    }
}

/// The entry a payment landed in, or the receipt it refunds. The first item
/// alone tells the three apart:
///
/// ```cddl
/// paid = [ 0, pointer: hash, rail: uint ]
///      / [ 1, chain-act: hash, entry: uint ]
///      / [ 2, receipt: hash ]
/// ```
///
/// A position counts from 0. That the act named is held, is of that kind and
/// has an entry at that position is not in these bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paid {
    /// A payee pointer act, and the position of the rail in its `rails`.
    Pointer { pointer: Hash, rail: u64 },
    /// A chain act carrying a vault declaration, and the position of the
    /// entry in its `entries`.
    Vault { chain_act: Hash, entry: u64 },
    /// The receipt refunded: a payment to its refund route.
    Refund { receipt: Hash },
}

impl Paid {
    pub fn decode(v: &Value) -> F<Self> {
        let Value::Array(a) = v else {
            return Err(NotInForm("`paid` is an array"));
        };
        match a.as_slice() {
            [Value::Uint(0), act, at] => Ok(Paid::Pointer {
                pointer: hash(act)?,
                rail: uint(at)?,
            }),
            [Value::Uint(1), act, at] => Ok(Paid::Vault {
                chain_act: hash(act)?,
                entry: uint(at)?,
            }),
            [Value::Uint(2), act] => Ok(Paid::Refund {
                receipt: hash(act)?,
            }),
            [Value::Uint(0..=2), ..] => Err(NotInForm("the wrong number of items for its case")),
            _ => Err(NotInForm("none of the three cases of `paid`")),
        }
    }

    pub fn to_value(&self) -> Value {
        Value::Array(match self {
            Paid::Pointer { pointer, rail } => {
                vec![Value::Uint(0), hash_value(pointer), Value::Uint(*rail)]
            }
            Paid::Vault { chain_act, entry } => {
                vec![Value::Uint(1), hash_value(chain_act), Value::Uint(*entry)]
            }
            Paid::Refund { receipt } => vec![Value::Uint(2), hash_value(receipt)],
        })
    }
}

/// The value of a routing or a custody declaration:
/// `[ cmip: hash, params: any ]`, `null` where the cMIP takes no parameters.
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    pub cmip: Hash,
    /// Only the cMIP named reads them.
    pub params: Value,
}

impl Named {
    pub fn decode(v: &Value) -> F<Self> {
        match v {
            Value::Array(a) if a.len() == 2 => Ok(Named {
                cmip: hash(&a[0])?,
                params: a[1].clone(),
            }),
            _ => Err(NotInForm("a cMIP and its parameters are [cmip, params]")),
        }
    }

    pub fn to_value(&self) -> Value {
        Value::Array(vec![hash_value(&self.cmip), self.params.clone()])
    }
}

// ---------------------------------------------------------------- the four types

/// Type 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayeePointer {
    pub payee: Hash,
    pub version: u64,
    /// Written from version 2, and only then.
    pub previous: Option<Hash>,
    /// In order of preference.
    pub rails: Vec<Rail>,
    pub text: Hash,
}

/// Type 2. One of `answers` and `text` is written, or both.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub rail: Hash,
    pub proof: Vec<u8>,
    pub amount: Amount,
    pub paid: Paid,
    pub answers: Option<Hash>,
    pub text: Option<Hash>,
    pub refund_route: Option<Rail>,
}

/// Type 6. One of `serves` and `text` is written, or both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Invoice {
    pub payee: Hash,
    pub amount: Amount,
    /// The payer it is addressed to: a field of the payload, not the
    /// outside's `to`, which names the act's recipients.
    pub to: Option<Hash>,
    pub serves: Option<Hash>,
    pub text: Option<Hash>,
}

/// Type 7.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvoiceEnd {
    pub closes: Hash,
    pub settled_by: Option<Hash>,
}

/// The payload of a Money act.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payload {
    PayeePointer(PayeePointer),
    Receipt(Receipt),
    Invoice(Invoice),
    InvoiceEnd(InvoiceEnd),
}

/// A payload's fields, its keys known to be listed, each once.
struct Fields<'a>(Vec<(u64, &'a Value)>);

impl<'a> Fields<'a> {
    fn read(payload: &'a [(Value, Value)], listed: &[u64]) -> R<Self> {
        let mut out: Vec<(u64, &Value)> = Vec::with_capacity(payload.len());
        for (k, v) in payload {
            let Value::Uint(k) = k else {
                return Err(NotMoney {
                    at: At::Key,
                    why: "a key that is no unsigned integer",
                });
            };
            let not = |why| NotMoney {
                at: At::Field(*k),
                why,
            };
            if !listed.contains(k) {
                return Err(not("not a field of this type"));
            }
            if out.iter().any(|(n, _)| n == k) {
                return Err(not("written twice"));
            }
            out.push((*k, v));
        }
        Ok(Fields(out))
    }

    fn optional<T>(&self, k: u64, form: impl Fn(&Value) -> F<T>) -> R<Option<T>> {
        let Some((_, v)) = self.0.iter().find(|(n, _)| *n == k) else {
            return Ok(None);
        };
        form(v).map(Some).map_err(|e| NotMoney {
            at: At::Field(k),
            why: e.0,
        })
    }

    fn required<T>(&self, k: u64, form: impl Fn(&Value) -> F<T>) -> R<T> {
        self.optional(k, form)?.ok_or(NotMoney {
            at: At::Field(k),
            why: "a required field is missing",
        })
    }
}

impl Payload {
    /// The payload of an act of this part, by its type.
    pub fn decode(type_: u64, payload: &[(Value, Value)]) -> R<Payload> {
        let not = |k, why| {
            Err(NotMoney {
                at: At::Field(k),
                why,
            })
        };
        Ok(match type_ {
            types::PAYEE_POINTER => {
                let f = Fields::read(payload, &[0, 1, 2, 3, 4])?;
                let p = PayeePointer {
                    payee: f.required(0, hash)?,
                    version: f.required(1, uint)?,
                    previous: f.optional(2, hash)?,
                    rails: f.required(3, |v| several(v, Rail::decode))?,
                    text: f.required(4, hash)?,
                };
                match (p.version, p.previous.is_some()) {
                    (0, _) => return not(1, "versions count from 1"),
                    (1, true) => return not(2, "version 1 replaces no payee pointer"),
                    (2.., false) => {
                        return not(2, "from version 2, the payee pointer replaced is named")
                    }
                    _ => {}
                }
                Payload::PayeePointer(p)
            }
            types::RECEIPT => {
                let f = Fields::read(payload, &[0, 1, 4, 10, 11, 12, 13])?;
                let p = Receipt {
                    rail: f.required(0, hash)?,
                    proof: f.required(1, bytes)?,
                    amount: f.required(4, Amount::decode)?,
                    paid: f.required(10, Paid::decode)?,
                    answers: f.optional(11, hash)?,
                    text: f.optional(12, hash)?,
                    refund_route: f.optional(13, Rail::decode)?,
                };
                if p.answers.is_none() && p.text.is_none() {
                    return not(12, "`text` is required where `answers` is absent");
                }
                Payload::Receipt(p)
            }
            types::INVOICE => {
                let f = Fields::read(payload, &[0, 1, 2, 3, 4])?;
                let p = Invoice {
                    payee: f.required(0, hash)?,
                    amount: f.required(1, Amount::decode)?,
                    to: f.optional(2, hash)?,
                    serves: f.optional(3, hash)?,
                    text: f.optional(4, hash)?,
                };
                if p.serves.is_none() && p.text.is_none() {
                    return not(4, "`text` is required where `serves` is absent");
                }
                Payload::Invoice(p)
            }
            types::INVOICE_END => {
                let f = Fields::read(payload, &[0, 1])?;
                Payload::InvoiceEnd(InvoiceEnd {
                    closes: f.required(0, hash)?,
                    settled_by: f.optional(1, hash)?,
                })
            }
            t => {
                return Err(NotMoney {
                    at: At::Type(t),
                    why: "Money does not define it",
                })
            }
        })
    }

    pub fn type_(&self) -> u64 {
        match self {
            Payload::PayeePointer(_) => types::PAYEE_POINTER,
            Payload::Receipt(_) => types::RECEIPT,
            Payload::Invoice(_) => types::INVOICE,
            Payload::InvoiceEnd(_) => types::INVOICE_END,
        }
    }

    /// The payload as an inside carries it, or why this value has none: what
    /// a format refuses to read, it refuses to write.
    pub fn to_map(&self) -> R<Vec<(Value, Value)>> {
        let list = |rails: &[Rail]| Value::Array(rails.iter().map(Rail::to_value).collect());
        let fields: Vec<(u64, Option<Value>)> = match self {
            Payload::PayeePointer(p) => vec![
                (0, Some(hash_value(&p.payee))),
                (1, Some(Value::Uint(p.version))),
                (2, p.previous.as_ref().map(hash_value)),
                (3, Some(list(&p.rails))),
                (4, Some(hash_value(&p.text))),
            ],
            Payload::Receipt(p) => vec![
                (0, Some(hash_value(&p.rail))),
                (1, Some(Value::Bytes(p.proof.clone()))),
                (4, Some(p.amount.to_value())),
                (10, Some(p.paid.to_value())),
                (11, p.answers.as_ref().map(hash_value)),
                (12, p.text.as_ref().map(hash_value)),
                (13, p.refund_route.as_ref().map(Rail::to_value)),
            ],
            Payload::Invoice(p) => vec![
                (0, Some(hash_value(&p.payee))),
                (1, Some(p.amount.to_value())),
                (2, p.to.as_ref().map(hash_value)),
                (3, p.serves.as_ref().map(hash_value)),
                (4, p.text.as_ref().map(hash_value)),
            ],
            Payload::InvoiceEnd(p) => vec![
                (0, Some(hash_value(&p.closes))),
                (1, p.settled_by.as_ref().map(hash_value)),
            ],
        };
        let map: Vec<(Value, Value)> = fields
            .into_iter()
            .filter_map(|(k, v)| Some((Value::Uint(k), v?)))
            .collect();
        Payload::decode(self.type_(), &map)?;
        Ok(map)
    }
}

/// Whether an opened act is a Money act: `None` where its `spec` is not
/// `money`, and so claims nothing of this part; otherwise its payload, or
/// why it is not a Money act.
pub fn read_act(money: &Hash, inside: &Inside) -> Option<R<Payload>> {
    (&inside.spec == money).then(|| Payload::decode(inside.type_, &inside.payload))
}

// ---------------------------------------------------------------- the three declarations

/// The value of a declaration of this part.
#[derive(Clone, Debug, PartialEq)]
pub enum Declared {
    /// Kind 0: `entries`, `[+ vault-entry]`.
    Vault(Vec<VaultEntry>),
    /// Kind 2: `routing`, the cMIP that fills task 16.
    Routing(Named),
    /// Kind 3: `custody`, the cMIP that fills task 17.
    Custody(Named),
}

impl Declared {
    pub fn decode(kind: u64, v: &Value) -> R<Self> {
        let value = |e: NotInForm| NotMoney {
            at: At::Value,
            why: e.0,
        };
        match kind {
            kinds::VAULT => several(v, VaultEntry::decode)
                .map(Declared::Vault)
                .map_err(value),
            kinds::ROUTING => Named::decode(v).map(Declared::Routing).map_err(value),
            kinds::CUSTODY => Named::decode(v).map(Declared::Custody).map_err(value),
            k => Err(unknown_kind(k)),
        }
    }

    pub fn kind(&self) -> u64 {
        match self {
            Declared::Vault(_) => kinds::VAULT,
            Declared::Routing(_) => kinds::ROUTING,
            Declared::Custody(_) => kinds::CUSTODY,
        }
    }

    /// The declaration as a genesis or a rotation carries it; refused for a
    /// vault of no entry, which its form does not have.
    pub fn to_declaration(&self, money: &Hash) -> R<Declaration> {
        let value = match self {
            Declared::Vault(e) => Value::Array(e.iter().map(VaultEntry::to_value).collect()),
            Declared::Routing(n) | Declared::Custody(n) => n.to_value(),
        };
        Declared::decode(self.kind(), &value)?;
        Ok(Declaration {
            spec: *money,
            kind: self.kind(),
            value: Some(value),
        })
    }
}

fn unknown_kind(k: u64) -> NotMoney {
    NotMoney {
        at: At::Kind(k),
        why: "Money does not define it",
    }
}

/// What a declaration of a genesis or a rotation says to this part: `None`
/// where its `spec` is not `money`; `Some(Ok(None))` where its value is
/// `null`, which removes the kind (Identity, rule 14); otherwise its value,
/// or why it is outside this part's formats.
pub fn read_declaration(money: &Hash, d: &Declaration) -> Option<R<Option<Declared>>> {
    (&d.spec == money).then(|| match (&d.value, d.kind) {
        (Some(v), k) => Declared::decode(k, v).map(Some),
        (None, kinds::VAULT | kinds::ROUTING | kinds::CUSTODY) => Ok(None),
        (None, k) => Err(unknown_kind(k)),
    })
}
