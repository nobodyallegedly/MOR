//! Money's formats (the MIR, Money, §3): the four types, the three
//! declarations and the forms they are made of, parsed and produced, as the
//! text gives them (`docs/mir/next/MIR.md`).
//!
//! **What is here.** Whether bytes are within a format, and nothing else: the
//! check a verifier makes before any rule of Money's §4 (the frame, §3,
//! Closed formats). Every map is closed: a key the format does not list, a
//! required key missing, or a value of the wrong kind or length is outside
//! it; so is a value where the format says there is none, and a list of
//! `rails` with an entry twice. The answer is then "not a Money act"
//! ([`NotMoney`]).
//!
//! A declaration is no act of this part. One whose value is outside its form,
//! a vault with an entry twice among them, or whose kind this part does not
//! define, is read as none, under its kind ([`ReadAsNone`]); the chain act
//! that carries it is Identity's to judge, and nothing here faults it.
//!
//! **Within its format is not valid.** What a format admits a rule may
//! refuse. Version 0, version 1 with `previous` written or a later version
//! without it; an invoice with neither `serves` nor `text`; a receipt with
//! neither `answers` nor `text`: each is within its format, and the rules
//! beside this one answer for it.
//!
//! **What is beside it.** [`rules`]: the rules of Money that the act's own
//! bytes, its outside and the Text act its route names decide. The chain
//! verifier ([`crate::chain`]) reads the acts of Money it holds with both.
//!
//! **What is implemented nowhere yet, and is no decision**: every rule that
//! reads an act other than the one under check, that Text act apart, or a
//! rail Module's answer. Which payee pointer counts (the rest of rule 1), the
//! two pots and which of them (rules 2 and 3), whether a receipt counts and
//! what it answers (rules 5, 6 and 9 to 13), what `serves` names (rule 8),
//! what an invoice end closes (rule 14), settled and not settled (rule 15),
//! and refund routes (rule 16).
//!
//! The encoding's own rules (deterministic CBOR, a key twice among them) are
//! [`crate::cbor`]'s, and canonical text in every text string, a cMIP's
//! parameters included, is checked where an act is opened ([`crate::act`]).
//!
//! `MONEY`, this part's fingerprint, is fixed at the freeze: the caller gives
//! it.

pub mod rules;

use crate::act::Inside;
use crate::answers::{Answer, Ground, Part, Word};
use crate::cbor::Value;
use crate::hash::Hash;
use crate::identity::Declaration;
use std::collections::BTreeSet;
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

/// Where an act's bytes fall outside a format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    /// A type this part does not define.
    Type(u64),
    /// A key that is no unsigned integer.
    Key,
    /// The field of this number: missing, not listed, or holding a value of
    /// the wrong kind or length.
    Field(u64),
}

/// The bytes name this part and are outside its formats: "not a Money act"
/// (the frame, §3, Closed formats, and §5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotMoney {
    pub at: At,
    pub why: &'static str,
}

impl NotMoney {
    /// The format's sentence the bytes break: "field 3: a required field is
    /// missing".
    fn sentence(&self) -> String {
        match self.at {
            At::Type(n) => format!("type {n}: {}", self.why),
            At::Field(n) => format!("field {n}: {}", self.why),
            At::Key => self.why.into(),
        }
    }
}

impl fmt::Display for NotMoney {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not a Money act: {}", self.sentence())
    }
}

impl std::error::Error for NotMoney {}

/// As the answers contract carries it.
impl From<NotMoney> for Answer {
    fn from(e: NotMoney) -> Self {
        let ground = Ground::new(Part::Money.at("§3"), e.sentence());
        Answer::new(Part::Money, Word::NotAnActOfThatLayer(ground))
    }
}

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

/// `[+ x]` of entries, a pointer's rails or a vault's: one or more, none of
/// them twice.
fn entries<T: Ord>(v: &Value, entry: impl Fn(&Value) -> F<T>) -> F<Vec<T>> {
    let list = match v {
        Value::Array(a) if a.is_empty() => return Err(NotInForm("an empty list")),
        Value::Array(a) => a.iter().map(entry).collect::<F<Vec<T>>>()?,
        _ => return Err(NotInForm("not a list")),
    };
    let mut seen = BTreeSet::new();
    if !list.iter().all(|x| seen.insert(x)) {
        return Err(NotInForm("an entry twice"));
    }
    Ok(list)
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
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
    /// The signer, or the root of the agreement the pointer is made for.
    pub payee: Hash,
    /// 1 for the payee's first, then the previous version plus one. The
    /// format admits any, with `previous` or without: [`rules`].
    pub version: u64,
    /// The payee pointer this one replaces.
    pub previous: Option<Hash>,
    /// In order of preference.
    pub rails: Vec<Rail>,
    pub text: Hash,
}

/// Type 2. With neither `answers` nor `text` it is within the format, and
/// reaches no Text act: [`rules`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub rail_module: Hash,
    pub proof: Vec<u8>,
    pub amount: Amount,
    pub paid: Paid,
    pub answers: Option<Hash>,
    pub text: Option<Hash>,
    pub refund_route: Option<Rail>,
}

/// Type 6. With neither `serves` nor `text` it is within the format, and
/// reaches no Text act: [`rules`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Invoice {
    /// The signer, or the root of the agreement the invoice is made for.
    pub payee: Hash,
    pub amount: Amount,
    /// The payer it is addressed to: an identity, or an agreement by its
    /// root.
    pub payer: Option<Hash>,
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
        Ok(match type_ {
            types::PAYEE_POINTER => {
                let f = Fields::read(payload, &[0, 1, 2, 3, 4])?;
                Payload::PayeePointer(PayeePointer {
                    payee: f.required(0, hash)?,
                    version: f.required(1, uint)?,
                    previous: f.optional(2, hash)?,
                    rails: f.required(3, |v| entries(v, Rail::decode))?,
                    text: f.required(4, hash)?,
                })
            }
            types::RECEIPT => {
                let f = Fields::read(payload, &[0, 1, 4, 10, 11, 12, 13])?;
                Payload::Receipt(Receipt {
                    rail_module: f.required(0, hash)?,
                    proof: f.required(1, bytes)?,
                    amount: f.required(4, Amount::decode)?,
                    paid: f.required(10, Paid::decode)?,
                    answers: f.optional(11, hash)?,
                    text: f.optional(12, hash)?,
                    refund_route: f.optional(13, Rail::decode)?,
                })
            }
            types::INVOICE => {
                let f = Fields::read(payload, &[0, 1, 2, 3, 4])?;
                Payload::Invoice(Invoice {
                    payee: f.required(0, hash)?,
                    amount: f.required(1, Amount::decode)?,
                    payer: f.optional(2, hash)?,
                    serves: f.optional(3, hash)?,
                    text: f.optional(4, hash)?,
                })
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
                (0, Some(hash_value(&p.rail_module))),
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
                (2, p.payer.as_ref().map(hash_value)),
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

/// A declaration under `MONEY` that is **read as none, under its kind**: its
/// value is outside its form, or this part does not define its kind. From
/// the chain act that carries it on, the payee has no vault, no routing
/// declaration or no custody declaration, as the kind says, until a later
/// chain act declares one. It never faults that chain act, which is
/// Identity's to judge; a client displays it to the owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadAsNone {
    pub kind: u64,
    pub why: &'static str,
}

impl fmt::Display for ReadAsNone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "read as none: declaration kind {}: {}",
            self.kind, self.why
        )
    }
}

impl std::error::Error for ReadAsNone {}

impl Declared {
    pub fn decode(kind: u64, v: &Value) -> Result<Self, ReadAsNone> {
        match kind {
            kinds::VAULT => entries(v, VaultEntry::decode).map(Declared::Vault),
            kinds::ROUTING => Named::decode(v).map(Declared::Routing),
            kinds::CUSTODY => Named::decode(v).map(Declared::Custody),
            k => return Err(undefined(k)),
        }
        .map_err(|e| ReadAsNone { kind, why: e.0 })
    }

    pub fn kind(&self) -> u64 {
        match self {
            Declared::Vault(_) => kinds::VAULT,
            Declared::Routing(_) => kinds::ROUTING,
            Declared::Custody(_) => kinds::CUSTODY,
        }
    }

    /// The declaration as a genesis or a rotation carries it, or why its
    /// value would be read as none: a vault of no entry, or with one twice.
    pub fn to_declaration(&self, money: &Hash) -> Result<Declaration, ReadAsNone> {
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

fn undefined(kind: u64) -> ReadAsNone {
    ReadAsNone {
        kind,
        why: "Money does not define it",
    }
}

/// What a declaration of a genesis or a rotation says to this part: `None`
/// where its `spec` is not `money`; `Some(Ok(None))` where its value is
/// `null`, which removes the kind (Identity, §3 and rule 14); otherwise its
/// value, or why it is read as none. A kind this part does not define is
/// read as none whatever its value, `null` included.
pub fn read_declaration(
    money: &Hash,
    d: &Declaration,
) -> Option<Result<Option<Declared>, ReadAsNone>> {
    (&d.spec == money).then(|| match (&d.value, d.kind) {
        (Some(v), k) => Declared::decode(k, v).map(Some),
        (None, kinds::VAULT | kinds::ROUTING | kinds::CUSTODY) => Ok(None),
        (None, k) => Err(undefined(k)),
    })
}
