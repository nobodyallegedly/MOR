//! The owning side of step 12b, read from what a verifier holds: who made
//! a work and who owns it as recorded (the work claim, F218), and a stake
//! transfer judged on the seller's own line (F217).

use super::*;
use crate::agreements::open_formats::{StakeTransfer, WorkClaim};

/// What MOR can record about a work's claims, read (rule 15; F218).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkOwners {
    pub work: Hash,
    /// The work claims that count (public or addressed to every creator
    /// they name, OF16 a), bound by every creator's signature, ascending.
    pub claims: Vec<Hash>,
    /// Two or more bound claims on the work: openly contested (rule 15),
    /// shown as recorded, never as legitimacy.
    pub contested: bool,
    /// The agreements, as in force, whose stakes write shares in the work:
    /// their holders are the owners as recorded (rules 15b, N12).
    pub agreements: Vec<Hash>,
    /// Where no agreement writes shares in the work and one claim binds
    /// it: the creator who opened that claim, the default holder (F218): a
    /// collective, for a claim a member signed for it (rule 58, F412).
    pub default_holder: Option<Hash>,
}

/// A stake transfer, judged (rule 14; F217).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferEval {
    pub id: Hash,
    pub transfer: StakeTransfer,
    pub seller: Hash,
    /// Whether it takes effect: valid; the seller holds at least the share
    /// sold in the version named; the seller signed it by a chain
    /// signature, which fixes its place on the seller's own line (F132,
    /// F217); and the buyer completed it by a signature act (rule 14).
    pub effective: bool,
    pub problems: Vec<String>,
    /// The position of the seller's chain signature on the seller's
    /// identity chain: the transfer's place on the seller's own line.
    pub place: Option<u64>,
    /// The seller's payout receipts for that stake whose binding lies at
    /// or after that place: wrong receipts, counting for nothing (F217);
    /// each payout is owed to the buyer as the split service's open
    /// obligation (rule 29), in the share sold.
    pub wrong_receipts: Vec<Hash>,
    /// Splits paying the seller on that stake after the transfer, by any
    /// receipt or none: shown beside the transfer to a co-owner's and the
    /// buyer's client (F217, client conformance). The window before the
    /// service's first split citing it is a stated cost, legible.
    pub splits_paying_seller: Vec<Hash>,
    /// What the seller still held of the stake at the transfer's place on
    /// its own line (F224): its share in the version the transfer names,
    /// less every transfer of the same stake that conferred before it on
    /// that line. Unplaced, what it holds after every placed one.
    pub held_before: Option<u64>,
    /// Placed on the seller's line, it sells more than the seller still
    /// held there: an over-sale, conferring nothing (F224).
    pub over_sale: bool,
    /// Where it is an over-sale, the payments for it (a receipt or claim
    /// fulfilling it, or one its field 4 names): money received for
    /// nothing, owed back by the seller, paid as a refund (F224; Agreements rule 14; Money rule 10a).
    pub owed_back: Vec<Hash>,
}

impl<'a> AgreementsView<'a> {
    /// Who made a work and who owns it as recorded (rule 15; F218).
    pub fn work_owners(&self, work: &Hash) -> R<WorkOwners> {
        let mut claims: Vec<Hash> = vec![];
        for h in self.v.held_acts() {
            if !self.is_agreements(h, types::CLAIM) || !self.valid(&h.id) {
                continue;
            }
            let Ok(c) = WorkClaim::decode(&h.inside, h.act.outside.signer.as_ref()) else { continue };
            if &c.work != work {
                continue;
            }
            let reaches = h.act.outside.content_key.is_some() || c.creators.iter().all(|x| h.act.outside.to.iter().flatten().any(|q| q == x));
            // Its opener, read as rule 58 reads every act: the collective a
            // member's act names, else its signer. A claim for a collective
            // counts only where the member may act for it there (rule 60);
            // one whose opener is not among its creators counts for nothing.
            let Some(opener) = self.claim_opener(h)? else { continue };
            if !c.creators.contains(&opener) {
                continue;
            }
            let others: Vec<Hash> = c.creators.iter().filter(|x| **x != opener).copied().collect();
            if reaches && self.signers(&h.id, &others).len() == others.len() {
                claims.push(h.id);
            }
        }
        claims.sort();
        // The ownership agreements whose target is a claim of the work
        // (rule 8): their holders are the owners as recorded.
        let mut agreements: Vec<Hash> = vec![];
        for h in self.v.held_acts() {
            if !self.is_agreements(h, types::TERMS) {
                continue;
            }
            let Ok(t) = self.terms(&h.id) else { continue };
            if self.target_work(&t).as_ref() != Some(work) || self.agreement(&h.id)?.exists != Some(true) {
                continue;
            }
            let v = self.version_in_force(&h.id)?;
            if !agreements.contains(&v) {
                agreements.push(v);
            }
        }
        agreements.sort();
        let default_holder = match (agreements.is_empty(), claims.as_slice()) {
            (true, [one]) => self.v.get(one).and_then(|h| self.claim_opener(h).ok().flatten()),
            _ => None,
        };
        Ok(WorkOwners { work: *work, contested: claims.len() > 1, claims, agreements, default_holder })
    }
}

impl<'a> AgreementsView<'a> {
    /// Who opened a claim (rule 15; "Claim (type 3)"), read as rule 58
    /// reads every act: for a claim a member signs naming a collective, the
    /// collective, where the member's act counts for it (rule 60; F412);
    /// `None` where it names a collective and does not count for it, which
    /// is nobody's claim; else its signer.
    pub(super) fn claim_opener(&self, h: &Held) -> R<Option<Hash>> {
        if self.named_collective(h).is_some() {
            return Ok(match self.consent(&h.id)? {
                c if c.counts() => self.author(h),
                _ => None,
            });
        }
        Ok(h.act.outside.signer)
    }

    /// The work a claim binds (its field 0), where `claim` is a held claim.
    pub(super) fn claim_work(&self, claim: &Hash) -> Option<Hash> {
        let h = self.v.get(claim)?;
        if !self.is_agreements(h, types::CLAIM) {
            return None;
        }
        WorkClaim::decode(&h.inside, h.act.outside.signer.as_ref()).ok().map(|c| c.work)
    }

    /// The work an ownership agreement's target claims: the work its claim
    /// binds, for a work's ownership agreement (`[0, claim]`).
    pub(super) fn target_work(&self, t: &Terms) -> Option<Hash> {
        match t.target? {
            Target::Claim(c) => self.claim_work(&c),
            Target::Collective => None,
        }
    }

    /// A stake transfer, judged (rule 14; F217).
    pub fn transfer(&self, id: &Hash) -> R<TransferEval> {
        let h = self.held(id)?;
        if !self.is_agreements(h, crate::agreements::open_formats::new_types::STAKE_TRANSFER) {
            return Err(AgreementsError::Check("not a stake transfer"));
        }
        let transfer = StakeTransfer::decode(&h.inside)?;
        let seller = self.author(h).ok_or(AgreementsError::Check("a transfer has a signer"))?;
        let mut problems: Vec<String> = vec![];
        if !self.valid(id) {
            problems.push("it is not valid under Identity".into());
        }
        let place = self.transfer_place(id, &seller);
        let held_before = self.held_before(id, &transfer, &seller, place);
        let mut over_sale = false;
        match held_before {
            Some(h) if h >= transfer.share => {}
            Some(h) => {
                over_sale = place.is_some();
                problems.push(format!(
                    "an over-sale: the seller still held {h} millionths of the stake at its place on its own line, and it sells {}; it confers nothing (F224)",
                    transfer.share
                ));
            }
            None => problems.push("the version it names defines no such stake (rule 14)".into()),
        }
        if place.is_none() {
            problems.push("the seller has not signed it by a chain signature, which fixes its place on the seller's own line (F217; F132)".into());
        }
        if self.signers(id, &[transfer.to]).is_empty() {
            problems.push("the buyer has not completed it by a signature act (rule 14)".into());
        }
        // A collective's transfer of a stake it holds in a work: an owners'
        // matter of its stake in itself (rule 95; new in draft 14, F310).
        let in_work = self.terms(&transfer.agreement).ok().and_then(|t| t.stakes.as_ref()?.get(transfer.stake as usize).map(|s| s.object)).is_some_and(|o| o != Who::This);
        if in_work {
            if let Err(w) = self.owners_consent(&seller, id)? {
                problems.push(w);
            }
        }
        let effective = problems.is_empty();
        let mut wrong_receipts = vec![];
        let mut splits_paying_seller = vec![];
        if effective {
            for (s, _) in self.splits_paying_on(&transfer, &seller) {
                if !splits_paying_seller.contains(&s) {
                    splits_paying_seller.push(s);
                }
            }
            for r in self.payees_acts(&seller) {
                if self.wrong_payout_receipt(r).is_some_and(|(t, ..)| &t == id) {
                    wrong_receipts.push(r.id);
                }
            }
        }
        splits_paying_seller.sort();
        wrong_receipts.sort();
        let owed_back = if over_sale { self.transfer_payments(id, &transfer) } else { vec![] };
        Ok(TransferEval { id: *id, transfer, seller, effective, problems, place, wrong_receipts, splits_paying_seller, held_before, over_sale, owed_back })
    }

    /// Client conformance (F224): a buyer's client pays only once the
    /// seller's transfer is on the seller's own line, its chain signature
    /// counted there (receipted by the seller's homes where it has operated
    /// homes: the line counts it by their receipts), and checked against
    /// what the seller still holds. `Ok` with what the seller keeps after
    /// it; `Err` with why not to pay yet. The buyer's own signature may come
    /// before or after paying (mechanic, the build's).
    pub fn transfer_payable(&self, id: &Hash) -> R<Result<u64, String>> {
        let e = self.transfer(id)?;
        if e.place.is_none() {
            return Ok(Err("not yet on the seller's own line: its chain signature is not counted there (receipted by the seller's homes); do not pay yet (F224)".into()));
        }
        let blocking: Vec<&String> = e.problems.iter().filter(|p| !p.contains("buyer has not completed")).collect();
        if !blocking.is_empty() {
            return Ok(Err(blocking.iter().map(|p| p.as_str()).collect::<Vec<_>>().join("; ")));
        }
        Ok(Ok(e.held_before.unwrap_or(0) - e.transfer.share))
    }

    /// The stake a transfer sells, by its object (FR7), with the seller's
    /// share in the version it names.
    fn sold_stake(&self, t: &StakeTransfer, seller: &Hash) -> Option<(Who, u64)> {
        let st = self.terms(&t.agreement).ok()?.stakes?.get(t.stake as usize).cloned()?;
        Some((st.object, st.share_of(&Who::Id(*seller))))
    }

    /// The seller's transfers of the same stake (its object, across the
    /// agreement's lineage, FR7), valid and placed on its own line, in
    /// the order of their places: each `(place, id, share)`.
    fn sales_on_line(&self, t: &StakeTransfer, seller: &Hash) -> Vec<(u64, Hash, u64)> {
        let Some((object, _)) = self.sold_stake(t, seller) else { return vec![] };
        let root = |a: &Hash| self.lineage(a).ok().and_then(|l| l.last().map(|x| x.0));
        let mut out = vec![];
        for h in self.payees_acts(seller) {
            if !self.is_agreements(h, crate::agreements::open_formats::new_types::STAKE_TRANSFER) || !self.valid(&h.id) {
                continue;
            }
            let Ok(o) = StakeTransfer::decode(&h.inside) else { continue };
            if root(&o.agreement).is_none() || root(&o.agreement) != root(&t.agreement) {
                continue;
            }
            if self.sold_stake(&o, seller).map(|x| x.0) != Some(object) {
                continue;
            }
            if let Some(p) = self.transfer_place(&h.id, seller) {
                out.push((p, h.id, o.share));
            }
        }
        out.sort();
        out
    }

    /// What the seller still held of the stake a transfer sells, at its
    /// place on the seller's own line (F224): its share in the version the
    /// transfer names, less each transfer of the same stake placed before
    /// it that fitted what was left, whether its buyer has completed it
    /// yet or not (mechanic, the build's: the seller's chain signature is
    /// the sale's place, so a later buyer's client sees it before paying).
    /// Transfers follow the stake across versions (FR7), so one naming
    /// another version of the lineage counts too (mechanic, the build's;
    /// see question QK2 in `docs/deals-owning-build.md`). Unplaced, after
    /// every placed one.
    fn held_before(&self, id: &Hash, t: &StakeTransfer, seller: &Hash, place: Option<u64>) -> Option<u64> {
        let (_, base) = self.sold_stake(t, seller)?;
        let mut left = base;
        for (p, x, share) in self.sales_on_line(t, seller) {
            if &x == id || place.is_some_and(|q| p >= q) {
                break;
            }
            // An earlier over-sale consumes nothing.
            if share <= left {
                left -= share;
            }
        }
        Some(left)
    }

    /// The payments for a transfer (F224): Money receipts and claims
    /// fulfilling it, and those its field 4 names.
    fn transfer_payments(&self, id: &Hash, t: &StakeTransfer) -> Vec<Hash> {
        use crate::agreements::old_money::Payload as Fin;
        let mut out: Vec<Hash> = vec![];
        for h in self.v.held_acts() {
            if h.inside.spec != self.mirs.money {
                continue;
            }
            let fulfils = match Fin::decode(h.inside.type_, &h.inside.payload) {
                Ok(Fin::Receipt(r)) => r.fulfils,
                Ok(Fin::Claim(c)) => c.fulfils,
                _ => continue,
            };
            if &fulfils == id || t.record.contains(&h.id) {
                out.push(h.id);
            }
        }
        out.sort();
        out
    }

    /// The stake transfer a payment pays for (F224): the one it fulfils, or
    /// one whose field 4 names it.
    pub(super) fn transfer_paid_by(&self, payment: &Hash, fulfils: &Hash) -> Option<Hash> {
        let is_transfer = |h: &Held| self.is_agreements(h, crate::agreements::open_formats::new_types::STAKE_TRANSFER);
        if self.v.get(fulfils).is_some_and(is_transfer) {
            return Some(*fulfils);
        }
        self.v
            .held_acts()
            .filter(|h| is_transfer(h))
            .find(|h| StakeTransfer::decode(&h.inside).is_ok_and(|t| t.record.contains(payment)))
            .map(|h| h.id)
    }

    /// F223 (decided by Nobody, allegedly, 10 October 2026): from a split
    /// service's first split citing a transfer (split key 8), every payout
    /// to the seller for that stake is the service's debt to the buyer,
    /// receipted or not. "From" is read on the service's split numbers
    /// under the deal (DQ6): the citing split itself, and every split of
    /// the service under the same lineage numbered above the lowest citing
    /// one (mechanic, the build's). Each `(split, payout index, buyer,
    /// owed)`: what the payout gives the seller above its due once the
    /// transfer and those before it on the seller's line are followed,
    /// capped at the share sold of the stake's pot (mechanic, the build's).
    pub(super) fn owed_from_citing_splits(&self, splits: &[(&'a Held, Split)]) -> Vec<(Hash, usize, Hash, u64)> {
        let mut out = vec![];
        let root = |a: &Hash| self.lineage(a).ok().and_then(|l| l.last().map(|x| x.0));
        let mut cited: Vec<Hash> = splits.iter().flat_map(|(_, s)| s.transfers.iter().map(|(_, t)| *t)).collect();
        cited.sort();
        cited.dedup();
        for tid in cited {
            let Ok(e) = self.transfer(&tid) else { continue };
            if !e.effective {
                continue;
            }
            let Some((object, _)) = self.sold_stake(&e.transfer, &e.seller) else { continue };
            let lineage = root(&e.transfer.agreement);
            let from = splits
                .iter()
                .filter(|(_, s)| self.split_owners(s) == lineage && s.transfers.iter().any(|(_, t)| *t == tid))
                .filter_map(|(_, s)| s.number)
                .min();
            let held = e.held_before.unwrap_or(0);
            let keeps = held.saturating_sub(e.transfer.share);
            for (h, s) in splits {
                if self.split_owners(s) != lineage {
                    continue;
                }
                let cites = s.transfers.iter().any(|(_, t)| *t == tid);
                if !cites && !(from.is_some() && s.number.is_some_and(|n| Some(n) > from)) {
                    continue;
                }
                let _ = object;
                let on_stake = |p: &Payout| p.stake.is_some() && p.owners == lineage;
                let pot: u128 = s.payouts.iter().filter(|p| on_stake(p)).map(|p| p.amount as u128).sum();
                for (i, p) in s.payouts.iter().enumerate() {
                    if p.receiver != e.seller || !on_stake(p) {
                        continue;
                    }
                    let due = (pot * keeps as u128 / super::super::formats::MILLION as u128) as u64;
                    let cap = (pot * e.transfer.share as u128 / super::super::formats::MILLION as u128) as u64;
                    let owed = p.amount.saturating_sub(due).min(cap);
                    if owed > 0 {
                        out.push((h.id, i, e.transfer.to, owed));
                    }
                }
            }
        }
        out
    }

    /// A stake's holders as currently held (rule 14: "the transfers name
    /// the current holder of each stake, and a split service MUST follow
    /// them"; rule 26): `holders`, field 7 of `version`, with each
    /// effective transfer of stake `idx` moving its share from its seller
    /// to its buyer. A transfer counts here only where the version it names
    /// writes that stake as `version` does (mechanic, the build's: a later
    /// version restating the stake's holders has counted the transfers
    /// before it).
    pub(super) fn holders_as_held(&self, version: &Hash, idx: u64, stake: &Stake, holders: Vec<(Option<Hash>, u64)>) -> Vec<(Option<Hash>, u64)> {
        let root = |a: &Hash| self.lineage(a).ok().and_then(|l| l.last().map(|x| x.0));
        let mut out = holders;
        for h in self.v.held_acts() {
            if !self.is_agreements(h, crate::agreements::open_formats::new_types::STAKE_TRANSFER) {
                continue;
            }
            let Ok(t) = StakeTransfer::decode(&h.inside) else { continue };
            if t.stake != idx || root(&t.agreement).is_none() || root(&t.agreement) != root(version) {
                continue;
            }
            if self.terms(&t.agreement).ok().and_then(|x| x.stakes?.get(idx as usize).cloned()).as_ref() != Some(stake) {
                continue;
            }
            let Ok(e) = self.transfer(&h.id) else { continue };
            if !e.effective {
                continue;
            }
            if let Some(x) = out.iter_mut().find(|(w, _)| *w == Some(e.seller)) {
                x.1 = x.1.saturating_sub(t.share);
            }
            match out.iter_mut().find(|(w, _)| *w == Some(t.to)) {
                Some(x) => x.1 += t.share,
                None => out.push((Some(t.to), t.share)),
            }
        }
        out
    }

    /// The position on the seller's identity chain of the chain signature
    /// naming the transfer (the earliest that counts), F132.
    ///
    /// F436.1 (rule 10): a chain signature's placing stands for the transfer
    /// once the transfer is complete (the buyer's signature act placed too),
    /// whatever an escape of the seller later abandons: an abandoned chain
    /// signature then still places it, at its position, the escape shown as
    /// a dispute on it ([`Self::escape_disputes`]).
    fn transfer_place(&self, id: &Hash, seller: &Hash) -> Option<u64> {
        let res = self.v.resolve(seller);
        let complete = || {
            self.v
                .get(id)
                .and_then(|h| StakeTransfer::decode(&h.inside).ok())
                .is_some_and(|t| !self.signers(id, &[t.to]).is_empty())
        };
        self.v
            .signed_by(seller)
            .filter(|x| x.inside.spec == self.mirs.identity && x.inside.type_ == crate::identity::types::CHAIN_SIGNATURE)
            .filter(|x| matches!(&x.identity, Some(Ok(Payload::ChainSignature(c))) if &c.signs == id))
            .filter(|x| !self.refuses(&x.id))
            .filter_map(|x| {
                res.position_of(&x.id)
                    .or_else(|| self.v.escape_abandoned_at(seller, &x.id).filter(|_| complete()))
                    .map(|p| p as u64)
            })
            .min()
    }

    /// F436.1: the escapes of `signer` that abandon a chain signature naming
    /// `act` (shown as a dispute on it, where the act stands).
    pub fn escape_disputes(&self, signer: &Hash, act: &Hash) -> Vec<Hash> {
        let res = self.v.resolve(signer);
        self.v
            .signed_by(signer)
            .filter(|x| matches!(&x.identity, Some(Ok(Payload::ChainSignature(c))) if &c.signs == act))
            .filter_map(|x| self.v.escape_abandoned_at(signer, &x.id))
            .map(|p| res.links[p].act)
            .collect()
    }

    /// The splits (by any service) paying `seller` on the stake a transfer
    /// sells, followed by its object across versions (FR7): each with the
    /// payout's index.
    fn splits_paying_on(&self, t: &StakeTransfer, seller: &Hash) -> Vec<(Hash, usize)> {
        let Some(object) = self.terms(&t.agreement).ok().and_then(|x| x.stakes.clone()).and_then(|s| s.get(t.stake as usize).map(|s| s.object)) else {
            return vec![];
        };
        let root = |a: &Hash| self.lineage(a).ok().and_then(|l| l.last().map(|x| x.0));
        let mut out = vec![];
        for h in self.v.held_acts() {
            if !self.is_agreements(h, types::SPLIT) {
                continue;
            }
            let Ok(s) = Split::decode(&h.inside.payload) else { continue };
            let owners = self.split_owners(&s);
            if owners.is_none() || owners != root(&t.agreement) {
                continue;
            }
            let _ = object;
            for (i, p) in s.payouts.iter().enumerate() {
                let same = p.stake.is_some() && p.owners == owners;
                if &p.receiver == seller && same {
                    out.push((h.id, i));
                }
            }
        }
        out
    }

    /// Whether `r` is a wrong payout receipt (F217): a receipt the seller
    /// signed, with its own key, for a split's payout to it on a stake it
    /// has transferred, bound at or after the transfer's place on its own
    /// line. With the transfer, the buyer, and the payout's index and the
    /// split, and the part of it owed to the buyer (the share sold, of the
    /// seller's holding in the version the transfer names).
    pub(super) fn wrong_payout_receipt(&self, r: &Held) -> Option<(Hash, Hash, Hash, usize, u64)> {
        use crate::agreements::old_money::Payload as Fin;
        if r.inside.spec != self.mirs.money || self.key_grant(r).is_some() || !self.valid(&r.id) {
            return None;
        }
        let Ok(Fin::Receipt(x)) = Fin::decode(r.inside.type_, &r.inside.payload) else { return None };
        let seller = self.author(r)?;
        if x.payee != seller {
            return None;
        }
        let pos = self.v.resolve(&seller).position_of(&r.act.outside.binding?)? as u64;
        for h in self.payees_acts(&seller) {
            if !self.is_agreements(h, crate::agreements::open_formats::new_types::STAKE_TRANSFER) {
                continue;
            }
            let Ok(t) = StakeTransfer::decode(&h.inside) else { continue };
            let Some(place) = self.transfer_place(&h.id, &seller) else { continue };
            if pos < place || self.signers(&h.id, &[t.to]).is_empty() || !self.valid(&h.id) {
                continue;
            }
            // An over-sale confers nothing (rule 14, F224): the seller's
            // receipts after it are no buyer's.
            if self.held_before(&h.id, &t, &seller, Some(place)).is_none_or(|left| left < t.share) {
                continue;
            }
            for (split, i) in self.splits_paying_on(&t, &seller) {
                let names = x.fulfils == split || r.inside.objects.iter().flatten().any(|o| o.chain == split || o.predecessor == split);
                if !names {
                    continue;
                }
                let held = self.terms(&t.agreement).ok()?.stakes?.get(t.stake as usize)?.share_of(&Who::Id(seller)).max(1);
                let amount = Split::decode(&self.v.get(&split)?.inside.payload).ok()?.payouts.get(i)?.amount;
                let owed = (amount as u128 * t.share.min(held) as u128 / held as u128) as u64;
                return Some((h.id, t.to, split, i, owed));
            }
        }
        None
    }
}

impl<'a> AgreementsView<'a> {
    /// A request to a judge (type 25; Fable's reading of OF24 a, with
    /// review 2.6): the links of the judge's chain of judgment it reaches,
    /// public or sealed to each (the judge first; a link it does not reach
    /// stops it there), or why it counts for nothing. Standing (rule 57a)
    /// is read here as a party who signed the version (mechanic, the
    /// build's; a stake's holder, keeper or arbitrator not yet).
    pub fn judge_request(&self, id: &Hash) -> R<Result<Vec<Hash>, String>> {
        let h = self.held(id)?;
        if !self.is_agreements(h, crate::agreements::open_formats::new_types::JUDGE_REQUEST) {
            return Err(AgreementsError::Check("not a request to a judge"));
        }
        let r = crate::agreements::open_formats::JudgeRequest::decode(&h.inside)?;
        if !self.valid(id) {
            return Ok(Err("it is not valid under Identity".into()));
        }
        let t = self.terms(&r.agreement)?;
        let asker = h.act.outside.signer.unwrap_or_default();
        if !t.parties.contains(&asker) || self.signers(&r.agreement, &[asker]).is_empty() {
            return Ok(Err("asked by someone without standing: a party who signed the version (rule 57a)".into()));
        }
        let Some(chain) = t.chain_of(&r.judge) else {
            return Ok(Err("the terms name no such judge (rule 34a)".into()));
        };
        let named = match &r.judge {
            Judge::Identity(j) => t.arbitrators.iter().flatten().any(|a| a == j) || t.keepers.iter().any(|k| k.operators.contains(j)) || t.fork_judge.as_ref() == Some(j),
            _ => true,
        };
        if !named {
            return Ok(Err("the terms name no such judge (rule 34a)".into()));
        }
        let reaches = |j: &Hash| h.act.outside.content_key.is_some() || h.act.outside.to.iter().flatten().any(|q| q == j);
        let reached: Vec<Hash> = chain.into_iter().take_while(|j| reaches(j)).collect();
        if reached.is_empty() {
            return Ok(Err("neither public nor sealed to the judge it names: no judge was asked, and no period runs (review 2.6)".into()));
        }
        Ok(Ok(reached))
    }

    /// Whether a liveness act (type 12, rule 50) shows presence: valid, and
    /// public or addressed to every other party of the agreement it names
    /// (Fable's reading of OF23 a). In a collective it counts only where
    /// the collective placed it (FR10; "Liveness (type 12)"): an act of the
    /// collective on its chain acknowledging it ("Made before, made
    /// after", 2).
    pub fn liveness(&self, id: &Hash) -> R<bool> {
        let h = self.held(id)?;
        let l = crate::agreements::open_formats::Liveness::decode(&h.inside)?;
        let t = self.terms(&l.agreement)?;
        let signer = h.act.outside.signer.unwrap_or_default();
        let reaches = h.act.outside.content_key.is_some()
            || t.parties.iter().filter(|p| **p != signer).all(|p| h.act.outside.to.iter().flatten().any(|q| q == p));
        if !(self.valid(id) && t.parties.contains(&signer) && reaches) {
            return Ok(false);
        }
        Ok(match self.collective_of(&l.agreement)? {
            Some(c) => !self.placements(&self.col(&c), h).is_empty(),
            None => true,
        })
    }
}

impl<'a> AgreementsView<'a> {
    /// Who holds what of stake `stake` of agreement `ag` at line `at` of
    /// collective `col`, for the owners' matters (Agreements draft 14, rule
    /// 94, F316): the holders field 7 names, and the stake transfers the
    /// collective's line placed before `at` (an act of the collective on its
    /// chain acknowledging the transfer, or a record naming it in field 3),
    /// each effective, naming a version of `ag`'s lineage whose field 7 for
    /// that stake is `ag`'s (mechanic of the build: a later version that
    /// wrote the sale into field 7 is not counted twice). A seller and its
    /// buyer never both count: the line moves the share once. An act the
    /// line acknowledges that this verifier does not hold leaves the roster
    /// unknown (F298, F304), never silently short.
    pub(super) fn roster_at(&self, col: &Col, at: Line<'a>, ag: &Hash, stake: u64) -> R<Vec<(Hash, u64)>> {
        // Judged on the collective's own sequences (not by keepers), so the
        // roster at a record never asks for that record's own evaluation.
        self.roster_by(col, ag, stake, &|x, is_record| if is_record { self.line_before(col, Line::Record(x), at) } else { self.on_chain(col, x) && self.before_struct(col, x, at) })
    }

    /// Who holds what of stake `stake` of agreement `ag` at the line a fork
    /// or closing draws (`chain_act`, `tips`), for an ending counted by share
    /// (new in draft 14, F330: "operate by share, die by share"): the holders
    /// field 7 names, and the stake transfers placed in the ending's history,
    /// as [`Self::roster_at`] reads a record's line.
    pub(super) fn roster_at_ending(&self, col: &Col, ag: &Hash, stake: u64, line: &[Hash]) -> R<Vec<(Hash, u64)>> {
        self.roster_by(col, ag, stake, &|x, _| self.before_line(col, x, line))
    }

    /// [`Self::roster_at`], with `before` saying whether an act of the
    /// collective (a record, or another act on its chain) lies before the line.
    fn roster_by(&self, col: &Col, ag: &Hash, stake: u64, before: &dyn Fn(&Held, bool) -> bool) -> R<Vec<(Hash, u64)>> {
        let t = self.terms(ag)?;
        let Some(st) = t.stakes.as_ref().and_then(|s| s.get(stake as usize)).cloned() else {
            return Ok(vec![]);
        };
        let mut out: Vec<(Hash, u64)> = st.identified();
        let mut pending: Vec<(Hash, Hash, u64)> =
            self.transfers_by(col, ag, stake, before)?.into_iter().map(|e| (e.seller, e.transfer.to, e.transfer.share)).collect();
        // A buyer selling on: apply each sale once its seller holds enough.
        loop {
            let before = pending.len();
            pending.retain(|(seller, to, share)| {
                let Some(i) = out.iter().position(|(h, n)| h == seller && n >= share) else { return true };
                out[i].1 -= share;
                match out.iter_mut().find(|(h, _)| h == to) {
                    Some(b) => b.1 += share,
                    None => out.push((*to, *share)),
                }
                false
            });
            if pending.len() == before {
                break;
            }
        }
        out.retain(|(_, n)| *n > 0);
        Ok(out)
    }

    /// The effective transfers of stake `stake` of agreement `ag` that the
    /// collective's line places (`before`, as [`Self::roster_by`] reads it),
    /// each naming a version of `ag`'s lineage whose field 7 for that stake
    /// is `ag`'s.
    fn transfers_by(&self, col: &Col, ag: &Hash, stake: u64, before: &dyn Fn(&Held, bool) -> bool) -> R<Vec<TransferEval>> {
        let t = self.terms(ag)?;
        let Some(st) = t.stakes.as_ref().and_then(|s| s.get(stake as usize)).cloned() else {
            return Ok(vec![]);
        };
        let lineage: Vec<Hash> = self
            .lineage(ag)?
            .into_iter()
            .filter(|(_, x)| x.stakes.as_ref().and_then(|s| s.get(stake as usize)) == Some(&st))
            .map(|(i, _)| i)
            .collect();
        let mut placed: Vec<Hash> = vec![];
        for x in self.col_acts(col) {
            // An act of the collective acknowledging an act this verifier
            // does not hold may place a transfer: unknown (F298, F304).
            if self.status(&x.id) != Status::Valid {
                if self.status(&x.id) == Status::Unknown && before(x, false) {
                    if let Some(y) = x.inside.acks.iter().flatten().find(|y| self.v.get(y).is_none()) {
                        return Err(AgreementsError::Missing(*y));
                    }
                }
                continue;
            }
            let is_record = self.is_agreements(x, types::RECORD);
            if !before(x, is_record) {
                continue;
            }
            if is_record {
                let e = self.record_eval(col, x)?;
                if e.line {
                    placed.extend(e.places.iter().copied());
                }
            }
            for y in x.inside.acks.iter().flatten() {
                if self.v.get(y).is_none() {
                    return Err(AgreementsError::Missing(*y));
                }
                placed.push(*y);
            }
        }
        placed.sort();
        placed.dedup();
        let mut out: Vec<TransferEval> = vec![];
        for y in placed {
            let Some(h) = self.v.get(&y) else { continue };
            if !self.is_agreements(h, crate::agreements::open_formats::new_types::STAKE_TRANSFER) {
                continue;
            }
            let e = self.transfer(&y)?;
            if e.effective && e.transfer.stake == stake && lineage.contains(&e.transfer.agreement) {
                out.push(e);
            }
        }
        Ok(out)
    }

    /// Whether `h` bought stake `stake` of `ag` under holders' rule `rule`
    /// (Agreements rule 48, "a buyer is bound by the rules it bought
    /// under"): an effective transfer to it, placed by the line before `at`,
    /// naming a version whose holders' rule for that stake is `rule`. A
    /// change of that rule made after the seller signed the transfer (which
    /// names the version it sells under) and before the line placed it is
    /// not one the buyer bought under: it binds the buyer only by the
    /// buyer's own signature.
    pub(super) fn bought_under(&self, col: &Col, at: Line<'a>, ag: &Hash, stake: u64, h: &Hash, rule: &HoldersRule) -> R<bool> {
        let before = |x: &Held, is_record: bool| if is_record { self.line_before(col, Line::Record(x), at) } else { self.on_chain(col, x) && self.before_struct(col, x, at) };
        for e in self.transfers_by(col, ag, stake, &before)? {
            if e.transfer.to != *h {
                continue;
            }
            let v = self.terms(&e.transfer.agreement)?;
            if v.holders_rules.is_some() && v.holders_rule(stake).0 == *rule {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl<'a> AgreementsView<'a> {
    /// The owners' consent to a collective's act that is an owners' matter
    /// of its stake in itself (Agreements draft 14, rule 95, item 3; F310;
    /// Fable's Agreements review, A11): a transfer (type 4) or release
    /// (type 5) of a stake the collective holds in a work counts only once
    /// the owners of the collective's stake in itself who have no say
    /// consent: holders meeting its holders' rule, or, where it is every
    /// holder, each holder who is no member, by a signature act naming the
    /// act, placed by the collective's line (an act of the collective on its
    /// chain acknowledging it) and kept there whatever its signer's later
    /// rotation disowns (F302). The holders are those field 7 of the
    /// agreement in force names (a reading of the build: the act has no line
    /// of its own to read a roster at). `Ok(Ok(()))` where nothing is asked
    /// (no stake in itself, or no holder without a say under every holder).
    pub fn owners_consent(&self, collective: &Hash, act: &Hash) -> R<Result<(), String>> {
        let Some(cur) = self.current(collective)? else {
            return Ok(Ok(()));
        };
        let t = self.terms(&cur.agreement)?;
        let Some((i, st)) = t.own_stake() else {
            return Ok(Ok(()));
        };
        let col = self.col(collective);
        let placed = |h: &Hash| -> R<bool> {
            for s in self.v.signed_by(h) {
                if self.is_agreements(s, types::SIGNATURE) && decode_signature(&s.inside).ok() == Some(*act) && self.sig_counts(&col, s)? && !self.placements(&col, s).is_empty() {
                    return Ok(true);
                }
            }
            Ok(false)
        };
        let holders = st.identified();
        match t.holders_rule(i as u64).0 {
            HoldersRule::Every => {
                for (h, _) in holders.iter().filter(|(h, _)| !t.parties.contains(h)) {
                    if !placed(h)? {
                        return Ok(Err(
                            "a holder of the collective's stake in itself who has no say has not consented, by a signature act naming it that the collective's line placed (rule 95; new in draft 14, F310)".into(),
                        ));
                    }
                }
            }
            HoldersRule::Share(need) => {
                let mut got = 0u64;
                for (h, n) in &holders {
                    if placed(h)? {
                        got += n;
                    }
                }
                if got < need {
                    return Ok(Err(
                        "the holders of the collective's stake in itself who consented, placed by its line, do not meet its holders' rule (rules 94, 95; F307, F310)".into(),
                    ));
                }
            }
        }
        Ok(Ok(()))
    }
}
