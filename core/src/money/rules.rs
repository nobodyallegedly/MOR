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
//! one to give, in the answers contract's types ([`crate::answers`]), and
//! never folds two into one verdict. The words are the frame's (§5); a rail
//! Module's four words are the Module's, and none is given here.
//!
//! **Never "valid".** An empty list says that these rules find nothing
//! against the act, and no more. Valid is every check of every layer (the
//! frame, §5).
//!
//! **What waits, and is no decision.** No rule here reads a payee pointer, a
//! chain act, an invoice, a receipt or an act of Agreements other than the
//! act under check, nor a rail Module's answer. The contract those rules need
//! is there, each part's answers on one act apart; the rules are not. So the
//! route is not followed past `serves` or
//! `answers`; whether the act `for` names begins an agreement is not asked,
//! and an act made for anything else is shown like one made for an agreement
//! (the frame, §4); what `serves` names is not shown (rule 8); and nothing is
//! answered of `for` on a receipt or an invoice end (rules 4, 11 and 14), nor
//! of an invoice end beyond its format, its route through the invoice it
//! closes included.

use super::{read_act, PayeePointer, Payload};
use crate::act::{Inside, Outside};
use crate::answers::{Answer, Ground, Holdings, Holds, Lacking, Names, Part, Word};
use crate::hash::Hash;
use crate::text;

/// Every answer these rules give on one act, each marked Money's. "Not a Money
/// act" is one of them, and then the only one: no rule is asked of such an act.
/// `None` where the act does not name Money, and where `names` lacks Money's
/// name or Text's.
///
/// `held` is asked of one act alone, the first on the route to a text: the act
/// `text` names, or, where there is no `text`, the one `serves` or `answers`
/// names, whose content nothing here reads.
pub fn check(
    names: &Names,
    outside: &Outside,
    inside: &Inside,
    held: &(impl Holdings + ?Sized),
) -> Option<Vec<Answer>> {
    let (money, text) = (names.money?, names.text?);
    let payload = match read_act(&money, inside)? {
        Ok(p) => p,
        Err(e) => return Some(vec![e.into()]),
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
            out.extend(route(&text, Some(p.text), None, held));
        }
        Payload::Invoice(p) => {
            if !by_payee(&p.payee) {
                out.push(invalid(
                    "rule 7",
                    "its signer is neither its payee nor acting for a payee agreement",
                ));
            }
            out.extend(made_for(&p.payee, for_, "rules 4 and 7"));
            out.extend(route(&text, p.text, p.serves, held));
        }
        Payload::Receipt(p) => out.extend(route(&text, p.text, p.answers, held)),
        Payload::InvoiceEnd(_) => {}
    }
    Some(out)
}

fn invalid(rule: &'static str, why: &'static str) -> Answer {
    let ground = Ground::new(Part::Money.at(rule), why);
    Answer::new(Part::Money, Word::Invalid(ground))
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
    if root != payee {
        return Some(invalid(
            "rule 4",
            "its `payee` is not the root its `for` names",
        ));
    }
    let why = "made for an agreement: whether it counts in its name is Agreements' answer";
    let shown = Word::Shown {
        what: "the agreement it is made for".into(),
        rests_on: Part::Agreements,
        ground: Ground::new(Part::Money.at(shown_by), why).naming(*root),
    };
    Some(Answer::new(Part::Money, shown))
}

/// The route to a text (§3): by `text` where the act carries it, and
/// otherwise through the act its `serves` or its `answers` names. `None`
/// where it reaches a Text act.
fn route(
    text_part: &Hash,
    text: Option<Hash>,
    through: Option<Hash>,
    held: &(impl Holdings + ?Sized),
) -> Option<Answer> {
    // The frame, §4: "An act of those four layers whose fields reach no Text
    // act is not valid; one whose route to it runs through an act the verifier
    // does not hold is unchecked."
    let frame = |why| Ground::new(Part::Frame.at("§4"), why);
    let unchecked = |lacking: Lacking, ground: Ground| Word::Unchecked {
        lacking: vec![lacking],
        ground,
    };
    let word = match text.or(through).map(|id| (id, held.act(&id))) {
        None => Word::NotValid(frame("no field of it reaches a Text act")),
        Some((id, holds)) => match (holds, holds.lacking(&id)) {
            (Holds::InPart(_), Some(key)) => {
                let why = "its route to a text runs through an act held and not opened";
                unchecked(key, Ground::new(Part::Money.at("§3"), why))
            }
            (_, Some(act)) => {
                let why = "its route to a text runs through an act not held";
                unchecked(act, frame(why))
            }
            // The frame, §5: "A verifier that stops before it has followed
            // every act an answer rests on answers unchecked, and says how far
            // it followed."
            _ if text.is_none() => {
                let why =
                    "its route to a text runs through this act, and is followed no further here";
                unchecked(Lacking::Past(id), Ground::new(Part::Frame.at("§5"), why))
            }
            (Holds::Fully(_, x), _) if is_text_act(text_part, x) => return None,
            _ => Word::NotValid(frame("the act its `text` names is no Text act").naming(id)),
        },
    };
    Some(Answer::new(Part::Money, word))
}

/// Whether an act is a Text act: an act of Text, type 0, its payload in the
/// format (the frame, §4, `text`; Text, rule 14). Whether that act is itself
/// valid is Text's answer and Identity's: the route asks only that it reach
/// one.
fn is_text_act(text_part: &Hash, x: &Inside) -> bool {
    x.spec == *text_part && x.type_ == text::TEXT_ACT && text::payload_in_format(&x.payload).is_ok()
}
