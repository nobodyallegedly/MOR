// TEST-ONLY STAND-IN. A copy, logic unchanged, of the default control cMIP
// (crate `mor-control`, cmips/control/src/, now in the Dubsar repository) as it stood in this repository at
// commit 411f9366bb7c72d41e2ada95079dda54c589ac47, kept only for the core's
// tests and vector generators, which build collectives naming it. The cMIP
// itself lives in the Dubsar repository. Nothing here is the core's: it is
// never part of the library or its WebAssembly, and it goes when the tests
// that need it go. Each test file brings it in with `#[path]` as a module
// named `mor_control`; not every file uses every part, hence the allow below.
// Left out, as nothing in core/ reaches it: `stated::Stated::held`.
#![allow(dead_code)]

//! The default control cMIP, draft 2 (`cmips/cmip-collective-control-draft-2.md` in the Dubsar repository;
//! Agreements draft 19, rule 99).
//!
//! In plain words: a collective names this cMIP in its terms' field 35,
//! with its parameters: its areas finer than a layer (parameter 34), their
//! words (20), the holders' rule of each stake (30) and, in a clone that is
//! an issuance, the offer it follows (32). Each parameter keeps the number
//! and the encoding the terms field it replaces had. The core never reads
//! them: it asks this model, which answers its queries
//! ([`mor_core::agreements::control::ControlModel`]).
//!
//! Test data: the cMIP's hash here is a stand-in, SHA-256 of a label, until
//! its specification is published with its creator.

use mor_core::agreements::control::{Answers, ControlModel, Held};
use mor_core::agreements::{AgreementsError, Control, HoldersEntry, IssuesUnder, Terms};
use mor_core::cbor::Value;
use mor_core::hash::{sha256, Hash};
use std::rc::Rc;

/// What an operational clone needs (rules 63, 64).
pub mod tiers;

/// The areas' format check.
pub mod areas;

/// Issuance with pre-emption (rule 96), from the line's facts.
pub mod issuance;

/// This cMIP's own acts (types 26 to 28, of its specification).
pub mod acts;

/// A stand-in model whose per-act answers a verifier is told (test data).
pub mod stated;

type R<T> = Result<T, AgreementsError>;

/// The stand-in hash of this cMIP's specification (test data). Its label
/// still says draft 1: it is a label, not the text's hash, and keeping it
/// keeps every vector naming this cMIP byte for byte.
pub fn cmip() -> Hash {
    sha256(b"cMIP: A collective's control, draft 1 (stand-in)")
}

/// This cMIP, as a verifier holds it.
pub struct Default;

/// The control models a client holds by default: this one (Agreements rule
/// 98's client conformance: "a client acting for or reading a collective
/// holds the default control cMIP").
pub fn held() -> Held {
    vec![(cmip(), Rc::new(Default) as Rc<dyn ControlModel>)]
}

/// A second stand-in hash for this cMIP's text (test data): another model
/// to a verifier, giving areas of the same ids. The published vectors use it
/// for a change of control model (Agreements rule 74, F428).
pub fn twin() -> Hash {
    sha256(b"cMIP: A collective's control, published again under another hash (stand-in)")
}

/// This cMIP held under [`twin`] as well.
pub fn held_twin() -> Held {
    vec![(twin(), Rc::new(Default) as Rc<dyn ControlModel>)]
}

/// Name this cMIP as `t`'s control model, its parameters packed from the
/// answers `t` holds, fresh at every encoding.
pub fn install(t: &mut Terms) {
    t.control = Some(Control { cmip: cmip(), params: params(t), pack: Some(params) });
}

/// The parameters for the answers `t` holds: a map keyed 20, 30, 32 and 34,
/// each as the terms field of that number was encoded.
pub fn params(t: &Terms) -> Value {
    let mut m: Vec<(Value, Value)> = vec![];
    if let Some(w) = &t.area_words {
        m.push((Value::Uint(20), Value::Map(w.iter().map(|(id, s)| (Value::Uint(*id), Value::Text(s.clone()))).collect())));
    }
    if let Some(x) = &t.holders_rules {
        m.push((
            Value::Uint(30),
            Value::Array(
                x.iter()
                    .map(|e| {
                        let mut a = vec![Value::Uint(e.stake), e.rule.to_value()];
                        if e.waived {
                            a.push(Value::Bool(true));
                        }
                        Value::Array(a)
                    })
                    .collect(),
            ),
        ));
    }
    match &t.issues_under {
        Some(IssuesUnder::Offer(h)) => m.push((Value::Uint(32), Value::Bytes(h.to_vec()))),
        Some(IssuesUnder::Waived) => m.push((Value::Uint(32), Value::Array(vec![Value::Uint(0)]))),
        None => {}
    }
    if let Some(a) = &t.areas {
        m.push((Value::Uint(34), Value::Array(a.iter().map(|x| x.to_value()).collect())));
    }
    Value::Map(m)
}

fn shape(w: &'static str) -> AgreementsError {
    AgreementsError::Shape(w)
}
fn uint(v: &Value, w: &'static str) -> R<u64> {
    match v {
        Value::Uint(n) => Ok(*n),
        _ => Err(shape(w)),
    }
}
fn nonempty<'a>(v: &'a Value, w: &'static str) -> R<&'a [Value]> {
    match v {
        Value::Array(a) if !a.is_empty() => Ok(a),
        _ => Err(shape(w)),
    }
}
fn hash32(v: &Value, w: &'static str) -> R<Hash> {
    match v {
        Value::Bytes(b) if b.len() == 32 => Ok(Hash::try_from(&b[..]).map_err(|_| shape(w))?),
        _ => Err(shape(w)),
    }
}

impl ControlModel for Default {
    fn read(&self, params: &Value) -> R<Answers> {
        let Value::Map(m) = params else { return Err(shape("the default control cMIP's parameters: a map")) };
        let mut out = Answers::default();
        let mut last = None;
        for (k, v) in m {
            let n = uint(k, "a parameter's key")?;
            if last.is_some_and(|l| l >= n) {
                return Err(shape("parameters, ascending by key"));
            }
            last = Some(n);
            match n {
                20 => {
                    let Value::Map(w) = v else { return Err(shape("parameter 20, area words")) };
                    if w.is_empty() {
                        return Err(shape("parameter 20, area words"));
                    }
                    out.area_words = Some(
                        w.iter()
                            .map(|(k, v)| match v {
                                Value::Text(t) => Ok((uint(k, "area words id")?, t.clone())),
                                _ => Err(shape("area words")),
                            })
                            .collect::<R<_>>()?,
                    );
                }
                30 => {
                    out.holders_rules = Some(
                        nonempty(v, "holders' rules")?
                            .iter()
                            .map(|e| {
                                let Value::Array(a) = e else { return Err(shape("holders' rules: an entry is [stake, holders-rule, ? waived: true]")) };
                                if a.len() < 2 || a.len() > 3 {
                                    return Err(shape("holders' rules: an entry is [stake, holders-rule, ? waived: true]"));
                                }
                                let waived = match a.get(2) {
                                    None => false,
                                    Some(Value::Bool(true)) => true,
                                    Some(_) => return Err(shape("holders' rules: a standing waiver is written true")),
                                };
                                Ok(HoldersEntry { stake: uint(&a[0], "holders' rules: the stake")?, rule: mor_core::agreements::holders_rule(&a[1])?, waived })
                            })
                            .collect::<R<_>>()?,
                    );
                }
                32 => {
                    out.issues_under = Some(match v {
                        Value::Array(a) if a.len() == 1 && a[0] == Value::Uint(0) => IssuesUnder::Waived,
                        _ => IssuesUnder::Offer(hash32(v, "issues under: the issuance offer, or [0]")?),
                    });
                }
                34 => {
                    out.areas = Some(nonempty(v, "parameter 34, areas")?.iter().map(mor_core::agreements::area).collect::<R<_>>()?);
                }
                _ => return Err(shape("the default control cMIP's parameters are 20, 30, 32 and 34")),
            }
        }
        Ok(out)
    }

    fn pack(&self) -> Option<fn(&Terms) -> Value> {
        Some(params)
    }

    fn act_kind(&self, type_: u64) -> Option<mor_core::agreements::control::ActKind> {
        acts::kind(type_)
    }

    fn act_format(&self, inside: &mor_core::act::Inside) -> R<()> {
        acts::in_format(inside)
    }

    fn read_offer(&self, inside: &mor_core::act::Inside) -> R<mor_core::agreements::control::OfferRead> {
        acts::IssuanceOffer::decode(inside).map(|o| (&o).into())
    }

    fn read_proxy(&self, inside: &mor_core::act::Inside) -> R<mor_core::agreements::control::ProxyRead> {
        acts::Proxy::decode(inside).map(|p| (&p).into())
    }

    fn read_revocation(&self, inside: &mor_core::act::Inside) -> R<Hash> {
        acts::decode_proxy_revocation(inside)
    }

    fn check(&self, t: &Terms, mirs: &mor_core::agreements::Mirs) -> R<()> {
        areas::check_areas(t, mirs)
    }

    fn clone_powers(&self, parent: &Terms, clone: &Terms, ops: &[mor_core::agreements::Change], ext_layers: &dyn Fn(&Hash) -> R<Vec<u64>>) -> R<Vec<mor_core::agreements::Power>> {
        tiers::clone_powers(parent, clone, ops, ext_layers)
    }

    fn issuance(&self, parent: &Terms, clone: &Terms, facts: &mor_core::agreements::control::IssuanceFacts) -> R<Result<Option<Vec<Hash>>, mor_core::agreements::CloneState>> {
        issuance::issuance(parent, clone, facts)
    }

    /// Rule 97: the holder's own vote beats its proxy's; its latest proxy
    /// the line placed, unrevoked, scoped to this version or standing, votes
    /// where the proxy's signature act is among those the line names.
    fn proxy_votes(&self, facts: &mor_core::agreements::control::ProxyFacts, version: &Hash, proxy_signed: &dyn Fn(&Hash) -> bool) -> bool {
        if facts.own_vote {
            return false;
        }
        match &facts.latest {
            Some((p, revoked)) => !revoked && !p.scoped.is_some_and(|v| v != *version) && proxy_signed(&p.proxy),
            None => false,
        }
    }
}

/// This cMIP as terms name it, its parameters packed fresh from the terms'
/// answers at every encoding (for terms built in memory).
pub fn control() -> Control {
    Control { cmip: cmip(), params: Value::Map(vec![]), pack: Some(params) }
}

/// Decode a terms payload and read its control model's answers through the
/// models a client holds by default ([`held`]): terms as a client reads them.
pub fn decode(p: &[(Value, Value)]) -> R<Terms> {
    let mut t = Terms::decode(p)?;
    if !mor_core::agreements::control::fill(&mut t, &held())? {
        return Err(AgreementsError::Missing(t.control.as_ref().expect("named").cmip));
    }
    Ok(t)
}

/// Terms built in memory, checked as a client holding this cMIP checks them:
/// the core's checks, then this model's check of its answers.
pub fn check(t: &Terms, mirs: &mor_core::agreements::Mirs) -> R<()> {
    t.check(mirs)?;
    if t.names_control() && t.control.as_ref().is_some_and(|c| c.cmip == cmip()) {
        Default.check(t, mirs)?;
    }
    Ok(())
}
