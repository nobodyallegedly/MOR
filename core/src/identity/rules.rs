//! The rules of Identity that an act's own bytes decide (the MIR, Identity, §3
//! and §4), and no other act.
//!
//! | act | what the text asks | answer |
//! | --- | --- | --- |
//! | genesis | rule 1: no `signer`, `binding`, `prev` or `objects`; signed with the key field 0 declares, a key of scheme 1; a commitment of scheme 2 at field 1; a home rule that fits its homes (rule 2) | invalid |
//! | genesis | rule 14, The end: it carries no end | invalid |
//! | rotation | rule 6: not signed with a signing key | invalid |
//! | rotation | rule 8: `signer`, and no `binding` or `prev`; a position from 1; signed under scheme 2; a key of scheme 1 at field 2 and a commitment of scheme 2 at field 3; a home rule that fits the homes written beside it (rule 2); homes, where it is homeless (rule 41) | invalid |
//! | rotation | type 1: an end's value is `true` or an `other-side` | invalid |
//! | genesis, rotation | §3: the signing key declared has the length its scheme sets | invalid |
//! | genesis, rotation | rule 37: an audit declared is satisfiable | invalid |
//! | routes | type 3: field 1 written from version 2, and only then; no version 0 | invalid |
//! | every other type | §3: `signer`, `binding` and `prev` | invalid |
//! | every type but the rotation, and an act of any other specification | rule 7: not signed with a chain key | invalid |
//! | every type but a link's three | rule 56: a public act | invalid |
//!
//! The act's own signature is checked beside these ([`crate::sig::check_act`]).
//!
//! **Each answer apart.** [`check`] gives one answer for each rule that has one
//! to give, in the answers contract's types ([`crate::answers`]), and never
//! folds two into one verdict. Of one rule's checks the first that fails is its
//! reason, in the order the rule lists them.
//!
//! **Never "valid".** That nothing here is against an act says no more than
//! that: valid is every check of every layer (the frame, §5).
//!
//! **Where it stops.** At every rule that reads another act, which is the chain
//! verifier's ([`crate::chain`]):
//!
//! | act | rule | the act it needs |
//! | --- | --- | --- |
//! | rotation | 8 | the chain act field 0 names: its commitment, its position, and the homes or the home rule this one leaves in effect |
//! | rotation | 16 | the sequence of each kept tip |
//! | everyday act | 7 | the chain act `binding` names |
//! | home receipt | 21 | the chain act it names |
//! | cosignature | 38 | the log summary it names |
//! | objection, absence statement | 44, 45 | the homeless rotation, and the chain before it, which names the old homes and the auditors |
//! | escape endorsement | 48 | the homeless rotation, and the chain act before it |
//! | routes | 57 | the routes act field 1 names |
//! | name withdrawal | 57 | the name act it names |
//! | link confirmation, link termination | 53, 54 | the claim it names |
//!
//! **Left unanswered, and no decision.** Where the text gives a case no word,
//! nothing is answered here: `for` on an act of Identity, which "MUST NOT" carry
//! it (the frame, §4), is one; an end whose value is `null`, of which two
//! sentences say two things, is another. `docs/mir/next/report-identity-formats.md`,
//! part 5, lists them all, and the places where the text can be read to give two
//! words and one is taken here.

use super::{
    audit_valid, kinds, read_act, rule_valid, Audit, Declaration, End, Genesis, IdentityAct,
    OtherSide, Rotation, SigningKey,
};
use crate::act::{Act, Inside};
use crate::answers::{Answer, Ground, Part, Word};
use crate::cbor::Value;
use crate::envelopes::Version;
use crate::hash::Hash;
use crate::sig;

/// What an act of Identity carries, where these rules have nothing against it;
/// otherwise every answer they give against it, each marked Identity's. "Not an
/// Identity act" is one of them, and then the only one: no rule is asked of
/// such an act.
///
/// An act of any other specification is asked rule 7 alone, and is `None` where
/// that has nothing against it.
pub fn check(
    identity: &Hash,
    act: &Act,
    inside: &Inside,
) -> Option<Result<IdentityAct, Vec<Answer>>> {
    let read = match read_act(identity, inside) {
        None => return by_chain_key(act).map(|against| Err(vec![against])),
        Some(Err(e)) => return Some(Err(vec![e.into()])),
        Some(Ok(read)) => read,
    };
    let link = matches!(
        read,
        IdentityAct::LinkClaim(_) | IdentityAct::LinkConfirmation | IdentityAct::LinkTermination
    );
    let mut against = vec![];
    against.extend(match read {
        IdentityAct::Rotation(_) => by_signing_key(act),
        _ => by_chain_key(act),
    });
    if !act.outside.is_public() && !link {
        against.push(invalid(
            "rule 56",
            "a private act of Identity is a link claim, a link confirmation or a link termination",
        ));
    }
    match &read {
        IdentityAct::Genesis(g) => genesis(identity, act, inside, g, &mut against),
        IdentityAct::Rotation(r) => rotation(identity, act, inside, r, &mut against),
        other => {
            let o = &act.outside;
            if o.signer.is_none() || o.binding.is_none() || inside.prev.is_none() {
                against.push(invalid(
                    "§3",
                    "an everyday act carries `signer`, `binding` and `prev`",
                ));
            }
            if let IdentityAct::Routes(r) = other {
                against.extend(version(&r.version));
            }
        }
    }
    Some(if against.is_empty() {
        Ok(read)
    } else {
        Err(against)
    })
}

/// Rule 7, asked of an act of any specification that is no rotation: "An act
/// signed with a chain key MUST be a rotation; any other act so signed is
/// invalid". A signature under scheme 2 is a chain key's: "the signing key is of
/// scheme 1 and the chain key of scheme 2" (§3). So whichever chain act the
/// `binding` names, held or not, it did not bind the key.
pub fn by_chain_key(act: &Act) -> Option<Answer> {
    (act.signature.scheme == sig::SLH_128S)
        .then(|| invalid("rule 7", "signed with a chain key, and no rotation"))
}

/// Rule 6, asked of a rotation signed with a signing key: "such an act claiming
/// type 0 or 1 is invalid, the genesis excepted". A signature under scheme 1 is
/// a signing key's (§3), whichever key the chain act before it committed.
fn by_signing_key(act: &Act) -> Option<Answer> {
    (act.signature.scheme == sig::SCHNORR).then(|| {
        invalid(
            "rule 6",
            "signed with a signing key, which never adds to the identity chain",
        )
    })
}

/// The end a rotation declares (type 1; rule 14, The end), or the answer against
/// it; `None` where it declares none.
///
/// The answer is **the end's and never the rotation's**: "An end whose protocol
/// is MOR is not valid, naming this paragraph, and the rotation carrying it still
/// counts by its own checks while the identity does not end by it." An end of
/// another value is [`check`]'s, and the rotation's.
pub fn end(identity: &Hash, r: &Rotation) -> Option<Result<End, Answer>> {
    let end = End::decode(end_value(identity, &r.declarations)?).ok()?;
    Some(match end {
        End::Transfer(to) if to.protocol == OtherSide::MOR => {
            let ground = Ground::new(
                Part::Identity.at("rule 14, The end"),
                "an end whose protocol is MOR: the identity does not end by it",
            );
            Err(Answer::new(Part::Identity, Word::NotValid(ground)))
        }
        end => Ok(end),
    })
}

/// The value a chain act declares at the end's kind. A `null` is left out: of a
/// declaration it "removes the kind", and of an end "any other value is invalid".
fn end_value<'a>(identity: &Hash, declarations: &'a Option<Vec<Declaration>>) -> Option<&'a Value> {
    declarations
        .iter()
        .flatten()
        .find(|d| d.spec == *identity && d.kind == kinds::END)?
        .value
        .as_ref()
}

/// Rule 1, and what §3 and rules 14 and 37 say of a genesis.
fn genesis(identity: &Hash, act: &Act, inside: &Inside, g: &Genesis, against: &mut Vec<Answer>) {
    let o = &act.outside;
    against.extend(first_failing(
        "rule 1",
        &[
            (
                o.signer.is_some() || o.binding.is_some(),
                "its outside carries `signer` or `binding`",
            ),
            (
                inside.prev.is_some() || inside.objects.is_some(),
                "its inside carries `prev` or `objects`",
            ),
            (
                !g.signing_key.made(&act.signature),
                "it is not signed with the signing key its field 0 declares",
            ),
            (
                g.signing_key.scheme != sig::SCHNORR,
                "the signing key at field 0 is not of scheme 1",
            ),
            (
                g.chain_key.scheme != sig::SLH_128S,
                "the chain key commitment at field 1 does not name scheme 2",
            ),
            (
                g.rule.is_some_and(|r| !rule_valid(&r, &g.homes, None)),
                "its home rule does not fit its homes (rule 2)",
            ),
        ],
    ));
    against.extend(key_length(&g.signing_key));
    against.extend(g.audit.as_ref().and_then(audit));
    if end_value(identity, &g.declarations).is_some() {
        against.push(invalid("rule 14, The end", "a genesis carries no end"));
    }
}

/// Rule 8 as far as the rotation's own bytes go, and what §3 and rule 37 say of
/// a rotation.
fn rotation(identity: &Hash, act: &Act, inside: &Inside, r: &Rotation, against: &mut Vec<Answer>) {
    let o = &act.outside;
    // "a home rule in effect after it fits the homes in effect after it": both
    // are in these bytes only where the rotation writes both.
    let misfit = match (&r.rule, &r.homes) {
        (Some(Some(rule)), Some(homes)) => !rule_valid(rule, homes, o.signer.as_ref()),
        _ => false,
    };
    against.extend(first_failing(
        "rule 8",
        &[
            (
                o.signer.is_none() || o.binding.is_some(),
                "its outside lacks `signer` or carries `binding`",
            ),
            (inside.prev.is_some(), "its inside carries `prev`"),
            (r.position == 0, "its position is 0, and not 1 or more"),
            (
                act.signature.scheme != sig::SLH_128S,
                "it is not signed under scheme 2, the chain key's",
            ),
            (
                r.signing_key.scheme != sig::SCHNORR,
                "the signing key at field 2 is not of scheme 1",
            ),
            (
                r.chain_key.scheme != sig::SLH_128S,
                "the chain key commitment at field 3 does not name scheme 2",
            ),
            (misfit, "its home rule does not fit its homes (rule 2)"),
            (
                r.homeless && r.homes.is_none(),
                "it is homeless and names no new homes (rule 41)",
            ),
        ],
    ));
    against.extend(key_length(&r.signing_key));
    against.extend(r.audit.iter().flatten().next().and_then(audit));
    if let Some(Err(e)) = end_value(identity, &r.declarations).map(End::decode) {
        against.push(invalid("type 1", e.0));
    }
}

/// "A key … of a founding scheme whose length is not the table's makes the act
/// invalid" (§3).
fn key_length(key: &SigningKey) -> Option<Answer> {
    let (length, _) = sig::lengths(&key.scheme)?;
    (key.key.len() != length).then(|| {
        invalid(
            "§3",
            "the signing key it declares is not of the length its scheme sets",
        )
    })
}

/// "a chain act carrying an audit that is not [satisfiable] is invalid" (rule
/// 37).
fn audit(a: &Audit) -> Option<Answer> {
    (!audit_valid(a)).then(|| {
        invalid(
            "rule 37",
            "the threshold of its audit is not from 1 to the number of distinct auditors",
        )
    })
}

/// "Version 0, version 1 with field 1 written, or a later version without it, is
/// invalid" (type 3).
pub fn version(v: &Version) -> Option<Answer> {
    let why = match (v.version, v.previous) {
        (0, _) => "version 0: the first is version 1",
        (1, Some(_)) => "version 1 with field 1 written",
        (2.., None) => "a later version without field 1",
        _ => return None,
    };
    Some(invalid("type 3", why))
}

/// One rule's answer: the first of its checks that fails, of `(fails, why)` in
/// the rule's order.
fn first_failing(rule: &'static str, checks: &[(bool, &'static str)]) -> Option<Answer> {
    let (_, why) = checks.iter().find(|(fails, _)| *fails)?;
    Some(invalid(rule, why))
}

fn invalid(rule: &'static str, why: &'static str) -> Answer {
    let ground = Ground::new(Part::Identity.at(rule), why);
    Answer::new(Part::Identity, Word::Invalid(ground))
}
