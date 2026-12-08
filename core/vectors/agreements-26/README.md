# Vectors: Agreements draft 26, in the bytes of encoding 3 (verifier 3, the form pass)

**This version of Agreements is not to be used bare.** Every answer about what an agreement does is a cMIP's; the stubs here are stand-ins, for tests only.

**In plain words.** Each case here is one or more complete acts, as bytes, and the answer a verifier of draft 26 must give about them. The checker's files (`valid.json`, `invalid.json`) say whether the last act passes, is rejected (not an Agreements act), is invalid (a grammar rule of draft 26 named), or is not this encoding. The grammar file (`grammar.json`) asks a question of the acts held (are these Terms complete, is this agreement dissolved, does this act count in that signer's name) and gives the grammar's answer: its word, the rule named, how it is qualified, and why. The answers come from the texts, never from code: no verifier of encoding 3 exists yet. Each case quotes the sentences that decide it (`decides`), each found word for word in draft 26 or encoding 3 at commit 6c4d9125 (two marked exceptions, below).

**Which texts.** Draft 26 and encoding 3 at commit 6c4d9125 (branch `claude/draft-26-outline-vbtvu7`; draft 26 as the scribe's session P20 left it, after P19: no clock, anchoring; encoding 3 with the codemeister's bytes of pull request 516, after P18 (pull request 544) and after P19 (pull request 550), P19, P20 and the codemeister after P20 changing no byte, key or E-rule). Draft 26 is copied unchanged to `docs/agreements-from-scratch/draft-26.md` (plain sha256 `44af221f…5b56`). Its spec hash, which every act here carries, is encoding 3's E2 value, `7ddb3b11…879a`; a test checks it against the file. The vectors were first written at df056f6d (draft 26 before P17, spec hash `ef76c34a…928e`), re-signed on P17 (927ac990, `ff4f4700…5d39`) with no answer moved, re-signed on P19 with no answer moved, and then brought to P18 and P19: `under` gone, `for` naming an agreement only, the power whose sort names another layer's act type; then re-signed on P20 (`7ddb3b11…879a`), the three moves expected and no other made: the note for a pair's `spec` not held names 5.2.6, `per clock` reads `as anchored` and the clock reads anchoring, and nothing for 5.6.4. Two grammar cases (lines 66 and 67) ask whether an obligation is met, which draft 26 now answers **met** or **not met**: their word is kept as it was, with §3.6's sentence as P19 left it, and each is marked in `for_the_codemeister` (`docs/code/verifier-3-build.md`, "Re-signed on P17", "Vectors on P19" and "Vectors on P20").

**Test data only.** Every identity, binding, signing key, keeper, operator, cMIP, anchoring, unit and act id is a stand-in: the SHA-256 of a label beginning `agreements-26/` (or, in `reference-payloads.json`, the label itself, `test:ana`). Signing keys come from fixed seeds. A keeper's identifier is, until Identity and Envelopes give a relay one, the identity hash of its operator, labelled a stand-in (encoding 3, E6). Nothing names a real identity, server or key.

## The files the builder writes

- `valid.json`, `invalid.json`: the checker's cases. Each has `origin` (stage one's case, the encoding-3 branch's, or the form pass's part 3), `mark` (on the impact sheet on the form pass: kept, rewritten; or new) and `differs_from_sheet`.
- `reference-payloads.json`: payload bytes only, before signing, for comparing a stranger's encoder: X1, X2 (twice), X3, X6 and X8 kept; Y1 to Y9 (30 November); Z1 to Z7 (after P18 and P19); each with the answer of a checker handed the act that carries it alone.
- `grammar.json`: the grammar verifier's cases (below).
- `retired/retired.json`, `retired/grammar-retired.json`: verifier 2's cases retired earlier, copied whole from `../agreements-new/` (which stays as it is), their rule quoted again from draft 26 and encoding 3 at df056f6d.

## The records written once

What the impact sheet on the form pass (`docs/code/impact-form-pass.md`, branch `claude/agreements-impact-sheet-4czo79`, part B) marks retired, or waiting for Money draft 15, is copied whole from commit 2cff1a12 (branch `claude/draft-26-vectors-encoding-3-mlnijn`, draft 26 at b58e417), with the sheet's marks and the rule that retires it, quoted. Records are not written again ("Nothing is ever updated, it’s new acts."); `write_records.py` shows how they were made.

- `retired/grammar-26-retired.json`: 89 grammar cases (86 retired whole; 3 whose answer is retired and whose story is written again in `grammar.json`), and the grammar file's old `waiting` list.
- `waiting/grammar-26-waiting.json`: 12 grammar cases waiting for Money draft 15.
- `retired/grammar-26-retired-p19.json`: 16 grammar cases retired on P19 (acts made `for` a person, or `under` Terms of another agreement, or resting on the power a filling's holder gave), copied whole from `grammar.json` at bf5b7c65 with the sentences of draft 26 and encoding 3 at d6bc1337 that remove their ground; `write_records_p19.py` shows how.
- `retired/checker-26-retired.json`: 8 checker cases.
- `retired/sets-retired.json`: the old `sets.json`, whole (the set of acts is retired).
- `retired/reference-26-retired.json`: X4, X5, X6 (an author's assent) and X7.

## The grammar file

Each case holds `acts` (every act held, complete bytes; each signer's whole sequence from its first act), `not_held`, `layers` (the stand-in tables: each keeper's fetch answer, `answers` with what it `holds`, or `cannot be reached`, with any held copy shown as `evidence`; `anchorings`, an anchoring's stand-in and the point each act is anchored at (`clocks` before P20); `stand_ins`, such as what a cMIP declares it needs, or an identity's key change), `reader`, `question`, `stubs_asked`, `answer` (`word`, `rule`, `qualifier`, `keepers_rested_on`, `keepers_not_holding`, `who`, `named_cmip`, `reason`), `also`, `decides`, `reading`, `quoted_before` (sentences of draft 26 at b58e417 the case carried when written and no longer found: a record, not what decides it), and `form_pass` (its marks, story and answer, on the sheet's row; or new; and where the answer differs from the sheet's prediction). The file's `asks` and `stubs` say what each question and each stub cMIP is.

## Before you copy anything

To write an act of your own you still take, from the texts: the act around the payload (Envelopes, Part three: the outside, the lock, and your act's place in **your own** sequence, `prev`, position, running summary; never copy an act's); your identity and binding (Identity); `tagged_hash` and canonical text (Identity, "Encoding and conventions"); the Text act that carries your words (Text). Use the spec hash given in `spec`, never one recomputed from a copy of your own.

## How they are made

`cargo run -q -p mor-core --example gen_vectors_26 --locked` writes every file the builder writes (an optional argument writes them under another directory instead). Its parts: `core/examples/support/agreements_26.rs` (the acts) and `agreements_26_checker.rs` (the checker's files, the reference payloads); `agreements_26_grammar.rs` (the grammar file's format) with the four builders of the 193 old cases, `agreements_26_grammar_form_pass.rs` (the sheet's marks applied, case by case, and the answers given on the form pass) and `agreements_26_grammar_new.rs` (the stories written again, and the rules with no vector). Every input is fixed, so it writes the same bytes each time. `core/tests/agreements_26_vectors.rs` checks that `SPEC_DRAFT_26` is still the hash of draft-26.md and that the files are what the builder writes; it checks no answer, since no verifier exists to give one.
