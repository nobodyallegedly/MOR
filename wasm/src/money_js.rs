//! The Money MIR for the TypeScript clients: its act formats, made and read
//! by the core, the vault a chain declares, and where a payment may go
//! (Money rule 3). The payment cMIP, the rail Modules and the anchoring cMIP
//! are not here: they are in the Dubsar repository's copy of this crate.
//!
//! As everywhere in these bindings, the core library decides; the client
//! only fetches, stores and shows. Hashes are hex strings; bytes are
//! `Uint8Array`s.

use super::{arr, err, from_js, hx, to_js, unhex, Verifier, R};
use mor_core::cbor::{self, Value};
use mor_core::hash::Hash;
use mor_core::identity::Payload as Id;
use mor_core::money::{self, Amount, Claim, Obligation, PayeePointer, Payload, Rail, Receipt, Referral, VaultEntry};
use serde::{Deserialize, Serialize};
use serde_bytes::ByteBuf;
use wasm_bindgen::prelude::*;

// ---------------------------------------------------------------- the Money MIR's acts

#[derive(Deserialize, Serialize, Clone)]
struct AmountIn {
    unit: String,
    value: u64,
}

impl AmountIn {
    fn core(&self) -> R<Amount> {
        Ok(Amount { unit: unhex(&self.unit)?, value: self.value })
    }
    fn of(a: &Amount) -> Self {
        AmountIn { unit: hx(&a.unit), value: a.value }
    }
}

#[derive(Deserialize, Serialize)]
struct RailIn {
    module: String,
    address: ByteBuf,
}

impl RailIn {
    fn core(&self) -> R<Rail> {
        Ok(Rail { module: unhex(&self.module)?, address: self.address.to_vec() })
    }
    fn of(r: &Rail) -> Self {
        RailIn { module: hx(&r.module), address: ByteBuf::from(r.address.clone()) }
    }
}

/// A claim's referral (Money field 6; rule 20): who led the payer to this
/// payment, and the act (a repost) the payer followed.
#[derive(Deserialize, Serialize)]
struct ReferralIn {
    identity: String,
    evidence: String,
}

/// A Money act's payload, as the page and the client name its fields.
#[derive(Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum MoneyIn {
    #[serde(rename_all = "camelCase")]
    Pointer { payee: String, version: u64, previous: Option<String>, rails: Vec<RailIn> },
    #[serde(rename_all = "camelCase")]
    Obligation { debtor: String, creditor: String, amount: AmountIn, pointer: String, agreement: Option<String> },
    /// `payer` an identity's hex hash; a bare key payer is not made here.
    #[serde(rename_all = "camelCase")]
    Receipt { rail: String, proof: ByteBuf, payer: Option<String>, payee: String, amount: AmountIn, fulfils: String, #[serde(default)] purchase: Option<(String, String)> },
    #[serde(rename_all = "camelCase")]
    Claim { rail: String, proof: ByteBuf, payee: String, amount: AmountIn, fulfils: String, disagrees: Option<String>, refund: Option<RailIn>, #[serde(default)] referral: Option<ReferralIn>, #[serde(default)] purchase: Option<(String, String)> },
    #[serde(rename_all = "camelCase")]
    Release { obligation: String },
    /// A price tag (Money type 5): exactly one of `bake` and `publication`;
    /// `price` absent withdraws the tag.
    #[serde(rename_all = "camelCase")]
    PriceTag { bake: Option<String>, publication: Option<String>, version: u64, previous: Option<String>, price: Option<AmountIn>, payee: String },
}

fn opt(h: &Option<String>) -> R<Option<Hash>> {
    h.as_deref().map(unhex).transpose()
}

impl MoneyIn {
    fn core(&self) -> R<Payload> {
        Ok(match self {
            MoneyIn::Pointer { payee, version, previous, rails } => Payload::PayeePointer(PayeePointer {
                payee: unhex(payee)?,
                version: *version,
                previous: opt(previous)?,
                rails: rails.iter().map(RailIn::core).collect::<R<_>>()?,
            }),
            MoneyIn::Obligation { debtor, creditor, amount, pointer, agreement } => Payload::Obligation(Obligation {
                debtor: unhex(debtor)?,
                creditor: unhex(creditor)?,
                amount: amount.core()?,
                pointer: unhex(pointer)?,
                agreement: opt(agreement)?,
            }),
            MoneyIn::Receipt { rail, proof, payer, payee, amount, fulfils, purchase } => Payload::Receipt(Receipt {
                rail: unhex(rail)?,
                proof: proof.to_vec(),
                payer: opt(payer)?,
                payee: unhex(payee)?,
                amount: amount.core()?,
                fulfils: unhex(fulfils)?,
                previous: None,
                forward: None,
                batch: None,
                purchase: purchase_of(purchase)?,
            }),
            MoneyIn::Claim { rail, proof, payee, amount, fulfils, disagrees, refund, referral, purchase } => Payload::Claim(Claim {
                rail: unhex(rail)?,
                proof: proof.to_vec(),
                payee: unhex(payee)?,
                amount: amount.core()?,
                fulfils: unhex(fulfils)?,
                disagrees: opt(disagrees)?,
                referral: referral.as_ref().map(|r| -> R<Referral> { Ok(Referral { identity: unhex(&r.identity)?, evidence: unhex(&r.evidence)? }) }).transpose()?,
                refund: refund.as_ref().map(RailIn::core).transpose()?,
                purchase: purchase_of(purchase)?,
                previous: None,
            }),
            MoneyIn::Release { obligation } => Payload::Release(money::Release { obligation: unhex(obligation)?, against: vec![] }),
            MoneyIn::PriceTag { bake, publication, version, previous, price, payee } => Payload::PriceTag(money::PriceTag {
                priced: match (opt(bake)?, opt(publication)?) {
                    (Some(b), None) => money::Priced::Bake(b),
                    (None, Some(p)) => money::Priced::Publication(p),
                    _ => return Err(err("a price tag names exactly one of a bake and a publication")),
                },
                version: *version,
                previous: opt(previous)?,
                price: price.as_ref().map(AmountIn::core).transpose()?,
                payee: unhex(payee)?,
            }),
        })
    }

    /// What a client is shown of a payload; a field this binding does not
    /// show (a forward, a batch, a purchase, a referral)
    /// is named in `more`, so nothing is shown as absent that is there.
    fn of(p: &Payload) -> (Self, Vec<&'static str>) {
        let mut more = vec![];
        let v = match p {
            Payload::PayeePointer(p) => MoneyIn::Pointer {
                payee: hx(&p.payee),
                version: p.version,
                previous: p.previous.as_ref().map(hx),
                rails: p.rails.iter().map(RailIn::of).collect(),
            },
            Payload::Obligation(o) => MoneyIn::Obligation {
                debtor: hx(&o.debtor),
                creditor: hx(&o.creditor),
                amount: AmountIn::of(&o.amount),
                pointer: hx(&o.pointer),
                agreement: o.agreement.as_ref().map(hx),
            },
            Payload::Receipt(r) => {
                if r.previous.is_some() {
                    more.push("a previous hop");
                }
                if r.forward.is_some() {
                    more.push("a forward");
                }
                if r.batch.is_some() {
                    more.push("a batch");
                }
                let payer = r.payer.as_ref().map(hx);
                MoneyIn::Receipt {
                    rail: hx(&r.rail),
                    proof: ByteBuf::from(r.proof.clone()),
                    payer,
                    payee: hx(&r.payee),
                    amount: AmountIn::of(&r.amount),
                    fulfils: hx(&r.fulfils),
                    purchase: r.purchase.as_ref().map(|p| (hx(&p.agreement), hx(&p.line))),
                }
            }
            Payload::Claim(c) => {
                if c.previous.is_some() {
                    more.push("a previous hop");
                }
                MoneyIn::Claim {
                    rail: hx(&c.rail),
                    proof: ByteBuf::from(c.proof.clone()),
                    payee: hx(&c.payee),
                    amount: AmountIn::of(&c.amount),
                    fulfils: hx(&c.fulfils),
                    disagrees: c.disagrees.as_ref().map(hx),
                    refund: c.refund.as_ref().map(RailIn::of),
                    referral: c.referral.as_ref().map(|r| ReferralIn { identity: hx(&r.identity), evidence: hx(&r.evidence) }),
                    purchase: c.purchase.as_ref().map(|p| (hx(&p.agreement), hx(&p.line))),
                }
            }
            Payload::Release(r) => {
                if !r.against.is_empty() {
                    more.push("what the creditor took instead");
                }
                MoneyIn::Release { obligation: hx(&r.obligation) }
            }
            Payload::PriceTag(t) => {
                let (bake, publication) = match &t.priced {
                    money::Priced::Bake(b) => (Some(hx(b)), None),
                    money::Priced::Publication(p) => (None, Some(hx(p))),
                };
                MoneyIn::PriceTag { bake, publication, version: t.version, previous: t.previous.as_ref().map(hx), price: t.price.as_ref().map(AmountIn::of), payee: hx(&t.payee) }
            }
        };
        (v, more)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MadeOut {
    #[serde(rename = "type")]
    type_: u64,
    #[serde(with = "serde_bytes")]
    payload: Vec<u8>,
}

/// A Money act's payload, encoded by the core and decoded back strictly
/// (Money, "Act formats"): `{ type, payload }`, to sign under the Money
/// MIR's spec hash. Throws where the core refuses it.
#[wasm_bindgen(js_name = moneyPayload)]
pub fn money_payload(input: JsValue) -> R<JsValue> {
    let p = from_js::<MoneyIn>(input)?.core()?;
    let bytes = cbor::encode(&Value::Map(p.to_map()));
    let back = super::payload_of(&bytes)?;
    Payload::decode(p.type_(), &back).map_err(err)?;
    to_js(&MadeOut { type_: p.type_(), payload: bytes })
}

#[derive(Serialize)]
struct ReadOut {
    act: MoneyIn,
    more: Vec<&'static str>,
}

/// A Money act's payload read strictly by its type: `{ act, more }`, `more`
/// naming fields present that `act` does not show. Throws where it is no
/// Money act of that type.
#[wasm_bindgen(js_name = moneyRead)]
pub fn money_read(type_: u32, payload: &[u8]) -> R<JsValue> {
    let p = Payload::decode(type_ as u64, &super::payload_of(payload)?).map_err(err)?;
    let (act, more) = MoneyIn::of(&p);
    to_js(&ReadOut { act, more })
}

/// A vault entry, as a person is shown it.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VaultOut {
    unit: String,
    rail_module: String,
    source: ByteBuf,
    limit: u64,
}

/// The vault a genesis or rotation's declarations slot sets: `undefined`
/// where it says nothing of the vault, `null` where it removes it, else
/// its entries (Money, "The vault").
#[wasm_bindgen(js_name = vaultOf)]
pub fn vault_of(money_spec: &str, act: &[u8]) -> R<JsValue> {
    let a = mor_core::act::Act::decode(act).map_err(err)?;
    let Ok(inside) = a.open(None) else { return Ok(JsValue::UNDEFINED) };
    let decls = match Id::decode(inside.type_, &inside.payload) {
        Ok(Id::Genesis(g)) => g.declarations,
        Ok(Id::Rotation(r)) => r.declarations,
        _ => None,
    };
    match money::vault_in(&unhex(money_spec)?, &decls.unwrap_or_default()).map_err(err)? {
        None => Ok(JsValue::UNDEFINED),
        Some(None) => Ok(JsValue::NULL),
        Some(Some(v)) => to_js(&v.iter().map(|e| VaultOut { unit: hx(&e.unit), rail_module: hx(&e.rail_module), source: ByteBuf::from(e.source.clone()), limit: e.limit }).collect::<Vec<_>>()),
    }
}

/// A vault declaration for a genesis or rotation's declarations slot, as
/// the genesis client passes declarations: `{ spec, kind, cbor }`; with no
/// entries (null), `{ spec, kind }`, which removes the vault (Money, "The
/// vault": a null value for kind 0 removes it).
#[wasm_bindgen(js_name = vaultDeclaration)]
pub fn vault_declaration(money_spec: &str, entries: JsValue) -> R<JsValue> {
    #[derive(Serialize)]
    struct Out {
        spec: String,
        kind: u64,
        #[serde(with = "serde_bytes", skip_serializing_if = "Option::is_none")]
        cbor: Option<Vec<u8>>,
    }
    let es: Option<Vec<VaultOut>> = from_js(entries)?;
    let value = match es {
        None => None,
        Some(es) => {
            let core = es
                .iter()
                .map(|e| Ok(VaultEntry { unit: unhex(&e.unit)?, rail_module: unhex(&e.rail_module)?, source: e.source.to_vec(), limit: e.limit }))
                .collect::<R<Vec<_>>>()?;
            if core.is_empty() {
                return Err(err("a vault has at least one entry; to remove it, give none (null)"));
            }
            Some(cbor::encode(&Value::Array(core.iter().map(VaultEntry::to_value).collect())))
        }
    };
    to_js(&Out { spec: money_spec.to_string(), kind: money::VAULT_KIND, cbor: value })
}

/// Money rule 3 (was 14a) on a vault in force: where a single payment of
/// this amount may go. `{ to: "flow" | "vault" | "nowhere", why }`.
#[wasm_bindgen(js_name = moneyDestination)]
pub fn money_destination(vault: JsValue, amount: JsValue) -> R<JsValue> {
    #[derive(Serialize)]
    struct Out {
        to: &'static str,
        why: String,
    }
    let es: Option<Vec<VaultOut>> = from_js(vault)?;
    let a = from_js::<AmountIn>(amount)?.core()?;
    let core = es
        .map(|es| es.iter().map(|e| Ok(VaultEntry { unit: unhex(&e.unit)?, rail_module: unhex(&e.rail_module)?, source: e.source.to_vec(), limit: e.limit })).collect::<R<Vec<_>>>())
        .transpose()?;
    to_js(&match money::destination(core.as_deref(), &a) {
        money::Destination::Flow => Out { to: "flow", why: "no larger than the vault's limit for its unit, or no vault declared: it goes to the flow (Money rule 3)".into() },
        money::Destination::Vault(_) => Out { to: "vault", why: "above the vault's limit for its unit: it must be paid to the vault (Money rule 3)".into() },
        money::Destination::Undeliverable(u) => Out { to: "nowhere", why: u.to_string() },
    })
}

fn purchase_of(p: &Option<(String, String)>) -> R<Option<money::Purchase>> {
    p.as_ref().map(|(a, l)| Ok(money::Purchase { agreement: unhex(a)?, line: unhex(l)? })).transpose()
}

// ---------------------------------------------------------------- the on-chain rail Module

/// The x-only public key of a secp256k1 secret (BIP 340): what an
/// on-chain rail address names as its request key.
#[wasm_bindgen(js_name = onchainKey)]
pub fn onchain_key(secret: &[u8]) -> R<String> {
    let k = k256::schnorr::SigningKey::from_bytes(&arr::<32>(secret, "a secret")?).map_err(|_| err("not a valid secret"))?;
    Ok(hex::encode(k.verifying_key().to_bytes()))
}

#[wasm_bindgen]
impl Verifier {
    /// The vault an identity's chain declares in force (Money rule 3), as
    /// this verifier holds the chain: `{ declaredBy, entries }`, or null
    /// where it declares none.
    #[wasm_bindgen(js_name = moneyVault)]
    pub fn money_vault(&self, money_spec: &str, identity: &str) -> R<JsValue> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Out {
            declared_by: String,
            entries: Vec<VaultOut>,
        }
        let money = unhex(money_spec)?;
        let res = self.inner.resolve(&unhex(identity)?);
        let mut out = None;
        for link in &res.links {
            let Some(h) = self.inner.get(&link.act) else { continue };
            let decls = match h.identity.as_ref().and_then(|x| x.as_ref().ok()) {
                Some(Id::Genesis(g)) => g.declarations.clone(),
                Some(Id::Rotation(r)) => r.declarations.clone(),
                _ => None,
            };
            match money::vault_in(&money, &decls.unwrap_or_default()) {
                Ok(Some(Some(v))) => out = Some((link.act, v)),
                Ok(Some(None)) => out = None,
                _ => {}
            }
        }
        match out {
            None => Ok(JsValue::NULL),
            Some((by, v)) => to_js(&Out {
                declared_by: hx(&by),
                entries: v.iter().map(|e| VaultOut { unit: hx(&e.unit), rail_module: hx(&e.rail_module), source: ByteBuf::from(e.source.clone()), limit: e.limit }).collect(),
            }),
        }
    }
}
