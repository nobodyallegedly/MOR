//! **What only an older draft's Identity had, for the older Agreements module
//! alone**, and the state of an identity's chain the chain verifier reckons with.
//! None of the leftovers is the text's, whose formats are [`super`]'s:
//!
//! - an identity with no signing key, a "collective": its genesis declares none
//!   and is signed by a chain key, and so does no rotation of it;
//! - a rotation's successor, at field 9;
//! - the witness act, type 15, which acknowledges other identities' acts;
//! - the chain signature, type 16, which a chain key makes and which is no
//!   rotation.
//!
//! That module's acts rest on them, so a verifier made for it
//! ([`crate::chain::Verifier::with_mirs`]) reads them still, by [`read`]. To any
//! other verifier each is what the text makes it, not an Identity act.
//!
//! They go when the older Agreements module does. The chain verifier's rules,
//! which run on [`Payload`] and [`ChainState`], are brought to the text before
//! that, and then nothing here is left but what that module asks for.

use super::{
    declarations_value, effective, hash, hash_value, hashes_value, list_value, map, nullable_value,
    operators, or_null, rule_valid, rules, types, uint, Absence, Audit, ChainKeyCommit,
    Declaration, Effective, Endorsement, Fields, Home, HomeRule, IdentityAct, KeptTip, LogSummary,
    NotInForm, Objection, Operator, Receipt, SigningKey, F,
};
use crate::act::{Act, Inside, Scheme, Signature};
use crate::answers::Answer;
use crate::cbor::Value;
use crate::hash::Hash;
use crate::sig;

/// `successor = [ protocol: tstr, identifier: bstr ]`, a rotation's field 9.
pub use super::OtherSide as Successor;

/// Type 0, as the text has it, or with no signing key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Genesis {
    /// Absent for a collective, which has none for good.
    pub signing_key: Option<SigningKey>,
    pub chain_key: ChainKeyCommit,
    pub homes: Vec<Home>,
    pub rule: Option<HomeRule>,
    pub declarations: Option<Vec<Declaration>>,
    pub audit: Option<Audit>,
}

/// Type 1, as the text has it, or with no signing key, or with a successor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rotation {
    pub prev: Hash,
    pub position: u64,
    /// Absent exactly for a collective.
    pub signing_key: Option<SigningKey>,
    pub chain_key: ChainKeyCommit,
    pub kept: Vec<KeptTip>,
    pub disowned: Option<Vec<Hash>>,
    pub homes: Option<Vec<Home>>,
    pub rule: Option<Option<HomeRule>>,
    pub declarations: Option<Vec<Declaration>>,
    pub successor: Option<Option<Successor>>,
    pub audit: Option<Option<Audit>>,
    pub homeless: bool,
    pub closure: bool,
}

/// Type 16: an identity-chain act signed with the revealed chain key, naming the
/// act it signs. It commits the next chain key and changes nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChainSignature {
    pub prev: Hash,
    pub position: u64,
    pub chain_key: ChainKeyCommit,
    /// The act it signs; what the signature means is the signed act's layer's.
    pub signs: Hash,
}

/// What an act of Identity carries, as the chain verifier reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payload {
    Genesis(Genesis),
    Rotation(Rotation),
    ChainSignature(ChainSignature),
    Receipt(Receipt),
    LogSummary(LogSummary),
    Cosignature,
    Objection(Objection),
    Absence(Absence),
    Endorsement(Endorsement),
    /// Type 15: its payload is empty; what it witnesses is in its `acks`.
    Witness,
    /// Routes, names and links (types 3 to 8): not needed for the identity
    /// chain.
    Other(u64),
}

impl From<super::Genesis> for Genesis {
    fn from(g: super::Genesis) -> Self {
        Genesis {
            signing_key: Some(g.signing_key),
            chain_key: g.chain_key,
            homes: g.homes,
            rule: g.rule,
            declarations: g.declarations,
            audit: g.audit,
        }
    }
}

impl From<super::Rotation> for Rotation {
    fn from(r: super::Rotation) -> Self {
        Rotation {
            prev: r.prev,
            position: r.position,
            signing_key: Some(r.signing_key),
            chain_key: r.chain_key,
            kept: r.kept,
            disowned: r.disowned,
            homes: r.homes,
            rule: r.rule,
            declarations: r.declarations,
            successor: None,
            audit: r.audit,
            homeless: r.homeless,
            closure: r.closure,
        }
    }
}

impl From<IdentityAct> for Payload {
    fn from(act: IdentityAct) -> Self {
        let type_ = act.type_();
        match act {
            IdentityAct::Genesis(g) => Payload::Genesis(g.into()),
            IdentityAct::Rotation(r) => Payload::Rotation(r.into()),
            IdentityAct::Receipt(r) => Payload::Receipt(r),
            IdentityAct::LogSummary(s) => Payload::LogSummary(s),
            IdentityAct::Cosignature => Payload::Cosignature,
            IdentityAct::Objection(o) => Payload::Objection(o),
            IdentityAct::Absence(a) => Payload::Absence(a),
            IdentityAct::Endorsement(e) => Payload::Endorsement(e),
            IdentityAct::Routes(_)
            | IdentityAct::Name(_)
            | IdentityAct::NameWithdrawal
            | IdentityAct::LinkClaim(_)
            | IdentityAct::LinkConfirmation
            | IdentityAct::LinkTermination => Payload::Other(type_),
        }
    }
}

/// What an act of Identity carries, or every answer against it, the text's; of
/// any other act, the answers against it ([`rules::check`]). Where `leftovers`,
/// an act of Identity the text refuses is read once more as one of the older
/// draft's; still refused, the answers are the text's.
pub fn read(
    identity: &Hash,
    act: &Act,
    inside: &Inside,
    leftovers: bool,
) -> Option<Result<Payload, Vec<Answer>>> {
    let against = match rules::check(identity, act, inside)? {
        Ok(read) => return Some(Ok(read.into())),
        Err(against) => against,
    };
    let older = (leftovers && inside.spec == *identity)
        .then(|| leftover(identity, act, inside))
        .flatten();
    Some(older.ok_or(against))
}

/// An act of a kind only the older draft had, within its format and past the
/// checks its own bytes decide. A genesis or a rotation is put to the text's
/// checks, with what the older draft left out or added set apart.
fn leftover(identity: &Hash, act: &Act, inside: &Inside) -> Option<Payload> {
    let written = |k| inside.payload.iter().any(|(n, _)| *n == Value::Uint(k));
    let o = &act.outside;
    match inside.type_ {
        types::GENESIS if !written(0) && act.signature.scheme == sig::SLH_128S => {
            let (mut act, mut inside) = (act.clone(), inside.clone());
            let key = stand_in();
            act.signature = Signature {
                scheme: key.scheme,
                key: key.key.clone(),
                sig: vec![],
            };
            inside.payload.push((Value::Uint(0), key.to_value()));
            let IdentityAct::Genesis(g) = rules::check(identity, &act, &inside)?.ok()? else {
                return None;
            };
            // In place of a signing key it declares its founding agreement.
            g.declarations.as_ref()?;
            let signing_key = None;
            Some(Payload::Genesis(Genesis {
                signing_key,
                ..g.into()
            }))
        }
        types::ROTATION if !written(2) || written(9) => {
            let mut inside = inside.clone();
            let keyless = !written(2);
            if keyless {
                inside.payload.push((Value::Uint(2), stand_in().to_value()));
            }
            let successor = inside
                .payload
                .iter()
                .position(|(k, _)| *k == Value::Uint(9))
                .map(|i| or_null(Successor::decode)(&inside.payload.remove(i).1))
                .transpose()
                .ok()?;
            let IdentityAct::Rotation(r) = rules::check(identity, act, &inside)?.ok()? else {
                return None;
            };
            let mut r = Rotation::from(r);
            r.successor = successor;
            if keyless {
                r.signing_key = None;
            }
            Some(Payload::Rotation(r))
        }
        types::WITNESS => {
            let stands = o.is_public()
                && o.signer.is_some()
                && o.binding.is_some()
                && inside.prev.is_some()
                && rules::by_chain_key(act).is_none()
                && inside.payload.is_empty()
                && inside.objects.is_none()
                && inside.acks.as_ref().is_some_and(|a| !a.is_empty());
            stands.then_some(Payload::Witness)
        }
        types::CHAIN_SIGNATURE => {
            let f = Fields::read(&inside.payload, &[0, 1, 2, 3]).ok()?;
            let c = ChainSignature {
                prev: f.required(0, hash).ok()?,
                position: f.required(1, uint).ok()?,
                chain_key: f.required(2, ChainKeyCommit::decode).ok()?,
                signs: f.required(3, hash).ok()?,
            };
            let stands = o.is_public()
                && o.signer.is_some()
                && o.binding.is_none()
                && inside.prev.is_none()
                && c.position >= 1
                && act.signature.scheme == sig::SLH_128S
                && c.chain_key.scheme == sig::SLH_128S;
            stands.then_some(Payload::ChainSignature(c))
        }
        _ => None,
    }
}

/// Where the text asks a signing key of a chain act that declares none: nobody's
/// key, put in for the text's checks and taken out after them.
fn stand_in() -> SigningKey {
    SigningKey {
        scheme: sig::SCHNORR,
        key: vec![0; 32],
    }
}

/// A grant's key, as the older Agreements module reads field 9 of its grants: 32
/// bytes under that draft's schemes 1 to 3, or any key under a scheme named by a
/// hash. A signature under 3 or a hash makes the act that carries it invalid
/// ([`sig::check_act`]).
pub fn signing_key(v: &Value) -> F<SigningKey> {
    let key = SigningKey::decode(v)?;
    match key.scheme {
        Scheme::Spec(_) => Ok(key),
        Scheme::Founding(1..=3) if key.key.len() == 32 => Ok(key),
        Scheme::Founding(1..=3) => Err(NotInForm("a key of a founding scheme is 32 bytes")),
        Scheme::Founding(_) => Err(NotInForm("a scheme is 1, 2, 3 or a hash")),
    }
}

impl Payload {
    /// The payload as an inside carries it, whether a format admits it or not.
    pub fn to_map(&self) -> Vec<(Value, Value)> {
        match self {
            Payload::Genesis(g) => map(vec![
                (0, g.signing_key.as_ref().map(SigningKey::to_value)),
                (1, Some(g.chain_key.to_value())),
                (2, Some(list_value(&g.homes, Home::to_value))),
                (3, g.rule.as_ref().map(HomeRule::to_value)),
                (4, declarations_value(&g.declarations)),
                (5, g.audit.as_ref().map(Audit::to_value)),
            ]),
            Payload::Rotation(r) => map(vec![
                (0, Some(hash_value(&r.prev))),
                (1, Some(Value::Uint(r.position))),
                (2, r.signing_key.as_ref().map(SigningKey::to_value)),
                (3, Some(r.chain_key.to_value())),
                (4, Some(list_value(&r.kept, KeptTip::to_value))),
                (5, r.disowned.as_deref().map(hashes_value)),
                (6, r.homes.as_ref().map(|h| list_value(h, Home::to_value))),
                (7, nullable_value(&r.rule, HomeRule::to_value)),
                (8, declarations_value(&r.declarations)),
                (9, nullable_value(&r.successor, Successor::to_value)),
                (10, nullable_value(&r.audit, Audit::to_value)),
                (11, r.homeless.then_some(Value::Bool(true))),
                (12, r.closure.then_some(Value::Bool(true))),
            ]),
            Payload::ChainSignature(c) => map(vec![
                (0, Some(hash_value(&c.prev))),
                (1, Some(Value::Uint(c.position))),
                (2, Some(c.chain_key.to_value())),
                (3, Some(hash_value(&c.signs))),
            ]),
            Payload::Receipt(r) => IdentityAct::Receipt(*r).fields(),
            Payload::LogSummary(s) => IdentityAct::LogSummary(*s).fields(),
            Payload::Objection(o) => IdentityAct::Objection(*o).fields(),
            Payload::Absence(a) => IdentityAct::Absence(*a).fields(),
            Payload::Endorsement(e) => IdentityAct::Endorsement(e.clone()).fields(),
            Payload::Cosignature | Payload::Witness | Payload::Other(_) => vec![],
        }
    }

    /// The type number of this payload.
    pub fn type_(&self) -> u64 {
        match self {
            Payload::Genesis(_) => types::GENESIS,
            Payload::Rotation(_) => types::ROTATION,
            Payload::ChainSignature(_) => types::CHAIN_SIGNATURE,
            Payload::Receipt(_) => types::RECEIPT,
            Payload::LogSummary(_) => types::LOG_SUMMARY,
            Payload::Cosignature => types::COSIGNATURE,
            Payload::Objection(_) => types::OBJECTION,
            Payload::Absence(_) => types::ABSENCE,
            Payload::Endorsement(_) => types::ESCAPE_ENDORSEMENT,
            Payload::Witness => types::WITNESS,
            Payload::Other(t) => *t,
        }
    }
}

// ---------------------------------------------------------------- the state an identity-chain act sets

/// What the identity chain says after a given act: keys, homes, rules and
/// the high-risk settings (declarations, succession).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainState {
    pub identity: Hash,
    /// The signing key in effect; `None` for good for a collective.
    pub signing_key: Option<SigningKey>,
    pub chain_key: ChainKeyCommit,
    pub homes: Vec<Home>,
    pub rule: Option<HomeRule>,
    pub audit: Option<Audit>,
    /// The latest declaration of each (spec, kind); a null removes the kind.
    pub declarations: Vec<Declaration>,
    pub successor: Option<Successor>,
}

fn merge_declarations(into: &mut Vec<Declaration>, new: &[Declaration]) {
    for d in new {
        into.retain(|x| !(x.spec == d.spec && x.kind == d.kind));
        if d.value.is_some() {
            into.push(d.clone());
        }
    }
}

impl ChainState {
    /// The state genesis sets. `identity` is the genesis act id.
    pub fn genesis(identity: Hash, g: &Genesis) -> Self {
        let mut declarations = Vec::new();
        merge_declarations(&mut declarations, g.declarations.as_deref().unwrap_or(&[]));
        ChainState {
            identity,
            signing_key: g.signing_key.clone(),
            chain_key: g.chain_key,
            homes: g.homes.clone(),
            rule: g.rule,
            audit: g.audit.clone(),
            declarations,
            successor: None,
        }
    }

    /// The state after a rotation whose own bytes were checked ([`rules`]), or
    /// why it is invalid after this one.
    ///
    /// A home rule the rotation leaves in place must still fit the homes it
    /// sets (rule 8).
    pub fn apply(&self, r: &Rotation) -> Result<ChainState, &'static str> {
        // A new signing key exactly when the genesis declares one; a rotation
        // of a collective names no kept tip.
        if self.signing_key.is_some() != r.signing_key.is_some() {
            return Err(
                "a rotation carries a new signing key exactly when the genesis declares one",
            );
        }
        if self.signing_key.is_none() && !r.kept.is_empty() {
            return Err("a rotation of an identity with no signing key names no kept tip");
        }
        let homes = r.homes.clone().unwrap_or_else(|| self.homes.clone());
        let rule = r.rule.unwrap_or(self.rule);
        if rule.is_some_and(|rule| !rule_valid(&rule, &homes, Some(&self.identity))) {
            return Err(
                "the home rule in effect after it does not fit the homes in effect after it",
            );
        }
        let mut declarations = self.declarations.clone();
        merge_declarations(&mut declarations, r.declarations.as_deref().unwrap_or(&[]));
        Ok(ChainState {
            identity: self.identity,
            signing_key: r.signing_key.clone(),
            chain_key: r.chain_key,
            homes,
            rule,
            audit: r.audit.clone().unwrap_or_else(|| self.audit.clone()),
            declarations,
            successor: r
                .successor
                .clone()
                .unwrap_or_else(|| self.successor.clone()),
        })
    }

    /// The state after a chain signature: the next chain key committed,
    /// nothing else changed.
    pub fn sign(&self, c: &ChainSignature) -> ChainState {
        ChainState {
            chain_key: c.chain_key,
            ..self.clone()
        }
    }

    /// The distinct operators of the homes in effect.
    pub fn operators(&self) -> Vec<Operator> {
        operators(&self.homes, Some(&self.identity))
    }

    /// The effective home rule (the default of rule 32 applied).
    pub fn effective(&self) -> Effective {
        effective(&self.homes, self.rule.as_ref(), Some(&self.identity))
    }
}
