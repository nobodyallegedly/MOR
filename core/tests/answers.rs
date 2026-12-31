//! The answers contract (`core/src/answers.rs`) against the sentences it rests
//! on: the words and the ground each takes, how an answer is displayed, the
//! direction, the two rules the text gives on how answers combine, and what the
//! record refuses to do. The quotes are of `docs/mir/next/MIR.md` at commit
//! `b1ea9478`, copied here, so that an edit of the text changes no test: a
//! difference is for a person to read.
//!
//! What the chain verifier gives in these types is in `tests/chain_record.rs`.

use mor_core::act::{ActError, Inside, Outside};
use mor_core::answers::{
    Anchoring, Answer, By, Ground, Holds, HoldsSpecification, Lacking, Names, Part, Reach, Record,
    Rule, Specification, SpecificationWord, Under, Word,
};
use mor_core::cbor::CborError;
use mor_core::hash::{sha256, Hash};
use mor_core::text::TextError;

fn id(what: &str) -> Hash {
    sha256(what.as_bytes())
}

fn ground(rule: Rule) -> Ground {
    Ground::new(rule, "a reason")
}

fn unchecked(lacking: Lacking, rule: Rule) -> Word {
    Word::Unchecked {
        lacking: vec![lacking],
        ground: ground(rule),
    }
}

fn shown(rests_on: Part, rule: Rule) -> Word {
    Word::Shown {
        what: "a thing".into(),
        rests_on,
        ground: ground(rule),
    }
}

// ---------------------------------------------------------------- the words

/// The frame's list (§5), in its order: each word, its definition, and the word
/// made with the ground that definition gives it.
fn the_frames_list() -> Vec<(&'static str, &'static str, Word)> {
    let (rule, act) = (|| Part::Money.at("rule 5(b)"), id("an act"));
    let by = |who, act| By {
        identity: id(who),
        act: id(act),
    };
    let agreements_and_money = "Each is given with its ground, as every word of this list is.";
    vec![
        (
            "valid",
            "the core can verify it. The act is held fully, and passes every check the core makes \
             from bytes",
            Word::Valid,
        ),
        (
            "not valid",
            "the act is held fully and fails a check the core makes.",
            Word::NotValid(ground(rule()).naming(act)),
        ),
        (
            "invalid",
            "the act's own bytes show that it cannot count as what it claims to be",
            Word::Invalid(ground(rule())),
        ),
        (
            "not an act",
            "the bytes are outside the shape of an act (§3). It is said with no layer's name.",
            Word::NotAnAct(ground(Part::Frame.at("§3"))),
        ),
        (
            "not an act of that layer",
            "the bytes have the shape of an act and fall outside the format of the type they claim",
            Word::NotAnActOfThatLayer(ground(Part::Money.at("§3"))),
        ),
        (
            "unchecked",
            "the verifier lacks something it would need to answer: an act it does not hold or \
             holds in part, a cMIP or a Module it does not implement, a key it was not given, a \
             relay a rule names that it could not reach.",
            Word::Unchecked {
                lacking: vec![
                    Lacking::Act(id("an act not held")),
                    Lacking::Specification(id("a cMIP or a Module")),
                    Lacking::Key(id("an act held in part")),
                    Lacking::Relay(id("a relay's operator")),
                ],
                ground: ground(rule()),
            },
        ),
        (
            "not shown",
            "the verifier lacks nothing, the acts it holds do not establish what is asked, and no \
             act held names it: no order between two acts, nothing to resolve, an act not yet \
             anchored. A verifier MUST state, with not shown, what is not shown and why, and, \
             where an act it does not hold might show it, that too.",
            Word::NotShown {
                what: "an order between two acts".into(),
                might_show: Some("an act that names both".into()),
                ground: ground(rule()),
            },
        ),
        (
            "shown",
            "the acts the verifier holds establish it under the rules. Of a thing that rests on a \
             higher layer, shown says that the act names it, and no more; the verdict is left to \
             the layer that holds the rule",
            shown(Part::Agreements, rule()),
        ),
        (
            "fork",
            "two held acts of one chain name the same predecessor (§3, Fork).",
            Word::Fork {
                tips: vec![id("one"), id("another")],
                predecessor: Some(id("the act both name")),
                ground: ground(rule()),
            },
        ),
        (
            "disputed",
            "an answer of Agreements only. … A disputed answer MUST name both: who disowned, with \
             the rotation, and who relied, with the act. It never names one as the one at fault.",
            Word::Disputed {
                disowned: by("who disowned", "the rotation"),
                relied: by("who relied", "the act"),
                ground: ground(Part::Agreements.at("rule 5.7.7")),
            },
        ),
        (
            "dissolved",
            agreements_and_money,
            Word::Dissolved(ground(rule())),
        ),
        (
            "not dissolved",
            agreements_and_money,
            Word::NotDissolved(ground(rule())),
        ),
        ("met", agreements_and_money, Word::Met(ground(rule()))),
        (
            "not met",
            agreements_and_money,
            Word::NotMet(ground(rule())),
        ),
        (
            "settled",
            agreements_and_money,
            Word::Settled(ground(rule())),
        ),
        (
            "not settled",
            agreements_and_money,
            Word::NotSettled(ground(rule())),
        ),
    ]
}

/// "The list is closed: a verifier MUST give one of these words and no other, and
/// no layer's part adds a word of its own" (the frame, §5).
#[test]
fn the_words_are_the_frames_list_and_no_other() {
    let list = the_frames_list();
    let words: Vec<_> = list.iter().map(|(word, _, _)| *word).collect();
    assert_eq!(words, Word::LIST);
    for (word, definition, w) in &list {
        assert_eq!(w.name(), *word, "{definition}");
    }
}

/// "one word of this list, given with its ground: the rule it is given under,
/// and the acts it rests on" (the frame, §5). Each word is taken apart here with
/// no arm left over: a seventeenth word, or a word whose ground is another, does
/// not compile.
#[test]
fn each_word_takes_the_ground_its_definition_gives_it() {
    for (word, definition, w) in the_frames_list() {
        let (given_with, g) = match &w {
            Word::Valid => (vec![], None),
            Word::NotValid(g)
            | Word::Invalid(g)
            | Word::NotAnAct(g)
            | Word::NotAnActOfThatLayer(g)
            | Word::Dissolved(g)
            | Word::NotDissolved(g)
            | Word::Met(g)
            | Word::NotMet(g)
            | Word::Settled(g)
            | Word::NotSettled(g) => (vec![], Some(g)),
            Word::Unchecked { lacking, ground } => {
                (lacking.iter().map(lacks).collect(), Some(ground))
            }
            Word::NotShown {
                what,
                might_show,
                ground,
            } => {
                assert!(!what.is_empty() && might_show.is_some());
                (vec!["what is not shown", "might show it"], Some(ground))
            }
            Word::Shown {
                what,
                rests_on,
                ground,
            } => {
                assert!(!what.is_empty() && *rests_on == Part::Agreements);
                (vec!["rests on a higher layer"], Some(ground))
            }
            Word::Fork {
                tips,
                predecessor,
                ground,
            } => {
                assert!(tips.len() == 2 && predecessor.is_some());
                (vec!["two held acts", "the same predecessor"], Some(ground))
            }
            Word::Disputed {
                disowned,
                relied,
                ground,
            } => {
                assert_ne!(disowned, relied);
                let both = vec![
                    "who disowned, with the rotation",
                    "who relied, with the act",
                ];
                (both, Some(ground))
            }
        };
        for part in given_with {
            assert!(definition.contains(part), "{word}: {part}");
        }
        assert_eq!(w.ground(), g, "{word}");
        // Valid's ground is the part alone; every other word gives its rule and
        // its reason: "Every refusal states its reason."
        assert_eq!(g.is_none(), word == "valid");
        if let Some(Ground { rule, names, why }) = g {
            assert!(!rule.at.is_empty() && !why.is_empty(), "{word}");
            assert!(names.iter().all(|n| w.names().contains(n)), "{word}");
        }
    }
}

/// The four things the definition of *unchecked* lists, in its words. The rest
/// are grounds its list has not: they are carried, and left open.
fn lacks(l: &Lacking) -> &'static str {
    match l {
        Lacking::Act(_) => "an act it does not hold",
        Lacking::Key(_) => "a key it was not given",
        Lacking::Specification(_) => "a cMIP or a Module it does not implement",
        Lacking::Relay(_) => "a relay a rule names that it could not reach",
        Lacking::Past(_) | Lacking::Unnamed { .. } | Lacking::AnswerOf(_) => {
            panic!("not in the frame's list: {l:?}")
        }
    }
}

/// Every act a word names, each once: what was lacking, the fork's tips and the
/// act they name, both sides of a dispute, then the ground's.
#[test]
fn a_word_names_the_acts_it_rests_on() {
    let (a, b, c) = (id("a"), id("b"), id("c"));
    let named = || ground(Part::Identity.at("rule 30")).naming(c).naming(a);
    let fork = Word::Fork {
        tips: vec![a, b],
        predecessor: Some(c),
        ground: named(),
    };
    assert_eq!(fork.names(), [a, b, c]);
    // Two invoice ends closing one invoice (Money, rule 14) name no one
    // predecessor: a fork all the same, its acts named.
    let ends = Word::Fork {
        tips: vec![a, b],
        predecessor: None,
        ground: ground(Part::Money.at("rule 14")),
    };
    assert_eq!(ends.names(), [a, b]);
    let lacking = vec![
        Lacking::Act(a),
        Lacking::Relay(id("an identity, no act")),
        Lacking::Past(b),
        Lacking::Key(a),
    ];
    let unchecked = Word::Unchecked {
        lacking,
        ground: named(),
    };
    assert_eq!(unchecked.names(), [a, b, c]);
    assert!(Word::Valid.names().is_empty());
}

// ------------------------------------------------------ whose answer, displayed

/// "Money, rule 5(b)", "Identity, rule 17", "the frame, §4": as the text cites.
#[test]
fn a_rule_is_cited_as_the_text_cites_it() {
    let rule = Part::Money.at("rule 5(b)");
    assert_eq!(rule.to_string(), "Money, rule 5(b)");
    assert_eq!(rule.within(Part::Money), "rule 5(b)");
    assert_eq!(rule.within(Part::Agreements), "Money, rule 5(b)");
    assert_eq!(
        Part::Identity.at("rule 17").to_string(),
        "Identity, rule 17"
    );
    assert_eq!(Part::Frame.at("§4").to_string(), "the frame, §4");
    assert_eq!(Part::Frame.at("§4").within(Part::Money), "the frame, §4");
}

/// "It is said with the layer's name, "not a Money act", or with the
/// specification's where a type a specification defines was named"; and *not an
/// act* "is said with no layer's name" (the frame, §5).
#[test]
fn an_answer_is_displayed_with_its_layers_name_and_its_qualifiers() {
    let says = |of: Specification, word| Answer::new(of, word).to_string();
    let outside = |of: Specification| {
        let format = Rule {
            of,
            at: "§3".into(),
        };
        says(of, Word::NotAnActOfThatLayer(ground(format)))
    };
    let not_an_act = [
        (Part::Identity, "not an Identity act"),
        (Part::Text, "not a Text act"),
        (Part::Envelopes, "not an Envelopes act"),
        (Part::Money, "not a Money act"),
        (Part::Agreements, "not an Agreements act"),
        (Part::Development, "not a Development act"),
    ];
    for (part, want) in not_an_act {
        assert_eq!(outside(part.into()), want);
    }
    let module = outside(Specification::Published(id("a Module")));
    assert!(
        module.starts_with("not a mspec1") && module.ends_with(" act"),
        "{module}"
    );
    let no_act = Word::NotAnAct(ground(Part::Frame.at("§3")));
    assert_eq!(says(Part::Frame.into(), no_act), "not an act");

    let shown = Answer::new(Part::Identity, Word::Valid).reaching(Reach::as_shown([id("the tip")]));
    assert_eq!(shown.to_string(), "valid, as shown");
}

/// "An answer carries one of the two qualifiers, or neither; never both. Where
/// an answer rests on the anchoring the Terms name, as anchored takes the place
/// of as shown." "**per anchoring**: Agreements' qualifier for an answer that
/// would differ under another anchoring, given with the other anchoring named"
/// (the frame, §5). As data: nothing of Agreements is computed.
///
/// The two warnings over anything of Agreements: "This version of agreements is
/// not to be used bare. Big warning needs to be placed on it." "If agreements
/// it’s always a cMIP".
#[test]
fn the_forms_agreements_alone_gives_are_carried_as_data() {
    let anchoring = |n: &str| Anchoring {
        record: id(&format!("record {n}")),
        module: id(&format!("the Module that reads record {n}")),
    };
    let rule = ground(Part::Agreements.at("rule 5.9.5"));
    let mut a = Answer::new(Part::Agreements, Word::NotDissolved(rule));
    a = a.reaching(Reach::as_shown([id("the acts held")]));
    assert_eq!(a.to_string(), "not dissolved, as shown");
    a = a.reaching(Reach::AsAnchored(anchoring("one")));
    a.per_anchoring.push(anchoring("another"));
    a.under.push(Under::Cmip(id("the cMIP that answered")));
    assert_eq!(a.to_string(), "not dissolved, as anchored, per anchoring");

    let mut b = Answer::new(Part::Agreements, Word::Valid);
    b.relied_on_set_aside = Some(By {
        identity: id("the party"),
        act: id("its act"),
    });
    assert_eq!(b.to_string(), "valid, relied on, set aside");
}

// ------------------------------------------- the record: the two combinators

/// Whose rules each layer judges by (the frame, §2): "Text, Envelopes, Money and
/// Agreements stack, in that order, on Identity. Among these four, a layer checks
/// an act by its own rules, by those of the stacked layers below it, and by
/// Identity's, on which everything rests; by nothing above." "An act of Identity
/// is checked in Identity alone, by Identity's rules, whatever rests on it."
/// "Development is read by every layer"; its own acts by "Envelopes', Text's and
/// Identity's" rules (Development, §7).
#[test]
fn the_direction_is_the_frames() {
    let by = |of: Part| -> String {
        let one = |other: Part| if of.judges_by(other) { 'x' } else { '.' };
        Part::ALL.into_iter().map(one).collect()
    };
    // Whose rules, across: the frame, Identity, Text, Envelopes, Money,
    // Agreements, Development.
    for (of, want) in [
        (Part::Frame, "xxxxxxx"),
        (Part::Identity, "xx....x"),
        (Part::Text, "xxx...x"),
        (Part::Envelopes, "xxxx..x"),
        (Part::Money, "xxxxx.x"),
        (Part::Agreements, "xxxxxxx"),
        (Part::Development, "xxxx..x"),
    ] {
        assert_eq!(by(of), want, "{}", of.name());
    }
    // A Module's act: "The frame's checks on every act apply to it; what else is
    // checked of it is that specification's" (Development, rule 16).
    let module = Specification::Published(id("a Module"));
    assert!(module.judges_by(module));
    assert!(module.judges_by(Part::Frame.into()) && module.judges_by(Part::Identity.into()));
    assert!(!module.judges_by(Part::Money.into()));
}

/// "a layer checks an act by its own rules, by those of the stacked layers below
/// it, and by Identity's, on which everything rests; by nothing above. Of what
/// rests on a layer above, it answers **shown** (§5), naming what it rests on"
/// (the frame, §2).
#[test]
fn a_layer_judges_by_its_own_rules_and_those_below_and_shows_what_rests_above() {
    let refuses = |of: Part, rule: Rule| Answer::new(of, Word::NotValid(ground(rule)));
    let frames = refuses(Part::Frame, Part::Identity.at("rule 5"));
    let identitys = refuses(Part::Identity, Part::Identity.at("rule 17"));
    let own = [
        refuses(Part::Money, Part::Money.at("rule 5(b)")),
        refuses(Part::Money, Part::Envelopes.at("rule 9")),
        refuses(Part::Money, Part::Text.at("rule 1")),
        refuses(Part::Money, Part::Frame.at("§4")),
        // Shown of a thing of its own layer, or of one below.
        Answer::new(Part::Money, shown(Part::Money, Part::Money.at("rule 8"))),
    ];
    let above = Answer::new(
        Part::Money,
        shown(Part::Agreements, Part::Money.at("rule 4")),
    );
    let no_place = [
        // By a rule above: "by nothing above".
        refuses(Part::Money, Part::Agreements.at("rule 5.5.1")),
        refuses(Part::Identity, Part::Money.at("rule 5")),
        // Of a layer that is neither Identity nor the act's own. Whether the act
        // counts in the agreement "is Agreements' answer" (the frame, §4), and
        // Agreements gives it of its own question.
        refuses(Part::Agreements, Part::Agreements.at("rule 5.5.1")),
        refuses(Part::Text, Part::Text.at("rule 14")),
        Answer::new(Specification::Published(id("a cMIP")), Word::Valid),
    ];

    let mut r = Record::new(id("a Money act"), Some(Part::Money.into()));
    let mut given = vec![above.clone(), identitys.clone(), frames.clone()];
    given.extend(own.clone());
    given.extend(no_place.clone());
    let back = r.judged_by_its_own_rules_and_those_below(given);
    assert_eq!(back, no_place);
    assert_eq!(r.frame(), [frames.clone()]);
    assert_eq!(r.identity(), [identitys.clone()]);
    assert_eq!(r.own(), own);
    assert_eq!(r.above(), [above.clone()]);
    let mut all = vec![frames, identitys.clone()];
    all.extend(own);
    all.push(above);
    assert_eq!(r.answers().cloned().collect::<Vec<_>>(), all);

    // An act of Identity: its own layer's answers are Identity's, and stand once.
    let mut r = Record::new(id("a rotation"), Some(Part::Identity.into()));
    assert_eq!(
        r.judged_by_its_own_rules_and_those_below([identitys.clone()]),
        []
    );
    assert_eq!((r.identity(), r.own()), (&[identitys][..], &[][..]));

    // An act held in part: its inside unread, no layer answers of it but
    // Identity, by the outside, and the frame.
    let mut r = Record::new(id("a private act, its key not given"), None);
    let own = refuses(Part::Money, Part::Money.at("rule 5(b)"));
    assert_eq!(
        r.judged_by_its_own_rules_and_those_below([own.clone()]),
        [own]
    );
}

/// "An answer that depends on an unchecked answer is unchecked." (The frame, §5.)
#[test]
fn an_answer_that_depends_on_an_unchecked_answer_is_unchecked() {
    let act = id("a receipt");
    let text = Answer::new(
        Part::Money,
        unchecked(Lacking::Act(id("a Text act")), Part::Frame.at("§4")),
    );
    let binding = Answer::new(
        Part::Identity,
        unchecked(Lacking::Act(id("a rotation")), Part::Identity.at("rule 7")),
    );
    let fails = Answer::new(
        Part::Money,
        Word::NotValid(ground(Part::Money.at("rule 5(a)"))),
    );
    let mut r = Record::new(act, Some(Part::Money.into()));
    let given = [text.clone(), binding.clone(), fails.clone()];
    assert_eq!(r.judged_by_its_own_rules_and_those_below(given), []);

    let module = Under::Cmip(id("the cMIP it rests on"));
    let mut settled = Answer::new(
        Part::Money,
        Word::Settled(ground(Part::Money.at("rule 15")).naming(id("an invoice end"))),
    )
    .reaching(Reach::as_shown([id("the acts held")]));
    settled.under.push(module.clone());

    // On Identity's answers, one of them unchecked: unchecked, lacking what that
    // one lacked, under the rule that asked. The reach of the word it would have
    // been goes with that word; the cMIP is named still.
    let on_identity = |a: &Answer| a.of == Part::Identity.into();
    let got = r.unchecked_if_it_depends_on_unchecked(settled.clone(), on_identity);
    let Word::Unchecked { lacking, ground: g } = &got.word else {
        panic!("{got}")
    };
    assert_eq!(*lacking, [Lacking::Act(id("a rotation"))]);
    assert_eq!(g.rule, Part::Money.at("rule 15"));
    assert_eq!(g.names, [id("an invoice end"), act]);
    assert!(g.why.contains("depends on an unchecked answer"));
    assert_eq!((got.of, &got.reach), (Part::Money.into(), &None));
    assert_eq!(got.under, [module]);

    // On both unchecked answers: what both lacked, each thing once.
    let twice = r.unchecked_if_it_depends_on_unchecked(got, |_| true);
    let Word::Unchecked { lacking, .. } = &twice.word else {
        panic!("{twice}")
    };
    let mut both = [
        Lacking::Act(id("a rotation")),
        Lacking::Act(id("a Text act")),
    ];
    both.sort_by_key(|l| format!("{l:?}"));
    let mut lacking = lacking.clone();
    lacking.sort_by_key(|l| format!("{l:?}"));
    assert_eq!(lacking, both);

    // On an answer that fails, on none, or on none that is unchecked: it stands.
    // What follows from a failing answer is the rule's that asks, not this one's.
    for depends_on in [
        (|a: &Answer| matches!(a.word, Word::NotValid(_))) as fn(&Answer) -> bool,
        |_| false,
    ] {
        let got = r.unchecked_if_it_depends_on_unchecked(settled.clone(), depends_on);
        assert_eq!(got, settled);
    }
    let empty = Record::new(act, Some(Part::Money.into()));
    let got = empty.unchecked_if_it_depends_on_unchecked(settled.clone(), |_| true);
    assert_eq!(got, settled);

    // "Valid" has no ground of its own to keep: the frame's sentence is it.
    let valid = Answer::new(Part::Money, Word::Valid);
    let got = r.unchecked_if_it_depends_on_unchecked(valid, |_| true);
    assert_eq!(got.word.ground().unwrap().rule, Part::Frame.at("§5"));
}

// ------------------------------------------------- what the record refuses

/// Where one check of a part fails and another is unchecked, "the text does not
/// yet say which word stands" (the question "B8",
/// `docs/lead/notes/2026-12-31-money-second-coffee.md`): the record keeps both.
#[test]
fn a_check_that_fails_and_one_that_is_unchecked_stay_two_answers() {
    let fails = Answer::new(
        Part::Money,
        Word::NotValid(ground(Part::Money.at("rule 5(a)"))),
    );
    let cannot = Answer::new(
        Part::Money,
        unchecked(Lacking::Act(id("a rotation")), Part::Money.at("rule 5(b)")),
    );
    for given in [[&fails, &cannot], [&cannot, &fails]] {
        let mut r = Record::new(id("a receipt"), Some(Part::Money.into()));
        let back = r.judged_by_its_own_rules_and_those_below(given.map(Clone::clone));
        assert_eq!(back, []);
        assert_eq!(r.own().iter().collect::<Vec<_>>(), given);
    }
}

/// The record gives no verdict over the whole and no word of a part: there is no
/// function for one. Every public function of [`Record`] is named here; the two
/// that combine answers are the two the text has a sentence for. A new one is a
/// rule, and needs its sentence.
#[test]
fn the_record_has_no_function_that_folds() {
    let source = include_str!("../src/answers.rs");
    let blocks: Vec<&str> = source
        .split("\nimpl")
        .skip(1)
        .filter(|b| b.lines().next().unwrap().contains("Record"))
        .collect();
    let [record] = blocks[..] else {
        panic!("one `impl` of the record, and no trait of another kind: {blocks:?}")
    };
    let functions: Vec<&str> = record
        .split("pub fn ")
        .skip(1)
        .map(|f| f.split(['(', '<']).next().unwrap())
        .collect();
    let kept = [
        "new",
        "act",
        "of",
        "frame",
        "identity",
        "own",
        "above",
        "specifications",
        "answers",
        "keep_word",
    ];
    let combine = [
        "judged_by_its_own_rules_and_those_below",
        "unchecked_if_it_depends_on_unchecked",
    ];
    assert_eq!(functions, [&kept[..], &combine[..]].concat());

    // An empty record says nothing for the act, and nothing against it.
    let r = Record::new(id("an act"), Some(Part::Money.into()));
    assert_eq!(r.answers().count(), 0);
}

/// "What a Module computes in its own words (a rail's valid, invalid, pending and
/// unknown among them) is the Module's and is kept apart from these words" (the
/// frame, §5); "given with the Module's fingerprint and the trusted party it
/// rests on (rule 10)" (Money, rule 9).
#[test]
fn the_words_of_a_specification_are_kept_apart() {
    let mut r = Record::new(id("a receipt"), Some(Part::Money.into()));
    let word = SpecificationWord {
        specification: id("a rail Module"),
        word: "valid".into(),
        trusted_party: Some("the bank whose statement it read".into()),
    };
    r.keep_word(word.clone());
    assert_eq!(r.specifications(), [word.clone()]);
    assert_eq!(
        r.answers().count(),
        0,
        "a rail's valid is no valid of the core's"
    );

    // Money's own answer on it carries that word, and the party with it: "a
    // verifier MUST carry the name with every answer that rests on the proof".
    let mut a = Answer::new(
        Part::Money,
        unchecked(
            Lacking::AnswerOf(word.specification),
            Part::Money.at("rule 9"),
        ),
    );
    a.under.push(Under::Stated(word));
    assert_eq!(r.judged_by_its_own_rules_and_those_below([a.clone()]), []);
    assert_eq!(r.own(), [a]);
}

// ---------------------------------------------------- what a verifier holds

/// "An act counts for a verifier only once the verifier holds it fully." "A
/// verifier that holds a private act and not its key holds the act in part"
/// (the frame, §3). "Of a specification, not held, not implemented and not
/// adopted are read alike here" (§5). One ground for each, whichever part asks.
#[test]
fn what_is_lacking_is_said_in_one_way() {
    let act = id("an act");
    let outside = Outside {
        signer: None,
        binding: None,
        inside_commitment: [0; 32],
        locked_hash: [0; 32],
        nonce: [0; 24],
        content_key: None,
        to: None,
    };
    let inside = Inside {
        spec: [0; 32],
        type_: 0,
        prev: None,
        objects: None,
        payload: vec![],
        position: None,
        summary: None,
        acks: None,
        refs: None,
        hint: None,
        salt: [0; 16],
        for_: None,
    };
    assert_eq!(Holds::No.lacking(&act), Some(Lacking::Act(act)));
    assert_eq!(
        Holds::InPart(&outside).lacking(&act),
        Some(Lacking::Key(act))
    );
    assert_eq!(Holds::Fully(&outside, &inside).lacking(&act), None);

    let spec = id("a specification");
    let lacks = Some(Lacking::Specification(spec));
    assert_eq!(HoldsSpecification::No.lacking(&spec), lacks);
    assert_eq!(HoldsSpecification::Held.lacking(&spec), lacks);
    assert_eq!(HoldsSpecification::Implemented.lacking(&spec), None);

    // A part whose name the verifier was not given is a specification like any
    // other to it.
    let names = Names {
        money: Some(id("Money")),
        ..Names::default()
    };
    assert_eq!(names.read(&id("Money")), Part::Money.into());
    let agreements = id("Agreements");
    assert_eq!(
        names.read(&agreements),
        Specification::Published(agreements)
    );
}

/// "Bytes outside the shape of the outside or of the inside, or nested too deep,
/// are not an act. An act whose locked bytes do not hash to its locked hash, or
/// whose key does not open them, or whose inside does not hash to its commitment,
/// is invalid" (the frame, §3, Opening); a text string that is not canonical:
/// invalid, "naming the lowest-numbered of rules 7 to 12 the string breaks"
/// (Text, §7); a private act and not its key: unchecked (§3, Public and private).
#[test]
fn the_frames_own_answers_on_the_bytes() {
    let act = id("an act");
    let says = |e: ActError| {
        let a = e.answer(Some(act));
        let g = a.word.ground().unwrap();
        assert_eq!((a.of, &g.names[..]), (Part::Frame.into(), &[act][..]));
        assert_eq!(g.why, e.to_string());
        (a.to_string(), g.rule.to_string())
    };
    let want = |word: &str, rule: &str| (word.to_string(), rule.to_string());
    let shape = want("not an act", "the frame, §3");
    assert_eq!(says(ActError::Shape("a field")), shape);
    assert_eq!(says(ActError::Cbor(CborError::UnexpectedEnd)), shape);
    let opening = want("invalid", "the frame, §3");
    assert_eq!(says(ActError::LockedHash), opening);
    assert_eq!(says(ActError::Unlock), opening);
    assert_eq!(says(ActError::InsideCommitment), opening);
    assert_eq!(
        says(ActError::Text(TextError::NotNfc)),
        want("invalid", "Text, rule 12")
    );
    assert_eq!(says(ActError::NoKey), want("unchecked", "the frame, §3"));
    let Word::Unchecked { lacking, .. } = ActError::NoKey.answer(Some(act)).word else {
        unreachable!()
    };
    assert_eq!(lacking, [Lacking::Key(act)]);
}
