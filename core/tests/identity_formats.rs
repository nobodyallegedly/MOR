//! Identity's formats and the rules an act's own bytes decide, beside their
//! vectors (`tests/vectors.rs`, `identity_format_vectors` and
//! `identity_rules_vectors`): what the library refuses to produce; how its
//! answers stand in the answers contract; that nothing only the older draft had
//! is an act of the text; and where the text gives no word, that none is given.

mod common;

use common::{
    agreements_spec, commit, identity_spec, own_home, schnorr, signing_key, slh, Person, Rot, World,
};
use mor_core::act::{ActError, Inside, Object, Scheme};
use mor_core::answers::{Answer, Part, Word};
use mor_core::cbor::Value;
use mor_core::chain::{Status, Verifier};
use mor_core::envelopes::Version;
use mor_core::hash::Hash;
use mor_core::identity::older::{self, Payload};
use mor_core::identity::{
    kinds, read_act, rules, types, At, Audit, Declaration, Endorsement, Genesis, IdentityAct,
    Objection, Receipt, Rotation, Route, Routes, SigningKey,
};
use mor_core::sig;

const H: Hash = [7; 32];

fn genesis() -> Genesis {
    Genesis {
        signing_key: signing_key(&schnorr("a", 0)),
        chain_key: commit(&slh("a", 0)),
        homes: vec![own_home()],
        rule: None,
        declarations: None,
        audit: None,
    }
}

fn rotation() -> Rotation {
    Rotation {
        prev: H,
        position: 1,
        signing_key: signing_key(&schnorr("a", 1)),
        chain_key: commit(&slh("a", 1)),
        kept: vec![],
        disowned: None,
        homes: None,
        rule: None,
        declarations: None,
        audit: None,
        homeless: false,
        closure: false,
    }
}

fn declared(kind: u64, value: Option<Value>) -> Declaration {
    Declaration {
        spec: H,
        kind,
        value,
    }
}

fn routes(version: u64, previous: Option<Hash>, routes: Vec<Route>) -> IdentityAct {
    IdentityAct::Routes(Routes {
        version: Version { version, previous },
        routes,
    })
}

/// What a format refuses to read, the library refuses to write, and what it
/// admits the library writes, though a rule refuses it (`rules`).
#[test]
fn what_is_outside_a_format_is_never_produced() {
    let route = |hints: &[&str], kind| Route {
        scope: None,
        hints: hints.iter().map(|h| h.to_string()).collect(),
        kind,
    };
    let audit = |threshold, auditors| {
        Some(Audit {
            threshold,
            auditors,
        })
    };
    let twice = Some(vec![declared(0, None), declared(0, Some(Value::Uint(1)))]);
    let genesis_with = |change: &dyn Fn(&mut Genesis)| {
        let mut g = genesis();
        change(&mut g);
        IdentityAct::Genesis(g)
    };
    let rotation_with = |change: &dyn Fn(&mut Rotation)| {
        let mut r = rotation();
        change(&mut r);
        IdentityAct::Rotation(r)
    };
    for (outside, field) in [
        (genesis_with(&|g| g.homes = vec![]), 2),
        (genesis_with(&|g| g.declarations = Some(vec![])), 4),
        (genesis_with(&|g| g.declarations = twice.clone()), 4),
        (genesis_with(&|g| g.audit = audit(0, vec![])), 5),
        (rotation_with(&|r| r.disowned = Some(vec![])), 5),
        (rotation_with(&|r| r.homes = Some(vec![])), 6),
        (rotation_with(&|r| r.declarations = twice.clone()), 8),
        (rotation_with(&|r| r.audit = Some(audit(1, vec![]))), 10),
        (routes(1, None, vec![route(&[], 0)]), 2),
        (routes(1, None, vec![route(&["a hint"], 2)]), 2),
        (
            IdentityAct::Endorsement(Endorsement {
                abandoned: Some(vec![]),
            }),
            0,
        ),
    ] {
        let e = outside.to_map().unwrap_err();
        assert_eq!(e.at, At::Field(field), "{outside:?}");
    }
    let three = Scheme::Founding(3);
    for refused_by_a_rule in [
        genesis_with(&|g| g.signing_key.scheme = three),
        genesis_with(&|g| g.audit = audit(0, vec![H])),
        rotation_with(&|r| r.position = 0),
        rotation_with(&|r| r.chain_key.scheme = three),
        rotation_with(&|r| r.homeless = true),
        routes(0, None, vec![]),
        routes(1, Some(H), vec![]),
        routes(2, None, vec![]),
    ] {
        let m = refused_by_a_rule.to_map().unwrap();
        let read = IdentityAct::decode(refused_by_a_rule.type_(), &m);
        assert_eq!(read, Ok(refused_by_a_rule));
    }
}

/// A key twice never survives the encoding; a payload built by hand with one is
/// refused all the same.
#[test]
fn a_key_twice_is_refused() {
    let h = || Value::Bytes(H.to_vec());
    let m = [(Value::Uint(0), h()), (Value::Uint(0), h())];
    let e = IdentityAct::decode(types::OBJECTION, &m).unwrap_err();
    assert_eq!(e.at, At::Field(0));
}

fn a_receipt() -> Payload {
    Payload::Receipt(Receipt {
        identity: H,
        act: H,
        position: 0,
        log_position: 0,
    })
}

/// "It is said with the layer's name": a format's fault as the answers contract
/// carries it, with the sentence broken as its reason; and beside it no rule's
/// answer, though the act would fail one.
#[test]
fn outside_its_format_is_one_answer_with_its_reason() {
    let mut w = World::new();
    let mut a = w.operator("a");
    let mut map = a_receipt().to_map();
    map.pop();
    let spec = identity_spec();
    let act = w.everyday_act(&mut a, spec, types::RECEIPT, map, None, None);
    let mut inside = act.open(None).unwrap();
    // With no `prev`, a receipt within its format is invalid (§3).
    inside.prev = None;
    let against = rules::check(&spec, &act, &inside).unwrap().unwrap_err();
    let [only] = &against[..] else {
        panic!("{against:?}")
    };
    assert_eq!(only.of, Part::Identity.into());
    assert_eq!(only.to_string(), "not an Identity act");
    let ground = only.word.ground().unwrap();
    assert_eq!(ground.rule, Part::Identity.at("§3"));
    assert_eq!(ground.why, "field 3: a required field is missing");
    let e = read_act(&spec, &inside).unwrap().unwrap_err();
    assert_eq!(
        e.to_string(),
        "not an Identity act: field 3: a required field is missing"
    );
}

/// The standing of the last act made, for the older Agreements module's verifier,
/// and what one made for the text alone answers of it.
fn to_the_text(w: &World) -> (Status, Result<Vec<Answer>, ActError>) {
    let act = &w.log.last().unwrap().0;
    let mut v = Verifier::new(identity_spec());
    let said = v
        .add(act.clone())
        .map(|id| v.record(&id).unwrap().identity().to_vec());
    (w.v.status(&act.id()), said)
}

/// What only the older draft's Identity had is read for the older Agreements
/// module alone (`identity::older`): to any other verifier each is no Identity
/// act, or no act.
#[test]
fn what_only_the_older_draft_had_is_no_act_of_the_text() {
    let mut w = World::new();
    let founding = Declaration {
        spec: agreements_spec(),
        kind: 0,
        value: Some(Value::Bytes(H.to_vec())),
    };
    let no_identity_act = |at: &str, (status, said): (Status, Result<Vec<Answer>, ActError>)| {
        assert_eq!(status, Status::Valid, "{at}");
        let said = said.unwrap();
        let [Answer {
            word: Word::NotAnActOfThatLayer(ground),
            ..
        }] = &said[..]
        else {
            panic!("{at}: {said:?}")
        };
        assert!(ground.why.starts_with(at), "{at}: {}", ground.why);
    };

    // A collective: a genesis that declares no signing key.
    w.genesis_with("a club", vec![own_home()], None, None, Some(vec![founding]));
    no_identity_act("field 0", to_the_text(&w));
    // A rotation that names a successor.
    let a = w.operator("a");
    let next = older::Successor {
        protocol: "mor".into(),
        identifier: H.to_vec(),
    };
    let successor = Some(Some(next));
    let (_, mut a) = w.rotate(
        &a,
        Rot {
            successor,
            ..Rot::default()
        },
    );
    no_identity_act("field 9", to_the_text(&w));
    // A chain signature.
    let post = w.post(&mut a, "a post");
    w.chain_sign(&a, post);
    no_identity_act("type 16", to_the_text(&w));
    // A witness act: its inside carries field 7.
    w.ack(&mut a, post);
    let (status, said) = to_the_text(&w);
    assert_eq!(status, Status::Valid);
    assert!(matches!(said, Err(ActError::Shape(why)) if why.starts_with("inside 7")));
}

/// Where the text gives no word for what an act's own bytes show, none is given:
/// the act has nothing against it here. Nothing in this test is a rule; each case
/// is a question for the text (`docs/mir/next/report-identity-formats.md`, part 5).
#[test]
fn where_the_text_gives_no_word_none_is_given() {
    let mut w = World::new();
    let mut a = w.operator("a");
    let spec = identity_spec();
    let mut said = |payload: Payload, objects, change: &dyn Fn(&mut Inside)| {
        let (t, m) = (payload.type_(), payload.to_map());
        let act = w.everyday_act(&mut a, spec, t, m, objects, None);
        let mut inside = act.open(None).unwrap();
        change(&mut inside);
        rules::check(&spec, &act, &inside).unwrap()
    };
    let nothing: &dyn Fn(&mut Inside) = &|_| {};

    // `for`, which an act of Identity "MUST NOT" carry (the frame, §4).
    let made_for = said(a_receipt(), None, &|i| i.for_ = Some(H));
    assert!(made_for.is_ok(), "{made_for:?}");
    // The four types of which "one such entry is enough", with none.
    for t in [
        types::NAME_WITHDRAWAL,
        types::LINK_CONFIRMATION,
        types::LINK_TERMINATION,
        types::COSIGNATURE,
    ] {
        let named_nothing = said(Payload::Other(t), None, &|i| i.payload.clear());
        assert!(named_nothing.is_ok(), "type {t}: {named_nothing:?}");
    }
    // An objection whose field 0 is not the identity its entry names.
    let entry = Object {
        chain: [8; 32],
        predecessor: H,
    };
    let objection = Payload::Objection(Objection { identity: H });
    let of_another = said(objection, Some(vec![entry]), nothing);
    assert!(of_another.is_ok(), "{of_another:?}");

    // An end whose value is `null`: of a declaration it "removes the kind", and of
    // an end "any other value is invalid".
    let person: Person = a.clone();
    let end = Declaration {
        spec,
        kind: kinds::END,
        value: None,
    };
    let declarations = Some(vec![end]);
    let rot = Rot {
        declarations,
        ..Rot::default()
    };
    let (act, _) = w.rotation(&person, rot);
    let read = rules::check(&spec, &act, &act.open(None).unwrap()).unwrap();
    let Ok(IdentityAct::Rotation(r)) = read else {
        panic!("{read:?}")
    };
    assert_eq!(rules::end(&spec, &r), None);

    // A signing key of the right length that is no point of the curve, under
    // which nothing can ever be signed.
    let rot = Rot {
        raw_signing_key: Some(SigningKey {
            scheme: sig::SCHNORR,
            key: vec![0; 32],
        }),
        ..Rot::default()
    };
    let (act, _) = w.rotation(&person, rot);
    let read = rules::check(&spec, &act, &act.open(None).unwrap()).unwrap();
    assert!(read.is_ok(), "{read:?}");

    // A rotation that commits, for the next one, the chain key that signs it: "A
    // chain key signs once" (§2).
    let (act, _) = w.rotation(&person, Rot::default());
    let mut inside = act.open(None).unwrap();
    let chain_key = inside.payload.iter_mut().find(|f| f.0 == Value::Uint(3));
    chain_key.unwrap().1 = commit(&person.chain_key).to_value();
    let read = rules::check(&spec, &act, &inside).unwrap();
    assert!(read.is_ok(), "{read:?}");
}

/// A number that names no founding scheme: in a payload "any other value is
/// invalid" (Identity, §3, `scheme`), so the act is within its format and rule 8
/// refuses it; in a signature it is outside the shape of an act (the frame, §3).
#[test]
fn a_number_that_names_no_scheme() {
    let mut w = World::new();
    let a = w.operator("a");
    let mut key = signing_key(&schnorr("a", 1));
    key.scheme = Scheme::Founding(4);
    let raw_signing_key = Some(key);
    let rot = Rot {
        raw_signing_key,
        ..Rot::default()
    };
    let (mut act, _) = w.rotation(&a, rot);
    let spec = identity_spec();
    let against = rules::check(&spec, &act, &act.open(None).unwrap());
    let against = against.unwrap().unwrap_err();
    let [only] = &against[..] else {
        panic!("{against:?}")
    };
    assert_eq!(only.word.name(), "invalid");
    assert_eq!(
        only.word.ground().unwrap().rule,
        Part::Identity.at("rule 8")
    );

    act.signature.scheme = Scheme::Founding(4);
    let read = mor_core::act::Act::decode(&act.encode());
    assert!(matches!(read, Err(ActError::Shape(_))), "{read:?}");
}
