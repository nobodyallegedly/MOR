//! Identity's formats (the MIR, Identity, §3): its types and the forms they are
//! made of, parsed and produced, as the text gives them
//! (`docs/mir/next/MIR.md`).
//!
//! **What is here.** Whether an act is within the format of the type it claims,
//! and nothing else: the check a verifier makes before any rule of Identity's §4
//! (the frame, §3, Closed formats). Every map is closed: a key the format does
//! not list, a required key missing, or a value of the wrong kind is outside it.
//! So are a chain act whose declarations carry one pair of specification and
//! kind twice, and an objection, an absence statement or an escape endorsement
//! with more entries in `objects` than one, or none. The answer is then "not an
//! Identity act" ([`NotIdentity`]).
//!
//! **Within its format is not valid.** What a format admits a rule may refuse: a
//! scheme other than the one a key is tied to, a key of the wrong length, a
//! version that departs from its line, an end of another value. [`rules`] answers
//! for each.
//!
//! **What is beside it.**
//!
//! - [`rules`]: the rules of Identity that an act's own bytes decide.
//! - [`older`]: what only an older draft had, for the older Agreements module
//!   alone, and the state the chain verifier still reckons with.
//! - [`crate::chain`]: every rule that reads another act: which chain act
//!   counts, receipts, kept tips, audits, objections.
//!
//! The encoding's own rules are [`crate::cbor`]'s, and canonical text in every
//! text string is checked where an act is opened ([`crate::act`]).
//!
//! `IDENTITY`, this part's fingerprint, is fixed at the freeze: the caller gives
//! it.

pub mod older;
pub mod rules;

/// What the older Agreements module takes from here by name.
pub use older::{signing_key, Payload};

use crate::act::{Inside, Scheme, Signature};
use crate::answers::{Answer, Ground, Part, Word};
use crate::cbor::Value;
use crate::envelopes::Version;
use crate::hash::Hash;
use std::fmt;

/// The types. 11, 15 and 16 are not written, and never reused.
pub mod types {
    pub const GENESIS: u64 = 0;
    pub const ROTATION: u64 = 1;
    pub const RECEIPT: u64 = 2;
    pub const ROUTES: u64 = 3;
    pub const NAME: u64 = 4;
    pub const NAME_WITHDRAWAL: u64 = 5;
    pub const LINK_CLAIM: u64 = 6;
    pub const LINK_CONFIRMATION: u64 = 7;
    pub const LINK_TERMINATION: u64 = 8;
    pub const LOG_SUMMARY: u64 = 9;
    pub const COSIGNATURE: u64 = 10;
    pub const OBJECTION: u64 = 12;
    pub const ABSENCE: u64 = 13;
    pub const ESCAPE_ENDORSEMENT: u64 = 14;
    /// The older draft's alone ([`super::older`]).
    pub const WITNESS: u64 = 15;
    /// The older draft's alone ([`super::older`]).
    pub const CHAIN_SIGNATURE: u64 = 16;
}

/// The kind of the one declaration this part defines under its own name.
pub mod kinds {
    /// The end (rule 14, The end).
    pub const END: u64 = 0;
}

// ---------------------------------------------------------------- the answer

/// Where an act falls outside a format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    /// A type this part does not write.
    Type(u64),
    /// A key that is no unsigned integer.
    Key,
    /// The payload's field of this number: missing, not listed, or holding a
    /// value of the wrong kind.
    Field(u64),
    /// The inside's `objects`, where the type's format says what it names.
    Objects,
}

/// The act names this part and is outside its formats: "not an Identity act"
/// (the frame, §3, Closed formats, and §5; Identity, §7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotIdentity {
    pub at: At,
    pub why: &'static str,
}

impl NotIdentity {
    /// The format's sentence the act breaks: "field 3: a required field is
    /// missing".
    fn sentence(&self) -> String {
        match self.at {
            At::Type(n) => format!("type {n}: {}", self.why),
            At::Field(n) => format!("field {n}: {}", self.why),
            At::Objects => format!("`objects`: {}", self.why),
            At::Key => self.why.into(),
        }
    }
}

impl fmt::Display for NotIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "not an Identity act: {}", self.sentence())
    }
}

impl std::error::Error for NotIdentity {}

/// As the answers contract carries it.
impl From<NotIdentity> for Answer {
    fn from(e: NotIdentity) -> Self {
        let ground = Ground::new(Part::Identity.at("§3"), e.sentence());
        Answer::new(Part::Identity, Word::NotAnActOfThatLayer(ground))
    }
}

type R<T> = Result<T, NotIdentity>;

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

fn text(v: &Value) -> F<String> {
    match v {
        Value::Text(s) => Ok(s.clone()),
        _ => Err(NotInForm("not a text string")),
    }
}

/// `true`: "Fields 11 and 12 are written only as `true`".
fn only_true(v: &Value) -> F<bool> {
    match v {
        Value::Bool(true) => Ok(true),
        _ => Err(NotInForm("written only as true")),
    }
}

/// `x / null`
fn or_null<T>(form: impl Fn(&Value) -> F<T>) -> impl Fn(&Value) -> F<Option<T>> {
    move |v| match v {
        Value::Null => Ok(None),
        v => form(v).map(Some),
    }
}

/// `[* x]`
fn list<T>(v: &Value, form: impl Fn(&Value) -> F<T>) -> F<Vec<T>> {
    match v {
        Value::Array(a) => a.iter().map(form).collect(),
        _ => Err(NotInForm("not a list")),
    }
}

/// `[+ x]`
fn one_or_more<T>(v: &Value, form: impl Fn(&Value) -> F<T>) -> F<Vec<T>> {
    let list = list(v, form)?;
    if list.is_empty() {
        return Err(NotInForm("an empty list"));
    }
    Ok(list)
}

/// An array of exactly the items a form names.
fn items<'a, const N: usize>(v: &'a Value, why: &'static str) -> F<&'a [Value; N]> {
    match v {
        Value::Array(a) => a.as_slice().try_into().map_err(|_| NotInForm(why)),
        _ => Err(NotInForm(why)),
    }
}

fn hash_value(h: &Hash) -> Value {
    Value::Bytes(h.to_vec())
}

fn hashes_value(hs: &[Hash]) -> Value {
    list_value(hs, hash_value)
}

fn list_value<T>(list: &[T], value: impl Fn(&T) -> Value) -> Value {
    Value::Array(list.iter().map(value).collect())
}

/// `scheme = 1 / 2 / 3 / hash`: "the form is kept as the bytes have it". Any
/// number is read here, and one that names no founding scheme is for [`rules`]
/// to refuse: "any other value is invalid".
fn scheme(v: &Value) -> F<Scheme> {
    match v {
        Value::Uint(n) => Ok(Scheme::Founding(*n)),
        Value::Bytes(_) => hash(v).map(Scheme::Spec),
        _ => Err(NotInForm("a scheme is a number or a hash")),
    }
}

fn scheme_value(s: &Scheme) -> Value {
    match s {
        Scheme::Founding(n) => Value::Uint(*n),
        Scheme::Spec(h) => hash_value(h),
    }
}

/// `signing-key = [ scheme, key: bstr ]`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SigningKey {
    pub scheme: Scheme,
    pub key: Vec<u8>,
}

impl SigningKey {
    /// Whether a signature is made by this key: same scheme, same key bytes.
    pub fn made(&self, sig: &Signature) -> bool {
        self.scheme == sig.scheme && self.key == sig.key
    }

    pub fn decode(v: &Value) -> F<Self> {
        let [s, key] = items(v, "a signing key is [scheme, key]")?;
        Ok(SigningKey {
            scheme: scheme(s)?,
            key: bytes(key)?,
        })
    }

    pub fn to_value(&self) -> Value {
        Value::Array(vec![
            scheme_value(&self.scheme),
            Value::Bytes(self.key.clone()),
        ])
    }
}

/// `chain-key-commit = [ scheme, commit: hash ]`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChainKeyCommit {
    pub scheme: Scheme,
    pub commit: Hash,
}

impl ChainKeyCommit {
    pub fn decode(v: &Value) -> F<Self> {
        let [s, commit] = items(v, "a chain key commitment is [scheme, commit]")?;
        Ok(ChainKeyCommit {
            scheme: scheme(s)?,
            commit: hash(commit)?,
        })
    }

    pub fn to_value(&self) -> Value {
        Value::Array(vec![scheme_value(&self.scheme), hash_value(&self.commit)])
    }
}

/// `home = [ operator: hash / null, hint: tstr ]`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Home {
    /// `None` is `null`, the identity itself.
    pub operator: Option<Hash>,
    pub hint: String,
}

impl Home {
    pub fn decode(v: &Value) -> F<Self> {
        let [operator, hint] = items(v, "a home is [operator, hint]")?;
        Ok(Home {
            operator: or_null(hash)(operator)?,
            hint: text(hint)?,
        })
    }

    pub fn to_value(&self) -> Value {
        Value::Array(vec![
            self.operator.as_ref().map_or(Value::Null, hash_value),
            Value::Text(self.hint.clone()),
        ])
    }
}

/// `home-rule = [ 0, index: uint ] / [ 1, threshold: uint ]`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomeRule {
    /// One home, authoritative, by its index in the home list, from 0.
    Authoritative(u64),
    /// How many distinct operators' homes must hold a rotation.
    Threshold(u64),
}

impl HomeRule {
    pub fn decode(v: &Value) -> F<Self> {
        const FORM: &str = "a home rule is [0, index] or [1, threshold]";
        match items(v, FORM)? {
            [Value::Uint(0), index] => uint(index).map(HomeRule::Authoritative),
            [Value::Uint(1), threshold] => uint(threshold).map(HomeRule::Threshold),
            _ => Err(NotInForm(FORM)),
        }
    }

    pub fn to_value(&self) -> Value {
        let (form, n) = match self {
            HomeRule::Authoritative(index) => (0, *index),
            HomeRule::Threshold(k) => (1, *k),
        };
        Value::Array(vec![Value::Uint(form), Value::Uint(n)])
    }
}

/// `audit = [ threshold: uint, auditors: [+ hash] ]`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Audit {
    pub threshold: u64,
    pub auditors: Vec<Hash>,
}

impl Audit {
    pub fn decode(v: &Value) -> F<Self> {
        let [threshold, auditors] = items(v, "an audit is [threshold, auditors]")?;
        Ok(Audit {
            threshold: uint(threshold)?,
            auditors: one_or_more(auditors, hash)?,
        })
    }

    pub fn to_value(&self) -> Value {
        Value::Array(vec![
            Value::Uint(self.threshold),
            hashes_value(&self.auditors),
        ])
    }
}

/// `declaration = [ spec: hash, kind: uint, value: any / null ]`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    pub spec: Hash,
    pub kind: u64,
    /// `None` is `null`, which removes the kind.
    pub value: Option<Value>,
}

impl Declaration {
    pub fn decode(v: &Value) -> F<Self> {
        let [spec, kind, value] = items(v, "a declaration is [spec, kind, value]")?;
        Ok(Declaration {
            spec: hash(spec)?,
            kind: uint(kind)?,
            value: (*value != Value::Null).then(|| value.clone()),
        })
    }

    pub fn to_value(&self) -> Value {
        Value::Array(vec![
            hash_value(&self.spec),
            Value::Uint(self.kind),
            self.value.clone().unwrap_or(Value::Null),
        ])
    }
}

/// The `[+ declaration]` of one chain act: "Within one chain act, each pair of
/// specification and kind appears once; a chain act whose list carries a pair
/// twice is outside the format, not an Identity act."
fn declarations(v: &Value) -> F<Vec<Declaration>> {
    let list = one_or_more(v, Declaration::decode)?;
    let twice = list.iter().enumerate().any(|(i, d)| {
        list[..i]
            .iter()
            .any(|before| (before.spec, before.kind) == (d.spec, d.kind))
    });
    if twice {
        return Err(NotInForm("one pair of specification and kind twice"));
    }
    Ok(list)
}

/// `other-side = [ protocol: tstr, identifier: bstr ]`: an account on a
/// protocol, named as that protocol names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OtherSide {
    pub protocol: String,
    pub identifier: Vec<u8>,
}

impl OtherSide {
    /// The protocol a MOR identity is written with: "`mor`, three small letters
    /// exactly".
    pub const MOR: &'static str = "mor";

    pub fn decode(v: &Value) -> F<Self> {
        let [protocol, identifier] = items(v, "an other side is [protocol, identifier]")?;
        Ok(OtherSide {
            protocol: text(protocol)?,
            identifier: bytes(identifier)?,
        })
    }

    pub fn to_value(&self) -> Value {
        Value::Array(vec![
            Value::Text(self.protocol.clone()),
            Value::Bytes(self.identifier.clone()),
        ])
    }
}

/// The value of an end: `true / other-side` (type 1; rule 14, The end).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// `true`: an end with no pointer.
    NoPointer,
    /// An `other-side`: the transfer.
    Transfer(OtherSide),
}

impl End {
    pub fn decode(v: &Value) -> F<Self> {
        match v {
            Value::Bool(true) => Ok(End::NoPointer),
            v => OtherSide::decode(v)
                .map(End::Transfer)
                .map_err(|_| NotInForm("an end is true or [protocol, identifier]")),
        }
    }

    /// As a rotation carries it, `identity` being this part's fingerprint.
    pub fn to_declaration(&self, identity: &Hash) -> Declaration {
        Declaration {
            spec: *identity,
            kind: kinds::END,
            value: Some(match self {
                End::NoPointer => Value::Bool(true),
                End::Transfer(to) => to.to_value(),
            }),
        }
    }
}

/// `kept-tip = [ act: hash, position: uint, summary: hash ]`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeptTip {
    pub act: Hash,
    pub position: u64,
    /// The running summary including the act at that position.
    pub summary: Hash,
}

impl KeptTip {
    pub fn decode(v: &Value) -> F<Self> {
        let [act, position, summary] = items(v, "a kept tip is [act, position, summary]")?;
        Ok(KeptTip {
            act: hash(act)?,
            position: uint(position)?,
            summary: hash(summary)?,
        })
    }

    pub fn to_value(&self) -> Value {
        Value::Array(vec![
            hash_value(&self.act),
            Value::Uint(self.position),
            hash_value(&self.summary),
        ])
    }
}

/// `route = [ scope: hash / null, hints: [+ tstr], ? kind: 0 / 1 ]`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Route {
    /// A specification's fingerprint; `None` is `null`, everything else.
    pub scope: Option<Hash>,
    pub hints: Vec<String>,
    /// 0, the outbox route, "is the default and is written as absent, never as
    /// 0"; 1 is the inbox route.
    pub kind: u64,
}

impl Route {
    pub fn decode(v: &Value) -> F<Self> {
        const FORM: &str = "a route is [scope, hints], and 1 after them for an inbox";
        let Value::Array(a) = v else {
            return Err(NotInForm(FORM));
        };
        let (scope, hints, kind) = match a.as_slice() {
            [scope, hints] => (scope, hints, 0),
            [scope, hints, Value::Uint(1)] => (scope, hints, 1),
            [_, _, Value::Uint(0)] => {
                return Err(NotInForm("kind 0 is written as absent, never as 0"))
            }
            _ => return Err(NotInForm(FORM)),
        };
        Ok(Route {
            scope: or_null(hash)(scope)?,
            hints: one_or_more(hints, text)?,
            kind,
        })
    }

    pub fn to_value(&self) -> Value {
        let mut a = vec![
            self.scope.as_ref().map_or(Value::Null, hash_value),
            list_value(&self.hints, |h| Value::Text(h.clone())),
        ];
        if self.kind != 0 {
            a.push(Value::Uint(self.kind));
        }
        Value::Array(a)
    }
}

// ---------------------------------------------------------------- the types

/// Type 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Genesis {
    pub signing_key: SigningKey,
    pub chain_key: ChainKeyCommit,
    pub homes: Vec<Home>,
    pub rule: Option<HomeRule>,
    pub declarations: Option<Vec<Declaration>>,
    pub audit: Option<Audit>,
}

/// Type 1. A field that is absent leaves what the chain had in effect; where a
/// field may be `null`, `Some(None)` is the `null` that removes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rotation {
    pub prev: Hash,
    pub position: u64,
    pub signing_key: SigningKey,
    pub chain_key: ChainKeyCommit,
    pub kept: Vec<KeptTip>,
    pub disowned: Option<Vec<Hash>>,
    pub homes: Option<Vec<Home>>,
    pub rule: Option<Option<HomeRule>>,
    pub declarations: Option<Vec<Declaration>>,
    pub audit: Option<Option<Audit>>,
    pub homeless: bool,
    pub closure: bool,
}

/// Type 2.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Receipt {
    pub identity: Hash,
    pub act: Hash,
    pub position: u64,
    pub log_position: u64,
}

/// Type 3. The format admits any version, with field 1 or without: [`rules`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Routes {
    pub version: Version,
    pub routes: Vec<Route>,
}

/// Type 4.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub name: String,
    /// The cMIP that answers task 2 for this claim.
    pub naming: Hash,
}

/// Type 6.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkClaim {
    pub other_side: OtherSide,
    pub proof: Option<Vec<u8>>,
}

/// Type 9.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogSummary {
    pub size: u64,
    pub root: Hash,
    pub prev: Option<Hash>,
}

/// Type 12.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Objection {
    pub identity: Hash,
}

/// Type 13.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Absence {
    pub operator: Hash,
    pub last_summary: Option<Hash>,
}

/// Type 14.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endorsement {
    pub abandoned: Option<Vec<Hash>>,
}

/// What an act of Identity carries, by its type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IdentityAct {
    Genesis(Genesis),
    Rotation(Rotation),
    Receipt(Receipt),
    Routes(Routes),
    Name(Name),
    NameWithdrawal,
    LinkClaim(LinkClaim),
    LinkConfirmation,
    LinkTermination,
    LogSummary(LogSummary),
    Cosignature,
    Objection(Objection),
    Absence(Absence),
    Endorsement(Endorsement),
}

/// A payload's fields, its keys known to be listed, each once.
struct Fields<'a>(Vec<(u64, &'a Value)>);

impl<'a> Fields<'a> {
    fn read(payload: &'a [(Value, Value)], listed: &[u64]) -> R<Self> {
        let mut out: Vec<(u64, &Value)> = Vec::with_capacity(payload.len());
        for (k, v) in payload {
            let Value::Uint(k) = k else {
                return Err(NotIdentity {
                    at: At::Key,
                    why: "a key that is no unsigned integer",
                });
            };
            let not = |why| NotIdentity {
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
        form(v).map(Some).map_err(|e| NotIdentity {
            at: At::Field(k),
            why: e.0,
        })
    }

    fn required<T>(&self, k: u64, form: impl Fn(&Value) -> F<T>) -> R<T> {
        self.optional(k, form)?.ok_or(NotIdentity {
            at: At::Field(k),
            why: "a required field is missing",
        })
    }
}

/// A payload map of the fields that are written.
fn map(fields: Vec<(u64, Option<Value>)>) -> Vec<(Value, Value)> {
    fields
        .into_iter()
        .filter_map(|(k, v)| Some((Value::Uint(k), v?)))
        .collect()
}

fn nullable_value<T>(field: &Option<Option<T>>, value: impl Fn(&T) -> Value) -> Option<Value> {
    field
        .as_ref()
        .map(|v| v.as_ref().map_or(Value::Null, value))
}

fn declarations_value(field: &Option<Vec<Declaration>>) -> Option<Value> {
    field.as_ref().map(|d| list_value(d, Declaration::to_value))
}

impl Routes {
    pub fn decode(payload: &[(Value, Value)]) -> R<Self> {
        let f = Fields::read(payload, &[0, 1, 2])?;
        Ok(Routes {
            version: Version {
                version: f.required(0, uint)?,
                previous: f.optional(1, hash)?,
            },
            routes: f.required(2, |v| list(v, Route::decode))?,
        })
    }

    pub fn to_map(&self) -> Vec<(Value, Value)> {
        map(vec![
            (0, Some(Value::Uint(self.version.version))),
            (1, self.version.previous.as_ref().map(hash_value)),
            (2, Some(list_value(&self.routes, Route::to_value))),
        ])
    }

    /// The inbox for acts of `spec`: the inbox route with that scope, or
    /// else the one with a null scope (relay transport cMIP, "Delivering").
    pub fn inbox(&self, spec: &Hash) -> Option<&Route> {
        let inboxes = || self.routes.iter().filter(|r| r.kind == 1);
        inboxes()
            .find(|r| r.scope.as_ref() == Some(spec))
            .or_else(|| inboxes().find(|r| r.scope.is_none()))
    }
}

impl IdentityAct {
    /// The payload of an act of this part, by its type.
    pub fn decode(type_: u64, payload: &[(Value, Value)]) -> R<Self> {
        let no_type = |why| NotIdentity {
            at: At::Type(type_),
            why,
        };
        let empty = |act| Fields::read(payload, &[]).map(|_| act);
        Ok(match type_ {
            types::GENESIS => {
                let f = Fields::read(payload, &[0, 1, 2, 3, 4, 5])?;
                IdentityAct::Genesis(Genesis {
                    signing_key: f.required(0, SigningKey::decode)?,
                    chain_key: f.required(1, ChainKeyCommit::decode)?,
                    homes: f.required(2, |v| one_or_more(v, Home::decode))?,
                    rule: f.optional(3, HomeRule::decode)?,
                    declarations: f.optional(4, declarations)?,
                    audit: f.optional(5, Audit::decode)?,
                })
            }
            types::ROTATION => {
                let f = Fields::read(payload, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12])?;
                IdentityAct::Rotation(Rotation {
                    prev: f.required(0, hash)?,
                    position: f.required(1, uint)?,
                    signing_key: f.required(2, SigningKey::decode)?,
                    chain_key: f.required(3, ChainKeyCommit::decode)?,
                    kept: f.required(4, |v| list(v, KeptTip::decode))?,
                    disowned: f.optional(5, |v| one_or_more(v, hash))?,
                    homes: f.optional(6, |v| one_or_more(v, Home::decode))?,
                    rule: f.optional(7, or_null(HomeRule::decode))?,
                    declarations: f.optional(8, declarations)?,
                    audit: f.optional(10, or_null(Audit::decode))?,
                    homeless: f.optional(11, only_true)?.is_some(),
                    closure: f.optional(12, only_true)?.is_some(),
                })
            }
            types::RECEIPT => {
                let f = Fields::read(payload, &[0, 1, 2, 3])?;
                IdentityAct::Receipt(Receipt {
                    identity: f.required(0, hash)?,
                    act: f.required(1, hash)?,
                    position: f.required(2, uint)?,
                    log_position: f.required(3, uint)?,
                })
            }
            types::ROUTES => IdentityAct::Routes(Routes::decode(payload)?),
            types::NAME => {
                let f = Fields::read(payload, &[0, 1])?;
                IdentityAct::Name(Name {
                    name: f.required(0, text)?,
                    naming: f.required(1, hash)?,
                })
            }
            types::NAME_WITHDRAWAL => empty(IdentityAct::NameWithdrawal)?,
            types::LINK_CLAIM => {
                let f = Fields::read(payload, &[0, 1])?;
                IdentityAct::LinkClaim(LinkClaim {
                    other_side: f.required(0, OtherSide::decode)?,
                    proof: f.optional(1, bytes)?,
                })
            }
            types::LINK_CONFIRMATION => empty(IdentityAct::LinkConfirmation)?,
            types::LINK_TERMINATION => empty(IdentityAct::LinkTermination)?,
            types::LOG_SUMMARY => {
                let f = Fields::read(payload, &[0, 1, 2])?;
                IdentityAct::LogSummary(LogSummary {
                    size: f.required(0, uint)?,
                    root: f.required(1, hash)?,
                    prev: f.optional(2, hash)?,
                })
            }
            types::COSIGNATURE => empty(IdentityAct::Cosignature)?,
            types::OBJECTION => {
                let f = Fields::read(payload, &[0])?;
                IdentityAct::Objection(Objection {
                    identity: f.required(0, hash)?,
                })
            }
            types::ABSENCE => {
                let f = Fields::read(payload, &[0, 1])?;
                IdentityAct::Absence(Absence {
                    operator: f.required(0, hash)?,
                    last_summary: f.optional(1, hash)?,
                })
            }
            types::ESCAPE_ENDORSEMENT => {
                let f = Fields::read(payload, &[0])?;
                IdentityAct::Endorsement(Endorsement {
                    abandoned: f.optional(0, |v| one_or_more(v, hash))?,
                })
            }
            11 | types::WITNESS | types::CHAIN_SIGNATURE => {
                return Err(no_type("not written, and never reused"))
            }
            _ => return Err(no_type("Identity does not define it")),
        })
    }

    pub fn type_(&self) -> u64 {
        match self {
            IdentityAct::Genesis(_) => types::GENESIS,
            IdentityAct::Rotation(_) => types::ROTATION,
            IdentityAct::Receipt(_) => types::RECEIPT,
            IdentityAct::Routes(_) => types::ROUTES,
            IdentityAct::Name(_) => types::NAME,
            IdentityAct::NameWithdrawal => types::NAME_WITHDRAWAL,
            IdentityAct::LinkClaim(_) => types::LINK_CLAIM,
            IdentityAct::LinkConfirmation => types::LINK_CONFIRMATION,
            IdentityAct::LinkTermination => types::LINK_TERMINATION,
            IdentityAct::LogSummary(_) => types::LOG_SUMMARY,
            IdentityAct::Cosignature => types::COSIGNATURE,
            IdentityAct::Objection(_) => types::OBJECTION,
            IdentityAct::Absence(_) => types::ABSENCE,
            IdentityAct::Endorsement(_) => types::ESCAPE_ENDORSEMENT,
        }
    }

    /// The payload as an inside carries it, or why this value has none: what
    /// a format refuses to read, it refuses to write.
    pub fn to_map(&self) -> R<Vec<(Value, Value)>> {
        let payload = self.fields();
        IdentityAct::decode(self.type_(), &payload)?;
        Ok(payload)
    }

    fn fields(&self) -> Vec<(Value, Value)> {
        match self {
            IdentityAct::Genesis(g) => map(vec![
                (0, Some(g.signing_key.to_value())),
                (1, Some(g.chain_key.to_value())),
                (2, Some(list_value(&g.homes, Home::to_value))),
                (3, g.rule.as_ref().map(HomeRule::to_value)),
                (4, declarations_value(&g.declarations)),
                (5, g.audit.as_ref().map(Audit::to_value)),
            ]),
            IdentityAct::Rotation(r) => map(vec![
                (0, Some(hash_value(&r.prev))),
                (1, Some(Value::Uint(r.position))),
                (2, Some(r.signing_key.to_value())),
                (3, Some(r.chain_key.to_value())),
                (4, Some(list_value(&r.kept, KeptTip::to_value))),
                (5, r.disowned.as_deref().map(hashes_value)),
                (6, r.homes.as_ref().map(|h| list_value(h, Home::to_value))),
                (7, nullable_value(&r.rule, HomeRule::to_value)),
                (8, declarations_value(&r.declarations)),
                (10, nullable_value(&r.audit, Audit::to_value)),
                (11, r.homeless.then_some(Value::Bool(true))),
                (12, r.closure.then_some(Value::Bool(true))),
            ]),
            IdentityAct::Receipt(r) => map(vec![
                (0, Some(hash_value(&r.identity))),
                (1, Some(hash_value(&r.act))),
                (2, Some(Value::Uint(r.position))),
                (3, Some(Value::Uint(r.log_position))),
            ]),
            IdentityAct::Routes(r) => r.to_map(),
            IdentityAct::Name(n) => map(vec![
                (0, Some(Value::Text(n.name.clone()))),
                (1, Some(hash_value(&n.naming))),
            ]),
            IdentityAct::LinkClaim(c) => map(vec![
                (0, Some(c.other_side.to_value())),
                (1, c.proof.clone().map(Value::Bytes)),
            ]),
            IdentityAct::LogSummary(s) => map(vec![
                (0, Some(Value::Uint(s.size))),
                (1, Some(hash_value(&s.root))),
                (2, s.prev.as_ref().map(hash_value)),
            ]),
            IdentityAct::Objection(o) => map(vec![(0, Some(hash_value(&o.identity)))]),
            IdentityAct::Absence(a) => map(vec![
                (0, Some(hash_value(&a.operator))),
                (1, a.last_summary.as_ref().map(hash_value)),
            ]),
            IdentityAct::Endorsement(e) => map(vec![(0, e.abandoned.as_deref().map(hashes_value))]),
            IdentityAct::NameWithdrawal
            | IdentityAct::LinkConfirmation
            | IdentityAct::LinkTermination
            | IdentityAct::Cosignature => vec![],
        }
    }
}

/// Whether an opened act is an Identity act: `None` where its `spec` is not
/// `identity`, and so claims nothing of this part; otherwise what it carries, or
/// why it is not an Identity act.
pub fn read_act(identity: &Hash, inside: &Inside) -> Option<R<IdentityAct>> {
    (&inside.spec == identity).then(|| {
        let act = IdentityAct::decode(inside.type_, &inside.payload)?;
        // Of these three, "more entries, or none, puts the act outside its
        // format". Of the other types that name an act in `objects`, the text
        // says how many are enough, and nothing of one that names none.
        let names_one = matches!(
            act,
            IdentityAct::Objection(_) | IdentityAct::Absence(_) | IdentityAct::Endorsement(_)
        );
        if names_one && inside.objects.as_ref().map_or(0, Vec::len) != 1 {
            return Err(NotIdentity {
                at: At::Objects,
                why: "names exactly one entry, [identity, homeless rotation]",
            });
        }
        Ok(act)
    })
}

/// Whether an act names `target` in `objects`, in the chain `chain`: an
/// entry `[chain, target]`.
pub fn names(inside: &Inside, chain: &Hash, target: &Hash) -> bool {
    inside.objects.as_ref().is_some_and(|os| {
        os.iter()
            .any(|o| &o.chain == chain && &o.predecessor == target)
    })
}

// ---------------------------------------------------------------- homes and rules

/// A home's operator, as rule 2 counts homes: "every entry whose operator is
/// `null`, and every entry naming the identity itself, count together as one
/// operator, the identity".
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Operator {
    /// Self-hosted: the identity is its own home.
    Own,
    Id(Hash),
}

/// The distinct operators of a home list, in order of first appearance.
/// `identity` is the identity's own hash, unknown at genesis.
pub fn operators(homes: &[Home], identity: Option<&Hash>) -> Vec<Operator> {
    let mut out = Vec::new();
    for h in homes {
        let op = operator_of(h, identity);
        if !out.contains(&op) {
            out.push(op);
        }
    }
    out
}

/// The operator of one home.
pub fn operator_of(h: &Home, identity: Option<&Hash>) -> Operator {
    match &h.operator {
        None => Operator::Own,
        Some(o) if Some(o) == identity => Operator::Own,
        Some(o) => Operator::Id(*o),
    }
}

/// The rule that decides which rotation counts, once the default of rule 32
/// is applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effective {
    /// One home decides: a single operator, or the authoritative home. With
    /// several operators and a self-hosted home, the self-host by default.
    Single(Operator),
    /// Homes of at least this many distinct operators must hold the rotation.
    Threshold(u64),
}

/// Whether a declared home rule fits the homes in effect with it (rule 2).
pub fn rule_valid(rule: &HomeRule, homes: &[Home], identity: Option<&Hash>) -> bool {
    let d = operators(homes, identity).len() as u64;
    d >= 2
        && match *rule {
            HomeRule::Authoritative(index) => index < homes.len() as u64,
            HomeRule::Threshold(k) => k <= d && 2 * k > d,
        }
}

/// Whether an audit is satisfiable: "the threshold is 1 or more and at most the
/// number of distinct auditors" (rule 37).
pub fn audit_valid(a: &Audit) -> bool {
    let mut distinct = a.auditors.clone();
    distinct.sort();
    distinct.dedup();
    a.threshold >= 1 && a.threshold <= distinct.len() as u64
}

/// The effective rule for a home list and an optional declared rule (rule 32).
/// The declared rule must already be valid for these homes.
pub fn effective(homes: &[Home], rule: Option<&HomeRule>, identity: Option<&Hash>) -> Effective {
    let ops = operators(homes, identity);
    match rule {
        Some(HomeRule::Authoritative(i)) => {
            Effective::Single(operator_of(&homes[*i as usize], identity))
        }
        Some(HomeRule::Threshold(k)) => Effective::Threshold(*k),
        None if ops.len() == 1 => Effective::Single(ops[0]),
        None if ops.contains(&Operator::Own) => Effective::Single(Operator::Own),
        None => Effective::Threshold(ops.len() as u64 / 2 + 1),
    }
}
