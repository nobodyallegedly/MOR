# Codemeister: Identity's formats and own-bytes checks to the text

> **The wish of this stint, in his words (10 December 2026):** "We’re working towards a final draft."

> **Two warnings that stand over every session that touches Agreements, in his words:** "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". This session touches Identity's code and nothing of Agreements.

**How this session works, in one line (shown to him before it ran):** a fresh session brings Identity's formats and the checks a verifier makes from an act's own bytes to Identity's part of the text as it stands: the two founding schemes tied to the two keys and scheme 3 named and not given, the declarations list with its pair-once rule, the inside's field 7 not read, every format sentence of Identity's §3; it regenerates the vectors, reports through the answers contract where that is merged and through Identity's own words where it is not, leaves the chain verifier's rotation logic as it is, and reports the gap between that logic and Identity's §4; it edits no text.

## Who you are, and the rules that bind you

You are the codemeister, a fresh session, in the repository `nobodyallegedly/MOR`, at max effort. Read `CLAUDE.md` and `docs/state-of-mor.md` first. The author is written **Nobody, allegedly** in everything that enters the repository (files, commits, branch names, pull requests); never his personal name or any nickname. The repository is public: no server addresses, no keys, no operational details. **Never ask for or paste private keys, signing words or key files**; test identities only, derived from labels as `core/vectors/README.md` says; no real money.

You decide nothing about the protocol. The text is the specification; where it is silent or unclear, you implement what it does say, stop there, and write the question in your report. Writing code is also a review: every case a format admits and no rule answers, every rule that cannot be checked from the bytes, every two readings one sentence fits, is a finding for your report's part 5, never a silent choice. Identity is the chapter everything stands on; a change you are not sure the text asks for is one you do not make.

## The text, and what you read

- **The text**: `docs/mir/next/MIR.md` on `origin/main` at commit `b1ea9478` (sha256 `61c8c52a3919ed96abbe40904a8270ab1a00b49ff557a8e7892e4c7e2749ff05`, 1,946 lines), or main's head if the lead has merged the answers contract since (your report says which commit you read; the text itself has not moved in Identity since that commit unless `docs/mir/next/decided-edits.md` says so under a later date). Not `docs/mir/MIR.md`.
- **The frame**: §3 whole (the shape of an act, the outside and the inside with their field tables, field 7 of the inside "not written, and never reused"; the founding schemes, "two, each tied to one of an identity's keys: scheme 1 is the signing key's, scheme 2 the chain key's", "Scheme 3 is named and not given"; the content key; Sequences; Numbered lines; Chains); §5 (the answers); §8.
- **Identity whole**: §2, §3 (the conventions; the keys and their schemes, the table with its lengths and its "used by" column, which "is a rule"; the forms, `declaration` with its pair-once sentence; the genesis, the rotation, the routes, the end and the rest of the types with their field tables and their "No other field is written" sentences), §4 (the rules; those that read the act's own bytes are this session's; those that read other acts, rotations that count, kept tips, receipts, objections, succession, are not), §7 (the answers table, whose first rows are formats'), §8.
- **The record of the decisions that moved Identity since the code was written**: `docs/mir/next/decided-edits.md` (20 December onward: the schemes; 30 December: the pair-once rule), read for what changed and never for a rule the text does not carry.
- **The code**: `core/src/identity.rs` (the formats and checks of the older draft), `core/src/sig.rs` (the three schemes as the older draft had them), `core/src/act.rs` (the shape; it reads the inside's field 7 as the older draft's acknowledgements, which the text no longer writes: report-money-rules-1, part 5, its last item), `core/src/chain.rs` (the chain verifier: you touch it only where a format or an own-bytes check you change is called from it; its rotation logic is not this session's), `core/src/answers.rs` if present (the answers contract: report through it; if it is not on main yet, report through Identity's own words as `money/rules.rs` did before it and say so); `core/examples/gen_vectors.rs` and `core/examples/support/`, `core/vectors/README.md`, `check.py`, `sigs.py`, `signatures.json`, `sequence-three-acts.json`, `open-act.json` and the other vector files that carry Identity acts. The pinned toolchain: `RUSTUP_TOOLCHAIN=stable cargo …`.

## Part A. The schemes

1. Scheme 1 for the signing key, scheme 2 for the chain key, as the table and its "used by" column say, checked at every chain act (rules 1 and 8) and at every everyday act's binding (rule 7); a key or a signature of a founding scheme whose length is not the table's, invalid; scheme 3 "named and not given": no verifier verifies under it, and an act signed under it is answered as the text says of a scheme a verifier does not implement, with the ground naming scheme 3. Remove the older draft's scheme 3 implementation and anything that let a key of one scheme sign where the other's is required.
2. `sigs.py` and `signatures.json` regenerated from the same labels; `check.py` agrees.

## Part B. The formats

For every type of Identity's §3: the field tables as the text has them (numbers, kinds, required column), the "No other field is written" sentences, the forms (`declaration` with "within one chain act, each pair of specification and kind appears once; a chain act whose list carries a pair twice is outside the format, not an Identity act"), and the frame's inside without field 7 (`act.rs`: the field is not read, and an act that carries it is outside the shape as the frame's Closed formats say of a key a format does not list, or whatever the frame says of the inside's keys: read it and follow it, reporting the sentence). Each format fault answered with the word Identity's §7 gives it. Vectors for every type: within the format; outside it by each way the text names; regenerated, never written by hand.

## Part C. The own-bytes checks of §4

Implement, through the answers contract where it is merged, the checks of Identity's §4 that read the act's own bytes and nothing else: the genesis's (rule 1: no `signer`, no `binding`, no `prev`, no `objects`; the scheme and key of its signature against field 0; the commitment; and the rest the rule lists), the rotation's first steps (rule 8, as far as they read the rotation's own bytes: the outside's fields, the inside's, the position, the scheme), the routes' version sentence, the end's, and every "X is invalid" of §3 and §4 that names only the act's own fields. Stop where a rule reads another act (the previous chain act, the binding, a receipt, an objection, a kept tip): that is the chain verifier's, and the next Identity session's; say at each stop which rule and which act it would need.

## Part D. The chain verifier

Change `chain.rs` only where Parts A to C change a function it calls (a scheme check, a format read), keeping its decisions as they are, and list each touch. Then write, as part 6 of your report, the gap between its rotation logic and Identity's §4 as the text now stands: rule by rule, what the verifier does today, what the text says, and whether the two agree, disagree, or the verifier does something the text no longer has (the older draft's acknowledgements, disputes, scoped keys, among others). That list is the brief of the next Identity session; you do not act on it.

## Green

`cargo build`, `cargo test -p mor-core`, `python3 core/vectors/check.py`, and `python3 money_check.py` from `core/vectors/` (Money's vectors carry Identity acts and must still agree) pass; `cargo fmt`; no warning you introduced; the vectors regenerate byte for byte from `gen_vectors`.

## The report: `docs/mir/next/report-identity-formats.md`

Short, in this order: (1) the commit you read and the branch's head; (2) the schemes: what changed, which vectors, which tests; (3) the formats: type by type, what the code now refuses and with which word, the vector counts before and after; (4) the own-bytes checks implemented, each with the text's sentence and the answer it gives, and where you stopped and why; (5) **what writing the formats and checks found**: every case a format admits that no rule of Identity answers, every sentence two readings fit, every place Identity's §7 and §4 give one fault two words or none, every place the frame's inside and Identity's formats disagree, each quoted with its rule number, reported and not fixed; (6) the gap list of Part D. Write nothing about effort or tokens. The report is a record of work and no decision; say so in its first line.

## When you are done

Commit on `claude/identity-formats`, push, open a pull request against `main` titled "Identity: the formats and the own-bytes checks to the text", whose body is the report's parts (1) to (3). Do not merge; do not edit `docs/mir/next/MIR.md`. Then tell the lead, in the conversation, the pull request number, the test and vector counts, and the number of items under part (5).
