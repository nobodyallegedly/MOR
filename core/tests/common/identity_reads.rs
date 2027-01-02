//! What an Identity act reads as, field by name, and what its own bytes are
//! answered, as `core/vectors/identity.json` writes them: shared by the
//! generator and the test that reads the file back.

use mor_core::act::{Act, Inside, Scheme};
use mor_core::answers::{Answer, Ground, Part};
use mor_core::cbor::{self, Value};
use mor_core::hash::Hash;
use mor_core::identity::{
    rules, At, Audit, ChainKeyCommit, Declaration, End, Home, HomeRule, IdentityAct, KeptTip,
    NotIdentity, NotInForm, OtherSide, Rotation, Route, SigningKey,
};
use mor_core::sig;
use serde_json::{json, Map, Value as J};

fn hx(b: &[u8]) -> J {
    J::String(hex::encode(b))
}

fn hash(h: &Hash) -> J {
    hx(h)
}

fn each<T>(list: &[T], one: impl Fn(&T) -> J) -> J {
    list.iter().map(one).collect()
}

/// An absent field is not written; a `null` is.
fn object(fields: Vec<(&str, Option<J>)>) -> J {
    J::Object(
        fields
            .into_iter()
            .filter_map(|(k, v)| Some((k.to_string(), v?)))
            .collect::<Map<_, _>>(),
    )
}

// ---------------------------------------------------------------- the forms

fn scheme(s: &Scheme) -> J {
    match s {
        Scheme::Founding(n) => json!(n),
        Scheme::Spec(h) => hash(h),
    }
}

fn signing_key(k: &SigningKey) -> J {
    json!({ "scheme": scheme(&k.scheme), "key": hx(&k.key) })
}

fn chain_key(c: &ChainKeyCommit) -> J {
    json!({ "scheme": scheme(&c.scheme), "commit": hash(&c.commit) })
}

fn home(h: &Home) -> J {
    json!({ "operator": h.operator.as_ref().map(hash), "hint": h.hint })
}

fn home_rule(r: &HomeRule) -> J {
    match r {
        HomeRule::Authoritative(index) => json!({ "index": index }),
        HomeRule::Threshold(k) => json!({ "threshold": k }),
    }
}

fn audit(a: &Audit) -> J {
    json!({ "threshold": a.threshold, "auditors": each(&a.auditors, hash) })
}

fn declaration(d: &Declaration) -> J {
    let value = d.value.as_ref().map(|v| hx(&cbor::encode(v)));
    json!({ "spec": hash(&d.spec), "kind": d.kind, "value": value })
}

fn other_side(o: &OtherSide) -> J {
    json!({ "protocol": o.protocol, "identifier": hx(&o.identifier) })
}

fn kept_tip(t: &KeptTip) -> J {
    json!({ "act": hash(&t.act), "position": t.position, "summary": hash(&t.summary) })
}

fn route(r: &Route) -> J {
    object(vec![
        ("scope", Some(json!(r.scope.as_ref().map(hash)))),
        ("hints", Some(json!(r.hints))),
        ("kind", (r.kind != 0).then(|| json!(r.kind))),
    ])
}

/// What a value of the form named reads, and the value made of that again.
pub fn form(form: &str, v: &Value) -> Result<(J, Value), NotInForm> {
    Ok(match form {
        "signing-key" => {
            let x = SigningKey::decode(v)?;
            (signing_key(&x), x.to_value())
        }
        "chain-key-commit" => {
            let x = ChainKeyCommit::decode(v)?;
            (chain_key(&x), x.to_value())
        }
        "home" => {
            let x = Home::decode(v)?;
            (home(&x), x.to_value())
        }
        "home-rule" => {
            let x = HomeRule::decode(v)?;
            (home_rule(&x), x.to_value())
        }
        "audit" => {
            let x = Audit::decode(v)?;
            (audit(&x), x.to_value())
        }
        "declaration" => {
            let x = Declaration::decode(v)?;
            (declaration(&x), x.to_value())
        }
        "other-side" => {
            let x = OtherSide::decode(v)?;
            (other_side(&x), x.to_value())
        }
        "kept-tip" => {
            let x = KeptTip::decode(v)?;
            (kept_tip(&x), x.to_value())
        }
        "route" => {
            let x = Route::decode(v)?;
            (route(&x), x.to_value())
        }
        _ => panic!("no form {form}"),
    })
}

// ---------------------------------------------------------------- the types

pub fn act(a: &IdentityAct) -> J {
    let homes = |h: &[Home]| each(h, home);
    let declarations = |d: &Option<Vec<Declaration>>| d.as_ref().map(|d| each(d, declaration));
    match a {
        IdentityAct::Genesis(g) => object(vec![
            ("signing key", Some(signing_key(&g.signing_key))),
            ("chain key", Some(chain_key(&g.chain_key))),
            ("homes", Some(homes(&g.homes))),
            ("home rule", g.rule.as_ref().map(home_rule)),
            ("declarations", declarations(&g.declarations)),
            ("audit", g.audit.as_ref().map(audit)),
        ]),
        IdentityAct::Rotation(r) => object(vec![
            ("prev", Some(hash(&r.prev))),
            ("position", Some(json!(r.position))),
            ("signing key", Some(signing_key(&r.signing_key))),
            ("chain key", Some(chain_key(&r.chain_key))),
            ("kept", Some(each(&r.kept, kept_tip))),
            ("disowned", r.disowned.as_ref().map(|d| each(d, hash))),
            ("homes", r.homes.as_deref().map(homes)),
            (
                "home rule",
                r.rule.as_ref().map(|x| json!(x.as_ref().map(home_rule))),
            ),
            ("declarations", declarations(&r.declarations)),
            (
                "audit",
                r.audit.as_ref().map(|x| json!(x.as_ref().map(audit))),
            ),
            ("homeless", r.homeless.then(|| json!(true))),
            ("closure", r.closure.then(|| json!(true))),
        ]),
        IdentityAct::Receipt(r) => json!({
            "identity": hash(&r.identity),
            "act": hash(&r.act),
            "position": r.position,
            "log position": r.log_position,
        }),
        IdentityAct::Routes(r) => object(vec![
            ("version", Some(json!(r.version.version))),
            ("previous", r.version.previous.as_ref().map(hash)),
            ("routes", Some(each(&r.routes, route))),
        ]),
        IdentityAct::Name(n) => json!({ "name": n.name, "naming": hash(&n.naming) }),
        IdentityAct::LinkClaim(c) => object(vec![
            ("other side", Some(other_side(&c.other_side))),
            ("proof", c.proof.as_ref().map(|p| hx(p))),
        ]),
        IdentityAct::LogSummary(s) => object(vec![
            ("size", Some(json!(s.size))),
            ("root", Some(hash(&s.root))),
            ("prev", s.prev.as_ref().map(hash)),
        ]),
        IdentityAct::Objection(o) => json!({ "identity": hash(&o.identity) }),
        IdentityAct::Absence(a) => object(vec![
            ("operator", Some(hash(&a.operator))),
            ("last summary", a.last_summary.as_ref().map(hash)),
        ]),
        IdentityAct::Endorsement(e) => object(vec![(
            "abandoned",
            e.abandoned.as_ref().map(|a| each(a, hash)),
        )]),
        IdentityAct::NameWithdrawal
        | IdentityAct::LinkConfirmation
        | IdentityAct::LinkTermination
        | IdentityAct::Cosignature => json!({}),
    }
}

/// Where an act falls outside a format.
pub fn at(e: &NotIdentity) -> J {
    match e.at {
        At::Type(_) => json!("type"),
        At::Key => json!("key"),
        At::Field(n) => json!(n),
        At::Objects => json!("objects"),
    }
}

// ---------------------------------------------------------------- the answers

/// An answer of Identity's: the word, and the rule it is given under.
pub fn answer(a: &Answer) -> J {
    assert_eq!(a.of, Part::Identity.into());
    assert!(a.word.names().is_empty() && a.reach.is_none());
    ruled(a.word.name(), a.word.ground().unwrap())
}

fn ruled(word: &str, ground: &Ground) -> J {
    json!({ "word": word, "rule": ground.rule.within(Part::Identity) })
}

/// Every answer an act's own bytes give against it: its signature's
/// ([`sig::check_act`]), then those of Identity's rules ([`rules::check`]).
pub fn answers(identity: &Hash, act: &Act, inside: &Inside) -> Vec<J> {
    let signature = sig::check_act(&act.signature, &act.id()).err();
    let of_rules = rules::check(identity, act, inside).and_then(Result::err);
    signature
        .map(|fault| ruled("invalid", &fault.into()))
        .into_iter()
        .chain(of_rules.iter().flatten().map(answer))
        .collect()
}

/// What the end a rotation declares says, or the answer it is given.
pub fn end(identity: &Hash, r: &Rotation) -> Option<J> {
    Some(match rules::end(identity, r)? {
        Ok(End::NoPointer) => json!("no pointer"),
        Ok(End::Transfer(to)) => other_side(&to),
        Err(against) => answer(&against),
    })
}
