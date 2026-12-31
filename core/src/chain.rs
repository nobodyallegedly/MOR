//! The identity-chain checks (Identity, "Verification procedures" and
//! "Validity rules"): which act counts at each position of an identity
//! chain, and what standing an everyday act has.
//!
//! A [`Verifier`] holds the acts a verifier holds (a private one opened with
//! its content key), plus the things a verifier knows that are not acts:
//! inclusion proofs a home served, the homes the verifier itself tried and
//! failed to reach, the acts a keeper recorded before recording a rotation
//! (Agreements), and the private link acts it found at their signer's homes
//! (F152). Every answer is a pure function of what it holds: two verifiers
//! holding the same acts and facts give the same answers.
//!
//! Its own failed attempts are the one input another verifier cannot hold.
//! Reading and following an identity may rest on them ([`Verifier::status`],
//! [`Verifier::resolve`]); nothing binding may ([`Verifier::binding_status`]
//! shows such an answer as unknown, F153).
//!
//! In plain words, for each position of an identity chain:
//!
//! 1. Take the rotations that name the act counting at the position before,
//!    and reveal the chain key it committed.
//! 2. A rotation counts if the homes the rule names hold it, shown by their
//!    receipts. A home whose receipts name two different genuine rotations
//!    counts for nothing there. Such a rotation always beats a homeless one.
//! 3. Otherwise, a homeless rotation that no longer depends on the
//!    verifier's own failed attempt (an escape, a closure, auditors' absence
//!    statements), and whose next rotation already counts, is final: no
//!    objection voids it (F92).
//! 4. Otherwise a homeless rotation may count, provisionally, if its new
//!    homes hold it and either the owner endorsed it with the signing key
//!    (escape), or no old home objected and enough old homes are gone.
//! 5. If nothing counts, the chain ends at the position before.

use crate::act::{Act, ActError, Inside};
use crate::answers::{Answer, Lacking, Names, Word};
use crate::hash::Hash;
use crate::identity::{
    self, check_everyday_shape, check_genesis, check_chain_signature_shape, check_homeless_path_objects, check_rotation_shape, check_witness_shape, names, types, ChainState,
    Effective, Endorsement, IdError, Operator, Payload, Rotation,
};
use crate::lock::ContentKey;
use crate::merkle;
use crate::mmr;
use crate::money::rules;
use crate::sig::{self, Verdict};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// What the older Agreements module still asks of an older draft's Money.
mod older_money;
pub use older_money::TagCount;

/// Every part's answers on one act, apart.
mod record;
use record::Found;

// ---------------------------------------------------------------- held acts

/// An act the verifier holds, opened.
#[derive(Clone, Debug)]
pub struct Held {
    pub id: Hash,
    pub act: Act,
    pub inside: Inside,
    /// The signature over the act id, checked once when the act is added.
    pub verdict: Verdict,
    /// For an act of the Identity MIR: its payload, if it decoded and passed
    /// the checks that need no other act; the reason otherwise.
    pub identity: Option<Result<Payload, IdError>>,
    /// For an act of the Envelopes or Text MIR, where this verifier knows
    /// their hashes (`knowing_envelopes_and_text`): whether it is of a type
    /// the MIR defines and its payload in that type's format (Envelopes
    /// draft 10, rule 30; Text draft 8, rule 14; F294, F295, F296); the
    /// reason otherwise. The same for an act of the older Agreements or the
    /// older Money (`with_mirs`), the last with who signed it. Of an act of
    /// the text's Money, [`Verifier::money`].
    pub format: Option<Result<(), String>>,
}

impl Held {
    fn signer(&self) -> Option<&Hash> {
        self.act.outside.signer.as_ref()
    }

    fn payload(&self) -> Option<&Payload> {
        match &self.identity {
            Some(Ok(p)) if self.verdict == Verdict::Valid => Some(p),
            _ => None,
        }
    }

    /// An act of an identity chain that passed the checks that need no other.
    fn is_chain_act(&self) -> bool {
        matches!(&self.identity, Some(Ok(Payload::Genesis(_) | Payload::Rotation(_) | Payload::ChainSignature(_))))
    }
}

// ---------------------------------------------------------------- answers

/// How an identity-chain act came to count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    Genesis,
    /// Receipts from the homes the rule names; for a self-hosted home, the
    /// rotation it serves (rule 22a).
    Homes,
    /// Resolving operators led back to this identity, so its chain is
    /// accepted on its own signatures ("Resolving an operator").
    OwnSignatures,
    /// A homeless rotation.
    Homeless {
        basis: Basis,
        final_: bool,
    },
}

/// What a homeless rotation counts through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// An escape endorsement: both keys.
    Escape,
    /// Old homes gone by their operators' closure or by auditors' absence
    /// statements.
    Gone,
    /// Only the verifier's own failed attempt to reach an old home. Shown as
    /// "re-homed without audit"; never made final by the next rotation.
    OwnAttempt,
}

/// One counting act of an identity chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link {
    pub act: Hash,
    pub how: How,
}

/// Why the chain ends where it does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The genesis is not held.
    NoGenesis,
    /// The genesis unknown: signed under a scheme this client does not
    /// implement (Identity, "What stops a chain").
    GenesisUnknown,
    /// The genesis invalid.
    GenesisInvalid,
    /// No rotation at the next position is held.
    End,
    /// Rotations at the next position are held; none counts yet.
    Pending(Vec<Hash>),
    /// Rotations at the next position are held, and a conflict keeps any
    /// from counting: the identity is contested there, not frozen.
    Contested(Vec<Hash>),
    /// Rotations at the next position are held, and whether one counts
    /// cannot be told: an act a rule needs is not held, such as the line of
    /// an objection to a homeless rotation (Identity draft 13, F298:
    /// unknown, never void or invalid). Acts bound to them are unknown.
    CannotTell(Vec<Hash>),
}

/// An identity chain as this verifier resolves it.
#[derive(Clone, Debug)]
pub struct Resolution {
    pub identity: Hash,
    /// The act that counts at each position, genesis first.
    pub links: Vec<Link>,
    /// The state each counting act leaves (same length as `links`).
    pub states: Vec<ChainState>,
    pub stop: Stop,
    /// Positions at which a conflict between receipts, or a voided receipt
    /// another identity acknowledged, is shown (conflicts 1; receipt check 6).
    pub contested: Vec<u64>,
    /// Home operators proven dishonest for this identity, and where.
    pub dishonest: Vec<(Operator, u64)>,
}

impl Resolution {
    /// The latest counting act and the state it leaves, if any.
    pub fn latest(&self) -> Option<(&Link, &ChainState)> {
        self.links.last().zip(self.states.last())
    }

    /// The position of an identity-chain act, if it counts.
    pub fn position_of(&self, act: &Hash) -> Option<usize> {
        self.links.iter().position(|l| &l.act == act)
    }

    fn waiting(&self) -> &[Hash] {
        match &self.stop {
            Stop::Pending(c) | Stop::Contested(c) => c,
            _ => &[],
        }
    }

    /// What is lacking where the chain cannot be read from its first act: the
    /// genesis, whose act id is the identity, or the scheme it is signed under.
    fn lacks_genesis(&self) -> Option<Lacking> {
        match self.stop {
            Stop::NoGenesis if self.links.is_empty() => Some(Lacking::Act(self.identity)),
            Stop::GenesisUnknown if self.links.is_empty() => Some(record::older_scheme(self.identity)),
            _ => None,
        }
    }
}

/// Which receipts make a counting rotation count (Money rule 15, F180;
/// [`Verifier::quorum`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Quorum {
    /// It counts on its own signatures: a self-hosted identity (rule 22a),
    /// or one accepted on its own signatures. The rotation stands for its
    /// receipts.
    Own,
    /// Under the home rule in effect before it: homes of `need` distinct
    /// operators must hold it. For each operator, the receipts of its that
    /// support the rotation and pass the receipt checks (for a self-hosted
    /// home beside others, the rotation itself); possibly none.
    Homes { need: u64, supports: Vec<Vec<Hash>> },
    /// A homeless rotation: its receipts come from the new homes it
    /// declares (F86), so its quorum is read under the new home rule it
    /// declares (F182): homes of `need` distinct operators of the new set
    /// must hold it, `supports` as for [`Quorum::Homes`].
    Homeless { need: u64, supports: Vec<Vec<Hash>> },
}

/// A link between two MOR identities, as one act sees it (Identity rules
/// 23 and 24; F152).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkSeen {
    /// No link: the claim is not a valid link claim naming a MOR identity,
    /// or no confirmation by the identity it names is held that is valid or
    /// of unknown status (rule 23).
    NotLinked,
    /// Both sides signed, and the act holds no valid termination of the
    /// link in its history.
    Linked { confirmation: Hash },
    /// Both sides signed, and the act holds a valid termination in its
    /// history: for it, the link has ended (rule 24). It still existed.
    Ended { confirmation: Hash, termination: Hash },
    /// Cannot be told. Both sides signed and a valid termination is held,
    /// but whether the act holds it cannot be told: its history reaches
    /// acts this verifier does not hold. Or the claim, the confirmation,
    /// or a termination the act holds has an unknown status, such as a
    /// private link nobody fetched from its signer's homes (F159: unknown,
    /// never invalid).
    Unknown,
}

/// Whether a publication claims a specification for its creator
/// (Development draft 10, rule 3; F328, Q9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecClaim {
    /// Published, validly, by the creator the content names.
    Claimed,
    /// Not by that creator, or disowned by its rotation: shown as
    /// unclaimed by it, `disputed` where another identity relied on the
    /// publication. Fee terms and reputation MUST NOT assume consent.
    Unclaimed { disputed: bool },
    /// The publication's standing cannot be told.
    Unknown,
}

/// A succession as one verifier sees it (Identity draft 13, F300).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SuccessionSeen {
    /// No succession declared, or the latest declaration ended it, or
    /// names no MOR identity: a "mor" identifier not 32 bytes long.
    None,
    /// Declared by `rotation` to the MOR identity `successor`, which has
    /// not confirmed it: shown as declared, never followed.
    Declared { rotation: Hash, successor: Hash },
    /// Declared, and confirmed by the successor's `confirmation`: followed.
    Confirmed { rotation: Hash, successor: Hash, confirmation: Hash },
    /// Declared; a confirmation is held whose status this verifier cannot
    /// tell (F298): not followed until it can.
    Unknown { rotation: Hash, successor: Hash },
    /// A succession to another protocol, confirmed as that protocol's link
    /// cMIP says; this library cannot tell.
    Elsewhere { rotation: Hash, successor: identity::Successor },
}

/// Who uploaded a bake, as a verifier reading Money and Envelopes can
/// tell ([`Verifier::bake_uploader`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Uploader {
    /// Its signer: a payment naming the bare bake is a tip to it.
    Signer(Hash),
    /// Not known to this verifier: a bake naming another chain, a
    /// collective's perhaps, is the collective's where Agreements says so.
    /// A Money-only wallet refuses to tip it (Money, "Only identities have
    /// payee pointers").
    Unknown(&'static str),
}

/// The standing of an act ([`Verifier::status`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Valid.
    Valid,
    /// Valid, and shown as disputed: voided by a rotation, but another
    /// identity acknowledged it or a keeper recorded it (rule 16).
    Disputed,
    /// Voided by the signer's rotation (rules 16, 17).
    Void,
    /// Bound to a rotation that does not count yet (rule 7).
    Pending,
    /// Invalid.
    Invalid,
    /// Held fully, and failing a check the core makes: not valid, which is
    /// not invalid (the frame, §5). Said here of an act of Money alone;
    /// [`Verifier::money`] gives the ground.
    NotValid,
    /// Signed under a scheme, or of a type, this client does not implement.
    Unknown,
    /// An identity-chain act that passes the rotation checks but does not
    /// count at its position, where another counts (Identity, "Which
    /// rotation counts"): neither invalid nor void, and shown so. An act
    /// bound to it is judged by the rotation that counts there: its
    /// binding names no act that counts (everyday check 2).
    NotCounting,
    /// Signed with a scoped key (F128): its binding names an act of a higher
    /// MIR that installs a key of this identity, such as an Agreements grant's grant
    /// key. Identity checks only that the signature is valid; that MIR
    /// judges whether the key is the identity's and the act within its
    /// scope. A client that does not implement it shows the act as unknown.
    Scoped,
}

// ---------------------------------------------------------------- the verifier

/// Whether an Identity type is a link's claim, confirmation or termination
/// (types 6 to 8), the one kind of Identity act that may be private (F134).
fn is_link_type(t: u64) -> bool {
    matches!(t, types::LINK_CLAIM | types::LINK_CONFIRMATION | types::LINK_TERMINATION)
}

/// The position of the first counting rotation of an operator that declares
/// closure, if any.
fn closure_at(v: &Verifier, res: &Resolution) -> Option<usize> {
    res.links
        .iter()
        .position(|l| matches!(v.acts[&l.act].payload(), Some(Payload::Rotation(r)) if r.closure))
}

/// Everything a verifier holds, and the answers it gives.
#[derive(Debug)]
pub struct Verifier {
    /// The spec hash of the Identity MIR (`IDENTITY`), fixed at the freeze.
    identity_spec: Hash,
    /// The spec hashes of the Money and Agreements MIRs, whose act types may
    /// carry acknowledgements beside Identity's (Envelopes rule 4a, F110).
    /// Unset: this verifier cannot tell, and an act of another specification
    /// carrying `acks` is unknown to it, never valid. Both are the older
    /// drafts' (`crate::agreements`); the text's Money is `money`.
    ack_specs: Option<(Hash, Hash)>,
    /// The spec hashes of the Envelopes and Text MIRs, which every client
    /// implements (MICS, "Client conformance"): an act of either carrying
    /// `acks` is invalid, whether or not this verifier knows the Money and
    /// Agreements hashes (Envelopes rules 18 and 19, F110; step 15 review,
    /// E5). Unset: such an act is judged as any other specification's.
    never_ack_specs: Option<(Hash, Hash)>,
    /// The names of the parts this verifier was told, each at once with what
    /// told it: Money's and Text's are the ones Money's rules read by
    /// ([`Verifier::knowing_money`]).
    names: Names,
    acts: BTreeMap<Hash, Held>,
    by_type: BTreeMap<u64, Vec<Hash>>,
    by_signer: BTreeMap<Hash, Vec<Hash>>,
    acked_by: BTreeMap<Hash, Vec<Hash>>,
    proofs: BTreeMap<(Hash, u64), Vec<Hash>>,
    unreachable: BTreeSet<Hash>,
    recorded: BTreeSet<Hash>,
    /// Acts whose keepers' records this verifier cannot read in full: an
    /// agreement the act belongs to lies beyond an act it does not hold
    /// (Agreements, "Belongs to"). Void would need them read: unknown.
    keepers_unknown: BTreeSet<Hash>,
    /// What this verifier found at homes (F152, F159): each private link
    /// act (Identity types 6 to 8), in its sealed form, with the operator
    /// of the home it was found at (the signer itself for a self-hosted
    /// home).
    found: BTreeSet<(Hash, Hash)>,
    cache: RefCell<BTreeMap<Hash, Rc<Resolution>>>,
    /// The same verifier without its own failed attempts to reach homes,
    /// built when first needed (F153).
    without: RefCell<Option<Rc<Verifier>>>,
}

/// The resolution in progress: which identities are being resolved, to
/// detect a loop through operators, and whether one was met.
#[derive(Default)]
struct Cx {
    stack: Vec<Hash>,
    loops: u32,
    /// Evidence met at the position being judged whose status is unknown,
    /// and evidence whose status is pending ([`Reading`]).
    seen: Seen,
}

#[derive(Clone, Copy, Default)]
struct Seen {
    unknown: bool,
    pending: bool,
}

/// How a position is read for evidence the verifier cannot judge, or that
/// is pending (Identity, "What stops a chain": cannot tell). Each is taken
/// as valid or as absent; where the readings differ on which rotation
/// counts there, or whether one does, the position cannot be told
/// (unknown evidence) or is pending (pending evidence). The device rule 12
/// of Agreements uses for an unstated pair.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Reading {
    unknown: bool,
    pending: bool,
}

impl Reading {
    const ABSENT: Reading = Reading { unknown: false, pending: false };
}

enum Judged {
    /// Counts as support. `protected`: under a cosigned log summary, or
    /// kept by a rotation of the operator (so it survived it).
    Support {
        protected: bool,
    },
    /// Voided by the operator's rotation but acknowledged: never support,
    /// and the position is shown contested (receipt check 6).
    Disputed,
    No,
}

enum Judgement {
    Kept,
    Disputed,
    Void,
    /// Neither kept nor void yet, or neither disputed nor void yet: an
    /// acknowledgement or keeper record whose status cannot be told (F298).
    Unknown,
    /// A kept line it could lie on is not held (F298): kept, or void.
    MaybeKept,
    /// Void unless relied on, and the only acknowledgement that would rely
    /// on it is pending (rule 34): pending, neither void nor disputed.
    Pending,
}

/// Whether another identity's acknowledgement relies on an act (rule 34).
enum Ack {
    Yes,
    No,
    /// None counts, and one's status cannot be told.
    Unknown,
    /// None counts, none is unknown, and one is pending.
    Pending,
}

/// Whether an act lies in a rotation's kept ancestry (rules 33 to 35).
enum Kept {
    Yes,
    /// On no kept line: every line it could lie on was rebuilt (F298).
    No,
    /// A kept line it could lie on cannot be rebuilt from what is held.
    CannotTell,
}

/// A kept tip's line, as far as the acts held allow.
enum Line {
    /// The act ids of the line, in order, its running summary matching.
    Rebuilt(Vec<Hash>),
    /// The acts held do not make the line the tip names: no act of it can
    /// be proven kept through it (Envelopes draft 10, rule 13, F292).
    Mismatch,
    /// An act of the line is not held.
    Missing,
}

/// The homeless procedure's answer for one homeless rotation.
enum Hb {
    Counts(Basis),
    No,
}

/// A rotation that can count at a position: valid, naming the act that
/// counts at the position before, revealing the committed chain key.
struct Cand {
    id: Hash,
    /// A homeless rotation (never a chain signature).
    homeless: bool,
    /// The state it would leave.
    state: ChainState,
}

struct Tally {
    winner: Option<Hash>,
    dishonest: Vec<Operator>,
    /// A contested position: rules 40, 44 and 4.
    contested: bool,
    /// A voided receipt another identity acknowledged: shown as
    /// contesting the position, it blocks nothing (receipt check 6).
    disputed: bool,
}

struct StepOut {
    result: Result<(Link, ChainState), Stop>,
    dishonest: Vec<Operator>,
    contested: bool,
    /// Contested among two or more final homeless rotations, which no
    /// evidence can undo: named before cannot tell ("What stops a chain").
    final_contest: bool,
}

impl StepOut {
    fn stop(s: Stop) -> Self {
        StepOut {
            result: Err(s),
            dishonest: vec![],
            contested: false,
            final_contest: false,
        }
    }
}

impl Verifier {
    /// A verifier for acts naming `identity_spec` as the Identity MIR.
    pub fn new(identity_spec: Hash) -> Self {
        Verifier {
            identity_spec,
            ack_specs: None,
            never_ack_specs: None,
            names: Names { identity: Some(identity_spec), ..Names::default() },
            acts: BTreeMap::new(),
            by_type: BTreeMap::new(),
            by_signer: BTreeMap::new(),
            acked_by: BTreeMap::new(),
            proofs: BTreeMap::new(),
            unreachable: BTreeSet::new(),
            recorded: BTreeSet::new(),
            keepers_unknown: BTreeSet::new(),
            found: BTreeSet::new(),
            cache: RefCell::new(BTreeMap::new()),
            without: RefCell::new(None),
        }
    }

    /// A verifier that also knows the Money and Agreements MIRs' spec hashes, so
    /// it can tell which acts may carry acknowledgements (F110). Both are the
    /// older drafts', whose acts it reads for the older Agreements module;
    /// the text's Money is told apart ([`Verifier::knowing_money`]).
    pub fn with_mirs(identity_spec: Hash, money: Hash, agreements: Hash) -> Self {
        let mut v = Verifier::new(identity_spec);
        v.ack_specs = Some((money, agreements));
        v
    }

    /// Tell the verifier the Envelopes and Text MIRs' spec hashes, which
    /// every client holds, so that a text act or an Envelopes act carrying
    /// `acks` is invalid for it even without the Money and Agreements
    /// hashes (Envelopes rule 18: "a text act, any other act of this MIR
    /// ... MUST NOT carry `acks`; an act that does is invalid"; F110).
    pub fn knowing_envelopes_and_text(mut self, envelopes: Hash, text: Hash) -> Self {
        self.never_ack_specs = Some((envelopes, text));
        self.names.envelopes = Some(envelopes);
        self.names.text.get_or_insert(text);
        self
    }

    /// Tell the verifier which specification Money is, the text's
    /// ([`crate::money`]), and which is Text's, under which alone an act is a
    /// Text act. Without this, an act of Money is to it an act of a
    /// specification it does not know.
    pub fn knowing_money(mut self, money: Hash, text: Hash) -> Self {
        self.names.money = Some(money);
        self.names.text = Some(text);
        self
    }

    /// Whether an act may carry the acknowledgements it carries (Envelopes
    /// rules 4a and 7b, F110): `Some(true)` if it carries none or is of an
    /// Identity, Money or Agreements type; `Some(false)` if it carries some and is
    /// of any other specification; `None` if this verifier does not know the
    /// Money and Agreements hashes and cannot tell.
    pub fn acks_allowed(&self, inside: &Inside) -> Option<bool> {
        if inside.acks.as_ref().is_none_or(|a| a.is_empty()) || inside.spec == self.identity_spec {
            return Some(true);
        }
        // Envelopes and Text acts never carry acknowledgements, and every
        // client knows those two hashes: invalid, not unknown (rule 18).
        if let Some((envelopes, text)) = self.never_ack_specs {
            if inside.spec == envelopes || inside.spec == text {
                return Some(false);
            }
        }
        let (money, agreements) = self.ack_specs?;
        Some(inside.spec == money || inside.spec == agreements)
    }

    fn changed(&mut self) {
        self.cache.get_mut().clear();
        *self.without.get_mut() = None;
    }

    /// Hold a public act. It is opened with the key on its outside and
    /// checked against it; its signature is checked once, here.
    pub fn add(&mut self, act: Act) -> Result<Hash, ActError> {
        self.add_with_key(act, None)
    }

    /// Hold an act, opening a private one with its content key.
    pub fn add_with_key(&mut self, act: Act, key: Option<&ContentKey>) -> Result<Hash, ActError> {
        let inside = act.open(key)?;
        let id = act.id();
        let verdict = sig::verify(&act.signature, &id);
        let identity = (inside.spec == self.identity_spec).then(|| {
            // F134, F152: every Identity act is public except a link's
            // claim, confirmation and termination. Only a key holder can
            // tell a private act's type, so it is here, having opened it,
            // that a verifier refuses any other.
            if !act.outside.is_public() && !is_link_type(inside.type_) {
                return Err(IdError::Check(
                    "a private Identity act must be a link's claim, confirmation or termination (types 6 to 8; F134, F152)",
                ));
            }
            let p = Payload::decode(inside.type_, &inside.payload)?;
            match &p {
                Payload::Genesis(g) => check_genesis(&act, &inside, g)?,
                Payload::Rotation(r) => check_rotation_shape(&act, &inside, r)?,
                Payload::ChainSignature(c) => check_chain_signature_shape(&act, &inside, c)?,
                Payload::Witness => {
                    check_everyday_shape(&act, &inside)?;
                    check_witness_shape(&inside)?
                }
                Payload::Objection(_) | Payload::Absence(_) | Payload::Endorsement(_) => {
                    check_everyday_shape(&act, &inside)?;
                    check_homeless_path_objects(&inside)?
                }
                _ => check_everyday_shape(&act, &inside)?,
            }
            Ok(p)
        });
        // F295, F296: an Envelopes or Text act outside its type's format,
        // or of a type its MIR does not define (Envelopes type 2 retired,
        // F294), is invalid, for a verifier that knows those hashes, as
        // every client does.
        let format = self
            .never_ack_specs
            .and_then(|(envelopes, text)| {
                if inside.spec == envelopes {
                    // Envelopes rule 8: an encryption key (type 4) is public,
                    // as Identity acts are; a private one is invalid.
                    if inside.type_ == crate::envelopes::types::ENCRYPTION_KEY && !act.outside.is_public() {
                        return Some(Err("an encryption key is a public act (Envelopes rule 8)".into()));
                    }
                    Some(crate::envelopes::check_act(&inside, act.outside.signer.as_ref()).map_err(|e| e.to_string()))
                } else if inside.spec == text {
                    Some(crate::text::check_act(&inside, act.outside.signer.as_ref()).map_err(|e| e.to_string()))
                } else {
                    None
                }
            })
            // Fable's A6 (F295 for Agreements): an Agreements act outside its
            // type's format, or of a retired or undefined type, is invalid for
            // a verifier that knows which specification Agreements is; one of
            // a type whose format is still open is not judged on its format
            // (Agreements Q5, taken).
            .or_else(|| {
                let (money, agreements) = self.ack_specs?;
                if inside.spec == money {
                    return Some(older_money::in_format(&act, &inside).map_err(|e| e.to_string()));
                }
                if inside.spec != agreements {
                    return None;
                }
                match crate::agreements::in_format(&inside, act.outside.signer.as_ref()) {
                    Ok(()) => Some(Ok(())),
                    Err(crate::agreements::AgreementsError::Unsupported(_)) => None,
                    Err(e) => Some(Err(e.to_string())),
                }
            });
        let held = Held {
            id,
            act,
            inside,
            verdict,
            identity,
            format,
        };
        if let Some(old) = self.acts.get_mut(&id) {
            // The same act again, from another home or relay. Its outside,
            // and so its inside, are the same; only the signature can differ,
            // since it is not part of the act id. It is indexed once, and a
            // copy with a valid signature is kept over one without.
            if old.verdict != Verdict::Valid && held.verdict == Verdict::Valid {
                *old = held;
                self.changed();
            }
            return Ok(id);
        }
        // Each index is kept in act-id order, never in arrival order, so that
        // nothing read from it depends on the order acts were delivered in.
        // Found by the Agreements invariants (`docs/law-invariants.md`, IC6).
        fn put(v: &mut Vec<Hash>, id: Hash) {
            if let Err(i) = v.binary_search(&id) {
                v.insert(i, id);
            }
        }
        let (act, inside) = (&held.act, &held.inside);
        if inside.spec == self.identity_spec {
            put(self.by_type.entry(inside.type_).or_default(), id);
        }
        if let Some(s) = act.outside.signer {
            put(self.by_signer.entry(s).or_default(), id);
        }
        for a in inside.acks.iter().flatten() {
            put(self.acked_by.entry(*a).or_default(), id);
        }
        self.acts.insert(id, held);
        self.changed();
        Ok(id)
    }

    /// An inclusion proof a home served: the receipt at `index` of the log
    /// under `summary` (Identity, "Log summary"; relay transport cMIP).
    pub fn add_inclusion_proof(&mut self, summary: Hash, index: u64, proof: Vec<Hash>) {
        self.proofs.insert((summary, index), proof);
        self.changed();
    }

    /// The verifier itself tried every known way to reach this operator's
    /// home and failed (homeless procedure, step 4, last case).
    pub fn failed_to_reach(&mut self, operator: Hash) {
        self.unreachable.insert(operator);
        self.changed();
    }

    /// A named keeper recorded this act before recording the rotation that
    /// voids it (Agreements). Agreements check the record; Identity takes its answer.
    pub fn keeper_recorded(&mut self, act: Hash) {
        self.recorded.insert(act);
        self.changed();
    }

    /// Whether a named keeper recorded this act cannot be told: an
    /// agreement it belongs to lies beyond an act this verifier does not
    /// hold (Agreements, "Belongs to"). Left out of its rotation's kept
    /// ancestry, it is unknown rather than void.
    pub fn keepers_cannot_tell(&mut self, act: Hash) {
        self.keepers_unknown.insert(act);
        self.changed();
    }

    /// This verifier found the act `act` in its sealed form (its outside
    /// and locked bytes, no key) at the home operated by `home`: the
    /// operator's identity hash, or, for a self-hosted home, the identity
    /// that hosts itself. A home serves an identity's private acts as
    /// opaque acts by their signer (relay transport cMIP, identity record
    /// part 6), and MUST store and serve its private links (Identity rule
    /// 13, F159).
    ///
    /// A private link act counts only if its sealed form is published at
    /// the homes its signer's chain names at the act's binding, its place
    /// in that chain; a later move of homes does not void it (Identity,
    /// "The envelope", F152, F159). Found only elsewhere (a home the chain
    /// names later, a stranger's relay) or nowhere, it is unknown, never
    /// invalid. *Like [`Self::failed_to_reach`], a fact the verifier
    /// states about its own fetching: another verifier may not have found
    /// it, so nothing binding rests on it alone ([`Self::binding_status`]).*
    pub fn found_at_home(&mut self, act: Hash, home: Hash) {
        self.found.insert((act, home));
        self.changed();
    }

    /// Whether this verifier has inputs of its own, that another holding
    /// the same acts may not have: a failed attempt to reach a home (F153)
    /// or an act found at a home (F159). Without one, no answer can rest
    /// on them.
    pub fn has_own_attempts(&self) -> bool {
        !self.unreachable.is_empty() || !self.found.is_empty()
    }

    /// The same acts and facts, without this verifier's own inputs: its
    /// failed attempts to reach homes (F153) and what it found at homes
    /// (F159). What any verifier holding the same acts would answer.
    pub fn without_own_attempts(&self) -> Rc<Verifier> {
        if let Some(w) = self.without.borrow().as_ref() {
            return w.clone();
        }
        let w = Rc::new(Verifier {
            identity_spec: self.identity_spec,
            ack_specs: self.ack_specs,
            never_ack_specs: self.never_ack_specs,
            names: self.names,
            acts: self.acts.clone(),
            by_type: self.by_type.clone(),
            by_signer: self.by_signer.clone(),
            acked_by: self.acked_by.clone(),
            proofs: self.proofs.clone(),
            unreachable: BTreeSet::new(),
            recorded: self.recorded.clone(),
            keepers_unknown: self.keepers_unknown.clone(),
            found: BTreeSet::new(),
            cache: RefCell::new(BTreeMap::new()),
            without: RefCell::new(None),
        });
        *self.without.borrow_mut() = Some(w.clone());
        w
    }

    /// Whether the standing of an act rests on this verifier's own inputs
    /// (Identity, the sentence after rule 17; rule 32a; F137, F153, F159):
    /// its failed attempts to reach homes, and what it found at homes. It
    /// does when the standing differs from the one the same acts and facts
    /// give without them ([`Self::without_own_attempts`]). *An attempt or a
    /// fetch is an input another reader may not hold, so an answer that
    /// changes with it is this reader's alone.* An act bound to a key set
    /// by a rotation "re-homed without audit", or judged by one, rests on
    /// it; so does a private link that counts because this verifier found
    /// it at its signer's homes (F159); an act that stands the same either
    /// way does not, whatever the chain shows.
    pub fn rests_on_own_attempt(&self, act: &Hash) -> bool {
        self.has_own_attempts() && self.without_own_attempts().status(act) != self.status(act)
    }

    /// The standing of an act for everything binding (Identity, the
    /// sentence after rule 17, F153): keeper records, payments, discharge
    /// of debts, agreements, forks and closings. As [`Self::status`],
    /// except that an answer resting on this verifier's own failed attempts
    /// to reach homes, or on what it found at homes (F159), is unknown,
    /// never valid or invalid, until it no longer rests on them (a closure
    /// by the old home's operator, the auditors' absence statements, an
    /// escape endorsement, or an objection arriving). *For a private link
    /// found at its signer's homes, the texts name nothing yet that makes
    /// it stop resting on the fetch: as built, it stays unknown here.*
    /// Reading and following an identity use [`Self::status`]
    /// and [`Self::resolve`], which may rest on them: the escape from a
    /// censor.
    pub fn binding_status(&self, act: &Hash) -> Status {
        if self.rests_on_own_attempt(act) {
            Status::Unknown
        } else {
            self.status(act)
        }
    }

    /// An act this verifier holds.
    pub fn get(&self, id: &Hash) -> Option<&Held> {
        self.acts.get(id)
    }

    /// The acts this verifier holds whose outside names `signer`.
    /// Every act this verifier holds, by id.
    pub fn held_acts(&self) -> impl Iterator<Item = &Held> {
        self.acts.values()
    }

    pub fn signed_by(&self, signer: &Hash) -> impl Iterator<Item = &Held> {
        self.by_signer
            .get(signer)
            .into_iter()
            .flatten()
            .filter_map(|id| self.acts.get(id))
    }

    /// The acts this verifier holds whose `acks` name `id` (Envelopes), in
    /// act-id order. Agreements place a member's signature at an act
    /// of the collective acknowledging it ("Made before, made after").
    /// Only acts that may carry acknowledgements are returned (F110).
    pub fn acknowledgements(&self, id: &Hash) -> impl Iterator<Item = &Held> {
        self.acked_by
            .get(id)
            .into_iter()
            .flatten()
            .filter_map(|a| self.acts.get(a))
            .filter(|h| self.acks_allowed(&h.inside) == Some(true))
    }

    /// The act ids of `signer`'s line ending in the tip `t`, in order, if the
    /// verifier can rebuild it and the tip's running summary matches: the
    /// same proof a rotation's kept ancestry uses. Agreements use it for the tips a
    /// collective's record names (record field 1).
    pub fn tip_line(&self, signer: &Hash, t: &identity::KeptTip) -> Option<Vec<Hash>> {
        match self.line(signer, t) {
            Line::Rebuilt(ids) => Some(ids),
            Line::Mismatch | Line::Missing => None,
        }
    }

    /// Whether the act `from` holds `target` in its history: `target` is
    /// `from` itself, or reachable through its citations, `prev`,
    /// `objects`, `acks` and `refs`, and theirs (F155: never a hash in a
    /// payload). `None` where it cannot be told: `from` is not held, or the
    /// walk meets an act not held without finding `target`.
    pub fn holds(&self, from: &Hash, target: &Hash) -> Option<bool> {
        let cites = |i: &Inside| -> Vec<Hash> {
            let mut out: Vec<Hash> = i.prev.iter().flatten().copied().collect();
            out.extend(i.objects.iter().flatten().map(|o| o.predecessor));
            out.extend(i.acks.iter().flatten().copied());
            out.extend(i.refs.iter().flatten().filter_map(crate::act::Ref::act));
            out
        };
        if from == target {
            return Some(true);
        }
        let mut todo = cites(&self.acts.get(from)?.inside);
        let mut seen = BTreeSet::new();
        let mut missing = false;
        while let Some(x) = todo.pop() {
            if &x == target {
                return Some(true);
            }
            if !seen.insert(x) {
                continue;
            }
            match self.acts.get(&x) {
                Some(h) => todo.extend(cites(&h.inside)),
                None => missing = true,
            }
        }
        (!missing).then_some(false)
    }

    /// A link between two MOR identities as the act `seen_by` sees it
    /// (Identity rules 23 and 24, F152). `claim` is a link claim (type 6)
    /// naming a MOR identity (protocol "mor"); it counts once that identity
    /// confirms it (type 7, naming the claim in `objects`); either side may
    /// end it (type 8, naming the claim in `objects`), and the ending
    /// applies to every act that holds the termination in its history.
    /// *There is no clock to say what comes after an ending; what an act
    /// cites says whether its signer had seen it.* Each act counts only as
    /// [`Self::status`] judges it: valid (or valid and disputed), a private
    /// one only if found at the homes its signer's chain names at its
    /// binding (F152, F159). An act whose status is unknown, such as a
    /// private link nobody fetched from those homes, is never taken as
    /// absent: a claim or confirmation that is unknown, where no valid one
    /// decides, makes the link unknown, and so does an unknown termination
    /// the act holds or may hold (F159: unknown, never invalid). A link to
    /// an account on another protocol needs that protocol's cMIP:
    /// `NotLinked` here.
    pub fn link(&self, claim: &Hash, seen_by: &Hash) -> LinkSeen {
        let stands = |id: &Hash| matches!(self.status(id), Status::Valid | Status::Disputed);
        let unknown_ = |id: &Hash| self.status(id) == Status::Unknown;
        let Some(c) = self.acts.get(claim) else { return LinkSeen::NotLinked };
        if c.inside.spec != self.identity_spec || c.inside.type_ != types::LINK_CLAIM {
            return LinkSeen::NotLinked;
        }
        if unknown_(claim) {
            return LinkSeen::Unknown;
        }
        if !stands(claim) {
            return LinkSeen::NotLinked;
        }
        let Some(by) = c.signer().copied() else { return LinkSeen::NotLinked };
        let other = c.inside.payload.iter().find(|(k, _)| *k == crate::cbor::Value::Uint(0)).and_then(|(_, v)| match v {
            crate::cbor::Value::Array(a) if a.len() == 2 && a[0] == crate::cbor::Value::Text("mor".into()) => match &a[1] {
                crate::cbor::Value::Bytes(b) => Hash::try_from(b.as_slice()).ok(),
                _ => None,
            },
            _ => None,
        });
        let Some(other) = other else { return LinkSeen::NotLinked };
        // The acts of type `t` naming the claim, signed by one of `signers`,
        // that stand or whose status is unknown.
        let naming = |t: u64, signers: &[Hash]| {
            self.by_type
                .get(&t)
                .into_iter()
                .flatten()
                .filter(|id| {
                    let h = &self.acts[*id];
                    h.inside.objects.iter().flatten().any(|o| &o.predecessor == claim)
                        && h.signer().is_some_and(|s| signers.contains(s))
                        && (stands(id) || unknown_(id))
                })
                .copied()
                .collect::<Vec<Hash>>()
        };
        let confirmations = naming(types::LINK_CONFIRMATION, &[other]);
        let Some(confirmation) = confirmations.iter().copied().find(|id| stands(id)) else {
            return if confirmations.is_empty() {
                LinkSeen::NotLinked
            } else {
                LinkSeen::Unknown
            };
        };
        let mut unknown = false;
        for t in naming(types::LINK_TERMINATION, &[by, other]) {
            match self.holds(seen_by, &t) {
                Some(true) if stands(&t) => return LinkSeen::Ended { confirmation, termination: t },
                Some(false) => {}
                // Held but unknown, or whether held cannot be told.
                Some(true) | None => unknown = true,
            }
        }
        if unknown {
            LinkSeen::Unknown
        } else {
            LinkSeen::Linked { confirmation }
        }
    }

    /// The succession of an identity as this verifier sees it (Identity
    /// draft 13, section 8, F300): the latest counting rotation that says
    /// something about succession decides it (rule 38); a succession to a
    /// MOR identity is declared by that rotation and confirmed by the
    /// successor, by a link confirmation (type 7) naming the rotation in
    /// `objects`, or a witness act (type 15) naming it in `acks`, either
    /// counting only while valid (F297). Clients show a declared succession
    /// as declared and follow it only confirmed; Agreements' fallback
    /// (rule 84, F305) passes nothing on a declared one.
    pub fn succession(&self, identity: &Hash) -> SuccessionSeen {
        let res = self.resolve(identity);
        let decided = res.links.iter().rev().find_map(|l| match self.acts[&l.act].payload() {
            Some(Payload::Rotation(r)) => r.successor.as_ref().map(|s| (l.act, s.clone())),
            _ => None,
        });
        let Some((rotation, Some(successor))) = decided else {
            return SuccessionSeen::None;
        };
        if successor.protocol != "mor" {
            return SuccessionSeen::Elsewhere { rotation, successor };
        }
        // A "mor" identifier of another length names no MOR identity, and
        // no client follows it (Part three, the `successor` format).
        let Ok(by) = Hash::try_from(successor.identifier.as_slice()) else {
            return SuccessionSeen::None;
        };
        let mut unknown = false;
        for h in self.signed_by(&by) {
            if h.inside.spec != self.identity_spec {
                continue;
            }
            let names = match h.inside.type_ {
                types::LINK_CONFIRMATION => h.inside.objects.iter().flatten().any(|o| o.predecessor == rotation),
                types::WITNESS => h.inside.acks.iter().flatten().any(|a| *a == rotation),
                // F436.5 (Identity section 8, draft 16): or by a chain
                // signature of the successor naming the rotation, which a
                // collective signs under its key grammar.
                types::CHAIN_SIGNATURE => matches!(h.payload(), Some(Payload::ChainSignature(c)) if c.signs == rotation),
                _ => false,
            };
            if !names {
                continue;
            }
            match self.status(&h.id) {
                Status::Valid => {
                    return SuccessionSeen::Confirmed {
                        rotation,
                        successor: by,
                        confirmation: h.id,
                    }
                }
                Status::Unknown | Status::Pending => unknown = true,
                _ => {}
            }
        }
        if unknown {
            SuccessionSeen::Unknown { rotation, successor: by }
        } else {
            SuccessionSeen::Declared { rotation, successor: by }
        }
    }

    /// Whether a publication of a specification makes it its creator's
    /// (Development draft 10, rule 3): only when signed by the creator the
    /// content names, and valid. A publication the creator's rotation
    /// disowned leaves the specification unclaimed, whether another
    /// identity relied on it or not (F328, Q9: a special case beside
    /// Identity rule 34); one relied on is shown as disputed and claims
    /// nothing. Unknown where the publication's standing cannot be told.
    pub fn specification_claim(&self, publication: &Hash, creator: &Hash) -> SpecClaim {
        let Some(p) = self.acts.get(publication) else { return SpecClaim::Unknown };
        if p.signer() != Some(creator) {
            return SpecClaim::Unclaimed { disputed: false };
        }
        match self.status(publication) {
            Status::Valid => SpecClaim::Claimed,
            Status::Disputed => SpecClaim::Unclaimed { disputed: true },
            Status::Void | Status::Invalid | Status::NotValid | Status::NotCounting => SpecClaim::Unclaimed { disputed: false },
            Status::Unknown | Status::Pending | Status::Scoped => SpecClaim::Unknown,
        }
    }

    /// The routes act that counts for an identity (Identity, "Routes"): its
    /// valid routes acts, followed from version 1, and whether the routes
    /// chain is contested past it.
    pub fn current_routes(&self, identity: &Hash) -> (Option<crate::envelopes::Routes>, bool) {
        let mut entries = vec![];
        let mut decoded = BTreeMap::new();
        for h in self.signed_by(identity) {
            if h.inside.spec != self.identity_spec || h.inside.type_ != identity::types::ROUTES {
                continue;
            }
            if self.status(&h.id) != Status::Valid {
                continue;
            }
            if let Ok(r) = crate::envelopes::Routes::decode(&h.inside.payload) {
                entries.push((h.id, r.version));
                decoded.insert(h.id, r);
            }
        }
        let l = crate::envelopes::latest(&entries);
        (l.act.and_then(|a| decoded.remove(&a)), l.contested)
    }

    /// Where to look for an act a reference names beside its signer
    /// (Envelopes draft 9, rule 20, F272): the signer's outbox routes that
    /// count, those for everything first, then those scoped to one
    /// specification (a reference does not say the act's type), then the
    /// homes in force at the latest position of the signer's chain.
    /// Addresses only, each once: hints, never evidence. The verifier must
    /// hold the signer's chain and routes (a reader looks the signer up
    /// first); the act found there is checked with [`crate::act::followed`].
    pub fn places(&self, signer: &Hash) -> Vec<String> {
        let mut out: Vec<String> = vec![];
        let mut push = |h: &str| {
            let h = h.trim_end_matches('/').to_string();
            if !out.contains(&h) {
                out.push(h);
            }
        };
        if let (Some(r), _) = self.current_routes(signer) {
            let outbox: Vec<_> = r.routes.iter().filter(|x| x.kind == 0).collect();
            for x in outbox.iter().filter(|x| x.scope.is_none()).chain(outbox.iter().filter(|x| x.scope.is_some())) {
                x.hints.iter().for_each(|h| push(h));
            }
        }
        if let Some((_, state)) = self.resolve(signer).latest() {
            state.homes.iter().for_each(|h| push(&h.hint));
        }
        out
    }

    /// Resolve an identity chain: which act counts at each position.
    pub fn resolve(&self, identity: &Hash) -> Rc<Resolution> {
        self.resolve_cx(&mut Cx::default(), identity)
    }

    /// The standing of an act this verifier holds. An act it does not hold
    /// is unknown to it (Identity draft 13, F298).
    /// Where an escape counting at its position lists an identity-chain act
    /// (a rotation or a chain signature) of `signer` as abandoned, its
    /// position (Identity section 11; F436.1): the escape counts there and
    /// the act, abandoned, never counts.
    pub fn escape_abandoned_at(&self, signer: &Hash, act: &Hash) -> Option<usize> {
        let x = self.acts.get(act)?;
        let (n, prev) = match x.payload()? {
            Payload::Rotation(r) => (r.position, r.prev),
            Payload::ChainSignature(c) => (c.position, c.prev),
            _ => return None,
        };
        let res = self.resolve(signer);
        let n = n as usize;
        if n == 0 || n >= res.links.len() || res.links[n - 1].act != prev || res.links[n].act == *act {
            return None;
        }
        let esc = res.links[n].act;
        if !matches!(self.acts.get(&esc).and_then(|h| h.payload()), Some(Payload::Rotation(r)) if r.homeless) {
            return None;
        }
        let st = res.states[n - 1].clone();
        let abandons = self.endorsements(signer, &prev, &st, &esc).any(|e| e.abandoned.as_ref().is_some_and(|a| a.contains(act)));
        abandons.then_some(n)
    }

    /// The standing of an act, in one word: Identity's, and invalid where
    /// its bytes are outside a format this verifier knows.
    ///
    /// Of an act of the text's Money it is never `Valid` against what Money
    /// answers. "Not a Money act" and invalid are `Invalid`, as for every
    /// part; not valid is `NotValid` and unchecked is `Unknown`, each only
    /// where the act would otherwise be `Valid` or `Disputed`. One word
    /// cannot carry two parts' answers, so what Money answers is read from
    /// [`Verifier::money`], and what it answers shown is there alone.
    pub fn status(&self, act: &Hash) -> Status {
        match self.acts.get(act) {
            None => Status::Unknown,
            Some(h) => self.status_cx(&mut Cx::default(), h),
        }
    }

    /// What Money answers of an act held, apart from every other part's
    /// answer and never folded into one verdict: the answers its own bytes,
    /// its outside and the Text act its route names decide, each with its
    /// ground, "not a Money act" among them ([`rules::check`]). No answer
    /// here is valid, and an empty list is no such answer. `None` where the
    /// act is not held, does not name Money, or this verifier was not told
    /// which specification Money is. In [`Verifier::record`] they stand in the
    /// place of the act's own layer.
    ///
    /// A verifier holds an act here only once it has opened it, so a Text act
    /// it could not open is answered as one it does not hold: unchecked, both.
    pub fn money(&self, act: &Hash) -> Option<Vec<Answer>> {
        self.money_answers(self.acts.get(act)?)
    }

    fn money_answers(&self, x: &Held) -> Option<Vec<Answer>> {
        rules::check(&self.names, &x.act.outside, &x.inside, self)
    }

    /// Who uploaded a bake (Envelopes, "Bake"): its signer, where it names
    /// no chain but its own line (its first version, which its signer also
    /// signed); a bake naming another chain in `objects` (a member's bake
    /// naming the collective, Agreements rule 58) is the collective's where
    /// Agreements says so, unknown here. `None` for an act that is no bake
    /// held.
    pub fn bake_uploader(&self, bake: &Hash) -> Option<Uploader> {
        let (envelopes, _) = self.never_ack_specs?;
        let x = self.acts.get(bake)?;
        if x.inside.spec != envelopes || x.inside.type_ != crate::envelopes::types::BAKE {
            return None;
        }
        let signer = *x.signer()?;
        for o in x.inside.objects.iter().flatten() {
            match self.acts.get(&o.chain) {
                Some(g) if g.inside.spec == envelopes && g.inside.type_ == crate::envelopes::types::BAKE && g.signer() == Some(&signer) => {}
                Some(_) => return Some(Uploader::Unknown("the bake names another chain in objects, a collective's perhaps: whose bake it is, Agreements judges (Envelopes, \"Bake\")")),
                None => return Some(Uploader::Unknown("the bake names a chain this verifier does not hold")),
            }
        }
        Some(Uploader::Signer(signer))
    }

    /// The counting rotation of its signer that judges an everyday act
    /// (validity rules 15 to 17): the first rotation after the chain act
    /// that bound the act's key, if one counts. `None` for an act not
    /// held, an identity-chain act, or one no rotation judges yet. *Money
    /// rule 15 names it: the rotation that invalidated a payee pointer.*
    pub fn judged_by(&self, act: &Hash) -> Option<Hash> {
        let x = self.acts.get(act)?;
        if matches!(&x.identity, Some(Ok(Payload::Genesis(_) | Payload::Rotation(_) | Payload::ChainSignature(_)))) {
            return None;
        }
        let res = self.resolve(x.signer()?);
        let k = res.position_of(x.act.outside.binding.as_ref()?)?;
        self.judging(&res, k).map(|j| res.links[j].act)
    }

    /// The home quorum of a counting rotation (Money rule 15, F180): the
    /// receipts the home rule in effect before it requires for it to
    /// count, each passing the receipt checks. `None` where `rotation` is
    /// not a counting rotation or chain signature of `identity` (genesis
    /// included). *A lock change's point is when its quorum is met and
    /// anchored; this says which receipts make up the quorum, the anchors
    /// are Money's.*
    pub fn quorum(&self, identity: &Hash, rotation: &Hash) -> Option<Quorum> {
        let res = self.resolve(identity);
        let k = res.position_of(rotation)?;
        if k == 0 {
            return None;
        }
        Some(match res.links[k].how {
            How::Genesis => return None,
            How::OwnSignatures => Quorum::Own,
            // Under the home rule in effect before it.
            How::Homes => match self.supports(&res, identity, rotation, k, &res.states[k - 1]) {
                None => Quorum::Own,
                Some((need, supports)) => Quorum::Homes { need, supports },
            },
            // F182: from the new homes it declares, under the new home rule
            // (homeless procedure, step 5; F86).
            How::Homeless { .. } => match self.supports(&res, identity, rotation, k, &res.states[k]) {
                None => Quorum::Own,
                Some((need, supports)) => Quorum::Homeless { need, supports },
            },
        })
    }

    /// The receipts of the homes of `st` supporting the rotation at `k`,
    /// per operator, each passing the receipt checks, and how many
    /// operators must hold it; `None` where `st`'s only home is self-hosted
    /// (the rotation stands for its receipts, rule 22a).
    fn supports(&self, res: &Resolution, identity: &Hash, rotation: &Hash, k: usize, st: &ChainState) -> Option<(u64, Vec<Vec<Hash>>)> {
        let (voters, need) = match st.effective() {
            Effective::Single(op) => (vec![op], 1),
            Effective::Threshold(t) => (st.operators(), t),
        };
        if voters == [Operator::Own] {
            return None;
        }
        let mut cx = Cx::default();
        let audit = res.states[k].audit.clone();
        let supports = voters
            .into_iter()
            .filter(|op| !res.dishonest.iter().any(|(d, p)| d == op && *p < k as u64))
            .map(|op| match op {
                // A self-hosted home: the rotation it serves stands
                // in for its receipt (rule 22a).
                Operator::Own => vec![*rotation],
                Operator::Id(o) => self
                    .receipts(&o, identity, rotation, k as u64)
                    .filter(|r| matches!(self.judge_receipt(&mut cx, r, audit.as_ref(), Reading::ABSENT), Judged::Support { .. }))
                    .map(|r| r.id)
                    .collect(),
            })
            .collect();
        Some((need, supports))
    }

    // ------------------------------------------------------------ resolving

    fn resolve_cx(&self, cx: &mut Cx, id: &Hash) -> Rc<Resolution> {
        if let Some(r) = self.cache.borrow().get(id) {
            return r.clone();
        }
        if cx.stack.contains(id) {
            // Resolving operators led back here: accept this identity's
            // chain on its own signatures, as for a self-hosted identity.
            cx.loops += 1;
            return Rc::new(self.resolve_inner(cx, id, true));
        }
        cx.stack.push(*id);
        let before = cx.loops;
        let r = Rc::new(self.resolve_inner(cx, id, false));
        cx.stack.pop();
        if cx.loops == before {
            self.cache.borrow_mut().insert(*id, r.clone());
        }
        r
    }

    fn resolve_inner(&self, cx: &mut Cx, id: &Hash, own: bool) -> Resolution {
        let mut res = Resolution {
            identity: *id,
            links: vec![],
            states: vec![],
            stop: Stop::End,
            contested: vec![],
            dishonest: vec![],
        };
        let Some(g) = self.acts.get(id) else {
            res.stop = Stop::NoGenesis;
            return res;
        };
        match (&g.verdict, &g.identity) {
            (Verdict::Unknown, _) => res.stop = Stop::GenesisUnknown,
            (Verdict::Valid, Some(Ok(Payload::Genesis(gen)))) => {
                res.links.push(Link {
                    act: *id,
                    how: How::Genesis,
                });
                res.states.push(ChainState::genesis(*id, gen));
            }
            _ => res.stop = Stop::GenesisInvalid,
        }
        if res.links.is_empty() {
            return res;
        }
        loop {
            let out = self.step(cx, id, &res.links, &res.states, &res.dishonest, own);
            let n = res.links.len() as u64;
            res.dishonest
                .extend(out.dishonest.into_iter().map(|o| (o, n)));
            if out.contested {
                res.contested.push(n);
            }
            match out.result {
                Ok((link, state)) => {
                    res.links.push(link);
                    res.states.push(state);
                }
                Err(stop) => {
                    res.stop = stop;
                    return res;
                }
            }
        }
    }

    /// The rotations that can count at position `n` (rotation checks 2 to 5).
    fn candidates(&self, id: &Hash, n: u64, prev: &Hash, ps: &ChainState) -> Vec<Cand> {
        let mut out = vec![];
        for rid in self.by_type.get(&types::ROTATION).into_iter().flatten() {
            let h = &self.acts[rid];
            let Some(Payload::Rotation(r)) = h.payload() else {
                continue;
            };
            if h.signer() != Some(id) || r.position != n || &r.prev != prev {
                continue;
            }
            let s = &h.act.signature;
            if s.scheme != ps.chain_key.scheme
                || sig::chain_key_commitment(&s.scheme, &s.key) != ps.chain_key.commit
            {
                continue;
            }
            if let Ok(state) = ps.apply(r) {
                out.push(Cand {
                    id: *rid,
                    homeless: r.homeless,
                    state,
                });
            }
        }
        // Chain signatures (F132): signed with the same chain key, they
        // compete for the position as rotations do, and count as they do.
        for cid in self.by_type.get(&types::CHAIN_SIGNATURE).into_iter().flatten() {
            let h = &self.acts[cid];
            let Some(Payload::ChainSignature(c)) = h.payload() else {
                continue;
            };
            if h.signer() != Some(id) || c.position != n || &c.prev != prev {
                continue;
            }
            let s = &h.act.signature;
            if s.scheme != ps.chain_key.scheme
                || sig::chain_key_commitment(&s.scheme, &s.key) != ps.chain_key.commit
            {
                continue;
            }
            out.push(Cand {
                id: *cid,
                homeless: false,
                state: ps.sign(c),
            });
        }
        out
    }

    /// Whether `x`, a rotation or chain signature of `id`, passes the
    /// rotation checks at a position where another act counts ("Which
    /// rotation counts"): it is not counting. The act that counts there.
    fn lost_at(&self, res: &Resolution, id: &Hash, x: &Held) -> Option<Hash> {
        let n = match x.payload() {
            Some(Payload::Rotation(r)) => r.position,
            Some(Payload::ChainSignature(c)) => c.position,
            _ => return None,
        };
        let n = n as usize;
        if n == 0 || n >= res.links.len() || res.links[n].act == x.id {
            return None;
        }
        let lost = self.candidates(id, n as u64, &res.links[n - 1].act, &res.states[n - 1]).iter().any(|c| c.id == x.id);
        lost.then_some(res.links[n].act)
    }

    /// Which rotation counts at the next position, read both ways for the
    /// evidence the verifier cannot judge and for the evidence that is
    /// pending (Identity, "What stops a chain": cannot tell). Each is taken
    /// as valid and as absent; where unknown evidence changes which
    /// rotation counts there, or whether one does, the position cannot be
    /// told; where only pending evidence does, it is pending. The reasons
    /// before cannot tell in the stated order (the end of what is held, and
    /// a contest among final homeless rotations) stand as read with both
    /// taken as absent.
    fn step(
        &self,
        cx: &mut Cx,
        id: &Hash,
        links: &[Link],
        states: &[ChainState],
        dishonest: &[(Operator, u64)],
        own: bool,
    ) -> StepOut {
        let outer = std::mem::take(&mut cx.seen);
        let base = self.step_read(cx, id, links, states, dishonest, own, Reading::ABSENT);
        let seen = std::mem::replace(&mut cx.seen, outer);
        if own || base.final_contest || !(seen.unknown || seen.pending) {
            return base;
        }
        let counts = |o: &StepOut| o.result.as_ref().ok().map(|(l, _)| l.act);
        let read = |cx: &mut Cx, unknown: bool, pending: bool| {
            let outer = std::mem::take(&mut cx.seen);
            let o = self.step_read(cx, id, links, states, dishonest, own, Reading { unknown, pending });
            cx.seen = outer;
            counts(&o)
        };
        let ff = counts(&base);
        let tf = read(cx, true, false);
        let ft = read(cx, false, true);
        let tt = read(cx, true, true);
        let ids = || self.candidates(id, links.len() as u64, &links[links.len() - 1].act, &states[states.len() - 1]).iter().map(|c| c.id).collect::<Vec<_>>();
        let mut out = if ff != tf || ft != tt {
            StepOut::stop(Stop::CannotTell(ids()))
        } else if ff != ft {
            StepOut::stop(Stop::Pending(ids()))
        } else {
            return base;
        };
        out.dishonest = base.dishonest;
        out.contested = base.contested;
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn step_read(
        &self,
        cx: &mut Cx,
        id: &Hash,
        links: &[Link],
        states: &[ChainState],
        dishonest: &[(Operator, u64)],
        own: bool,
        rd: Reading,
    ) -> StepOut {
        let n = links.len() as u64;
        let prev = links[links.len() - 1].act;
        let ps = &states[states.len() - 1];
        let cands = self.candidates(id, n, &prev, ps);
        let ids: Vec<Hash> = cands.iter().map(|c| c.id).collect();
        let counted = |c: &Cand, how| StepOut {
            result: Ok((Link { act: c.id, how }, c.state.clone())),
            dishonest: vec![],
            contested: false,
            final_contest: false,
        };
        if cands.is_empty() {
            return StepOut::stop(Stop::End);
        }
        if own {
            return match cands.len() {
                1 => counted(&cands[0], How::OwnSignatures),
                _ => StepOut::stop(Stop::Contested(ids)),
            };
        }

        // Escape endorsements abandon earlier rotations at this position.
        let abandoned: BTreeSet<Hash> = cands
            .iter()
            .filter(|c| c.homeless)
            .flat_map(|c| self.endorsements(id, &prev, ps, &c.id))
            .flat_map(|e| e.abandoned.clone().unwrap_or_default())
            .collect();
        let pool: Vec<&Cand> = cands
            .iter()
            .filter(|c| !abandoned.contains(&c.id))
            .collect();
        let homeless: Vec<&Cand> = pool.iter().copied().filter(|c| c.homeless).collect();

        // 1. Under the home rule in effect. A rotation that counts under the
        //    old home rule always beats a homeless rotation at the same
        //    position, final or not (rule 31; F92).
        // A self-hosted home's own signature stands in for its receipt of
        // a rotation, never of a homeless one: a self-hosted home is never
        // gone (homeless procedure, step 4), so a homeless rotation there
        // counts only through an escape endorsement (Identity rule 4).
        let pool_old: Vec<&Cand> = pool.iter().copied().filter(|c| !c.homeless).collect();
        let t = self.tally(
            cx,
            id,
            n,
            ps,
            &cands,
            &pool_old,
            &|c| !abandoned.contains(c),
            dishonest,
            rd,
        );
        if let Some(w) = t.winner {
            let c = cands.iter().find(|c| c.id == w).unwrap();
            let mut out = counted(c, How::Homes);
            out.dishonest = t.dishonest;
            out.contested = t.contested || t.disputed;
            return out;
        }

        // 2. Final: a homeless rotation not resting on the verifier's own
        //    attempt, whose next rotation counts under the rule it declared.
        //    No objection can void it any more (F63, F92).
        let mut finals = vec![];
        for h in &homeless {
            let b = self.homeless_basis(cx, id, n, &prev, ps, h, &cands, &pool, dishonest, false, rd);
            if let Hb::Counts(b @ (Basis::Escape | Basis::Gone)) = b {
                let mut l2 = links.to_vec();
                let mut s2 = states.to_vec();
                l2.push(Link {
                    act: h.id,
                    how: How::Homeless {
                        basis: b,
                        final_: false,
                    },
                });
                s2.push(h.state.clone());
                // Under the rule it declared: a next rotation its new homes
                // receipt, never one counting by a homeless procedure of
                // its own (Identity, "Finality").
                if matches!(self.step_read(cx, id, &l2, &s2, dishonest, false, rd).result, Ok((Link { how: How::Homes, .. }, _))) {
                    finals.push((*h, b));
                }
            }
        }
        match finals.len() {
            0 => {}
            1 => {
                let (h, basis) = finals[0];
                let mut out = counted(
                    h,
                    How::Homeless {
                        basis,
                        final_: true,
                    },
                );
                out.dishonest = t.dishonest;
                out.contested = t.contested || t.disputed;
                return out;
            }
            _ => {
                let mut out = StepOut::stop(Stop::Contested(ids));
                out.dishonest = t.dishonest;
                out.contested = true;
                out.final_contest = true;
                return out;
            }
        }

        // 3. A homeless rotation, still provisional. Where an objection's
        //    status cannot be told, neither may be whether one counts: the
        //    caller reads it both ways (F298; [`Self::step`]).
        let mut prov: Vec<(&Cand, Basis)> = vec![];
        for h in &homeless {
            if let Hb::Counts(b) = self.homeless_basis(cx, id, n, &prev, ps, h, &cands, &pool, dishonest, true, rd) {
                prov.push((*h, b));
            }
        }
        let mut out = match prov.len() {
            0 if t.contested => StepOut::stop(Stop::Contested(ids)),
            0 => StepOut::stop(Stop::Pending(ids)),
            1 => counted(
                prov[0].0,
                How::Homeless {
                    basis: prov[0].1,
                    final_: false,
                },
            ),
            _ => StepOut::stop(Stop::Contested(ids)),
        };
        out.dishonest = t.dishonest;
        out.contested = t.contested || t.disputed;
        out
    }

    /// Count the receipts of the homes of `st` for the rotations at `n`
    /// ("Which rotation counts", steps 2 and 3; conflicting receipts).
    #[allow(clippy::too_many_arguments)]
    fn tally(
        &self,
        cx: &mut Cx,
        id: &Hash,
        n: u64,
        st: &ChainState,
        cands: &[Cand],
        pool: &[&Cand],
        eligible: &dyn Fn(&Hash) -> bool,
        dishonest: &[(Operator, u64)],
        rd: Reading,
    ) -> Tally {
        let eff = st.effective();
        let voters = match eff {
            Effective::Single(op) => vec![op],
            Effective::Threshold(_) => st.operators(),
        };
        // Receipt check 4 (F436.6 B): at a position contested by two
        // rotations revealing the same chain key, each is judged under the
        // audit requirement in effect before the position; a rotation alone
        // at its position under the one it declares or inherits.
        let contested_pos = pool.len() >= 2;
        let audit_for = |c: &Cand| if contested_pos { st.audit.clone() } else { c.state.audit.clone() };
        // Receipt check 5 (F436.6 A): the receipts that counted toward the
        // home rule at this position, the operators' later rotations left
        // aside, keep counting whatever those rotations keep or disown,
        // shown as disputed.
        let mut kept_counting: BTreeSet<Hash> = BTreeSet::new();
        {
            let mut pre: BTreeMap<Hash, u64> = BTreeMap::new();
            let mut by: BTreeMap<Hash, Vec<Hash>> = BTreeMap::new();
            for op in &voters {
                let Operator::Id(o) = op else { continue };
                if dishonest.iter().any(|(d, p)| d == op && *p < n) {
                    continue;
                }
                let mut sup: Vec<(Hash, Vec<Hash>)> = vec![];
                for c in cands {
                    let a = audit_for(c);
                    let rs: Vec<Hash> = self
                        .receipts(o, id, &c.id, n)
                        .filter(|r| matches!(self.judge_receipt_as(cx, r, a.as_ref(), rd, true), Judged::Support { .. }))
                        .map(|r| r.id)
                        .collect();
                    if !rs.is_empty() {
                        sup.push((c.id, rs));
                    }
                }
                if let [(c, rs)] = &sup[..] {
                    if eligible(c) {
                        *pre.entry(*c).or_default() += 1;
                        by.entry(*c).or_default().extend(rs.iter().copied());
                    }
                }
            }
            let need = match eff {
                Effective::Single(_) => 1,
                Effective::Threshold(k) => k,
            };
            if let Some((w, _)) = pre.iter().find(|(_, v)| **v >= need) {
                kept_counting.extend(by.remove(w).unwrap_or_default());
            }
        }
        let mut votes: BTreeMap<Hash, u64> = BTreeMap::new();
        let mut t = Tally {
            winner: None,
            dishonest: vec![],
            contested: false,
            disputed: false,
        };
        for op in voters {
            match op {
                Operator::Own => match pool.len() {
                    1 if eligible(&pool[0].id) => *votes.entry(pool[0].id).or_default() += 1,
                    0 | 1 => {}
                    _ => t.contested = true,
                },
                Operator::Id(o) => {
                    if dishonest.iter().any(|(d, p)| *d == op && *p < n) {
                        continue;
                    }
                    let mut sup: Vec<(Hash, bool)> = vec![];
                    for c in cands {
                        let mut best: Option<bool> = None;
                        let a = audit_for(c);
                        for r in self.receipts(&o, id, &c.id, n) {
                            match self.judge_receipt(cx, r, a.as_ref(), rd) {
                                Judged::Support { protected } => {
                                    best = Some(best.unwrap_or(false) || protected)
                                }
                                _ if kept_counting.contains(&r.id) => {
                                    t.disputed = true;
                                    best = Some(true);
                                }
                                Judged::Disputed => t.disputed = true,
                                Judged::No => {}
                            }
                        }
                        if let Some(p) = best {
                            sup.push((c.id, p));
                        }
                    }
                    // Rule 44 with receipt check 4 (F436.6 B): at a position
                    // contested by two rotations under the audit before it,
                    // one home's receipts of both are a conflict whether or
                    // not either is cosigned yet: contested, never pending.
                    if contested_pos && sup.is_empty() && cands.iter().filter(|c| self.receipts(&o, id, &c.id, n).next().is_some()).count() >= 2 {
                        t.contested = true;
                    }
                    if sup.len() >= 2 {
                        // A standing conflict: this home counts for nothing here.
                        t.contested = true;
                        if sup.iter().filter(|s| s.1).count() >= 2 {
                            t.dishonest.push(op);
                        }
                    } else if let [(c, _)] = sup[..] {
                        if eligible(&c) {
                            *votes.entry(c).or_default() += 1;
                        }
                    }
                }
            }
        }
        let need = match eff {
            Effective::Single(_) => 1,
            Effective::Threshold(k) => k,
        };
        t.winner = votes.iter().find(|(_, v)| **v >= need).map(|(c, _)| *c);
        // Rule 40: where homes disagree and none meets the rule, the
        // identity is contested until one does.
        if t.winner.is_none() && votes.len() >= 2 {
            t.contested = true;
        }
        t
    }

    fn receipts<'a>(
        &'a self,
        op: &'a Hash,
        id: &'a Hash,
        act: &'a Hash,
        n: u64,
    ) -> impl Iterator<Item = &'a Held> + 'a {
        self.by_type
            .get(&types::RECEIPT)
            .into_iter()
            .flatten()
            .map(|r| &self.acts[r])
            .filter(move |h| {
                h.signer() == Some(op)
                    && matches!(h.payload(), Some(Payload::Receipt(r))
                        if &r.identity == id && &r.act == act && r.position == n)
            })
    }

    /// Receipt checks 2, 4, 5 and 6 (check 1 is the caller's: the act named
    /// is a candidate; check 3 too: the operator is one of the homes).
    /// A receipt this verifier cannot judge, or one pending (its operator's
    /// chain not resolved this far), counts as `rd` takes it ([`Reading`]).
    fn judge_receipt(&self, cx: &mut Cx, r: &Held, audit: Option<&identity::Audit>, rd: Reading) -> Judged {
        self.judge_receipt_as(cx, r, audit, rd, false)
    }

    /// Receipt checks as [`Self::judge_receipt`]; with `ignore_later`, the
    /// operator's later rotations left aside (none judging the receipt, and
    /// none abandoned by an escape): whether the receipt would count toward
    /// the home rule but for them (receipt check 5, F436.6 A).
    fn judge_receipt_as(&self, cx: &mut Cx, r: &Held, audit: Option<&identity::Audit>, rd: Reading, ignore_later: bool) -> Judged {
        let op = *r.signer().unwrap();
        let res = self.resolve_cx(cx, &op);
        let bound = self.bound(&res, r).or_else(|| {
            if !ignore_later {
                return None;
            }
            // A receipt bound to a rotation of its operator that an escape
            // abandons: judged as if that rotation still counted.
            let b = r.act.outside.binding.as_ref()?;
            let p = self.escape_abandoned_at(&op, b)?;
            let Some(Payload::Rotation(rot)) = self.acts.get(b)?.payload() else { return None };
            rot.signing_key.as_ref().is_some_and(|key| key.made(&r.act.signature)).then_some(p)
        });
        let Some(k) = bound else {
            let st = self.status_cx(cx, r);
            return if matches!(st, Status::Unknown | Status::Pending) && self.takes(cx, st, rd) {
                Judged::Support { protected: false }
            } else {
                Judged::No
            };
        };
        // Closure ends the operator's role as a home for good (rule 8c): a
        // receipt signed with the key the closing rotation set, or a later
        // one, is no home's receipt.
        if closure_at(self, &res).is_some_and(|c| k >= c) {
            return Judged::No;
        }
        let cosigned = audit.is_some_and(|a| self.cosigned(cx, r, &op, &res, a, rd));
        if audit.is_some() && !cosigned {
            return Judged::No;
        }
        let judging = if ignore_later { None } else { self.judging(&res, k) };
        if let Some(j) = judging {
            match self.judge(cx, r, &res.links[j].act, &op) {
                Judgement::Kept => Judged::Support { protected: true },
                _ if cosigned => Judged::Support { protected: true },
                Judgement::Disputed => Judged::Disputed,
                // Q-I2: kept, or void, as yet unknown to this verifier.
                Judgement::MaybeKept if self.takes(cx, Status::Unknown, rd) => Judged::Support { protected: false },
                Judgement::Void | Judgement::Unknown | Judgement::MaybeKept | Judgement::Pending => Judged::No,
            }
        } else {
            Judged::Support {
                protected: cosigned,
            }
        }
    }

    /// Whether a receipt sits under a log summary of its home carrying at
    /// least the required cosignatures from the declared auditors (receipt
    /// check 4; "Log summaries and audits", 3).
    fn cosigned(
        &self,
        cx: &mut Cx,
        r: &Held,
        op: &Hash,
        op_res: &Resolution,
        a: &identity::Audit,
        rd: Reading,
    ) -> bool {
        let Some(Payload::Receipt(rc)) = r.payload() else {
            return false;
        };
        for sid in self.by_type.get(&types::LOG_SUMMARY).into_iter().flatten() {
            let s = &self.acts[sid];
            let Some(Payload::LogSummary(ls)) = s.payload() else {
                continue;
            };
            if s.signer() != Some(op)
                || rc.log_position >= ls.size
                || self.bound(op_res, s).is_none()
            {
                continue;
            }
            let Some(proof) = self.proofs.get(&(*sid, rc.log_position)) else {
                continue;
            };
            if !merkle::verify_inclusion(&r.id, rc.log_position, ls.size, &ls.root, proof) {
                continue;
            }
            let mut by: BTreeSet<Hash> = BTreeSet::new();
            for cid in self.by_type.get(&types::COSIGNATURE).into_iter().flatten() {
                let c = &self.acts[cid];
                let Some(auditor) = c.signer() else { continue };
                if c.payload().is_none()
                    || !a.auditors.contains(auditor)
                    || !c
                        .inside
                        .objects
                        .iter()
                        .flatten()
                        .any(|o| &o.predecessor == sid)
                {
                    continue;
                }
                // F297: a cosignature counts only while its signer's chain
                // keeps it valid ("Log summaries and audits", 3).
                let st = self.status_cx(cx, c);
                if self.takes(cx, st, rd) {
                    by.insert(*auditor);
                }
            }
            if by.len() as u64 >= a.threshold {
                return true;
            }
        }
        false
    }

    /// The position of the rotation that judges acts signed with the key
    /// set at position `k`: the first counting rotation after it. A chain
    /// signature changes no key and judges nothing (F132).
    fn judging(&self, res: &Resolution, k: usize) -> Option<usize> {
        (k + 1..res.links.len()).find(|j| matches!(self.acts[&res.links[*j].act].payload(), Some(Payload::Rotation(_))))
    }

    /// Whether a counting link is a chain signature, which binds no key.
    fn is_chain_signature(&self, res: &Resolution, k: usize) -> bool {
        matches!(self.acts[&res.links[k].act].payload(), Some(Payload::ChainSignature(_)))
    }

    /// Everyday check 2: the position of the counting identity-chain act
    /// that bound the act's key, if the binding counts and the key matches.
    /// A binding names the genesis or a rotation, the act that set the key,
    /// never a chain signature (F132).
    fn bound(&self, res: &Resolution, h: &Held) -> Option<usize> {
        if h.verdict != Verdict::Valid {
            return None;
        }
        let k = res.position_of(h.act.outside.binding.as_ref()?)?;
        if self.is_chain_signature(res, k) {
            return None;
        }
        // Everyday check 4: an identity with no signing key (a collective)
        // signs no everyday act.
        res.states[k]
            .signing_key
            .as_ref()
            .is_some_and(|key| key.made(&h.act.signature))
            .then_some(k)
    }

    /// Validity rules 15 to 17: how the rotation `rot` of `signer` judges an
    /// act signed with the key it replaces.
    fn judge(&self, cx: &mut Cx, x: &Held, rot: &Hash, signer: &Hash) -> Judgement {
        let Some(Payload::Rotation(r)) = self.acts[rot].payload() else {
            unreachable!("a counting rotation is held and valid")
        };
        // F88: an escape endorsement is never judged by the rotation it endorses.
        if x.inside.spec == self.identity_spec
            && x.inside.type_ == types::ESCAPE_ENDORSEMENT
            && names(&x.inside, signer, rot)
        {
            return Judgement::Kept;
        }
        let disowned = r.disowned.as_ref().is_some_and(|d| d.contains(&x.id));
        let kept = if disowned { Kept::No } else { self.in_kept_ancestry(x, r, signer) };
        match kept {
            Kept::Yes => Judgement::Kept,
            // F298: void needs every kept line rebuilt and the act on none
            // of them; disputed is void but relied on, so it waits too.
            Kept::CannotTell => Judgement::MaybeKept,
            Kept::No if self.recorded.contains(&x.id) => Judgement::Disputed,
            Kept::No => match self.acknowledged(cx, x) {
                Ack::Yes => Judgement::Disputed,
                // An acknowledgement whose status this verifier cannot
                // tell: whether the act is relied on cannot be told
                // either; unknown, never void (section 6, F298).
                Ack::Unknown => Judgement::Unknown,
                _ if self.keepers_unknown.contains(&x.id) => Judgement::Unknown,
                // Rule 34: the only acknowledgement that would rely on it
                // is pending (bound to a rotation that does not count
                // yet): the act is pending too, neither void nor disputed,
                // until that rotation counts or can no longer count.
                Ack::Pending => Judgement::Pending,
                Ack::No => Judgement::Void,
            },
        }
    }

    /// Whether another identity acknowledged this act, by an act of
    /// another signer that is valid (Envelopes, "Chains", rule 4: the
    /// acknowledgement counts only alongside the act it names, which the
    /// verifier holds, since it is judging it). Only an Identity, Money or
    /// Agreements act acknowledges (F110), an Identity act only if its own
    /// shape holds (a witness act): [`Self::status_cx`] judges all of it.
    /// An acknowledgement counts only while its signer's chain keeps it
    /// valid: one its signer's rotation voided keeps nothing disputed,
    /// acknowledged or not (Identity draft 13, F297). `None` where none
    /// is valid and one's status this verifier cannot tell ("A verifier
    /// that cannot tell answers unknown"); `Pending` where none is valid or
    /// unknown and one is pending (rule 34).
    fn acknowledged(&self, cx: &mut Cx, x: &Held) -> Ack {
        let (mut unknown, mut pending) = (false, false);
        for a in self.acked_by.get(&x.id).into_iter().flatten() {
            let y = &self.acts[a];
            let Some(s) = y.signer() else { continue };
            if Some(s) == x.signer() {
                continue;
            }
            match self.status_cx(cx, y) {
                Status::Valid => return Ack::Yes,
                Status::Unknown => unknown = true,
                Status::Pending => pending = true,
                _ => {}
            }
        }
        if unknown {
            Ack::Unknown
        } else if pending {
            Ack::Pending
        } else {
            Ack::No
        }
    }

    /// Whether an act lies in a rotation's kept ancestry: a kept tip or an
    /// earlier act of its line, proved by the tip's running summary from
    /// the act ids the verifier holds (rotation check 7: a tip whose line,
    /// held, does not fit keeps nothing, itself included; a tip whose line
    /// is not held is kept by its name, what lies below it unknown).
    /// `CannotTell` where a line it could lie on cannot be rebuilt (F298).
    fn in_kept_ancestry(&self, x: &Held, r: &Rotation, signer: &Hash) -> Kept {
        let Some(p) = x.inside.position else {
            return Kept::No;
        };
        let mut tell = true;
        for t in &r.kept {
            if t.act == x.id && !matches!(self.line(signer, t), Line::Mismatch) {
                return Kept::Yes;
            }
            if p >= 1 && p < t.position {
                match self.line(signer, t) {
                    Line::Rebuilt(ids) if ids[p as usize - 1] == x.id => return Kept::Yes,
                    Line::Rebuilt(_) | Line::Mismatch => {}
                    Line::Missing => tell = false,
                }
            }
        }
        if tell {
            Kept::No
        } else {
            Kept::CannotTell
        }
    }

    /// The act ids of the line ending in a kept tip, in order, if the
    /// verifier can rebuild it: from the tip itself if held, or from the act
    /// before it (so a private tip needs no opening). The running summary
    /// it carries must match. Where the tip is not held and no act before
    /// it rebuilds the line, it cannot be told which act is the tip's
    /// predecessor: `Missing`.
    fn line(&self, signer: &Hash, t: &identity::KeptTip) -> Line {
        let back = |start: &Held, extra: Option<Hash>| -> Line {
            let mut ids = vec![];
            let mut cur = start;
            loop {
                ids.push(cur.id);
                if ids.len() as u64 > t.position {
                    return Line::Mismatch;
                }
                match cur.inside.prev.as_deref() {
                    Some([]) => break,
                    Some([p]) => match self.acts.get(p) {
                        None => return Line::Missing,
                        Some(n) if n.signer() != Some(signer) => return Line::Mismatch,
                        Some(n) => cur = n,
                    },
                    _ => return Line::Mismatch,
                }
            }
            ids.reverse();
            ids.extend(extra);
            if ids.len() as u64 == t.position && mmr::summary(&ids) == t.summary {
                Line::Rebuilt(ids)
            } else {
                Line::Mismatch
            }
        };
        if let Some(tip) = self.acts.get(&t.act) {
            return back(tip, None);
        }
        if t.position == 1 {
            return if mmr::summary(&[t.act]) == t.summary {
                Line::Rebuilt(vec![t.act])
            } else {
                Line::Mismatch
            };
        }
        self.by_signer
            .get(signer)
            .into_iter()
            .flatten()
            .find_map(|a| {
                let y = &self.acts[a];
                match (y.inside.position == Some(t.position - 1)).then(|| back(y, Some(t.act))) {
                    Some(Line::Rebuilt(ids)) => Some(Line::Rebuilt(ids)),
                    _ => None,
                }
            })
            .unwrap_or(Line::Missing)
    }

    // ------------------------------------------------------------ homeless

    /// The valid escape endorsements of a homeless rotation: signed by the
    /// owner with the key bound by the act just before it.
    fn endorsements<'a>(
        &'a self,
        id: &'a Hash,
        prev: &'a Hash,
        ps: &'a ChainState,
        h: &'a Hash,
    ) -> impl Iterator<Item = &'a Endorsement> + 'a {
        self.by_type
            .get(&types::ESCAPE_ENDORSEMENT)
            .into_iter()
            .flatten()
            .filter_map(move |e| {
                let x = &self.acts[e];
                match x.payload() {
                    Some(Payload::Endorsement(en))
                        if x.signer() == Some(id)
                            && x.act.outside.binding.as_ref() == Some(&self.key_set_by(prev))
                            && ps.signing_key.as_ref().is_some_and(|k| k.made(&x.act.signature))
                            && names(&x.inside, id, h) =>
                    {
                        Some(en)
                    }
                    _ => None,
                }
            })
    }

    /// The identity-chain act an escape endorsement is bound to: the act
    /// just before the homeless rotation, or, where that act is a chain
    /// signature (which sets no key), the act that set the key in effect
    /// (F132; "The escape endorsement").
    fn key_set_by(&self, prev: &Hash) -> Hash {
        let mut cur = *prev;
        while let Some(Payload::ChainSignature(c)) = self.acts.get(&cur).and_then(|h| h.payload()) {
            cur = c.prev;
        }
        cur
    }

    /// Whether an operator closed its homes by a counting rotation.
    /// Whether evidence of status `st` counts as `rd` reads it: valid
    /// always; unknown and pending as taken ([`Reading`]); anything else
    /// never (voided by its signer's rotation, it decides nothing). Notes
    /// the unknown and pending it meets, so that the position is read the
    /// other way too.
    fn takes(&self, cx: &mut Cx, st: Status, rd: Reading) -> bool {
        match st {
            Status::Valid => true,
            Status::Unknown => {
                cx.seen.unknown = true;
                rd.unknown
            }
            Status::Pending => {
                cx.seen.pending = true;
                rd.pending
            }
            _ => false,
        }
    }

    fn closed(&self, cx: &mut Cx, op: &Hash) -> bool {
        closure_at(self, &self.resolve_cx(cx, op)).is_some()
    }

    /// Identity rule 49: a person's homeless rotation, at the position next
    /// to the chain's end, that a single valid objection from a live home
    /// of the old set names, is void. A collective's, or one an escape
    /// endorsement carries, is not (section 11). The objection.
    fn objection_voids(&self, cx: &mut Cx, id: &Hash, res: &Resolution, x: &Held) -> Option<Hash> {
        let Some(Payload::Rotation(r)) = x.payload() else { return None };
        if !r.homeless || r.position == 0 || res.links.len() as u64 != r.position {
            return None;
        }
        let k = r.position as usize - 1;
        let (prev, ps) = (res.links[k].act, &res.states[k]);
        if r.prev != prev || ps.signing_key.is_none() || self.endorsements(id, &prev, ps, &x.id).next().is_some() {
            return None;
        }
        let old = ps.operators();
        for oid in self.by_type.get(&types::OBJECTION).into_iter().flatten() {
            let o = &self.acts[oid];
            let (Some(Payload::Objection(ob)), Some(s)) = (o.payload(), o.signer()) else {
                continue;
            };
            if &ob.identity != id || !names(&o.inside, id, &x.id) || !old.contains(&Operator::Id(*s)) {
                continue;
            }
            if res.dishonest.iter().any(|(d, p)| *d == Operator::Id(*s) && *p < r.position) || self.closed(cx, s) {
                continue;
            }
            if self.status_cx(cx, o) == Status::Valid {
                return Some(*oid);
            }
        }
        None
    }

    /// Whether a rotation or chain signature is built on a homeless rotation
    /// a valid objection voids: void with it ("Which rotation counts": "and
    /// with it every rotation built on it"), never invalid. The objection.
    fn built_on_voided(&self, cx: &mut Cx, id: &Hash, res: &Resolution, x: &Held) -> Option<Hash> {
        let prev_of = |h: &Held| match h.payload() {
            Some(Payload::Rotation(r)) => Some(r.prev),
            Some(Payload::ChainSignature(c)) => Some(c.prev),
            _ => None,
        };
        let mut cur = x;
        for _ in 0..4096 {
            let p = prev_of(cur)?;
            if res.position_of(&p).is_some() {
                return None;
            }
            let h = self.acts.get(&p)?;
            if let Some(objection) = self.objection_voids(cx, id, res, h) {
                return Some(objection);
            }
            cur = h;
        }
        None
    }

    /// Homeless procedure steps 1, 3 (if `objections`), 4 and 5, and escape.
    #[allow(clippy::too_many_arguments)]
    fn homeless_basis(
        &self,
        cx: &mut Cx,
        id: &Hash,
        n: u64,
        prev: &Hash,
        ps: &ChainState,
        h: &Cand,
        cands: &[Cand],
        pool: &[&Cand],
        dishonest: &[(Operator, u64)],
        objections: bool,
        rd: Reading,
    ) -> Hb {
        // Step 5: receipts from the new homes meet the new rule, under the
        // audit requirement it declares or inherits (F60, F86).
        let t = self.tally(cx, id, n, &h.state, cands, pool, &|c| *c == h.id, dishonest, rd);
        if t.winner != Some(h.id) {
            return Hb::No;
        }
        // A collective's homeless rotation, signed by its chain key, is its
        // own escape endorsement (section 11): steps 3 and 4 do not apply.
        if ps.signing_key.is_none() || self.endorsements(id, prev, ps, &h.id).next().is_some() {
            return Hb::Counts(Basis::Escape);
        }
        let old = ps.operators();
        // Step 3: no valid objection from a home of the old set. An
        // objection counts only while its signer's chain keeps it valid: one
        // its signer's rotation voided is shown as a dispute and voids
        // nothing, acknowledged or not (Identity draft 13, F297; the
        // objection checks, 1). One whose status this verifier cannot tell,
        // or one pending, counts as `rd` takes it (F298; [`Reading`]).
        if objections {
            for oid in self.by_type.get(&types::OBJECTION).into_iter().flatten() {
                let o = &self.acts[oid];
                let (Some(Payload::Objection(ob)), Some(s)) = (o.payload(), o.signer()) else {
                    continue;
                };
                if &ob.identity != id
                    || !names(&o.inside, id, &h.id)
                    || !old.contains(&Operator::Id(*s))
                {
                    continue;
                }
                if dishonest
                    .iter()
                    .any(|(d, p)| *d == Operator::Id(*s) && *p < n)
                    || self.closed(cx, s)
                {
                    continue;
                }
                let st = self.status_cx(cx, o);
                if self.takes(cx, st, rd) {
                    return Hb::No;
                }
            }
        }
        // Step 4: enough old homes are gone.
        let mut strong = 0u64;
        let mut weak = 0u64;
        let mut gone_ops: Vec<(Operator, bool)> = vec![];
        for op in &old {
            let Operator::Id(o) = op else { continue };
            let g = if self.closed(cx, o) {
                Some(true)
            } else if let Some(a) = &ps.audit {
                let mut by = BTreeSet::new();
                for aid in self.by_type.get(&types::ABSENCE).into_iter().flatten() {
                    let x = &self.acts[aid];
                    let (Some(Payload::Absence(ab)), Some(s)) = (x.payload(), x.signer()) else {
                        continue;
                    };
                    // F297: only while its signer's chain keeps it valid.
                    if &ab.operator == o && a.auditors.contains(s) && names(&x.inside, id, &h.id) {
                        let st = self.status_cx(cx, x);
                        if self.takes(cx, st, rd) {
                            by.insert(*s);
                        }
                    }
                }
                (by.len() as u64 >= a.threshold).then_some(true)
            } else {
                self.unreachable.contains(o).then_some(false)
            };
            if let Some(strong_) = g {
                gone_ops.push((*op, strong_));
                weak += 1;
                if strong_ {
                    strong += 1;
                }
            }
        }
        let met = |count: u64, only_strong: bool| match ps.effective() {
            Effective::Single(op) => gone_ops
                .iter()
                .any(|(g, s)| *g == op && (*s || !only_strong)),
            Effective::Threshold(k) => count > old.len() as u64 - k,
        };
        if met(strong, true) {
            Hb::Counts(Basis::Gone)
        } else if met(weak, false) {
            Hb::Counts(Basis::OwnAttempt)
        } else {
            Hb::No
        }
    }

    // ------------------------------------------------------------ status

    /// Whether an identity-chain act of `res`'s identity that does not
    /// count sits beyond what this verifier can resolve: at a position not
    /// yet decided, built on an act it does not hold (F298: unknown, never
    /// invalid). A rotation or chain signature at a decided position, or
    /// built on a held act that does not count, is not. The act not held.
    fn beyond(&self, res: &Resolution, b: &Held) -> Option<Hash> {
        let mut cur = b;
        loop {
            let (position, prev) = match cur.payload() {
                Some(Payload::Rotation(r)) => (r.position, r.prev),
                Some(Payload::ChainSignature(c)) => (c.position, c.prev),
                _ => return None,
            };
            if cur.signer() != Some(&res.identity) || (position as usize) < res.links.len() || res.position_of(&prev).is_some() {
                return None;
            }
            match self.acts.get(&prev) {
                None => return Some(prev),
                Some(p) => cur = p,
            }
        }
    }

    /// Everyday check 2 and rule 28: whether `b`, a rotation or chain
    /// signature of `res`'s identity past its counting links, is built on
    /// one this verifier waits on (pending or contested, rule 42), each act
    /// between passing the rotation checks on the state the one before it
    /// would leave. Such a rotation does not count yet, so it, and every act
    /// bound to it, is pending, never invalid: it may count once the
    /// receipts it waits on arrive. A homeless rotation a valid objection
    /// voids is waited on by nothing: rotations built on it are left as
    /// they were (rule 55: void with it). The act waited on.
    fn on_waiting(&self, cx: &mut Cx, res: &Resolution, b: &Held) -> Option<Hash> {
        let n = res.links.len();
        if n == 0 || res.waiting().is_empty() {
            return None;
        }
        // Back from `b` to an act the resolution waits on.
        let mut path = vec![b.id];
        let mut cur = b;
        let waited_on = loop {
            let prev = match cur.payload() {
                Some(Payload::Rotation(r)) => r.prev,
                Some(Payload::ChainSignature(c)) => c.prev,
                _ => return None,
            };
            if cur.signer() != Some(&res.identity) || res.position_of(&prev).is_some() || path.len() > self.acts.len() {
                return None;
            }
            let p = self.acts.get(&prev)?;
            path.push(prev);
            if res.waiting().contains(&prev) {
                if self.objected(cx, res, p) {
                    return None;
                }
                break prev;
            }
            cur = p;
        };
        // Forward again: each act a candidate on the state the one before
        // it would leave, at the next position.
        let mut prev = res.links[n - 1].act;
        let mut state = res.states[n - 1].clone();
        for (i, id) in path.iter().rev().enumerate() {
            let c = self.candidates(&res.identity, (n + i) as u64, &prev, &state).into_iter().find(|c| &c.id == id)?;
            prev = c.id;
            state = c.state;
        }
        Some(waited_on)
    }

    /// Whether a homeless rotation `h` waited on at `res`'s next position
    /// is voided by a valid objection from a home of the old set (rule 49,
    /// step 3), as [`Self::homeless_basis`] reads one.
    fn objected(&self, cx: &mut Cx, res: &Resolution, h: &Held) -> bool {
        let n = res.links.len();
        if !matches!(h.payload(), Some(Payload::Rotation(r)) if r.homeless) || n == 0 {
            return false;
        }
        let id = res.identity;
        let old = res.states[n - 1].operators();
        for oid in self.by_type.get(&types::OBJECTION).into_iter().flatten() {
            let o = &self.acts[oid];
            let (Some(Payload::Objection(ob)), Some(s)) = (o.payload(), o.signer()) else {
                continue;
            };
            if ob.identity != id || !names(&o.inside, &id, &h.id) || !old.contains(&Operator::Id(*s)) {
                continue;
            }
            if res.dishonest.iter().any(|(d, p)| *d == Operator::Id(*s) && (*p as usize) < n) || self.closed(cx, s) {
                continue;
            }
            if self.status_cx(cx, o) == Status::Valid {
                return true;
            }
        }
        false
    }

    /// Text rule 14: whether a text act's one object is one of the two
    /// pointers allowed. First, an act signed with a grant key (a scoped
    /// key, Identity rule 8) names `[grantor, grant]`: its signer as chain
    /// and the grant its binding names, which Agreements judge. Second, a
    /// text signed for a collective by a member or grantee with their own
    /// key names `[collective, decision]`: a collective (an identity whose
    /// genesis declares a founding agreement) and a decision of its: a link
    /// of its identity chain, or a record or grant for it (Agreements rule
    /// 58). `Some(true)` for any act this does not concern; `None`
    /// (unknown) where the chain or the act named is not held, or
    /// Agreements' hash is not known here.
    fn text_pointer(&self, cx: &mut Cx, x: &Held) -> Option<bool> {
        let Some((_, text)) = self.never_ack_specs else { return Some(true) };
        if x.inside.spec != text || x.inside.objects.is_none() {
            return Some(true);
        }
        let (Some(o), Some(signer)) = (x.inside.objects.iter().flatten().next(), x.signer()) else {
            return Some(false);
        };
        let (_, agreements) = self.ack_specs?;
        if &o.chain == signer {
            // The first case: signed with a grant key, naming the grant its
            // binding names; the binding no link of the signer's chain.
            let res = self.resolve_cx(cx, signer);
            if res.links.is_empty() {
                return None;
            }
            let b = x.act.outside.binding?;
            return Some(res.position_of(&b).is_none() && o.predecessor == b);
        }
        // The chain named must be an identity's: an act held that is no
        // genesis names no identity, and is no collective.
        if self.acts.get(&o.chain).is_some_and(|c| !matches!(c.payload(), Some(Payload::Genesis(_)))) {
            return Some(false);
        }
        let res = self.resolve_cx(cx, &o.chain);
        if res.links.is_empty() {
            return None;
        }
        let collective = res
            .states
            .first()
            .is_some_and(|s| s.declarations.iter().any(|d| d.spec == agreements && d.kind == crate::agreements::kinds::FOUNDING_AGREEMENT && d.value.is_some()));
        if !collective {
            return Some(false);
        }
        if res.position_of(&o.predecessor).is_some() {
            return Some(true);
        }
        let p = self.acts.get(&o.predecessor)?;
        // One of its records or grants: an act for the collective, naming
        // it as chain, that is not invalid.
        let decision = p.inside.spec == agreements && (p.inside.type_ == crate::agreements::types::RECORD || p.inside.type_ == crate::agreements::types::GRANT);
        Some(decision && p.signer() != Some(&o.chain) && p.inside.objects.iter().flatten().any(|q| q.chain == o.chain) && self.status_cx(cx, p) != Status::Invalid)
    }

    /// [`Verifier::status`], within a resolution in progress.
    fn status_cx(&self, cx: &mut Cx, x: &Held) -> Status {
        let money = self.money_answers(x).unwrap_or_default();
        let says = |w: fn(&Word) -> bool| money.iter().any(|a| w(&a.word));
        if says(|w| matches!(w, Word::NotAnActOfThatLayer(_) | Word::Invalid(_))) {
            return Status::Invalid;
        }
        match self.standing(cx, x) {
            Status::Valid | Status::Disputed if says(|w| matches!(w, Word::NotValid(_))) => Status::NotValid,
            Status::Valid | Status::Disputed if says(|w| matches!(w, Word::Unchecked { .. })) => Status::Unknown,
            s => s,
        }
    }

    /// The standing of a held act by every check but Money's.
    fn standing(&self, cx: &mut Cx, x: &Held) -> Status {
        // Invalid beats unknown (Envelopes draft 10, rule 30; Fable's T3):
        // every rule this verifier can apply to the act alone is applied
        // before anything it cannot read makes the act unknown.
        if x.verdict == Verdict::Invalid || self.acks_allowed(&x.inside) == Some(false) {
            return Status::Invalid;
        }
        // F295: outside its type's format, or of a type its MIR does not
        // define (Identity, Envelopes, Text, and the older drafts' Money and
        // Agreements, where known).
        if matches!(x.format, Some(Err(_))) || matches!(x.identity, Some(Err(_))) {
            return Status::Invalid;
        }
        if !x.is_chain_act() {
            // Everyday check 1; Envelopes draft 10, rule 13: an everyday act
            // carries `prev`, with at most one entry, a shape rule judged act
            // by act (Fable's E1; F328, Q1). Position and summary are not
            // judged here: only when a line is rebuilt (F292).
            if x.signer().is_none() || x.act.outside.binding.is_none() {
                return Status::Invalid;
            }
            if x.inside.prev.as_ref().is_none_or(|p| p.len() > 1) {
                return Status::Invalid;
            }
        }
        // Text rule 14 (F334): a text act's one object is a collective's
        // pointer to a decision of its own; invalid where its signer is no
        // collective, or the act it names is no decision of that collective;
        // unknown while either cannot be read.
        let text_pointer = match self.text_pointer(cx, x) {
            Some(false) => return Status::Invalid,
            Some(true) => false,
            None => true,
        };
        // The older Money's rule 18: a later version of a price tag continues
        // the one its field 3 names, by the same signer, pricing the same
        // bake or publication, its chain the first version; unknown while
        // those are not held.
        let tag_unheld = match self.tag_continues(x) {
            Some(false) => return Status::Invalid,
            Some(true) => false,
            None => true,
        };
        if x.verdict == Verdict::Unknown || self.acks_allowed(&x.inside).is_none() || text_pointer || tag_unheld {
            return Status::Unknown;
        }
        self.place(cx, x).status
    }

    /// What Identity finds of a held act: whether it counts in its identity's
    /// chain, or, of an everyday act, what its binding and the rotations after
    /// it make of it. The last part of [`Self::standing`], where every check
    /// before it passes; [`Verifier::record`] asks it apart from them. Each way
    /// out is the standing as it always was, with the text's rule that says it
    /// and the act it names.
    fn place(&self, cx: &mut Cx, x: &Held) -> Found {
        if x.is_chain_act() {
            let who = x.signer().copied().unwrap_or(x.id);
            let res = self.resolve_cx(cx, &who);
            if res.position_of(&x.id).is_some() {
                return Found::valid();
            }
            if let Some(objection) = self.objection_voids(cx, &who, &res, x).or_else(|| self.built_on_voided(cx, &who, &res, x)) {
                let why = "an objection by a live home of the old list stands against it, or against a homeless rotation it is built on";
                return Found::new(Status::Void, "rule 45", why).naming(objection);
            }
            let waits = res.waiting().contains(&x.id).then_some(x.id);
            if let Some(rotation) = waits.or_else(|| self.on_waiting(cx, &res, x)) {
                return Found::waits("rule 9", rotation);
            }
            if let Some(counts) = self.lost_at(&res, &who, x) {
                return Found::new(Status::NotCounting, "rule 30", "another rotation counts at its position").naming(counts);
            }
            if matches!(res.stop, Stop::CannotTell(ref c) if c.contains(&x.id)) {
                return Found::cannot_tell(x.id);
            }
            // F298: a chain this verifier cannot resolve this far.
            if let Some(lacking) = res.lacks_genesis() {
                return Found::new(Status::Unknown, "rule 11", "the genesis its identity begins with cannot be read").lacking(lacking);
            }
            if let Some(missing) = self.beyond(&res, x) {
                return Found::new(Status::Unknown, "rule 11", "it is built on a chain act not held").lacking(Lacking::Act(missing));
            }
            let rule = if x.inside.type_ == types::GENESIS { "rule 1" } else { "rule 8" };
            return Found::new(Status::Invalid, rule, "it fails the checks of its place in the identity chain");
        }
        let (Some(signer), Some(binding)) = (x.signer(), x.act.outside.binding.as_ref()) else {
            return Found::new(Status::Invalid, "rule 7", "an everyday act names its signer and its binding");
        };
        let res = self.resolve_cx(cx, signer);
        if let Some(lacking) = res.lacks_genesis() {
            // F298: the signer's genesis is not held, or is signed under a
            // scheme this client lacks: a chain it cannot resolve.
            return Found::new(Status::Unknown, "rule 11", "the genesis its signer's chain begins with cannot be read").lacking(lacking);
        }
        let wrong_key = || Found::new(Status::Invalid, "rule 7", "its signature is not by the signing key its binding set");
        let Some(k) = res.position_of(binding) else {
            if matches!(res.stop, Stop::CannotTell(ref c) if c.contains(binding)) {
                return Found::cannot_tell(*binding);
            }
            // F436.1 (Identity, everyday check 2): an act bound to a rotation
            // an escape abandons is judged as rule 34 judges an act outside a
            // kept ancestry: void, or, relied on, valid and shown as disputed;
            // never silently invalid.
            if let Some(Payload::Rotation(r)) = self.acts.get(binding).and_then(|b| b.payload()) {
                if let Some(n) = self.escape_abandoned_at(signer, binding) {
                    if !r.signing_key.as_ref().is_some_and(|key| key.made(&x.act.signature)) {
                        return wrong_key();
                    }
                    let escape = self.resolve(signer).links[n].act;
                    let left_out = |status| Found::left_out(status, escape);
                    if self.recorded.contains(&x.id) {
                        return left_out(Status::Disputed);
                    }
                    return match self.acknowledged(cx, x) {
                        Ack::Yes => left_out(Status::Disputed),
                        Ack::Unknown => left_out(Status::Unknown),
                        _ if self.keepers_unknown.contains(&x.id) => left_out(Status::Unknown),
                        Ack::Pending => left_out(Status::Pending),
                        Ack::No => left_out(Status::Void),
                    };
                }
            }
            let waits = res.waiting().contains(binding).then_some(*binding);
            if let Some(rotation) = waits.or_else(|| self.acts.get(binding).and_then(|b| self.on_waiting(cx, &res, b))) {
                return Found::waits("rule 7", rotation);
            }
            // F128: a scoped key, installed by an act of a higher MIR. A
            // scoped key never signs an Identity act (rule 1a): a private
            // link act signed by one is invalid (F168, B4). F298: a binding
            // this verifier has not held, or a rotation beyond what it can
            // resolve, is unknown, never invalid.
            let Some(b) = self.acts.get(binding) else {
                return Found::new(Status::Unknown, "rule 7", "the chain act its binding names is not held").lacking(Lacking::Act(*binding));
            };
            let why = "its binding names no chain act of its signer's that counts: the older draft's `Invalid`, where the text answers not valid of a rotation that can no longer count";
            let unbound = Found::new(Status::Invalid, "rule 7", why).naming(*binding);
            if b.inside.spec != self.identity_spec && x.inside.spec == self.identity_spec && !x.act.outside.is_public() {
                return unbound;
            }
            if b.inside.spec != self.identity_spec && b.id != x.id {
                return Found::scoped(*binding, b.inside.spec);
            }
            return match self.beyond(&res, b) {
                Some(missing) => Found::new(Status::Unknown, "rule 7", "its binding names a chain act built on one not held").lacking(Lacking::Act(missing)),
                None => unbound,
            };
        };
        if self.is_chain_signature(&res, k) || !res.states[k].signing_key.as_ref().is_some_and(|key| key.made(&x.act.signature)) {
            return wrong_key();
        }
        // The rotation is judged first (F168, B5): an act it voids is void
        // whether or not anything was fetched.
        let judged = match self.judging(&res, k) {
            Some(j) => {
                let rotation = res.links[j].act;
                match self.judge(cx, x, &rotation, signer) {
                    Judgement::Kept => Found::valid(),
                    Judgement::Disputed => Found::left_out(Status::Disputed, rotation),
                    Judgement::Void => return Found::left_out(Status::Void, rotation),
                    Judgement::Unknown => return Found::left_out(Status::Unknown, rotation),
                    Judgement::MaybeKept => return Found::maybe_kept(rotation),
                    Judgement::Pending => return Found::left_out(Status::Pending, rotation),
                }
            }
            None => Found::not_yet_judged(res.links[res.links.len() - 1].act),
        };
        // F152, F159: a private link act counts only if this verifier found
        // its sealed form at a home its signer's chain names at the act's
        // binding (a later move of homes does not void it). Found nowhere
        // there, it is unknown, never invalid.
        if x.inside.spec == self.identity_spec && !x.act.outside.is_public() {
            let homes = res.states[k].homes.iter().map(|h| h.operator.unwrap_or(*signer));
            if !homes.clone().any(|home| self.found.contains(&(x.id, home))) {
                let why = "its sealed form was not found at the homes its signer's chain names at its binding";
                return homes.fold(Found::new(Status::Unknown, "rule 56", why), |f, home| f.lacking(Lacking::Relay(home)));
            }
        }
        judged
    }
}
