//! What the chain verifier answers of one act, each part's answers apart:
//! [`Verifier::record`], in the types of the answers contract
//! ([`crate::answers`]), and the grounds it gives them.
//!
//! Nothing is decided here. Every answer is read off what the verifier decides
//! or was told, and [`Verifier::status`], its one word, is what it was.

use super::{is_link_type, Cx, Held, Status, Verifier};
use crate::act::Scheme;
use crate::answers::{
    Answer, Ground, Holdings, Holds, HoldsSpecification, Lacking, Part, Reach, Record, Rule,
    Specification, Word,
};
use crate::hash::Hash;
use crate::identity::{types, IdError};
use crate::sig::Verdict;

/// What Identity finds of an act: the standing it gives it, and that answer's
/// ground in the text.
pub(super) struct Found {
    pub(super) status: Status,
    /// The rule of the text's Identity, and the act it names. A valid act has
    /// none.
    ground: Option<Ground>,
    /// What was lacking, where the standing is one the verifier cannot tell.
    lacking: Vec<Lacking>,
    /// The chain act an answer given as shown rests on.
    as_shown: Option<Hash>,
}

impl Found {
    pub(super) fn valid() -> Self {
        Found {
            status: Status::Valid,
            ground: None,
            lacking: vec![],
            as_shown: None,
        }
    }

    /// Valid as shown: "An act whose `binding` names the latest chain act, which
    /// no rotation has yet judged, is valid as shown: it may yet be left out"
    /// (Identity, rule 17).
    pub(super) fn not_yet_judged(latest: Hash) -> Self {
        Found {
            as_shown: Some(latest),
            ..Found::valid()
        }
    }

    pub(super) fn new(status: Status, rule: &'static str, why: &'static str) -> Self {
        Found {
            status,
            ground: Some(Ground::new(Part::Identity.at(rule), why)),
            ..Found::valid()
        }
    }

    pub(super) fn naming(mut self, act: Hash) -> Self {
        self.ground = self.ground.map(|g| g.naming(act));
        self
    }

    pub(super) fn lacking(mut self, what: Lacking) -> Self {
        self.lacking.push(what);
        self
    }

    /// A rotation that does not count yet, or an act bound to it. Which homes'
    /// receipts are lacking the verifier does not say today.
    pub(super) fn waits(rule: &'static str, rotation: Hash) -> Self {
        Found::new(Status::Pending, rule, "the rotation does not count yet")
            .naming(rotation)
            .lacking(unnamed(None, "home receipts for the rotation"))
    }

    /// "Stopped by evidence that cannot be checked, the chain is unchecked from
    /// that position" (Identity, rule 11).
    pub(super) fn cannot_tell(rotation: Hash) -> Self {
        let why = "whether the rotation counts rests on evidence that cannot be checked";
        Found::new(Status::Unknown, "rule 11", why)
            .naming(rotation)
            .lacking(unnamed(None, "acts by which that evidence is checked"))
    }

    /// Below no tip this verifier could rebuild: "not valid under rule 17 needs
    /// the line of every kept tip of the rotation rebuilt and the act in none of
    /// them" (Identity, §7).
    pub(super) fn maybe_kept(rotation: Hash) -> Self {
        let why = "it lies on no line rebuilt, and the line of a tip the rotation keeps is not";
        Found::new(Status::Unknown, "rule 17", why)
            .naming(rotation)
            .lacking(unnamed(None, "acts of the line of a kept tip"))
    }

    /// An act the rotation left out or disowned. The older draft then asks
    /// whether anybody relied on it, and the text does not.
    pub(super) fn left_out(status: Status, rotation: Hash) -> Self {
        let found = |why| Found::new(status, "rule 17", why).naming(rotation);
        let relied = |f: Found| f.lacking(unnamed(None, "the standing of what relied on it"));
        match status {
            Status::Disputed => found(
                "left out or disowned by the rotation, and relied on: the older draft's \
                 `Disputed`, which the text has not",
            ),
            Status::Unknown => relied(found(
                "left out or disowned by the rotation, and whether it was relied on cannot be \
                 told: the older draft's `Unknown`, where the text answers not valid",
            )),
            Status::Pending => relied(found(
                "left out or disowned by the rotation, and what relied on it does not count \
                 yet: the older draft's `Pending`, where the text answers not valid",
            )),
            _ => found("left out or disowned by the rotation"),
        }
    }

    /// Bound to an act of another specification.
    pub(super) fn scoped(binding: Hash, specification: Hash) -> Self {
        let why = "its binding names an act of another specification: the older draft's \
                   `Scoped`, which the text has not";
        Found::new(Status::Scoped, "rule 7", why)
            .naming(binding)
            .lacking(Lacking::Specification(specification))
    }

    /// The word for the standing: the table at [`Verifier::record`].
    fn word(self) -> Word {
        let Some(ground) = self.ground else {
            return Word::Valid;
        };
        match self.status {
            Status::Valid => Word::Valid,
            Status::Disputed | Status::Void | Status::NotCounting | Status::NotValid => {
                Word::NotValid(ground)
            }
            Status::Invalid => Word::Invalid(ground),
            Status::Pending | Status::Unknown | Status::Scoped => Word::Unchecked {
                lacking: self.lacking,
                ground,
            },
        }
    }
}

fn unnamed(whose: Option<Hash>, what: &'static str) -> Lacking {
    Lacking::Unnamed {
        whose,
        what: what.into(),
    }
}

/// What is lacking where an identity's genesis is signed under a scheme this
/// verifier does not implement. The text makes that genesis invalid: "no act is
/// unchecked for its scheme" (the frame, §3).
pub(super) fn older_scheme(identity: Hash) -> Lacking {
    unnamed(Some(identity), "the scheme its genesis is signed under")
}

/// This verifier takes an act in only once it has opened it, so it holds an act
/// fully or not at all, and never answers that one is held in part.
impl Holdings for Verifier {
    fn act(&self, id: &Hash) -> Holds<'_> {
        match self.acts.get(id) {
            Some(x) => Holds::Fully(&x.act.outside, &x.inside),
            None => Holds::No,
        }
    }

    /// Implemented: one whose acts it was told to read, an older draft's among
    /// them.
    fn specification(&self, fingerprint: &Hash) -> HoldsSpecification {
        let either = |two: Option<(Hash, Hash)>| {
            two.is_some_and(|(a, b)| a == *fingerprint || b == *fingerprint)
        };
        if self.identity_spec == *fingerprint
            || self.names.money == Some(*fingerprint)
            || either(self.never_ack_specs)
            || either(self.ack_specs)
        {
            HoldsSpecification::Implemented
        } else if self.acts.contains_key(fingerprint) {
            HoldsSpecification::Held
        } else {
            HoldsSpecification::No
        }
    }
}

impl Verifier {
    /// Every answer this verifier has on an act it holds, each part's apart: the
    /// frame's, Identity's and the act's own layer's, each a word of the frame's
    /// list with its ground. `None` where the act is not held.
    ///
    /// **Identity's words are an older draft's**: one [`Status`] for each act.
    /// Here each is given in the word that the text's rule says of the same
    /// thing. Where the text has no such thing, the word is the nearest, and its
    /// ground names the variant.
    ///
    /// | [`Status`] | word | the text's rule |
    /// | --- | --- | --- |
    /// | `Valid` | valid | Identity, rules 1 and 9, of a chain act that counts; rule 16, of an act the rotation after it kept; rule 17, *as shown*, of an act no rotation has judged yet |
    /// | `Disputed` | not valid | rule 17, naming the rotation. No such thing in the text: "Nothing another identity does keeps a left-out or disowned act valid", and *disputed* is "an answer of Agreements only" (the frame, §5) |
    /// | `Void` | not valid | rule 17, naming the rotation; rule 45, naming the objection |
    /// | `Pending` | unchecked | rule 9, of a rotation that lacks receipts; rule 7, of an act bound to one; each naming the rotation. Under rule 17, of a left-out act, no such thing in the text |
    /// | `Invalid` | invalid, or "not an Identity act" | rules 1, 7, 8 and 56, and §3, by the check that failed; "not an Identity act" where the payload is outside its type's format. Of an act bound to a rotation that can no longer count, the text's rule 7 answers not valid |
    /// | `NotValid` | none of Identity's | the verifier says it of a Money act alone, whose answers stand in Money's place |
    /// | `Unknown` | unchecked | rules 7, 11, 17 and 56, each naming what is lacking |
    /// | `NotCounting` | not valid | rule 30, naming the rotation that counts |
    /// | `Scoped` | unchecked | rule 7. No such thing in the text, where an everyday act is signed with the signing key a chain act bound |
    ///
    /// An answer that rests on the verifier's own attempts at homes is given *as
    /// shown*, naming them (Identity, rule 50 and §7).
    ///
    /// **Asked apart.** `status` stops at the first check that fails; here the
    /// frame's checks, Identity's and the layer's own are each asked, whatever
    /// the others answer. Identity is not asked of an act whose signature is not
    /// valid: that act is nobody's.
    pub fn record(&self, act: &Hash) -> Option<Record> {
        let x = self.acts.get(act)?;
        let of = self.names.read(&x.inside.spec);
        let mut record = Record::new(x.id, Some(of));
        let mut answers = self.the_frames(x);
        answers.extend(self.identitys(x));
        answers.extend(self.its_own_layers(x, of));
        let no_place = record.judged_by_its_own_rules_and_those_below(answers);
        debug_assert!(no_place.is_empty(), "{no_place:?}");
        Some(record)
    }

    /// The frame's answers. The shape and the hashes were checked before the act
    /// was held ([`crate::act::ActError::answer`]).
    fn the_frames(&self, x: &Held) -> Vec<Answer> {
        let mut words = vec![];
        let frame = |why| Ground::new(Part::Frame.at("§3"), why);
        match x.verdict {
            Verdict::Valid => {}
            // The frame has the check, and Identity's rule 5 the word.
            Verdict::Invalid => words.push(Word::Invalid(Ground::new(
                Part::Identity.at("rule 5"),
                "its signature is not valid for the key it names",
            ))),
            Verdict::Unknown => words.push(Word::Unchecked {
                lacking: vec![match x.act.signature.scheme {
                    Scheme::Spec(h) => Lacking::Specification(h),
                    Scheme::Founding(_) => unnamed(None, "the scheme it is signed under"),
                }],
                ground: frame(
                    "signed under a scheme this verifier does not implement: the older draft's \
                     `Unknown`, where the text answers invalid",
                ),
            }),
        }
        let in_chain = x.inside.spec == self.identity_spec
            && matches!(
                x.inside.type_,
                types::GENESIS | types::ROTATION | types::CHAIN_SIGNATURE
            );
        if !in_chain && x.inside.prev.as_ref().is_none_or(|p| p.len() > 1) {
            words.push(Word::Invalid(frame(
                "it lacks `prev`, or its `prev` has more than one entry",
            )));
        }
        match self.acks_allowed(&x.inside) {
            Some(true) => {}
            Some(false) => words.push(Word::NotAnAct(frame(
                "field 7 of its inside, the older draft's `acks`, is not written",
            ))),
            None => words.push(Word::Unchecked {
                lacking: vec![unnamed(None, "which specifications may carry `acks`")],
                ground: frame(
                    "it carries the older draft's `acks`, inside field 7: the older draft's \
                     `Unknown`, where the text answers not an act",
                ),
            }),
        }
        let answer = |w| Answer::new(Part::Frame, w);
        words.into_iter().map(answer).collect()
    }

    /// Identity's answer, in the words of the table at [`Verifier::record`].
    fn identitys(&self, x: &Held) -> Option<Answer> {
        if let Some(Err(e)) = &x.identity {
            return Some(Answer::new(Part::Identity, refused(x, e)));
        }
        if x.verdict != Verdict::Valid {
            return None;
        }
        let found = self.place(&mut Cx::default(), x);
        let own_attempt = self.has_own_attempts()
            && self
                .without_own_attempts()
                .place(&mut Cx::default(), x)
                .status
                != found.status;
        let acts: Vec<Hash> = found.as_shown.into_iter().collect();
        let mut answer = Answer::new(Part::Identity, found.word());
        if own_attempt || !acts.is_empty() {
            answer.reach = Some(Reach::AsShown {
                acts,
                keepers: vec![],
                attempts: if own_attempt {
                    self.attempts(x)
                } else {
                    vec![]
                },
            });
        }
        Some(answer)
    }

    /// The verifier's own attempts, by home: every home it could not reach, and
    /// those it found this act at. It tells that an answer rests on them, and
    /// not on which.
    fn attempts(&self, x: &Held) -> Vec<Hash> {
        let found_at = self.found.iter().filter(|(act, _)| *act == x.id);
        self.unreachable
            .iter()
            .chain(found_at.map(|(_, home)| home))
            .copied()
            .collect()
    }

    /// The answers of the act's own layer: whether it is within its type's
    /// format, and Money's rules. Of an act of Identity they are Identity's.
    fn its_own_layers(&self, x: &Held, of: Specification) -> Vec<Answer> {
        if of == Part::Identity.into() {
            return vec![];
        }
        let spec = &x.inside.spec;
        let mut words = vec![];
        if let Some(lacking) = self.specification(spec).lacking(spec) {
            words.push(Word::Unchecked {
                lacking: vec![lacking],
                ground: Ground::new(
                    Part::Development.at("rule 10"),
                    "this verifier reads no act of its specification",
                ),
            });
        }
        if let Some(Err(why)) = &x.format {
            words.push(match of {
                Specification::Part(part) => outside_its_format(part, why.clone()),
                Specification::Published(_) => Word::Invalid(Ground::new(
                    Rule {
                        of,
                        at: "the older draft's formats".into(),
                    },
                    why.clone(),
                )),
            });
        } else {
            words.extend(self.older_pointers(x, of));
        }
        words
            .into_iter()
            .map(|w| Answer::new(of, w))
            .chain(self.money_answers(x).unwrap_or_default())
            .collect()
    }

    /// Two checks of an older draft on an act that names another: a Text act's
    /// pointer in `objects`, and the version a price tag continues.
    fn older_pointers(&self, x: &Held, of: Specification) -> Vec<Word> {
        let mut words = vec![];
        let mut give = |holds: Option<bool>, rule: Rule, why: &'static str| match holds {
            Some(true) => {}
            Some(false) => words.push(Word::Invalid(Ground::new(rule, why))),
            None => words.push(Word::Unchecked {
                lacking: vec![unnamed(None, "what the older draft reads that act by")],
                ground: Ground::new(rule, why),
            }),
        };
        give(
            self.text_pointer(&mut Cx::default(), x),
            Part::Text.at("rule 14"),
            "it carries `objects`, which an older draft lets name a grant or a collective's \
             decision",
        );
        give(
            self.tag_continues(x),
            Rule {
                of,
                at: "type 5".into(),
            },
            "the older draft's price tag does not continue the version it names",
        );
        words
    }
}

/// An act of Identity that fails a check needing no other act. The older checker
/// says what failed and not by which rule: the rule is that of the checks its
/// type is put to.
fn refused(x: &Held, e: &IdError) -> Word {
    let why = match e {
        IdError::Shape(_) | IdError::UnknownType(_) => {
            return outside_its_format(Part::Identity, e.to_string())
        }
        IdError::Check(why) => *why,
    };
    let rule = match x.inside.type_ {
        t if !x.act.outside.is_public() && !is_link_type(t) => "rule 56",
        types::GENESIS => "rule 1",
        types::ROTATION | types::CHAIN_SIGNATURE => "rule 8",
        _ => "§3",
    };
    let ground = Ground::new(Part::Identity.at(rule), why);
    if why.contains(OUTSIDE_ITS_FORMAT) {
        Word::NotAnActOfThatLayer(ground)
    } else {
        Word::Invalid(ground)
    }
}

/// An act an older reader finds outside its type's format: "not a Text act" and
/// the like, or invalid, where the text says that of the fault.
///
/// A version that departs from its type's rule, an encryption key's or a routes
/// act's, is such a fault too; the readers do not tell it from one of format, and
/// it is answered as one.
fn outside_its_format(part: Part, why: String) -> Word {
    let found = INVALID
        .iter()
        .find(|(of, _, sentence)| *of == part && why.contains(sentence));
    match found {
        Some((_, at, _)) => Word::Invalid(Ground::new(part.at(*at), why)),
        None => Word::NotAnActOfThatLayer(Ground::new(part.at("§3"), why)),
    }
}

/// What the text calls invalid and an older reader names as it names a fault of
/// format: where the text says it, and the reader's sentence for it.
const INVALID: [(Part, &str, &str); 6] = [
    (Part::Identity, "§3", "signing-key scheme"),
    (Part::Identity, "§3", "chain-key-commit scheme"),
    (Part::Identity, "§3", "the length its founding scheme sets"),
    (Part::Text, "rule 14", "a text act carries no objects"),
    (Part::Envelopes, "§3", "an X-Wing key is 1216 bytes"),
    (
        Part::Envelopes,
        "rule 4",
        "an encryption key is a public act",
    ),
];

/// And the reverse: of an objection, an absence statement or an escape
/// endorsement, "more entries, or none, puts the act outside its format"
/// (Identity, §3).
const OUTSIDE_ITS_FORMAT: &str = "names exactly one entry in objects";
