//! The library against its published test vectors (`core/vectors/`).
//! Nothing here recomputes a vector from the generator: each file is read as
//! published and every value in it is checked.

#[path = "../test-support/control/mod.rs"]
mod mor_control;

use mor_core::act::{self, ActError, Inside, Outside, Sequence};
use mor_core::cbor;
use mor_core::hash::{sha256, tagged_hash, Hash};
use mor_core::{lock, mmr, text};
use serde_json::Value as J;

fn load(name: &str) -> J {
    let path = format!("{}/vectors/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
}

fn b(v: &J) -> Vec<u8> {
    hex::decode(v.as_str().unwrap()).unwrap()
}

fn h(v: &J) -> Hash {
    b(v).try_into().unwrap()
}

#[test]
fn tagged_hash_vectors() {
    for v in load("tagged-hash.json")["vectors"].as_array().unwrap() {
        assert_eq!(
            tagged_hash(v["tag"].as_str().unwrap(), &b(&v["data"])),
            h(&v["hash"])
        );
    }
}

#[test]
fn cbor_vectors() {
    let f = load("cbor.json");
    for v in f["valid"].as_array().unwrap() {
        let bytes = b(&v["hex"]);
        let val = cbor::decode(&bytes).unwrap_or_else(|e| panic!("{}: {e}", v["hex"]));
        assert_eq!(cbor::encode(&val), bytes);
    }
    for v in f["invalid"].as_array().unwrap() {
        assert!(
            cbor::decode(&b(&v["hex"])).is_err(),
            "accepted {}",
            v["hex"]
        );
    }
}

#[test]
fn canonical_text_vectors() {
    let f = load("canonical-text.json");
    assert_eq!(f["unicode_version"], "17.0.0");
    for v in f["vectors"].as_array().unwrap() {
        let s: String = v["codepoints"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| {
                char::from_u32(u32::from_str_radix(&c.as_str().unwrap()[2..], 16).unwrap()).unwrap()
            })
            .collect();
        assert_eq!(s.as_bytes(), b(&v["utf8"]).as_slice());
        let r = text::check(&s);
        assert_eq!(
            r.is_ok(),
            v["canonical"].as_bool().unwrap(),
            "{}",
            v["note"]
        );
        assert_eq!(
            r.err().map(|e| e.rule() as u64),
            v["rule"].as_u64(),
            "{}",
            v["note"]
        );
    }
}

#[test]
fn lock_vectors() {
    for v in load("lock.json")["vectors"].as_array().unwrap() {
        let key: [u8; 32] = b(&v["key"]).try_into().unwrap();
        let nonce: [u8; 24] = b(&v["nonce"]).try_into().unwrap();
        let locked = lock::lock(&b(&v["plaintext"]), &key, &nonce);
        assert_eq!(locked, b(&v["locked"]));
        assert_eq!(sha256(&locked), h(&v["locked_hash"]));
        assert_eq!(
            lock::unlock(&locked, &key, &nonce).unwrap(),
            b(&v["plaintext"])
        );
    }
}

#[test]
fn running_summary_vectors() {
    let f = load("running-summary.json");
    let ids: Vec<Hash> = f["act_ids"].as_array().unwrap().iter().map(h).collect();
    for s in f["summaries"].as_array().unwrap() {
        let n = s["acts"].as_u64().unwrap() as usize;
        assert_eq!(mmr::summary(&ids[..n]), h(&s["summary"]), "{n} acts");
    }
}

#[test]
fn three_act_sequence() {
    let f = load("sequence-three-acts.json");
    let mut seq = Sequence::new();
    let mut ids = Vec::new();
    for a in f["acts"].as_array().unwrap() {
        // The outside decodes strictly, re-encodes to the same bytes, and names the signer.
        let outside_bytes = b(&a["outside"]);
        let outside = Outside::from_value(&cbor::decode(&outside_bytes).unwrap()).unwrap();
        assert_eq!(outside.encode(), outside_bytes);
        assert_eq!(outside.signer, Some(h(&f["signer"])));
        assert_eq!(outside.binding, Some(h(&f["binding"])));
        assert_eq!(outside.act_id(), h(&a["act_id"]));
        assert_eq!(outside.locked_hash, h(&a["locked_hash"]));
        assert_eq!(outside.inside_commitment, h(&a["inside_commitment"]));
        assert_eq!(outside.content_key.unwrap().to_vec(), b(&a["content_key"]));

        // Opening gives the published inside, which is a text act with the published text.
        let inside = act::open(&outside, &b(&a["locked"]), None).unwrap();
        assert_eq!(inside.encode(), b(&a["inside"]));
        assert_eq!(inside, Inside::decode(&b(&a["inside"])).unwrap());
        assert_eq!(inside.spec, h(&f["spec"]));
        assert_eq!(
            inside.payload,
            vec![(
                cbor::Value::Uint(0),
                cbor::Value::Text(a["text"].as_str().unwrap().into())
            )]
        );
        assert_eq!(inside.position, a["position"].as_u64());
        assert_eq!(inside.summary, Some(h(&a["summary"])));

        // Sealing the published inside with the published key and nonce gives the same act.
        let key: [u8; 32] = b(&a["content_key"]).try_into().unwrap();
        let nonce: [u8; 24] = b(&a["nonce"]).try_into().unwrap();
        let addr = act::Addressing {
            signer: outside.signer,
            binding: outside.binding,
            public: true,
            to: None,
        };
        let (o2, l2) = act::seal(&inside, &key, &nonce, &addr);
        assert_eq!(o2, outside);
        assert_eq!(l2, b(&a["locked"]));

        // The act fits its place in the sequence.
        assert_eq!(seq.summary(), h(&a["summary"]));
        seq.append(&outside.act_id(), &inside).unwrap();
        ids.push(outside.act_id());
    }
    assert_eq!(seq.summary(), h(&f["summary_including_last"]));
    assert_eq!(mmr::summary(&ids), h(&f["summary_including_last"]));
}

#[test]
fn open_act_vectors() {
    for v in load("open-act.json")["vectors"].as_array().unwrap() {
        // An outside not in its shape (an unknown key) is refused before anything is opened.
        let outside = match Outside::from_value(&cbor::decode(&b(&v["outside"])).unwrap()) {
            Ok(o) => o,
            Err(e) => {
                assert!(matches!(e, ActError::Shape(_)), "{}", v["why"]);
                assert_eq!(v["result"], "shape", "{}", v["why"]);
                continue;
            }
        };
        let got = match act::open(&outside, &b(&v["locked"]), None) {
            Ok(_) => "ok",
            Err(ActError::LockedHash) => "locked_hash",
            Err(ActError::Unlock) => "unlock",
            Err(ActError::InsideCommitment) => "inside_commitment",
            Err(ActError::Text(_)) => "text",
            Err(ActError::Shape(_)) => "shape",
            Err(ActError::Cbor(_)) => "cbor",
            Err(ActError::NoKey) => "no_key",
        };
        assert_eq!(got, v["result"].as_str().unwrap(), "{}", v["why"]);
    }
}

/// `sealed.json`: a sealed container in Envelopes draft 10's format (F293),
/// `[to, locked-act]`: rebuilt from its fixed inputs to the same bytes, two
/// parts on the outside, and opened by its recipient to the inner act.
#[test]
fn sealed_container_vector() {
    use mor_core::envelopes::{self, DecKey, Recipient, SealRandom, Sealed};
    let f = load("sealed.json");
    let secret: [u8; 32] = b(&f["recipient_xwing_secret"]).try_into().unwrap();
    let dk = DecKey::from_secret(secret);
    assert_eq!(dk.public.key, b(&f["recipient_xwing_public"]));
    let recipient = h(&f["recipient"]);
    let inner = mor_core::Act::decode(&b(&f["inner_act"])).unwrap();
    assert_eq!(inner.id(), h(&f["inner_act_id"]));
    let rnd = SealRandom {
        container_key: h(&f["container_key"]),
        nonce: b(&f["nonce"]).try_into().unwrap(),
        eseeds: vec![b(&f["eseed"]).try_into().unwrap()],
    };
    let key = h(&f["content_key"]);
    let sealed = envelopes::seal(&inner, Some(&key), &[Recipient::Identity { id: recipient, key: dk.public.clone() }], &rnd).unwrap();
    assert_eq!(sealed.encode(), b(&f["sealed"]));
    let cbor::Value::Array(parts) = mor_core::cbor::decode(&b(&f["sealed"])).unwrap() else { panic!() };
    assert_eq!(parts.len(), 2, "[to, locked-act]: no one-time key, no signature");
    let opened = envelopes::open(&Sealed::decode(&b(&f["sealed"])).unwrap(), Some(&recipient), &dk).unwrap();
    assert_eq!(opened.act, inner);
    assert_eq!(opened.key, Some(key));
    // Envelopes rule 12: each invalid container is refused, for the reason given.
    for v in f["invalid"].as_array().unwrap() {
        let got = match envelopes::open(&Sealed::decode(&b(&v["sealed"])).unwrap(), Some(&recipient), &dk) {
            Ok(_) => "ok",
            Err(envelopes::EnvError::Addressing(_)) => "addressing",
            Err(envelopes::EnvError::Shape(_)) => "shape",
            Err(_) => "other",
        };
        assert_eq!(got, v["result"].as_str().unwrap(), "{}", v["why"]);
    }
}

/// Part 2: signatures (`signatures.json`): keys from their secrets and
/// seeds, every valid signature valid, every failing one invalid.
#[test]
fn signature_vectors() {
    use mor_core::act::{Scheme, Signature};
    use mor_core::sig::{self, SchnorrKey, SlhKey, Verdict};
    let f = load("signatures.json");
    let msg = h(&f["msg"]);
    let verdict = |scheme: Scheme, key: &J, s: &J, m: &Hash| sig::verify(&Signature { scheme, key: b(key), sig: b(s) }, m);
    let s = &f["schnorr"];
    let k = SchnorrKey::from_secret(&h(&s["secret"])).unwrap();
    assert_eq!(k.public().to_vec(), b(&s["public_key"]));
    assert_eq!(k.sign(&msg, &h(&s["aux"])).sig, b(&s["sig"]), "BIP-340 signing is deterministic given aux");
    assert_eq!(k.sign(&msg, &[0; 32]).sig, b(&s["sig_zero_aux"]));
    for v in s["invalid"].as_array().unwrap() {
        assert_eq!(verdict(sig::SCHNORR, &v["key"], &v["sig"], &h(&v["msg"])), Verdict::Invalid, "{}", v["why"]);
    }
    for x in f["slh_dsa"].as_array().unwrap() {
        assert_eq!(x["scheme"], 2, "{}", x["name"]);
        let seed = |k: &str| -> [u8; 16] { b(&x[k]).try_into().unwrap() };
        let key = SlhKey::from_seeds(&seed("sk_seed"), &seed("sk_prf"), &seed("pk_seed"));
        assert_eq!(key.public().to_vec(), b(&x["public_key"]));
        assert_eq!(key.commitment(), h(&x["commitment"]));
        assert_eq!(key.sign(&msg, None).sig, b(&x["deterministic"]), "{}", x["name"]);
        assert_eq!(key.sign(&msg, Some(&seed("opt_rand"))).sig, b(&x["hedged"]));
        for v in x["invalid"].as_array().unwrap() {
            assert_eq!(verdict(sig::SLH_128S, &v["key"], &v["sig"], &h(&v["msg"])), Verdict::Invalid, "{}: {}", x["name"], v["why"]);
        }
    }
}

// ---------------------------------------------------------------- verdict vectors

/// Every verdict vector (`verdicts.json`): each case's acts decoded from
/// the published bytes into a fresh verifier, its facts stated, its
/// question asked, and the answer compared with the published verdict.
#[test]
fn verdict_vectors() {
    use mor_core::act::Act;
    use mor_core::agreements::{AgreementsView, Backing, Deadline, Keepers, Mirs, Rule};
    use mor_core::chain::{Status, Stop, Verifier};
    use mor_core::envelopes::anchoring::Reference;
    use serde_json::json;
    let f = load("verdicts.json");
    let m = &f["mirs"];
    let mirs = Mirs {
        identity: h(&m["identity"]),
        envelopes: h(&m["envelopes"]),
        text: h(&m["text"]),
        money: h(&m["money"]),
        agreements: h(&m["agreements"]),
        development: h(&m["development"]),
    };
    let name = |s: Status| match s {
        Status::Valid => "valid",
        Status::Disputed => "disputed",
        Status::Void => "void",
        Status::Pending => "pending",
        Status::Invalid => "invalid",
        Status::NotValid => "not valid",
        Status::Unknown => "unknown",
        Status::NotCounting => "not counting",
        Status::Scoped => "scoped",
    };
    let mut n = 0;
    // Every act held in every case, by its status: its record agrees with it.
    let mut judged = std::collections::BTreeMap::<&str, usize>::new();
    for layer in ["identity", "text", "envelopes", "money", "agreements"] {
        for c in f["cases"][layer].as_array().unwrap() {
            let what = c["name"].as_str().unwrap();
            let mut v = Verifier::with_mirs(mirs.identity, mirs.money, mirs.agreements).knowing_envelopes_and_text(mirs.envelopes, mirs.text);
            let mut refused = vec![];
            let facts = &c["facts"];
            for id in c["acts"].as_array().unwrap() {
                let act = Act::decode(&b(&f["pool"][id.as_str().unwrap()])).unwrap();
                assert_eq!(hex::encode(act.id()), id.as_str().unwrap(), "{what}: the act's id");
                // A private act's content key, held as a recipient holds it.
                let key: Option<[u8; 32]> = facts["content_keys"].get(id.as_str().unwrap()).map(|k| b(k).try_into().unwrap());
                if v.add_with_key(act, key.as_ref()).is_err() {
                    refused.push(h(id));
                }
            }
            for x in facts["found_at_home"].as_array().into_iter().flatten() {
                v.found_at_home(h(&x["act"]), h(&x["operator"]));
            }
            for p in facts["inclusion_proofs"].as_array().into_iter().flatten() {
                // The proof names the receipt it proves (Identity, "Audit"):
                // the receipt is held, and is the one the verifier proves.
                assert!(c["acts"].as_array().unwrap().iter().any(|a| a == &p["receipt"]), "{what}: the receipt a proof names is held");
                v.add_inclusion_proof(h(&p["summary"]), p["index"].as_u64().unwrap(), p["path"].as_array().unwrap().iter().map(h).collect());
            }
            for o in facts["failed_to_reach"].as_array().into_iter().flatten() {
                v.failed_to_reach(h(o));
            }
            let ask = &c["ask"];
            let got = match ask["question"].as_str().unwrap() {
                "status" | "verdict, implementing the MIRs only" if refused.contains(&h(&ask["act"])) => json!("invalid"),
                "status" => json!(name(v.status(&h(&ask["act"])))),
                "control answer" => json!(mor_core::agreements::control::answer_reading(&mor_core::cbor::decode(&b(&ask["answer"])).unwrap())),
                "price tag" => json!(match v.price_tag(&h(&ask["act"])).map(|(_, c)| c) {
                    Some(mor_core::chain::TagCount::Counts) => "counts",
                    Some(mor_core::chain::TagCount::Nobodys(_)) => "nobody's offer",
                    Some(mor_core::chain::TagCount::Unknown(_)) | None => "unknown",
                }),
                "verdict, implementing the MIRs only" => {
                    let id = h(&ask["act"]);
                    let mir = [mirs.identity, mirs.envelopes, mirs.text, mirs.money, mirs.agreements, mirs.development].contains(&v.get(&id).unwrap().inside.spec);
                    json!(match v.status(&id) {
                        Status::Valid | Status::Scoped if !mir => "unknown",
                        s => name(s),
                    })
                }
                "chain" => {
                    let r = v.resolve(&h(&ask["identity"]));
                    let stop = match r.stop {
                        Stop::NoGenesis => "no genesis",
                        Stop::GenesisInvalid => "genesis invalid",
                        Stop::End => "end",
                        Stop::Pending(_) => "pending",
                        Stop::Contested(_) => "contested",
                        Stop::CannotTell(_) => "cannot tell",
                    };
                    let dishonest: Vec<J> = r
                        .dishonest
                        .iter()
                        .map(|(o, p)| json!({ "operator": match o { mor_core::identity::Operator::Id(x) => hex::encode(x), mor_core::identity::Operator::Own => "own".into() }, "from_position": p }))
                        .collect();
                    json!({ "counting": r.links.iter().map(|l| hex::encode(l.act)).collect::<Vec<_>>(), "next": stop, "dishonest": dishonest })
                }
                "vow" => {
                    use mor_core::agreements::SaleState as S;
                    match with_facts(&v, &mirs, facts).vow(&h(&ask["vow"])) {
                        Err(_) => json!("unknown"),
                        Ok(e) => json!({
                            "sales": e.sales.iter().map(|x| json!({ "act": hex::encode(x.act), "buyer": hex::encode(x.buyer), "state": match &x.state {
                                S::Pending => "pending", S::Confirmed { .. } => "confirmed", S::Contested { .. } => "contested", S::Unknown => "unknown" } })).collect::<Vec<_>>(),
                            "unsigned": e.unsigned.iter().map(hex::encode).collect::<Vec<_>>(),
                            "unknown": e.unknown.iter().map(hex::encode).collect::<Vec<_>>(),
                        }),
                    }
                }
                "purchase contests" => with_facts(&v, &mirs, facts)
                    .purchase_contests(&h(&ask["purchase"]))
                    .map_or(json!("unknown"), |x| json!(x.iter().map(hex::encode).collect::<Vec<_>>())),
                "refund repaid" => with_facts(&v, &mirs, facts)
                    .refund_repaid(&h(&ask["payment"]), &h(&ask["to"]), &h(&ask["unit"]))
                    .map_or(json!("unknown"), |x| json!(x)),
                "version in force" => with_facts(&v, &mirs, facts).version_in_force(&h(&ask["act"])).map_or(json!("unknown"), |x| json!(hex::encode(x))),
                "fork" => match with_facts(&v, &mirs, facts).fork(&h(&ask["act"])) {
                    Ok(e) => json!({ "complete": e.complete }),
                    Err(_) => json!("unknown"),
                },
                "closing" => match with_facts(&v, &mirs, facts).closing(&h(&ask["act"])) {
                    Ok(e) => json!({ "complete": e.complete }),
                    Err(_) => json!("unknown"),
                },
                "succession" => {
                    use mor_core::chain::SuccessionSeen as S;
                    match v.succession(&h(&ask["identity"])) {
                        S::None => json!({ "seen": "none" }),
                        S::Declared { successor, .. } => json!({ "seen": "declared", "successor": hex::encode(successor) }),
                        S::Confirmed { successor, confirmation, .. } => json!({ "seen": "confirmed, followed", "successor": hex::encode(successor), "confirmation": hex::encode(confirmation) }),
                        S::Unknown { successor, .. } => json!({ "seen": "unknown", "successor": hex::encode(successor) }),
                        S::Elsewhere { .. } => json!({ "seen": "another protocol's" }),
                    }
                }
                "status after keepers" => {
                    let (rescued, unknown) = {
                        let av = AgreementsView::new(&v, mirs.clone()).with_control(mor_control::held());
                        (av.keeper_disputed_acts(), av.keeper_unknown_acts())
                    };
                    for a in rescued {
                        v.keeper_recorded(a);
                    }
                    for a in unknown {
                        v.keepers_cannot_tell(a);
                    }
                    json!(name(v.status(&h(&ask["act"]))))
                }
                "backing" => json!(match with_facts(&v, &mirs, facts).backing(&h(&ask["act"])).unwrap() {
                    Backing::NotUnderGrant => "not under a grant",
                    Backing::Backed { .. } => "backed",
                    Backing::NotBacked { .. } => "not backed (void)",
                    Backing::Binds { .. } => "binds",
                    Backing::Unknown { .. } => "unknown",
                    Backing::Disputed { .. } => "disputed",
                }),
                "consent counts" => json!(with_facts(&v, &mirs, facts).consent(&h(&ask["act"])).map(|c| c.counts()).unwrap_or(false)),
                "agreement exists" => json!(match with_facts(&v, &mirs, facts).agreement(&h(&ask["act"])).map(|a| a.exists) {
                    Ok(Some(true)) => "exists",
                    Ok(Some(false)) => "does not exist",
                    Ok(None) => "a clone put in force by a record",
                    Err(_) => "unknown",
                }),
                // Whether a liveness act shows presence (rule 50; "Liveness (type 12)").
                "liveness" => json!(with_facts(&v, &mirs, facts).liveness(&h(&ask["act"])).map_or("unknown", |x| if x { "shows presence" } else { "shows nothing" })),
                // Whether terms are invalid against their parent and lineage (a false mark...).
                "agreement invalid" => json!(match with_facts(&v, &mirs, facts).agreement(&h(&ask["act"])).map(|a| a.invalid.is_some()) {
                    Ok(true) | Err(mor_core::agreements::AgreementsError::Check(_) | mor_core::agreements::AgreementsError::Shape(_)) => "invalid",
                    Ok(false) => "not invalid",
                    Err(_) => "unknown",
                }),
                "deal fork" => match with_facts(&v, &mirs, facts).deal_fork(&h(&ask["act"])).unwrap() {
                    None => json!("one version in force"),
                    Some(d) => json!({ "reference": hex::encode(d.reference), "branches": d.branches.len(), "tangled": d.tangled.is_some() }),
                },
                "deadline" => {
                    let k = Keepers {
                        operators: ask["keepers"].as_array().unwrap().iter().map(h).collect(),
                        rule: match ask["rule"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap()).collect::<Vec<_>>().as_slice() {
                            [0] => Rule::All,
                            [1, k] => Rule::Threshold(*k),
                            r => panic!("{what}: a keepers' rule the format does not write: {r:?}"),
                        },
                    };
                    let clock = Reference::decode(&cbor::decode(&b(&ask["clock"])).unwrap()).unwrap();
                    json!(match with_facts(&v, &mirs, facts).deadline(&h(&ask["act"]), Some(&k), &clock, ask["point"].as_u64().unwrap()) {
                        Deadline::Met { by_anchor: true } => "met, by an anchor of the act",
                        Deadline::Met { by_anchor: false } => "met, by the keepers' anchored records",
                        Deadline::Missed { .. } => "missed",
                        Deadline::Undetermined => "undetermined",
                    })
                }
                "paid toward" => with_facts(&v, &mirs, facts).paid_toward(&h(&ask["act"])).map_or(json!("unknown"), |x| json!(x)),
                "payment counts" => json!(match with_facts(&v, &mirs, facts).record_counts(&h(&ask["act"])) {
                    Some(true) => "counts",
                    Some(false) => "does not count",
                    None => "unknown",
                }),
                "purchase" => {
                    use mor_core::agreements::PurchaseVerdict as P;
                    json!(match with_facts(&v, &mirs, facts).purchase(&h(&ask["act"])) {
                        Err(_) => "unknown",
                        Ok(None) => "not a payment for a work",
                        Ok(Some(e)) => match e.verdict {
                            P::Purchase => "purchase",
                            P::NoPurchase { .. } => "no purchase",
                            P::Unrecorded => "unrecorded",
                            P::WrongReceipt { .. } => "wrong receipt",
                            P::Unknown => "unknown",
                        },
                    })
                }
                "disagreements" => with_facts(&v, &mirs, facts).disagreements(&h(&ask["receiver"])).map_or(json!("unknown"), |x| json!(x.len())),
                "specification claim" => json!(match v.specification_claim(&h(&ask["act"]), &h(&ask["creator"])) {
                    mor_core::chain::SpecClaim::Claimed => "claimed",
                    mor_core::chain::SpecClaim::Unclaimed { disputed: false } => "unclaimed",
                    mor_core::chain::SpecClaim::Unclaimed { disputed: true } => "unclaimed, shown as disputed",
                    mor_core::chain::SpecClaim::Unknown => "unknown",
                }),
                "transfer" => with_facts(&v, &mirs, facts)
                    .transfer(&h(&ask["act"]))
                    .map_or(json!("unknown"), |e| json!({ "effective": e.effective, "wrong_receipts": e.wrong_receipts.iter().map(hex::encode).collect::<Vec<_>>() })),
                "split" => with_facts(&v, &mirs, facts).split(&h(&ask["act"])).map_or(json!("unknown"), |e| {
                    let mut m: Vec<String> = e.mismatched.iter().chain(e.partners_mismatched.iter()).map(|x| hex::encode(x.holder)).collect();
                    m.sort();
                    m.dedup();
                    json!({ "mismatched": m })
                }),
                "publication" => with_facts(&v, &mirs, facts)
                    .publication(&h(&ask["act"]))
                    .map_or(json!("unknown"), |e| if e.unknown { json!("unknown") } else { json!({ "counts": e.counts, "ends": e.ends }) }),
                // S7r-2 (Agreements, "Termination"): a later version read as a
                // terminating act.
                "termination" => with_facts(&v, &mirs, facts).termination(&h(&ask["act"])).map_or(json!("unknown"), |e| {
                    let places: serde_json::Map<String, serde_json::Value> = e.places.iter().map(|(x, s)| (hex::encode(x), json!(s.name()))).collect();
                    let counts = match e.counts { Some(b) => json!(b), None => json!("unknown") };
                    if e.deal {
                        json!({ "counts": counts, "deal": e.publication.name(), "places": places })
                    } else {
                        json!({ "counts": counts, "publication": e.publication.name(), "places": places })
                    }
                }),
                // S7r-2: an abandonment declaration's own checks (rules 85, 87).
                "declaration" => json!(match with_facts(&v, &mirs, facts).declaration(&h(&ask["act"])) {
                    Ok(Ok(_)) => "counts",
                    Ok(Err(_)) => "counts for nothing",
                    Err(_) => "unknown",
                }),
                "split judged" => with_facts(&v, &mirs, facts).split(&h(&ask["act"])).map_or(json!("unknown"), |e| {
                    let mut m: Vec<String> = e.mismatched.iter().chain(e.partners_mismatched.iter()).map(|x| hex::encode(x.holder)).collect();
                    m.sort();
                    m.dedup();
                    let mut u: Vec<String> = e.unevidenced.iter().map(hex::encode).collect();
                    u.sort();
                    json!({ "mismatched": m, "unevidenced": u, "metric_problems": e.metric_problems })
                }),
                "record" => with_facts(&v, &mirs, facts)
                    .record(&h(&ask["collective"]), &h(&ask["act"]))
                    .map_or(json!("unknown"), |e| json!({ "line": e.line, "puts": e.puts.map(hex::encode) })),
                "owed back by" => with_facts(&v, &mirs, facts)
                    .owed_back_by(&h(&ask["act"]))
                    .map_or(json!("unknown"), |x| json!(x.iter().map(|(who, n)| json!([hex::encode(who), n])).collect::<Vec<_>>())),
                "route to" => route_json(&with_facts(&v, &mirs, facts).route_to(&h(&ask["act"]))),
                "route from" => route_json(&with_facts(&v, &mirs, facts).route_from(&h(&ask["act"]))),
                "route buyer" => {
                    use mor_core::agreements::RouteBuyer as B;
                    match with_facts(&v, &mirs, facts).route_buyer(&h(&ask["act"])) {
                        B::NoRoute => json!("no route"),
                        B::FirstPayer { payer, claim } => json!({ "buyer": "the first payer", "payer": hex::encode(payer), "claim": hex::encode(claim) }),
                        B::OwnAccount { service, astray } => json!({ "buyer": "the service, for its own account", "service": service.map(hex::encode), "astray": astray.iter().map(hex::encode).collect::<Vec<_>>() }),
                        B::Failed(r) => json!({ "buyer": "none: no purchase at the seller", "route": route_json(&r) }),
                        B::Unknown => json!("unknown"),
                    }
                }
                "refund along" => match with_facts(&v, &mirs, facts).refund_along(&h(&ask["act"])) {
                    Ok(x) => J::Array(
                        x.iter()
                            .map(|r| json!({ "record": hex::encode(r.record), "debtor": hex::encode(r.debtor), "creditor": r.creditor.map(hex::encode), "amount": [hex::encode(r.amount.unit), r.amount.value], "agreement": hex::encode(r.agreement), "repaid": r.repaid }))
                            .collect(),
                    ),
                    Err(_) => json!("unknown"),
                },
                "specification claim, reading Agreements" => json!(match with_facts(&v, &mirs, facts).specification_claim(&h(&ask["act"]), &h(&ask["creator"])) {
                    mor_core::chain::SpecClaim::Claimed => "claimed",
                    mor_core::chain::SpecClaim::Unclaimed { disputed: false } => "unclaimed",
                    mor_core::chain::SpecClaim::Unclaimed { disputed: true } => "unclaimed, shown as disputed",
                    mor_core::chain::SpecClaim::Unknown => "unknown",
                }),
                "work owners" => match with_facts(&v, &mirs, facts).work_owners(&h(&ask["work"])) {
                    Ok(o) => {
                        let mut c: Vec<String> = o.claims.iter().map(hex::encode).collect();
                        c.sort();
                        json!({ "claims": c, "default_holder": o.default_holder.map(hex::encode) })
                    }
                    Err(_) => json!("unknown"),
                },
                q => panic!("{what}: a question this check does not know: {q}"),
            };
            assert_eq!(got, c["verdict"], "{layer}: {what}");
            n += 1;
            for id in c["acts"].as_array().unwrap().iter().map(h).filter(|id| !refused.contains(id)) {
                *judged.entry(name(record_agrees(&v, &id))).or_default() += 1;
            }
        }
    }
    let words: Vec<&str> = judged.keys().copied().collect();
    assert_eq!(words, ["disputed", "invalid", "not counting", "pending", "scoped", "unknown", "valid", "void"]);
    assert_eq!(judged.values().sum::<usize>(), 6446);
    // Development: specifications decoded, the payment cMIP told from bytes.
    use mor_core::development::{Judged, Spec};
    for c in f["cases"]["development"].as_array().unwrap() {
        let held: Vec<(Hash, Vec<u8>)> = c["held_specifications"].as_object().unwrap().iter().map(|(k, x)| (hex::decode(k).unwrap().try_into().unwrap(), b(x))).collect();
        let content = b(&c["content"]);
        assert_eq!(Spec::hash_of(&content), h(&c["spec_hash"]));
        let got = match Spec::decode_judged(&content, &h(&c["money"]), &|x| held.iter().find(|(k, _)| k == x).map(|(_, v)| v.clone())) {
            Judged::Spec(_) => json!("a specification"),
            Judged::NoSpecification(_) => json!("no specification"),
            Judged::Unknown(x) => json!(format!("unknown: the cMIP {} is not held", hex::encode(x))),
        };
        assert_eq!(got, c["verdict"], "{}", c["name"]);
        n += 1;
    }
    for c in f["cases"]["mir_hashes"].as_array().unwrap() {
        let got = Spec::mir_file_hash(c["file"].as_str().unwrap()).ok().map(hex::encode);
        assert_eq!(got.as_deref(), c["spec_hash"].as_str(), "{}", c["name"]);
        n += 1;
    }
    let total: usize = f["cases"].as_object().unwrap().values().map(|v| v.as_array().unwrap().len()).sum();
    assert_eq!(n, total, "every case is judged");
}

/// An Agreements view over `v`, with the facts a verdict vector states.
fn with_facts<'a>(v: &'a mor_core::chain::Verifier, mirs: &mor_core::agreements::Mirs, facts: &J) -> mor_core::agreements::AgreementsView<'a> {
    use mor_core::envelopes::anchoring::{Anchor, Reference};
    let mut av = mor_core::agreements::AgreementsView::new(v, mirs.clone()).with_control(mor_control::held());
    // The verifier holds no control model (Agreements rule 98).
    if facts["control_models_held"] == serde_json::Value::Bool(false) {
        av.drop_control();
    }
    // A control model's answers the verifier is told, per act type (rule
    // 99): the stated stand-in model.
    let stated: Vec<((Hash, u64), cbor::Value)> = facts["control_answers"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| {
            assert_eq!(h(&x["model"]), mor_control::stated::cmip(), "the stated model");
            ((h(&x["spec"]), x["type"].as_u64().unwrap()), cbor::decode(&b(&x["answer"])).unwrap())
        })
        .collect();
    // Its query answer's key 2, where stated apart (rule 99).
    let listed: Vec<((Hash, u64), cbor::Value)> = facts["control_listed"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|x| {
            assert_eq!(h(&x["model"]), mor_control::stated::cmip(), "the stated model");
            ((h(&x["spec"]), x["type"].as_u64().unwrap()), cbor::decode(&b(&x["counted"])).unwrap())
        })
        .collect();
    if !stated.is_empty() {
        av.add_control(mor_control::stated::Stated::held_listing(stated, (!listed.is_empty()).then_some(listed)));
    }
    // The default control cMIP held under a second hash too (rule 74).
    for x in facts["control_models_also"].as_array().into_iter().flatten() {
        assert_eq!((h(&x["model"]), h(&x["reads_as"])), (mor_control::twin(), mor_control::cmip()), "the twin model");
        av.add_control(mor_control::held_twin());
    }
    for a in facts["anchors"].as_array().into_iter().flatten() {
        let r = Reference::decode(&cbor::decode(&b(&a["clock"])).unwrap()).unwrap();
        av.anchored.add(&Anchor { act: h(&a["act"]), reference: r, point: a["point"].as_u64().unwrap() });
    }
    for r in facts["rail_valid"].as_array().into_iter().flatten() {
        av.rail_valid.insert(h(&r["act"]), mor_core::agreements::old_money::PaidAt::Flow(h(&r["paid_to_flow"])));
    }
    for r in facts["rail_payments"].as_array().into_iter().flatten() {
        av.payments.insert(b(&r["proof"]), b(&r["payment"]));
    }
    for x in facts["delivery_specs"].as_array().into_iter().flatten() {
        av.delivery_records.insert(h(x));
    }
    for x in facts["module_specifications"].as_array().into_iter().flatten() {
        if let Some((m, to)) = mor_core::agreements::AgreementsView::fee_payee_from(&b(x)) {
            av.fee_payees.insert(m, to);
        }
    }
    for r in facts["rail_amounts"].as_array().into_iter().flatten() {
        av.rail_amounts.insert(b(&r["proof"]), r["amount"].as_u64().unwrap());
    }
    for x in facts["judges_lapsed"].as_array().into_iter().flatten() {
        av.judges_lapsed.insert((h(&x["question"]), h(&x["judge"])));
    }
    for x in facts["settled_out_of_turn"].as_array().into_iter().flatten() {
        av.settled_out_of_turn.insert(h(x));
    }
    // The termination terms' answers (task 15), as the cMIP gave them.
    for x in facts["termination_answers"].as_array().into_iter().flatten() {
        let a = match x["answer"].as_str() {
            Some("met") => mor_core::agreements::TerminationAnswer::Met,
            Some("not yet met") => mor_core::agreements::TerminationAnswer::NotYetMet,
            other => panic!("a termination answer: {other:?}"),
        };
        av.termination_answers.insert(h(&x["act"]), a);
    }
    // A rail Module's kind and binding, read from its specification (fields
    // 11 and 13), under the specification's hash.
    for x in facts["rail_invalid"].as_array().into_iter().flatten() {
        av.rail_invalid.insert(h(x));
    }
    for x in facts["rail_specifications"].as_array().into_iter().flatten() {
        use mor_core::development::{Known, Spec};
        if let Ok(Spec { rail: Some(r), .. }) = Spec::decode(&b(x), &Known::default()) {
            av.rails.insert(Spec::hash_of(&b(x)), r);
        }
    }
    av
}

/// A route as the vectors write it (Money rules 24 to 28): its verdict, its
/// records first to last, and where it stops or breaks; a stop's open
/// obligation (rule 27); the agreement a failure names (rule 28).
fn route_json(r: &mor_core::agreements::RouteVerdict) -> J {
    use mor_core::agreements::RouteVerdict as V;
    use serde_json::json;
    let hs = |v: &[Hash]| v.iter().map(hex::encode).collect::<Vec<_>>();
    match r {
        V::Valid { hops } => json!({ "route": "valid", "hops": hs(hops) }),
        V::Stopped { hops, at, owed, near } => json!({
            "route": "stopped", "hops": hs(hops), "at": hex::encode(at),
            "owed": { "debtor": hex::encode(owed.debtor), "creditor": hex::encode(owed.creditor), "amount": [hex::encode(owed.amount.unit), owed.amount.value], "agreement": hex::encode(owed.agreement) },
            "near": near.iter().map(|(x, _)| hex::encode(x)).collect::<Vec<_>>(),
        }),
        V::Broken { hops, at, agreement, .. } => json!({ "route": "broken", "hops": hs(hops), "at": hex::encode(at), "agreement": agreement.map(hex::encode) }),
        V::Unknown { at, .. } => json!({ "route": "unknown", "at": hex::encode(at) }),
    }
}

#[path = "common/identity_reads.rs"]
mod identity_reads;

/// Identity's formats (`identity.json`): every act and form read back from the
/// published bytes: the verdict, where an act's fault lies, what the fields
/// read and, within a format, the same bytes produced again.
#[test]
fn identity_format_vectors() {
    use mor_core::act::Act;
    use mor_core::cbor;
    use mor_core::identity::read_act;
    use mor_core::sig;
    use serde_json::json;
    let f = load("identity.json");
    let spec = h(&f["identity"]);
    let (acts, forms) = (f["acts"].as_array().unwrap(), f["forms"].as_array().unwrap());
    for c in acts {
        let act = Act::decode(&b(&c["act"])).unwrap();
        assert_eq!(act.id(), h(&c["id"]), "{}", c["name"]);
        assert_eq!(sig::check_act(&act.signature, &act.id()), Ok(()), "{}", c["name"]);
        let inside = match act.open(None) {
            Ok(i) => i,
            Err(e) => {
                assert_eq!(c["verdict"], "not an act", "{}: {e}", c["name"]);
                continue;
            }
        };
        assert_eq!(c["type"], inside.type_, "{}", c["name"]);
        assert_eq!(read_act(&[0; 32], &inside), None, "an act of another part claims nothing of Identity");
        let got = match read_act(&spec, &inside).unwrap() {
            Ok(x) => {
                assert_eq!(x.to_map().unwrap(), inside.payload, "{}", c["name"]);
                (json!("within its format"), identity_reads::act(&x), J::Null)
            }
            Err(e) => (json!("not an Identity act"), J::Null, identity_reads::at(&e)),
        };
        let want = (c["verdict"].clone(), c["reads"].clone(), c["at"].clone());
        assert_eq!(got, want, "{}", c["name"]);
    }
    for c in forms {
        let v = cbor::decode(&b(&c["bytes"])).unwrap();
        match identity_reads::form(c["form"].as_str().unwrap(), &v) {
            Ok((reads, again)) => {
                assert_eq!((&c["verdict"], &c["reads"]), (&json!("within the form"), &reads), "{}", c["name"]);
                assert_eq!(again, v);
            }
            Err(e) => assert_eq!(c["verdict"], "outside the form", "{}: {e}", c["name"]),
        }
    }
    assert_eq!((acts.len(), forms.len()), (172, 75));
}

/// What an act's own bytes are answered (`identity.json`, `rules`): every answer
/// on each act, as the library gives them alone and as the chain verifier
/// reports them, and the one word the act's standing is then given in.
#[test]
fn identity_rules_vectors() {
    use mor_core::act::Act;
    use mor_core::answers::{Answer, Part, Word};
    use mor_core::chain::{Status, Verifier};
    use mor_core::identity::{read_act, IdentityAct};
    use serde_json::json;
    let f = load("identity.json");
    let (identity, text) = (h(&f["identity"]), h(&f["text"]));
    let cases = f["rules"].as_array().unwrap();
    for c in cases {
        let act = Act::decode(&b(&c["act"])).unwrap();
        let id = act.id();
        assert_eq!(id, h(&c["id"]), "{}", c["name"]);
        let key = c.get("key").map(h);
        let inside = act.open(key.as_ref()).unwrap();
        let want = c["answers"].as_array().unwrap();
        assert_eq!(&identity_reads::answers(&identity, &act, &inside), want, "{}", c["name"]);
        let rotation = match read_act(&identity, &inside) {
            Some(Ok(IdentityAct::Rotation(r))) => Some(r),
            _ => None,
        };
        let end = rotation.and_then(|r| identity_reads::end(&identity, &r));
        assert_eq!(end.as_ref(), c.get("end"), "{}", c["name"]);

        // The chain verifier's record has the same answers, the signature's
        // among the frame's.
        let mut v = Verifier::new(identity).knowing_envelopes_and_text([0; 32], text);
        v.add(Act::decode(&b(&f["genesis"])).unwrap()).unwrap();
        v.add_with_key(act, key.as_ref()).unwrap();
        let r = v.record(&id).unwrap();
        let said = |a: &Answer| {
            let rule = a.word.ground().unwrap().rule.within(Part::Identity);
            json!({ "word": a.word.name(), "rule": rule })
        };
        let refused = |a: &&Answer| matches!(a.word, Word::Invalid(_));
        let mut got: Vec<J> = r.frame().iter().chain(r.identity()).filter(refused).map(said).collect();
        if inside.prev.is_none() && inside.type_ > 1 {
            // The frame's own word on it (§3, Sequences), which the file leaves out.
            assert_eq!(got.remove(0), json!({ "word": "invalid", "rule": "the frame, §3" }));
        }
        assert_eq!(&got, want, "{}", c["name"]);
        assert_eq!(record_agrees(&v, &id) == Status::Invalid, !want.is_empty(), "{}", c["name"]);
    }
    assert_eq!(cases.len(), 86);
}

#[path = "common/money_reads.rs"]
mod money_reads;

/// Money's formats (`money.json`): every act, declaration and form read back
/// from the published bytes: the verdict, where an act's fault lies, what
/// the fields read, and, within a format, the same bytes produced again.
#[test]
fn money_format_vectors() {
    use mor_core::act::Act;
    use mor_core::cbor;
    use mor_core::identity::{read_act, IdentityAct};
    use mor_core::money::{self, Amount, At, NotInForm, NotMoney, Paid, Rail, VaultEntry};
    use serde_json::json;
    let f = load("money.json");
    let spec = h(&f["money"]);
    let at = |e: &NotMoney| match e.at {
        At::Type(_) => json!("type"),
        At::Key => json!("key"),
        At::Field(n) => json!(n),
    };
    // `Ok` with what the bytes read, or `Err` with where the fault lies, the
    // verdict then being `not_within`.
    let same = |c: &J, not_within: &str, got: Result<J, J>| {
        let want = if c["verdict"] == "within its format" {
            Ok(c["reads"].clone())
        } else {
            assert_eq!(c["verdict"], not_within, "{}", c["name"]);
            Err(c["at"].clone())
        };
        assert_eq!(got, want, "{}", c["name"]);
    };

    let mut n = 0;
    for c in f["acts"]["cases"].as_array().unwrap() {
        n += 1;
        let act = Act::decode(&b(&c["act"])).unwrap();
        assert_eq!(act.id(), h(&c["id"]), "{}", c["name"]);
        let inside = match act.open(None) {
            Ok(i) => i,
            Err(e) => {
                assert_eq!(c["verdict"], "not an act", "{}: {e}", c["name"]);
                continue;
            }
        };
        assert_eq!(money::read_act(&[0; 32], &inside), None, "an act of another part claims nothing of Money");
        let got = money::read_act(&spec, &inside).unwrap();
        if let Ok(p) = &got {
            assert_eq!(p.to_map().unwrap(), inside.payload, "{}", c["name"]);
        }
        same(c, "not a Money act", got.as_ref().map(money_reads::payload).map_err(at));
    }
    for c in f["declarations"].as_array().unwrap() {
        n += 1;
        let act = Act::decode(&b(&c["act"])).unwrap();
        assert_eq!(act.id(), h(&c["id"]), "{}", c["name"]);
        let inside = act.open(None).unwrap();
        let Some(Ok(IdentityAct::Genesis(g))) = read_act(&inside.spec, &inside) else { panic!("{}", c["name"]) };
        let d = &g.declarations.unwrap()[0];
        assert_eq!(money::read_declaration(&[0; 32], d), None);
        let got = money::read_declaration(&spec, d).unwrap();
        if let Ok(Some(x)) = &got {
            assert_eq!(&x.to_declaration(&spec).unwrap(), d, "{}", c["name"]);
        }
        if let Err(e) = &got {
            assert_eq!(e.kind, d.kind, "{}", c["name"]);
        }
        same(c, "read as none", got.as_ref().map(|x| x.as_ref().map_or(json!("removes the kind"), money_reads::declared)).map_err(|_| J::Null));
    }
    for c in f["forms"].as_array().unwrap() {
        n += 1;
        let v = cbor::decode(&b(&c["bytes"])).unwrap();
        let got: Result<_, NotInForm> = match c["form"].as_str().unwrap() {
            "amount" => Amount::decode(&v).map(|x| (money_reads::amount(&x), x.to_value())),
            "rail" => Rail::decode(&v).map(|x| (money_reads::rail(&x), x.to_value())),
            "vault-entry" => VaultEntry::decode(&v).map(|x| (money_reads::vault_entry(&x), x.to_value())),
            "paid" => Paid::decode(&v).map(|x| (money_reads::paid(&x), x.to_value())),
            x => panic!("{x}"),
        };
        match got {
            Ok((reads, again)) => {
                assert_eq!((&c["verdict"], &c["reads"]), (&json!("within the form"), &reads), "{}", c["name"]);
                assert_eq!(again, v);
            }
            Err(e) => assert_eq!(c["verdict"], "outside the form", "{}: {e}", c["name"]),
        }
    }
    assert_eq!(n, 165);
}

/// The record of an act against the one word of its status, which it returns
/// (the table at [`mor_core::chain::Verifier::record`]). `status` stops at the
/// first check that fails; the record asks each apart, so it can hold more, and
/// never less.
fn record_agrees(v: &mor_core::chain::Verifier, id: &Hash) -> mor_core::chain::Status {
    use mor_core::answers::{Answer, Part, Word};
    use mor_core::chain::Status;
    let (status, r) = (v.status(id), v.record(id).unwrap());
    let refuses = |a: &Answer| matches!(a.word, Word::Invalid(_) | Word::NotAnAct(_) | Word::NotAnActOfThatLayer(_));
    let word = r.identity().first().map(|a| a.word.name());
    // One answer of Identity's, or one for each rule the act's own bytes fail.
    assert!(r.identity().len() < 2 || r.identity().iter().all(refuses), "{r:?}");
    match status {
        Status::Invalid => assert!(r.answers().any(refuses), "{r:?}"),
        Status::Unknown => assert!(r.answers().any(Answer::is_unchecked), "{r:?}"),
        Status::NotValid => assert!(r.own().iter().any(|a| matches!(a.word, Word::NotValid(_))), "{r:?}"),
        // Every check passes but Identity's, whose word it is.
        s => {
            let want = match s {
                Status::Valid => "valid",
                Status::Pending | Status::Scoped => "unchecked",
                _ => "not valid",
            };
            assert_eq!(word, Some(want), "{r:?}");
            assert!(r.frame().is_empty() && !r.answers().any(refuses), "{r:?}");
        }
    }
    // Money's answers stand in Money's place, and nothing beside them.
    if r.of() == Some(Part::Money.into()) {
        let money = v.money(id).unwrap();
        assert_eq!(r.own().len() + r.above().len(), money.len());
        assert!(r.own().iter().chain(r.above()).all(|a| money.contains(a)), "{r:?}");
    }
    status
}

/// The rules of Money an act's own bytes decide (`money.json`, `rules`):
/// every answer on each act, as the library gives it alone and as the chain
/// verifier reports it, and the one word the act's standing is then given in.
#[test]
fn money_rules_vectors() {
    use money_reads::Beside;
    use mor_core::act::Act;
    use mor_core::answers::{Answer, Names};
    use mor_core::chain::{Status, Verifier};
    use mor_core::money::rules;
    use serde_json::json;
    let f = load("money.json");
    let r = &f["rules"];
    let (money, text) = (h(&f["money"]), h(&r["text"]));
    let names = Names { money: Some(money), text: Some(text), ..Names::default() };
    let act = |x: &J| {
        let a = Act::decode(&b(&x["act"])).unwrap();
        assert_eq!(a.id(), h(&x["id"]), "{}", x["name"]);
        (a, x.get("key").map(h))
    };
    let written = |answers: &[Answer]| -> J { answers.iter().map(money_reads::answer).collect() };
    let cases = r["cases"].as_array().unwrap();
    for c in cases {
        let (a, key) = act(c);
        let mut v = Verifier::new(h(&f["identity"])).knowing_money(money, text);
        for g in r["geneses"].as_array().unwrap() {
            v.add(Act::decode(&b(g)).unwrap()).unwrap();
        }
        // The one act held beside it, opened or not.
        let beside = c.get("holds").map_or(Beside(None), |x| {
            let (t, key) = act(r["beside"].as_array().unwrap().iter().find(|t| t["id"] == x["id"]).unwrap());
            let key = key.filter(|_| x["opened"] == true);
            assert_eq!(v.add_with_key(t.clone(), key.as_ref()).is_ok(), x["opened"] == true, "{}", c["name"]);
            Beside::open(t, key.as_ref())
        });
        let inside = a.open(key.as_ref()).unwrap();
        let got = rules::check(&names, &a.outside, &inside, &beside).unwrap();
        assert_eq!(written(&got), c["answers"], "{}", c["name"]);

        // The chain verifier holds an act only once it has opened it, so one
        // held and not opened is to it one not held: the same word, under
        // the frame's §4 in place of Money's §3.
        let id = v.add_with_key(a, key.as_ref()).unwrap();
        let mut want = c["answers"].clone();
        for x in want.as_array_mut().unwrap() {
            if x["rule"] == "§3" {
                x["rule"] = json!("the frame, §4");
            }
        }
        assert_eq!(written(&v.money(&id).unwrap()), want, "{}", c["name"]);
        let says = |w: &str| got.iter().any(|x| x.word.name() == w);
        let status = if says("invalid") {
            Status::Invalid
        } else if says("not valid") {
            Status::NotValid
        } else if says("unchecked") {
            Status::Unknown
        } else {
            Status::Valid
        };
        assert_eq!(record_agrees(&v, &id), status, "{}", c["name"]);
    }
    assert_eq!(cases.len(), 33);
}
