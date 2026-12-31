//! What the chain verifier answers of one act, each part's answers apart
//! (`Verifier::record`, `core/src/chain/record.rs`): the word and the ground each
//! [`Status`] is given in, a scene for each, and where each part's answers stand.
//!
//! That the record of every act of every verdict vector agrees with its status
//! is checked in `tests/vectors.rs`.

mod common;

use common::*;
use mor_core::act::{self, Act, Addressing, Inside, Object};
use mor_core::answers::{Answer, Holdings, HoldsSpecification, Lacking, Part, Reach, Word};
use mor_core::cbor::Value;
use mor_core::chain::{Status, Verifier};
use mor_core::envelopes;
use mor_core::hash::{sha256, Hash, ZERO_HASH};
use mor_core::identity::types;
use mor_core::lock::ContentKey;
use mor_core::money::{types as money_types, Invoice, Payload as MoneyPayload};
use mor_core::text::TEXT_ACT;

/// Identity's one answer on an act, and the act's status beside it.
fn identitys(v: &Verifier, act: &Hash) -> (Status, Answer) {
    let r = v.record(act).unwrap();
    let [a] = r.identity() else {
        panic!("one answer of Identity's: {r:?}")
    };
    assert_eq!(a.of, Part::Identity.into());
    (v.status(act), a.clone())
}

/// The word, the rule, and the acts named.
fn said(a: &Answer) -> (&'static str, String, Vec<Hash>) {
    let g = a.word.ground().unwrap();
    (a.word.name(), g.rule.to_string(), g.names.clone())
}

fn want(word: &'static str, rule: &str, names: &[Hash]) -> (&'static str, String, Vec<Hash>) {
    (word, rule.into(), names.to_vec())
}

fn why(a: &Answer) -> &str {
    &a.word.ground().unwrap().why
}

fn lacking(a: &Answer) -> &[Lacking] {
    match &a.word {
        Word::Unchecked { lacking, .. } => lacking,
        w => panic!("{w:?}"),
    }
}

/// An everyday act of `p`, the first of its sequence, public or not, with its
/// content key; not held.
fn made(
    p: &Person,
    spec: Hash,
    type_: u64,
    payload: Vec<(Value, Value)>,
    public: bool,
) -> (Act, ContentKey) {
    let inside = Inside {
        spec,
        type_,
        prev: Some(vec![]),
        objects: None,
        payload,
        position: Some(1),
        summary: Some(ZERO_HASH),
        acks: None,
        refs: None,
        hint: None,
        salt: [7; 16],
        for_: None,
    };
    let (key, nonce) = content_key_for(&inside, Some(p.id), Some(p.binding));
    let to = Addressing {
        signer: Some(p.id),
        binding: Some(p.binding),
        public,
        to: None,
    };
    let act = act::make(&inside, &key, &nonce, &to, |id| p.sign.sign(id, &[0; 32]));
    (act, key)
}

fn words(s: &str) -> Vec<(Value, Value)> {
    vec![(Value::Uint(0), Value::Text(s.into()))]
}

// --------------------------------------------- the words, status by status

/// `Valid`: valid. "An act whose `binding` names the latest chain act, which no
/// rotation has yet judged, is valid as shown: it may yet be left out"
/// (Identity, rule 17); one the rotation kept "stays valid, however old" (rule
/// 16).
#[test]
fn valid_is_as_shown_until_a_rotation_has_judged_the_act() {
    let mut w = World::new();
    let mut a = w.genesis("alice", vec![own_home()], None, None);
    let post = w.post(&mut a, "before");
    let valid = Answer::new(Part::Identity, Word::Valid);
    let shown = valid.clone().reaching(Reach::as_shown([a.id]));
    assert_eq!(identitys(&w.v, &a.id), (Status::Valid, valid.clone()));
    assert_eq!(identitys(&w.v, &post), (Status::Valid, shown));
    let (rotation, _) = w.rotate(&a, Rot::default());
    assert_eq!(identitys(&w.v, &rotation), (Status::Valid, valid.clone()));
    assert_eq!(identitys(&w.v, &post), (Status::Valid, valid));
}

/// `Void` and `Disputed`: not valid, naming the rotation. "Nothing another
/// identity does keeps a left-out or disowned act valid" (Identity, rule 17), and
/// *disputed* is "an answer of Agreements only" (the frame, §5): that somebody
/// relied on the act is in the ground, which names the older draft's word.
#[test]
fn a_left_out_or_disowned_act_is_not_valid_relied_on_or_not() {
    let mut w = World::new();
    let mut a = w.genesis("alice", vec![own_home()], None, None);
    let mut b = w.genesis("bob", vec![own_home()], None, None);
    let relied_on = w.post(&mut a, "relied on");
    let alone = w.post(&mut a, "alone");
    w.ack(&mut b, relied_on);
    let left_out = Rot {
        kept: Some(vec![]),
        ..Rot::default()
    };
    let (rotation, _) = w.rotate(&a, left_out);
    for (act, status) in [(alone, Status::Void), (relied_on, Status::Disputed)] {
        let (got, answer) = identitys(&w.v, &act);
        assert_eq!(got, status);
        assert_eq!(
            said(&answer),
            want("not valid", "Identity, rule 17", &[rotation])
        );
        assert_eq!(
            why(&answer).contains("`Disputed`"),
            status == Status::Disputed
        );
    }
}

/// `Pending`: unchecked, "naming the receipts lacking" (Identity, rule 9); an act
/// bound to such a rotation: unchecked, "naming the rotation and the receipts
/// lacking" (rule 7).
#[test]
fn a_rotation_that_lacks_receipts_is_unchecked_and_so_is_what_is_bound_to_it() {
    let mut w = World::new();
    let h = w.operator("home");
    let a = w.genesis("alice", vec![home(&h)], None, None);
    let (rotation, mut a1) = w.rotate(&a, Rot::default());
    let bound = w.post(&mut a1, "under the new key");
    let next = w.rotate(&a1, Rot::default()).0;
    for (act, rule) in [(rotation, "rule 9"), (next, "rule 9"), (bound, "rule 7")] {
        let (status, answer) = identitys(&w.v, &act);
        assert_eq!(status, Status::Pending);
        assert_eq!(
            said(&answer),
            want("unchecked", &format!("Identity, {rule}"), &[rotation])
        );
        let [Lacking::Unnamed { what, .. }] = lacking(&answer) else {
            panic!("{answer:?}")
        };
        assert!(what.contains("receipts"), "{what}");
    }
}

/// `NotCounting`: "A client displays the losing rotation as not valid, naming the
/// one that counts" (Identity, rule 31; rule 30).
#[test]
fn a_losing_rotation_is_not_valid_naming_the_one_that_counts() {
    let mut w = World::new();
    let mut h = w.operator("home");
    let a = w.genesis("alice", vec![home(&h)], None, None);
    let (counts, _) = w.rotate(&a, Rot::default());
    w.receipt(&mut h, &a.id, &counts, 1);
    let rival = Rot {
        signing_key: Some(schnorr("a rival", 1)),
        ..Rot::default()
    };
    let (loses, mut under_it) = w.rotate(&a, rival);
    let bound = w.post(&mut under_it, "under the rival's key");
    let (status, answer) = identitys(&w.v, &loses);
    assert_eq!(status, Status::NotCounting);
    assert_eq!(
        said(&answer),
        want("not valid", "Identity, rule 30", &[counts])
    );
    // An act bound to it: "where it names a rotation that can no longer count,
    // the act is not valid" (rule 7). The older draft says `Invalid`, and the
    // ground says that it does.
    let (status, answer) = identitys(&w.v, &bound);
    assert_eq!(status, Status::Invalid);
    assert_eq!(said(&answer), want("invalid", "Identity, rule 7", &[loses]));
    assert!(why(&answer).contains("the text answers not valid"));
}

/// `Void`, of a homeless rotation under a live home's objection, and of one built
/// on it: "not valid, naming the objection, never invalid" (Identity, rule 45).
#[test]
fn a_homeless_rotation_under_an_objection_is_not_valid_naming_the_objection() {
    let mut w = World::new();
    let mut old = w.operator("home");
    let mut new = w.operator("a thief's home");
    let a = w.genesis("alice", vec![home(&old)], None, None);
    let taken = Rot {
        homeless: true,
        homes: Some(vec![home(&new)]),
        ..Rot::default()
    };
    let (homeless, a1) = w.rotate(&a, taken);
    w.receipt(&mut new, &a.id, &homeless, 1);
    let on_it = w.rotate(&a1, Rot::default()).0;
    let objection = w.object(&mut old, &a.id, &homeless);
    for act in [homeless, on_it] {
        let (status, answer) = identitys(&w.v, &act);
        assert_eq!(status, Status::Void);
        assert_eq!(
            said(&answer),
            want("not valid", "Identity, rule 45", &[objection])
        );
    }
}

/// `Unknown`: unchecked, naming what is lacking: the genesis, whose act id is the
/// identity; the binding; a chain act a rotation is built on; an act of a kept
/// line.
#[test]
fn an_act_that_cannot_be_judged_is_unchecked_naming_what_is_lacking() {
    let mut w = World::new();
    let a = w.genesis("alice", vec![own_home()], None, None);
    let mut a0 = a.clone();
    let first = w.post(&mut a0, "the first");
    let second = w.post(&mut a0, "the second");
    let third = w.post(&mut a0, "the third");
    let (r1, a1) = w.rotate(&a0, Rot::default());
    let (r2, mut a2) = w.rotate(&a1, Rot::default());
    let last = w.post(&mut a2, "the last");
    // A verifier that holds all but one of them.
    let without = |missing: &Hash| {
        let mut v = Verifier::new(identity_spec());
        for (act, _) in w.log.iter().filter(|(x, _)| x.id() != *missing) {
            v.add(act.clone()).unwrap();
        }
        v
    };
    let unchecked = |v: &Verifier, act: &Hash| {
        let (status, answer) = identitys(v, act);
        assert_eq!((status, answer.word.name()), (Status::Unknown, "unchecked"));
        answer
    };
    let act = |id: Hash| [Lacking::Act(id)];

    let v = without(&a.id);
    for x in [first, r1, last] {
        let answer = unchecked(&v, &x);
        assert_eq!(lacking(&answer), act(a.id));
        assert_eq!(said(&answer).1, "Identity, rule 11");
    }
    let v = without(&r2);
    let answer = unchecked(&v, &last);
    assert_eq!(
        (lacking(&answer), said(&answer).1),
        (&act(r2)[..], "Identity, rule 7".into())
    );
    let v = without(&r1);
    for (x, rule) in [(r2, "Identity, rule 11"), (last, "Identity, rule 7")] {
        let answer = unchecked(&v, &x);
        assert_eq!(
            (lacking(&answer), said(&answer).1),
            (&act(r1)[..], rule.into())
        );
    }
    // The rotation keeps the third by its name; the line below it cannot be
    // rebuilt, so the first is in none that can.
    let v = without(&second);
    assert_eq!(identitys(&v, &third).0, Status::Valid);
    assert_eq!(
        said(&unchecked(&v, &first)),
        want("unchecked", "Identity, rule 17", &[r1])
    );
}

/// `Scoped`: no word in the text, whose everyday act is signed with the signing
/// key a chain act bound (Identity, rule 7). The nearest is unchecked, its ground
/// naming the variant.
#[test]
fn a_scoped_key_has_no_word_and_its_ground_says_so() {
    let mut w = World::new();
    let mut a = w.genesis("alice", vec![own_home()], None, None);
    let other = sha256(b"a specification with keys of its own");
    let installs = w.everyday_act(&mut a, other, 9, vec![], None, None);
    let installs = w.add(&installs);
    let mut scoped = a.clone();
    scoped.sign = schnorr("a scoped key", 0);
    scoped.binding = installs;
    let act = w.post(&mut scoped, "under the scoped key");
    let (status, answer) = identitys(&w.v, &act);
    assert_eq!(status, Status::Scoped);
    assert_eq!(
        said(&answer),
        want("unchecked", "Identity, rule 7", &[installs])
    );
    assert_eq!(lacking(&answer), [Lacking::Specification(other)]);
    assert!(why(&answer).contains("`Scoped`"), "{}", why(&answer));
}

/// `Invalid`, of an act whose signature is by another key than its binding set:
/// "the act is invalid, and this failure is read before the others" (Identity,
/// rule 7). One whose signature does not verify is nobody's, and Identity is not
/// asked of it: the frame has the check, and Identity's rule 5 the word.
#[test]
fn a_wrong_key_is_identitys_invalid_and_a_broken_signature_the_frames() {
    let mut w = World::new();
    let a = w.genesis("alice", vec![own_home()], None, None);
    let mut thief = a.clone();
    thief.sign = schnorr("a thief", 0);
    let stolen = w.post(&mut thief, "not by her");
    let (status, answer) = identitys(&w.v, &stolen);
    assert_eq!(status, Status::Invalid);
    assert_eq!(said(&answer), want("invalid", "Identity, rule 7", &[]));

    let (mut broken, _) = made(&a, text_spec(), TEXT_ACT, words("hers"), true);
    broken.signature.sig[5] ^= 1;
    let broken = w.add(&broken);
    assert_eq!(w.v.status(&broken), Status::Invalid);
    let r = w.v.record(&broken).unwrap();
    let [answer] = r.frame() else { panic!("{r:?}") };
    assert_eq!(answer.of, Part::Frame.into());
    assert_eq!(said(answer), want("invalid", "Identity, rule 5", &[]));
    assert!(r.identity().is_empty() && r.own().is_empty() && r.above().is_empty());
}

/// `Invalid`, of an act outside its type's format: "the answer is **not an act of
/// that layer**" (the frame, §3, Closed formats), but where the text calls that
/// fault invalid; and *not an act* of one that carries inside field 7, "not
/// written, and never reused".
#[test]
fn an_act_outside_its_format_is_said_as_the_text_says_it() {
    let mut w = World::new();
    let a = w.genesis("alice", vec![own_home()], None, None);
    let x_wing = |n: usize| Value::Array(vec![Value::Uint(4), Value::Bytes(vec![1; n])]);
    let key = |n| {
        vec![
            (Value::Uint(0), Value::Uint(1)),
            (Value::Uint(2), x_wing(n)),
        ]
    };
    let envelopes_key = envelopes::types::ENCRYPTION_KEY;
    // One fault each: the specification, the type, the payload, public or not;
    // then the word, as displayed, and its rule.
    let cases = [
        (
            text_spec(),
            1,
            words("of type 1"),
            true,
            "not a Text act",
            "Text, §3",
        ),
        (
            text_spec(),
            TEXT_ACT,
            vec![],
            true,
            "not a Text act",
            "Text, §3",
        ),
        (
            envelopes_spec(),
            2,
            vec![],
            true,
            "not an Envelopes act",
            "Envelopes, §3",
        ),
        (
            envelopes_spec(),
            envelopes_key,
            key(1215),
            true,
            "invalid",
            "Envelopes, §3",
        ),
        (
            envelopes_spec(),
            envelopes_key,
            key(1216),
            false,
            "invalid",
            "Envelopes, rule 4",
        ),
        (
            identity_spec(),
            11,
            vec![],
            true,
            "not an Identity act",
            "Identity, §3",
        ),
        (
            identity_spec(),
            types::NAME,
            vec![],
            true,
            "not an Identity act",
            "Identity, §3",
        ),
        (
            identity_spec(),
            types::OBJECTION,
            vec![(Value::Uint(0), Value::Bytes(a.id.to_vec()))],
            true,
            "not an Identity act",
            "Identity, §3",
        ),
        (
            identity_spec(),
            types::COSIGNATURE,
            vec![],
            false,
            "invalid",
            "Identity, rule 56",
        ),
    ];
    for (spec, type_, payload, public, word, rule) in cases {
        let (act, content_key) = made(&a, spec, type_, payload, public);
        let id =
            w.v.add_with_key(act, (!public).then_some(&content_key))
                .unwrap();
        assert_eq!(w.v.status(&id), Status::Invalid, "{word}");
        let r = w.v.record(&id).unwrap();
        let list = if spec == identity_spec() {
            r.identity()
        } else {
            r.own()
        };
        let [answer] = list else { panic!("{r:?}") };
        assert_eq!(
            (answer.to_string(), said(answer).1),
            (word.into(), rule.into())
        );
        assert_eq!(r.of(), Some(answer.of));
    }

    // A Text act that carries `objects` is invalid (Text, rule 14); the older
    // draft lets it carry one.
    let mut writer = a.clone();
    let two = vec![
        Object {
            chain: a.id,
            predecessor: a.id
        };
        2
    ];
    let act = w.everyday_act(
        &mut writer,
        text_spec(),
        TEXT_ACT,
        words("two"),
        Some(two),
        None,
    );
    let id = w.add(&act);
    let r = w.v.record(&id).unwrap();
    assert_eq!(said(&r.own()[0]), want("invalid", "Text, rule 14", &[]));

    let act = w.everyday_act(
        &mut writer,
        text_spec(),
        TEXT_ACT,
        words("acks"),
        None,
        Some(vec![a.id]),
    );
    let id = w.add(&act);
    let r = w.v.record(&id).unwrap();
    let not_an_act = r.frame().iter().map(said).collect::<Vec<_>>();
    assert_eq!(not_an_act, [want("not an act", "the frame, §3", &[])]);
}

// ------------------------------------------------ where each answer stands

/// An act of Money: Identity's answer, Money's own, and what Money shows of the
/// agreement it is made for, each in its place; `NotValid` is Money's word alone,
/// and Identity's answer beside it is what it was. "Where two layers answer of one
/// act, each answers in its own right" (the frame, §5).
#[test]
fn moneys_answers_stand_in_moneys_place_beside_identitys() {
    let money = sha256(b"MONEY, test value until the freeze");
    let mut w = World::new();
    let v = std::mem::replace(&mut w.v, Verifier::new(identity_spec()));
    w.v = v.knowing_money(money, text_spec());
    let mut a = w.genesis("alice", vec![own_home()], None, None);
    let mut invoice = |w: &mut World, payee: Hash, for_: Option<Hash>| {
        let payload = MoneyPayload::Invoice(Invoice {
            payee,
            amount: mor_core::money::Amount {
                unit: [3; 32],
                value: 5,
            },
            payer: None,
            serves: None,
            text: None,
        });
        let act = w.everyday_act(
            &mut a,
            money,
            money_types::INVOICE,
            payload.to_map().unwrap(),
            None,
            None,
        );
        let inside = Inside {
            for_,
            ..act.open(None).unwrap()
        };
        let (key, nonce) = content_key_for(&inside, Some(a.id), Some(a.binding));
        let to = Addressing {
            signer: Some(a.id),
            binding: Some(a.binding),
            public: true,
            to: None,
        };
        let act = act::make(&inside, &key, &nonce, &to, |id| a.sign.sign(id, &[0; 32]));
        w.add(&act)
    };
    let root = sha256(b"an agreement's root");
    let alice = w.log[0].0.id();
    let not_valid = invoice(&mut w, alice, None);
    let made_for = invoice(&mut w, root, Some(root));

    let r = w.v.record(&not_valid).unwrap();
    assert_eq!(w.v.status(&not_valid), Status::NotValid);
    assert_eq!(r.of(), Some(Part::Money.into()));
    assert_eq!(identitys(&w.v, &not_valid).1.to_string(), "valid, as shown");
    let own: Vec<_> = r.own().iter().map(said).collect();
    assert_eq!(own, [want("not valid", "the frame, §4", &[])]);
    assert!(r.above().is_empty() && r.frame().is_empty() && r.specifications().is_empty());

    let r = w.v.record(&made_for).unwrap();
    let above: Vec<_> = r.above().iter().map(said).collect();
    assert_eq!(above, [want("shown", "Money, rules 4 and 7", &[root])]);
    assert!(matches!(
        r.above()[0].word,
        Word::Shown {
            rests_on: Part::Agreements,
            ..
        }
    ));
    let moneys: Vec<Answer> = r.own().iter().chain(r.above()).cloned().collect();
    let mut given = w.v.money(&made_for).unwrap();
    given.sort_by_key(|a| a.word.name() == "shown");
    assert_eq!(moneys, given, "what `money` gives, and nothing more");
}

/// An act of a specification this verifier does not read: Identity answers of it,
/// and its own layer's answer is unchecked, "for every question that
/// specification answers, and for no other, naming the specification"
/// (Development, rule 10). `status` has one word, and it is Identity's.
#[test]
fn an_act_of_a_specification_not_read_is_unchecked_in_its_own_layer_alone() {
    let mut w = World::new();
    let mut a = w.genesis("alice", vec![own_home()], None, None);
    let post = w.post(&mut a, "of some cMIP's");
    let r = w.v.record(&post).unwrap();
    let spec = w.v.get(&post).unwrap().inside.spec;
    assert_eq!(identitys(&w.v, &post).1.to_string(), "valid, as shown");
    let [answer] = r.own() else { panic!("{r:?}") };
    assert_eq!(Some(answer.of), r.of());
    assert_eq!(said(answer), want("unchecked", "Development, rule 10", &[]));
    assert_eq!(lacking(answer), [Lacking::Specification(spec)]);

    assert_eq!(w.v.specification(&spec), HoldsSpecification::No);
    assert_eq!(w.v.specification(&post), HoldsSpecification::Held);
    for read in [
        identity_spec(),
        text_spec(),
        envelopes_spec(),
        money_spec(),
        agreements_spec(),
    ] {
        assert_eq!(w.v.specification(&read), HoldsSpecification::Implemented);
    }
}

/// "An answer that rests on the verifier's own failed attempt to reach a home is
/// given as shown, naming the attempt" (Identity, §7): a homeless rotation that
/// counts because the old home could not be reached. Without the attempt it does
/// not count yet.
#[test]
fn an_answer_that_rests_on_the_verifiers_own_attempt_names_it() {
    let mut w = World::new();
    let old = w.operator("the old home");
    let mut new = w.operator("a new home");
    let a = w.genesis("alice", vec![home(&old)], None, None);
    let moves = Rot {
        homeless: true,
        homes: Some(vec![home(&new)]),
        ..Rot::default()
    };
    let (homeless, _) = w.rotate(&a, moves);
    w.receipt(&mut new, &a.id, &homeless, 1);
    assert_eq!(identitys(&w.v, &homeless).0, Status::Pending);
    w.v.failed_to_reach(old.id);
    let (status, answer) = identitys(&w.v, &homeless);
    assert_eq!(
        (status, w.v.rests_on_own_attempt(&homeless)),
        (Status::Valid, true)
    );
    assert_eq!(answer.to_string(), "valid, as shown");
    let attempts = Reach::AsShown {
        acts: vec![],
        keepers: vec![],
        attempts: vec![old.id],
    };
    assert_eq!(answer.reach, Some(attempts));
    // An answer that does not rest on it names none.
    assert_eq!(identitys(&w.v, &a.id).1.reach, None);
}

/// "A private link nobody can fetch there is unchecked, never invalid" (Identity,
/// rule 56), naming the homes it was not found at; found there, it is valid, as
/// shown, naming the fetch: "What a verifier fetched at those homes is an input
/// like its own attempts".
#[test]
fn a_private_link_not_found_is_unchecked_naming_the_homes() {
    let mut w = World::new();
    let mut a = w.genesis("alice", vec![own_home()], None, None);
    let b = w.genesis("bob", vec![own_home()], None, None);
    let other = Value::Array(vec![Value::Text("mor".into()), Value::Bytes(b.id.to_vec())]);
    let claim = w.private_act(
        &mut a,
        identity_spec(),
        types::LINK_CLAIM,
        vec![(Value::Uint(0), other)],
        None,
        vec![b.id],
    );
    let (status, answer) = identitys(&w.v, &claim);
    assert_eq!(status, Status::Unknown);
    assert_eq!(said(&answer), want("unchecked", "Identity, rule 56", &[]));
    assert_eq!(lacking(&answer), [Lacking::Relay(a.id)]);
    w.v.found_at_home(claim, a.id);
    let (status, answer) = identitys(&w.v, &claim);
    assert_eq!((status, answer.word), (Status::Valid, Word::Valid));
    let found = Reach::AsShown {
        acts: vec![a.id],
        keepers: vec![],
        attempts: vec![a.id],
    };
    assert_eq!(answer.reach, Some(found));
}

/// An act the verifier does not hold has no record.
#[test]
fn an_act_not_held_has_no_record() {
    assert_eq!(World::new().v.record(&sha256(b"an act not held")), None);
}
