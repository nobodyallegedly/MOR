//! **The answers contract**: one way for every part of the core to give its
//! answers on one act, each part's apart (the MIR, `docs/mir/next/MIR.md` at
//! commit `b1ea9478`; the frame, §2, §3 and §5).
//!
//! An act is asked many questions: the frame's, Identity's, its own layer's.
//! Each answer is one word of the frame's list, given with its ground, and
//! stands by itself, marked as its part's. This module is the shape of those
//! answers. It checks no act and decides nothing.
//!
//! | what | here | the frame's words it rests on |
//! | --- | --- | --- |
//! | whose answer, whose rule | [`Specification`], [`Part`], [`Rule`] | "a client displays each answer marked as its layer's" (§5) |
//! | the words, each with its ground | [`Word`], [`Ground`], [`Lacking`] | "one word of this list, given with its ground: the rule it is given under, and the acts it rests on. The list is closed" (§5) |
//! | one answer and its qualifiers | [`Answer`], [`Reach`], [`Anchoring`], [`By`], [`Under`] | "Qualifiers mark how far an answer reaches" (§5) |
//! | the words of a cMIP or a Module | [`SpecificationWord`] | "is the Module's and is kept apart from these words" (§5) |
//! | every answer on one act | [`Record`] | "Where two layers answer of one act, each answers in its own right" (§5) |
//! | what a verifier holds | [`Holdings`], [`Holds`], [`HoldsSpecification`], [`Names`] | "An act counts for a verifier only once the verifier holds it fully" (§3) |
//!
//! **It folds nothing.** No function here gives one word of an act, nor one
//! word of a part. *Valid* is every check of every layer, "one check, not
//! two" (§5), and no list here is that check: an empty list says that the
//! checks that were run find nothing against the act, and no more. A reader
//! who wants one word computes it outside the record, by the rules the text
//! gives. The text gives two rules on how answers combine, and they are the
//! record's two functions, each named after its rule:
//! [`Record::judged_by_its_own_rules_and_those_below`] (§2) and
//! [`Record::unchecked_if_it_depends_on_unchecked`] (§5).
//!
//! **Left open.** Where the text gives no rule, none is made here, and the
//! place says so under these two words:
//!
//! - which word stands where one check of a part fails and another is
//!   unchecked, at [`Record`];
//! - what an answer is that depends on one *not shown*, at
//!   [`Record::unchecked_if_it_depends_on_unchecked`];
//! - an answer Money takes from Agreements, above it, at
//!   [`Record::judged_by_its_own_rules_and_those_below`], and the answer of a
//!   layer above on an act below it, at [`Record::above`];
//! - *valid*, said of one part's checks, at [`Word::Valid`]; a fork that is not
//!   two acts naming one predecessor, at [`Word::Fork`]; a question whose
//!   answer is an act and no word, at [`Word`];
//! - what a verifier can lack beyond the frame's list, at [`Lacking`]; an
//!   answer that is one word for one purpose and another for the rest, at
//!   [`Reach::AsShown`]; the form of a trusted party's name, at
//!   [`SpecificationWord`].
//!
//! **On Agreements**, the two warnings that stand over it: "This version of
//! agreements is not to be used bare. Big warning needs to be placed on it."
//! and "If agreements it’s always a cMIP". The words, qualifiers and
//! anchorings that Agreements' part alone gives are here as data for a later
//! session to fill; nothing here computes one.

use crate::act::{Inside, Outside};
use crate::hash::Hash;
use crate::textual;
use std::borrow::Cow;
use std::fmt;

// ------------------------------------------------------------ whose answer

/// One of the document's seven chapters: the frame, or the part that holds
/// one layer's rules ("Each of its seven chapters, the frame among them", the
/// frame, §6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Frame,
    Identity,
    Text,
    Envelopes,
    Money,
    Agreements,
    Development,
}

impl Part {
    pub const ALL: [Part; 7] = [
        Part::Frame,
        Part::Identity,
        Part::Text,
        Part::Envelopes,
        Part::Money,
        Part::Agreements,
        Part::Development,
    ];

    /// Its name, as the text cites it.
    pub fn name(self) -> &'static str {
        match self {
            Part::Frame => "the frame",
            Part::Identity => "Identity",
            Part::Text => "Text",
            Part::Envelopes => "Envelopes",
            Part::Money => "Money",
            Part::Agreements => "Agreements",
            Part::Development => "Development",
        }
    }

    /// A rule of this part, by its number as the text writes it:
    /// `Part::Money.at("rule 5(b)")` is "Money, rule 5(b)".
    pub fn at(self, at: impl Into<Cow<'static, str>>) -> Rule {
        Rule {
            of: Specification::Part(self),
            at: at.into(),
        }
    }

    /// Whether this layer judges its acts by the rules of `other`: the
    /// direction (the frame, §2).
    ///
    /// - "Text, Envelopes, Money and Agreements stack, in that order, on
    ///   Identity. Among these four, a layer checks an act by its own rules,
    ///   by those of the stacked layers below it, and by Identity's, on which
    ///   everything rests; by nothing above."
    /// - "An act of Identity is checked in Identity alone, by Identity's
    ///   rules, whatever rests on it."
    /// - "Development is read by every layer", so each may answer under a rule
    ///   of Development's; an act of Development is checked by "the rules this
    ///   part applies to it, Envelopes', Text's and Identity's" (Development,
    ///   §7).
    ///
    /// The frame's rules are every layer's. The frame itself is no layer, and
    /// the direction does not bind it.
    pub fn judges_by(self, other: Part) -> bool {
        use Part::*;
        match (self, other) {
            (Frame, _) | (_, Frame | Development) => true,
            (_, Identity) => true,
            (Identity, _) => false,
            (_, Text) => true,
            (Text, _) => false,
            (_, Envelopes) => true,
            (Envelopes | Development, _) => false,
            (_, Money) => true,
            (Money, _) => false,
            (Agreements, Agreements) => true,
        }
    }
}

/// "a text that defines kinds of act and the rules they are read by: a chapter
/// of this document, or one published as Development's part says, a cMIP or a
/// Module among them" (the frame, §3). It is the mark of an [`Answer`], whose
/// it is; the home of a [`Rule`]; and what an act's `spec` names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Specification {
    Part(Part),
    /// By the act id of its specification act (Development, rule 1).
    Published(Hash),
}

impl From<Part> for Specification {
    fn from(p: Part) -> Self {
        Specification::Part(p)
    }
}

impl fmt::Display for Specification {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Specification::Part(p) => f.write_str(p.name()),
            Specification::Published(h) => {
                f.write_str(&textual::encode_hash(textual::Kind::Spec, h))
            }
        }
    }
}

impl Specification {
    /// Whether acts of this specification are judged by the rules of `other`:
    /// [`Part::judges_by`] between two parts. A published specification's
    /// rules reach an act through its type or its sockets, which are the
    /// act's to name. Of an act of a type that one defines, "The frame's
    /// checks on every act apply to it; what else is checked of it is that
    /// specification's" (Development, rule 16), and Identity's, on which
    /// everything rests.
    pub fn judges_by(self, other: Specification) -> bool {
        match (self, other) {
            (_, Specification::Published(_)) => true,
            (Specification::Part(a), Specification::Part(b)) => a.judges_by(b),
            (Specification::Published(_), Specification::Part(b)) => {
                matches!(b, Part::Frame | Part::Identity | Part::Development)
            }
        }
    }
}

/// The rule an answer is given under: whose it is, and its number as the text
/// writes it ("rule 17", "rule 5(b)", "§4", "type 0"). It is written "Money,
/// rule 5(b)", "Identity, rule 17", "the frame, §4".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub of: Specification,
    pub at: Cow<'static, str>,
}

impl Rule {
    /// As that part's own text cites it: the number alone where the rule is
    /// the part's, and otherwise in full.
    pub fn within(&self, part: Part) -> String {
        if self.of == Specification::Part(part) {
            self.at.to_string()
        } else {
            self.to_string()
        }
    }
}

impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {}", self.of, self.at)
    }
}

// --------------------------------------------------- the words, and grounds

/// The ground of an answer: "the rule it is given under, and the acts it rests
/// on" (the frame, §5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ground {
    pub rule: Rule,
    /// The acts the check named, or the answer rests on.
    pub names: Vec<Hash>,
    /// The reason, for a person: "Every refusal states its reason" (§5). For
    /// a format, the sentence of it that the bytes break.
    pub why: Cow<'static, str>,
}

impl Ground {
    /// A ground that names no act.
    pub fn new(rule: Rule, why: impl Into<Cow<'static, str>>) -> Self {
        Ground {
            rule,
            names: vec![],
            why: why.into(),
        }
    }

    /// The same ground, naming this act too.
    pub fn naming(mut self, act: Hash) -> Self {
        self.names.push(act);
        self
    }
}

/// What a verifier lacked, the ground of *unchecked*: "an act it does not hold
/// or holds in part, a cMIP or a Module it does not implement, a key it was not
/// given, a relay a rule names that it could not reach" (the frame, §5).
///
/// **Left open.** The first four are that sentence's. The parts say *unchecked*
/// of more than it lists; the last three carry those grounds as they are
/// given, and settle nothing of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lacking {
    /// An act not held, by its id.
    Act(Hash),
    /// The key of an act held in part, or of the media a bake describes, by
    /// that act's id.
    Key(Hash),
    /// A specification not held, not implemented or not adopted, which "are
    /// read alike here", by its fingerprint.
    Specification(Hash),
    /// A relay, by the identity of its operator.
    Relay(Hash),
    /// Every act past this one, the last it followed: "A verifier that stops
    /// before it has followed every act an answer rests on answers unchecked,
    /// and says how far it followed" (the frame, §5).
    Past(Hash),
    /// An act that nothing held names, so that no id can be given: whose it
    /// would be, where that is known, and what it would be. A receipt that is
    /// lacking (Identity, rule 9) is one.
    Unnamed {
        whose: Option<Hash>,
        what: Cow<'static, str>,
    },
    /// An answer of the specification of this fingerprint. It was asked, and
    /// gave a word of its own that decides nothing (Money, rule 9: a rail
    /// Module's pending or unknown); the word is at [`Answer::under`].
    AnswerOf(Hash),
}

/// Who did a thing, with the act that did it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct By {
    pub identity: Hash,
    pub act: Hash,
}

/// One word of the frame's list (the frame, §5), with the ground that word
/// takes: no word can be made without it. The list is closed: sixteen words,
/// in the list's order. Each quote is the frame's definition.
///
/// **Left open.** The parts also ask which act counts: "every answer of which
/// payee pointer counts" (Money, §7), and the like of the latest chain act
/// (Identity) and of an encryption key (Envelopes). That answer is an act, and
/// no word of the list is given for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Word {
    /// "the core can verify it. The act is held fully, and passes every check
    /// the core makes from bytes". Its ground is the part alone,
    /// [`Answer::of`]. "In Agreements, valid is always given under the cMIPs
    /// the agreement names, and the answer names them": at [`Answer::under`].
    ///
    /// **Left open.** The definition is of the whole act. Identity (rules 16
    /// and 17) and Text (rule 14) say the word of what they check alone, and
    /// the record then holds it as that part's answer: another part's *not
    /// valid* can stand beside it.
    Valid,
    /// "the act is held fully and fails a check the core makes. Not valid is
    /// not invalid."
    NotValid(Ground),
    /// "the act's own bytes show that it cannot count as what it claims to
    /// be". "An act is never invalid where an act the verifier does not hold
    /// could change the answer."
    Invalid(Ground),
    /// "the bytes are outside the shape of an act (§3). It is said with no
    /// layer's name." The ground is the frame's check that failed.
    NotAnAct(Ground),
    /// "the bytes have the shape of an act and fall outside the format of the
    /// type they claim". "It is said with the layer's name, "not a Money act",
    /// or with the specification's where a type a specification defines was
    /// named": the name is [`Answer::of`]'s. The ground is the format, and its
    /// sentence that the bytes break.
    NotAnActOfThatLayer(Ground),
    /// "the verifier lacks something it would need to answer". "Unchecked is
    /// never a yes and never a no."
    Unchecked {
        lacking: Vec<Lacking>,
        /// What the answer would have rested on.
        ground: Ground,
    },
    /// "the verifier lacks nothing, the acts it holds do not establish what is
    /// asked, and no act held names it". "A verifier MUST state, with not
    /// shown, what is not shown and why, and, where an act it does not hold
    /// might show it, that too." The why is the ground's.
    NotShown {
        what: Cow<'static, str>,
        /// What act might show it. It is said in words, for no act held names
        /// it: where one does, the answer is unchecked.
        might_show: Option<Cow<'static, str>>,
        ground: Ground,
    },
    /// "the acts the verifier holds establish it under the rules. Of a thing
    /// that rests on a higher layer, shown says that the act names it, and no
    /// more; the verdict is left to the layer that holds the rule".
    Shown {
        what: Cow<'static, str>,
        /// The layer the thing shown rests on.
        rests_on: Part,
        ground: Ground,
    },
    /// "two held acts of one chain name the same predecessor".
    ///
    /// **Left open.** The parts say *fork* also of acts that name no
    /// predecessor, or not one and the same (two of version 1, Money, rule 1;
    /// two invoice ends, Money, rule 14; two acts that would each dissolve an
    /// agreement, Agreements, 5.7.2). So the acts of the fork are always
    /// named, and the predecessor only where there is one.
    Fork {
        tips: Vec<Hash>,
        predecessor: Option<Hash>,
        ground: Ground,
    },
    /// "an answer of Agreements only". "A disputed answer MUST name both: who
    /// disowned, with the rotation, and who relied, with the act. It never
    /// names one as the one at fault."
    Disputed {
        disowned: By,
        relied: By,
        ground: Ground,
    },
    /// "**dissolved** and **not dissolved**, of an agreement, and **met** and
    /// **not met**, of an obligation, are Agreements' answers, given as
    /// Agreements' part says."
    Dissolved(Ground),
    NotDissolved(Ground),
    Met(Ground),
    NotMet(Ground),
    /// "**settled** and **not settled**, of an invoice, are Money's."
    Settled(Ground),
    NotSettled(Ground),
}

impl Word {
    /// The frame's list, in its order.
    pub const LIST: [&'static str; 16] = [
        "valid",
        "not valid",
        "invalid",
        "not an act",
        "not an act of that layer",
        "unchecked",
        "not shown",
        "shown",
        "fork",
        "disputed",
        "dissolved",
        "not dissolved",
        "met",
        "not met",
        "settled",
        "not settled",
    ];

    /// The word, as the frame's list has it. As a client displays it, with the
    /// layer's name where it takes one, is [`Answer`]'s.
    pub fn name(&self) -> &'static str {
        match self {
            Word::Valid => "valid",
            Word::NotValid(_) => "not valid",
            Word::Invalid(_) => "invalid",
            Word::NotAnAct(_) => "not an act",
            Word::NotAnActOfThatLayer(_) => "not an act of that layer",
            Word::Unchecked { .. } => "unchecked",
            Word::NotShown { .. } => "not shown",
            Word::Shown { .. } => "shown",
            Word::Fork { .. } => "fork",
            Word::Disputed { .. } => "disputed",
            Word::Dissolved(_) => "dissolved",
            Word::NotDissolved(_) => "not dissolved",
            Word::Met(_) => "met",
            Word::NotMet(_) => "not met",
            Word::Settled(_) => "settled",
            Word::NotSettled(_) => "not settled",
        }
    }

    /// Its ground. *Valid* has none but the part.
    pub fn ground(&self) -> Option<&Ground> {
        match self {
            Word::Valid => None,
            Word::NotValid(g)
            | Word::Invalid(g)
            | Word::NotAnAct(g)
            | Word::NotAnActOfThatLayer(g)
            | Word::Dissolved(g)
            | Word::NotDissolved(g)
            | Word::Met(g)
            | Word::NotMet(g)
            | Word::Settled(g)
            | Word::NotSettled(g)
            | Word::Unchecked { ground: g, .. }
            | Word::NotShown { ground: g, .. }
            | Word::Shown { ground: g, .. }
            | Word::Fork { ground: g, .. }
            | Word::Disputed { ground: g, .. } => Some(g),
        }
    }

    /// Every act the word names, each once, in order: what was lacking, the acts
    /// of the fork and the one they name, both sides of a dispute; then its
    /// ground's.
    pub fn names(&self) -> Vec<Hash> {
        let mut all: Vec<&Hash> = match self {
            Word::Unchecked { lacking, .. } => lacking
                .iter()
                .filter_map(|l| match l {
                    Lacking::Act(h) | Lacking::Key(h) | Lacking::Past(h) => Some(h),
                    _ => None,
                })
                .collect(),
            Word::Fork {
                tips, predecessor, ..
            } => tips.iter().chain(predecessor).collect(),
            Word::Disputed {
                disowned, relied, ..
            } => vec![&disowned.act, &relied.act],
            _ => vec![],
        };
        all.extend(self.ground().into_iter().flat_map(|g| &g.names));
        let mut once = vec![];
        for id in all {
            if !once.contains(id) {
                once.push(*id);
            }
        }
        once
    }
}

// ---------------------------------------------------------------- an answer

/// One record outside MOR that Terms name, and the Module that reads it (the
/// frame, §5, *as anchored*; §6, task 11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anchoring {
    /// The record, by its identifier (Agreements, Terms, `anchoring`).
    pub record: Hash,
    /// The Module, by its fingerprint.
    pub module: Hash,
}

/// How far an answer reaches. "An answer carries one of the two qualifiers, or
/// neither; never both" (the frame, §5): one value of this type is one of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reach {
    /// "as far as the acts the verifier holds show. Every answer of absence
    /// (nothing later, not ended, no second act) carries it, and names what it
    /// rests on: which acts, and, where Agreements names keepers, how many and
    /// which."
    ///
    /// **Left open.** An answer that rests on `attempts` is one word "for
    /// every purpose but reading and following the identity and its everyday
    /// acts" and another for those (Identity, rule 50). The record gives the
    /// word it is given as shown, and names the attempts; which purpose a
    /// reader has is the reader's.
    AsShown {
        acts: Vec<Hash>,
        /// The keepers it rests on, each by its identity.
        keepers: Vec<Hash>,
        /// The homes the verifier tried itself and could not reach, each by
        /// its operator: "given as shown, naming the attempt" (Identity, §7).
        attempts: Vec<Hash>,
    },
    /// "against the record the Terms name (§6, task 11), through the Module
    /// that reads it. Only Agreements gives it."
    AsAnchored(Anchoring),
}

impl Reach {
    /// *As shown*, resting on these acts alone.
    pub fn as_shown(acts: impl Into<Vec<Hash>>) -> Self {
        Reach::AsShown {
            acts: acts.into(),
            keepers: vec![],
            attempts: vec![],
        }
    }
}

/// What stands behind an answer beside the core's rules. "Where an answer rests
/// on a cMIP's answer, the verifier MUST name that cMIP by fingerprint; where a
/// socket is empty, it MUST say "by default", naming the default of the layer's
/// part; where a cMIP's own default answered, "by this cMIP's default"." And
/// "An answer about the world, a payment made (Money, §2), a record read, MUST
/// report who stated it" (the frame, §5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Under {
    /// The cMIP, by its fingerprint.
    Cmip(Hash),
    /// "by default": the rule that gives the default.
    ByDefault(Rule),
    /// "by this cMIP's default".
    ByThisCmipsDefault(Hash),
    /// What a specification stated, in its own words. An answer that rests on
    /// a rail's proof carries the Module's word here, with the trusted party
    /// where there is one: "a verifier MUST carry the name with every answer
    /// that rests on the proof" (Money, rule 10).
    Stated(SpecificationWord),
}

/// A word of a cMIP or a Module, its own and never one of [`Word`]'s: "What a
/// Module computes in its own words (a rail's valid, invalid, pending and
/// unknown among them) is the Module's and is kept apart from these words" (the
/// frame, §5). For a rail Module, "The answer is the rail's four words (§2),
/// given with the Module's fingerprint and the trusted party it rests on"
/// (Money, rule 9).
///
/// **Left open.** The text gives the trusted party's name no form (Money, rule
/// 10): it is kept as the specification gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecificationWord {
    /// The cMIP or the Module, by its fingerprint.
    pub specification: Hash,
    pub word: String,
    pub trusted_party: Option<String>,
}

/// One answer on one act: a word with its ground, whose answer it is, and how
/// far it reaches.
///
/// Written out, it is the word as a client displays it: "invalid", "not a Money
/// act", "valid, as shown".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// Whose answer it is, the mark it is displayed under. A part may answer
    /// under a rule that stands elsewhere: whose rule is the ground's.
    pub of: Specification,
    pub word: Word,
    pub reach: Option<Reach>,
    /// *Per anchoring*: "Agreements' qualifier for an answer that would differ
    /// under another anchoring, given with the other anchoring named" (the
    /// frame, §5); by Agreements' own rule, "each record named" (5.9.5). Empty:
    /// the answer does not carry it.
    pub per_anchoring: Vec<Anchoring>,
    /// *Relied on, set aside*: "Agreements' qualifier for an act set aside that
    /// another party had relied on" (the frame, §5): the party, and its act.
    pub relied_on_set_aside: Option<By>,
    pub under: Vec<Under>,
}

impl Answer {
    /// An answer with no qualifier, resting on the core's rules alone.
    pub fn new(of: impl Into<Specification>, word: Word) -> Self {
        Answer {
            of: of.into(),
            word,
            reach: None,
            per_anchoring: vec![],
            relied_on_set_aside: None,
            under: vec![],
        }
    }

    /// The same answer, reaching this far.
    pub fn reaching(mut self, reach: Reach) -> Self {
        self.reach = Some(reach);
        self
    }

    pub fn is_unchecked(&self) -> bool {
        matches!(self.word, Word::Unchecked { .. })
    }
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (&self.word, self.of) {
            // "one wording, so that a client displays one thing" (§5).
            (Word::NotAnActOfThatLayer(_), of) => {
                let an = matches!(
                    of,
                    Specification::Part(Part::Identity | Part::Envelopes | Part::Agreements)
                );
                write!(f, "not {} {of} act", if an { "an" } else { "a" })?
            }
            (w, _) => f.write_str(w.name())?,
        }
        match self.reach {
            Some(Reach::AsShown { .. }) => f.write_str(", as shown")?,
            Some(Reach::AsAnchored(_)) => f.write_str(", as anchored")?,
            None => {}
        }
        if !self.per_anchoring.is_empty() {
            f.write_str(", per anchoring")?;
        }
        if self.relied_on_set_aside.is_some() {
            f.write_str(", relied on, set aside")?;
        }
        Ok(())
    }
}

// ------------------------------------------------------ the record of an act

/// Every answer on one act, each part's apart.
///
/// Each list holds the answers that were given and nothing else. An empty one
/// says that the checks that were run find nothing against the act: it is
/// never *valid*.
///
/// **It refuses to fold.** There is no function here for one word of the act or
/// of a part. **Left open:** the text does not say which word stands where one
/// check of a part fails and another is unchecked (the question "B8", before
/// Nobody, allegedly; `docs/lead/notes/2026-12-31-money-second-coffee.md`). Both
/// answers stand in the record, side by side.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    act: Hash,
    of: Option<Specification>,
    frame: Vec<Answer>,
    identity: Vec<Answer>,
    own: Vec<Answer>,
    above: Vec<Answer>,
    specifications: Vec<SpecificationWord>,
}

impl Record {
    /// The record of the act of this id, before any answer. `of` is the
    /// specification of its type; `None` where the act is held in part, so
    /// that its inside cannot be read.
    pub fn new(act: Hash, of: Option<Specification>) -> Self {
        Record {
            act,
            of,
            frame: vec![],
            identity: vec![],
            own: vec![],
            above: vec![],
            specifications: vec![],
        }
    }

    pub fn act(&self) -> &Hash {
        &self.act
    }

    /// The specification of the act's type.
    pub fn of(&self) -> Option<Specification> {
        self.of
    }

    /// The frame's answers: the shape, the hashes, the signature.
    pub fn frame(&self) -> &[Answer] {
        &self.frame
    }

    /// Identity's answers: the act's place in its sequence, its binding,
    /// whether it is left out or disowned. Of an act of Identity, they are its
    /// own layer's too, and stand here once.
    pub fn identity(&self) -> &[Answer] {
        &self.identity
    }

    /// The answers of the act's own layer, check by check, by its own rules and
    /// those below. Empty for an act of Identity.
    pub fn own(&self) -> &[Answer] {
        &self.own
    }

    /// What the act's layer shows of things that rest on a layer above, each
    /// with that layer: shown, or absent.
    ///
    /// **Left open.** A layer above answers in its own right of an act below it:
    /// whether an act made for an agreement counts there "is Agreements'
    /// answer, valid or not valid (§5)" (the frame, §4). That answer is of
    /// Agreements' own question, and this record of the act has no place for
    /// it.
    pub fn above(&self) -> &[Answer] {
        &self.above
    }

    /// The words of the cMIPs and the Modules that were asked, apart from every
    /// answer.
    pub fn specifications(&self) -> &[SpecificationWord] {
        &self.specifications
    }

    /// Every answer, in the order above. A list, and no verdict.
    pub fn answers(&self) -> impl Iterator<Item = &Answer> {
        self.frame
            .iter()
            .chain(&self.identity)
            .chain(&self.own)
            .chain(&self.above)
    }

    /// Keeps a word of a cMIP or a Module, beside the answers.
    pub fn keep_word(&mut self, word: SpecificationWord) {
        self.specifications.push(word);
    }

    /// **A layer judges by its own rules and those below, and answers shown of
    /// what rests above.** "a layer checks an act by its own rules, by those of
    /// the stacked layers below it, and by Identity's, on which everything
    /// rests; by nothing above. Of what rests on a layer above, it answers
    /// **shown** (§5), naming what it rests on" (the frame, §2).
    ///
    /// The one way for an answer into the record. Each goes to its own part's
    /// list by its mark, [`Answer::of`]: the frame's, Identity's, or the act's
    /// own layer's; what a layer shows of a thing resting on a layer above goes
    /// to [`Record::above`]. An answer that has no place here is handed back:
    /// one given under a rule of a layer above the one that gives it, and one
    /// of a layer that is neither Identity nor the act's own.
    ///
    /// **Left open.** Money's part says that its acts are checked by
    /// Agreements' too (Money, §1), and of which of an agreement's pointers
    /// count that it "takes Agreements' answer" (Money, rule 4). By the frame's
    /// sentence such an answer is not Money's to give: it is handed back.
    pub fn judged_by_its_own_rules_and_those_below(
        &mut self,
        answers: impl IntoIterator<Item = Answer>,
    ) -> Vec<Answer> {
        let mut no_place = vec![];
        for a in answers {
            let above = |rests_on: Specification| !a.of.judges_by(rests_on);
            let list = match a.of {
                _ if a.word.ground().is_some_and(|g| above(g.rule.of)) => &mut no_place,
                Specification::Part(Part::Frame) => &mut self.frame,
                of if of != Part::Identity.into() && Some(of) != self.of => &mut no_place,
                _ if matches!(a.word, Word::Shown { rests_on, .. } if above(rests_on.into())) => {
                    &mut self.above
                }
                Specification::Part(Part::Identity) => &mut self.identity,
                _ => &mut self.own,
            };
            list.push(a);
        }
        no_place
    }

    /// **"An answer that depends on an unchecked answer is unchecked."** (The
    /// frame, §5.)
    ///
    /// `answer` is one that depends on answers of this record: `depends_on`
    /// says on which, by the rule that asks. Where none of those is unchecked,
    /// it stands. Where one is, the answer is unchecked: it lacks what they
    /// lacked, and its ground is the rule and the acts it would have rested on,
    /// this act among them. How far it would have reached goes with the word it
    /// would have been.
    ///
    /// **Left open.** The frame says this of *unchecked* alone. What an answer
    /// is that depends on one *not shown* it does not say, and there is no
    /// function for it. A receipt whose condition (b) "is not shown, the order
    /// named as the reason" (Money, rule 5) is one.
    pub fn unchecked_if_it_depends_on_unchecked(
        &self,
        answer: Answer,
        depends_on: impl Fn(&Answer) -> bool,
    ) -> Answer {
        let mut unchecked = self
            .answers()
            .filter(|a| a.is_unchecked() && depends_on(a))
            .peekable();
        if unchecked.peek().is_none() {
            return answer;
        }
        let mut lacking = vec![];
        for a in unchecked.chain([&answer]) {
            if let Word::Unchecked { lacking: more, .. } = &a.word {
                for l in more {
                    if !lacking.contains(l) {
                        lacking.push(l.clone());
                    }
                }
            }
        }
        let mut ground = match answer.word.ground() {
            Some(g) => g.clone(),
            None => Ground::new(Part::Frame.at("§5"), ""),
        };
        ground.why = Cow::Borrowed("it depends on an unchecked answer (the frame, §5)");
        if !ground.names.contains(&self.act) {
            ground.names.push(self.act);
        }
        let under = answer.under;
        Answer {
            under,
            ..Answer::new(answer.of, Word::Unchecked { lacking, ground })
        }
    }
}

// ---------------------------------------------------- what a verifier holds

/// How a verifier holds an act (the frame, §3, *Held, or not held*).
#[derive(Clone, Copy, Debug)]
pub enum Holds<'a> {
    /// Not held.
    No,
    /// Held and not opened: locked, and the key not given. "A verifier that
    /// holds a private act and not its key holds the act in part"; its outside
    /// "is readable by whoever holds the act" (the frame, §3).
    InPart(&'a Outside),
    /// Held fully.
    Fully(&'a Outside, &'a Inside),
}

impl Holds<'_> {
    /// What the verifier lacks of the act: one ground, whichever part asks.
    /// `None` where it holds the act fully.
    pub fn lacking(&self, act: &Hash) -> Option<Lacking> {
        match self {
            Holds::No => Some(Lacking::Act(*act)),
            Holds::InPart(_) => Some(Lacking::Key(*act)),
            Holds::Fully(..) => None,
        }
    }
}

/// How a verifier holds a specification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldsSpecification {
    No,
    /// Held, and not implemented, or not adopted.
    Held,
    /// Held and implemented, so that the verifier reads acts under it.
    Implemented,
}

impl HoldsSpecification {
    /// What the verifier lacks of the specification: "not held, not implemented
    /// and not adopted are read alike here" (the frame, §5).
    pub fn lacking(self, specification: &Hash) -> Option<Lacking> {
        (self != HoldsSpecification::Implemented).then_some(Lacking::Specification(*specification))
    }
}

/// What a verifier holds, as every part's checker asks it, so that each gives
/// *unchecked* with the same ground.
pub trait Holdings {
    fn act(&self, id: &Hash) -> Holds<'_>;
    fn specification(&self, fingerprint: &Hash) -> HoldsSpecification;
}

/// The names of the six parts that define acts, as the caller gives them: "The
/// values are fixed at the freeze" (the frame, §6; Development, rule 21). A
/// part whose name is not given is, to this verifier, a specification it does
/// not implement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Names {
    pub identity: Option<Hash>,
    pub text: Option<Hash>,
    pub envelopes: Option<Hash>,
    pub money: Option<Hash>,
    pub agreements: Option<Hash>,
    pub development: Option<Hash>,
}

impl Names {
    /// The specification an act's `spec` names.
    pub fn read(&self, spec: &Hash) -> Specification {
        [
            (self.identity, Part::Identity),
            (self.text, Part::Text),
            (self.envelopes, Part::Envelopes),
            (self.money, Part::Money),
            (self.agreements, Part::Agreements),
            (self.development, Part::Development),
        ]
        .into_iter()
        .find(|(name, _)| name.as_ref() == Some(spec))
        .map_or(Specification::Published(*spec), |(_, p)| p.into())
    }
}
