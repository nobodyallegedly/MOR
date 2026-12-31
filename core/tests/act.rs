//! Acts: decoding the whole act, and an everyday act's place in its sequence
//! (Envelopes rules 1 and 4).

use mor_core::act::{
    self, Act, ActError, Addressing, Inside, Scheme, Sequence, SequenceError, Signature,
};
use mor_core::cbor::{self, Value};
use mor_core::hash::{sha256, Hash, ZERO_HASH};
use mor_core::mmr;

fn inside(prev: Option<Vec<Hash>>, position: Option<u64>, summary: Option<Hash>) -> Inside {
    Inside {
        spec: sha256(b"spec"),
        type_: 0,
        prev,
        objects: None,
        payload: vec![(Value::Uint(0), Value::Text("hi".into()))],
        position,
        summary,
        acks: None,
        refs: None,
        hint: None,
        salt: [1; 16],
        for_: None,
    }
}

fn sealed(i: &Inside) -> Act {
    let (outside, locked) = act::seal(
        i,
        &[2; 32],
        &[3; 24],
        &Addressing {
            public: true,
            ..Default::default()
        },
    );
    Act {
        outside,
        locked,
        signature: Signature {
            scheme: Scheme::Founding(1),
            key: vec![0; 32],
            sig: vec![0; 64],
        },
    }
}

#[test]
fn a_sequence_of_three_then_every_way_to_break_the_fourth() {
    let mut seq = Sequence::new();
    let a1 = inside(Some(vec![]), Some(1), Some(ZERO_HASH));
    let id1 = sealed(&a1).id();
    seq.append(&id1, &a1).unwrap();
    let a2 = inside(Some(vec![id1]), Some(2), Some(mmr::summary(&[id1])));
    let id2 = sealed(&a2).id();
    seq.append(&id2, &a2).unwrap();
    let a3 = inside(Some(vec![id2]), Some(3), Some(mmr::summary(&[id1, id2])));
    let id3 = sealed(&a3).id();
    seq.append(&id3, &a3).unwrap();

    let good = || {
        inside(
            Some(vec![id3]),
            Some(4),
            Some(mmr::summary(&[id1, id2, id3])),
        )
    };
    assert_eq!(seq.check_next(&good()), Ok(()));

    let cases = [
        (
            Inside {
                prev: None,
                ..good()
            },
            SequenceError::MissingPrev,
        ),
        (
            Inside {
                prev: Some(vec![]),
                ..good()
            },
            SequenceError::WrongPrev,
        ),
        (
            Inside {
                prev: Some(vec![id2]),
                ..good()
            },
            SequenceError::WrongPrev,
        ),
        (
            Inside {
                prev: Some(vec![id3, id2]),
                ..good()
            },
            SequenceError::SeveralPrev,
        ),
        (
            Inside {
                position: None,
                ..good()
            },
            SequenceError::MissingPosition,
        ),
        (
            Inside {
                position: Some(5),
                ..good()
            },
            SequenceError::WrongPosition,
        ),
        (
            Inside {
                position: Some(3),
                ..good()
            },
            SequenceError::WrongPosition,
        ),
        (
            Inside {
                summary: None,
                ..good()
            },
            SequenceError::MissingSummary,
        ),
        (
            Inside {
                summary: Some(mmr::summary(&[id1, id2])),
                ..good()
            },
            SequenceError::WrongSummary,
        ),
        (
            Inside {
                summary: Some(ZERO_HASH),
                ..good()
            },
            SequenceError::WrongSummary,
        ),
    ];
    for (i, want) in cases {
        assert_eq!(seq.check_next(&i), Err(want));
    }
}

#[test]
fn the_first_act_carries_an_empty_prev_and_the_empty_summary() {
    let seq = Sequence::new();
    assert_eq!(
        seq.check_next(&inside(Some(vec![]), Some(1), Some(ZERO_HASH))),
        Ok(())
    );
    assert_eq!(
        seq.check_next(&inside(Some(vec![]), Some(0), Some(ZERO_HASH))),
        Err(SequenceError::WrongPosition)
    );
    assert_eq!(
        seq.check_next(&inside(Some(vec![]), Some(1), Some([1; 32]))),
        Err(SequenceError::WrongSummary)
    );
    assert_eq!(
        seq.check_next(&inside(Some(vec![[9; 32]]), Some(1), Some(ZERO_HASH))),
        Err(SequenceError::WrongPrev)
    );
}

#[test]
fn a_whole_act_round_trips_and_opens() {
    let a = sealed(&inside(Some(vec![]), Some(1), Some(ZERO_HASH)));
    let bytes = a.encode();
    let back = Act::decode(&bytes).unwrap();
    assert_eq!(back, a);
    assert_eq!(back.encode(), bytes);
    back.check_locked_hash().unwrap();
    assert_eq!(
        back.open(None).unwrap(),
        inside(Some(vec![]), Some(1), Some(ZERO_HASH))
    );
}

#[test]
fn a_private_act_opens_only_with_its_key() {
    let i = inside(Some(vec![]), Some(1), Some(ZERO_HASH));
    let (outside, locked) = act::seal(
        &i,
        &[2; 32],
        &[3; 24],
        &Addressing {
            to: Some(vec![[7; 32]]),
            ..Default::default()
        },
    );
    assert!(!outside.is_public());
    assert_eq!(act::open(&outside, &locked, None), Err(ActError::NoKey));
    assert_eq!(
        act::open(&outside, &locked, Some(&[4; 32])),
        Err(ActError::Unlock)
    );
    assert_eq!(act::open(&outside, &locked, Some(&[2; 32])).unwrap(), i);
}

fn with_outside_entry(a: &Act, k: u64, v: Value) -> Vec<u8> {
    let Value::Array(mut parts) = a.to_value() else {
        unreachable!()
    };
    if let Value::Map(m) = &mut parts[0] {
        m.retain(|(key, _)| *key != Value::Uint(k));
        m.push((Value::Uint(k), v));
    }
    cbor::encode(&Value::Array(parts))
}

#[test]
fn the_shape_is_exact() {
    let a = sealed(&inside(Some(vec![]), Some(1), Some(ZERO_HASH)));
    // An unknown outside key makes the act invalid.
    assert!(matches!(
        Act::decode(&with_outside_entry(&a, 7, Value::Uint(0))),
        Err(ActError::Shape(_))
    ));
    // A hash of the wrong size.
    assert!(matches!(
        Act::decode(&with_outside_entry(&a, 0, Value::Bytes(vec![0; 31]))),
        Err(ActError::Shape(_))
    ));
    // A nonce of the wrong size.
    assert!(matches!(
        Act::decode(&with_outside_entry(&a, 4, Value::Bytes(vec![0; 12]))),
        Err(ActError::Shape(_))
    ));
    // An empty `to` ([+ hash] needs one or more).
    assert!(matches!(
        Act::decode(&with_outside_entry(&a, 6, Value::Array(vec![]))),
        Err(ActError::Shape(_))
    ));
    // A scheme that is neither 1, 2, 3 nor a 32-byte hash.
    let Value::Array(mut parts) = a.to_value() else {
        unreachable!()
    };
    parts[2] = Value::Array(vec![
        Value::Uint(4),
        Value::Bytes(vec![]),
        Value::Bytes(vec![]),
    ]);
    assert!(matches!(
        Act::decode(&cbor::encode(&Value::Array(parts))),
        Err(ActError::Shape(_))
    ));
    // A scheme named by specification hash is accepted.
    let Value::Array(mut parts) = a.to_value() else {
        unreachable!()
    };
    parts[2] = Value::Array(vec![
        Value::Bytes(vec![5; 32]),
        Value::Bytes(vec![]),
        Value::Bytes(vec![]),
    ]);
    assert_eq!(
        Act::decode(&cbor::encode(&Value::Array(parts)))
            .unwrap()
            .signature
            .scheme,
        Scheme::Spec([5; 32])
    );
    // Trailing bytes after the act.
    let mut bytes = a.encode();
    bytes.push(0);
    assert!(matches!(Act::decode(&bytes), Err(ActError::Cbor(_))));
}

#[test]
fn every_text_in_the_inside_is_canonical() {
    let mut i = inside(Some(vec![]), Some(1), Some(ZERO_HASH));
    i.hint = Some("2026-09-28 ".into());
    let a = sealed(&i);
    assert!(matches!(a.open(None), Err(ActError::Text(_))));
    let mut i = inside(Some(vec![]), Some(1), Some(ZERO_HASH));
    i.payload = vec![(Value::Text("cafe\u{301}".into()), Value::Uint(1))];
    assert!(matches!(sealed(&i).open(None), Err(ActError::Text(_))));
    let mut i = inside(Some(vec![]), Some(1), Some(ZERO_HASH));
    i.refs = Some(vec![act::Ref::Web {
        address: "https://example.org/\t".into(),
        hash: None,
    }]);
    assert!(matches!(sealed(&i).open(None), Err(ActError::Text(_))));
}

// ---------------------------------------------------------------- inside key 11, `for`
//
// The frame, §4 and §9; Envelopes, §3: an inside MAY carry `for` at key 11,
// one hash, the root of the agreement the act is made for. Absent, no
// existing act changes a byte. Test data only: fixed hashes and salts.

/// An inside with every optional field but `for` present.
fn full_inside() -> Inside {
    Inside {
        spec: sha256(b"spec"),
        type_: 3,
        prev: Some(vec![sha256(b"prev")]),
        objects: Some(vec![act::Object {
            chain: sha256(b"chain"),
            predecessor: sha256(b"pred"),
        }]),
        payload: vec![(Value::Uint(0), Value::Text("hi".into()))],
        position: Some(2),
        summary: Some(sha256(b"summary")),
        acks: None,
        refs: Some(vec![act::Ref::Act(sha256(b"ref"))]),
        hint: Some("a hint".into()),
        salt: [7; 16],
        for_: None,
    }
}

/// The smallest inside: the four required fields only.
fn minimal_inside() -> Inside {
    Inside {
        spec: sha256(b"spec"),
        type_: 0,
        prev: None,
        objects: None,
        payload: vec![],
        position: None,
        summary: None,
        acks: None,
        refs: None,
        hint: None,
        salt: [1; 16],
        for_: None,
    }
}

/// Without `for`, an inside encodes exactly as it did before key 11 existed:
/// these bytes were written by the code before the change, but for key 7, then
/// the acknowledgements and since taken out.
#[test]
fn inside_without_for_encodes_as_before() {
    const FULL: &str = "aa005820d4f02eaafd1a9e9de7d10972ca8e47fa7a985825c3c9c1e249c72683cb3e4f1901030281582084fd9bac333ad79154348296204fa7f8c537a96e08983e5f73b3f5aca8e8edf703818258209414886b1ebf025db067a4cbd13a0903fbd9733a5372bba1b58bd72c1699b7985820a426dfbaa8dd42e211238cb4d58a9ae95fb1644520949eba53f56fa399adc6ac04a1006268690502065820761b7ad8ad439b2855fcbb611331c646ef0870b0631247bba3f3025cb6df5a53088158203ff6c05723bb069d19953340320fa9512f0be584742703e60226ded28bb438610966612068696e740a5007070707070707070707070707070707";
    const MIN: &str = "a4005820d4f02eaafd1a9e9de7d10972ca8e47fa7a985825c3c9c1e249c72683cb3e4f19010004a00a5001010101010101010101010101010101";
    for (i, bytes) in [(full_inside(), FULL), (minimal_inside(), MIN)] {
        assert_eq!(hex::encode(i.encode()), bytes);
        let back = Inside::decode(&hex::decode(bytes).unwrap()).unwrap();
        assert_eq!(back, i);
        assert_eq!(back.for_, None);
    }
}

/// With `for`, the inside round-trips byte for byte, key 11 written last.
#[test]
fn inside_with_for_round_trips() {
    for base in [full_inside(), minimal_inside()] {
        let with = Inside {
            for_: Some(sha256(b"an agreement's root")),
            ..base.clone()
        };
        let bytes = with.encode();
        // One more entry in the map, and the old entries unchanged before it.
        let old = base.encode();
        assert_eq!(bytes[0], old[0] + 1);
        assert_eq!(&bytes[1..old.len()], &old[1..]);
        let mut tail = vec![0x0b, 0x58, 0x20];
        tail.extend_from_slice(&sha256(b"an agreement's root"));
        assert_eq!(&bytes[old.len()..], &tail[..]);
        let back = Inside::decode(&bytes).unwrap();
        assert_eq!(back, with);
        assert_eq!(back.encode(), bytes);
        // Through a sealed act too.
        let a = sealed(&with);
        assert_eq!(a.open(None).unwrap(), with);
    }
}

/// The inside's map, with one more entry added at `key`.
fn with_extra(key: u64, value: Value) -> Vec<u8> {
    let Value::Map(mut m) = minimal_inside().to_value() else {
        unreachable!()
    };
    m.push((Value::Uint(key), value));
    cbor::encode(&Value::Map(m))
}

/// Key 11 holds a 32-byte byte string, and nothing else.
#[test]
fn inside_for_of_the_wrong_form_is_refused() {
    for v in [
        Value::Bytes(vec![9; 31]),
        Value::Bytes(vec![9; 33]),
        Value::Bytes(vec![]),
        Value::Text("an agreement".into()),
        Value::Array(vec![Value::Bytes(vec![9; 32])]),
        Value::Uint(11),
    ] {
        assert_eq!(
            Inside::decode(&with_extra(11, v.clone())),
            Err(ActError::Shape("inside 11: for")),
            "{v:?}"
        );
    }
    assert!(Inside::decode(&with_extra(11, Value::Bytes(vec![9; 32]))).is_ok());
}

/// Keys above 11 stay unknown, and unknown keys make the inside invalid.
#[test]
fn inside_key_12_is_refused() {
    for k in [12, 13, 23, 24] {
        assert_eq!(
            Inside::decode(&with_extra(k, Value::Bytes(vec![9; 32]))),
            Err(ActError::Shape("inside: unknown or non-integer key"))
        );
    }
}

/// Key 7 is "not written, and never reused": an inside that carries it is outside
/// the shape, whatever its value. The older Agreements module reads it, as the
/// acknowledgements of the draft it is of.
#[test]
fn inside_key_7_is_refused() {
    let refused = Err(ActError::Shape("inside 7: not written, and never reused"));
    let acks = vec![sha256(b"an act")];
    let list = Value::Array(vec![Value::Bytes(acks[0].to_vec())]);
    for v in [list.clone(), Value::Array(vec![]), Value::Uint(0), Value::Null] {
        assert_eq!(Inside::decode(&with_extra(7, v)), refused);
    }
    let older = Inside::decode_older(&with_extra(7, list)).unwrap();
    assert_eq!(older.acks, Some(acks));
    assert_eq!(sealed(&older).open(None), refused);
    assert_eq!(sealed(&older).open_older(None), Ok(older));
}

/// Key 11 written twice is refused, as any key written twice is.
#[test]
fn inside_for_twice_is_refused() {
    let Value::Map(mut m) = minimal_inside().to_value() else {
        unreachable!()
    };
    m.push((Value::Uint(11), Value::Bytes(vec![9; 32])));
    m.push((Value::Uint(11), Value::Bytes(vec![9; 32])));
    let mut bytes = vec![0xa6];
    for (k, v) in &m {
        bytes.extend(cbor::encode(k));
        bytes.extend(cbor::encode(v));
    }
    assert_eq!(
        Inside::decode(&bytes),
        Err(ActError::Cbor(cbor::CborError::DuplicateMapKey))
    );
}

/// `for` is inside the inside commitment, so it moves the act id.
#[test]
fn for_changes_the_act_id() {
    let without = minimal_inside();
    let with = Inside {
        for_: Some(sha256(b"an agreement's root")),
        ..without.clone()
    };
    let other = Inside {
        for_: Some(sha256(b"another agreement's root")),
        ..without.clone()
    };
    let ids = [sealed(&without).id(), sealed(&with).id(), sealed(&other).id()];
    assert_ne!(ids[0], ids[1]);
    assert_ne!(ids[1], ids[2]);
    assert_ne!(ids[0], ids[2]);
}
