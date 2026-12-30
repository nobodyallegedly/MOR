//! The rules of Money that an act's own bytes, its outside and the Text act
//! its route names decide (the MIR, Money, §3 and §4; the frame, §4, `text`),
//! and no other act.
//!
//! | act | what the text asks | answer |
//! | --- | --- | --- |
//! | payee pointer | type 0: it is a public act | invalid where private |
//! | payee pointer | type 0: `previous` written from version 2, and only then; no version 0 | invalid |
//! | payee pointer | rule 1, its first sentence: `payee` is the signer, or the root `for` names | invalid, and no act of the payee's line |
//! | invoice | rule 7: the same | invalid |
//! | payee pointer, invoice | rule 4: where `for` is written, `payee` is the root it names | invalid |
//! | payee pointer, invoice | rule 4, and rule 7 of an invoice: made for the agreement `payee` names | shown, naming it: whether the act counts in its name is Agreements' answer |
//! | payee pointer, invoice, receipt | the route to a text (§3; the frame, §4) | not valid where it reaches no Text act; unchecked where an act on it is not held, not opened, or not followed here |
//!
//! **Each answer apart.** [`check`] gives one answer for each rule that has
//! one to give, with the rule it is given under and the act it names, and
//! never folds two into one verdict. The words are the frame's (§5); a rail
//! Module's four words are the Module's, and none is given here.
//!
//! **Never "valid".** An empty list says that these rules find nothing
//! against the act, and no more. Valid is every check of every layer (the
//! frame, §5).
//!
//! **What waits, and is no decision.** No rule here reads a payee pointer, a
//! chain act, an invoice, a receipt or an act of Agreements other than the
//! act under check, nor a rail Module's answer. Those answers wait for the
//! held-acts contract of the first session after the merge: the checker
//! reports each part's answers on one act apart, never folded
//! (`docs/state-of-mor.md`). So the route is not followed past `serves` or
//! `answers`; whether the act `for` names begins an agreement is not asked,
//! and an act made for anything else is shown like one made for an agreement
//! (the frame, §4); what `serves` names is not shown (rule 8); and nothing is
//! answered of `for` on a receipt or an invoice end (rules 4, 11 and 14), nor
//! of an invoice end beyond its format, its route through the invoice it
//! closes included.

use super::{read_act, NotMoney, PayeePointer, Payload};
use crate::act::{Inside, Outside};
use crate::hash::Hash;
use crate::text;

/// The words of the frame's list (the frame, §5) that these rules give. "Not
/// a Money act" is the format's: [`NotMoney`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// The act's own bytes show that it cannot count as what it claims to be.
    Invalid,
    /// The act is held fully and fails a check the core makes.
    NotValid,
    /// The verifier lacks something it would need to answer: never a yes and
    /// never a no.
    Unchecked,
    /// The act names it, and no more; the verdict is left to the layer that
    /// holds the rule.
    Shown,
}

impl Word {
    pub fn as_str(self) -> &'static str {
        match self {
            Word::Invalid => "invalid",
            Word::NotValid => "not valid",
            Word::Unchecked => "unchecked",
            Word::Shown => "shown",
        }
    }
}

/// One answer on one act, with its ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    pub word: Word,
    /// The rule it is given under.
    pub rule: &'static str,
    /// The act it names: the agreement the act is made for, or the act its
    /// route to a text ends at.
    pub names: Option<Hash>,
    /// The ground in plain words, for a person.
    pub why: &'static str,
}

/// The fingerprints these rules read by; both are fixed at the freeze.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parts {
    /// `MONEY`.
    pub money: Hash,
    /// Text's: an act is a Text act only under it.
    pub text: Hash,
}

/// How a verifier holds an act (the frame, §3, Held, or not held).
#[derive(Clone, Copy, Debug)]
pub enum Holds<'a> {
    /// Not held.
    No,
    /// Held in part: a private act, and not its key.
    Unopened,
    /// Held fully.
    Opened(&'a Inside),
}

/// Every answer these rules give on one act. `None` where the act does not
/// name Money; `Err` where it is not a Money act, and no rule is asked of it.
/// `holds` is asked of one act alone, the first on the route to a text: the
/// act `text` names, or, where there is no `text`, the one `serves` or
/// `answers` names, whose content nothing here reads.
pub fn check<'a>(
    parts: &Parts,
    outside: &Outside,
    inside: &Inside,
    holds: impl FnOnce(&Hash) -> Holds<'a>,
) -> Option<Result<Vec<Answer>, NotMoney>> {
    let payload = match read_act(&parts.money, inside)? {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    let for_ = inside.for_.as_ref();
    // `payee` is the signer, or the root `for` names (rules 1 and 7).
    let by_payee = |payee: &Hash| outside.signer.as_ref() == Some(payee) || for_ == Some(payee);
    let mut out = vec![];
    match &payload {
        Payload::PayeePointer(p) => {
            if !outside.is_public() {
                out.push(invalid("type 0", "a payee pointer is a public act"));
            }
            out.extend(version(p));
            if !by_payee(&p.payee) {
                out.push(invalid(
                    "rule 1",
                    "its signer is neither its payee nor acting for a payee agreement: it is no \
                     act of the payee's line",
                ));
            }
            out.extend(made_for(&p.payee, for_, "rule 4"));
            out.extend(route(&parts.text, Some(p.text), None, holds));
        }
        Payload::Invoice(p) => {
            if !by_payee(&p.payee) {
                out.push(invalid(
                    "rule 7",
                    "its signer is neither its payee nor acting for a payee agreement",
                ));
            }
            out.extend(made_for(&p.payee, for_, "rules 4 and 7"));
            out.extend(route(&parts.text, p.text, p.serves, holds));
        }
        Payload::Receipt(p) => out.extend(route(&parts.text, p.text, p.answers, holds)),
        Payload::InvoiceEnd(_) => {}
    }
    Some(Ok(out))
}

fn invalid(rule: &'static str, why: &'static str) -> Answer {
    Answer {
        word: Word::Invalid,
        rule,
        names: None,
        why,
    }
}

/// Type 0: "Version 0, version 1 with `previous` written, or a later version
/// without it, is invalid."
fn version(p: &PayeePointer) -> Option<Answer> {
    let why = match (p.version, p.previous) {
        (0, _) => "version 0: the first is version 1",
        (1, Some(_)) => "version 1 with `previous` written",
        (2.., None) => "a later version without `previous`",
        _ => return None,
    };
    Some(invalid("type 0", why))
}

/// Rule 4, of an act that names its payee: made for the agreement `payee`
/// names, shown (under `shown_by`); made for another, invalid.
fn made_for(payee: &Hash, for_: Option<&Hash>, shown_by: &'static str) -> Option<Answer> {
    let root = for_?;
    Some(if root == payee {
        Answer {
            word: Word::Shown,
            rule: shown_by,
            names: Some(*root),
            why: "made for an agreement: whether it counts in its name is Agreements' answer",
        }
    } else {
        invalid("rule 4", "its `payee` is not the root its `for` names")
    })
}

/// The route to a text (§3): by `text` where the act carries it, and
/// otherwise through the act its `serves` or its `answers` names. `None`
/// where it reaches a Text act.
fn route<'a>(
    text_part: &Hash,
    text: Option<Hash>,
    through: Option<Hash>,
    holds: impl FnOnce(&Hash) -> Holds<'a>,
) -> Option<Answer> {
    let next = text.or(through);
    let (word, rule, why) = match next.map(|id| holds(&id)) {
        // The frame, §4: "An act of those four layers whose fields reach no
        // Text act is not valid; one whose route to it runs through an act
        // the verifier does not hold is unchecked."
        None => (
            Word::NotValid,
            "the frame, §4",
            "no field of it reaches a Text act",
        ),
        Some(Holds::No) => (
            Word::Unchecked,
            "the frame, §4",
            "its route to a text runs through an act not held",
        ),
        Some(Holds::Unopened) => (
            Word::Unchecked,
            "§3",
            "its route to a text runs through an act held and not opened",
        ),
        // The frame, §5: "A verifier that stops before it has followed every
        // act an answer rests on answers unchecked, and says how far it
        // followed."
        Some(Holds::Opened(_)) if text.is_none() => (
            Word::Unchecked,
            "the frame, §5",
            "its route to a text runs through this act, and is followed no further here",
        ),
        Some(Holds::Opened(x)) if is_text_act(text_part, x) => return None,
        Some(Holds::Opened(_)) => (
            Word::NotValid,
            "the frame, §4",
            "the act its `text` names is no Text act",
        ),
    };
    Some(Answer {
        word,
        rule,
        names: next,
        why,
    })
}

/// Whether an act is a Text act: an act of Text, type 0, its payload in the
/// format (the frame, §4, `text`; Text, rule 14). Whether that act is itself
/// valid is Text's answer and Identity's: the route asks only that it reach
/// one.
fn is_text_act(text_part: &Hash, x: &Inside) -> bool {
    x.spec == *text_part && x.type_ == text::TEXT_ACT && text::payload_in_format(&x.payload).is_ok()
}
