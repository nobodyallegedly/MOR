//! A small world of test identities for the identity-chain tests: keys
//! derived from names, acts built and signed, and every SLH-DSA signature
//! checked by the second implementation as it enters the verifier.

#![allow(dead_code)]

use mor_core::act::{self, Act, Addressing, Inside, Object, Signature};
use mor_core::cbor::Value;
use mor_core::chain::Verifier;
use mor_core::hash::{sha256, Hash, ZERO_HASH};
use mor_core::identity::older::{ChainSignature, Genesis, Payload, Rotation, Successor};
use mor_core::identity::{
    Absence, Audit, ChainKeyCommit, Declaration, Endorsement, Home, HomeRule, KeptTip, LogSummary,
    Objection, Receipt, SigningKey,
};
use mor_core::merkle;
use mor_core::mmr::Mmr;
use mor_core::sig::{self, SchnorrKey, SlhKey, Verdict, SLH_CONTEXT};
use slh_dsa::Sha2_128s;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// The Identity MIR's spec hash in these tests. The real one is fixed at the freeze.
pub fn identity_spec() -> Hash {
    sha256(b"IDENTITY, test value until the freeze")
}

/// The Money and Agreements MIRs' spec hashes in these tests: the act types
/// that may carry acknowledgements beside Identity's (F110).
pub fn money_spec() -> Hash {
    sha256(b"FINANCE, test value until the freeze")
}
pub fn agreements_spec() -> Hash {
    sha256(b"LAW, test value until the freeze")
}

/// The Envelopes and Text MIRs' spec hashes in these tests, which every
/// client holds: their acts are decoded strictly (F295, F296).
pub fn envelopes_spec() -> Hash {
    sha256(b"ENVELOPE, test value until the freeze")
}
pub fn text_spec() -> Hash {
    sha256(b"TEXT, test value until the freeze")
}

/// The second implementation's verdict on an SLH-DSA signature.
pub fn second_opinion(s: &Signature, msg: &[u8]) -> bool {
    assert_eq!(s.scheme, sig::SLH_128S, "not SLH-DSA");
    let (Ok(vk), Ok(sg)) = (
        slh_dsa::VerifyingKey::<Sha2_128s>::try_from(&s.key[..]),
        slh_dsa::Signature::<Sha2_128s>::try_from(&s.sig[..]),
    ) else {
        return false;
    };
    vk.try_verify_with_context(msg, SLH_CONTEXT, &sg).is_ok()
}

/// One identity as its owner (or a thief holding its keys) sees it.
#[derive(Clone)]
pub struct Person {
    pub name: String,
    pub id: Hash,
    /// Generation of the current keys: 0 at genesis, +1 per rotation made.
    pub gen: u32,
    pub sign: SchnorrKey,
    /// The chain key committed by the current chain act, to reveal next.
    pub chain_key: SlhKey,
    /// The identity-chain act that bound the current signing key.
    pub binding: Hash,
    /// Its position in the identity chain.
    pub position: u64,
    /// The latest act of its identity chain: the binding, or a chain
    /// signature made since (F132).
    pub tip: Hash,
    /// The everyday sequence, as act ids.
    pub seq: Vec<Hash>,
    /// As a home operator: the receipts signed, in log order.
    pub log: Vec<Hash>,
    pub last_summary: Option<Hash>,
    /// For a member's device acting for a collective (Agreements rule 58):
    /// the collective's chain, and the acts every everyday act it signs
    /// cites there (the decision it acts under, the heads it joins), unless
    /// the act already names that chain.
    pub cite: Option<(Hash, Vec<Hash>)>,
    /// An identity whose genesis declares no signing key (a collective,
    /// Identity rule 1): its rotations install none and keep no tip, and it
    /// signs no everyday act.
    pub keyless: bool,
}

impl Person {
    /// A device of this member acting for the collective `col`, citing
    /// `decisions` on its chain (Agreements rule 58): its own key, a
    /// sequence of its own.
    pub fn acting_for(&self, col: Hash, decisions: Vec<Hash>) -> Person {
        let mut d = self.clone();
        d.seq = vec![];
        d.last_summary = None;
        d.cite = Some((col, decisions));
        d
    }
}

/// The objects of an everyday act, with the collective's chain cited where
/// its signer is a collective's device (F127).
fn cited(p: &Person, spec: &Hash, type_: u64, objects: Option<Vec<Object>>) -> Option<Vec<Object>> {
    let Some((chain, ds)) = &p.cite else { return objects };
    // Identity's own everyday acts (a witness act...) carry no objects:
    // they are on neither of a collective's chains.
    let _ = type_;
    if spec == &identity_spec() {
        return objects;
    }
    if objects.iter().flatten().any(|o| &o.chain == chain) {
        return objects;
    }
    let mut o = objects.unwrap_or_default();
    o.extend(ds.iter().map(|d| Object { chain: *chain, predecessor: *d }));
    Some(o)
}

pub fn schnorr(name: &str, gen: u32) -> SchnorrKey {
    SchnorrKey::from_secret(&sha256(format!("{name}/sign/{gen}").as_bytes())).unwrap()
}

/// `make(key)`, made once for the whole run: signing with a chain key takes a
/// quarter of a second, and the same names give every world the same keys and
/// acts. Two tests asking at once may both make it, and make the same.
fn once<K: Ord + Clone, V: Clone>(made: &Mutex<BTreeMap<K, V>>, key: K, make: impl FnOnce(&K) -> V) -> V {
    if let Some(v) = made.lock().unwrap().get(&key) {
        return v.clone();
    }
    let v = make(&key);
    made.lock().unwrap().insert(key, v.clone());
    v
}

/// The chain key of `name`'s generation `gen`.
pub fn slh(name: &str, gen: u32) -> SlhKey {
    static MADE: Mutex<BTreeMap<String, SlhKey>> = Mutex::new(BTreeMap::new());
    once(&MADE, format!("{name}/safety/{gen}"), |label| {
        let h = sha256(label.as_bytes());
        let g = sha256(&h);
        SlhKey::from_seeds(
            h[..16].try_into().unwrap(),
            h[16..].try_into().unwrap(),
            g[..16].try_into().unwrap(),
        )
    })
}

/// The deterministic signature of a chain key over an act id.
pub fn slh_sign(k: &SlhKey, id: &Hash) -> Signature {
    static MADE: Mutex<BTreeMap<([u8; 32], Hash), Signature>> = Mutex::new(BTreeMap::new());
    once(&MADE, (k.public(), *id), |_| k.sign(id, None))
}

pub fn signing_key(k: &SchnorrKey) -> SigningKey {
    SigningKey {
        scheme: sig::SCHNORR,
        key: k.public().to_vec(),
    }
}

pub fn commit(k: &SlhKey) -> ChainKeyCommit {
    ChainKeyCommit {
        scheme: sig::SLH_128S,
        commit: k.commitment(),
    }
}

pub fn home(op: &Person) -> Home {
    Home {
        operator: Some(op.id),
        hint: format!("https://{}.example", op.name),
    }
}

pub fn own_home() -> Home {
    Home {
        operator: None,
        hint: "https://self.example".into(),
    }
}

/// What a rotation changes, besides the keys (which always roll forward).
#[derive(Clone, Default)]
pub struct Rot {
    /// Kept tips; `None` keeps the tip of the person's sequence, if any.
    pub kept: Option<Vec<KeptTip>>,
    pub disowned: Option<Vec<Hash>>,
    pub homes: Option<Vec<Home>>,
    pub rule: Option<Option<HomeRule>>,
    pub declarations: Option<Vec<Declaration>>,
    pub successor: Option<Option<Successor>>,
    pub audit: Option<Option<Audit>>,
    pub homeless: bool,
    pub closure: bool,
    /// A different signing key than the next generation's (a thief's rival).
    pub signing_key: Option<SchnorrKey>,
    /// Install a signing key of another scheme.
    pub raw_signing_key: Option<SigningKey>,
}

pub struct World {
    pub v: Verifier,
    counter: u64,
    /// Every act held, in the order it was added, with the content key a
    /// recipient opens it with: so a history can be replayed into a fresh
    /// verifier in another order (the Agreements invariants).
    pub log: Vec<(Act, Option<mor_core::lock::ContentKey>)>,
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

/// A content key and nonce for one act, derived from its inside and who
/// signs it (test data, labelled so): a new key for every object (Envelopes
/// rule 9), the same act always locked alike.
pub fn content_key_for(inside: &Inside, signer: Option<Hash>, binding: Option<Hash>) -> ([u8; 32], [u8; 24]) {
    let enc = [inside.encode(), signer.map(|x| x.to_vec()).unwrap_or_default(), binding.map(|x| x.to_vec()).unwrap_or_default()].concat();
    let key = sha256(&[&b"mor test data: content key of the act whose inside is "[..], &enc].concat());
    let nonce = sha256(&[&b"mor test data: nonce of the act whose inside is "[..], &enc].concat());
    (key, nonce[..24].try_into().unwrap())
}

impl World {
    pub fn new() -> Self {
        World {
            v: Verifier::with_mirs(identity_spec(), money_spec(), agreements_spec()).knowing_envelopes_and_text(envelopes_spec(), text_spec()),
            counter: 0,
            log: vec![],
        }
    }

    fn fresh(&mut self) -> ([u8; 32], [u8; 24], [u8; 16]) {
        self.counter += 1;
        let h = sha256(&self.counter.to_be_bytes());
        let g = sha256(&h);
        (h, g[..24].try_into().unwrap(), g[..16].try_into().unwrap())
    }

    /// Hold an act. Every SLH-DSA signature is checked by both implementations.
    pub fn add(&mut self, a: &Act) -> Hash {
        if a.signature.scheme == sig::SLH_128S {
            let ours = sig::verify(&a.signature, &a.id()) == Verdict::Valid;
            assert_eq!(
                ours,
                second_opinion(&a.signature, &a.id()),
                "the two SLH-DSA implementations disagree"
            );
        }
        self.log.push((a.clone(), None));
        self.v.add(a.clone()).unwrap()
    }

    fn inside(&mut self, type_: u64, payload: &Payload) -> Inside {
        let salt = self.fresh().2;
        Inside {
            spec: identity_spec(),
            type_,
            prev: None,
            objects: None,
            payload: payload.to_map(),
            position: None,
            summary: None,
            acks: None,
            refs: None,
            hint: None,
            salt,
            for_: None,
        }
    }

    fn seal(
        &mut self,
        inside: &Inside,
        signer: Option<Hash>,
        binding: Option<Hash>,
        sign: impl FnOnce(&Hash) -> Signature,
    ) -> Act {
        let (key, nonce) = content_key_for(inside, signer, binding);
        act::make(
            inside,
            &key,
            &nonce,
            &Addressing {
                signer,
                binding,
                public: true,
                to: None,
            },
            sign,
        )
    }

    /// A new identity. Its genesis is held.
    pub fn genesis(
        &mut self,
        name: &str,
        homes: Vec<Home>,
        rule: Option<HomeRule>,
        audit: Option<Audit>,
    ) -> Person {
        self.genesis_with(name, homes, rule, audit, None)
    }

    pub fn genesis_with(
        &mut self,
        name: &str,
        homes: Vec<Home>,
        rule: Option<HomeRule>,
        audit: Option<Audit>,
        declarations: Option<Vec<Declaration>>,
    ) -> Person {
        let sign = schnorr(name, 0);
        let chain_key = slh(name, 0);
        // A collective's genesis (Identity rule 1): it declares its founding
        // agreement in place of a signing key, and is signed by a chain key
        // revealed in its signature, committing the next.
        let keyless = declarations.iter().flatten().any(|d| d.spec == agreements_spec() && d.kind == 0 && d.value.is_some());
        let g = Payload::Genesis(Genesis {
            signing_key: (!keyless).then(|| signing_key(&sign)),
            chain_key: commit(&chain_key),
            homes,
            rule,
            declarations,
            audit,
        });
        let inside = self.inside(0, &g);
        let a = if keyless {
            let first = slh(&format!("{name}/genesis"), 0);
            self.seal(&inside, None, None, |id| slh_sign(&first, id))
        } else {
            self.seal(&inside, None, None, |id| sign.sign(id, &[0; 32]))
        };
        let id = self.add(&a);
        Person {
            name: name.into(),
            id,
            gen: 0,
            sign,
            chain_key,
            binding: id,
            position: 0,
            tip: id,
            seq: vec![],
            log: vec![],
            last_summary: None,
            cite: None,
            keyless,
        }
    }

    /// A self-hosted identity, for operators and auditors.
    pub fn operator(&mut self, name: &str) -> Person {
        self.genesis(name, vec![own_home()], None, None)
    }

    /// A rotation of `p`, signed with the chain key its current chain act
    /// committed. Not held yet. Returns the act and the person as it would
    /// be if this rotation counts.
    pub fn rotation(&mut self, p: &Person, r: Rot) -> (Act, Person) {
        let gen = p.gen + 1;
        let next_sign = r
            .signing_key
            .clone()
            .unwrap_or_else(|| schnorr(&p.name, gen));
        let next_chain_key = slh(&p.name, gen);
        let kept = r.kept.clone().unwrap_or_else(|| {
            p.seq
                .last()
                .map(|t| {
                    vec![KeptTip {
                        act: *t,
                        position: p.seq.len() as u64,
                        summary: Mmr::from_ids(&p.seq).root(),
                    }]
                })
                .unwrap_or_default()
        });
        // A collective's rotation installs no signing key and keeps no tip
        // (rotation check 4).
        let kept = if p.keyless { vec![] } else { kept };
        let payload = Payload::Rotation(Rotation {
            prev: p.tip,
            position: p.position + 1,
            signing_key: (!p.keyless).then(|| r.raw_signing_key.clone().unwrap_or_else(|| signing_key(&next_sign))),
            chain_key: commit(&next_chain_key),
            kept,
            disowned: r.disowned,
            homes: r.homes,
            rule: r.rule,
            declarations: r.declarations,
            successor: r.successor,
            audit: r.audit,
            homeless: r.homeless,
            closure: r.closure,
        });
        let inside = self.inside(1, &payload);
        let a = self.seal(&inside, Some(p.id), None, |id| slh_sign(&p.chain_key, id));
        let mut q = p.clone();
        q.gen = gen;
        q.sign = next_sign;
        q.chain_key = next_chain_key;
        q.binding = a.id();
        q.tip = a.id();
        q.position += 1;
        (a, q)
    }

    /// A chain signature of `p` on `signs` (Identity type 16, F132), signed
    /// with the chain key its latest chain act committed, committing the
    /// next one. Held. Returns the act and the person as it is once the
    /// signature counts: same signing key and binding, a new chain key.
    pub fn chain_sign(&mut self, p: &Person, signs: Hash) -> (Hash, Person) {
        let next_chain_key = slh(&format!("{}/chain/{}", p.name, p.position + 1), p.gen);
        let payload = Payload::ChainSignature(ChainSignature {
            prev: p.tip,
            position: p.position + 1,
            chain_key: commit(&next_chain_key),
            signs,
        });
        let inside = self.inside(16, &payload);
        let a = self.seal(&inside, Some(p.id), None, |id| slh_sign(&p.chain_key, id));
        let id = self.add(&a);
        let mut q = p.clone();
        q.chain_key = next_chain_key;
        q.tip = id;
        q.position += 1;
        (id, q)
    }

    /// Rotate and hold the rotation.
    pub fn rotate(&mut self, p: &Person, r: Rot) -> (Hash, Person) {
        let (a, q) = self.rotation(p, r);
        (self.add(&a), q)
    }

    /// An everyday act of `p`, next in its sequence. Not held yet.
    #[allow(clippy::too_many_arguments)]
    pub fn everyday_act(
        &mut self,
        p: &mut Person,
        spec: Hash,
        type_: u64,
        payload: Vec<(Value, Value)>,
        objects: Option<Vec<Object>>,
        acks: Option<Vec<Hash>>,
    ) -> Act {
        self.everyday_act_refs(p, spec, type_, payload, objects, acks, None)
    }

    /// An everyday act of `p` naming other acts in `refs` (an act under a
    /// grant names the grant). Not held yet.
    #[allow(clippy::too_many_arguments)]
    pub fn everyday_act_refs(
        &mut self,
        p: &mut Person,
        spec: Hash,
        type_: u64,
        payload: Vec<(Value, Value)>,
        objects: Option<Vec<Object>>,
        acks: Option<Vec<Hash>>,
        refs: Option<Vec<act::Ref>>,
    ) -> Act {
        let salt = self.fresh().2;
        let objects = cited(p, &spec, type_, objects);
        let inside = Inside {
            spec,
            type_,
            prev: Some(p.seq.last().map(|x| vec![*x]).unwrap_or_default()),
            objects,
            payload,
            position: Some(p.seq.len() as u64 + 1),
            summary: Some(if p.seq.is_empty() {
                ZERO_HASH
            } else {
                Mmr::from_ids(&p.seq).root()
            }),
            acks,
            refs,
            hint: None,
            salt,
            for_: None,
        };
        let sign = p.sign.clone();
        let a = self.seal(&inside, Some(p.id), Some(p.binding), |id| {
            sign.sign(id, &[0; 32])
        });
        p.seq.push(a.id());
        a
    }

    /// An everyday act of `p`, private, addressed to `to` (Envelopes): held
    /// with its content key, as a recipient holds it.
    #[allow(clippy::too_many_arguments)]
    pub fn private_act(
        &mut self,
        p: &mut Person,
        spec: Hash,
        type_: u64,
        payload: Vec<(Value, Value)>,
        objects: Option<Vec<Object>>,
        to: Vec<Hash>,
    ) -> Hash {
        self.private_act_refs(p, spec, type_, payload, objects, to, None)
    }

    /// [`Self::private_act`], naming other acts in `refs`.
    #[allow(clippy::too_many_arguments)]
    pub fn private_act_refs(
        &mut self,
        p: &mut Person,
        spec: Hash,
        type_: u64,
        payload: Vec<(Value, Value)>,
        objects: Option<Vec<Object>>,
        to: Vec<Hash>,
        refs: Option<Vec<act::Ref>>,
    ) -> Hash {
        let salt = self.fresh().2;
        let objects = cited(p, &spec, type_, objects);
        let inside = Inside {
            spec,
            type_,
            prev: Some(p.seq.last().map(|x| vec![*x]).unwrap_or_default()),
            objects,
            payload,
            position: Some(p.seq.len() as u64 + 1),
            summary: Some(if p.seq.is_empty() {
                ZERO_HASH
            } else {
                Mmr::from_ids(&p.seq).root()
            }),
            acks: None,
            refs,
            hint: None,
            salt,
            for_: None,
        };
        let (key, nonce) = content_key_for(&inside, Some(p.id), Some(p.binding));
        let sign = p.sign.clone();
        let a = act::make(
            &inside,
            &key,
            &nonce,
            &Addressing {
                signer: Some(p.id),
                binding: Some(p.binding),
                public: false,
                to: Some(to),
            },
            |id| sign.sign(id, &[0; 32]),
        );
        p.seq.push(a.id());
        self.log.push((a.clone(), Some(key)));
        self.v.add_with_key(a, Some(&key)).unwrap()
    }

    /// An Identity everyday act, held.
    pub fn act(&mut self, p: &mut Person, payload: Payload, objects: Option<Vec<Object>>) -> Hash {
        let a = self.everyday_act(
            p,
            identity_spec(),
            payload.type_(),
            payload.to_map(),
            objects,
            None,
        );
        self.add(&a)
    }

    /// A post (an act of some other specification), held.
    pub fn post(&mut self, p: &mut Person, text: &str) -> Hash {
        let a = self.everyday_act(
            p,
            sha256(b"a text specification"),
            0,
            vec![(Value::Uint(0), Value::Text(text.into()))],
            None,
            None,
        );
        self.add(&a)
    }

    /// A witness act acknowledging `acked` (Identity type 15, F110), held:
    /// the one way to acknowledge a post or a message.
    pub fn ack(&mut self, p: &mut Person, acked: Hash) -> Hash {
        let a = self.everyday_act(
            p,
            identity_spec(),
            mor_core::identity::types::WITNESS,
            vec![],
            None,
            Some(vec![acked]),
        );
        self.add(&a)
    }

    /// A post-like act of another specification carrying `acks`, as a
    /// reaction module might make it: invalid since F110. Held.
    pub fn like(&mut self, p: &mut Person, spec: Hash, acked: Hash) -> Hash {
        let a = self.everyday_act(p, spec, 0, vec![], None, Some(vec![acked]));
        self.add(&a)
    }

    /// A receipt by operator `op` for an identity-chain act, held.
    pub fn receipt(&mut self, op: &mut Person, identity: &Hash, act: &Hash, position: u64) -> Hash {
        let r = Payload::Receipt(Receipt {
            identity: *identity,
            act: *act,
            position,
            log_position: op.log.len() as u64,
        });
        let id = self.act(op, r, None);
        op.log.push(id);
        id
    }

    /// A log summary over the operator's whole log, held, with an
    /// inclusion proof for every receipt in it.
    pub fn log_summary(&mut self, op: &mut Person) -> Hash {
        let log = op.log.clone();
        let s = Payload::LogSummary(LogSummary {
            size: log.len() as u64,
            root: merkle::root(&log),
            prev: op.last_summary,
        });
        let sid = self.act(op, s, None);
        op.last_summary = Some(sid);
        for i in 0..log.len() {
            self.v
                .add_inclusion_proof(sid, i as u64, merkle::inclusion_proof(&log, i));
        }
        sid
    }

    /// A cosignature of a log summary by an auditor, held.
    pub fn cosign(&mut self, auditor: &mut Person, summary: &Hash, operator: &Hash) -> Hash {
        let objects = vec![Object {
            chain: *operator,
            predecessor: *summary,
        }];
        self.act(auditor, Payload::Cosignature, Some(objects))
    }

    fn naming(identity: &Hash, rotation: &Hash) -> Option<Vec<Object>> {
        Some(vec![Object {
            chain: *identity,
            predecessor: *rotation,
        }])
    }

    /// An objection by an old home's operator to a homeless rotation, held.
    pub fn object(&mut self, op: &mut Person, identity: &Hash, rotation: &Hash) -> Hash {
        let p = Payload::Objection(Objection {
            identity: *identity,
        });
        self.act(op, p, Self::naming(identity, rotation))
    }

    /// An auditor's absence statement, held.
    pub fn absent(
        &mut self,
        auditor: &mut Person,
        operator: &Hash,
        identity: &Hash,
        rotation: &Hash,
    ) -> Hash {
        let p = Payload::Absence(Absence {
            operator: *operator,
            last_summary: None,
        });
        self.act(auditor, p, Self::naming(identity, rotation))
    }

    /// An escape endorsement by the owner, with the signing key bound just
    /// before the homeless rotation, held.
    pub fn endorse(
        &mut self,
        owner: &mut Person,
        rotation: &Hash,
        abandoned: Option<Vec<Hash>>,
    ) -> Hash {
        let p = Payload::Endorsement(Endorsement { abandoned });
        let id = owner.id;
        self.act(owner, p, Self::naming(&id, rotation))
    }
}

/// A publication's payload in its format (Envelopes draft 10, "Publication
/// (type 0)"; F295): the fields given, and every required field the
/// fixture leaves out filled with a test value (0, the media type; 1, the
/// work hash; 2, the locked bytes' hash; 3, the size; 4, the nonce). A
/// publication outside its format is invalid where Envelopes is
/// implemented, so the fixtures write it whole.
pub fn publication(mut fields: Vec<(Value, Value)>) -> Vec<(Value, Value)> {
    let has = |f: &Vec<(Value, Value)>, k: u64| f.iter().any(|(x, _)| *x == Value::Uint(k));
    let defaults = [
        (0, Value::Bytes(sha256(b"a media type, test value").to_vec())),
        (1, Value::Bytes(sha256(b"a work, test value").to_vec())),
        (2, Value::Bytes(sha256(b"locked bytes, test value").to_vec())),
        (3, Value::Uint(0)),
        (4, Value::Bytes(vec![0; 24])),
    ];
    for (k, v) in defaults {
        if !has(&fields, k) {
            fields.push((Value::Uint(k), v));
        }
    }
    fields.sort_by(|a, b| mor_core::cbor::encode(&a.0).cmp(&mor_core::cbor::encode(&b.0)));
    fields
}

/// The stand-in rails these tests use answer that a proof is its own
/// payment. What "the same payment" is, each rail Module says, and a
/// verifier is handed that answer, never reading it from the proofs' bytes
/// (Money rule 12; F380): this states the stand-in rails' answer for every
/// receipt and claim `v`'s verifier holds, beside any answer already stated.
pub fn stand_in_payments(mut v: mor_core::agreements::AgreementsView<'_>) -> mor_core::agreements::AgreementsView<'_> {
    use mor_core::agreements::old_money::Payload;
    let money = v.mirs.money;
    for h in v.v.held_acts() {
        if h.inside.spec != money {
            continue;
        }
        let proof = match Payload::decode(h.inside.type_, &h.inside.payload) {
            Ok(Payload::Receipt(r)) => r.proof,
            Ok(Payload::Claim(c)) => c.proof,
            _ => continue,
        };
        if !proof.is_empty() {
            v.payments.entry(proof.clone()).or_insert(proof);
        }
    }
    v
}

/// The stand-in rails' verification answer, valid, for every receipt and
/// claim `v`'s verifier holds that has no answer stated (Money rules 8 and
/// 10): a record counts toward a purchase or a sale only with a valid
/// answer, and one pending or not held leaves it unknown (Agreements rule
/// 12). Where it was paid is not said: these tests read no debt by it.
pub fn stand_in_answers(mut v: mor_core::agreements::AgreementsView<'_>) -> mor_core::agreements::AgreementsView<'_> {
    use mor_core::agreements::old_money::{PaidAt, Payload};
    let money = v.mirs.money;
    let ids: Vec<Hash> = v
        .v
        .held_acts()
        .filter(|h| h.inside.spec == money && matches!(Payload::decode(h.inside.type_, &h.inside.payload), Ok(Payload::Receipt(_)) | Ok(Payload::Claim(_))))
        .map(|h| h.id)
        .collect();
    for id in ids {
        if !v.rail_invalid.contains(&id) && !v.rail_pending.contains(&id) {
            v.rail_valid.entry(id).or_insert(PaidAt::Flow(sha256(b"the stand-in rail's answer: paid, where not said")));
        }
    }
    v
}

/// A lone seller's publication (Agreements type 6, rule 11): `seller` sells
/// `sold`, with its words, naming no ownership agreement and no partner, and
/// is its own split service, under a test split cMIP. Held; its id.
pub fn lone_publication(w: &mut World, seller: &mut Person, mirs: &mor_core::agreements::Mirs, sold: Vec<mor_core::agreements::Sold>, words: Option<&str>) -> Hash {
    let p = mor_core::agreements::Publication {
        sold: Some(sold),
        owners: None,
        partners: vec![],
        service: seller.id,
        plan: test_plan(),
        words: words.map(String::from),
        time: None,
        until: None,
        refund: None,
        cmips: vec![],
        designated: None,
        backups: vec![],
        failed: None,
    };
    let a = w.everyday_act(seller, mirs.agreements, mor_core::agreements::types::PUBLICATION, p.to_map(), None, None);
    w.add(&a)
}

/// A split plan with no share off the top, under a test split cMIP.
pub fn test_plan() -> mor_core::agreements::SplitPlan {
    mor_core::agreements::SplitPlan {
        shares: vec![],
        cmip: sha256(b"mor test data: a split cMIP"),
        unfilled: mor_core::agreements::Unfilled::Stakes,
        top: vec![],
        service_bears_rail_fees: false,
        max_rail_fee: None,
        params: None,
        metrics: vec![],
        fees: vec![],
    }
}

/// Every layer's rule (terms field 19, Agreements rule 60) the same.
pub fn layers_all(rule: mor_core::agreements::Rule) -> Vec<(u64, mor_core::agreements::Rule)> {
    (1..=5).map(|l| (l, rule.clone())).collect()
}

/// A first price tag (Money type 5) signed by `signer`, pricing the
/// publication `first` (or, with `bake`, a bare bake) at `price` of `unit`,
/// payable to `payee`. Held; its id.
pub fn price_tag(w: &mut World, signer: &mut Person, money: Hash, priced: mor_core::agreements::old_money::Priced, price: u64, unit: Hash, payee: Hash) -> Hash {
    let t = mor_core::agreements::old_money::Payload::PriceTag(mor_core::agreements::old_money::PriceTag {
        priced,
        version: 1,
        previous: None,
        price: Some(mor_core::agreements::old_money::Amount { unit, value: price }),
        payee,
    });
    let a = w.everyday_act(signer, money, mor_core::agreements::old_money::types::PRICE_TAG, t.to_map(), None, None);
    w.add(&a)
}

/// A deal's terms between `parties` with `text`, every party signing and
/// changing it, naming one payment cMIP, and nothing else: the base other
/// terms are written from.
pub fn deal_terms(parties: &[Hash], text: &str) -> mor_core::agreements::Terms {
    use mor_core::agreements::{Field4, Rule, Terms};
    Terms {
        parties: parties.to_vec(),
        text: text.into(),
        cmips: vec![(6, sha256(b"a payment cMIP"))],
        keepers: None,
        field4: Field4::Rule(Rule::All),
        clone: Rule::All,
        time: None,
        abandonment: None,
        parent: None,
        grammar: None,
        arbitrators: None,
        extensions: None,
        succession: None,
        constitutional: None,
        layers: None,
        areas: None,
        area_words: None,
        chain: None,
        departed: None,
        stakes: None,
        target: None,
        forked_from: None,
        release_rule: None,
        settles: None,
        fork_judge: None,
        plan: None,
        fees: None,
        refund: None,
        holders_rules: None,
        transfers_counted: None,
        issues_under: None,
        control: None,
        termination: None,
        terminates: None,
    }
}

/// A work's ownership agreement (rule 8): a deal among `holders`' identities
/// targeting the claim `claim`, its one stake their shares.
pub fn ownership_terms(claim: Hash, holders: &[(Hash, u64)], text: &str) -> mor_core::agreements::Terms {
    use mor_core::agreements::{Stake, Target, Who};
    let parties: Vec<Hash> = holders.iter().map(|(h, _)| *h).collect();
    let mut t = deal_terms(&parties, text);
    t.target = Some(Target::Claim(claim));
    t.stakes = Some(vec![Stake { object: Who::Id(claim), holders: holders.iter().map(|(h, n)| (Who::Id(*h), *n)).collect() }]);
    t
}

/// A claim (Agreements type 3) of `work` by `p` alone, public. Held; its id.
pub fn claim_alone(w: &mut World, p: &mut Person, mirs: &mor_core::agreements::Mirs, work: Hash) -> Hash {
    let c = mor_core::agreements::WorkClaim { work, creators: vec![p.id], commitment: None };
    let a = w.everyday_act(p, mirs.agreements, mor_core::agreements::types::CLAIM, c.to_map(), None, None);
    w.add(&a)
}
