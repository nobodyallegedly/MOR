//! The rules of Money that an act's own bytes decide, beyond their vectors
//! (`tests/vectors.rs`, `money_rules_vectors`): what is not asked yet, and
//! how the chain verifier reports Money's answers beside Identity's and
//! beside an older draft's Money.

mod common;

use common::{identity_spec, money_spec, own_home, text_spec, Person, Rot, World};
use mor_core::act::Inside;
use mor_core::agreements::old_money as old;
use mor_core::cbor::Value;
use mor_core::chain::{Status, Verifier};
use mor_core::hash::{sha256, Hash};
use mor_core::money::rules::{check, Answer, Holds, Parts, Word};
use mor_core::money::{
    types, Amount, At, Invoice, InvoiceEnd, Paid, PayeePointer, Payload, Rail, Receipt,
};
use mor_core::text::TEXT_ACT;

fn parts() -> Parts {
    Parts {
        money: sha256(b"MONEY, test value until the freeze"),
        text: text_spec(),
    }
}

fn stand_in(label: &str) -> Hash {
    sha256(label.as_bytes())
}

/// A world whose verifier is told of the text's Money, beside the older
/// drafts' Money and Agreements.
fn world() -> World {
    let mut w = World::new();
    let v = std::mem::replace(&mut w.v, Verifier::new(identity_spec()));
    w.v = v.knowing_money(parts().money, parts().text);
    w
}

fn act(w: &mut World, p: &mut Person, payload: &Payload) -> Hash {
    let map = payload.to_map().unwrap();
    let a = w.everyday_act(p, parts().money, payload.type_(), map, None, None);
    w.add(&a)
}

fn text(w: &mut World, p: &mut Person) -> Hash {
    let words = vec![(Value::Uint(0), Value::Text("Paid here.".into()))];
    let a = w.everyday_act(p, parts().text, TEXT_ACT, words, None, None);
    w.add(&a)
}

fn pointer(payee: Hash, text: Hash) -> Payload {
    Payload::PayeePointer(PayeePointer {
        payee,
        version: 1,
        previous: None,
        rails: vec![Rail {
            module: stand_in("a rail Module"),
            address: b"an address".to_vec(),
        }],
        text,
    })
}

fn invoice(payee: Hash, serves: Option<Hash>, text: Option<Hash>) -> Payload {
    Payload::Invoice(Invoice {
        payee,
        amount: AMOUNT,
        payer: None,
        serves,
        text,
    })
}

fn receipt(answers: Option<Hash>, text: Option<Hash>) -> Payload {
    Payload::Receipt(Receipt {
        rail_module: [1; 32],
        proof: vec![],
        amount: AMOUNT,
        paid: Paid::Refund { receipt: [2; 32] },
        answers,
        text,
        refund_route: None,
    })
}

const AMOUNT: Amount = Amount {
    unit: [3; 32],
    value: 5,
};

fn words(answers: &[Answer]) -> Vec<(Word, &'static str, Option<Hash>)> {
    answers.iter().map(|a| (a.word, a.rule, a.names)).collect()
}

/// Identity's answer and Money's stand side by side on one act: neither
/// changes the other, and the one word of `status` is never valid against
/// what Money answers.
#[test]
fn identitys_answer_and_moneys_are_given_apart() {
    let mut w = world();
    let mut alice = w.genesis("alice", vec![own_home()], None, None);
    let mut bob = w.genesis("bob", vec![own_home()], None, None);
    let t = text(&mut w, &mut alice);
    let missing = stand_in("a Text act not held");
    let id = alice.id;
    let good = act(&mut w, &mut alice, &pointer(id, t));
    let unchecked = act(&mut w, &mut alice, &pointer(id, missing));
    let not_valid = act(&mut w, &mut alice, &pointer(id, good));
    let invalid = act(&mut w, &mut alice, &pointer(bob.id, t));
    let money = |w: &World, id: &Hash| words(&w.v.money(id).unwrap().unwrap());
    let says = [
        (good, vec![], Status::Valid),
        (
            unchecked,
            vec![(Word::Unchecked, "the frame, §4", Some(missing))],
            Status::Unknown,
        ),
        (
            not_valid,
            vec![(Word::NotValid, "the frame, §4", Some(good))],
            Status::NotValid,
        ),
        (
            invalid,
            vec![(Word::Invalid, "rule 1", None)],
            Status::Invalid,
        ),
    ];
    for (id, answers, status) in &says {
        assert_eq!((&money(&w, id), w.v.status(id)), (answers, *status));
    }

    // Alice's rotation disowns all four, and Bob had relied on two: Identity
    // now answers void, or valid and shown as disputed. Money's answers are
    // what they were.
    w.ack(&mut bob, good);
    w.ack(&mut bob, unchecked);
    let disowned = Some(says.iter().map(|(id, _, _)| *id).collect());
    let rot = Rot {
        disowned,
        ..Rot::default()
    };
    w.rotate(&alice, rot);
    let standing = [
        Status::Disputed,
        Status::Unknown,
        Status::Void,
        Status::Invalid,
    ];
    for ((id, answers, _), status) in says.iter().zip(standing) {
        assert_eq!((&money(&w, id), w.v.status(id)), (answers, status));
    }
}

/// A verifier not told which specification Money is says nothing of it, and
/// its standing is Identity's alone; nor does one asked of an act not held,
/// or of another part's.
#[test]
fn a_verifier_not_told_of_money_answers_nothing_of_it() {
    let mut w = world();
    let mut alice = w.genesis("alice", vec![own_home()], None, None);
    let t = text(&mut w, &mut alice);
    let forged = act(&mut w, &mut alice, &pointer(stand_in("a stranger"), t));
    let mut other = World::new();
    for (a, _) in &w.log {
        other.add(a);
    }
    assert_eq!(other.v.money(&forged), None);
    assert_eq!(other.v.status(&forged), Status::Valid);
    assert_eq!(w.v.status(&forged), Status::Invalid);
    assert_eq!(w.v.money(&t), None);
    assert_eq!(w.v.money(&stand_in("an act not held")), None);
}

/// One verifier reads both Moneys, each by its own hash alone: the older
/// draft's for the older Agreements module, the text's by the text.
#[test]
fn the_older_money_and_the_texts_are_never_read_as_each_other() {
    let mut w = world();
    let mut alice = w.genesis("alice", vec![own_home()], None, None);
    let mut bob = w.genesis("bob", vec![own_home()], None, None);
    let t = text(&mut w, &mut alice);
    let older = old::Payload::PayeePointer(old::PayeePointer {
        payee: alice.id,
        version: 1,
        previous: None,
        rails: vec![old::Rail {
            module: stand_in("a rail Module"),
            address: b"an address".to_vec(),
        }],
    })
    .to_map();
    let new = pointer(alice.id, t).to_map().unwrap();
    let mut add = |p: &mut Person, spec: Hash, map: &Vec<_>| {
        let a = w.everyday_act(p, spec, types::PAYEE_POINTER, map.clone(), None, None);
        w.add(&a)
    };
    let own = add(&mut alice, money_spec(), &older);
    let forged = add(&mut bob, money_spec(), &older);
    let new_as_older = add(&mut alice, money_spec(), &new);
    let older_as_new = add(&mut alice, parts().money, &older);
    assert_eq!(w.v.status(&own), Status::Valid);
    for id in [forged, new_as_older] {
        assert_eq!(w.v.status(&id), Status::Invalid);
    }
    for id in [own, forged, new_as_older] {
        assert_eq!(w.v.money(&id), None);
    }
    // The older draft's payee pointer names no Text act: not a Money act.
    let not_money = w.v.money(&older_as_new).unwrap().unwrap_err();
    assert_eq!(not_money.at, At::Field(4));
    assert_eq!(w.v.status(&older_as_new), Status::Invalid);
}

/// What waits for the rules that read other acts: the route is not followed
/// past the act `serves` or `answers` names; nothing is said of an invoice
/// end, or of `for` on a receipt; and nothing asks whether the act `for`
/// names begins an agreement.
#[test]
fn what_waits_is_not_answered() {
    let mut w = world();
    let mut alice = w.genesis("alice", vec![own_home()], None, None);
    let t = text(&mut w, &mut alice);
    // Whatever act it is: here a Text act, which serves nothing and is no invoice.
    let stops = vec![(Word::Unchecked, "the frame, §5", Some(t))];
    for payload in [invoice(alice.id, Some(t), None), receipt(Some(t), None)] {
        let id = act(&mut w, &mut alice, &payload);
        assert_eq!(words(&w.v.money(&id).unwrap().unwrap()), stops);
        assert_eq!(w.v.status(&id), Status::Unknown);
    }
    let end = Payload::InvoiceEnd(InvoiceEnd {
        closes: stand_in("an invoice not held"),
        settled_by: None,
    });
    let end = act(&mut w, &mut alice, &end);
    assert_eq!(w.v.money(&end), Some(Ok(vec![])));

    // The answers on a held act, had it carried `for`.
    let made_for = |w: &World, id: &Hash, root: Hash| {
        let (a, x) = (w.v.get(id).unwrap(), w.v.get(&t).unwrap());
        let inside = Inside {
            for_: Some(root),
            ..a.inside.clone()
        };
        let got = check(&parts(), &a.act.outside, &inside, |_| {
            Holds::Opened(&x.inside)
        });
        words(&got.unwrap().unwrap())
    };
    let received = act(&mut w, &mut alice, &receipt(None, Some(t)));
    let root = stand_in("an agreement's root");
    assert_eq!(made_for(&w, &received, root), vec![]);

    // A stranger's pointer in Alice's name is invalid, until it writes her in
    // `for` too. The frame, §4, then calls it not valid where her genesis is
    // held, which is another act.
    let mut mallory = w.genesis("mallory", vec![own_home()], None, None);
    let forged = act(&mut w, &mut mallory, &pointer(alice.id, t));
    let answers = words(&w.v.money(&forged).unwrap().unwrap());
    assert_eq!(answers, vec![(Word::Invalid, "rule 1", None)]);
    let shown = vec![(Word::Shown, "rule 4", Some(alice.id))];
    assert_eq!(made_for(&w, &forged, alice.id), shown);
}

/// An act outside its format is no Money act, and no rule is asked of it,
/// whatever else is wrong with it.
#[test]
fn no_rule_is_asked_of_what_is_no_money_act() {
    let mut w = world();
    let mut alice = w.genesis("alice", vec![own_home()], None, None);
    let mut map = pointer(stand_in("a stranger"), stand_in("a Text act not held"))
        .to_map()
        .unwrap();
    map.retain(|(k, _)| *k != Value::Uint(3));
    let a = w.everyday_act(
        &mut alice,
        parts().money,
        types::PAYEE_POINTER,
        map,
        None,
        None,
    );
    let id = w.add(&a);
    let e = w.v.money(&id).unwrap().unwrap_err();
    assert_eq!(
        e.to_string(),
        "not a Money act: field 3: a required field is missing"
    );
    assert_eq!(w.v.status(&id), Status::Invalid);
}
