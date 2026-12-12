//! # mor-wasm
//!
//! The core library for the TypeScript clients, through WebAssembly
//! (build brief, component 3: "TypeScript, with the core via WebAssembly").
//! Everything that makes or judges an act is the core library's own code:
//! the clients never re-implement CBOR, hashes, signatures, the identity
//! checks or X-Wing. They only fetch, store and show.
//!
//! Conventions across the boundary: hashes (act ids, identity hashes, spec
//! hashes) are lowercase hex strings, as in the relay transport's URLs;
//! everything larger (acts, keys, containers) is a `Uint8Array`. Errors are
//! thrown as plain-text strings.
//!
//! Unlike the core library, these bindings draw fresh randomness (keys,
//! salts, nonces, content keys) from the platform (`crypto.getRandomValues`),
//! except where the caller passes it, which the tests do so that a second
//! X-Wing implementation can re-make every key exchange.

use mor_core::act::{self, Act, Addressing, Inside, Object, Ref, Scheme};
use mor_core::cbor::{self, Value};
use mor_core::chain::{self, How, Status, Stop};
use mor_core::envelopes::{
    self, DecKey, EncKey, EncryptionKey, KeyDelivery, Recipient, Route, Routes, SealRandom, Sealed,
    Version,
};
use mor_core::hash::Hash;
use mor_core::identity::{
    self, Genesis, Home, HomeRule, KeptTip, Payload, Rotation, ChainKeyCommit, SigningKey,
};
use mor_core::money;
use mor_core::agreements;
use mor_core::mmr;
use mor_core::sig::{self, SchnorrKey, SlhKey};
use mor_core::xwing;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

type R<T> = Result<T, JsError>;

mod agreements_new_js;
mod agreements_new_grammar_js;
mod money_js;
mod publication_js;
mod tip_js;

fn err(s: impl std::fmt::Display) -> JsError {
    JsError::new(&s.to_string())
}

// ---------------------------------------------------------------- helpers

fn random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::getrandom(&mut b).expect("crypto.getRandomValues");
    b
}

fn hx(h: &Hash) -> String {
    hex::encode(h)
}

fn unhex(s: &str) -> R<Hash> {
    let v = hex::decode(s).map_err(|_| err(format!("not a hex hash: {s}")))?;
    v.try_into()
        .map_err(|_| err(format!("a hash is 32 bytes: {s}")))
}

fn arr<const N: usize>(b: &[u8], what: &str) -> R<[u8; N]> {
    b.try_into()
        .map_err(|_| err(format!("{what} must be {N} bytes")))
}

fn from_js<T: for<'de> Deserialize<'de>>(v: JsValue) -> R<T> {
    serde_wasm_bindgen::from_value(v).map_err(err)
}

fn to_js<T: Serialize>(v: &T) -> R<JsValue> {
    v.serialize(&serde_wasm_bindgen::Serializer::new().serialize_maps_as_objects(true))
        .map_err(err)
}

/// A valid Schnorr secret, fresh.
fn schnorr_secret() -> [u8; 32] {
    loop {
        let s = random::<32>();
        if SchnorrKey::from_secret(&s).is_some() {
            return s;
        }
    }
}

fn schnorr(secret: &[u8]) -> R<SchnorrKey> {
    SchnorrKey::from_secret(&arr::<32>(secret, "a signing secret")?)
        .ok_or_else(|| err("not a valid signing secret"))
}

fn slh(scheme: u8, seeds: &[u8]) -> R<SlhKey> {
    if !(2..=3).contains(&scheme) {
        return Err(err("chain-key schemes are 2 (SLH-DSA-SHA2-128s) and 3 (128f)"));
    }
    let s = arr::<48>(seeds, "chain-key seeds")?;
    Ok(SlhKey::from_seeds(
        scheme,
        s[..16].try_into().unwrap(),
        s[16..32].try_into().unwrap(),
        s[32..].try_into().unwrap(),
    ))
}

fn salt() -> [u8; 16] {
    random::<16>()
}

pub(crate) fn payload_of(bytes: &[u8]) -> R<Vec<(Value, Value)>> {
    match cbor::decode(bytes).map_err(err)? {
        Value::Map(m) => Ok(m),
        _ => Err(err("a payload is a map")),
    }
}

// ---------------------------------------------------------------- CBOR <-> JS

/// Decode deterministic CBOR into JavaScript values: maps become `Map`s
/// (keys kept as numbers), byte strings `Uint8Array`s, integers numbers (or
/// `BigInt` beyond 2^53), text strings, arrays, booleans and null. Used for
/// the relay transport's messages.
#[wasm_bindgen(js_name = cborDecode)]
pub fn cbor_decode(bytes: &[u8]) -> R<JsValue> {
    let v = cbor::decode(bytes).map_err(err)?;
    value_to_js(&v)
}

fn value_to_js(v: &Value) -> R<JsValue> {
    Ok(match v {
        Value::Uint(n) if *n <= (1u64 << 53) => JsValue::from_f64(*n as f64),
        Value::Uint(n) => js_sys::BigInt::from(*n).into(),
        Value::Nint(n) => {
            // -1 - n
            let x = -1i128 - *n as i128;
            if x >= -(1i128 << 53) {
                JsValue::from_f64(x as f64)
            } else {
                js_sys::BigInt::from(x as i64).into()
            }
        }
        Value::Bytes(b) => js_sys::Uint8Array::from(b.as_slice()).into(),
        Value::Text(t) => JsValue::from_str(t),
        Value::Array(a) => {
            let out = js_sys::Array::new();
            for x in a {
                out.push(&value_to_js(x)?);
            }
            out.into()
        }
        Value::Map(m) => {
            let out = js_sys::Map::new();
            for (k, x) in m {
                out.set(&value_to_js(k)?, &value_to_js(x)?);
            }
            out.into()
        }
        Value::Bool(b) => JsValue::from_bool(*b),
        Value::Null => JsValue::NULL,
        other => return Err(err(format!("not carried to JavaScript: {other:?}"))),
    })
}

/// Encode JavaScript values as deterministic CBOR: the inverse of
/// [`cbor_decode`], for non-negative integers, `Uint8Array`, strings,
/// arrays, `Map`s, booleans and null.
#[wasm_bindgen(js_name = cborEncode)]
pub fn cbor_encode(v: JsValue) -> R<Vec<u8>> {
    Ok(cbor::encode(&js_to_value(&v)?))
}

fn js_to_value(v: &JsValue) -> R<Value> {
    if v.is_null() {
        return Ok(Value::Null);
    }
    if let Some(b) = v.as_bool() {
        return Ok(Value::Bool(b));
    }
    if let Some(n) = v.as_f64() {
        if n >= 0.0 && n.fract() == 0.0 && n <= (1u64 << 53) as f64 {
            return Ok(Value::Uint(n as u64));
        }
        return Err(err("only non-negative integers are encoded"));
    }
    if v.is_bigint() {
        let n = u64::try_from(js_sys::BigInt::from(v.clone()))
            .map_err(|_| err("a BigInt out of range"))?;
        return Ok(Value::Uint(n));
    }
    if let Some(s) = v.as_string() {
        return Ok(Value::Text(s));
    }
    if v.is_instance_of::<js_sys::Uint8Array>() {
        return Ok(Value::Bytes(js_sys::Uint8Array::from(v.clone()).to_vec()));
    }
    if js_sys::Array::is_array(v) {
        return js_sys::Array::from(v)
            .iter()
            .map(|x| js_to_value(&x))
            .collect::<R<Vec<_>>>()
            .map(Value::Array);
    }
    if v.is_instance_of::<js_sys::Map>() {
        let m = js_sys::Map::from(v.clone());
        let mut out = Vec::new();
        for e in m.entries() {
            let e = js_sys::Array::from(&e.map_err(|_| err("a map entry"))?);
            out.push((js_to_value(&e.get(0))?, js_to_value(&e.get(1))?));
        }
        return Ok(Value::Map(out));
    }
    Err(err("a JavaScript value CBOR cannot carry"))
}

// ---------------------------------------------------------------- keys

#[wasm_bindgen(js_name = randomBytes)]
pub fn random_bytes(n: usize) -> Vec<u8> {
    let mut b = vec![0u8; n];
    getrandom::getrandom(&mut b).expect("crypto.getRandomValues");
    b
}

/// A fresh everyday signing secret (Schnorr, scheme 1).
#[wasm_bindgen(js_name = newSigningSecret)]
pub fn new_signing_secret() -> Vec<u8> {
    schnorr_secret().to_vec()
}

#[wasm_bindgen(js_name = signingPublic)]
pub fn signing_public(secret: &[u8]) -> R<Vec<u8>> {
    Ok(schnorr(secret)?.public().to_vec())
}

#[derive(Serialize)]
struct ChainKeyOut {
    scheme: u8,
    #[serde(with = "serde_bytes")]
    seeds: Vec<u8>,
    #[serde(with = "serde_bytes")]
    public: Vec<u8>,
    commit: String,
}

/// A fresh chain key held in software: its FIPS 205 seeds (48 bytes), its
/// public key and its commitment. **For test identities only** (build
/// brief: the real identity's chain key is made by the air-gapped Module).
#[wasm_bindgen(js_name = newTestChainKey)]
pub fn new_test_chain_key(scheme: u8) -> R<JsValue> {
    chain_key_from_seeds(scheme, &random::<48>())
}

#[wasm_bindgen(js_name = chainKeyFromSeeds)]
pub fn chain_key_from_seeds(scheme: u8, seeds: &[u8]) -> R<JsValue> {
    let k = slh(scheme, seeds)?;
    to_js(&ChainKeyOut {
        scheme,
        seeds: seeds.to_vec(),
        public: k.public(),
        commit: hx(&k.commitment()),
    })
}

/// A fresh X-Wing private key (32 bytes).
#[wasm_bindgen(js_name = newEncryptionSecret)]
pub fn new_encryption_secret() -> Vec<u8> {
    random::<32>().to_vec()
}

#[wasm_bindgen(js_name = xwingPublic)]
pub fn xwing_public(secret: &[u8]) -> R<Vec<u8>> {
    Ok(xwing::public_key(&arr::<32>(secret, "an X-Wing secret")?))
}

#[derive(Serialize)]
struct Encapsulated {
    #[serde(with = "serde_bytes")]
    ss: Vec<u8>,
    #[serde(with = "serde_bytes")]
    ct: Vec<u8>,
}

#[wasm_bindgen(js_name = xwingEncapsulate)]
pub fn xwing_encapsulate(public: &[u8], eseed: &[u8]) -> R<JsValue> {
    let (ss, ct) = xwing::encapsulate(public, &arr::<64>(eseed, "an eseed")?).map_err(err)?;
    to_js(&Encapsulated {
        ss: ss.to_vec(),
        ct,
    })
}

#[wasm_bindgen(js_name = xwingDecapsulate)]
pub fn xwing_decapsulate(secret: &[u8], ct: &[u8]) -> R<Vec<u8>> {
    Ok(
        xwing::decapsulate(&arr::<32>(secret, "an X-Wing secret")?, ct)
            .map_err(err)?
            .to_vec(),
    )
}

/// The pickup tag of an X-Wing public key used as a bare key.
#[wasm_bindgen(js_name = pickupTag)]
pub fn pickup_tag(public: &[u8]) -> String {
    hx(&EncKey::xwing(public.to_vec()).pickup_tag())
}

// ---------------------------------------------------------------- reading acts

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Described {
    id: String,
    signer: Option<String>,
    binding: Option<String>,
    public: bool,
    to: Option<Vec<String>>,
    /// Present when the inside could be opened (a public act).
    spec: Option<String>,
    #[serde(rename = "type")]
    type_: Option<u64>,
    position: Option<u64>,
    /// The act before it in its signer's line (`prev`, Envelopes: at most
    /// one, F24), when opened; absent for a line's first act. What a client
    /// follows to read each line of an identity before a rotation (Identity
    /// rule 35, was 17; Q1 of `docs/rule-17-clients.md`, read as mechanics).
    prev: Option<String>,
    /// `[chain, predecessor]` pairs, when opened.
    objects: Option<Vec<(String, String)>>,
    /// Acts it refers to, by id, when opened, in either form.
    refs: Option<Vec<String>>,
    /// The signer each of `refs` names beside it (F272), or null: the
    /// same length and order as `refs`. A hint of where to look.
    ref_signers: Option<Vec<Option<String>>>,
    /// Web resources it refers to, `[address, hash or null]`, when opened.
    web_refs: Option<Vec<(String, Option<String>)>>,
    /// Acts by other identities it acknowledges (Envelopes, "Acknowledgements"), when opened.
    acks: Option<Vec<String>>,
    #[serde(with = "serde_bytes")]
    payload: Option<Vec<u8>>,
    /// The signer's own hint (the inside's field 9), when opened and
    /// present: a timestamp or other hint, as the signer wrote it. Display
    /// only, labelled as the signer's own (Envelopes rule 6, "Hints never
    /// decide"): nothing a verdict reads uses it, and no function of this
    /// binding takes it as input to a judgment.
    hint: Option<String>,
}

fn describe_act(a: &Act, key: Option<&[u8; 32]>) -> Described {
    let inside = a.open(key).ok();
    Described {
        id: hx(&a.id()),
        signer: a.outside.signer.as_ref().map(hx),
        binding: a.outside.binding.as_ref().map(hx),
        public: a.outside.is_public(),
        to: a.outside.to.as_ref().map(|t| t.iter().map(hx).collect()),
        spec: inside.as_ref().map(|i| hx(&i.spec)),
        type_: inside.as_ref().map(|i| i.type_),
        position: inside.as_ref().and_then(|i| i.position),
        prev: inside.as_ref().and_then(|i| i.prev.as_ref()).and_then(|p| p.first()).map(hx),
        objects: inside.as_ref().map(|i| {
            i.objects
                .iter()
                .flatten()
                .map(|o| (hx(&o.chain), hx(&o.predecessor)))
                .collect()
        }),
        refs: inside.as_ref().map(|i| {
            i.refs
                .iter()
                .flatten()
                .filter_map(|r| r.act().as_ref().map(hx))
                .collect()
        }),
        ref_signers: inside.as_ref().map(|i| {
            i.refs
                .iter()
                .flatten()
                .filter(|r| r.act().is_some())
                .map(|r| r.signer().as_ref().map(hx))
                .collect()
        }),
        web_refs: inside.as_ref().map(|i| {
            i.refs
                .iter()
                .flatten()
                .filter_map(|r| match r {
                    Ref::Web { address, hash } => Some((address.clone(), hash.as_ref().map(hx))),
                    Ref::Act(_) | Ref::Signed { .. } => None,
                })
                .collect()
        }),
        acks: inside
            .as_ref()
            .map(|i| i.acks.iter().flatten().map(hx).collect()),
        hint: inside.as_ref().and_then(|i| i.hint.clone()),
        payload: inside.map(|i| cbor::encode(&Value::Map(i.payload))),
    }
}

/// Decode an act (strictly) and describe it. A public act is opened and
/// checked against its outside; its payload is returned as CBOR.
#[wasm_bindgen(js_name = describeAct)]
pub fn describe(bytes: &[u8]) -> R<JsValue> {
    let a = Act::decode(bytes).map_err(err)?;
    to_js(&describe_act(&a, None))
}

/// Check that a string is canonical text (Text MIR), with the pinned Unicode
/// tables; throws naming the rule broken.
#[wasm_bindgen(js_name = checkText)]
pub fn check_text(s: &str) -> R<()> {
    mor_core::text::check(s).map_err(|e| err(format!("not canonical text: {e}")))
}

/// A string in NFC under the pinned Unicode tables (Text, rule 6), as the
/// core checks it: a client composes with the same tables it is checked
/// with, never its system's (Fable's T5).
#[wasm_bindgen(js_name = nfc)]
pub fn nfc(s: &str) -> String {
    mor_core::text::nfc(s)
}

/// A specification's content decoded whole (Development draft 10, Part
/// three; F322, F323, F325, F301): its fields as an object, or an error
/// beginning "no specification:" where the content is not in the format.
/// `paymentCmip`, where given, is the payment cMIP's spec hash, whose rail
/// Modules must carry fields 11 and 13.
#[wasm_bindgen(js_name = decodeSpec)]
pub fn decode_spec(content: &[u8], payment_cmip: Option<String>) -> R<JsValue> {
    use mor_core::development::{Bound, RailKind, Spec};
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Out {
        hash: String,
        kind: u64,
        creator: Option<String>,
        tasks: Vec<(String, u64)>,
        types: Vec<(u64, String)>,
        dependencies: Vec<String>,
        implements: Option<String>,
        predecessor: Option<String>,
        text: String,
        layers: Vec<u64>,
        checks_delivery: bool,
        rail_kind: Option<&'static str>,
        rail_binds: Option<Vec<&'static str>>,
        rules: usize,
        fee: bool,
    }
    let known = mor_core::development::Known { payment_cmip: payment_cmip.as_deref().map(unhex).transpose()? };
    let sp = Spec::decode(content, &known).map_err(err)?;
    to_js(&Out {
        hash: hx(&Spec::hash_of(content)),
        kind: sp.kind,
        creator: sp.creator.as_ref().map(hx),
        tasks: sp.tasks.iter().flatten().map(|(m, t)| (hx(m), *t)).collect(),
        types: sp.types.iter().flatten().map(|t| (t.type_, t.name.clone())).collect(),
        dependencies: sp.dependencies.iter().flatten().map(hx).collect(),
        implements: sp.implements.as_ref().map(hx),
        predecessor: sp.predecessor.as_ref().map(hx),
        text: sp.text,
        layers: sp.layers.unwrap_or_default(),
        checks_delivery: sp.checks_delivery,
        rail_kind: sp.rail.as_ref().map(|r| match r.kind {
            RailKind::Request => "request",
            RailKind::Push => "push",
        }),
        rail_binds: sp.rail.as_ref().map(|r| {
            r.binds
                .iter()
                .map(|b| match b {
                    Bound::Payee => "payee",
                    Bound::Purpose => "purpose",
                    Bound::PreviousHop => "previous hop",
                })
                .collect()
        }),
        rules: sp.rules.map_or(0, |r| r.len()),
        fee: sp.fee.is_some(),
    })
}

/// The spec hash of a MIR's text, as the root recomputes it (Development
/// draft 10, rule 26, F324): `tagged_hash("MOR/spec", {0: 4, 9: text})`, the
/// text canonical. Throws where the text is not canonical.
#[wasm_bindgen(js_name = mirHash)]
pub fn mir_hash(text: &str) -> R<String> {
    mor_core::text::check(text).map_err(|e| err(format!("not canonical text: {e}")))?;
    Ok(hx(&mor_core::development::Spec::hash_of(&mor_core::development::Spec::mir_content(text))))
}

/// The spec hash of a MIR from its file, as Development rule 26 reads a
/// file: at most one final line break removed and nothing else (every line,
/// a draft's status line included, is part of the text), the text
/// canonical. Throws otherwise.
#[wasm_bindgen(js_name = mirFileHash)]
pub fn mir_file_hash(file: &str) -> R<String> {
    Ok(hx(&mor_core::development::Spec::mir_file_hash(file).map_err(err)?))
}

#[wasm_bindgen(js_name = actId)]
pub fn act_id(bytes: &[u8]) -> R<String> {
    Ok(hx(&Act::decode(bytes).map_err(err)?.id()))
}

#[derive(Deserialize)]
struct DivideIn {
    total: u64,
    holders: Vec<(String, u64)>,
    /// Each holder's leftover units from this stake so far, as the split
    /// service's previous split act for the stake carries them, in the
    /// holders' order (F165, F171): from `Verifier.agreementsSplitTurns`. Absent:
    /// a tie is reported, not settled.
    #[serde(default)]
    turns: Option<Vec<u64>>,
}

/// Agreements rule 15a (F150, F165): `{ total, holders: [[hex, share]], turns }`
/// divided among the holders by their shares, each holder its exact share
/// rounded down, leftover units one each to the largest fractional
/// remainders; holders with equal remainders take turns: the fewest
/// leftover units so far (`turns`) first, then the smallest identity hash.
/// The parts, in the holders' order; an error where a tie decides a unit
/// and no turns are given.
#[wasm_bindgen(js_name = agreementsDivideStake)]
pub fn agreements_divide_stake(input: JsValue) -> R<Vec<f64>> {
    let i: DivideIn = from_js(input)?;
    let holders = i.holders.iter().map(|(h, n)| Ok((unhex(h)?, *n))).collect::<R<Vec<_>>>()?;
    let ties = match &i.turns {
        Some(t) => agreements::Ties::Turns(t),
        None => agreements::Ties::Open,
    };
    let parts = agreements::divide_stake(i.total, &holders, ties).map_err(|w| JsError::new(&w))?;
    Ok(parts.into_iter().map(|n| n as f64).collect())
}

#[derive(Deserialize)]
struct TallyIn {
    /// What the split pays the stake.
    pot: u64,
    /// The stake's holders, each `[hex, share]`.
    holders: Vec<(String, u64)>,
    /// What the split pays each receiver on the stake, `[hex, amount]`.
    paid: Vec<(String, u64)>,
    /// The running count the previous split for the stake carries, `[hex,
    /// count]`; empty for the first.
    #[serde(default)]
    before: Vec<(String, u64)>,
}

/// Agreements rule 15a (F165, F171): the running count a split act carries for a
/// stake (field 4, PROPOSED format, to confirm with Nobody, allegedly):
/// `{ pot, holders, paid, before }` gives `before` plus each holder's
/// leftover units in `paid` (what it was paid above its exact share of
/// `pot` rounded down), every holder named, as `[hex, count]` sorted by
/// identity hash.
#[wasm_bindgen(js_name = agreementsSplitTally)]
pub fn agreements_split_tally(input: JsValue) -> R<JsValue> {
    let i: TallyIn = from_js(input)?;
    let pairs = |v: &[(String, u64)]| v.iter().map(|(h, n)| Ok((unhex(h)?, *n))).collect::<R<Vec<_>>>();
    let holders = pairs(&i.holders)?;
    let mut before = pairs(&i.before)?;
    before.extend(holders.iter().map(|(h, _)| (*h, 0)));
    let c = agreements::running_count(&before, &agreements::leftovers(i.pot, &holders, &pairs(&i.paid)?));
    to_js(&c.iter().map(|(h, n)| (hx(h), *n)).collect::<Vec<_>>())
}

/// The running summary of a sequence of act ids (Envelopes, "Sequences").
#[wasm_bindgen(js_name = runningSummary)]
pub fn running_summary(ids: Vec<String>) -> R<String> {
    let ids = ids.iter().map(|s| unhex(s)).collect::<R<Vec<_>>>()?;
    Ok(hx(&mmr::summary(ids.iter())))
}

// ---------------------------------------------------------------- making acts

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HomeIn {
    operator: Option<String>,
    hint: String,
}

fn homes_of(h: &[HomeIn]) -> R<Vec<Home>> {
    h.iter()
        .map(|h| {
            Ok(Home {
                operator: h.operator.as_deref().map(unhex).transpose()?,
                hint: h.hint.clone(),
            })
        })
        .collect()
}

fn rule_of(r: &[u64]) -> R<HomeRule> {
    match r {
        [0, i] => Ok(HomeRule::Authoritative(*i)),
        [1, k] => Ok(HomeRule::Threshold(*k)),
        _ => Err(err("a home rule is [0, index] or [1, threshold]")),
    }
}

fn identity_inside(spec: Hash, type_: u64, payload: Vec<(Value, Value)>) -> Inside {
    Inside {
        spec,
        type_,
        prev: None,
        objects: None,
        payload,
        position: None,
        summary: None,
        acks: None,
        refs: None,
        hint: None,
        salt: salt(),
        for_: None,
    }
}

fn public_addr(signer: Option<Hash>) -> Addressing {
    Addressing {
        signer,
        binding: None,
        public: true,
        to: None,
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GenesisIn {
    identity_spec: String,
    /// The first signing key's secret; absent for a collective, whose
    /// genesis declares none and is signed by the chain key below
    /// (Identity rule 1).
    #[serde(default, with = "serde_bytes")]
    signing_secret: Option<Vec<u8>>,
    /// For a collective: the first chain key, which signs the genesis and
    /// is revealed in its signature; `chainKeyCommit` then commits the next.
    #[serde(default, with = "serde_bytes")]
    first_chain_key_seeds: Option<Vec<u8>>,
    #[serde(default)]
    first_chain_key_scheme: Option<u8>,
    chain_key_scheme: u8,
    chain_key_commit: String,
    homes: Vec<HomeIn>,
    rule: Option<Vec<u64>>,
    /// High-risk settings of higher MIRs (Identity, declarations slot).
    declarations: Option<Vec<DeclIn>>,
}

/// `declaration = [ spec, kind, value ]`, with a hash as its value (a
/// collective's founding agreement, Agreements), or null to remove the kind.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeclIn {
    spec: String,
    kind: u64,
    value: Option<String>,
    /// For a rotation's Agreements declaration of a clone: the signature acts that
    /// complete it (Agreements draft 7, Flaw M): the value is `[clone, [+ hash]]`.
    signatures: Option<Vec<String>>,
    /// For a recovery rotation (C7): the signature acts on the declaration
    /// taking effect there, which it places (Agreements draft 9, Flaw B18): the
    /// value is `[clone, [+ hash], [+ hash]]`.
    absence: Option<Vec<String>>,
    /// For a rollback (Agreements rule 37d, F185): the broken act it names, a
    /// rotation of the collective, by its id; the value is then
    /// `[clone, [+ hash], broken, [* hash]]`, with `registers`.
    broken: Option<String>,
    /// For a rollback: the resignations and steppings down it registers,
    /// possibly none.
    registers: Option<Vec<String>>,
    /// Any other value, as its deterministic CBOR (Money's clock, F176):
    /// given instead of `value`.
    #[serde(default)]
    cbor: Option<serde_bytes::ByteBuf>,
}

fn declarations_of(d: &Option<Vec<DeclIn>>) -> R<Option<Vec<identity::Declaration>>> {
    d.as_ref()
        .map(|v| {
            v.iter()
                .map(|x| {
                    if let Some(c) = &x.cbor {
                        if x.value.is_some() || x.signatures.is_some() || x.absence.is_some() || x.broken.is_some() {
                            return Err(JsError::new("a declaration's value is given once: as a hash or as CBOR"));
                        }
                        return Ok(identity::Declaration {
                            spec: unhex(&x.spec)?,
                            kind: x.kind,
                            value: Some(cbor::decode(c).map_err(|e| JsError::new(&format!("the declaration's CBOR: {e}")))?),
                        });
                    }
                    if x.registers.is_some() && x.broken.is_none() {
                        return Err(JsError::new("a rollback's registrations go with the broken act it names (rule 37d)"));
                    }
                    if let Some(broken) = &x.broken {
                        let (Some(h), Some(sigs), None) = (&x.value, &x.signatures, &x.absence) else {
                            return Err(JsError::new(
                                "a rollback names its clone, the signature acts that complete it, and the broken act (rule 37d)",
                            ));
                        };
                        let list = |v: &[String]| -> R<Value> {
                            Ok(Value::Array(
                                v.iter()
                                    .map(|x| Ok(Value::Bytes(unhex(x)?.to_vec())))
                                    .collect::<R<_>>()?,
                            ))
                        };
                        return Ok(identity::Declaration {
                            spec: unhex(&x.spec)?,
                            kind: x.kind,
                            value: Some(Value::Array(vec![
                                Value::Bytes(unhex(h)?.to_vec()),
                                list(sigs)?,
                                Value::Bytes(unhex(broken)?.to_vec()),
                                list(x.registers.as_deref().unwrap_or(&[]))?,
                            ])),
                        });
                    }
                    Ok(identity::Declaration {
                        spec: unhex(&x.spec)?,
                        kind: x.kind,
                        value: match (&x.value, &x.signatures, &x.absence) {
                            (None, _, _) => None,
                            (Some(h), None, None) => Some(Value::Bytes(unhex(h)?.to_vec())),
                            (Some(_), None, Some(_)) => {
                                return Err(JsError::new(
                                    "a declaration's signatures are named only beside a clone's (Flaw B18)",
                                ))
                            }
                            (Some(h), Some(sigs), absence) => {
                                let list = |v: &[String]| -> R<Value> {
                                    Ok(Value::Array(
                                        v.iter()
                                            .map(|x| Ok(Value::Bytes(unhex(x)?.to_vec())))
                                            .collect::<R<_>>()?,
                                    ))
                                };
                                let mut a = vec![Value::Bytes(unhex(h)?.to_vec()), list(sigs)?];
                                if let Some(ab) = absence {
                                    a.push(list(ab)?);
                                }
                                Some(Value::Array(a))
                            }
                        },
                    })
                })
                .collect()
        })
        .transpose()
}

/// A genesis (Identity type 0), signed by its first signing key, or, for a
/// collective, which declares none, by its first chain key (Identity rule
/// 1), and checked with the core's genesis checks before it is returned.
#[wasm_bindgen(js_name = makeGenesis)]
pub fn make_genesis(input: JsValue) -> R<Vec<u8>> {
    let g: GenesisIn = from_js(input)?;
    let key = g.signing_secret.as_deref().map(schnorr).transpose()?;
    let first = match (&key, &g.first_chain_key_seeds, g.first_chain_key_scheme) {
        (Some(_), None, None) => None,
        (None, Some(seeds), Some(scheme)) => Some(slh(scheme, seeds)?),
        _ => return Err(err("a genesis is signed by its first signing key, or, for a collective, by its first chain key: give one")),
    };
    let payload = Genesis {
        signing_key: key.as_ref().map(|k| SigningKey {
            scheme: sig::SCHNORR,
            key: k.public().to_vec(),
        }),
        chain_key: ChainKeyCommit {
            scheme: Scheme::Founding(g.chain_key_scheme),
            commit: unhex(&g.chain_key_commit)?,
        },
        homes: homes_of(&g.homes)?,
        rule: g.rule.as_deref().map(rule_of).transpose()?,
        declarations: declarations_of(&g.declarations)?,
        audit: None,
    };
    let inside = identity_inside(
        unhex(&g.identity_spec)?,
        identity::types::GENESIS,
        Payload::Genesis(payload.clone()).to_map(),
    );
    let a = act::make(
        &inside,
        &random::<32>(),
        &random::<24>(),
        &public_addr(None),
        |id| match (&key, &first) {
            (Some(k), _) => k.sign(id, &random::<32>()),
            (None, Some(c)) => c.sign(id, Some(&random::<16>())),
            (None, None) => unreachable!("checked above"),
        },
    );
    identity::check_genesis(&a, &inside, &payload).map_err(err)?;
    Ok(a.encode())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TipIn {
    act: String,
    position: u64,
    summary: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RotationIn {
    identity_spec: String,
    identity: String,
    previous: String,
    position: u64,
    /// The chain key the previous act committed, revealed now.
    chain_key_scheme: u8,
    #[serde(with = "serde_bytes")]
    chain_key_seeds: Vec<u8>,
    /// The new signing key; absent for a collective, which has none
    /// (Identity rule 1, rotation check 4).
    #[serde(default, with = "serde_bytes")]
    new_signing_public: Option<Vec<u8>>,
    next_chain_key_scheme: u8,
    next_chain_key_commit: String,
    kept: Vec<TipIn>,
    homes: Option<Vec<HomeIn>>,
    /// Absent: left in place. `[]`: back to the default (null). Otherwise a rule.
    rule: Option<Vec<u64>>,
    /// New high-risk settings, replacing those of the same kind.
    declarations: Option<Vec<DeclIn>>,
    /// A succession to a MOR identity, by its hash (Identity section 8;
    /// field 9 as `["mor", identity]`). Absent: left in place.
    successor: Option<String>,
    /// True: the rotation ends the current succession (field 9, null).
    #[serde(default)]
    end_succession: bool,
    /// True: a homeless rotation (field 11), which must name new homes;
    /// with an escape endorsement, the escape with both keys (section 11).
    #[serde(default)]
    homeless: bool,
}

/// A rotation (Identity type 1), signed by the revealed chain key.
///
/// The chain key here is held in software: **test identities only**. The
/// signature is hedged (fresh randomness), as the air-gapped Module signs;
/// the caller keeps the returned bytes and sends exactly them to every home
/// (Identity rule 8a).
#[wasm_bindgen(js_name = makeRotation)]
pub fn make_rotation(input: JsValue) -> R<Vec<u8>> {
    let r: RotationIn = from_js(input)?;
    let chain_key = slh(r.chain_key_scheme, &r.chain_key_seeds)?;
    let payload = Rotation {
        prev: unhex(&r.previous)?,
        position: r.position,
        signing_key: r
            .new_signing_public
            .as_deref()
            .map(|k| Ok::<_, JsError>(SigningKey { scheme: sig::SCHNORR, key: arr::<32>(k, "a signing public key")?.to_vec() }))
            .transpose()?,
        chain_key: ChainKeyCommit {
            scheme: Scheme::Founding(r.next_chain_key_scheme),
            commit: unhex(&r.next_chain_key_commit)?,
        },
        kept: r
            .kept
            .iter()
            .map(|t| {
                Ok(KeptTip {
                    act: unhex(&t.act)?,
                    position: t.position,
                    summary: unhex(&t.summary)?,
                })
            })
            .collect::<R<Vec<_>>>()?,
        disowned: None,
        homes: r.homes.as_deref().map(homes_of).transpose()?,
        rule: match r.rule.as_deref() {
            None => None,
            Some([]) => Some(None),
            Some(x) => Some(Some(rule_of(x)?)),
        },
        declarations: declarations_of(&r.declarations)?,
        successor: match (&r.successor, r.end_succession) {
            (Some(_), true) => return Err(err("a rotation names a successor or ends the succession, not both")),
            (Some(s), false) => Some(Some(identity::Successor { protocol: "mor".into(), identifier: unhex(s)?.to_vec() })),
            (None, true) => Some(None),
            (None, false) => None,
        },
        audit: None,
        homeless: r.homeless,
        closure: false,
    };
    if r.homeless && r.homes.is_none() {
        return Err(err("a homeless rotation names its new homes (field 6)"));
    }
    let inside = identity_inside(
        unhex(&r.identity_spec)?,
        identity::types::ROTATION,
        Payload::Rotation(payload.clone()).to_map(),
    );
    let a = act::make(
        &inside,
        &random::<32>(),
        &random::<24>(),
        &public_addr(Some(unhex(&r.identity)?)),
        |id| chain_key.sign(id, Some(&random::<16>())),
    );
    identity::check_rotation_shape(&a, &inside, &payload).map_err(err)?;
    Ok(a.encode())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChainSignatureIn {
    identity_spec: String,
    identity: String,
    previous: String,
    position: u64,
    /// The chain key the previous act committed, revealed now.
    chain_key_scheme: u8,
    #[serde(with = "serde_bytes")]
    chain_key_seeds: Vec<u8>,
    next_chain_key_scheme: u8,
    next_chain_key_commit: String,
    /// The act it signs.
    signs: String,
}

/// A chain signature (Identity type 16, F132): an act on the identity
/// chain, signed by the revealed chain key, naming the act it signs and
/// committing the next chain key; nothing else changes. Agreements' members sign
/// forks and closings with it.
///
/// The chain key here is held in software: **test identities only**. As
/// for a rotation, the caller keeps the returned bytes and sends exactly
/// them to every home (Identity rule 8a).
#[wasm_bindgen(js_name = makeChainSignature)]
pub fn make_chain_signature(input: JsValue) -> R<Vec<u8>> {
    let c: ChainSignatureIn = from_js(input)?;
    let chain_key = slh(c.chain_key_scheme, &c.chain_key_seeds)?;
    let payload = identity::ChainSignature {
        prev: unhex(&c.previous)?,
        position: c.position,
        chain_key: ChainKeyCommit {
            scheme: Scheme::Founding(c.next_chain_key_scheme),
            commit: unhex(&c.next_chain_key_commit)?,
        },
        signs: unhex(&c.signs)?,
    };
    let inside = identity_inside(
        unhex(&c.identity_spec)?,
        identity::types::CHAIN_SIGNATURE,
        Payload::ChainSignature(payload).to_map(),
    );
    let a = act::make(
        &inside,
        &random::<32>(),
        &random::<24>(),
        &public_addr(Some(unhex(&c.identity)?)),
        |id| chain_key.sign(id, Some(&random::<16>())),
    );
    identity::check_chain_signature_shape(&a, &inside, &payload).map_err(err)?;
    Ok(a.encode())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EverydayIn {
    #[serde(with = "serde_bytes")]
    signing_secret: Vec<u8>,
    signer: String,
    binding: String,
    spec: String,
    #[serde(rename = "type")]
    type_: u64,
    #[serde(with = "serde_bytes")]
    payload: Vec<u8>,
    /// The signer's sequence so far, as act ids, oldest first.
    sequence: Vec<String>,
    public: bool,
    to: Option<Vec<String>>,
    /// `[chain, predecessor]` pairs.
    objects: Option<Vec<(String, String)>>,
    /// Acts this one refers to (Envelopes, "References"): each an act id,
    /// or `[act id, signer]` naming the act's signer beside it (F272).
    refs: Option<Vec<RefIn>>,
    /// Acts this one acknowledges, by id (Envelopes, `acks`).
    #[serde(default)]
    acks: Option<Vec<String>>,
    /// The signer's own hint, written into the inside's field 9 (Envelopes,
    /// the inside, field 9: "a timestamp or other hint, never
    /// load-bearing"), such as the time the signer's device read when
    /// signing. Display only (Envelopes rule 6, "Hints never decide"):
    /// nothing a verdict reads uses it. Canonical text, or refused.
    #[serde(default)]
    hint: Option<String>,
}

/// A reference as the clients give it: an act id, or an act id and its
/// signer (Envelopes draft 9, F272).
#[derive(Deserialize)]
#[serde(untagged)]
enum RefIn {
    Act(String),
    Signed(String, String),
}

#[derive(Serialize)]
struct Made {
    #[serde(with = "serde_bytes")]
    act: Vec<u8>,
    id: String,
    /// The content key: kept by the signer of a private act, to deliver.
    #[serde(with = "serde_bytes")]
    key: Vec<u8>,
}

/// An everyday act, next in the signer's sequence: position and running
/// summary computed from the sequence given (Envelopes rule 4).
#[wasm_bindgen(js_name = makeEveryday)]
pub fn make_everyday(input: JsValue) -> R<JsValue> {
    let e: EverydayIn = from_js(input)?;
    if e.hint.as_deref().is_some_and(|h| !mor_core::text::is_canonical(h)) {
        return Err(err("a hint is canonical text (Text MIR)"));
    }
    let key = schnorr(&e.signing_secret)?;
    let seq = e.sequence.iter().map(|s| unhex(s)).collect::<R<Vec<_>>>()?;
    let inside = Inside {
        spec: unhex(&e.spec)?,
        type_: e.type_,
        prev: Some(seq.last().copied().into_iter().collect()),
        objects: e
            .objects
            .map(|o| {
                o.iter()
                    .map(|(c, p)| {
                        Ok(Object {
                            chain: unhex(c)?,
                            predecessor: unhex(p)?,
                        })
                    })
                    .collect::<R<Vec<_>>>()
            })
            .transpose()?,
        payload: payload_of(&e.payload)?,
        position: Some(seq.len() as u64 + 1),
        summary: Some(mmr::summary(seq.iter())),
        acks: e
            .acks
            .map(|a| a.iter().map(|s| unhex(s)).collect::<R<Vec<_>>>())
            .transpose()?,
        refs: e
            .refs
            .map(|r| {
                r.iter()
                    .map(|r| {
                        Ok(match r {
                            RefIn::Act(s) => Ref::Act(unhex(s)?),
                            RefIn::Signed(a, sg) => Ref::Signed {
                                act: unhex(a)?,
                                signer: unhex(sg)?,
                            },
                        })
                    })
                    .collect::<R<Vec<_>>>()
            })
            .transpose()?,
        hint: e.hint,
        salt: salt(),
        for_: None,
    };
    let content_key = random::<32>();
    let addr = Addressing {
        signer: Some(unhex(&e.signer)?),
        binding: Some(unhex(&e.binding)?),
        public: e.public,
        to: e
            .to
            .map(|t| t.iter().map(|s| unhex(s)).collect::<R<Vec<_>>>())
            .transpose()?,
    };
    let a = act::make(&inside, &content_key, &random::<24>(), &addr, |id| {
        key.sign(id, &random::<32>())
    });
    to_js(&Made {
        id: hx(&a.id()),
        act: a.encode(),
        key: content_key.to_vec(),
    })
}

// ---------------------------------------------------------------- payloads

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RouteIn {
    scope: Option<String>,
    hints: Vec<String>,
    #[serde(default)]
    kind: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RoutesIn {
    version: u64,
    previous: Option<String>,
    routes: Vec<RouteIn>,
}

/// A routes payload (Identity type 3), as CBOR.
#[wasm_bindgen(js_name = routesPayload)]
pub fn routes_payload(input: JsValue) -> R<Vec<u8>> {
    let r: RoutesIn = from_js(input)?;
    let routes = Routes {
        version: Version {
            version: r.version,
            previous: r.previous.as_deref().map(unhex).transpose()?,
        },
        routes: r
            .routes
            .iter()
            .map(|x| {
                Ok(Route {
                    scope: x.scope.as_deref().map(unhex).transpose()?,
                    hints: x.hints.clone(),
                    kind: x.kind,
                })
            })
            .collect::<R<Vec<_>>>()?,
    };
    let m = routes.to_map();
    Routes::decode(&m).map_err(err)?;
    Ok(cbor::encode(&Value::Map(m)))
}

/// An encryption-key payload (Envelopes type 4), for an X-Wing public key, as CBOR.
#[wasm_bindgen(js_name = encryptionKeyPayload)]
pub fn encryption_key_payload(version: u32, previous: Option<String>, public: &[u8]) -> R<Vec<u8>> {
    let e = EncryptionKey {
        version: Version {
            version: version as u64,
            previous: previous.as_deref().map(unhex).transpose()?,
        },
        key: EncKey::xwing(public.to_vec()),
    };
    let m = e.to_map();
    EncryptionKey::decode(&m).map_err(err)?;
    Ok(cbor::encode(&Value::Map(m)))
}

/// A key-delivery payload (Envelopes type 1), as CBOR.
#[wasm_bindgen(js_name = keyDeliveryPayload)]
pub fn key_delivery_payload(target: &str, key: &[u8], media: bool) -> R<Vec<u8>> {
    let d = KeyDelivery {
        target: unhex(target)?,
        key: arr::<32>(key, "a content key")?,
        media,
    };
    Ok(cbor::encode(&Value::Map(d.to_map())))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DeliveryOut {
    target: String,
    #[serde(with = "serde_bytes")]
    key: Vec<u8>,
    media: bool,
}

#[wasm_bindgen(js_name = readKeyDelivery)]
pub fn read_key_delivery(payload: &[u8]) -> R<JsValue> {
    let d = KeyDelivery::decode(&payload_of(payload)?).map_err(err)?;
    to_js(&DeliveryOut {
        target: hx(&d.target),
        key: d.key.to_vec(),
        media: d.media,
    })
}

/// Open a private act with a delivered key, and describe it.
#[wasm_bindgen(js_name = openWithKey)]
pub fn open_with_key(act: &[u8], key: &[u8]) -> R<JsValue> {
    let a = Act::decode(act).map_err(err)?;
    let k = arr::<32>(key, "a content key")?;
    a.open(Some(&k)).map_err(err)?;
    to_js(&describe_act(&a, Some(&k)))
}

// ---------------------------------------------------------------- sealed containers

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecipientIn {
    /// The recipient identity; absent for a bare key.
    id: Option<String>,
    #[serde(with = "serde_bytes")]
    key: Vec<u8>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RandomIn {
    #[serde(with = "serde_bytes")]
    container_key: Vec<u8>,
    #[serde(with = "serde_bytes")]
    nonce: Vec<u8>,
    eseeds: Vec<serde_bytes::ByteBuf>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SealIn {
    #[serde(with = "serde_bytes")]
    act: Vec<u8>,
    #[serde(default, with = "serde_bytes")]
    key: Option<Vec<u8>>,
    recipients: Vec<RecipientIn>,
    random: Option<RandomIn>,
}

/// Seal an act, with its content key if private, for its recipients
/// (Envelopes, "Sealed containers"). Randomness is drawn fresh unless given.
#[wasm_bindgen(js_name = seal)]
pub fn seal(input: JsValue) -> R<Vec<u8>> {
    let s: SealIn = from_js(input)?;
    let a = Act::decode(&s.act).map_err(err)?;
    let key = s
        .key
        .as_deref()
        .map(|k| arr::<32>(k, "a content key"))
        .transpose()?;
    let recipients = s
        .recipients
        .iter()
        .map(|r| {
            let key = EncKey::xwing(r.key.clone());
            Ok(match &r.id {
                Some(id) => Recipient::Identity {
                    id: unhex(id)?,
                    key,
                },
                None => Recipient::Bare(key),
            })
        })
        .collect::<R<Vec<_>>>()?;
    let rnd = match s.random {
        Some(r) => SealRandom {
            container_key: arr::<32>(&r.container_key, "a container key")?,
            nonce: arr::<24>(&r.nonce, "a nonce")?,
            eseeds: r
                .eseeds
                .iter()
                .map(|e| arr::<64>(e, "an eseed"))
                .collect::<R<Vec<_>>>()?,
        },
        None => SealRandom {
            container_key: random::<32>(),
            nonce: random::<24>(),
            eseeds: recipients.iter().map(|_| random::<64>()).collect(),
        },
    };
    Ok(envelopes::seal(&a, key.as_ref(), &recipients, &rnd)
        .map_err(err)?
        .encode())
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SealedParts {
    to: Vec<String>,
    capsules: Vec<serde_bytes::ByteBuf>,
}

/// What anyone can read of a sealed container: its recipients, and the
/// X-Wing ciphertext of each capsule.
#[wasm_bindgen(js_name = sealedParts)]
pub fn sealed_parts(bytes: &[u8]) -> R<JsValue> {
    let s = Sealed::decode(bytes).map_err(err)?;
    let (capsules, _, _) = s.parts().map_err(err)?;
    to_js(&SealedParts {
        to: s.to.iter().map(hx).collect(),
        capsules: capsules
            .into_iter()
            .map(|c| serde_bytes::ByteBuf::from(c.ct))
            .collect(),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OpenedOut {
    #[serde(with = "serde_bytes")]
    act: Vec<u8>,
    #[serde(with = "serde_bytes")]
    key: Option<Vec<u8>>,
    described: Described,
}

/// Open a sealed container with an X-Wing private key, as the identity `me`
/// (hex), or as a bare key when `me` is absent.
#[wasm_bindgen(js_name = openSealed)]
pub fn open_sealed(bytes: &[u8], me: Option<String>, secret: &[u8]) -> R<JsValue> {
    let s = Sealed::decode(bytes).map_err(err)?;
    let me = me.as_deref().map(unhex).transpose()?;
    let dk = DecKey::from_secret(arr::<32>(secret, "an X-Wing secret")?);
    let o = envelopes::open(&s, me.as_ref(), &dk).map_err(err)?;
    let described = describe_act(&o.act, o.key.as_ref());
    to_js(&OpenedOut {
        act: o.act.encode(),
        key: o.key.map(|k| k.to_vec()),
        described,
    })
}

// ---------------------------------------------------------------- the verifier

/// The core library's verifier: holds the acts a client fetched, and judges
/// identity chains and acts from them alone (Identity, "Verification
/// procedures"). Nothing a relay says unsigned enters it.
#[wasm_bindgen]
pub struct Verifier {
    inner: chain::Verifier,
    held: Vec<Hash>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LinkOut {
    act: String,
    position: usize,
    how: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HomeOut {
    operator: Option<String>,
    hint: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ResolutionOut {
    identity: String,
    links: Vec<LinkOut>,
    /// Why the chain ends: "no-genesis", "unknown", "invalid", "end",
    /// "pending", "contested".
    stop: String,
    waiting: Vec<String>,
    contested: Vec<u64>,
    /// The state the latest counting act leaves.
    signing_key: Option<serde_bytes::ByteBuf>,
    chain_key_scheme: Option<u8>,
    chain_key_commit: Option<String>,
    homes: Vec<HomeOut>,
    /// The homes in force at each counting position, genesis first (same
    /// length as `links`): where a reader asks for that position (reading
    /// B2 of `docs/f272-build.md`), never every home ever named.
    homes_at: Vec<Vec<HomeOut>>,
    rule: Option<Vec<u64>>,
    /// The effective rule, in words.
    effective: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LatestOut {
    act: Option<String>,
    contested: bool,
    #[serde(with = "serde_bytes")]
    payload: Option<Vec<u8>>,
}

fn how(h: &How) -> String {
    match h {
        How::Genesis => "genesis".into(),
        How::Homes => "homes".into(),
        How::OwnSignatures => "own signatures".into(),
        How::Homeless { basis, final_ } => format!(
            "homeless ({}{})",
            match basis {
                chain::Basis::Escape => "escape",
                chain::Basis::Gone => "old homes gone",
                chain::Basis::OwnAttempt => "re-homed without audit",
            },
            if *final_ { ", final" } else { "" }
        ),
    }
}

#[wasm_bindgen]
impl Verifier {
    /// A verifier for the given Identity spec hash (`IDENTITY`; a test value
    /// until the freeze). Given the Money and Agreements spec hashes too, it can
    /// tell which acts may carry acknowledgements (F110); without them, an
    /// act of another specification carrying `acks` is unknown to it. Given
    /// the Envelopes and Text spec hashes, which every client holds (MICS,
    /// "Client conformance"), it decodes their acts strictly (Envelopes
    /// draft 10, rule 30; Text draft 8, rule 14; F295, F296) and shows a text
    /// or Envelopes act carrying `acks` as invalid without the Money and
    /// Agreements hashes (Fable's E5, the clients' half).
    #[wasm_bindgen(constructor)]
    pub fn new(
        identity_spec: &str,
        money_spec: Option<String>,
        agreements_spec: Option<String>,
        envelopes_spec: Option<String>,
        text_spec: Option<String>,
    ) -> R<Verifier> {
        let identity = unhex(identity_spec)?;
        let mut inner = match (money_spec, agreements_spec) {
            (Some(f), Some(l)) => chain::Verifier::with_mirs(identity, unhex(&f)?, unhex(&l)?),
            (None, None) => chain::Verifier::new(identity),
            _ => return Err(JsError::new("give both the Money and the Agreements spec hashes, or neither")),
        };
        inner = match (envelopes_spec, text_spec) {
            (Some(e), Some(t)) => inner.knowing_envelopes_and_text(unhex(&e)?, unhex(&t)?),
            (None, None) => inner,
            _ => return Err(JsError::new("give both the Envelopes and the Text spec hashes, or neither")),
        };
        Ok(Verifier { inner, held: vec![] })
    }

    /// Hold an act. Returns its id. A malformed act is refused; a validly
    /// shaped act with a bad signature is held and judged invalid.
    pub fn add(&mut self, bytes: &[u8]) -> R<String> {
        let a = Act::decode(bytes).map_err(err)?;
        let id = self.inner.add(a).map_err(err)?;
        if !self.held.contains(&id) {
            self.held.push(id);
        }
        Ok(hx(&id))
    }

    /// Hold a private act, opened with its content key.
    #[wasm_bindgen(js_name = addWithKey)]
    pub fn add_with_key(&mut self, bytes: &[u8], key: &[u8]) -> R<String> {
        let a = Act::decode(bytes).map_err(err)?;
        let k = arr::<32>(key, "a content key")?;
        let id = self.inner.add_with_key(a, Some(&k)).map_err(err)?;
        if !self.held.contains(&id) {
            self.held.push(id);
        }
        Ok(hx(&id))
    }

    /// Record that this client itself tried and failed to reach an operator's home.
    #[wasm_bindgen(js_name = failedToReach)]
    pub fn failed_to_reach(&mut self, operator: &str) -> R<()> {
        self.inner.failed_to_reach(unhex(operator)?);
        Ok(())
    }

    /// The home quorum of a counting rotation (Money rule 15, F180): the
    /// receipts the home rule in effect before it requires, each passing
    /// the receipt checks, per home operator, and how many operators are
    /// needed. `kind` is "own" (it counts on its own signatures: anchor the
    /// rotation itself), "homes", or "homeless" (the new homes' receipts,
    /// under the new home rule, F182); null where it is not a counting
    /// rotation. *The owner's client anchors these after a lock
    /// change (Money rule 15, F181).*
    pub fn quorum(&self, identity: &str, rotation: &str) -> R<JsValue> {
        #[derive(Serialize)]
        struct Out {
            kind: &'static str,
            need: u64,
            supports: Vec<Vec<String>>,
        }
        let q = self.inner.quorum(&unhex(identity)?, &unhex(rotation)?);
        to_js(&q.map(|q| match q {
            chain::Quorum::Own => Out { kind: "own", need: 1, supports: vec![vec![rotation.to_string()]] },
            chain::Quorum::Homeless { need, supports } => Out { kind: "homeless", need, supports: supports.iter().map(|s| s.iter().map(hx).collect()).collect() },
            chain::Quorum::Homes { need, supports } => Out { kind: "homes", need, supports: supports.iter().map(|s| s.iter().map(hx).collect()).collect() },
        }))
    }

    /// Which act counts at each position of an identity chain.
    pub fn resolve(&self, identity: &str) -> R<JsValue> {
        let res = self.inner.resolve(&unhex(identity)?);
        let (stop, waiting) = match &res.stop {
            Stop::NoGenesis => ("no-genesis", vec![]),
            Stop::GenesisUnknown => ("genesis-unknown", vec![]),
            Stop::GenesisInvalid => ("genesis-invalid", vec![]),
            Stop::End => ("end", vec![]),
            Stop::Pending(w) => ("pending", w.clone()),
            Stop::Contested(w) => ("contested", w.clone()),
            Stop::CannotTell(w) => ("unknown", w.clone()),
        };
        let latest = res.latest().map(|(_, s)| s.clone());
        to_js(&ResolutionOut {
            identity: hx(&res.identity),
            links: res
                .links
                .iter()
                .enumerate()
                .map(|(i, l)| LinkOut {
                    act: hx(&l.act),
                    position: i,
                    how: how(&l.how),
                })
                .collect(),
            stop: stop.into(),
            waiting: waiting.iter().map(hx).collect(),
            contested: res.contested.clone(),
            signing_key: latest
                .as_ref()
                .and_then(|s| s.signing_key.as_ref().map(|k| serde_bytes::ByteBuf::from(k.key.clone()))),
            chain_key_scheme: latest.as_ref().map(|s| match s.chain_key.scheme {
                Scheme::Founding(n) => n,
                Scheme::Spec(_) => 0,
            }),
            chain_key_commit: latest.as_ref().map(|s| hx(&s.chain_key.commit)),
            homes: latest
                .as_ref()
                .map(|s| {
                    s.homes
                        .iter()
                        .map(|h| HomeOut {
                            operator: h.operator.as_ref().map(hx),
                            hint: h.hint.clone(),
                        })
                        .collect()
                })
                .unwrap_or_default(),
            homes_at: res
                .states
                .iter()
                .map(|s| {
                    s.homes
                        .iter()
                        .map(|h| HomeOut {
                            operator: h.operator.as_ref().map(hx),
                            hint: h.hint.clone(),
                        })
                        .collect()
                })
                .collect(),
            rule: latest.as_ref().and_then(|s| {
                s.rule.map(|r| match r {
                    HomeRule::Authoritative(i) => vec![0, i],
                    HomeRule::Threshold(k) => vec![1, k],
                })
            }),
            effective: latest.as_ref().map(|s| format!("{:?}", s.effective())),
        })
    }

    /// Whose offer a price tag is (Money rule 18), as a verifier reading
    /// Money and Envelopes tells it: "counts" (on a bare bake, its
    /// uploader's), "nobody's offer", or "unknown" (not held, or under a
    /// publication, which Agreements judges). `null` for no price tag held.
    #[wasm_bindgen(js_name = priceTag)]
    pub fn price_tag(&self, act: &str) -> R<Option<String>> {
        Ok(self.inner.price_tag(&unhex(act)?).map(|(_, c)| match c {
            mor_core::chain::TagCount::Counts => "counts".into(),
            mor_core::chain::TagCount::Nobodys(_) => "nobody's offer".into(),
            mor_core::chain::TagCount::Unknown(_) => "unknown".into(),
        }))
    }

    /// Who uploaded a bake, as a verifier reading Money and Envelopes tells
    /// it (Money, "Only identities have payee pointers"): the signer's
    /// identity hash, or "unknown" where the bake names another chain, a
    /// collective's perhaps, which a Money-only wallet refuses to tip.
    /// `null` for no bake held.
    #[wasm_bindgen(js_name = bakeUploader)]
    pub fn bake_uploader(&self, bake: &str) -> R<Option<String>> {
        Ok(self.inner.bake_uploader(&unhex(bake)?).map(|u| match u {
            mor_core::chain::Uploader::Signer(h) => hx(&h),
            mor_core::chain::Uploader::Unknown(_) => "unknown".into(),
        }))
    }

    /// The standing of an act held: "valid", "disputed", "void", "pending",
    /// "invalid", "unknown", or "scoped" (signed with a key a higher MIR's
    /// act installs, a grant key: Agreements judge it, F128).
    pub fn status(&self, act: &str) -> R<String> {
        Ok(match self.inner.status(&unhex(act)?) {
            Status::Valid => "valid",
            Status::Disputed => "disputed",
            Status::Void => "void",
            Status::Pending => "pending",
            Status::Invalid => "invalid",
            Status::Unknown => "unknown",
            Status::NotCounting => "not counting",
            Status::Scoped => "scoped",
        }
        .into())
    }

    /// An identity's succession (Identity draft 13, section 8, F300):
    /// `{ state, rotation, successor, confirmation }`, `state` one of
    /// "none", "declared" (shown as declared, never followed), "confirmed"
    /// (followed), "unknown" (a confirmation held whose status cannot be
    /// told), "elsewhere" (another protocol's, confirmed as its link cMIP
    /// says).
    pub fn succession(&self, identity: &str) -> R<JsValue> {
        #[derive(Serialize)]
        struct Out {
            state: &'static str,
            rotation: Option<String>,
            successor: Option<String>,
            confirmation: Option<String>,
        }
        let o = match self.inner.succession(&unhex(identity)?) {
            chain::SuccessionSeen::None => Out { state: "none", rotation: None, successor: None, confirmation: None },
            chain::SuccessionSeen::Declared { rotation, successor } => Out { state: "declared", rotation: Some(hx(&rotation)), successor: Some(hx(&successor)), confirmation: None },
            chain::SuccessionSeen::Confirmed { rotation, successor, confirmation } => Out { state: "confirmed", rotation: Some(hx(&rotation)), successor: Some(hx(&successor)), confirmation: Some(hx(&confirmation)) },
            chain::SuccessionSeen::Unknown { rotation, successor } => Out { state: "unknown", rotation: Some(hx(&rotation)), successor: Some(hx(&successor)), confirmation: None },
            chain::SuccessionSeen::Elsewhere { rotation, successor } => Out { state: "elsewhere", rotation: Some(hx(&rotation)), successor: Some(format!("{}:{}", successor.protocol, hex::encode(&successor.identifier))), confirmation: None },
        };
        to_js(&o)
    }

    /// The standing of an act for everything binding (keeper records,
    /// payments, discharge of debts, agreements, forks, closings): as
    /// `status`, except "unknown" where the answer rests on this client's
    /// own failed attempts to reach homes ("re-homed without audit") or on
    /// what it found at homes (`foundAtHome`), until it no longer does
    /// (Identity, the sentence after rule 17, F153, F159).
    /// Reading and following an identity use `status`.
    #[wasm_bindgen(js_name = bindingStatus)]
    pub fn binding_status(&self, act: &str) -> R<String> {
        Ok(match self.inner.binding_status(&unhex(act)?) {
            Status::Valid => "valid",
            Status::Disputed => "disputed",
            Status::Void => "void",
            Status::Pending => "pending",
            Status::Invalid => "invalid",
            Status::Unknown => "unknown",
            Status::NotCounting => "not counting",
            Status::Scoped => "scoped",
        }
        .into())
    }

    /// Record that this client found the act, in its sealed form, at the
    /// home operated by `home` (the operator's identity hash; for a
    /// self-hosted home, the identity itself). A private link act counts
    /// only if found at a home its signer's chain names at its binding;
    /// otherwise it is unknown, never invalid. What was found is this
    /// client's own input: `bindingStatus` shows an answer resting on it
    /// as unknown (Identity, "The envelope", F152, F159).
    #[wasm_bindgen(js_name = foundAtHome)]
    pub fn found_at_home(&mut self, act: &str, home: &str) -> R<()> {
        self.inner.found_at_home(unhex(act)?, unhex(home)?);
        Ok(())
    }

    /// A link between two MOR identities as the act `seenBy` sees it
    /// (Identity rules 23 and 24, F152): "not linked", "linked", "ended"
    /// (`seenBy` holds a termination in its history) or "unknown".
    pub fn link(&self, claim: &str, seen_by: &str) -> R<String> {
        Ok(match self.inner.link(&unhex(claim)?, &unhex(seen_by)?) {
            chain::LinkSeen::NotLinked => "not linked",
            chain::LinkSeen::Linked { .. } => "linked",
            chain::LinkSeen::Ended { .. } => "ended",
            chain::LinkSeen::Unknown => "unknown",
        }
        .into())
    }

    /// The routes act (Identity type 3) or encryption-key act (Envelopes type
    /// 4) that counts for an identity: its valid acts of that spec and type,
    /// followed from version 1 (Identity, "Routes"; Envelopes, "Encryption
    /// key"). Returns the act, whether the chain is contested past it, and
    /// its payload as CBOR.
    pub fn latest(&self, identity: &str, spec: &str, type_: u32) -> R<JsValue> {
        let id = unhex(identity)?;
        let spec = unhex(spec)?;
        let mut entries = vec![];
        for h in &self.held {
            let Some(held) = self.inner.get(h) else {
                continue;
            };
            if held.act.outside.signer != Some(id)
                || held.inside.spec != spec
                || held.inside.type_ != type_ as u64
            {
                continue;
            }
            if self.inner.status(h) != Status::Valid {
                continue;
            }
            let fields: Vec<(u64, &Value)> = held
                .inside
                .payload
                .iter()
                .filter_map(|(k, v)| match k {
                    Value::Uint(n) => Some((*n, v)),
                    _ => None,
                })
                .collect();
            let version = match (
                fields.iter().find(|f| f.0 == 0),
                fields.iter().find(|f| f.0 == 1),
            ) {
                (Some((_, Value::Uint(n))), prev) => Version {
                    version: *n,
                    previous: match prev {
                        Some((_, Value::Bytes(b))) => b.as_slice().try_into().ok(),
                        _ => None,
                    },
                },
                _ => continue,
            };
            // Only acts whose payload decodes in the type's shape take part.
            let ok = match type_ {
                3 => Routes::decode(&held.inside.payload).is_ok(),
                4 => EncryptionKey::decode(&held.inside.payload).is_ok(),
                _ => {
                    return Err(err(
                        "versioned chains are routes (3) and encryption keys (4)",
                    ))
                }
            };
            if ok {
                entries.push((*h, version));
            }
        }
        let l = envelopes::latest(&entries);
        let payload = l
            .act
            .and_then(|a| self.inner.get(&a))
            .map(|h| cbor::encode(&Value::Map(h.inside.payload.clone())));
        to_js(&LatestOut {
            act: l.act.as_ref().map(hx),
            contested: l.contested,
            payload,
        })
    }

    /// Where to look for an act a reference names beside this signer
    /// (Envelopes draft 9, rule 20, F272): its outbox routes that count,
    /// then the homes in force at its latest position. Hints, each once.
    pub fn places(&self, signer: &str) -> R<Vec<String>> {
        Ok(self.inner.places(&unhex(signer)?))
    }

    /// Every act held, by id.
    pub fn held(&self) -> Vec<String> {
        self.held.iter().map(hx).collect()
    }
}

// ---------------------------------------------------------------- Agreements (Agreements draft 7)

/// An Agreements error, with a stable code before its words (`agreements/check: ...`), so
/// that clients read the code and never match the wording.
fn lerr(e: agreements::AgreementsError) -> JsError {
    JsError::new(&format!("law/{}: {e}", e.code()))
}

/// The six MIRs' spec hashes, the layers each extension declares
/// (Development field 10, read by the caller from the specifications it
/// holds), and each keeper operator's records in order (Agreements type 2 is still
/// open, so a client states what it holds).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SpecsIn {
    identity: String,
    envelopes: String,
    text: String,
    money: String,
    agreements: String,
    development: String,
    /// Superseded by `extensions` (F436's R38): layers a caller states
    /// for an extension it gives no specification of. An extension listed
    /// in `extensions` is read from its bytes, whatever is stated here.
    #[serde(default)]
    ext_layers: std::collections::BTreeMap<String, Vec<u64>>,
    /// The extensions' specifications the client holds, each one's content,
    /// hex: the layers each declares (Development field 10) are read from
    /// its bytes, and its spec hash is the hash of the content (F436's R38:
    /// field 10 is the specification's, never the calling app's word).
    #[serde(default)]
    extensions: Vec<String>,
    /// The Modules' specifications the client holds, each one's content,
    /// hex: a fee payout's receiver is checked against the identity each
    /// names as paid (Development field 7), or its creator (F436's R13).
    #[serde(default)]
    modules: Vec<String>,
    #[serde(default)]
    keeper_logs: std::collections::BTreeMap<String, Vec<String>>,
    /// The rail Modules the client adopted: each one's specification
    /// content, hex (Development draft 10, Part three). Its kind and what
    /// its proof binds, fields 11 and 13, are read from it (F301), and its
    /// spec hash is the hash of the content; one that is no specification
    /// of a rail Module is refused (F323).
    #[serde(default)]
    rails: Vec<String>,
    /// Receipts and claims whose rail proof the client checked under the
    /// payment cMIP and found not to carry the commitment recomputed from
    /// them (F131, IT3): wrong receipts, counting for nothing.
    #[serde(default)]
    rail_invalid: Vec<String>,
    /// Receipts and claims whose rail proof the client checked under the
    /// payment cMIP and found valid (Money rules 2 and 4), with where the
    /// proof says the payment was paid: `[act, paid-to act, vault entry]`,
    /// the payee-pointer act (entry null) or the genesis or rotation
    /// declaring the vault entry it was paid to. The rail's answer, a fact
    /// the client states: the core reads no rail. Round 3: a vow's sales
    /// are read from the buyers' claims with it (rule 13).
    #[serde(default)]
    rail_valid: Vec<(String, String, Option<u64>)>,
    /// What "the same payment" is (Money rule 12, F380): pairs `[proof,
    /// payment]`, a receipt's or claim's proof (field 1) and the payment
    /// its rail Module says it is (the payment cMIP's `payment`), as the
    /// client read them. Two records are one payment only where both are
    /// listed with one payment; where an answer rests on a record not
    /// listed, it is unknown (an error coded `law/payment-unstated`),
    /// whether the proofs' bytes match or not.
    #[serde(default)]
    rail_payments: Vec<(String, String)>,
    /// Absence proof (Agreements rule 51, F172): pairs `[declaration, act]`, an
    /// abandonment declaration and the record or clone using it, that the
    /// absence-proof cMIP its clause names (key 3) accepted, as the client
    /// read that cMIP's answer. Under such a clause a declaration counts
    /// only where listed; with none, it is the authority's judgment.
    #[serde(default)]
    absence_accepted: Vec<(String, String)>,
    /// The specifications the client read as the relay transport cMIP,
    /// draft 3 or later, whose act type 0 is a relay's delivery record
    /// (F184): where listed, the object the record names is checked against
    /// the payment's. Any act offered as evidence for a role share counts
    /// only where the payer the payment commits to acknowledges it,
    /// whether listed or not (Agreements rules 19, 22; QG3, F193, F194).
    #[serde(default)]
    delivery_records: Vec<String>,
    /// The chain of judgment (Agreements rule 34a; QG4; F246, per question,
    /// never per party): pairs `[question, judge]` whose stage on that
    /// question has passed on the agreement's time reference with no answer
    /// of theirs, as the client read that time reference; for a deal's fork,
    /// the question is the fork's reference, the version the settlement
    /// requests name.
    #[serde(default)]
    judges_lapsed: Vec<(String, String)>,
    /// Judges' settlements the time reference places before their link's
    /// stage opened (F246: a settlement outside its link's active window
    /// counts for nothing), as the client read that time reference.
    #[serde(default)]
    settled_out_of_turn: Vec<String>,
    /// Notices to a payer owed money back (Agreements type 24; F197) whose
    /// deadline has passed on their time reference with no address given,
    /// as the client read that time reference.
    #[serde(default)]
    notices_lapsed: Vec<String>,
    /// A grant's limits (Agreements rule 80, grant fields 3 and 4; F320,
    /// F345): pairs `[act, within]` for acts signed with a grant key whose
    /// grant carries limits, `within` as the client read the grant's limits
    /// cMIP (a cap per act, an expiry against its clock). Listed true, the
    /// act lies within them; false, outside them, not backed, the grant
    /// quiet. Not listed, whether it lies within them is unknown.
    #[serde(default)]
    grant_limits: Vec<(String, bool)>,
}

impl SpecsIn {
    fn mirs(&self) -> R<agreements::Mirs> {
        Ok(agreements::Mirs {
            identity: unhex(&self.identity)?,
            envelopes: unhex(&self.envelopes)?,
            text: unhex(&self.text)?,
            money: unhex(&self.money)?,
            agreements: unhex(&self.agreements)?,
            development: unhex(&self.development)?,
        })
    }

    fn ext(&self) -> R<std::collections::BTreeMap<Hash, Vec<u64>>> {
        let mut out: std::collections::BTreeMap<Hash, Vec<u64>> = self
            .ext_layers
            .iter()
            .map(|(k, v)| Ok((unhex(k)?, v.clone())))
            .collect::<R<_>>()?;
        for e in &self.extensions {
            let content = hex::decode(e).map_err(err)?;
            let spec = mor_core::development::Spec::decode(&content, &Default::default()).map_err(err)?;
            out.insert(mor_core::development::Spec::hash_of(&content), spec.layers.unwrap_or_default());
        }
        Ok(out)
    }

    fn view<'a>(&self, v: &'a chain::Verifier) -> R<agreements::AgreementsView<'a>> {
        let mut view = agreements::AgreementsView::new(v, self.mirs()?).with_control(mor_control::held());
        view.ext_layers = self.ext()?;
        for m in &self.modules {
            let content = hex::decode(m).map_err(err)?;
            if let Some((h, to)) = agreements::AgreementsView::fee_payee_from(&content) {
                view.fee_payees.insert(h, to);
            }
        }
        for (k, log) in &self.keeper_logs {
            view.keeper_logs
                .insert(unhex(k)?, log.iter().map(|x| unhex(x)).collect::<R<_>>()?);
        }
        for r in &self.rails {
            let content = hex::decode(r).map_err(err)?;
            let spec = mor_core::development::Spec::decode(&content, &Default::default()).map_err(err)?;
            let rail = spec.rail.ok_or_else(|| err("a rail Module's specification carries fields 11 and 13 (F301)"))?;
            view.rails.insert(mor_core::development::Spec::hash_of(&content), rail);
        }
        for r in &self.rail_invalid {
            view.rail_invalid.insert(unhex(r)?);
        }
        for (a, at, entry) in &self.rail_valid {
            let at = unhex(at)?;
            view.rail_valid.insert(unhex(a)?, match entry {
                Some(i) => money::PaidAt::VaultEntry(at, *i),
                None => money::PaidAt::Flow(at),
            });
        }
        for (proof, payment) in &self.rail_payments {
            view.payments.insert(hex::decode(proof).map_err(err)?, hex::decode(payment).map_err(err)?);
        }
        for (d, by) in &self.absence_accepted {
            view.absence_accepted.insert((unhex(d)?, unhex(by)?));
        }
        for r in &self.delivery_records {
            view.delivery_records.insert(unhex(r)?);
        }
        for (r, j) in &self.judges_lapsed {
            view.judges_lapsed.insert((unhex(r)?, unhex(j)?));
        }
        for x in &self.settled_out_of_turn {
            view.settled_out_of_turn.insert(unhex(x)?);
        }
        for n in &self.notices_lapsed {
            view.notices_lapsed.insert(unhex(n)?);
        }
        for (a, within) in &self.grant_limits {
            view.grant_limits.insert(unhex(a)?, *within);
        }
        Ok(view)
    }
}

fn specs_of(v: JsValue) -> R<SpecsIn> {
    from_js(v)
}

/// Move a terms payload's legacy fields 20, 30, 32 and 34 (the areas, their
/// words, the holders' rules, an issuance's offer) into field 35, naming the
/// default control cMIP with them as its parameters (Agreements rule 99), and
/// return the payload as CBOR. A collective's terms carrying none of them get
/// field 35 with empty parameters; terms that are no collective's are
/// returned as they came. A migration aid for clients that built field 34.
#[wasm_bindgen(js_name = agreementsControlPack)]
pub fn agreements_control_pack(payload: &[u8]) -> R<Vec<u8>> {
    let m = payload_of(payload)?;
    let collective = m.iter().any(|(k, _)| *k == Value::Uint(12));
    if !collective || m.iter().any(|(k, _)| *k == Value::Uint(35)) {
        return Ok(cbor::encode(&Value::Map(m)));
    }
    let (params, mut rest): (Vec<_>, Vec<_>) = m.into_iter().partition(|(k, _)| matches!(k, Value::Uint(20 | 30 | 32 | 34)));
    rest.push((Value::Uint(35), Value::Array(vec![Value::Bytes(mor_control::cmip().to_vec()), Value::Map(params)])));
    rest.sort_by(|a, b| cbor::encode(&a.0).cmp(&cbor::encode(&b.0)));
    Ok(cbor::encode(&Value::Map(rest)))
}

/// The default control cMIP's hash (its stand-in, test data): the `spec` of
/// its own acts, the issuance offer (type 26), the proxy (type 27) and the
/// revocation of a proxy (type 28), which are no Agreements types since
/// Agreements draft 19 (rule 99), and the cMIP field 35 names.
#[wasm_bindgen(js_name = agreementsControlCmip)]
pub fn agreements_control_cmip() -> String {
    hx(&mor_control::cmip())
}

/// A collective's control model's query answer (Agreements rule 99,
/// `query-answer`), as CBOR, for terms given as CBOR, read through the
/// models the binding holds (the default control cMIP): its areas (key 0),
/// each stake's holders' rule (key 1), and each act type it gives a power by
/// share with that power (key 2; empty under the default cMIP), so that a
/// client can show founders who acts on what, Money first. Throws where the
/// terms name no control model, or one the binding does not hold.
#[wasm_bindgen(js_name = agreementsQueryAnswer)]
pub fn agreements_query_answer(payload: &[u8]) -> R<Vec<u8>> {
    let t = mor_control::decode(&payload_of(payload)?).map_err(lerr)?;
    let Some(c) = &t.control else { return Err(JsError::new("agreements/no-model: the terms name no control model")) };
    let held = mor_control::held();
    let Some((_, m)) = held.iter().find(|(h, _)| *h == c.cmip) else { return Err(JsError::new("agreements/missing: a control model the binding does not hold")) };
    Ok(cbor::encode(&agreements::control::query_answer(&t, m.as_ref())))
}

/// A control model's answer, given as CBOR in Agreements rule 99's format,
/// as the rule reads it: "overreaching", "refused", "unknown", "an act, no
/// area", "an act, area N" or "a clone". Throws only on bytes that are no
/// CBOR item.
#[wasm_bindgen(js_name = agreementsControlAnswer)]
pub fn agreements_control_answer(answer: &[u8]) -> R<String> {
    let v = cbor::decode(answer).map_err(|e| JsError::new(&format!("cbor: {e:?}")))?;
    Ok(agreements::control::answer_reading(&v))
}

/// Check a terms payload (Agreements type 0), given as CBOR: its format and every
/// check that needs no other act (key grammar, areas, judges, F105 for
/// founding terms). Throws `agreements/<code>: <why>`.
#[wasm_bindgen(js_name = checkTerms)]
pub fn check_terms(payload: &[u8], specs: JsValue) -> R<()> {
    let s = specs_of(specs)?;
    let t = mor_control::decode(&payload_of(payload)?).map_err(lerr)?;
    t.check(&s.mirs()?).map_err(lerr)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VowSaleOut {
    act: String,
    offer: String,
    buyer: String,
    state: String,
    by: Vec<String>,
    evidence: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct VowOut {
    name: String,
    signer: String,
    void: bool,
    versions: Vec<String>,
    latest: Vec<String>,
    words: Vec<String>,
    offers: Vec<String>,
    sales: Vec<VowSaleOut>,
    unsigned: Vec<String>,
    /// Payments whose place among the sales rests on whether two records
    /// whose payment is not stated are one payment (Money rule 12).
    unknown: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HoldingOut {
    /// "one", "shares" or "custodian".
    form: String,
    holder: Option<String>,
    threshold: Option<u64>,
    members: Option<Vec<String>>,
    custodian: Option<String>,
    grant: Option<String>,
}

fn holding_out(h: &agreements::Holding) -> HoldingOut {
    let mut o = HoldingOut {
        form: String::new(),
        holder: None,
        threshold: None,
        members: None,
        custodian: None,
        grant: None,
    };
    match h {
        agreements::Holding::One(x) => {
            o.form = "one".into();
            o.holder = Some(hx(x));
        }
        agreements::Holding::Shares { threshold, members } => {
            o.form = "shares".into();
            o.threshold = Some(*threshold);
            o.members = Some(members.iter().map(hx).collect());
        }
        agreements::Holding::Custodian { custodian, grant } => {
            o.form = "custodian".into();
            o.custodian = Some(hx(custodian));
            o.grant = Some(hx(grant));
        }
    }
    o
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RecoveryOut {
    /// "custodian" or "escrow".
    form: String,
    custodian: Option<String>,
    grant: Option<String>,
    authority: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GrammarOut {
    chain_key: HoldingOut,
    recovery: Option<RecoveryOut>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AbandonmentOut {
    /// "named" (an identity) or "others" (a threshold of the other parties).
    authority: String,
    identity: Option<String>,
    threshold: Option<u64>,
    outcomes: Vec<u64>,
    /// Key 3: the absence-proof cMIP standing between the authority's word
    /// and the party's stake, if the clause names one (F172).
    proof: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HoldersEntryOut {
    stake: u64,
    /// "all" (every holder) or "share".
    rule: RuleOut,
    /// A standing waiver of pre-emption (rule 96, F328).
    waived: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SuccessionOut {
    party: String,
    stakes: Option<Vec<(String, u64)>>,
    /// Seat successors, with no voting weight (Agreements draft 14, F328).
    seats: Option<Vec<String>>,
    entry: Option<u64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct KindOut {
    /// "layer" or "type".
    form: String,
    layer: Option<u64>,
    spec: Option<String>,
    #[serde(rename = "type")]
    type_: Option<u64>,
}

fn kind_out(k: &agreements::Kind) -> KindOut {
    match k {
        agreements::Kind::Layer(l) => KindOut {
            form: "layer".into(),
            layer: Some(*l),
            spec: None,
            type_: None,
        },
        agreements::Kind::Type { spec, type_ } => KindOut {
            form: "type".into(),
            layer: None,
            spec: Some(hx(spec)),
            type_: Some(*type_),
        },
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FieldRefOut {
    /// "field" or "task".
    form: String,
    number: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AreaOut {
    id: u64,
    name: String,
    holders: Vec<String>,
    threshold: u64,
    kinds: Vec<KindOut>,
    fields: Vec<FieldRefOut>,
    /// Key 6 (F353, draft 16): the cMIP judging limits on its holders' keys,
    /// and its parameters as deterministic CBOR in hex.
    limits_cmip: Option<String>,
    limits: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PowerOut {
    /// "constitutional", "clone", "area", "plan", "judicial" or "holders"
    /// (draft 14, F307: `area` then names the stake).
    form: String,
    area: Option<u64>,
    party: Option<String>,
}

fn power_out(p: &agreements::Power) -> PowerOut {
    let (form, area, party) = match p {
        agreements::Power::Constitutional => ("constitutional", None, None),
        agreements::Power::Clone => ("clone", None, None),
        agreements::Power::Area(a) => ("area", Some(*a), None),
        agreements::Power::Plan(h) => ("plan", None, Some(hx(h))),
        agreements::Power::Judicial => ("judicial", None, None),
        // The stake's holders' rule (F307): `area` carries the stake's index.
        agreements::Power::Holders(s) => ("holders", Some(*s), None),
        // A layer's rule (field 19): `area` carries the layer.
        agreements::Power::Layer(l) => ("layer", Some(*l), None),
    };
    PowerOut {
        form: form.into(),
        area,
        party,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MarkOut {
    power: PowerOut,
    signers: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProblemOut {
    /// "shape", "unsupported", "check", "missing" or "unsettled".
    code: String,
    text: String,
}

fn problem(e: &agreements::AgreementsError) -> ProblemOut {
    ProblemOut {
        code: e.code().into(),
        text: e.to_string(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TermsOut {
    parties: Vec<String>,
    text: String,
    cmips: Vec<(u64, String)>,
    keepers: Option<(Vec<String>, RuleOut)>,
    /// Founding terms: the signing rule (field 4).
    signing: Option<RuleOut>,
    /// A clone: its mark (field 4), each power claimed and its signers.
    mark: Option<Vec<MarkOut>>,
    clone: RuleOut,
    /// The constitutional change rule (field 18); null: every party.
    constitutional: Option<RuleOut>,
    /// Who acts for the collective in each layer (field 19): layer 1 to 5,
    /// each with its rule.
    layers: Vec<(u64, RuleOut)>,
    /// The areas finer than a layer (field 34).
    areas: Vec<AreaOut>,
    /// Each area's own words, by id.
    area_words: Vec<(u64, String)>,
    /// The time reference's cMIP; its parameters are that cMIP's to read.
    time: Option<String>,
    abandonment: Option<AbandonmentOut>,
    parent: Option<String>,
    grammar: Option<GrammarOut>,
    arbitrators: Option<Vec<String>>,
    /// The target (field 33): `["claim", hash]` or `["collective", null]`;
    /// null for terms that own nothing.
    target: Option<(String, Option<String>)>,
    extensions: Option<Vec<String>>,
    succession: Option<Vec<SuccessionOut>>,
    /// Stakes (field 7): each object, and its holders' shares in millionths;
    /// null names this collective (S1).
    stakes: Vec<StakeOut>,
    /// The departed members entry (field 22): who left (N5).
    departed: Vec<String>,
    /// The chain of judgment (field 21): each judge ("task N", or an
    /// identity), and those that take over with their periods, each one
    /// hash in a one-element list. The split service left the chain (F249,
    /// F250): its backups are `backups`.
    chain: Vec<(String, Vec<(Vec<String>, u64)>)>,
    /// Forked from (field 23): the original collective, a back-link (N4).
    forked_from: Option<String>,
    /// The release rule (field 24); null: every holder. Counted by share
    /// since draft 14 (F308): "all", "share" or "named".
    release_rule: Option<RuleOut>,
    /// The holders' rules, per stake (field 30; F307, F328).
    holders_rules: Option<Vec<HoldersEntryOut>>,
    /// The transfers a deal's clone counts (field 31; F316).
    transfers_counted: Option<Vec<String>>,
    /// The issuance offer an issuance follows, or "waived" (field 32; F309, F328).
    issues_under: Option<String>,
    /// In a deal's clone settling a fork, every tip it discards (field 26,
    /// F186; a list since QF3, F190); null otherwise.
    settles: Option<Vec<String>>,
    /// In a deal, the judge that settles its forks, one of field 13 (field
    /// 27, QF2, F190); null: none does.
    fork_judge: Option<String>,
    /// The refund terms (field 17, F219); null if absent.
    refund: Option<RefundOut>,
    /// Why the terms fail the checks that need no other act, or null.
    problem: Option<ProblemOut>,
}

/// A share of the split plan (field 8): its kind ("stake", "role",
/// "receiver" or "metric"), what it names, and its part.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlanShareOut {
    kind: String,
    stake: Option<u64>,
    role: Option<String>,
    receiver: Option<String>,
    metric: Option<u64>,
    part: u64,
}

/// The largest rail fee a payout may lose (plan key 6): in millionths of
/// the payout, or an absolute amount in a unit.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MaxFeeOut {
    /// "millionths" or "absolute" ("unread" never: the core refuses any other).
    form: String,
    value: u64,
    unit: Option<String>,
}

/// The split plan (terms field 8) as `readTerms` shows it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PlanOut {
    shares: Vec<PlanShareOut>,
    /// The split cMIP that computes the amounts (key 1).
    cmip: String,
    /// What happens to a role share nobody fills (key 3, F218): "stakes",
    /// "held-open" or "to", with `unfilledTo`.
    unfilled: String,
    unfilled_to: Option<String>,
    /// Shares taken off the top, by index in `shares` (key 4).
    top: Vec<u64>,
    /// Key 5: the split service bears each payout's rail fee; else each receiver.
    service_bears_rail_fees: bool,
    /// Key 6: null where the plan states no maximum.
    max_rail_fee: Option<MaxFeeOut>,
    /// The metrics' modules and measurers (key 8, rule 28).
    metrics: Vec<(String, String)>,
    /// The fees it names (key 9), as `publicationPayload` takes them.
    fees: Vec<publication_js::FeeIn>,
}

/// Refund terms (field 17, F219): the fixed point on the time reference past
/// which a refund owed is ended; a number where the point is one, else null
/// (the time reference's cMIP reads it).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RefundOut {
    until: Option<u64>,
}

/// A stake as `readTerms` shows it: its object and holders, null for this
/// collective (S1).
type StakeOut = (Option<String>, Vec<(Option<String>, u64)>);

/// Read a terms payload (Agreements type 0) as the core library decodes it, field
/// by field, so a client can say in plain words what signing it means from
/// the exact bytes that are signed (Agreements rule 4a). Throws if the payload is
/// not terms in Agreements' format, or uses a field whose format is still open;
/// `problem` says why terms in the format still fail Agreements' checks.
#[wasm_bindgen(js_name = readTerms)]
pub fn read_terms(payload: &[u8], specs: JsValue) -> R<JsValue> {
    let s = specs_of(specs)?;
    let t = mor_control::decode(&payload_of(payload)?).map_err(lerr)?;
    let hs = |v: &Vec<Hash>| v.iter().map(hx).collect::<Vec<_>>();
    let pairs = |v: &Vec<(Hash, u64)>| v.iter().map(|(h, n)| (hx(h), *n)).collect::<Vec<_>>();
    to_js(&TermsOut {
        parties: hs(&t.parties),
        text: t.text.clone(),
        cmips: t.cmips.iter().map(|(n, h)| (*n, hx(h))).collect(),
        keepers: t
            .keepers
            .as_ref()
            .map(|k| (hs(&k.operators), rule_out(&k.rule))),
        signing: match &t.field4 {
            agreements::Field4::Rule(r) => Some(rule_out(r)),
            _ => None,
        },
        mark: t.field4.mark().map(|m| {
            m.iter()
                .map(|e| MarkOut {
                    power: power_out(&e.power),
                    signers: hs(&e.signers),
                })
                .collect()
        }),
        clone: rule_out(&t.clone),
        constitutional: t.constitutional.as_ref().map(rule_out),
        layers: t.layers.iter().flatten().map(|(l, r)| (*l, rule_out(r))).collect(),
        areas: t
            .areas()
            .iter()
            .map(|a| AreaOut {
                id: a.id,
                name: a.name.clone(),
                holders: hs(&a.holders),
                threshold: a.threshold,
                kinds: a.kinds.iter().flatten().map(kind_out).collect(),
                fields: a
                    .fields
                    .iter()
                    .flatten()
                    .map(|f| match f {
                        agreements::FieldRef::Field(n) => FieldRefOut {
                            form: "field".into(),
                            number: *n,
                        },
                        agreements::FieldRef::Task(n) => FieldRefOut {
                            form: "task".into(),
                            number: *n,
                        },
                    })
                    .collect(),
                limits_cmip: a.limits.as_ref().map(|(c, _)| hx(c)),
                limits: a.limits.as_ref().map(|(_, l)| hex::encode(cbor::encode(l))),
            })
            .collect(),
        area_words: t.area_words.clone().unwrap_or_default(),
        time: t.time.as_ref().map(|(h, _)| hx(h)),
        abandonment: t.abandonment.as_ref().map(|a| {
            let (authority, identity, threshold) = match &a.authority {
                agreements::Authority::Named(h) => ("named", Some(hx(h)), None),
                agreements::Authority::Others(k) => ("others", None, Some(*k)),
            };
            AbandonmentOut {
                authority: authority.into(),
                identity,
                threshold,
                outcomes: a.outcomes.clone(),
                proof: a.proof.as_ref().map(|(h, _)| hx(h)),
            }
        }),
        parent: t.parent.as_ref().map(hx),
        grammar: t.grammar.as_ref().map(|g| GrammarOut {
            chain_key: holding_out(&g.chain_key),
            recovery: g.recovery.as_ref().map(|r| match r {
                agreements::Recovery::Custodian { custodian, grant } => RecoveryOut {
                    form: "custodian".into(),
                    custodian: Some(hx(custodian)),
                    grant: Some(hx(grant)),
                    authority: None,
                },
                agreements::Recovery::Escrow { authority } => RecoveryOut {
                    form: "escrow".into(),
                    custodian: None,
                    grant: None,
                    authority: Some(hx(authority)),
                },
            }),
        }),
        arbitrators: t.arbitrators.as_ref().map(hs),
        target: t.target.map(|x| match x {
            agreements::Target::Claim(c) => ("claim".to_string(), Some(hx(&c))),
            agreements::Target::Collective => ("collective".to_string(), None),
        }),
        extensions: t.extensions.as_ref().map(hs),
        succession: t.succession.as_ref().map(|s| {
            s.iter()
                .map(|p| SuccessionOut {
                    party: hx(&p.party),
                    stakes: p.stakes.as_ref().map(pairs),
                    seats: p.seats.as_ref().map(|v| v.iter().map(hx).collect()),
                    entry: p.entry,
                })
                .collect()
        }),
        stakes: t
            .stakes
            .iter()
            .flatten()
            .map(|x| (x.object.id().map(hx), x.holders.iter().map(|(h, n)| (h.id().map(hx), *n)).collect()))
            .collect(),
        departed: t.departed.iter().flatten().map(hx).collect(),
        chain: t
            .chain
            .iter()
            .flatten()
            .map(|l| {
                let j = match &l.judge {
                    agreements::Judge::Task(n) => format!("task {n}"),
                    agreements::Judge::Identity(h) => hx(h),
                };
                (j, l.next.iter().map(|(t, p)| (vec![hx(t)], *p)).collect())
            })
            .collect(),
        forked_from: t.forked_from.as_ref().map(hx),
        release_rule: t.release_rule.as_ref().map(release_rule_out),
        holders_rules: t.holders_rules.as_ref().map(|v| {
            v.iter()
                .map(|e| HoldersEntryOut {
                    stake: e.stake,
                    rule: release_rule_out(&agreements::ReleaseRule::Holders(e.rule.clone())),
                    waived: e.waived,
                })
                .collect()
        }),
        transfers_counted: t.transfers_counted.as_ref().map(|x| x.iter().map(hx).collect()),
        issues_under: t.issues_under.as_ref().map(|x| match x {
            agreements::IssuesUnder::Offer(h) => hx(h),
            agreements::IssuesUnder::Waived => "waived".into(),
        }),
        settles: t.settles.as_ref().map(|x| x.iter().map(hx).collect()),
        fork_judge: t.fork_judge.as_ref().map(hx),
        refund: t.refund.as_ref().map(|r| RefundOut {
            until: match &r.until {
                Value::Uint(n) => Some(*n),
                _ => None,
            },
        }),
        problem: t.check(&s.mirs()?).err().map(|e| problem(&e)),
    })
}

pub(crate) fn plan_out(p: &agreements::SplitPlan) -> PlanOut {
    let share = |kind: &str, part: u64| PlanShareOut {
        kind: kind.into(),
        stake: None,
        role: None,
        receiver: None,
        metric: None,
        part,
    };
    let (unfilled, unfilled_to) = match &p.unfilled {
        agreements::Unfilled::Stakes => ("stakes", None),
        agreements::Unfilled::HeldOpen => ("held-open", None),
        agreements::Unfilled::To(h) => ("to", Some(hx(h))),
    };
    PlanOut {
        shares: p
            .shares
            .iter()
            .map(|s| match s {
                agreements::ShareRule::Stake { stake, part } => PlanShareOut { stake: Some(*stake), ..share("stake", *part) },
                agreements::ShareRule::Role { role, part } => PlanShareOut { role: Some(role.clone()), ..share("role", *part) },
                agreements::ShareRule::Receiver { receiver, part } => PlanShareOut { receiver: Some(hx(receiver)), ..share("receiver", *part) },
                agreements::ShareRule::Metric { metric, part } => PlanShareOut { metric: Some(*metric), ..share("metric", *part) },
                agreements::ShareRule::Own { part } => share("own", *part),
            })
            .collect(),
        cmip: hx(&p.cmip),
        unfilled: unfilled.into(),
        unfilled_to,
        top: p.top.clone(),
        service_bears_rail_fees: p.service_bears_rail_fees,
        // The core accepted key 6 when it decoded the plan: a number in
        // millionths, or else an amount.
        max_rail_fee: p.max_rail_fee.as_ref().map(|v| match v {
            Value::Uint(n) => MaxFeeOut {
                form: "millionths".into(),
                value: *n,
                unit: None,
            },
            v => match money::Amount::decode(v) {
                Ok(a) => MaxFeeOut {
                    form: "absolute".into(),
                    value: a.value,
                    unit: Some(hx(&a.unit)),
                },
                // Never reached: the core refused the plan otherwise.
                Err(_) => MaxFeeOut {
                    form: "unread".into(),
                    value: 0,
                    unit: None,
                },
            },
        }),
        metrics: p.metrics.iter().map(|m| (hx(&m.module), hx(&m.measurer))).collect(),
        fees: p.fees.iter().map(publication_js::FeeIn::of).collect(),
    }
}

/// A grant (Agreements type 9) as the core decodes it: whom it names
/// (field 0), its scope (0 sign new deals, 1 manage named ones, 2 act for
/// an identity), and whether it names "this agreement", the deal whose
/// terms list it in field 14 (F129, H4).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GrantOut {
    grantee: String,
    scope: u64,
    agreements: Option<Vec<String>>,
}

/// Read a grant's payload as the core library decodes it, so a client can
/// name the split service a deal's payees granted (terms field 14) without
/// reading the format itself. Throws if the payload is not a grant.
#[wasm_bindgen(js_name = readGrant)]
pub fn read_grant(payload: &[u8]) -> R<JsValue> {
    let g = agreements::Grant::decode(&payload_of(payload)?).map_err(lerr)?;
    to_js(&GrantOut {
        grantee: hx(&g.grantee),
        scope: g.scope,
        agreements: g.agreements.as_ref().map(|v| v.iter().map(hx).collect()),
    })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ChangeOut {
    /// "field", "task", "extension" or "words".
    form: String,
    field: Option<u64>,
    task: Option<u64>,
    extension: Option<String>,
    area: Option<u64>,
    /// "constitutional", "judicial" or "operational".
    tier: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ClonePlanOut {
    changes: Vec<ChangeOut>,
    /// The powers the clone's mark must name (rule 44c), ascending.
    needs: Vec<PowerOut>,
    /// The holders it pays less who have no voice in the power making the
    /// change, each of whom signs it besides its mark (Agreements draft 12,
    /// rule 48: F270, as F274 reads it): a deal's holders who are no party,
    /// a collective's holders who are no member. No advance permission
    /// replaces their signature (F279).
    pay_signers: Vec<String>,
}

/// What a clone changes from its parent, each change's tier, and the powers
/// its mark must name (rules 44a to 44c), from the two terms payloads. For
/// a client preparing a clone's mark, and showing what it changes.
#[wasm_bindgen(js_name = agreementsClonePlan)]
pub fn agreements_clone_plan(parent: &[u8], clone: &[u8], specs: JsValue) -> R<JsValue> {
    let s = specs_of(specs)?;
    let p = mor_control::decode(&payload_of(parent)?).map_err(lerr)?;
    let c = mor_control::decode(&payload_of(clone)?).map_err(lerr)?;
    let ext = s.ext()?;
    let needs = agreements::powers_needed(&p, &c, &s.mirs()?, &|e: &Hash| {
        ext.get(e).cloned().ok_or(agreements::AgreementsError::Missing(*e))
    }, &mor_control::held())
    .map_err(lerr)?;
    let tier = |t: agreements::Tier| match t {
        agreements::Tier::Constitutional => "constitutional",
        agreements::Tier::Judicial => "judicial",
        agreements::Tier::Operational => "operational",
    };
    to_js(&ClonePlanOut {
        changes: agreements::changes(&p, &c)
            .iter()
            .map(|ch| {
                let mut o = ChangeOut {
                    form: String::new(),
                    field: None,
                    task: None,
                    extension: None,
                    area: None,
                    tier: tier(ch.tier()).into(),
                };
                match ch {
                    agreements::Change::Field(f) => {
                        o.form = "field".into();
                        o.field = Some(*f);
                    }
                    agreements::Change::Task(t) => {
                        o.form = "task".into();
                        o.task = Some(*t);
                    }
                    agreements::Change::Extension(e) => {
                        o.form = "extension".into();
                        o.extension = Some(hx(e));
                    }
                    agreements::Change::Words(a) => {
                        o.form = "words".into();
                        o.area = Some(*a);
                    }
                }
                o
            })
            .collect(),
        needs: needs.iter().map(power_out).collect(),
        pay_signers: agreements::pay_signers(&p, &c).iter().map(hx).collect(),
    })
}

/// The powers a rollback's mark names (Agreements rule 37d, F185), from the terms
/// of the agreement in force just before the broken act and the rollback's
/// clone: the constitutional change rule, and the judicial tier's rule
/// where the clone changes a judge, whatever its other changes.
#[wasm_bindgen(js_name = agreementsRollbackPlan)]
pub fn agreements_rollback_plan(parent: &[u8], clone: &[u8]) -> R<JsValue> {
    let p = mor_control::decode(&payload_of(parent)?).map_err(lerr)?;
    let c = mor_control::decode(&payload_of(clone)?).map_err(lerr)?;
    #[derive(Serialize)]
    struct Out {
        needs: Vec<PowerOut>,
    }
    to_js(&Out {
        needs: agreements::rollback_powers(&p, &c).iter().map(power_out).collect(),
    })
}

/// A signature payload (Agreements type 1), as CBOR. The act carries, in
/// `objects`, `[signed, signed]`: a signature follows the act it signs.
#[wasm_bindgen(js_name = signaturePayload)]
pub fn signature_payload(signed: &str) -> R<Vec<u8>> {
    Ok(cbor::encode(&Value::Map(agreements::signature_payload(&unhex(
        signed,
    )?))))
}

/// A resignation payload (Agreements type 16): the whole voice, or, with `area`,
/// stepping down from that area (by id). The act carries, in `objects`,
/// `[agreement, agreement]`. With `drafts`, the versions its signer had
/// signed and leaves behind (F207): none of them ever brings them back.
#[wasm_bindgen(js_name = resignationPayload)]
pub fn resignation_payload(agreement: &str, area: Option<u32>, drafts: Option<Vec<String>>) -> R<Vec<u8>> {
    let mut drafts = drafts.unwrap_or_default().iter().map(|d| unhex(d)).collect::<R<Vec<Hash>>>()?;
    drafts.sort();
    drafts.dedup();
    Ok(cbor::encode(&Value::Map(
        agreements::Resignation {
            agreement: unhex(agreement)?,
            area: area.map(u64::from),
            drafts,
        }
        .to_map(),
    )))
}

/// A settlement request payload (Agreements type 22; DQ8, F188): the deal's
/// reference version, the version with two complete clones, whose
/// arbitrator a party who signed it asks to settle the fork. The act
/// carries, in `objects`, `[reference, reference]`.
#[wasm_bindgen(js_name = settlementRequestPayload)]
pub fn settlement_request_payload(reference: &str) -> R<Vec<u8>> {
    Ok(cbor::encode(&Value::Map(agreements::SettlementRequest { reference: unhex(reference)? }.to_map())))
}

/// A fork settlement payload (Agreements type 23; DQ8, F188): the settlement of
/// the judge of forks the reference names (terms field 27, QF2), or of the
/// link of its chain of judgment that took over (QG4), naming the request
/// that activated it, the version of the fork it keeps and every tip it
/// drops (QF3, F190), sorted here. A tip given twice is refused, as the
/// core refuses it. The act carries, in `objects`, `[request, request]`.
#[wasm_bindgen(js_name = forkSettlementPayload)]
pub fn fork_settlement_payload(request: &str, kept: &str, discarded: Vec<String>) -> R<Vec<u8>> {
    let mut d = discarded.iter().map(|x| unhex(x)).collect::<R<Vec<_>>>()?;
    d.sort();
    if d.windows(2).any(|w| w[0] == w[1]) {
        return Err(err("a tip dropped is named once (Agreements type 23, field 2; QF3)"));
    }
    let x = agreements::ForkSettlement { request: unhex(request)?, kept: unhex(kept)?, discarded: d };
    if x.discarded.contains(&x.kept) {
        return Err(err("the version kept is not among the tips dropped (Agreements type 23)"));
    }
    Ok(cbor::encode(&Value::Map(x.to_map())))
}

/// A notice payload (Agreements type 24; F197): before closing, the collective's
/// notice to a payer owed money back who gave no address, naming the
/// payment (one receipt or claim of it) and a deadline on a time reference
/// (its hash, and the point on it, as an unsigned integer). The act is
/// sealed to the payer's identity, and carries, in `objects`, `[payment,
/// payment]`.
#[wasm_bindgen(js_name = noticePayload)]
pub fn notice_payload(payment: &str, time_reference: &str, deadline: u64) -> R<Vec<u8>> {
    let n = agreements::Notice { payment: unhex(payment)?, deadline: (unhex(time_reference)?, Value::Uint(deadline)) };
    Ok(cbor::encode(&Value::Map(n.to_map())))
}

/// A contest payload (Agreements type 14; BQ4, F188): the declaration of absence
/// it answers. Signed by the party the declaration names; the act carries,
/// in `objects`, `[declaration, declaration]`. It voids nothing (rule 52).
#[wasm_bindgen(js_name = contestPayload)]
pub fn contest_payload(declaration: &str) -> R<Vec<u8>> {
    Ok(cbor::encode(&Value::Map(agreements::Contest::of_declaration(unhex(declaration)?).to_map())))
}

/// A vow's contest payload (Agreements type 14; Agreements draft 11, rule
/// 13, F253): the sale it contests (the buyer's own payer's claim of the
/// payment, or its signature act on an offer at no price), and, optionally,
/// the promise not kept, in words (reading (Q3)). Signed by the buyer; the
/// act carries, in `objects`, `[vow, vow]`, the vow by its name. It marks
/// that sale contested, and voids nothing.
#[wasm_bindgen(js_name = vowContestPayload)]
pub fn vow_contest_payload(vow: &str, sale: &str, promise: Option<String>) -> R<Vec<u8>> {
    let promise = promise.map(agreements::Promise::Words);
    Ok(cbor::encode(&Value::Map(agreements::Contest::of_sale(unhex(vow)?, unhex(sale)?, promise).to_map())))
}

/// A purchase's contest payload (Agreements type 14; rule 54, "Contest
/// (type 14)", F386): the purchase it contests (the buyer's own payer's
/// claim of the payment, or its signature act on an offer at no price),
/// and, optionally, the promise not kept, in words. Signed by the buyer;
/// the act carries, in `objects`, `[purchase, purchase]`. Shown beside the
/// purchase; it voids nothing and moves nothing.
#[wasm_bindgen(js_name = purchaseContestPayload)]
pub fn purchase_contest_payload(purchase: &str, promise: Option<String>) -> R<Vec<u8>> {
    if promise.as_deref().is_some_and(|w| !mor_core::text::is_canonical(w)) {
        return Err(err("the promise not kept is canonical text (Text MIR)"));
    }
    Ok(cbor::encode(&Value::Map(agreements::Contest::of_purchase(unhex(purchase)?, promise).to_map())))
}

/// An abandonment declaration payload (Agreements type 13, B12): the agreement,
/// the version whose clause it applies (the last the party signed), the
/// party, and the outcomes, ascending. The act carries, in `objects`,
/// `[agreement, agreement]`.
#[wasm_bindgen(js_name = declarationPayload)]
pub fn declaration_payload(agreement: &str, clause: &str, party: &str, outcomes: Vec<u32>) -> R<Vec<u8>> {
    let d = agreements::AbsenceDeclaration {
        agreement: unhex(agreement)?,
        clause: unhex(clause)?,
        party: unhex(party)?,
        outcomes: outcomes.into_iter().map(u64::from).collect(),
    };
    if d.outcomes.is_empty() || d.outcomes.iter().any(|o| *o > 4) || d.outcomes.windows(2).any(|w| w[0] >= w[1]) {
        return Err(err("a declaration's outcomes are known ones, ascending, none twice"));
    }
    let bytes = cbor::encode(&Value::Map(d.to_map()));
    Ok(bytes)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecordIn {
    clone: Option<String>,
    signatures: Option<Vec<String>>,
    registers: Option<Vec<String>>,
}

/// A record payload (Agreements type 17): the collective's everyday line. Its act
/// carries, in `objects`, `[clone, clone]`, or, naming no clone, the
/// agreement in force. Checked by the core's decoder before it is returned.
#[wasm_bindgen(js_name = recordPayload)]
pub fn record_payload(input: JsValue) -> R<Vec<u8>> {
    let r: RecordIn = from_js(input)?;
    let hs = |v: &Option<Vec<String>>| {
        v.as_ref()
            .map(|v| v.iter().map(|x| unhex(x)).collect::<R<Vec<_>>>())
            .transpose()
    };
    let rec = agreements::Record {
        clone: r.clone.as_deref().map(unhex).transpose()?,
        signatures: hs(&r.signatures)?,
        registers: hs(&r.registers)?,
    };
    if rec.clone.is_some() != rec.signatures.is_some() {
        return Err(err("a record names its clone's signature acts exactly when it names a clone"));
    }
    if rec.clone.is_none() && rec.registers.is_none() {
        return Err(err("a record writes a clone or registers something"));
    }
    Ok(cbor::encode(&Value::Map(rec.to_map())))
}

/// A rule: "all", "threshold", "named", and from Agreements draft 14
/// (F307, F308, F311) "share" (by share of a stake among the parties, or,
/// for the holders' and release rules, among a stake's holders), "allOf"
/// and "holders" (among a stake's holders, by share).
#[derive(Serialize, Default)]
struct RuleOut {
    form: String,
    threshold: Option<u64>,
    named: Option<Vec<String>>,
    stake: Option<u64>,
    /// In millionths.
    share: Option<u64>,
    rules: Option<Vec<RuleOut>>,
}

fn rule_out(r: &agreements::Rule) -> RuleOut {
    let form = |f: &str| RuleOut { form: f.into(), ..Default::default() };
    match r {
        agreements::Rule::All => form("all"),
        agreements::Rule::Threshold(k) => RuleOut { threshold: Some(*k), ..form("threshold") },
        agreements::Rule::Named(n) => RuleOut { named: Some(n.iter().map(hx).collect()), ..form("named") },
        agreements::Rule::ByShare { stake, share } => RuleOut { stake: Some(*stake), share: Some(*share), ..form("share") },
        agreements::Rule::AllOf(rs) => RuleOut { rules: Some(rs.iter().map(rule_out).collect()), ..form("allOf") },
        agreements::Rule::Holders { stake, share } => RuleOut { stake: Some(*stake), share: Some(*share), ..form("holders") },
    }
}

fn release_rule_out(r: &agreements::ReleaseRule) -> RuleOut {
    let form = |f: &str| RuleOut { form: f.into(), ..Default::default() };
    match r {
        agreements::ReleaseRule::Holders(agreements::HoldersRule::Every) => form("all"),
        agreements::ReleaseRule::Holders(agreements::HoldersRule::Share(s)) => RuleOut { share: Some(*s), ..form("share") },
        agreements::ReleaseRule::Named(n) => RuleOut { named: Some(n.iter().map(hx).collect()), ..form("named") },
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AgreementOut {
    id: String,
    parties: Vec<String>,
    signed: Vec<String>,
    /// Founding terms and deals: whether it exists. A collective's clone:
    /// null, put in force only by a record or rotation.
    exists: Option<bool>,
    /// A collective's clone: everyone its mark names, and everyone it adds,
    /// has signed it.
    ready: bool,
    needs: Option<Vec<PowerOut>>,
    invalid: Option<String>,
    parent: Option<String>,
    text: String,
    collective: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AreaCountOut {
    /// A finer area's id (field 34); a layer's rule (field 19) as minus its
    /// layer, a JavaScript number either way.
    area: i64,
    /// The layer whose rule this is, where it is a layer's rule.
    layer: Option<u64>,
    name: String,
    frozen: bool,
    voices: Vec<String>,
    needed: usize,
    signers: Vec<String>,
    /// "within", "above" or "unknown" where the area carries limits (F353).
    limits: Option<String>,
    met: bool,
    /// A power a control model gave this act by share (Agreements draft 19,
    /// rule 99): the share asked for, in millionths of what the voices hold;
    /// `area` is then -1000, no area's id, and `needed` 0.
    share: Option<u64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ConsentOut {
    /// "not-collective", "broken", "line", "no-area", "unadopted",
    /// "invalid" or "areas".
    kind: String,
    agreement: Option<String>,
    reason: Option<String>,
    areas: Vec<AreaCountOut>,
    /// Whether the act counts, as far as Agreements goes.
    met: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DepartureOut {
    act: String,
    party: String,
    /// "resigned", "stepped-down", "rotated" or "declared" (an abandonment
    /// declaration removing the voice).
    kind: String,
    agreement: Option<String>,
    area: Option<u64>,
}

fn departure_out(d: &agreements::Departure) -> DepartureOut {
    let (kind, agreement, area) = match &d.kind {
        agreements::DepartureKind::Resigned { agreement } => ("resigned", Some(hx(agreement)), None),
        agreements::DepartureKind::SteppedDown { agreement, area } => {
            ("stepped-down", Some(hx(agreement)), Some(*area))
        }
        agreements::DepartureKind::Rotated { .. } => ("rotated", None, None),
        agreements::DepartureKind::Declared { agreement } => ("declared", Some(hx(agreement)), None),
    };
    DepartureOut {
        act: hx(&d.act),
        party: hx(&d.party),
        kind: kind.into(),
        agreement,
        area,
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RecordOut {
    id: String,
    line: bool,
    not_a_line: Option<String>,
    in_force_at: Option<String>,
    clone: Option<String>,
    /// "complete", "draft" or "invalid", with why.
    clone_state: Option<String>,
    clone_why: Option<String>,
    puts: Option<String>,
    /// Whether its clone, of one branch of a fork, resolves the fork (B11).
    resolves: bool,
    registers: Vec<DepartureOut>,
}

fn record_out(e: &agreements::RecordEval) -> RecordOut {
    let (state, why) = match e.clone.as_ref().map(|c| &c.1) {
        Some(agreements::CloneState::Complete) => (Some("complete"), None),
        Some(agreements::CloneState::Draft(w)) => (Some("draft"), Some(w.clone())),
        Some(agreements::CloneState::Invalid(w)) => (Some("invalid"), Some(w.clone())),
        None => (None, None),
    };
    RecordOut {
        id: hx(&e.id),
        line: e.line,
        not_a_line: e.not_a_line.clone(),
        in_force_at: e.in_force_at.as_ref().map(hx),
        clone: e.clone.as_ref().map(|c| hx(&c.0)),
        clone_state: state.map(String::from),
        clone_why: why,
        puts: e.puts.as_ref().map(hx),
        resolves: e.resolves,
        registers: e.registers.iter().map(departure_out).collect(),
    }
}

#[derive(Deserialize)]
struct PowerIn {
    form: String,
    area: Option<u64>,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct NextVoicesOut {
    error: Option<String>,
    agreement: Option<String>,
    among: Vec<String>,
    voices: Vec<String>,
    needed: Option<usize>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CurrentOut {
    agreement: String,
    departed: Vec<String>,
    stepped_down: Vec<(u64, String)>,
    frozen: Vec<u64>,
    records: Vec<RecordOut>,
    fork: bool,
    /// The fork of the collective that closed it (rule 47a), if any.
    closed: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BackingOut {
    /// "not-under-grant", "backed", "not-backed", "binds" or "unknown" (rule
    /// 18d: a grant carrying limits under a cMIP the core does not implement).
    kind: String,
    grant: Option<String>,
    reason: Option<String>,
}

#[wasm_bindgen]
impl Verifier {
    /// An agreement as held: its parties, who signed, whether it exists (a
    /// deal, founding terms) or is ready to be recorded (a collective's
    /// clone), and the powers its mark must name. `specs`: the six MIR
    /// hashes, and the layers of extensions it adds or drops.
    #[wasm_bindgen(js_name = agreementsAgreement)]
    pub fn agreements_agreement(&self, specs: JsValue, id: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let a = view.agreement(&unhex(id)?).map_err(lerr)?;
        to_js(&AgreementOut {
            id: hx(&a.id),
            parties: a.terms.parties.iter().map(hx).collect(),
            signed: a.signed.iter().map(hx).collect(),
            exists: a.exists,
            ready: a.ready,
            needs: a.needs.as_ref().map(|n| n.iter().map(power_out).collect()),
            invalid: a.invalid.clone(),
            parent: a.terms.parent.as_ref().map(hx),
            text: a.terms.text.clone(),
            collective: a.terms.is_collective(),
        })
    }

    /// A clone read as a rollback's (Agreements rule 37d, F185): as `agreementsAgreement`,
    /// its mark checked against the powers a rollback names.
    #[wasm_bindgen(js_name = agreementsRollbackAgreement)]
    pub fn agreements_rollback_agreement(&self, specs: JsValue, id: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let a = view.rollback_agreement(&unhex(id)?).map_err(lerr)?;
        to_js(&AgreementOut {
            id: hx(&a.id),
            parties: a.terms.parties.iter().map(hx).collect(),
            signed: a.signed.iter().map(hx).collect(),
            exists: a.exists,
            ready: a.ready,
            needs: a.needs.as_ref().map(|n| n.iter().map(power_out).collect()),
            invalid: a.invalid.clone(),
            parent: a.terms.parent.as_ref().map(hx),
            text: a.terms.text.clone(),
            collective: a.terms.is_collective(),
        })
    }

    /// The agreement an identity's chain declares at the chain act
    /// `binding`, if any (for a rotation: the clone it declares).
    #[wasm_bindgen(js_name = agreementsDeclared)]
    pub fn agreements_declared(&self, specs: JsValue, identity: &str, binding: &str) -> R<Option<String>> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        Ok(view
            .declared(&unhex(identity)?, &unhex(binding)?)
            .map(|h| hx(&h)))
    }

    /// The agreement in force for an act of a collective (rule 37c, F109),
    /// or null if its signer is not a collective.
    #[wasm_bindgen(js_name = agreementsInForce)]
    pub fn agreements_in_force(&self, specs: JsValue, act: &str) -> R<Option<String>> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        Ok(view.in_force(&unhex(act)?).map_err(lerr)?.map(|h| hx(&h)))
    }

    /// Agreements' answer for an act of a collective: which areas reach it, and
    /// whether their holders' signature acts meet each (rule 36a, 44d).
    #[wasm_bindgen(js_name = agreementsConsent)]
    pub fn agreements_consent(&self, specs: JsValue, act: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let c = view.consent(&unhex(act)?).map_err(lerr)?;
        let met = c.counts();
        let mut o = ConsentOut {
            kind: String::new(),
            agreement: None,
            reason: None,
            areas: vec![],
            met,
        };
        match c {
            agreements::Consent::NotCollective => o.kind = "not-collective".into(),
            agreements::Consent::Closed { by } => {
                o.kind = "closed".into();
                o.reason = Some(format!(
                    "the collective was ended by its fork or closing {}: what its keys sign after it counts for nothing in Agreements (rule 47a)",
                    hx(&by)
                ));
            }
            agreements::Consent::Broken { reason } => {
                o.kind = "broken".into();
                o.reason = Some(reason);
            }
            agreements::Consent::NotDone { agreement, reason } => {
                o.kind = "not-done".into();
                o.agreement = Some(hx(&agreement));
                o.reason = Some(reason);
            }
            agreements::Consent::Uncited { reason } => {
                o.kind = "uncited".into();
                o.reason = Some(reason);
            }
            agreements::Consent::Line { agreement } => {
                o.kind = "line".into();
                o.agreement = Some(hx(&agreement));
            }
            agreements::Consent::NoArea { agreement } => {
                o.kind = "no-area".into();
                o.agreement = Some(hx(&agreement));
            }
            agreements::Consent::Unadopted { agreement } => {
                o.kind = "unadopted".into();
                o.agreement = Some(hx(&agreement));
            }
            agreements::Consent::RailNotAccepted { agreement, rail } => {
                o.kind = "rail-not-accepted".into();
                o.agreement = Some(hx(&agreement));
                o.reason = Some(format!(
                    "a receipt or claim on rail Module {}, which the collective's payee pointers and vault never named: it counts for nothing (Money rule 12a)",
                    hx(&rail)
                ));
            }
            agreements::Consent::Invalid { agreement, reason } => {
                o.kind = "invalid".into();
                o.agreement = Some(hx(&agreement));
                o.reason = Some(reason);
            }
            agreements::Consent::Granted { agreement, grant } => {
                o.kind = "granted".into();
                o.agreement = Some(hx(&agreement));
                o.reason = Some(format!("signed with the grant key of grant {}, which backs it (F128)", hx(&grant)));
            }
            agreements::Consent::Ungranted { grant, reason } => {
                o.kind = "ungranted".into();
                o.reason = Some(format!("signed with the grant key of grant {}, which does not back it: {reason}", hx(&grant)));
            }
            agreements::Consent::Unknown { grant, reason } => {
                o.kind = "unknown".into();
                o.reason = Some(format!("signed with the grant key of grant {}: whether it backs it is unknown (rule 18d): {reason}", hx(&grant)));
            }
            agreements::Consent::Talk => {
                o.kind = "talk".into();
                o.reason = Some("a negotiation message: talk, binding nothing, on neither of the collective's chains (F128, W6)".into());
            }
            agreements::Consent::Identity => {
                o.kind = "identity".into();
                o.reason = Some("one of Identity's own everyday acts of the collective (a witness act, routes, an encryption key): on neither of its chains, it counts for nothing in Agreements and places nothing; Identity governs it (rule 35b, F156)".into());
            }
            agreements::Consent::Areas { agreement, areas, .. } => {
                o.kind = "areas".into();
                o.agreement = Some(hx(&agreement));
                o.areas = areas
                    .iter()
                    .map(|a| AreaCountOut {
                        area: if a.share.is_some() { -1000 } else { agreements::lane_of(a.area).map_or(a.area as i64, |l| -(l as i64)) },
                        layer: agreements::lane_of(a.area),
                        name: a.name.clone(),
                        frozen: a.frozen,
                        voices: a.voices.iter().map(hx).collect(),
                        needed: a.needed,
                        signers: a.signers.iter().map(hx).collect(),
                        limits: a.limits.map(|l| match l {
                            agreements::AreaLimits::Within => "within".into(),
                            agreements::AreaLimits::Above => "above".into(),
                            agreements::AreaLimits::Unknown => "unknown".into(),
                        }),
                        met: a.met,
                        share: a.share,
                    })
                    .collect();
            }
        }
        to_js(&o)
    }

    /// A record act of a collective, judged: whether it is a line, the
    /// clone it names and whether it puts it in force, and what it registers.
    #[wasm_bindgen(js_name = agreementsRecord)]
    pub fn agreements_record(&self, specs: JsValue, collective: &str, record: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let e = view
            .record(&unhex(collective)?, &unhex(record)?)
            .map_err(lerr)?;
        to_js(&record_out(&e))
    }

    /// The collective's state after everything held under its latest key:
    /// the agreement in force, who left, who stepped down from which area,
    /// which areas are frozen, its records. Null if it is not a collective.
    #[wasm_bindgen(js_name = agreementsCurrent)]
    pub fn agreements_current(&self, specs: JsValue, collective: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let c = view.current(&unhex(collective)?).map_err(lerr)?;
        match c {
            None => Ok(JsValue::NULL),
            Some(c) => to_js(&CurrentOut {
                agreement: hx(&c.agreement),
                departed: c.departed.iter().map(hx).collect(),
                stepped_down: c.stepped_down.iter().map(|(a, p)| (*a, hx(p))).collect(),
                frozen: c.frozen.clone(),
                records: c.records.iter().map(record_out).collect(),
                fork: c.fork,
                closed: c.closed.as_ref().map(hx),
            }),
        }
    }

    /// Why Agreements read a collective as broken (the agreement its latest key
    /// lives under cannot be found: a rotation's declared clone incomplete,
    /// a false mark, rules 37 and 45a), or null where it reads it as working.
    #[wasm_bindgen(js_name = agreementsBroken)]
    pub fn agreements_broken(&self, specs: JsValue, collective: &str) -> R<Option<String>> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        view.broken(&unhex(collective)?).map_err(lerr)
    }

    /// Who counts for a power (`{ form, area }`, as `agreementsClonePlan` gives
    /// it) of the collective's agreement in force, at its next line, after
    /// every act held (rule 44d), `leaving` taken out: the agreement, the
    /// parties counted among, the voices that remain, and how many meet it
    /// (null where none remains); or `{ error }`, why there is no such count.
    #[wasm_bindgen(js_name = agreementsNextVoices)]
    pub fn agreements_next_voices(&self, specs: JsValue, collective: &str, power: JsValue, leaving: Vec<String>) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let p: PowerIn = from_js(power)?;
        let power = match (p.form.as_str(), p.area) {
            ("constitutional", _) => agreements::Power::Constitutional,
            ("clone", _) => agreements::Power::Clone,
            ("judicial", _) => agreements::Power::Judicial,
            ("area", Some(a)) => agreements::Power::Area(a),
            _ => return Err(JsError::new("a power is constitutional, clone, judicial, or an area with its id")),
        };
        let leaving = leaving.iter().map(|x| unhex(x)).collect::<R<Vec<_>>>()?;
        match view.next_voices(&unhex(collective)?, &power, &leaving).map_err(lerr)? {
            Err(error) => to_js(&NextVoicesOut { error: Some(error), ..Default::default() }),
            Ok(n) => to_js(&NextVoicesOut {
                error: None,
                agreement: Some(hx(&n.agreement)),
                among: n.among.iter().map(hx).collect(),
                voices: n.voices.iter().map(hx).collect(),
                needed: n.needed,
            }),
        }
    }

    /// Where Agreements read a collective as broken and a rollback can bring it
    /// back (Agreements rule 37d, F185): `{ act, before, reason }`, the broken act
    /// (a rotation of the collective), the agreement in force just before
    /// it, a rollback's parent, and Agreements' reason; null otherwise.
    #[wasm_bindgen(js_name = agreementsBrokenAct)]
    pub fn agreements_broken_act(&self, specs: JsValue, collective: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        #[derive(Serialize)]
        struct Out {
            act: String,
            before: String,
            reason: String,
        }
        match view.broken_act(&unhex(collective)?).map_err(lerr)? {
            None => Ok(JsValue::NULL),
            Some(b) => to_js(&Out {
                act: hx(&b.act),
                before: hx(&b.before),
                reason: b.reason,
            }),
        }
    }

    /// Who counts for a power (`{ form, area }`) of the agreement in force
    /// just before a broken collective's broken act, at a rollback made
    /// next (Agreements rules 37d, 44d), `leaving` taken out (the parties whose
    /// resignations the rollback registers): as `agreementsNextVoices`; or
    /// `{ error }`, why there is no such count.
    #[wasm_bindgen(js_name = agreementsRollbackVoices)]
    pub fn agreements_rollback_voices(&self, specs: JsValue, collective: &str, power: JsValue, leaving: Vec<String>) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let p: PowerIn = from_js(power)?;
        let power = match (p.form.as_str(), p.area) {
            ("constitutional", _) => agreements::Power::Constitutional,
            ("clone", _) => agreements::Power::Clone,
            ("judicial", _) => agreements::Power::Judicial,
            ("area", Some(a)) => agreements::Power::Area(a),
            _ => return Err(JsError::new("a power is constitutional, clone, judicial, or an area with its id")),
        };
        let leaving = leaving.iter().map(|x| unhex(x)).collect::<R<Vec<_>>>()?;
        match view.rollback_voices(&unhex(collective)?, &power, &leaving).map_err(lerr)? {
            Err(error) => to_js(&NextVoicesOut { error: Some(error), ..Default::default() }),
            Ok(n) => to_js(&NextVoicesOut {
                error: None,
                agreement: Some(hx(&n.agreement)),
                among: n.among.iter().map(hx).collect(),
                voices: n.voices.iter().map(hx).collect(),
                needed: n.needed,
            }),
        }
    }

    /// What a rollback made next would register (rule 37d, RB3; F187 2),
    /// checked from what this verifier holds: `{ error, departures }`, each
    /// departure `{ act, party, kind }` ("resigned", "stepped-down",
    /// "declared"). A client asks it from a fresh reading of the relays
    /// before it sends the rollback's rotation.
    #[wasm_bindgen(js_name = agreementsRollbackRegisters)]
    pub fn agreements_rollback_registers(&self, specs: JsValue, collective: &str, registers: Vec<String>) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let registers = registers.iter().map(|x| unhex(x)).collect::<R<Vec<_>>>()?;
        Ok(match view.rollback_registers(&unhex(collective)?, &registers).map_err(lerr)? {
            Err(error) => to_js(&RollbackRegistersOut { error: Some(error), departures: vec![] })?,
            Ok(ds) => to_js(&RollbackRegistersOut {
                error: None,
                departures: ds.iter().map(departure_out).collect(),
            })?,
        })
    }

    /// The resignations the parties of a collective's agreement published,
    /// registered or not (rule 37a; F187, 3): departures `{ act, party,
    /// kind, agreement }`. What a client reads beside Agreements' count of the
    /// voices that remain, to warn the last voice.
    #[wasm_bindgen(js_name = agreementsPublishedResignations)]
    pub fn agreements_published_resignations(&self, specs: JsValue, collective: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let ds = view.published_resignations(&unhex(collective)?).map_err(lerr)?;
        to_js(&ds.iter().map(departure_out).collect::<Vec<_>>())
    }

    /// The declarations of absence naming `party` this verifier holds (RB3,
    /// client conformance): `{ act, signer, agreement, clause, outcomes,
    /// contests }`, `contests` the party's contests of it (BQ4).
    /// The numbers on the splits a service made under a deal (DQ6, F188):
    /// `{ numbers: [number, split][], gaps, repeated, unnumbered }`. Client
    /// conformance: a holder's client MUST raise the alarm where the
    /// numbers it receives skip (`gaps`).
    #[wasm_bindgen(js_name = agreementsSplitNumbers)]
    pub fn agreements_split_numbers(&self, specs: JsValue, service: &str, agreement: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let n = view.split_numbers(&unhex(service)?, &unhex(agreement)?).map_err(lerr)?;
        to_js(&SplitNumbersOut {
            numbers: n.numbers.iter().map(|(k, h)| (*k, hx(h))).collect(),
            gaps: n.gaps,
            repeated: n.repeated,
            unnumbered: n.unnumbered.iter().map(hx).collect(),
        })
    }

    /// The contests shown beside a purchase (Agreements rule 54, "Contest
    /// (type 14)", F386), by the act that is the purchase (the buyer's
    /// payer's claim of the payment, or the buyer's signature act on an
    /// offer at no price): the buyer's own contests of it, ascending. A
    /// contest by anyone else shows nothing; for an act that is no
    /// purchase, none shows. `specs.railValid` names the claims whose rail
    /// the client checked. Errs where it is unknown: `law/payment-unstated`
    /// where it rests on two or more records whose payment
    /// `specs.railPayments` does not state (Money rule 12);
    /// `law/rail-unanswered` where it rests on a claim neither
    /// `specs.railValid` nor `specs.railInvalid` names (Money rule 8: a
    /// record counts toward a purchase only with a valid answer).
    #[wasm_bindgen(js_name = agreementsPurchaseContests)]
    pub fn agreements_purchase_contests(&self, specs: JsValue, purchase: &str) -> R<Vec<String>> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        Ok(view.purchase_contests(&unhex(purchase)?).map_err(lerr)?.iter().map(hx).collect())
    }

    #[wasm_bindgen(js_name = agreementsDeclarationsNaming)]
    pub fn agreements_declarations_naming(&self, specs: JsValue, party: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let out: Vec<DeclarationNamingOut> = view
            .declarations_naming(&unhex(party)?)
            .iter()
            .map(|(act, signer, d)| {
                Ok(DeclarationNamingOut {
                    act: hx(act),
                    signer: hx(signer),
                    agreement: hx(&d.agreement),
                    clause: hx(&d.clause),
                    outcomes: d.outcomes.clone(),
                    contests: view.contests(act).map_err(lerr)?.iter().map(hx).collect(),
                })
            })
            .collect::<R<_>>()?;
        to_js(&out)
    }

    /// Who made a work and who owns it as recorded (Agreements rule 15;
    /// F218; F412; F416), the core's `work_owners`: `{ work, claims,
    /// contested, agreements, defaultHolder, holders }`. `claims`, the
    /// claims that count and bind the work, ascending; `contested`, two or
    /// more; `agreements`, the ownership agreements targeting a claim of the
    /// work, each its version in force; `defaultHolder`, where no agreement
    /// writes shares and one claim binds it, that claim's opener (a
    /// collective, for a claim a member signed for it), else null;
    /// `holders`, for each agreement in force `{ agreement, holders:
    /// [[holder, share]] }`, its stake's holders as that version writes them
    /// (field 7, shares in millionths), a collective one holder among them.
    /// *Not applied here:* stake transfers since that version (rule 14):
    /// the core's as-held reading is not public (round 10, for the MOR
    /// lead). Added in the Dubsar Suite's round 10 (F415), by the MOR lead's
    /// leave; no change to the core.
    #[wasm_bindgen(js_name = agreementsWorkOwners)]
    pub fn agreements_work_owners(&self, specs: JsValue, work: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let o = view.work_owners(&unhex(work)?).map_err(lerr)?;
        let mut written = vec![];
        for a in &o.agreements {
            let t = view.terms(a).map_err(lerr)?;
            written.push((*a, stake_holders(&t)));
        }
        to_js(&work_owners_out(&o, &written))
    }

    /// The payments a collective received during a broken stretch and owes
    /// back, the sale not signed anew after the rollback (rule 37d, RB2):
    /// open obligations, each `{ payment, to, unit, value, stillBroken,
    /// unknown }`. An entry is marked `unknown` where it rests on a record
    /// whose payment `specs.railPayments` does not state, or on one whose
    /// rail answer `specs.railValid` does not give (Money rules 8 and 12).
    #[wasm_bindgen(js_name = agreementsOwedBack)]
    pub fn agreements_owed_back(&self, specs: JsValue, collective: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let out: Vec<OwedBackOut> = view
            .owed_back(&unhex(collective)?)
            .map_err(lerr)?
            .iter()
            .map(|o| OwedBackOut {
                payment: hx(&o.payment),
                to: hx(&o.to),
                unit: hx(&o.amount.unit),
                value: o.amount.value,
                still_broken: o.still_broken,
                unknown: o.unknown,
            })
            .collect();
        to_js(&out)
    }

    /// Where a deal stands forked (rule 45b, F186): `{ reference, branches,
    /// tangled }`, each branch its versions from the split to its latest,
    /// `tangled` the reason where the fork is tangled (F188, DQ1 to DQ4: the
    /// deal stays on its reference); null where it is not forked. Throws
    /// where the shape is not decided (QH1, refused rather than guessed).
    /// The version of an agreement in force, as rule 45b reads a deal's
    /// forks (F186, F188, F192): while forked or tangled, the reference.
    /// Throws where the shape is not decided (QH1: two settlements, a
    /// judge's among them, neither holding the other). What a buyer's
    /// client checks an offer against before paying (F188, a strong
    /// SHOULD).
    #[wasm_bindgen(js_name = agreementsVersionInForce)]
    pub fn agreements_version_in_force(&self, specs: JsValue, agreement: &str) -> R<String> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        Ok(hx(&view.version_in_force(&unhex(agreement)?).map_err(lerr)?))
    }

    #[wasm_bindgen(js_name = agreementsDealFork)]
    pub fn agreements_deal_fork(&self, specs: JsValue, agreement: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        match view.deal_fork(&unhex(agreement)?).map_err(lerr)? {
            None => Ok(JsValue::NULL),
            Some(f) => to_js(&DealForkOut {
                reference: hx(&f.reference),
                branches: f.branches.iter().map(|b| b.iter().map(hx).collect()).collect(),
                tangled: f.tangled,
            }),
        }
    }

    /// Client conformance (rule 45b, F186): the alarm a seller's client and
    /// a split service raise when a payment names a version of the deal that
    /// does not descend from the version they hold. Null where it does;
    /// else `{ named, held, shared, kind, heldLine, namedLine }`, `kind`
    /// "fork" (the alarm), "unheld" (a version this verifier does not hold:
    /// the alarm, F189 3) or "older" (a plain notice, F188 DQ7).
    #[wasm_bindgen(js_name = agreementsForkAlarm)]
    pub fn agreements_fork_alarm(&self, specs: JsValue, payment: &str, held: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        match view.fork_alarm(&unhex(payment)?, &unhex(held)?).map_err(lerr)? {
            None => Ok(JsValue::NULL),
            Some(a) => to_js(&ForkAlarmOut {
                named: hx(&a.named),
                held: hx(&a.held),
                shared: hx(&a.shared),
                kind: match a.kind {
                    mor_core::agreements::AlarmKind::Fork => "fork",
                    mor_core::agreements::AlarmKind::Unheld => "unheld",
                    mor_core::agreements::AlarmKind::Older => "older",
                },
                held_line: a.held_line.iter().map(hx).collect(),
                named_line: a.named_line.iter().map(hx).collect(),
            }),
        }
    }

    /// Whether the collective's act `x` counts as made before the line
    /// `line` (a record or a rotation of it), on its own sequences (F109).
    #[wasm_bindgen(js_name = agreementsBefore)]
    pub fn agreements_before(&self, specs: JsValue, x: &str, line: &str) -> R<bool> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        view.counts_before(&unhex(x)?, &unhex(line)?).map_err(lerr)
    }

    /// Whether an act under a grant binds the collective that issued it.
    #[wasm_bindgen(js_name = agreementsBacking)]
    pub fn agreements_backing(&self, specs: JsValue, act: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let b = view.backing(&unhex(act)?).map_err(lerr)?;
        let (kind, grant, reason) = match b {
            agreements::Backing::NotUnderGrant => ("not-under-grant", None, None),
            agreements::Backing::Backed { grant } => ("backed", Some(grant), None),
            agreements::Backing::NotBacked { grant, reason } => ("not-backed", Some(grant), Some(reason)),
            agreements::Backing::Binds { grant } => ("binds", Some(grant), None),
            agreements::Backing::Unknown { grant, reason } => ("unknown", Some(grant), Some(reason)),
            agreements::Backing::Disputed { grant, reason } => ("disputed", Some(grant), Some(reason)),
        };
        to_js(&BackingOut {
            kind: kind.into(),
            grant: grant.as_ref().map(hx),
            reason,
        })
    }

    /// A fork of a collective, judged (rule 47a, F121 shape B, F124):
    /// whether it closes the original, the members whose voice remains,
    /// who signed and who leaves on no side, each side's default share, who
    /// every successor keeps as a departed holder, each side's successor's
    /// founding agreement where it fits, and the obligations in the history
    /// it cites that it does not hand out, which keep it from taking effect
    /// (F127, replacing F125 D1).
    #[wasm_bindgen(js_name = agreementsFork)]
    pub fn agreements_fork(&self, specs: JsValue, id: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let e = view.fork(&unhex(id)?).map_err(lerr)?;
        to_js(&ForkOut {
            complete: e.complete,
            counts: e.counts,
            why: e.why.clone(),
            agreement: hx(&e.fork.agreement),
            collective: hx(&e.fork.collective),
            sides: e.fork.sides.iter().map(|s| (hx(&s.successor), s.members.iter().map(hx).collect())).collect(),
            voices: e.voices.iter().map(hx).collect(),
            signed: e.signed.iter().map(hx).collect(),
            leaving: e.leaving.iter().map(hx).collect(),
            shares: e.shares.clone(),
            by_count: e.by_count,
            kept: e.kept.iter().map(|(h, n)| (hx(h), *n)).collect(),
            debts: e.fork.debts.iter().map(|(o, i)| (hx(o), i.clone())).collect(),
            unassigned: e.unassigned.iter().map(hx).collect(),
            named_shares: e
                .fork
                .shares
                .iter()
                .map(|x| (hx(&x.agreement), x.index, x.shares.clone()))
                .collect(),
            successors: e.successors.iter().map(|x| x.as_ref().map(hx)).collect(),
        })
    }

    /// What a fork of `collective` must hand out, its line the acts `line`
    /// it would cite on the collective's chain, with `agreement` in force
    /// there: every obligation in that history, its own and those an
    /// earlier fork handed to it. Null where the line does not hold.
    #[wasm_bindgen(js_name = agreementsHandOut)]
    pub fn agreements_hand_out(&self, specs: JsValue, collective: &str, agreement: &str, line: Vec<String>) -> R<Option<Vec<String>>> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let line = line.iter().map(|x| unhex(x)).collect::<R<Vec<_>>>()?;
        Ok(view.hand_out(&unhex(collective)?, &unhex(agreement)?, &line).map_err(lerr)?.map(|v| v.iter().map(hx).collect()))
    }

    /// The acts the history of a line citing `line` on the collective's
    /// chain names that this verifier does not hold: a member's client signs
    /// no fork or closing while any is missing (client conformance).
    #[wasm_bindgen(js_name = agreementsLineUnheld)]
    pub fn agreements_line_unheld(&self, specs: JsValue, collective: &str, line: Vec<String>) -> R<Vec<String>> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let line = line.iter().map(|x| unhex(x)).collect::<R<Vec<_>>>()?;
        Ok(view.line_unheld(&unhex(collective)?, &line).iter().map(hx).collect())
    }

    /// Every fork and closing of `collective` held, complete or not: what a
    /// new ending names in its `objects`, `[agreement, ending]` (F131 IT1,
    /// client conformance).
    #[wasm_bindgen(js_name = agreementsEndingActs)]
    pub fn agreements_ending_acts(&self, specs: JsValue, collective: &str) -> R<Vec<String>> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        Ok(view.ending_acts(&unhex(collective)?).iter().map(hx).collect())
    }

    /// A closing act, judged (rule 47a, F124 N9).
    #[wasm_bindgen(js_name = agreementsClosing)]
    pub fn agreements_closing(&self, specs: JsValue, id: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let e = view.closing(&unhex(id)?).map_err(lerr)?;
        to_js(&ClosingOut {
            complete: e.complete,
            counts: e.counts,
            why: e.why.clone(),
            collective: hx(&e.closing.collective),
            voices: e.voices.iter().map(hx).collect(),
            signed: e.signed.iter().map(hx).collect(),
            holds: e.holds.iter().map(|(a, i)| (hx(a), *i)).collect(),
            open_debts: e.open_debts.iter().map(hx).collect(),
            left_open: e.closing.open.iter().map(|o| (hx(&o.payment), hx(&o.notice), o.holder.as_ref().map(hx))).collect(),
        })
    }

    /// The collective whose genesis declares the root of `agreement`'s
    /// lineage, where held: what null names in its terms (S1).
    #[wasm_bindgen(js_name = agreementsCollectiveOf)]
    pub fn agreements_collective_of(&self, specs: JsValue, agreement: &str) -> R<Option<String>> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        Ok(view.collective_of(&unhex(agreement)?).map_err(lerr)?.map(|h| hx(&h)))
    }

    /// Rule 15a's turns (F165, F171): for `stake` (its index) of
    /// `agreement`'s version in force, the leftover units each holder has
    /// received so far from `service`'s splits, as `previous` (the
    /// service's latest split act for the stake, which its next split
    /// cites) carries them in its running count; null `previous`: no split
    /// yet, every count zero. In the order of `holders` (hex). Null where
    /// `previous` is not held, not one of the service's splits for the
    /// stake, or carries no count.
    #[wasm_bindgen(js_name = agreementsSplitTurns)]
    pub fn agreements_split_turns(&self, specs: JsValue, service: &str, owners: &str, holders: Vec<String>, previous: Option<String>) -> R<Option<Vec<f64>>> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let holders = holders.iter().map(|h| Ok((unhex(h)?, 0))).collect::<R<Vec<_>>>()?;
        let previous = previous.map(|p| unhex(&p)).transpose()?;
        let t = view.turns(&unhex(service)?, &unhex(owners)?, &holders, previous.as_ref()).map_err(lerr)?;
        Ok(t.map(|v| v.into_iter().map(|n| n as f64).collect()))
    }

    /// Whether an obligation binds its debtor: for a collective, once done
    /// (F128, N13's public outside withdrawn); null if not one.
    #[wasm_bindgen(js_name = agreementsObligationBinds)]
    pub fn agreements_obligation_binds(&self, specs: JsValue, id: &str) -> R<Option<bool>> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        view.obligation_binds(&unhex(id)?).map_err(lerr)
    }

    /// What is paid toward an obligation, as a binding answer: an error
    /// coded `agreements/own-attempt` where it rests on this client's own failed
    /// attempts to reach homes, shown as unknown (F153); an error coded
    /// `law/payment-unstated` where it rests on whether two receipts
    /// or claims are one payment and `specs.railPayments` does not say
    /// (Money rule 12, F380), shown as unknown.
    #[wasm_bindgen(js_name = agreementsPaid)]
    pub fn agreements_paid(&self, specs: JsValue, id: &str) -> R<u64> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        view.paid(&unhex(id)?).map_err(lerr)
    }

    /// A route across rails (Money rules 24 to 28), the rail answers in
    /// `specs` (`railValid`, `railInvalid`, `railPayments`,
    /// `rails`): `direction` "to" reads the route ending at the receipt or
    /// claim `act`, as its final creditor does, back through the previous
    /// hop each record names (receipt field 6, claim key 10); "from"
    /// follows it forward from the receipt `act`. `{ route, hops, at, why,
    /// agreement, owed, near }`: `route` "valid" (`hops` first to last),
    /// "stopped" (rule 27: at the receipt `at`, whose forward no valid
    /// record of the next hop carries on, `owed` its open obligation:
    /// `{ debtor, creditor, amount: { unit, value }, agreement }`; `near`
    /// the records naming it that do not carry it on, each `[act, why]`),
    /// "broken" (rule 28: at the record `at`, under `agreement`, `why`) or
    /// "unknown" (a rail's answer on it pending or not held).
    #[wasm_bindgen(js_name = moneyRoute)]
    pub fn money_route(&self, specs: JsValue, act: &str, direction: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let id = unhex(act)?;
        let r = match direction {
            "to" => view.route_to(&id),
            "from" => view.route_from(&id),
            _ => return Err(err("a route is read \"to\" a record or \"from\" a receipt")),
        };
        to_js(&route_out(&r))
    }

    /// Who buys the purchase a route's last record is (Money rule 24;
    /// Agreements, "A contest of a purchase"): `{ buyer, payer, claim,
    /// service, astray, route }`, `buyer` one of "no route" (the record
    /// names no previous hop: the ordinary rule), "the first payer" (with
    /// `payer` and `claim`, their claim of the first hop naming the tag:
    /// the claim a contest names), "the service, for its own account"
    /// (with `service`, and `astray`: the first payer's claims naming
    /// another tag), "none" (the route stopped or broken: no purchase at
    /// the seller, with `route`), or "unknown" (not yet: a contest shows
    /// nothing yet).
    #[wasm_bindgen(js_name = moneyRouteBuyer)]
    pub fn money_route_buyer(&self, specs: JsValue, last: &str) -> R<JsValue> {
        use agreements::RouteBuyer as B;
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        #[derive(Serialize)]
        struct Out {
            buyer: &'static str,
            payer: Option<String>,
            claim: Option<String>,
            service: Option<String>,
            astray: Vec<String>,
            route: Option<RouteOut>,
        }
        let none = |buyer| Out { buyer, payer: None, claim: None, service: None, astray: vec![], route: None };
        to_js(&match view.route_buyer(&unhex(last)?) {
            B::NoRoute => none("no route"),
            B::FirstPayer { payer, claim } => Out { payer: Some(hx(&payer)), claim: Some(hx(&claim)), ..none("the first payer") },
            B::OwnAccount { service, astray } => Out { service: service.map(|x| hx(&x)), astray: astray.iter().map(hx).collect(), ..none("the service, for its own account") },
            B::Failed(r) => Out { route: Some(route_out(&r)), ..none("none") },
            B::Unknown => none("unknown"),
        })
    }

    /// A refund owed on a purchase paid through a route, back hop by hop
    /// (Money rule 28), last hop first: `[{ record, debtor, creditor,
    /// amount, agreement, repaid }]`, `repaid` null where it cannot be
    /// told; empty where the route is not valid or no refund is owed.
    #[wasm_bindgen(js_name = moneyRefundAlong)]
    pub fn money_refund_along(&self, specs: JsValue, last: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        #[derive(Serialize)]
        struct Out {
            record: String,
            debtor: String,
            creditor: Option<String>,
            amount: AmountOut,
            agreement: String,
            repaid: Option<u64>,
        }
        let v = view.refund_along(&unhex(last)?).map_err(lerr)?;
        to_js(&v.iter().map(|x| Out { record: hx(&x.record), debtor: hx(&x.debtor), creditor: x.creditor.map(|c| hx(&c)), amount: AmountOut { unit: hx(&x.amount.unit), value: x.amount.value }, agreement: hx(&x.agreement), repaid: x.repaid }).collect::<Vec<_>>())
    }

    /// The forward a receipt declares that no valid record of the next hop
    /// carries on (Money rule 27): that hop's open obligation, under the
    /// agreement the forward names, `{ debtor, creditor, amount, agreement }`;
    /// null where it declares none, or it is carried on. Throws, coded as
    /// a rail's answer not given, where that cannot be told yet.
    #[wasm_bindgen(js_name = moneyForwardOwed)]
    pub fn money_forward_owed(&self, specs: JsValue, receipt: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        to_js(&view.forward_owed(&unhex(receipt)?).map_err(lerr)?.map(|o| owed_out(&o)))
    }

    /// The payee's pointer acts its own acts hold, for what a payment
    /// follows (an obligation, an agreement or an offer; Money rule 14,
    /// F145, F157, F163, F168): `{ pointers, complete }`, or null where
    /// `fulfils` is none of these.
    #[wasm_bindgen(js_name = agreementsPointerHolding)]
    pub fn agreements_pointer_holding(&self, specs: JsValue, fulfils: &str, payee: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        #[derive(Serialize)]
        struct Out {
            pointers: Vec<String>,
            complete: bool,
        }
        to_js(&view.pointer_holding(&unhex(fulfils)?, &unhex(payee)?).map(|h| Out { pointers: h.pointers.iter().map(hx).collect(), complete: h.complete }))
    }

    /// Who owes an obligation of a collective a fork closed (N13): the
    /// successors it assigns it to, every successor where it assigns it to
    /// none (F125, D1); null where its debtor is not closed by a fork.
    #[wasm_bindgen(js_name = agreementsDebtors)]
    pub fn agreements_debtors(&self, specs: JsValue, id: &str) -> R<Option<Vec<String>>> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        Ok(view.debtors(&unhex(id)?).map_err(lerr)?.map(|v| v.iter().map(hx).collect()))
    }

    /// A creditor's release, judged (Money type 4, F126; rule 47b):
    /// whether it ends the obligation it names (signed by that obligation's
    /// creditor, a collective by its Money lane).
    #[wasm_bindgen(js_name = agreementsDebtRelease)]
    pub fn agreements_debt_release(&self, specs: JsValue, id: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let e = view.debt_release(&unhex(id)?).map_err(lerr)?;
        to_js(&DebtReleaseOut {
            counts: e.counts,
            why: e.why.clone(),
            obligation: hx(&e.release.obligation),
            against: e.release.against.iter().map(hx).collect(),
        })
    }

    /// Whether an act in a collective's name is done (F126, F128): sealed to
    /// every member, or public; where it is held decides nothing. `{ done,
    /// why }`, or null where the act is not in a collective's name.
    #[wasm_bindgen(js_name = agreementsDone)]
    pub fn agreements_done(&self, specs: JsValue, act: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        match view.done(&unhex(act)?).map_err(lerr)? {
            None => Ok(JsValue::NULL),
            Some(r) => to_js(&DoneOut { done: r.is_ok(), why: r.err() }),
        }
    }

    /// A payment for a work, judged (F126, F127 W2, F128 W4): "purchase",
    /// "no-purchase" (a refund owed to the payer, with why), or "unrecorded"
    /// (on a request rail, a collective seller's actions chain has not
    /// recorded it yet; on a push rail (`specs.pushRails`), a holder has not
    /// signed its receipt yet, or receipts of one payment name different
    /// claims and the rail has not shown which the payment committed to),
    /// or "wrong-receipt" (F131 IT3: a receipt `specs.railInvalid` names,
    /// whose claim the payment did not commit to; it counts for nothing);
    /// or "unknown" (Money rule 8: the receipt or claim `id`, or a receipt
    /// it is judged with, is named neither in `specs.railValid` nor in
    /// `specs.railInvalid`, and the answer rests on it); null where the
    /// payment is not for a work.
    #[wasm_bindgen(js_name = agreementsPurchase)]
    pub fn agreements_purchase(&self, specs: JsValue, id: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let Some(e) = view.purchase(&unhex(id)?).map_err(lerr)? else {
            return Ok(JsValue::NULL);
        };
        let (verdict, why) = match &e.verdict {
            agreements::PurchaseVerdict::Purchase => ("purchase", None),
            agreements::PurchaseVerdict::NoPurchase { why } => ("no-purchase", Some(why.clone())),
            agreements::PurchaseVerdict::Unrecorded => ("unrecorded", None),
            agreements::PurchaseVerdict::WrongReceipt { why } => ("wrong-receipt", Some(why.clone())),
            agreements::PurchaseVerdict::Unknown => ("unknown", None),
        };
        let refund_to = e.refund_to.as_ref().map(hx);
        to_js(&PurchaseOut {
            verdict: verdict.into(),
            why,
            claim: e.purchase.as_ref().map(|p| (hx(&p.agreement), hx(&p.line))),
            refund_to,
        })
    }

    /// A vow, read (Agreements rule 13; F237, F240, F253): its signer, whether
    /// its genesis is void, its versions and latest words, the offers naming
    /// it, and each sale with its state, "pending", "confirmed" (with the
    /// acknowledging acts) or "contested" (with the contests), and the
    /// evidence beside it; and the payments with no buyer signed on.
    /// `specs.railValid` names the receipts and claims whose rail the
    /// client checked: a payment is a sale only by a record with the rail's
    /// answer, valid, and read only from a buyer's own claim with it. A
    /// sale or payment resting on a record neither `specs.railValid` nor
    /// `specs.railInvalid` names is marked "unknown" (a sale's state, or
    /// the `unknown` list; Money rule 8).
    #[wasm_bindgen(js_name = agreementsVow)]
    pub fn agreements_vow(&self, specs: JsValue, name: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let e = view.vow(&unhex(name)?).map_err(lerr)?;
        to_js(&VowOut {
            name: hx(&e.name),
            signer: hx(&e.signer),
            void: e.void,
            versions: e.versions.iter().map(hx).collect(),
            latest: e.latest.iter().map(hx).collect(),
            words: e.words.clone(),
            offers: e.offers.iter().map(hx).collect(),
            sales: e
                .sales
                .iter()
                .map(|x| {
                    let (state, by) = match &x.state {
                        agreements::SaleState::Pending => ("pending", vec![]),
                        agreements::SaleState::Confirmed { by } => ("confirmed", by.iter().map(hx).collect()),
                        agreements::SaleState::Contested { by } => ("contested", by.iter().map(hx).collect()),
                        agreements::SaleState::Unknown => ("unknown", vec![]),
                    };
                    VowSaleOut { act: hx(&x.act), offer: hx(&x.offer), buyer: hx(&x.buyer), state: state.into(), by, evidence: x.evidence.iter().map(hx).collect() }
                })
                .collect(),
            unsigned: e.unsigned.iter().map(hx).collect(),
            unknown: e.unknown.iter().map(hx).collect(),
        })
    }

    /// What a collective owes now (F125, D5): its obligations that bind,
    /// and those it owes as a fork's successor, neither paid in full by the
    /// receipts held nor ended by a creditor's release.
    #[wasm_bindgen(js_name = agreementsOwes)]
    pub fn agreements_owes(&self, specs: JsValue, collective: &str) -> R<Vec<String>> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        Ok(view.owes(&unhex(collective)?).map_err(lerr)?.iter().map(hx).collect())
    }

    /// The pointer check (rule 18, F123): whether the payee pointer of
    /// `owners` counts for Agreements under `agreement`: "no-split-service",
    /// "ordinary", "bypasses" (with the addresses no service's own pointer
    /// carries, as hex) or "undetermined".
    #[wasm_bindgen(js_name = agreementsPointerCheck)]
    pub fn agreements_pointer_check(&self, specs: JsValue, owners: &str, agreement: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let c = view
            .pointer_check(&unhex(owners)?, &unhex(agreement)?)
            .map_err(lerr)?;
        let o = match c {
            agreements::PointerCheck::NoSplitService => PointerOut { kind: "no-split-service".into(), ..Default::default() },
            agreements::PointerCheck::Ordinary { pointer, service } => PointerOut {
                kind: "ordinary".into(),
                pointer: Some(hx(&pointer)),
                service: Some(hx(&service)),
                ..Default::default()
            },
            agreements::PointerCheck::Bypasses { pointer, missing, vault_missing } => PointerOut {
                kind: "bypasses".into(),
                pointer: Some(hx(&pointer)),
                missing: missing
                    .iter()
                    .map(|r| (hx(&r.module), r.address.iter().map(|b| format!("{b:02x}")).collect()))
                    .collect(),
                vault_missing: vault_missing
                    .iter()
                    .map(|e| (hx(&e.rail_module), e.source.iter().map(|b| format!("{b:02x}")).collect()))
                    .collect(),
                ..Default::default()
            },
            agreements::PointerCheck::Undetermined { reason } => PointerOut {
                kind: "undetermined".into(),
                reason: Some(reason),
                ..Default::default()
            },
        };
        to_js(&o)
    }

    /// A split, judged (rules 20, 21, 26; F121 Q9, F124 N10): whether it
    /// sums to what arrived, each fee and who received it, the holders it
    /// pays and was not delivered to, and every payout that does not match
    /// its stake.
    #[wasm_bindgen(js_name = agreementsSplit)]
    pub fn agreements_split(&self, specs: JsValue, id: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let e = view.split(&unhex(id)?).map_err(lerr)?;
        to_js(&SplitOut {
            publication: hx(&e.split.publication),
            sums: e.sums,
            payouts: e
                .split
                .payouts
                .iter()
                .map(|p| (hx(&p.receiver), p.amount, p.stake, p.fee_module.as_ref().map(hx)))
                .collect(),
            fees: e.fees.iter().map(|(m, r, n)| (hx(m), hx(r), *n)).collect(),
            undelivered: e.undelivered.iter().map(hx).collect(),
            collective: e.collective.as_ref().map(hx),
            mismatched: e.mismatched.iter().map(|m| (m.stake, hx(&m.holder), m.paid, m.due)).collect(),
            problems: e.problems.clone(),
            in_force: hx(&e.in_force),
            unevidenced: e.unevidenced.iter().map(hx).collect(),
            unplanned: e.unplanned.iter().map(hx).collect(),
            turns_unknown: e.turns_unknown.clone(),
            breaks: e
                .breaks
                .iter()
                .map(|b| {
                    let pairs = |v: &[(mor_core::hash::Hash, u64)]| v.iter().map(|(h, n)| (hx(h), *n)).collect::<Vec<_>>();
                    match b {
                        agreements::ChainBreak::Reset { stake, with } => BreakOut { stake: *stake, kind: "reset".into(), with: with.iter().map(hx).collect(), ..Default::default() },
                        agreements::ChainBreak::Fork { stake, previous, with } => {
                            BreakOut { stake: *stake, kind: "fork".into(), previous: Some(hx(previous)), with: with.iter().map(hx).collect(), ..Default::default() }
                        }
                        agreements::ChainBreak::Count { stake, carried, expected } => BreakOut { stake: *stake, kind: "count".into(), carried: pairs(carried), expected: pairs(expected), ..Default::default() },
                        agreements::ChainBreak::NoCount { stake } => BreakOut { stake: *stake, kind: "no-count".into(), ..Default::default() },
                    }
                })
                .collect(),
            count_unknown: e.count_unknown.clone(),
            numbering: e.numbering.as_ref().map(|n| match n {
                agreements::NumberBreak::Unnumbered => NumberingOut { kind: "unnumbered".into(), number: None, with: vec![] },
                agreements::NumberBreak::Repeated { number, with } => NumberingOut { kind: "repeated".into(), number: Some(*number), with: with.iter().map(hx).collect() },
            }),
            cites: e.cites.iter().map(hx).collect(),
            tally: e.split.tally.iter().flatten().map(|(st, v)| (*st, v.iter().map(|(h, n)| (hx(h), *n)).collect())).collect(),
        })
    }

    /// What a split service owes (Agreements rule 29): every incoming receipt and
    /// payer's claim without its split, and every payout without the
    /// receiver's receipt, each naming one receiver and one agreement.
    #[wasm_bindgen(js_name = agreementsServiceAccount)]
    pub fn agreements_service_account(&self, specs: JsValue, service: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let a = view.service_account(&unhex(service)?).map_err(lerr)?;
        to_js(&ServiceAccountOut {
            service: hx(&a.service),
            unsplit: a.unsplit.iter().map(|u| (hx(&u.payment), u.claim, hx(&u.receiver), hx(&u.agreement), hx(&u.amount.unit), u.amount.value)).collect(),
            unpaid: a.unpaid.iter().map(|u| (hx(&u.split), u.payout, hx(&u.receiver), hx(&u.agreement), u.amount, u.received)).collect(),
        })
    }

    /// A public domain release, judged (rule 17, F121 shape D).
    #[wasm_bindgen(js_name = agreementsRelease)]
    pub fn agreements_release(&self, specs: JsValue, id: &str) -> R<JsValue> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        let e = view.release(&unhex(id)?).map_err(lerr)?;
        to_js(&ReleaseOut {
            complete: e.complete,
            why: e.why.clone(),
            work: hx(&e.release.work),
            stakes: e.release.stakes.iter().map(|(a, i)| (hx(a), *i)).collect(),
            claims: e.release.claims.iter().map(hx).collect(),
            publications: e.release.keys.iter().map(|(p, _)| hx(p)).collect(),
            holders: e.holders.iter().map(hx).collect(),
            signed: e.signed.iter().map(hx).collect(),
            timed: e.release.timed.as_ref().map(|(_, k)| hx(k)),
        })
    }

    /// Whether a claim on a work is shown as made after its release: the
    /// release, if so (F121, D).
    #[wasm_bindgen(js_name = agreementsClaimAfterRelease)]
    pub fn agreements_claim_after_release(&self, specs: JsValue, claim: &str, work: &str) -> R<Option<String>> {
        let s = specs_of(specs)?;
        let view = s.view(&self.inner)?;
        Ok(view
            .claim_after_release(&unhex(claim)?, &unhex(work)?)
            .map_err(lerr)?
            .map(|h| hx(&h)))
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ForkOut {
    complete: bool,
    /// Whether it is the ending that counts (F143); null while judged within that choice.
    counts: Option<bool>,
    why: Option<String>,
    agreement: String,
    collective: String,
    /// Each side: its successor, and its members.
    sides: Vec<(String, Vec<String>)>,
    voices: Vec<String>,
    signed: Vec<String>,
    leaving: Vec<String>,
    shares: Vec<u64>,
    by_count: bool,
    kept: Vec<(String, u64)>,
    debts: Vec<(String, Vec<u64>)>,
    unassigned: Vec<String>,
    named_shares: Vec<(String, u64, Vec<u64>)>,
    successors: Vec<Option<String>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ClosingOut {
    complete: bool,
    /// Whether it is the ending that counts (F143); null while judged within that choice.
    counts: Option<bool>,
    why: Option<String>,
    collective: String,
    voices: Vec<String>,
    signed: Vec<String>,
    holds: Vec<(String, u64)>,
    open_debts: Vec<String>,
    /// The money owed back it names as left open (field 4; F197, F416):
    /// `[payment, notice, holder or null]`.
    left_open: Vec<(String, String, Option<String>)>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DoneOut {
    done: bool,
    why: Option<String>,
}

#[derive(Serialize)]
struct DeclarationNamingOut {
    act: String,
    signer: String,
    agreement: String,
    clause: String,
    outcomes: Vec<u64>,
    /// The contests of it the party signed (type 14; BQ4, F188): shown
    /// beside it; a contest voids nothing (rule 52).
    contests: Vec<String>,
}

#[derive(Serialize)]
struct RollbackRegistersOut {
    error: Option<String>,
    departures: Vec<DepartureOut>,
}

/// A work's owners as recorded, for `agreementsWorkOwners`.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
struct WorkOwnersOut {
    work: String,
    claims: Vec<String>,
    contested: bool,
    agreements: Vec<String>,
    default_holder: Option<String>,
    holders: Vec<HoldersOut>,
}

#[derive(Serialize, Debug, PartialEq)]
struct HoldersOut {
    agreement: String,
    holders: Vec<(String, u64)>,
}

/// The holders an ownership agreement's version writes in its stake
/// (field 7; one stake, rule 15), each named by its identity: a collective
/// is one holder among them.
fn stake_holders(t: &agreements::Terms) -> Vec<(Hash, u64)> {
    holders_written(t.stakes.iter().flatten().next())
}

fn holders_written(stake: Option<&agreements::Stake>) -> Vec<(Hash, u64)> {
    stake.map(|st| st.holders.iter().filter_map(|(w, n)| w.id().map(|h| (*h, *n))).collect()).unwrap_or_default()
}

fn work_owners_out(o: &agreements::WorkOwners, written: &[(Hash, Vec<(Hash, u64)>)]) -> WorkOwnersOut {
    WorkOwnersOut {
        work: hx(&o.work),
        claims: o.claims.iter().map(hx).collect(),
        contested: o.contested,
        agreements: o.agreements.iter().map(hx).collect(),
        default_holder: o.default_holder.as_ref().map(hx),
        holders: written.iter().map(|(a, hs)| HoldersOut { agreement: hx(a), holders: hs.iter().map(|(h, n)| (hx(h), *n)).collect() }).collect(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OwedBackOut {
    payment: String,
    /// The payer the payment names, owed it back (Money rule 17). A
    /// payment naming no payer is a gift and owes nothing back.
    to: String,
    unit: String,
    value: u64,
    still_broken: bool,
    /// Whether it rests on whether two records whose payment is not stated
    /// are one payment (Money rule 12): whether it is owed is unknown.
    unknown: bool,
}

#[derive(Serialize)]
struct SplitNumbersOut {
    numbers: Vec<(u64, String)>,
    gaps: Vec<u64>,
    repeated: Vec<u64>,
    unnumbered: Vec<String>,
}

#[derive(Serialize)]
struct DealForkOut {
    reference: String,
    branches: Vec<Vec<String>>,
    /// Where the fork is tangled (F188, DQ1 to DQ4), why: the deal stays on
    /// its reference until one clean settlement.
    tangled: Option<&'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ForkAlarmOut {
    named: String,
    held: String,
    shared: String,
    kind: &'static str,
    held_line: Vec<String>,
    named_line: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PurchaseOut {
    verdict: String,
    why: Option<String>,
    claim: Option<(String, String)>,
    refund_to: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DebtReleaseOut {
    counts: bool,
    why: Option<String>,
    obligation: String,
    against: Vec<String>,
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct PointerOut {
    kind: String,
    pointer: Option<String>,
    service: Option<String>,
    missing: Vec<(String, String)>,
    vault_missing: Vec<(String, String)>,
    reason: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SplitOut {
    /// The publication it follows (split field 3), by its first version.
    publication: String,
    sums: Option<bool>,
    payouts: Vec<(String, u64, Option<u64>, Option<String>)>,
    fees: Vec<(String, String, u64)>,
    undelivered: Vec<String>,
    collective: Option<String>,
    /// (stake index, holder, paid, due) for each payout not matching (N10).
    mismatched: Vec<(u64, String, u64, u64)>,
    /// What makes it no split of the named service under the agreement in
    /// force (rules 20, 26): any entry breaks it.
    problems: Vec<String>,
    /// The version in force, against which the payouts are judged.
    in_force: String,
    /// Receivers of role payouts whose evidence does not hold (rule 22).
    unevidenced: Vec<String>,
    /// Receivers of fee and named-receiver payouts, which only the split
    /// plan (format open) could justify.
    unplanned: Vec<String>,
    /// Stakes whose tied leftover units cannot be checked: the turns cannot
    /// be read from the previous split act for the stake (F165, F171).
    turns_unknown: Vec<u64>,
    /// Breaks of the service's tally chain (rule 15a, rule 46b, F171): any
    /// breaks the plan.
    breaks: Vec<BreakOut>,
    /// Stakes whose running count cannot be checked from the acts held.
    count_unknown: Vec<u64>,
    /// A deal's split whose number breaks the plan (QF4, F190): null, or
    /// `{ kind: "unnumbered" }`, or `{ kind: "repeated", number, with }`.
    numbering: Option<NumberingOut>,
    /// The acts the split's envelope cites.
    cites: Vec<String>,
    /// The running count it carries, per stake: `[stake, [[hex, count]]]`
    /// (field 4, PROPOSED format).
    tally: Vec<(u64, Vec<(String, u64)>)>,
}

/// A deal's split whose number breaks the plan (QF4, F190).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NumberingOut {
    kind: String,
    number: Option<u64>,
    with: Vec<String>,
}

/// A break of a split service's tally chain (F171): `kind` "reset" (it and
/// `with` cite no previous split), "fork" (it and `with` cite `previous`),
/// "count" (it carries `carried`, the text gives `expected`), "no-count".
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct BreakOut {
    stake: u64,
    kind: String,
    with: Vec<String>,
    previous: Option<String>,
    carried: Vec<(String, u64)>,
    expected: Vec<(String, u64)>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ServiceAccountOut {
    service: String,
    /// (payment, is a payer's claim, receiver, agreement, unit, value).
    unsplit: Vec<(String, bool, String, String, String, u64)>,
    /// (split, payout index, receiver, agreement, amount, received).
    unpaid: Vec<(String, usize, String, String, u64, u64)>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReleaseOut {
    complete: bool,
    why: Option<String>,
    work: String,
    stakes: Vec<(String, u64)>,
    claims: Vec<String>,
    publications: Vec<String>,
    holders: Vec<String>,
    signed: Vec<String>,
    /// A timed release (N11): the identity that delivers the keys.
    timed: Option<String>,
}

// ---------------------------------------------------------------- split chain keys

/// Randomness from the platform, for the share dealing's polynomials.
struct PlatformRng;

impl rand_core::RngCore for PlatformRng {
    fn next_u32(&mut self) -> u32 {
        u32::from_le_bytes(random::<4>())
    }
    fn next_u64(&mut self) -> u64 {
        u64::from_le_bytes(random::<8>())
    }
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        getrandom::getrandom(dest).expect("crypto.getRandomValues");
    }
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand_core::Error> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl rand_core::CryptoRng for PlatformRng {}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct HolderIn {
    /// 0 a member, 1 a custodian, 2 an escrow.
    role: u8,
    identity: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DealIn {
    /// "words" or "hex": the seed Module that derives the key.
    seed_module: String,
    scheme: u8,
    index: u64,
    threshold: u64,
    holders: Vec<HolderIn>,
}

#[derive(Serialize)]
struct DealOut {
    /// One encoded share message (air-gapped Module 2.4) per holder, in order.
    shares: Vec<serde_bytes::ByteBuf>,
    scheme: u8,
    commit: String,
    fingerprint: String,
}

/// Deal a fresh chain key of a collective as shares, any `threshold` of
/// which rebuild it, with Pedersen commitments (air-gapped Module, section
/// 5; Agreements rule 36; F97). The key itself is never returned: only the
/// shares, its commitment and the dealing's fingerprint. **Test
/// collectives only**: here the dealing device is this program, in
/// software; a real collective deals on an offline device.
#[wasm_bindgen(js_name = dealChainKey)]
pub fn deal_chain_key(input: JsValue) -> R<JsValue> {
    use mor_airgap::msg::{Holder, Message, Role};
    use mor_airgap::seed::SeedModule;
    use mor_airgap::shares;
    let d: DealIn = from_js(input)?;
    if !(2..=3).contains(&d.scheme) {
        return Err(err("chain-key schemes are 2 and 3"));
    }
    if d.threshold == 0 || d.threshold > d.holders.len() as u64 {
        return Err(err("1 ≤ threshold ≤ holders"));
    }
    let module =
        SeedModule::from_name(&d.seed_module).ok_or_else(|| err("seed Module: words or hex"))?;
    let holders = d
        .holders
        .iter()
        .map(|h| {
            Ok(Holder {
                role: match h.role {
                    0 => Role::Member,
                    1 => Role::Custodian,
                    2 => Role::Escrow,
                    _ => return Err(err("a holder's role is 0, 1 or 2")),
                },
                identity: h.identity.as_deref().map(unhex).transpose()?,
            })
        })
        .collect::<R<Vec<_>>>()?;
    let mut rng = PlatformRng;
    let seed = shares::fresh_dealable_seed(module, &mut rng);
    let dealt = shares::deal(&seed, d.scheme, d.index, d.threshold, holders, &mut rng);
    let dealing = dealt[0].dealing.clone();
    to_js(&DealOut {
        shares: dealt
            .into_iter()
            .map(|s| serde_bytes::ByteBuf::from(Message::Share(s).encode()))
            .collect(),
        scheme: d.scheme,
        commit: hx(&dealing.chain_key.commit),
        fingerprint: hx(&dealing.fingerprint()),
    })
}

fn share_of(bytes: &[u8]) -> R<mor_airgap::msg::Share> {
    use mor_airgap::msg::{kind, Message};
    match Message::decode_kind(bytes, kind::SHARE).map_err(err)? {
        Message::Share(s) => Ok(s),
        _ => Err(err("not a share")),
    }
}

#[derive(Serialize)]
struct ShareOut {
    x: u64,
    threshold: u64,
    holders: usize,
    index: u64,
    scheme: u8,
    commit: String,
    fingerprint: String,
}

/// A holder's own check of their share against the dealing's commitments
/// (Module 5.1). Throws if it does not lie on them. Returns what the holder
/// compares with every other holder: the dealing's fingerprint.
#[wasm_bindgen(js_name = verifyShare)]
pub fn verify_share(bytes: &[u8]) -> R<JsValue> {
    let s = share_of(bytes)?;
    mor_airgap::shares::verify_share(&s).map_err(err)?;
    let d = &s.dealing;
    to_js(&ShareOut {
        x: s.x,
        threshold: d.threshold,
        holders: d.holders.len(),
        index: d.index,
        scheme: match d.chain_key.scheme {
            Scheme::Founding(n) => n,
            _ => 0,
        },
        commit: hx(&d.chain_key.commit),
        fingerprint: hx(&d.fingerprint()),
    })
}

#[derive(Serialize)]
struct PaperOut {
    x: u64,
    #[serde(with = "serde_bytes")]
    value: Vec<u8>,
    threshold: u64,
    holders: usize,
    index: u64,
    scheme: u8,
    commit: String,
    fingerprint: String,
}

/// A share as its holder writes it on paper (H18: its number and its value,
/// the blinding dropped), after the holder's own check against the dealing
/// (Module 5.1). Throws if the share does not lie on the commitments.
#[wasm_bindgen(js_name = shareOnPaper)]
pub fn share_on_paper(bytes: &[u8]) -> R<JsValue> {
    let s = share_of(bytes)?;
    mor_airgap::shares::verify_share(&s).map_err(err)?;
    let d = &s.dealing;
    let (x, value) = mor_airgap::shares::paper(&s);
    to_js(&PaperOut {
        x,
        value: value.to_vec(),
        threshold: d.threshold,
        holders: d.holders.len(),
        index: d.index,
        scheme: match d.chain_key.scheme {
            Scheme::Founding(n) => n,
            _ => 0,
        },
        commit: hx(&d.chain_key.commit),
        fingerprint: hx(&d.fingerprint()),
    })
}

#[derive(Deserialize)]
struct PaperIn {
    x: u64,
    #[serde(with = "serde_bytes")]
    value: Vec<u8>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FromPaperIn {
    /// "words" or "hex".
    seed_module: String,
    scheme: u8,
    index: u64,
    /// The chain-key commitment the collective's chain holds for this key.
    commit: String,
    papers: Vec<PaperIn>,
}

/// Rebuild a collective's chain key from paper shares alone (H18), checked
/// against the commitment its own chain holds; no dealing needed. Returns the
/// FIPS 205 seeds to sign one rotation with. **Test collectives only**, and
/// the stand-in for Kišib in tests.
#[wasm_bindgen(js_name = rebuildChainKeyFromPaper)]
pub fn rebuild_chain_key_from_paper(input: JsValue) -> R<JsValue> {
    use mor_airgap::seed::SeedModule;
    let i: FromPaperIn = from_js(input)?;
    let module = SeedModule::from_name(&i.seed_module).ok_or_else(|| err("seed Module: words or hex"))?;
    let commit = unhex(&i.commit)?;
    let papers = i
        .papers
        .iter()
        .map(|p| Ok((p.x, <[u8; 32]>::try_from(p.value.as_slice()).map_err(|_| err("a share's value is 32 bytes"))?)))
        .collect::<R<Vec<_>>>()?;
    let seed = mor_airgap::shares::rebuild_from_paper(module, i.scheme, i.index, &commit, &papers).map_err(err)?;
    to_js(&RebuiltOut {
        scheme: i.scheme,
        seeds: seed.key_seeds(i.scheme, i.index).to_vec(),
        commit: i.commit,
    })
}

#[derive(Serialize)]
struct RebuiltOut {
    scheme: u8,
    #[serde(with = "serde_bytes")]
    seeds: Vec<u8>,
    commit: String,
}

/// Rebuild a collective's chain key from `threshold` shares, each checked,
/// and check it against the dealing's commitment (Module 5.1: the rebuild
/// check; at a rotation, the rotating device). Returns the FIPS 205 seeds to
/// sign one rotation with. **Test collectives only.**
#[wasm_bindgen(js_name = rebuildChainKey)]
pub fn rebuild_chain_key(shares: Vec<js_sys::Uint8Array>) -> R<JsValue> {
    let shares = shares
        .iter()
        .map(|b| share_of(&b.to_vec()))
        .collect::<R<Vec<_>>>()?;
    let (seed, d) = mor_airgap::shares::rebuild(&shares).map_err(err)?;
    let scheme = match d.chain_key.scheme {
        Scheme::Founding(n @ (2 | 3)) => n,
        _ => return Err(err("the dealing's chain-key scheme")),
    };
    let key = seed.key(scheme, d.index);
    if key.commitment() != d.chain_key.commit {
        return Err(err(mor_airgap::shares::ShareError::WrongKey));
    }
    to_js(&RebuiltOut {
        scheme,
        seeds: seed.key_seeds(scheme, d.index).to_vec(),
        commit: hx(&d.chain_key.commit),
    })
}

// ---------------------------------------------------------------- media

/// The work hash of a plaintext, `tagged_hash("MOR/work", plaintext)` (Envelopes, "Media").
#[wasm_bindgen(js_name = workHash)]
pub fn work_hash(plaintext: &[u8]) -> String {
    hx(&mor_core::hash::work_hash(plaintext))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LockedOut {
    #[serde(with = "serde_bytes")]
    locked: Vec<u8>,
    #[serde(with = "serde_bytes")]
    key: Vec<u8>,
    #[serde(with = "serde_bytes")]
    nonce: Vec<u8>,
    locked_hash: String,
    work_hash: String,
}

/// Lock a media object with a fresh content key and nonce (Envelopes,
/// "Media": XChaCha20-Poly1305, no associated data).
#[wasm_bindgen(js_name = lockMedia)]
pub fn lock_media(plaintext: &[u8]) -> R<JsValue> {
    let key = random::<32>();
    let nonce = random::<24>();
    let locked = mor_core::lock::lock(plaintext, &key, &nonce);
    to_js(&LockedOut {
        locked_hash: hx(&mor_core::hash::sha256(&locked)),
        work_hash: work_hash(plaintext),
        locked,
        key: key.to_vec(),
        nonce: nonce.to_vec(),
    })
}

/// Open a locked media object. Throws if the key and nonce do not open it.
/// The caller checks the plaintext against the work hash (Envelopes rule 14).
#[wasm_bindgen(js_name = openMedia)]
pub fn open_media(locked: &[u8], key: &[u8], nonce: &[u8]) -> R<Vec<u8>> {
    mor_core::lock::unlock(
        locked,
        &arr::<32>(key, "a content key")?,
        &arr::<24>(nonce, "a nonce")?,
    )
    .map_err(|_| err("the key does not open these bytes"))
}

// ---------------------------------------------------------------- written for people (Identity draft 14, F349)

fn form_kind(label: &str) -> R<mor_core::textual::Kind> {
    mor_core::textual::Kind::of_label(label).ok_or_else(|| err(format!("no such label: {label} (mid, mact, mkey, mspec, mwork)")))
}

/// An object's short form: bech32m, lowercase, under its label (`mid`,
/// `mact`, `mkey`, `mspec`, `mwork`). A key's data is Identity's
/// `[scheme, key]` in deterministic CBOR; every other is a 32-byte hash.
#[wasm_bindgen(js_name = formEncode)]
pub fn form_encode(label: &str, data: &[u8]) -> R<String> {
    let k = form_kind(label)?;
    if k.is_hash() && data.len() != 32 {
        return Err(err(format!("{} is a 32-byte hash", k.words())));
    }
    Ok(mor_core::textual::encode(k, data))
}

/// The where-it-lives form: the short form, then each hint after `?r=`.
#[wasm_bindgen(js_name = formWithHints)]
pub fn form_with_hints(label: &str, data: &[u8], hints: Vec<String>) -> R<String> {
    let k = form_kind(label)?;
    let h: Vec<&str> = hints.iter().map(String::as_str).collect();
    Ok(mor_core::textual::with_hints(k, data, &h))
}

#[derive(Serialize)]
struct FormRead {
    label: &'static str,
    data: String,
    hints: Vec<String>,
    bare: bool,
}

/// Read a string where `want` is asked: its short form, its where-it-lives
/// form, or bare hex for a 32-byte hash. Refused, in words, otherwise: a
/// broken checksum, mixed case, a label the core does not define, or
/// another kind than the one asked ("this is an act (mact), not an identity
/// (mid)").
#[wasm_bindgen(js_name = formRead)]
pub fn form_read(s: &str, want: &str) -> R<JsValue> {
    let k = form_kind(want)?;
    let r = mor_core::textual::read(s, k).map_err(|e| err(e.to_string()))?;
    to_js(&FormRead { label: r.kind.label(), data: hex::encode(&r.data), hints: r.hints, bare: r.bare })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AmountOut {
    unit: String,
    value: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct OwedOut {
    declared_by: String,
    debtor: String,
    creditor: String,
    amount: AmountOut,
    agreement: String,
}

fn owed_out(o: &agreements::ForwardOwed) -> OwedOut {
    OwedOut { declared_by: hx(&o.declared_by), debtor: hx(&o.debtor), creditor: hx(&o.creditor), amount: AmountOut { unit: hx(&o.amount.unit), value: o.amount.value }, agreement: hx(&o.agreement) }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RouteOut {
    route: &'static str,
    hops: Vec<String>,
    at: Option<String>,
    why: Option<String>,
    agreement: Option<String>,
    owed: Option<OwedOut>,
    near: Vec<(String, String)>,
}

fn route_out(r: &agreements::RouteVerdict) -> RouteOut {
    use agreements::RouteVerdict as V;
    let hs = |v: &[Hash]| v.iter().map(hx).collect::<Vec<_>>();
    match r {
        V::Valid { hops } => RouteOut { route: "valid", hops: hs(hops), at: None, why: None, agreement: None, owed: None, near: vec![] },
        V::Stopped { hops, at, owed, near } => RouteOut {
            route: "stopped",
            hops: hs(hops),
            at: Some(hx(at)),
            why: None,
            agreement: Some(hx(&owed.agreement)),
            owed: Some(owed_out(owed)),
            near: near.iter().map(|(x, w)| (hx(x), w.clone())).collect(),
        },
        V::Broken { hops, at, agreement, why } => RouteOut { route: "broken", hops: hs(hops), at: Some(hx(at)), why: Some(why.clone()), agreement: agreement.as_ref().map(hx), owed: None, near: vec![] },
        V::Unknown { at, why } => RouteOut { route: "unknown", hops: vec![], at: Some(hx(at)), why: Some(why.clone()), agreement: None, owed: None, near: vec![] },
    }
}

#[cfg(test)]
mod work_owners_shape {
    //! `agreementsWorkOwners`' shape (the Dubsar Suite's round 10, F415):
    //! the core's `work_owners`, every hash as hex, the default holder null
    //! where none, each agreement in force with its stake's holders as
    //! written, a collective one holder among them.
    use super::*;
    use mor_core::hash::sha256;

    #[test]
    fn a_work_held_by_a_person_and_a_collective_reads_two_holders() {
        let (river, collective, agreement, claim, work) = (sha256(b"river"), sha256(b"a collective"), sha256(b"the agreement in force"), sha256(b"the claim"), sha256(b"the work"));
        let stake = agreements::Stake { object: agreements::Who::Id(work), holders: vec![(agreements::Who::Id(river), 500_000), (agreements::Who::Id(collective), 500_000)] };
        let o = agreements::WorkOwners { work, claims: vec![claim], contested: false, agreements: vec![agreement], default_holder: None };
        let out = work_owners_out(&o, &[(agreement, holders_written(Some(&stake)))]);
        assert_eq!(out.default_holder, None);
        assert_eq!(out.holders, vec![HoldersOut { agreement: hx(&agreement), holders: vec![(hx(&river), 500_000), (hx(&collective), 500_000)] }]);
        assert_eq!((out.work, out.claims, out.contested, out.agreements), (hx(&work), vec![hx(&claim)], false, vec![hx(&agreement)]));
    }

    #[test]
    fn a_collectives_claim_with_no_agreement_names_the_collective_the_default_holder() {
        let (collective, claim, work) = (sha256(b"a collective"), sha256(b"its claim"), sha256(b"the work"));
        let o = agreements::WorkOwners { work, claims: vec![claim], contested: false, agreements: vec![], default_holder: Some(collective) };
        let out = work_owners_out(&o, &[]);
        assert_eq!(out.default_holder, Some(hx(&collective)));
        assert!(out.holders.is_empty());
        // "This" (the agreement itself) is no holder a client can name.
        assert!(holders_written(Some(&agreements::Stake { object: agreements::Who::This, holders: vec![(agreements::Who::This, 1_000_000)] })).is_empty());
    }
}
