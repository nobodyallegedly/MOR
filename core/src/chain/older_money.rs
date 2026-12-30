//! **An older draft's Money, for the older Agreements module alone.** That
//! module ([`crate::agreements`]) asks the chain verifier for the standing of
//! its own Money acts (obligation, claim, release, price tag), and for whose
//! offer a price tag is, so the verifier still checks them here, by the older
//! formats ([`crate::agreements::old_money`]). Only acts under the older
//! Money's hash, the one given to [`Verifier::with_mirs`], come here. No act
//! of the text's Money does: those are [`crate::money`]'s
//! ([`Verifier::knowing_money`]).
//!
//! It goes when the older Agreements module does.

use super::{Held, Status, Uploader, Verifier};
use crate::act::{Act, Inside};
use crate::agreements::old_money::{check_signer, Citations, FinError, Payload, PriceTag, Priced};
use crate::hash::Hash;

/// Whether a price tag counts (Money rule 18), as [`Verifier::price_tag`]
/// reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TagCount {
    /// It counts: a payment naming it is a payment of its signer's price.
    Counts,
    /// Nobody's offer: a payment naming it buys nothing, and is owed back.
    Nobodys(&'static str),
    /// Not known to this verifier.
    Unknown(&'static str),
}

/// F295: whether an act of the older Money is in its type's format and signed
/// by whom that draft names (a pointer by its payee, an obligation by its
/// debtor, a receipt by its payee), and a price tag public.
pub(super) fn in_format(act: &Act, inside: &Inside) -> Result<(), FinError> {
    let signer = act
        .outside
        .signer
        .ok_or(FinError::Check("a Money act names its signer"))?;
    let p = Payload::decode(inside.type_, &inside.payload)?;
    if matches!(p, Payload::PriceTag(_)) && !act.outside.is_public() {
        return Err(FinError::Check(
            "a price tag is public (Money, \"Price tag (type 5)\")",
        ));
    }
    check_signer(&p, &signer, &Citations::of(inside))
}

impl Verifier {
    /// Whose offer a price tag is (Money rule 18), as a verifier reading
    /// Money and Envelopes can tell: on a bare bake, it counts only signed
    /// by the bake's uploader, its signer; under a publication, who may sign
    /// it is Agreements' to judge (the publication's split service or the
    /// party it designates), unknown here. `None` for an act that is no
    /// price tag held.
    pub fn price_tag(&self, id: &Hash) -> Option<(PriceTag, TagCount)> {
        let (money_spec, _) = self.ack_specs?;
        let (envelopes, _) = self.never_ack_specs?;
        let x = self.acts.get(id)?;
        if x.inside.spec != money_spec {
            return None;
        }
        let Ok(Payload::PriceTag(t)) = Payload::decode(x.inside.type_, &x.inside.payload) else {
            return None;
        };
        let count = match self.status(id) {
            Status::Invalid => TagCount::Nobodys("the tag is invalid"),
            Status::Unknown => TagCount::Unknown("the tag's standing is unknown"),
            Status::Valid => match &t.priced {
                Priced::Publication(_) => TagCount::Unknown("under a publication, who may sign the tag is Agreements' to judge (rule 18)"),
                Priced::Bake(b) => match self.acts.get(b) {
                    None => TagCount::Unknown("the bake it prices is not held"),
                    Some(bake) if bake.inside.spec != envelopes || bake.inside.type_ != crate::envelopes::types::BAKE => {
                        TagCount::Nobodys("field 0 names no bake")
                    }
                    Some(_) if matches!(self.bake_uploader(b), Some(Uploader::Unknown(_))) => {
                        TagCount::Unknown("the bake's uploader is not known without Agreements: it names another chain, a collective's perhaps")
                    }
                    Some(bake) if bake.signer() == x.signer() => TagCount::Counts,
                    Some(_) => TagCount::Nobodys("a tag on a bare bake counts only signed by its uploader (rule 18)"),
                },
            },
            _ => TagCount::Unknown("the tag is not yet valid"),
        };
        Some((t, count))
    }

    /// A price tag's later version (Money, "Price tag (type 5)"): whether it
    /// continues the version its field 3 names (same signer, same bake or
    /// publication, version one more) on the chain of the first version its
    /// `objects` name; `None` while either is not held; `Some(true)` for any
    /// other act, and for a first version.
    pub(super) fn tag_continues(&self, x: &Held) -> Option<bool> {
        let Some((money_spec, _)) = self.ack_specs else {
            return Some(true);
        };
        let tag = |h: &Held| match Payload::decode(h.inside.type_, &h.inside.payload) {
            Ok(Payload::PriceTag(t)) if h.inside.spec == money_spec => Some(t),
            _ => None,
        };
        let Some(t) = tag(x) else { return Some(true) };
        let Some(prev_id) = t.previous else {
            return Some(true);
        };
        let Some((first_id, _)) = t.follows(&Citations::of(&x.inside)) else {
            return Some(false);
        };
        let prev = self.acts.get(&prev_id)?;
        let Some(pt) = tag(prev) else {
            return Some(false);
        };
        let (Some(signer), Some(ps)) = (x.signer(), prev.signer()) else {
            return Some(false);
        };
        if !t.continues(signer, &pt, &prev_id, ps) {
            return Some(false);
        }
        // The chain is the first version: the previous one itself, or the
        // first its own objects name.
        let first_of_prev = match pt.previous {
            None => prev_id,
            Some(_) => pt.follows(&Citations::of(&prev.inside)).map(|(f, _)| f)?,
        };
        Some(first_of_prev == first_id)
    }
}
