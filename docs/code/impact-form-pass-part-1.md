# Impact sheet, part 1: what on main touches Agreements, marked against draft 26

*30 November 2026. Written by a session under the codemeister of MOR (Machine, allegedly). A record of work and a proposal, the session's, for the codemeister to check: nothing here is a decision of Nobody, allegedly. No code was changed; this file is the only one written.*

**The wish** (Nobody, allegedly, 26 November 2026, 16:46, `docs/decisions.md`, "Current wish"): “We need to change the current wish to updating the core after the findings”

**His warning, before anything** (the ledger, "“Not to be used bare”, bigger in the prompts", pull request 380): “This version of agreements is not to be used bare. Big warning needs to be placed on it.” and “If agreements it’s always a cMIP”. Draft 26 opens with it: “Agreements is not to be used bare.”

**His words on the split** (the ledger, "MOR is MOR; cMIPs and apps become Dubsar", 29 November): “Yes pls. Anything that is not core moves there”; “MOR does not have cMIPs.”; “Relay software is a community implementation, it should be Dubsar. There is no single way to do it.”

## In plain words

What I did: I listed every file, test, vector case and binding on main (at commit 1499aac8) that touches Agreements, and set each one against draft 26 (commit 6e9f0723, branch `claude/draft-26-outline-vbtvu7`) and its encoding, encoding 3.

What I found, in five lines:

1. **The Agreements code on main is the old library**, written for Agreements drafts 9 to 24: collectives, versions and clones, tiers, grants, keepers' records, publications, vows. Draft 26 is written from scratch, and encoding 3 says its own code does not exist yet (“none is yet written for encoding 3, and this text changes no code.”). So **nothing in Agreements stands as written**: every item is rewritten, retired or waiting for Money. One item outside Agreements stands: the core verifier's rule on which acts may carry acknowledgements, which is Envelopes' (row B6).
2. **Most of it is retired**: collectives, shares, vows and referrals went to cMIPs; versions went with "no versions"; keepers' records went with "a keeper gives no order". Of the 385 test functions listed, 251 are marked retired (36 of them also waiting for Money); of the 269 Agreements vector cases, 184 (32 of them also waiting for Money).
3. **What stands, to be written again**: a deal complete once every party signed; an agreement as a party (now one level, named by its root); forks (now resolved by a resolve Statement); a keeper as the stated where; a contest; the ending condition and "dissolved or not dissolved"; the clock; closed formats.
4. **What waits for Money draft 15**: the Control socket and control models, publications and their price tags, purchases, splits, payments, debts, refunds and routes.
5. **The split** cuts 18 (or up to 24, as `harness` goes) of the Rust workspace's 33 path dependencies. The core's one edge to a cMIP is a test-only one (`mor-control`, used by 13 test files and 2 vector-generator files); the lead's word replaces it with a stand-in in `core/tests`. The core's browser build is cut twice over: its crate needs eight cMIP and Module crates, and its build script lives in a client folder that moves.

The core's tests build and pass on main: **550 passed, 0 failed, 1 ignored** (`cargo test -p mor-core --locked`, run once here).

How to read the marks: each row says what decides it (a draft 26 rule, an encoding 3 E-rule, or a line of what-stands-now), with the sentence quoted word for word, and whether the claim is **traced** (I followed it in the files), **counted** (by script) or **inferred** (my reading). Every quotation in this sheet was found word for word in its source by script (section 5).

---

## 1. What was read, and the check

- Draft 26, read whole, and encoding 3, read whole but for its section 12 (the change log, searched by script), from commit 6e9f0723 (`git show 6e9f0723:docs/agreements-from-scratch/draft-26.md`, and `encoding-3.md`). **Draft 26's plain sha256 is `62bf3960a34a6faf3ef9678bce8108b679301cbc3444938469b972e21bc9311a`, as the brief requires** (counted: `sha256sum`; 310 lines, 75,326 bytes, as encoding 3's E2 says).
- On main (1499aac8): `docs/lead/principles.md` and `docs/lead/what-stands-now.md`, whole; the ledger's entry "MOR is MOR; cMIPs and apps become Dubsar", whole; `docs/lead/handover/2026-11-29-mor-to-dubsar.md`, whole.
- Why this sheet: the MOR lead's lean in the ledger, “MOR's live proof of the core is the core's own tests and the conformance vectors, which go through the codemeister's impact sheet after the form pass.” ("MOR is MOR", 20:15 to 20:17, to check).
- Main's `spec/README.md` marks Agreements **draft 24** as LATEST. Draft 26 exists only on its branch. This sheet marks against draft 26, as the brief asks (traced).

## 2. The grounds

Every mark below rests on one or more of these sentences. The key in the first column is what the tables and appendices cite.

| Key | Source | Rule | The sentence, word for word |
|---|---|---|---|
| NOTBARE | draft 26 | §0 | “Agreements is not to be used bare.” |
| LANG | draft 26 | §1 | “What an agreement does is always a cMIP's answer; the grammar keeps what lies beneath every cMIP (§6).” |
| WORLD | draft 26 | §1 | “Agreements does not decide what anyone must agree, and it does not decide whether anything happened in the world: it records who said so.” |
| NOVERS | draft 26 | 5.5.1 | “A verifier MUST NOT read any act as changing the Terms of an agreement, or as making one agreement go on as another.” |
| GONE | what-stands-now | Agreements, “Gone to cMIPs” | “§5.11, shares and how they move, collectives, referrals, vows.” |
| INFORCE | what-stands-now | Agreements, “Valid” | “is the one word for every check, naming the cMIP it was checked under; no pin, no "in force".” |
| CTRL | what-stands-now | Money, “The receiver and the Control socket” | “move to Money; a payment names the Terms it read.” |
| PRICE | draft 26 | 5.9.2 | “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” |
| SETTLE | draft 26 | 5.9.1 | “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” |
| POWER | draft 26 | 5.6.1 | “An act counts in a signer's name if, and only if:” |
| PARTY | draft 26 | 5.1.1 | “Terms MAY name a party as an agreement, by its root fingerprint.” |
| ONELEVEL | draft 26 | 5.1.2 | “Its signers are the parties its own Terms name as signers.” |
| COMPLETE | draft 26 | 5.4.1 | “Where they carry no `completion`, they are complete when there is an assent to them in the name of every party they name as a signer” |
| ENDING | draft 26 | 5.5.2 | “Which acts meet it, whose signatures they need, and when, are that cMIP's to specify.” |
| DISSOLVE | draft 26 | 5.5.3 | “If open obligations are not met, the agreement cannot be dissolved, whatever its ending condition says” |
| FORK | draft 26 | 5.12.4 | “A fork is resolved by a Statement of kind `resolve` that names every tip in `resolves`, by the list of the tips' ids (§4.3), and one of them in `continues`.” |
| RESOLVEPOWER | draft 26 | 5.12.5 | “Terms MAY give, in advance, a power (§5.6) to sign the resolve of a fork” |
| RELIED | draft 26 | 5.12.6 | “An act signed by someone who signed none of the acts of a branch whose tip is set aside, and that rests on an act of that branch” |
| CONTEST | draft 26 | 5.14.1 | “What a contest does, and whom it reaches, are a cMIP's” |
| CLOCK | draft 26 | 5.8.5 | “An act's place against a time is shown only by its own anchoring to the clock; an act not anchored is not shown as before or after a time.” |
| KEEPWHERE | draft 26 | 5.8.2 | “Where the Terms name keepers, an act counts for the agreement where it is at the where they state, at as many of them as 5.8.3 asks.” |
| KEEPORDER | draft 26 | 5.8.1 | “A keeper gives no order and vouches for nothing: every verifier checks each act for itself, and knots order acts (§5.13).” |
| ENVELOPE | draft 26 | §4.2, envelope_at | “What follows from the act it names, the holder of the baker's rights at that act included, is Envelopes' (§2)” |
| PREV | draft 26 | 5.7.1 | “Every act within an agreement MUST name in `previous` its signer's previous act within the same agreement, or none if it is the signer's first.” |
| E2 | encoding 3 | E2 | “Under `SPEC_DRAFT_26`, a type other than 0 or 1 is rejected.” |
| E3 | encoding 3 | E3 | “An act of this encoding MUST NOT carry `objects` or `acks` in its inside; one that does is rejected.” |
| E4 | encoding 3 | E4 | “A key it does not list, or one that is not an unsigned integer, makes the act rejected.” |
| ENCCODE | encoding 3 | section 8 | “none is yet written for encoding 3, and this text changes no code.” |
| AGSIGN | draft 26 | 5.1.2 | “An act is signed by an agreement x when its `for` names x, by its root;” |
| MONEY14 | draft 26 | §2 | “The payment, which names the Terms it read, and the settlement that proves it (its settlement receipt);” |
| SPLIT1 | the ledger | “MOR is MOR”, 20:04–20:05 | “Yes pls. Anything that is not core moves there” |
| SPLIT2 | the ledger | “MOR is MOR”, 20:02–20:03 | “MOR does not have cMIPs.” |
| SPLIT3 | the ledger | “MOR is MOR”, relayed 20:20 | “Relay software is a community implementation, it should be Dubsar. There is no single way to do it.” |
| STANDIN | the ledger | “MOR is MOR”, 20:07, arrived at (to check) | “What stays in MOR is a test-only stand-in that fills the Control socket for the core's tests, kept in `core/tests`” |
| CONTROLCODE | the ledger | “MOR is MOR”, 20:07 | “The control code forces you to keep (and possibly add)  all that is needed for it to work. So, it is your job to ensure that is always up to date” |
| GAUNTLET | the ledger | “MOR is MOR”, 20:15–20:17, the MOR lead's lean (to check) | “the gauntlet is retired with a pointer, not moved, since it checks one relay program against an older MOR” |
| IMPACT | the ledger | “MOR is MOR”, 20:15–20:17, the MOR lead's lean (to check) | “MOR's live proof of the core is the core's own tests and the conformance vectors, which go through the codemeister's impact sheet after the form pass.” |
| CLAUDE_MOR | CLAUDE.md | “MOR is MOR” | “This repository holds the core: what it is (`spec/`), what proves it (`core/`, its vectors, `verifier2/`, and the freeze test suite in `spec/`, which informs the freeze), and the record (`docs/`).” |
| WARN1 | the ledger | “Not to be used bare”, pull request 380 | “This version of agreements is not to be used bare. Big warning needs to be placed on it.” |
| WARN2 | the ledger | “Not to be used bare”, pull request 380 | “If agreements it’s always a cMIP” |
| WISH | the ledger | Current wish | “We need to change the current wish to updating the core after the findings” |
| CASES | draft 26 | §4.4 | “Where one fault fits two grammar rules, it is answered under one, and a verifier that finds several faults in one act names the first, in this order.” |

Sources: "draft 26" and "encoding 3" at commit 6e9f0723; "what-stands-now" is `docs/lead/what-stands-now.md`, the MOR lead's gathering (the ledger stands where they differ); "the ledger" is `docs/decisions.md` on main. A ledger line marked "arrived at (to check)" or "the MOR lead's lean" is the lead's wording, not Nobody, allegedly's.

**How a mark is given.**

- **kept**: the item stands against draft 26 as written.
- **rewritten**: draft 26 has a rule for the item's subject, but the code (or the test, or the vector) must be written again; the row says what changes. Since none of encoding 3's bytes exist on main (ENCCODE), rewritten means written again from draft 26 and encoding 3, not edited.
- **retired**: draft 26 leaves the item no ground; the row quotes what removes it.
- **waiting for Money draft 15**: the item rests on Money: the price, settlement, the receiver, Control.
- **moves to Dubsar**: by the split.
- **place to settle**: the lead's list does not say where it goes (section 6 asks).

---

## 3. The tables

### 3.1 `core/src/agreements/`

All counts in this table are counted by `wc -l` and by `grep -c '^\s*pub fn '` on main. The module's own heading names "Agreements draft 10" (traced, `mod.rs`, line 1).

| Item | Path | Mark | Rule | Quoted sentence | Ground |
|---|---|---|---|---|---|
| A1. The module and its re-exports | `core/src/agreements/mod.rs` (46 lines) | rewritten | E2 (encoding 3) | “Under `SPEC_DRAFT_26`, a type other than 0 or 1 is rejected.” | The core keeps an Agreements module; what it exports is written again for two act types, Terms and Statement. Traced. |
| A2. The exact formats: 19 act types (terms 0, signature 1, keeper record 2, claim 3, release 5, publication 6, split 8, grant 9, revocation 10, declaration 13, contest 14, resignation 16, record 17, negotiation 18, fork 19, closing 20, settlement request 22, fork settlement 23, notice 24), terms fields up to 37, the strict decoder | `core/src/agreements/formats.rs` (4,496 lines; 135 `pub fn`) | rewritten (types 0 and 1); retired (every other type) | E2 (encoding 3); E4 (encoding 3) | “Under `SPEC_DRAFT_26`, a type other than 0 or 1 is rejected.” “A key it does not list, or one that is not an unsigned integer, makes the act rejected.” | Terms (type 0) and the signature act, read now as a Statement of kind assent (type 1), are written again with encoding 3's keys; every other type is rejected under draft 26's hash. The strictness itself (closed maps) stands, in E4. Types counted (the `pub const` list of `types`, lines 24 to 58). |
| A3. The open formats: standing offer, refund terms, split plan, fees, work claim, stake transfer, request to a judge | `core/src/agreements/open_formats.rs` (777 lines; 22 `pub fn`) | retired; waiting for Money draft 15 | 5.9.2 (draft 26); Agreements, “Gone to cMIPs” (what-stands-now); §1 (draft 26) | “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” “§5.11, shares and how they move, collectives, referrals, vows.” | Split plans, fees and stake transfers are cMIPs' ("shares and how they move"); the offer's price is Money's (5.9.2); a request to a judge has no ground (a cMIP's answer). Traced (file heading). |
| A4. The publication (type 6) | `core/src/agreements/publication.rs` (331 lines) | retired; waiting for Money draft 15 | 5.9.2 (draft 26); 5.9.1 (draft 26) | “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” | No publication act in draft 26; a price is an `amount` in Money's terms, and what settles is Money's. Traced. |
| A5. What a version pays a stake less (rule 48) | `core/src/agreements/pay.rs` (400 lines) | retired | 5.5.1 (draft 26); Agreements, “Gone to cMIPs” (what-stands-now) | “A verifier MUST NOT read any act as changing the Terms of an agreement, or as making one agreement go on as another.” “§5.11, shares and how they move, collectives, referrals, vows.” | No versions, and stakes are cMIPs'. Traced. |
| A6. Two classes of offers; the proof checker of a proven offer | `core/src/agreements/proofs.rs` (88 lines) | retired | §1 (draft 26) | “Agreements does not decide what anyone must agree, and it does not decide whether anything happened in the world: it records who said so.” | Whether a delivery happened is no grammar answer. Traced. |
| A7. What a clone changes; the constitution and the judicial tier | `core/src/agreements/tiers.rs` (333 lines) | retired | 5.5.1 (draft 26); Agreements, “Gone to cMIPs” (what-stands-now) | “A verifier MUST NOT read any act as changing the Terms of an agreement, or as making one agreement go on as another.” “§5.11, shares and how they move, collectives, referrals, vows.” | No clones; tiers are a collective's. Traced. |
| A8. Control models: the boundary every control cMIP meets (terms field 35) | `core/src/agreements/control.rs` (478 lines) | waiting for Money draft 15 | Money, “The receiver and the Control socket” (what-stands-now) | “move to Money; a payment names the Terms it read.” | The Control socket left Agreements for Money; draft 26 names Control only as an operation it does not define (§1). Whether any of this boundary returns is Money draft 15's. Traced. |
| A9. The view, part one: whether a deal exists, consent, who signed (`agreement`, `consent`, `signers`, `counts`) | `core/src/agreements/view.rs` (11,675 lines; 93 `pub fn` in all) | rewritten | 5.4.1 (draft 26) | “Where they carry no `completion`, they are complete when there is an assent to them in the name of every party they name as a signer” | A deal existing once every party signed is draft 26's default completion; the code reads versions and areas beside it, which go. Inferred from the function names and the file heading. |
| A10. The view, part two: versions, lineage, clones, rollback, "in force" (`lineage`, `rollback_agreement`, `in_force`, `version_in_force`, `current`, `declared`, `powers_needed`) | `core/src/agreements/view.rs` | retired | 5.5.1 (draft 26); Agreements, “Valid” (what-stands-now) | “A verifier MUST NOT read any act as changing the Terms of an agreement, or as making one agreement go on as another.” “is the one word for every check, naming the cMIP it was checked under; no pin, no "in force".” | Inferred from the function names. |
| A11. The view, part three: collectives' records, declarations, backing, nominees, voices, stakes, departures (`record`, `declaration`, `backing`, `broken`, `nominee`, `next_voices`, `stake`, `collective_of`, `split_numbers`, `turns`, `service_account`, `cut_check`) | `core/src/agreements/view.rs` | retired | Agreements, “Gone to cMIPs” (what-stands-now); 5.6.1 (draft 26) | “§5.11, shares and how they move, collectives, referrals, vows.” “An act counts in a signer's name if, and only if:” | Inferred from the function names. |
| A12. The view, part four: forks of deals and collectives (`fork`, `deal_fork`, `fork_alarm`, `fork_transfer`, `deal_state`) | `core/src/agreements/view.rs` | rewritten (deals); retired (collectives) | 5.12.4 (draft 26); Agreements, “Gone to cMIPs” (what-stands-now) | “A fork is resolved by a Statement of kind `resolve` that names every tip in `resolves`, by the list of the tips' ids (§4.3), and one of them in `continues`.” | A fork stands in draft 26 and is resolved by a resolve Statement; a settling version goes with versions. Inferred. |
| A13. The view, part five: endings and closings (`closing`, `closed_by`, `endings`, `ending_acts`, `after_closing`, `ended`, `done`, `hand_out`) | `core/src/agreements/view.rs` | rewritten (a deal's ending); retired (a collective's closing) | 5.5.2 (draft 26); 5.5.3 (draft 26) | “Which acts meet it, whose signatures they need, and when, are that cMIP's to specify.” “If open obligations are not met, the agreement cannot be dissolved, whatever its ending condition says” | The ending condition (K4) and dissolved or not dissolved replace the termination and the closing. Inferred. |
| A14. The view, part six: payments, debts, purchases, refunds, pointers, release (`payment_counts`, `debtors`, `paid_toward`, `debt_release`, `owes`, `purchase`, `owed_back`, `refund_repaid`, `payee_pointer`, `pointer_check`, `split`) | `core/src/agreements/view.rs` | waiting for Money draft 15 (retired where it reads a publication or a split) | 5.9.1 (draft 26); 5.9.2 (draft 26) | “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” | Inferred. |
| A15a. The view: a work's public domain release (`release`, `released`, `claim_after_release`) | `core/src/agreements/view.rs` | retired | §4.2, envelope_at (draft 26) | “What follows from the act it names, the holder of the baker's rights at that act included, is Envelopes' (§2)” | A release of a work by its owners is the baker's rights, Envelopes'. Traced (doc comment at line 11509). |
| A15. The view, part seven: contests (`contests`) | `core/src/agreements/view.rs` | rewritten | 5.14.1 (draft 26) | “What a contest does, and whom it reaches, are a cMIP's” | A contest is a Statement of kind `contest` in draft 26; whom it reaches is a cMIP's. Inferred. |
| A16. Client conformance on a deal's versions (successors) | `core/src/agreements/view/deals.rs` (123 lines) | retired | 5.5.1 (draft 26) | “A verifier MUST NOT read any act as changing the Terms of an agreement, or as making one agreement go on as another.” | No successor of a version. Traced. |
| A17. Issuance with pre-emption | `core/src/agreements/view/issuance.rs` (247 lines) | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” | Traced. |
| A18. Keepers read from their records; a keeper's sequence | `core/src/agreements/view/keepers.rs` (432 lines; 13 `pub fn`) | retired (records, sequence); rewritten (the stated where) | 5.8.1 (draft 26); 5.8.2 (draft 26) | “A keeper gives no order and vouches for nothing: every verifier checks each act for itself, and knots order acts (§5.13).” “Where the Terms name keepers, an act counts for the agreement where it is at the where they state, at as many of them as 5.8.3 asks.” | Draft 26's keeper keeps no record and gives no order; an act counts where it is at the where the Terms state. Traced. |
| A19. Work claims and stake transfers | `core/src/agreements/view/owning.rs` (796 lines) | retired | §4.2, envelope_at (draft 26); Agreements, “Gone to cMIPs” (what-stands-now) | “What follows from the act it names, the holder of the baker's rights at that act included, is Envelopes' (§2)” “§5.11, shares and how they move, collectives, referrals, vows.” | Who made and holds a work is Envelopes'; stakes are cMIPs'. Traced. |
| A20. Agreements as parties of agreements, named by their line, nesting bound 8 | `core/src/agreements/view/parties.rs` (293 lines) | rewritten | 5.1.1 (draft 26); 5.1.2 (draft 26) | “Terms MAY name a party as an agreement, by its root fingerprint.” “Its signers are the parties its own Terms name as signers.” | Draft 26 names an agreement by its root (no line, no versions) and reads one level. Traced. |
| A21. Proxies | `core/src/agreements/view/proxies.rs` (91 lines) | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” | Traced. |
| A22. The publication read from what a verifier holds; price tags; purchases | `core/src/agreements/view/publishing.rs` (1,052 lines) | retired; waiting for Money draft 15 | 5.9.2 (draft 26); 5.9.1 (draft 26) | “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” | Traced. |
| A23. A reference absence-proof module, "experimental, outside the core path" | `core/src/agreements/view/reference_absence_proof.rs` (126 lines) | retired | §1 (draft 26) | “What an agreement does is always a cMIP's answer; the grammar keeps what lies beneath every cMIP (§6).” | An absence proof is a cMIP's answer. Traced. |
| A24. Money's routes across rails (Money rules 24 to 28) | `core/src/agreements/view/routes.rs` (593 lines) | waiting for Money draft 15 | 5.9.1 (draft 26); §2 (draft 26) | “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” | Money's rules, held in the Agreements module (question 11). Traced. |
| A25. The vow grammar | `core/src/agreements/view/vows.rs` (581 lines) | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” | Traced. |

### 3.2 Other files of `core/src` that name Agreements

Counted: `grep -ci agreement` gives text.rs 1, money.rs 28, identity.rs 3, chain.rs 45, envelopes/anchoring.rs 3, envelopes/vow.rs 2, lib.rs 5 (envelopes.rs, act.rs, development.rs 0).

| Item | Path | Mark | Rule | Quoted sentence | Ground |
|---|---|---|---|---|---|
| B1. The crate's heading on Agreements ("reworked to Agreements draft 7") and `pub mod agreements` | `core/src/lib.rs`, lines 33 to 47, 57 | rewritten | section 8 (encoding 3) | “none is yet written for encoding 3, and this text changes no code.” | The heading describes the old module. Traced. |
| B2. A text act's one object, a collective's latest decision (doc of the Text check) | `core/src/text.rs`, line 250 | retired as Agreements' ground; Text draft 11's to settle | Agreements, “Gone to cMIPs” (what-stands-now); E3 (encoding 3) | “§5.11, shares and how they move, collectives, referrals, vows.” | Text draft 11's rule 14 still names a collective's decision (traced in `spec/MIR-text-draft-11.md`, lines 61 to 65): question 5. |
| B3. Money's fields that name an agreement (an obligation's agreement, a purchase's agreement and line, a forward's agreement, the creditor's release) | `core/src/money.rs` (28 lines name it) | waiting for Money draft 15 | §2 (draft 26); 5.9.1 (draft 26) | “The payment, which names the Terms it read, and the settlement that proves it (its settlement receipt);” | A purchase's "line" is a version (retired by NOVERS); the rest is Money's. Traced. |
| B4. A genesis that declares a founding agreement and no signing key; "Agreements' ending signature" | `core/src/identity.rs`, lines 38, 889 to 893 | retired as Agreements' ground; Identity draft 16's to settle | Agreements, “Gone to cMIPs” (what-stands-now); 5.1.2 (draft 26) | “§5.11, shares and how they move, collectives, referrals, vows.” “An act is signed by an agreement x when its `for` names x, by its root;” | Draft 26 has an agreement sign by its `for` and `under`, not by an identity of its own; Identity draft 16 still names collectives (counted: 29 lines): question 5. |
| B5. The verifier's Agreements: `with_mirs`, an Agreements act outside its format (`in_format`, A6), "belongs to", a collective's decisions (`FOUNDING_AGREEMENT`, `RECORD`, `GRANT`), a bake naming a collective, a tag under a publication | `core/src/chain.rs` (45 lines name it; lines 338 to 358, 527 to 562, 647 to 659, 1158 to 1207, 2464 to 2513) | rewritten (the format check, which becomes encoding 3's checker); retired (collectives' decisions, "belongs to", the publication's tag) | E2 (encoding 3); E3 (encoding 3); Agreements, “Gone to cMIPs” (what-stands-now) | “An act of this encoding MUST NOT carry `objects` or `acks` in its inside; one that does is rejected.” “§5.11, shares and how they move, collectives, referrals, vows.” | Traced. |
| B6. Which acts may carry `acks`: Identity, Money and Agreements types (F110) | `core/src/chain.rs`, lines 338 to 351, 545 to 562 | kept | E3 (encoding 3) | “An act of this encoding MUST NOT carry `objects` or `acks` in its inside; one that does is rejected.” | This is Envelopes draft 12's rule 18 (traced: "Only an act whose type is defined by the Identity, Money or Agreements MIR may carry `acks`"), and it stands; under E3 no act of draft 26 uses it. Whether Envelopes keeps Agreements in that list is Envelopes' rewrite. |
| B7. Anchoring for Agreements' deadlines and time references (doc) | `core/src/envelopes/anchoring.rs`, lines 15 to 31 | rewritten | 5.8.5 (draft 26) | “An act's place against a time is shown only by its own anchoring to the clock; an act not anchored is not shown as before or after a time.” | Draft 26's clock replaces the time reference; the anchoring code is Envelopes'. Traced. |
| B8. A vow's entries; pointer to `AgreementsView::vow` | `core/src/envelopes/vow.rs`, lines 32, 97 | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” | What-stands-now also has "the vow leaves" Envelopes. Traced. |
| B9. The core's README: 16 lines name Agreements (its modules, its tests, decisions while building) | `core/README.md` | rewritten | section 8 (encoding 3) | “none is yet written for encoding 3, and this text changes no code.” | Counted. |

### 3.3 `core/tests`

Counted by script: a test function is a `fn` under `#[test]`; 528 are found in `core/tests/*.rs`, and one more is included into `agreements_invariants.rs` from `verifier2/export/export.rs` (529; cargo ran 551, the other 22 being unit tests in `core/src`, of which 1 is in `core/src/agreements/pay.rs`). Every test function listed here has a line in Appendix 1, with its own mark (inferred from its name). The file's mark is the one to read first.

| Item | Path | Tests (counted) | Mark | Rule | Quoted sentence | Ground |
|---|---|---|---|---|---|---|
| C1. Formats, tiers, rules, chains of judgment, stakes | `core/tests/agreements.rs` | 25 | retired (22); retired and waiting for Money (2); waiting for Money (1) | Agreements, “Gone to cMIPs” (what-stands-now); 5.5.1 (draft 26); §1 (draft 26) | “§5.11, shares and how they move, collectives, referrals, vows.” “A verifier MUST NOT read any act as changing the Terms of an agreement, or as making one agreement go on as another.” | Draft 6 to draft 24 formats. Counted (marks), inferred (each). |
| C2. Collectives, deals, forks, keepers, publications, absence, judges: the main suite | `core/tests/agreements_collective.rs` | 260 | retired (145); rewritten (65); retired and waiting for Money (28); waiting for Money (22) | Agreements, “Gone to cMIPs” (what-stands-now); 5.5.1 (draft 26); 5.12.4 (draft 26) | “§5.11, shares and how they move, collectives, referrals, vows.” “A fork is resolved by a Statement of kind `resolve` that names every tip in `resolves`, by the list of the tips' ids (§4.3), and one of them in `continues`.” | The rewritten ones are deal forks and settlements (5.12), agreements as parties (5.1), keepers (5.8), a contest, deadlines, closed formats. Counted, inferred. |
| C3. Negotiation records; split service's receipt; a refund to a gift | `core/tests/agreements_draft_10.rs` | 4 | retired (3); waiting for Money (1) | §1 (draft 26); 5.9.1 (draft 26) | “What an agreement does is always a cMIP's answer; the grammar keeps what lies beneath every cMIP (§6).” | Counted, inferred. |
| C4. An Agreements act outside its format; the owners' acts' formats | `core/tests/agreements_draft_14.rs` | 2 | rewritten (1); retired (1) | E4 (encoding 3); Agreements, “Gone to cMIPs” (what-stands-now) | “A key it does not list, or one that is not an unsigned integer, makes the act rejected.” | Counted, inferred. |
| C5. Property tests: random collective and deal histories (proptest) | `core/tests/agreements_invariants.rs` | 34, and 1 ignored (the verifier2 export) | retired (15); rewritten (15); waiting for Money (3); retired and waiting for Money (2) | Agreements, “Gone to cMIPs” (what-stands-now); 5.5.2 (draft 26); 5.12.4 (draft 26) | “§5.11, shares and how they move, collectives, referrals, vows.” | The method stands; the histories it draws are of collectives (`col_terms`, `ColWorld`, traced). The deal invariants are marked rewritten. Counted, inferred. |
| C6. The keyless collective | `core/tests/keyless_collective.rs` | 7 | retired | Agreements, “Gone to cMIPs” (what-stands-now); 5.1.2 (draft 26) | “§5.11, shares and how they move, collectives, referrals, vows.” “An act is signed by an agreement x when its `for` names x, by its root;” | Counted. |
| C7. A buyer's contest of a purchase | `core/tests/purchase_contest.rs` | 5 | rewritten; waiting for Money draft 15 | 5.14.1 (draft 26); 5.9.1 (draft 26) | “What a contest does, and whom it reaches, are a cMIP's” | The contest stands (5.14.1); the purchase is Money's and a publication's. Counted. |
| C8. Vows | `core/tests/vows.rs` | 13 | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” | Counted. |
| C9. Review of announcements (vows) | `core/tests/review_announcements.rs` | 4 | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” | Counted. |
| C10. Review of live work (work claims) | `core/tests/review_live_work.rs` | 5 | retired | §4.2, envelope_at (draft 26) | “What follows from the act it names, the holder of the baker's rights at that act included, is Envelopes' (§2)” | Counted. |
| C11. Reading a publication before signing | `core/tests/read_publication.rs` | 2 | retired; waiting for Money draft 15 | 5.9.2 (draft 26) | “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” | Counted. |
| C12. Acks and the Agreements hash at the verifier | `core/tests/chain.rs` | 3 of 41 | rewritten | E3 (encoding 3) | “An act of this encoding MUST NOT carry `objects` or `acks` in its inside; one that does is rejected.” | The Agreements acts these tests build carry `acks`; draft 26's acts never do. Counted (by name in the body), inferred. |
| C13. Verifiers built with the Agreements hash | `core/tests/drafts_after_step_15.rs` | 5 of 17 | rewritten | E3 (encoding 3) | “An act of this encoding MUST NOT carry `objects` or `acks` in its inside; one that does is rejected.” | Counted, inferred. |
| C14. The same | `core/tests/private_links.rs` | 2 of 8 | rewritten | E3 (encoding 3) | “An act of this encoding MUST NOT carry `objects` or `acks` in its inside; one that does is rejected.” | Counted, inferred. |
| C15. Payee pointers read through offers and agreements | `core/tests/money_f145.rs` | 5 of 8 | waiting for Money draft 15 | 5.9.1 (draft 26) | “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” | Counted. |
| C16. A tag under a publication | `core/tests/money_price_tag.rs` | 2 of 5 | retired; waiting for Money draft 15 | 5.9.2 (draft 26) | “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” | Counted. |
| C17. Every verdict vector replayed through the library | `core/tests/vectors.rs` (`verdict_vectors`) | 1 of 10 | rewritten | section 8 (encoding 3) | “none is yet written for encoding 3, and this text changes no code.” | It holds `mor_control::held()` (traced, lines 391, 582). Counted. |
| C18. Development drafts naming Agreements as layer 4 | `core/tests/development_draft_10.rs` | 5 of 7 | not Agreements | — | — | Agreements is named only as a layer number and a MIR file in `spec/archive/`. Counted. |
| C19. Shared helpers: `agreements_spec()`, the `World` | `core/tests/common/mod.rs` | 0 | rewritten | E2 (encoding 3) | “Under `SPEC_DRAFT_26`, a type other than 0 or 1 is rejected.” | 16 lines name Agreements; the stand-in hash becomes `SPEC_DRAFT_26`. Counted. |
| C20. `binding_answers.rs` | `core/tests/binding_answers.rs` | 1 | not Agreements | — | — | The brief lists it; its one test is Identity's ("binding" there is Identity's binding status, traced). No Agreements item is named in it (counted: 0). |

Other files that name Agreements only in comments (counted, by `grep -ci agreement`): `money.rs` (5, Money's `agreement` fields), `money_rule_15.rs` (8), `money_f295.rs` (3): their tests are Money's, waiting for Money draft 15, and have no line in Appendix 1.

### 3.4 `core/vectors`

**`verdicts.json`**, counted from the JSON: 618 cases in all (identity 102, text 35, envelopes 34, money 110, agreements 269, development 62, mir_hashes 6). **The README says 559 cases, 220 of them Agreements** (traced, `core/vectors/README.md`, lines 31 and 45): the README is behind its file. Each Agreements case has a line in Appendix 2; the 57 cases of other layers that name Agreements are listed there too (counted: identity 5, text 13, envelopes 1, money 36, development 2).

By question (counted; the mark is the question's, read from its cases; each case's own mark is in Appendix 2):

| Question | Cases | Mark | Rule | Quoted sentence |
|---|---|---|---|---|
| consent counts | 30 | retired | 5.6.1 (draft 26); Agreements, “Gone to cMIPs” (what-stands-now) | “An act counts in a signer's name if, and only if:” “§5.11, shares and how they move, collectives, referrals, vows.” |
| agreement invalid | 26 | rewritten; its cases retired | §4.4 (draft 26); E2 (encoding 3) | “Where one fault fits two grammar rules, it is answered under one, and a verifier that finds several faults in one act names the first, in this order.” “Under `SPEC_DRAFT_26`, a type other than 0 or 1 is rejected.” |
| purchase | 22 | retired; waiting for Money draft 15 | 5.9.2 (draft 26); 5.9.1 (draft 26) | “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” |
| record | 22 | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” |
| version in force | 18 | retired | Agreements, “Valid” (what-stands-now); 5.5.1 (draft 26) | “is the one word for every check, naming the cMIP it was checked under; no pin, no "in force".” “A verifier MUST NOT read any act as changing the Terms of an agreement, or as making one agreement go on as another.” |
| control answer | 15 | waiting for Money draft 15 | Money, “The receiver and the Control socket” (what-stands-now) | “move to Money; a payment names the Terms it read.” |
| termination | 15 | rewritten | 5.5.2 (draft 26); 5.5.3 (draft 26) | “Which acts meet it, whose signatures they need, and when, are that cMIP's to specify.” “If open obligations are not met, the agreement cannot be dissolved, whatever its ending condition says” |
| agreement exists | 14 | rewritten | 5.4.1 (draft 26) | “Where they carry no `completion`, they are complete when there is an assent to them in the name of every party they name as a signer” |
| backing | 14 | retired | 5.6.1 (draft 26); Agreements, “Gone to cMIPs” (what-stands-now) | “An act counts in a signer's name if, and only if:” “§5.11, shares and how they move, collectives, referrals, vows.” |
| status | 14 | retired | E3 (encoding 3) | “An act of this encoding MUST NOT carry `objects` or `acks` in its inside; one that does is rejected.” |
| closing | 10 | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” |
| work owners | 10 | retired | §4.2, envelope_at (draft 26) | “What follows from the act it names, the holder of the baker's rights at that act included, is Envelopes' (§2)” |
| status after keepers | 9 | retired | 5.8.1 (draft 26) | “A keeper gives no order and vouches for nothing: every verifier checks each act for itself, and knots order acts (§5.13).” |
| publication | 7 | retired; waiting for Money draft 15 | 5.9.2 (draft 26); 5.9.1 (draft 26) | “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” |
| transfer | 6 | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” |
| split judged | 6 | retired; waiting for Money draft 15 | 5.9.2 (draft 26); 5.9.1 (draft 26) | “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” |
| deadline | 5 | rewritten | 5.8.5 (draft 26) | “An act's place against a time is shown only by its own anchoring to the clock; an act not anchored is not shown as before or after a time.” |
| declaration | 5 | retired | §1 (draft 26) | “What an agreement does is always a cMIP's answer; the grammar keeps what lies beneath every cMIP (§6).” |
| fork | 3 | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” |
| purchase contests | 3 | rewritten; waiting for Money draft 15 | 5.14.1 (draft 26); 5.9.1 (draft 26) | “What a contest does, and whom it reaches, are a cMIP's” “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” |
| split | 3 | retired; waiting for Money draft 15 | 5.9.2 (draft 26); 5.9.1 (draft 26) | “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” |
| specification claim, reading Agreements | 3 | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” |
| deal fork | 2 | rewritten | 5.12.4 (draft 26) | “A fork is resolved by a Statement of kind `resolve` that names every tip in `resolves`, by the list of the tips' ids (§4.3), and one of them in `continues`.” |
| vow | 2 | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” |
| liveness | 2 | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” |
| chain | 2 | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” |
| owed back by | 1 | waiting for Money draft 15 | 5.9.1 (draft 26); §2 (draft 26) | “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” “The payment, which names the Terms it read, and the settlement that proves it (its settlement receipt);” |

| Item | Path | Mark | Rule | Quoted sentence | Ground |
|---|---|---|---|---|---|
| D1. The Python check: judges 113 cases (counted: identity 2, text 23, envelopes 5, development 62, mir_hashes 6, agreements 15); its Agreements part is `py_answer`, a control model's answer (rule 99), for the 15 "control answer" cases | `core/vectors/check.py`, lines 544 to 640 | waiting for Money draft 15 (its Agreements part); kept (the rest is not Agreements) | Money, “The receiver and the Control socket” (what-stands-now) | “move to Money; a payment names the Terms it read.” | Not run here: the module `unicodedata2` is not installed in this container (traced). |
| D2. The README's Agreements lines: 23 lines name Agreements (the table row, the Python check, the change log) | `core/vectors/README.md` | rewritten | section 8 (encoding 3) | “none is yet written for encoding 3, and this text changes no code.” | Counted. The counts it gives are stale (above). |
| D3. Other vector files | `core/vectors/*.json` but `verdicts.json` | not Agreements | — | — | `grep -il agreement` finds none of them (counted). |

### 3.5 `core/examples/gen_vectors.rs`

| Item | Path | Mark | Rule | Quoted sentence | Ground |
|---|---|---|---|---|---|
| E1. Writes `verdicts.json`'s Agreements layer by calling `verdicts::agreements` (line 627) | `core/examples/gen_vectors.rs` (853 lines) | rewritten | E2 (encoding 3); section 8 (encoding 3) | “Under `SPEC_DRAFT_26`, a type other than 0 or 1 is rejected.” | Traced. CI runs it and checks the bytes do not change (`.github/workflows/test.yml`, line 38). |
| E2. The Agreements cases themselves: `agreements` (from line 1864), `s7g_agreements_a` to `_c`, the helpers `deal`, `collective_terms`, `grant_key_person`, `owners_publication`, `lone_offer` | `core/examples/support/verdicts.rs` (4,336 lines) | retired (as written); rewritten from encoding 3 | E2 (encoding 3); Agreements, “Gone to cMIPs” (what-stands-now) | “Under `SPEC_DRAFT_26`, a type other than 0 or 1 is rejected.” “§5.11, shares and how they move, collectives, referrals, vows.” | Traced. |
| E3. Scenario 9 and the S7 rounds | `core/examples/support/scenario9.rs`, `s7i.rs`, `s7j.rs`, `s7j_identity.rs`, `s7k.rs`, `s7l.rs`, `s7r.rs` | retired | Agreements, “Gone to cMIPs” (what-stands-now); 5.5.1 (draft 26) | “§5.11, shares and how they move, collectives, referrals, vows.” | `scenario9.rs` and `verdicts.rs` hold `mor_control` (traced). Inferred for the S7 files from their callers. |

### 3.6 `verifier2/`

| Item | Path | Mark | Rule | Quoted sentence | Ground |
|---|---|---|---|---|---|
| F1. The second verifier, for collectives' endings (Agreements draft 10) | `verifier2/agreements_endings.py` (869 lines) and `classify.py`, `compare.py`, `group.py`, `render.py`, `shrink.py` | retired | Agreements, “Gone to cMIPs” (what-stands-now); 5.5.1 (draft 26) | “§5.11, shares and how they move, collectives, referrals, vows.” | It judges collectives' forks, closings, ties and handed-out debts (traced, `verifier2/README.md`). It stays in MOR by the split (“This repository holds the core: what it is (`spec/`), what proves it (`core/`, its vectors, `verifier2/`, and the freeze test suite in `spec/`, which informs the freeze), and the record (`docs/`).”); what it proves has no ground now: question 10. |
| F2. Its Python stories: 24 test methods in 5 classes (counted), and 36 story files | `verifier2/test_agreements_endings.py`, `verifier2/stories/` | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” | Not run by CI (counted: no workflow names verifier2). |
| F3. The export of random collective histories into the core's tests | `verifier2/export/export.rs`, included by `core/tests/agreements_invariants.rs`, line 4160 | retired | Agreements, “Gone to cMIPs” (what-stands-now) | “§5.11, shares and how they move, collectives, referrals, vows.” | Ignored unless asked for (traced). |

### 3.7 `wasm/`

`mor-wasm` has 168 bindings (counted); 78 reach Agreements, each with a line in Appendix 3. By mark (counted from Appendix 3): retired 39; retired and waiting for Money 13; waiting for Money 14; rewritten 10; rewritten and waiting for Money 2.

| Item | Path | Mark | Rule | Quoted sentence | Ground |
|---|---|---|---|---|---|
| G1. The core's bindings that are not Agreements (CBOR, hashes, acts, chains, X-Wing, sealed containers, text, specs) | `wasm/src/lib.rs` | not Agreements | — | — | Stay with the core's browser build (the split). Counted: 48 of the 119 bindings in `lib.rs`. |
| G2. The Agreements bindings: terms, consent, records, forks, closings, splits, purchases, vows, contests (71 in `lib.rs`) | `wasm/src/lib.rs` | as Appendix 3 | section 8 (encoding 3) | “none is yet written for encoding 3, and this text changes no code.” | Encoding 3 names "their WebAssembly bindings" among what is encoding 2's and not yet written. Counted. |
| G3. The control model's bindings (`agreements_control_pack`, `agreements_control_cmip`, `agreements_query_answer`, `agreements_control_answer`) | `wasm/src/lib.rs`, lines 1953 to 1995 | waiting for Money draft 15; moves to Dubsar (they call `mor-control`) | Money, “The receiver and the Control socket” (what-stands-now); “MOR is MOR”, 20:02–20:03 (the ledger) | “move to Money; a payment names the Terms it read.” “MOR does not have cMIPs.” | Traced. |
| G4. The collective chain-key bindings (`deal_chain_key`, `verify_share`, `share_on_paper`, `rebuild_chain_key_from_paper`, `rebuild_chain_key`), through `mor-airgap` | `wasm/src/lib.rs`, lines 4422 to 4598 | retired (as Agreements'); moves to Dubsar (the Module) | Agreements, “Gone to cMIPs” (what-stands-now); “MOR is MOR”, 20:04–20:05 (the ledger) | “§5.11, shares and how they move, collectives, referrals, vows.” “Yes pls. Anything that is not core moves there” | Traced. |
| G5. Money's bindings that read agreements (`agreements_choose`, `agreements_pointer`), and the rest of `money_js.rs` (payment cMIP, Lightning, on-chain, anchoring) | `wasm/src/money_js.rs` (44 bindings, 2 of them Agreements', counted) | waiting for Money draft 15; the cMIP and Module half a place to settle | 5.9.1 (draft 26); “MOR is MOR”, 20:04–20:05 (the ledger) | “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” “Yes pls. Anything that is not core moves there” | Traced. |
| G6. Publications and tips | `wasm/src/publication_js.rs`, `wasm/src/tip_js.rs` | retired; waiting for Money draft 15 | 5.9.2 (draft 26) | “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” | Traced. |
| G7. The crate's dependencies on `mor-control`, `mor-airgap`, `mor-payment`, `mor-lightning`, `mor-onchain`, `mor-anchoring`, `mor-conversion`, `mor-split` | `wasm/Cargo.toml` | place to settle | “MOR is MOR”, 20:04–20:05 (the ledger) | “Yes pls. Anything that is not core moves there” | The lead's list keeps the core's browser build and does not say how its cMIP half goes: question 9. Counted: 8 edges. |
| G8. The README's "For the Dubsar Suite" tables (drafts 19 and 20) | `wasm/README.md` | retired | Money, “The receiver and the Control socket” (what-stands-now); Agreements, “Gone to cMIPs” (what-stands-now) | “move to Money; a payment names the Terms it read.” | Traced. |

### 3.8 `harness/`, `scripts/`, `.github/workflows/`

| Item | Path | Mark | Rule | Quoted sentence | Ground |
|---|---|---|---|---|---|
| H1. The gauntlet (`mor-gauntlet`): its program names no Agreements item (counted: the 8 matches of "agreement" in `harness/src` are "disagreements") | `harness/src/` | place to settle | “MOR is MOR”, 20:15–20:17, the MOR lead's lean (to check) (the ledger) | “the gauntlet is retired with a pointer, not moved, since it checks one relay program against an older MOR” | The lead's lean, to check. |
| H2. The harness's tests that read Agreements publications (anchoring, conversion) and Agreements' view (Lightning rail) | `harness/tests/anchoring.rs`, `conversion.rs`, `lightning_rail.rs` | retired; waiting for Money draft 15; place to settle | 5.9.2 (draft 26); “MOR is MOR”, 20:04–20:05 (the ledger) | “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” | They need `mor-payment`, `mor-anchoring`, `mor-conversion`, `mor-lightning`, `mor-onchain` (dev-dependencies, counted). Traced. |
| H3. The ordering simulation for collectives (Agreements draft 7, F109) | `harness/ordering/` (`mor-ordering-sim`) | retired; place to settle | Agreements, “Gone to cMIPs” (what-stands-now); 5.8.1 (draft 26) | “§5.11, shares and how they move, collectives, referrals, vows.” “A keeper gives no order and vouches for nothing: every verifier checks each act for itself, and knots order acts (§5.13).” | It judges "before" and "after" on a collective's own sequence and a keeper's order (traced, its README). |
| H4. Every test in the repository, one command | `scripts/test-all.sh` | rewritten; place to settle | “MOR is MOR”, 20:04–20:05 (the ledger) | “Yes pls. Anything that is not core moves there” | It runs `cargo test --workspace`, builds the browser build from `clients/genesis`, and runs every client and module (traced). |
| H5. The c-box snapshot: the texts, the latest collective-control cMIP and the vectors | `scripts/c-box/make-c-box.sh`, `README.md`, `vectors-README.md` | rewritten; place to settle | Money, “The receiver and the Control socket” (what-stands-now); “MOR is MOR”, 20:02–20:03 (the ledger) | “move to Money; a payment names the Terms it read.” “MOR does not have cMIPs.” | It copies `cmips/cmip-collective-control-draft-*.md` (line 22) and `core/vectors/*.json` (line 24). Traced. |
| H6. The rehearsal scripts | `scripts/rehearsal/rehearse.ts`, `outside.ts` | moves to Dubsar; place to settle | “MOR is MOR”, 20:04–20:05 (the ledger) | “Yes pls. Anything that is not core moves there” | `rehearse.ts` imports `clients/repo/src/agreements.ts` (line 25). Traced. |
| H7. `scripts/mip-remaining.py` | `scripts/mip-remaining.py` | not Agreements | — | — | Names `spec/archive/MIR-agreements-draft-10.md` in a list of files (line 34) and treats `core/vectors/*.json` as published (line 54). Traced. |
| H8. CI: the workspace's tests, the vectors regenerated byte for byte, the Python check, the browser build, every client and module | `.github/workflows/test.yml` | rewritten | “MOR is MOR”, 20:04–20:05 (the ledger); section 8 (encoding 3) | “Yes pls. Anything that is not core moves there” | Lines 35, 38, 41, 44 and the client steps (traced). The vectors step regenerates the Agreements layer (E1). |
| H9. The release and client workflows | `.github/workflows/release-*.yml` (6), `site-webkit.yml`, `suite-webkit.yml`, `nakisib.yml`, `kishib-seal-macos.yml` | moves to Dubsar | “MOR is MOR”, 20:04–20:05 (the ledger) | “Yes pls. Anything that is not core moves there” | Each builds the browser build (with its Agreements bindings) for a client (counted: 9 of 10 name `wasm`). The lead's proposal moves "their CI, release workflows" (the ledger, 20:09 to 20:11, the leads' proposal, to check). |

### 3.9 `cmips/`, `modules/`, `relay/`, `clients/`: only what reaches Agreements

All move to Dubsar by the split (“Yes pls. Anything that is not core moves there”; “MOR does not have cMIPs.”; “Relay software is a community implementation, it should be Dubsar. There is no single way to do it.”). What reaches Agreements code is counted by `grep` for `mor_core::agreements` or `agreements::` in Rust, and for `agreements[A-Z]` identifiers in TypeScript outside `node_modules` and the built `wasm/` folders.

| Item | Path | Mark | Rule | Quoted sentence | Ground |
|---|---|---|---|---|---|
| I1. The default control cMIP (`mor-control`): areas, issuance, proxies, its own acts (types 26 to 28) | `cmips/control/` (Rust: 26 lines reach `agreements::`) | moves to Dubsar; waiting for Money draft 15 | “MOR is MOR”, 20:02–20:03 (the ledger); Money, “The receiver and the Control socket” (what-stands-now) | “MOR does not have cMIPs.” “move to Money; a payment names the Terms it read.” | The core's only edge to a cMIP (section 4). Counted. |
| I2. The split cMIP (`mor-split`): stakes, payouts, ties | `cmips/split/` (uses `divide_stake`, `Publication`, `ShareRule`, `Sold`, `Unfilled`, traced at `src/lib.rs`, line 27) | moves to Dubsar; retired as Agreements' | “MOR is MOR”, 20:02–20:03 (the ledger); 5.9.2 (draft 26) | “Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.” | Counted: 8 lines in 4 files. |
| I3. The anchoring, conversion and payment cMIPs | `cmips/anchoring/`, `cmips/conversion/`, `cmips/payment/` | moves to Dubsar; waiting for Money draft 15 | “MOR is MOR”, 20:02–20:03 (the ledger); 5.9.1 (draft 26) | “This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say.” | `anchoring` builds publications and implements `agreements::ProofChecker` (traced, `src/service.rs`, lines 58, 193, 702). Counted: 19 lines in 3 files. |
| I4. The cMIP drafts that name Agreements | `cmips/*.md` (counted: 74 files) | moves to Dubsar | “MOR is MOR”, 20:02–20:03 (the ledger) | “MOR does not have cMIPs.” | Counted. |
| I5. The Modules that reach Agreements: air-gapped signer (a collective's founding declaration in a test), Lightning and on-chain rails (tests on agreements, conversion, services) | `modules/airgap/`, `modules/lightning/`, `modules/onchain/`; 7 Module drafts | moves to Dubsar | “MOR is MOR”, 20:04–20:05 (the ledger) | “Yes pls. Anything that is not core moves there” | Counted: 62 lines in 8 Rust files. |
| I6. The relay program: a grant's key (type 9) read at the relay | `relay/src/node.rs`, lines 41, 49, 1430 to 1433; `relay/tests/grants.rs` | moves to Dubsar; retired as Agreements' | “MOR is MOR”, relayed 20:20 (the ledger); 5.6.1 (draft 26) | “Relay software is a community implementation, it should be Dubsar. There is no single way to do it.” | Traced. |
| I7. The clients that call Agreements bindings (distinct `agreements*` identifiers counted): assess 11, collective 36, connector 2, damgar 50, desk 61, dub 50, genesis 2, grants 7, kishib 51, repo 11, site 51, split-service 3, ummia 51 | `clients/*/` (13 of 23 folders) | moves to Dubsar | “MOR is MOR”, 20:04–20:05 (the ledger) | “Yes pls. Anything that is not core moves there” | Counted. |
| I8. The core's browser build script | `clients/genesis/scripts/build-wasm.sh` (`npm run wasm`) | place to settle | “MOR is MOR”, 20:04–20:05 (the ledger) | “Yes pls. Anything that is not core moves there” | The script that builds the core's browser build lives in a client folder that moves (traced): question 9. |

---

## 4. The split: what depends on what

### 4.1 The workspace

`Cargo.toml`'s members (counted: 13): `core`, `cmips/anchoring`, `cmips/control`, `cmips/conversion`, `cmips/payment`, `cmips/split`, `harness`, `harness/ordering`, `modules/airgap`, `modules/lightning`, `modules/onchain`, `relay`, `wasm`.

By the lead's list (30 November): **stay**: `core`, `wasm` (the core's half), and `verifier2/` (no crate). **Move**: the five `cmips/` crates, the three `modules/` crates, `relay`. **Place to settle**: `harness`, `harness/ordering`, `wasm`'s cMIP half.

### 4.2 `mor-core`'s dependencies

Dependencies (counted: 10), none a path dependency: `sha2`, `chacha20poly1305`, `unicode-normalization`, `fips205`, `rand_core`, `k256`, `fips203`, `x25519-dalek`, `curve25519-dalek`, `sha3`.

Dev-dependencies (counted: 9): `mor-control` (path `../cmips/control`), `hex`, `serde_json`, `slh-dsa`, `libcrux-ml-kem`, `libcrux-curve25519`, `libcrux-sha3`, `proptest`, `bech32`, and nothing else. `mor-control` is the only path dependency: it is held by 13 test files and 2 files of `core/examples/support` (counted: `agreements.rs`, `agreements_collective.rs`, `agreements_draft_10.rs`, `agreements_draft_14.rs`, `agreements_invariants.rs`, `keyless_collective.rs`, `money_f145.rs`, `money_rule_15.rs`, `purchase_contest.rs`, `review_announcements.rs`, `review_live_work.rs`, `vectors.rs`, `vows.rs`; `scenario9.rs`, `verdicts.rs`). Counted: 52 occurrences of `mor_control::held` in `core/`.

### 4.3 Every path dependency, and what the split does to it

Counted from each member's `Cargo.toml`: 33 path dependencies.

| # | From | To | Kind | Cut by the split? | What replaces it |
|---|---|---|---|---|---|
| 1 | `core` (`mor-core`) | `cmips/control` (`mor-control`) | dev-dependency | yes | the test-only stand-in for the Control socket, in `core/tests` (the ledger, 20:07); also needed by `core/examples/support` (question 3) |
| 2 | `cmips/anchoring` (`mor-anchoring`) | `core` (`mor-core`) | dependency | yes | a pinned MOR commit, read from Dubsar's repository |
| 3 | `cmips/anchoring` (`mor-anchoring`) | `cmips/payment` (`mor-payment`) | dependency | no: both move | nothing needed |
| 4 | `cmips/control` (`mor-control`) | `core` (`mor-core`) | dependency | yes | a pinned MOR commit, read from Dubsar's repository |
| 5 | `cmips/conversion` (`mor-conversion`) | `core` (`mor-core`) | dependency | yes | a pinned MOR commit, read from Dubsar's repository |
| 6 | `cmips/conversion` (`mor-conversion`) | `cmips/payment` (`mor-payment`) | dependency | no: both move | nothing needed |
| 7 | `cmips/payment` (`mor-payment`) | `core` (`mor-core`) | dependency | yes | a pinned MOR commit, read from Dubsar's repository |
| 8 | `cmips/split` (`mor-split`) | `core` (`mor-core`) | dependency | yes | a pinned MOR commit, read from Dubsar's repository |
| 9 | `harness` (`mor-harness`) | `core` (`mor-core`) | dependency | only if `harness` moves | a pinned MOR commit (question 6) |
| 10 | `harness` (`mor-harness`) | `relay` (`mor-relay`) | dependency | only if `harness` stays | the rail tests move with the Modules; the gauntlet's `mor-relay` edge goes with the gauntlet (question 6) |
| 11 | `harness` (`mor-harness`) | `cmips/payment` (`mor-payment`) | dev-dependency | only if `harness` stays | the rail tests move with the Modules; the gauntlet's `mor-relay` edge goes with the gauntlet (question 6) |
| 12 | `harness` (`mor-harness`) | `modules/lightning` (`mor-lightning`) | dev-dependency | only if `harness` stays | the rail tests move with the Modules; the gauntlet's `mor-relay` edge goes with the gauntlet (question 6) |
| 13 | `harness` (`mor-harness`) | `modules/onchain` (`mor-onchain`) | dev-dependency | only if `harness` stays | the rail tests move with the Modules; the gauntlet's `mor-relay` edge goes with the gauntlet (question 6) |
| 14 | `harness` (`mor-harness`) | `cmips/anchoring` (`mor-anchoring`) | dev-dependency | only if `harness` stays | the rail tests move with the Modules; the gauntlet's `mor-relay` edge goes with the gauntlet (question 6) |
| 15 | `harness` (`mor-harness`) | `cmips/conversion` (`mor-conversion`) | dev-dependency | only if `harness` stays | the rail tests move with the Modules; the gauntlet's `mor-relay` edge goes with the gauntlet (question 6) |
| 16 | `modules/airgap` (`mor-airgap`) | `core` (`mor-core`) | dependency | yes | a pinned MOR commit, read from Dubsar's repository |
| 17 | `modules/lightning` (`mor-lightning`) | `core` (`mor-core`) | dependency | yes | a pinned MOR commit, read from Dubsar's repository |
| 18 | `modules/lightning` (`mor-lightning`) | `cmips/payment` (`mor-payment`) | dependency | no: both move | nothing needed |
| 19 | `modules/onchain` (`mor-onchain`) | `core` (`mor-core`) | dependency | yes | a pinned MOR commit, read from Dubsar's repository |
| 20 | `modules/onchain` (`mor-onchain`) | `cmips/payment` (`mor-payment`) | dependency | no: both move | nothing needed |
| 21 | `modules/onchain` (`mor-onchain`) | `cmips/anchoring` (`mor-anchoring`) | dependency | no: both move | nothing needed |
| 22 | `modules/onchain` (`mor-onchain`) | `cmips/conversion` (`mor-conversion`) | dependency | no: both move | nothing needed |
| 23 | `modules/onchain` (`mor-onchain`) | `modules/lightning` (`mor-lightning`) | dev-dependency | no: both move | nothing needed |
| 24 | `relay` (`mor-relay`) | `core` (`mor-core`) | dependency | yes | a pinned MOR commit, read from Dubsar's repository |
| 25 | `wasm` (`mor-wasm`) | `core` (`mor-core`) | dependency | no: both stay | nothing needed |
| 26 | `wasm` (`mor-wasm`) | `cmips/control` (`mor-control`) | dependency | yes | place to settle: the cMIP half of the browser build moves and takes `mor-wasm` by pinned MOR commit (lean, question 9) |
| 27 | `wasm` (`mor-wasm`) | `modules/airgap` (`mor-airgap`) | dependency | yes | place to settle: the cMIP half of the browser build moves and takes `mor-wasm` by pinned MOR commit (lean, question 9) |
| 28 | `wasm` (`mor-wasm`) | `cmips/payment` (`mor-payment`) | dependency | yes | place to settle: the cMIP half of the browser build moves and takes `mor-wasm` by pinned MOR commit (lean, question 9) |
| 29 | `wasm` (`mor-wasm`) | `modules/lightning` (`mor-lightning`) | dependency | yes | place to settle: the cMIP half of the browser build moves and takes `mor-wasm` by pinned MOR commit (lean, question 9) |
| 30 | `wasm` (`mor-wasm`) | `modules/onchain` (`mor-onchain`) | dependency | yes | place to settle: the cMIP half of the browser build moves and takes `mor-wasm` by pinned MOR commit (lean, question 9) |
| 31 | `wasm` (`mor-wasm`) | `cmips/anchoring` (`mor-anchoring`) | dependency | yes | place to settle: the cMIP half of the browser build moves and takes `mor-wasm` by pinned MOR commit (lean, question 9) |
| 32 | `wasm` (`mor-wasm`) | `cmips/conversion` (`mor-conversion`) | dependency | yes | place to settle: the cMIP half of the browser build moves and takes `mor-wasm` by pinned MOR commit (lean, question 9) |
| 33 | `wasm` (`mor-wasm`) | `cmips/split` (`mor-split`) | dependency | yes | place to settle: the cMIP half of the browser build moves and takes `mor-wasm` by pinned MOR commit (lean, question 9) |

### 4.4 Edges outside Cargo

| From | To | How | Cut? | What replaces it |
|---|---|---|---|---|
| `core/tests/agreements_invariants.rs` | `verifier2/export/export.rs` | `include!` (line 4161) | no: both stay | nothing needed |
| `.github/workflows/test.yml`, `scripts/test-all.sh` | `clients/genesis` | the browser build is built by `cd clients/genesis && npm run wasm` | yes | nothing yet: the core needs a build script of its own in MOR (question 9) |
| `clients/genesis/scripts/build-wasm.sh` | `wasm/` (`cargo build -p mor-wasm`) | shell | yes (the client moves) | Dubsar builds MOR's browser build from a pinned MOR commit |
| `clients/genesis/test/shown.test.ts` | `core/vectors/textual-forms.json` | file read | yes | a pinned MOR commit (not Agreements) |
| `scripts/rehearsal/rehearse.ts` | `clients/repo/src/agreements.ts` | import | yes | moves with it (H6) |
| `scripts/c-box/make-c-box.sh` | `cmips/cmip-collective-control-draft-*.md` | copy | yes | nothing: the control cMIP leaves the core's snapshot (H5) |
| `.github/workflows/test.yml` | every client and JavaScript module | CI steps | yes | Dubsar's CI, green before MOR removes anything (the leads' proposal, to check) |
| The crates that move (`cmips/split`, `cmips/anchoring`, `cmips/conversion`, `cmips/payment`, `cmips/control`, `modules/*`, `relay`) | `mor_core::agreements` (Publication, Grant, `divide_stake`, `ProofChecker`, `founding_declaration`, the view) | Rust `use` | yes | a pinned MOR commit, taken **before** the core's Agreements is rewritten: the rewrite removes what they use (inferred) |

---

## 5. The counts

**The core's tests**, run once on main at 1499aac8 with `cargo test -p mor-core --locked` (it builds here, in 39 s): **550 passed, 0 failed, 1 ignored**, in 31 test binaries (counted from the log: 22 unit tests in `src/lib.rs`, 529 in `core/tests`, 0 doc-tests). The ignored test is `verifier2_export::verifier2_export`. Two compiler warnings, both in `gen_vectors` (an unused `mut`).

**Test functions**, counted by script: 528 in `core/tests/*.rs`, plus 1 included from `verifier2`. Listed in Appendix 1: 385 (every test of the 11 files whose subject is Agreements, 361, with the 23 tests of 7 mixed files whose bodies name Agreements, and the verifier2 export). By mark: not Agreements 5; retired 215; retired and waiting for Money 36; rewritten 92; rewritten and waiting for Money 5; waiting for Money draft 15 32.

**Vector cases**, counted from `verdicts.json`: 618 in all; 269 Agreements, in 27 questions; 15 of them checked by the Python check. By the case's own mark (Appendix 2): retired 152; retired and waiting for Money 32; rewritten 44; rewritten and waiting for Money 2; waiting for Money draft 15 39. 57 cases of other layers name Agreements.

**Bindings**: 168 in `mor-wasm`, 78 reaching Agreements.

**Path dependencies**: 33; cut by the split: 18 certainly, and 6 more if `harness` stays in MOR (or 1 more if it moves).

**Quotations**: every sentence of section 2, and every quotation in this sheet's opening (the wish, the warning, the split), was found word for word in its source by a script that reads draft 26 and encoding 3 from commit 6e9f0723 and the rest from main: 42 sentences, none missing. The same script scans this file for home-folder paths of a personal computer, e-mail addresses, onion and IP addresses, ports, private-key blocks and the names in the repository's commit authors, and finds none (its only hits are clock times such as 20:04, which are no ports).

---

## 6. Questions, for the codemeister

Those that change a mark first. Each with my lean.

1. **What "rewritten" means here.** For a subject draft 26 keeps (a deal's completion, forks, an agreement as a party, the keeper's where, the contest, the ending condition, the clock, closed formats), I marked the code "rewritten", though not one line of it can be edited into encoding 3's bytes: it will be written new. Should these be marked "retired" with a note that the subject returns? *Lean: keep "rewritten", read as "the subject has a draft 26 rule; the code is written again from encoding 3", so that part 2 can find what to write.*
2. **The core's collective code and its 260-test suite.** Marked retired. Does any of it move to Dubsar as material for the collective cMIPs, or is it closed in MOR with a pointer? The split moves folders (`cmips/`, `modules/`, `relay/`, clients); this code is in `core/`. *Lean: retired and closed with a pointer, nothing moved; Dubsar starts its cMIPs from draft 26 ("a thing built on the core starts in Dubsar's repository"), reading MOR's history by pinned commit if it wants it.*
3. **The Control stand-in.** The ledger has the core's tests take a test-only stand-in for the Control socket. But draft 26 has no Control socket (it moves to Money), so no rewritten Agreements test needs it; only the old tests do, and they retire. His words on that code (20:07): “The control code forces you to keep (and possibly add)  all that is needed for it to work. So, it is your job to ensure that is always up to date”. *Lean: the stand-in waits for Money draft 15, and is written when Money's Control socket is; until then the old tests keep `mor-control` and retire with it. This changes A8 and edge 1 from "a stand-in" to "waiting for Money draft 15".*
4. **The verdict vectors' Agreements layer.** 269 cases; under E2 every one of their acts is "not this encoding". *Lean: retire the layer whole and write a new one from encoding 3 (with the README's counts brought to the file: today it says 559 and 220, the file holds 618 and 269); keep the 57 other-layer cases that name Agreements until their own MIRs' rewrites.*
5. **Collectives in Identity draft 16 and Text draft 11.** `identity.rs` (a genesis with a founding agreement), `chain.rs` (a collective's decisions) and `text.rs` (a text naming a collective's decision) follow those MIRs, which still name collectives. I marked them retired as Agreements' ground only. *Lean: leave them untouched in part 2, and mark them for the Identity and Text rewrites.*
6. **`harness/`, place to settle.** *Lean: the gauntlet retired with a pointer (the lead's lean in the ledger); the rail tests (`anchoring.rs`, `conversion.rs`, `lightning_rail.rs`, `onchain_rail.rs`) move to Dubsar with the Modules; `references.rs` with them.*
7. **`harness/ordering/`, place to settle.** *Lean: retired with a pointer: it tests an ordering rule for collectives under draft 7.*
8. **`scripts/`, place to settle.** *Lean: `test-all.sh` rewritten to MOR's core alone; `rehearsal/` moves to Dubsar; `c-box/` rewritten without the control cMIP; `mip-remaining.py` kept as it is.*
9. **The browser build's cMIP half, and its build script.** *Lean: split `mor-wasm` in two: the core's bindings stay in MOR; the cMIP and Module bindings (control, airgap, payment, Lightning, on-chain, anchoring, conversion, split) move to Dubsar and take `mor-wasm` by pinned MOR commit. Move `build-wasm.sh` from `clients/genesis/scripts/` into `wasm/`, so that MOR builds its own browser build and CI no longer reaches into a client.*
10. **`verifier2/`.** The split keeps it ("what proves it"), but it proves draft 10's collective endings, which draft 26 leaves no ground. *Lean: keep the folder as record, mark its code retired, and plan a second verifier written from draft 26 and encoding 3 alone, as verifier2 was written from draft 10.*
11. **Money's routes in the Agreements module** (`view/routes.rs`, Money rules 24 to 28). *Lean: waiting for Money draft 15, then Money's code, outside `agreements/`.*
12. **The moved crates' edge to the core.** They use `mor_core::agreements` items the rewrite will remove. *Lean: Dubsar pins a MOR commit before part 2 changes a line, as the leads' order ("nothing in flight") already implies.*
13. **A text behind its text (no mark changes).** Encoding 3's E24 note says "draft 26's 5.1.2 now reads \"they name the same `terms`, `kind`, …\"", but draft 26 at 62bf3960 reads "Those acts are one signing of x where they are the same act but for their signer and their place in that signer's own line" (both found by script). *Lean: for the scribe, at encoding 3's next pass.*
14. **Envelopes rule 18's list (no mark changes).** Envelopes draft 12 lets Agreements act types carry `acks`; encoding 3's E3 forbids it for every draft 26 act. B6 is kept as Envelopes'. *Lean: put it to the Envelopes rewrite: keep Agreements in the list (harmless) or take it out (truer).*

---


## Appendix 1. Every test function that touches Agreements, one line each

*Counted by script from `core/tests/*.rs` at main 1499aac8: a test function is a `fn` under `#[test]`. Files whose subject is Agreements are listed whole; in mixed files only the tests whose body names `agreements`/`Agreements` are listed. Each line's mark is* ***inferred*** *from the test's name (and its doc comment where the name says nothing): read the file-level mark in section 3.3 first. The ground column names a ground of section 2; its sentence is quoted there.*

| # | File | Line | Test | Mark | Ground |
|---|---|---|---|---|---|
| 1 | `agreements.rs` | 159 | `terms_round_trip_and_decode_strictly` | retired | GONE |
| 2 | `agreements.rs` | 194 | `field_4_is_a_rule_in_founding_terms_and_a_mark_in_a_clone` | retired | GONE |
| 3 | `agreements.rs` | 236 | `a_deal_has_everyone_as_its_rules` | retired | GONE |
| 4 | `agreements.rs` | 256 | `a_judge_never_handles_what_it_judges` | retired | LANG |
| 5 | `agreements.rs` | 304 | `areas_are_checked` | retired | GONE |
| 6 | `agreements.rs` | 363 | `every_layer_is_named` | retired | GONE |
| 7 | `agreements.rs` | 386 | `every_constitutional_voice_is_covered` | retired | GONE |
| 8 | `agreements.rs` | 413 | `a_grammar_leaves_a_way_to_rotate` | retired | GONE |
| 9 | `agreements.rs` | 439 | `the_powers_a_clone_needs_are_read_from_its_changes` | retired | NOVERS |
| 10 | `agreements.rs` | 518 | `extensions_need_every_lane_they_declare` | retired | POWER, GONE |
| 11 | `agreements.rs` | 541 | `r4_a_specification_serving_two_layers_answers_to_both_lanes` | retired | POWER, GONE |
| 12 | `agreements.rs` | 561 | `a_deals_clone_needs_every_party` | retired | NOVERS |
| 13 | `agreements.rs` | 605 | `a_chain_of_judgment_passes_unknown_to_the_next` | retired | LANG |
| 14 | `agreements.rs` | 638 | `a_chain_follows_named_judges_and_its_specifications_judge_only` | retired | LANG |
| 15 | `agreements.rs` | 699 | `a_chain_of_judgment_has_periods_on_a_compulsory_time_reference` | retired | LANG |
| 16 | `agreements.rs` | 742 | `stakes_are_written_in_millionths` | retired | GONE |
| 17 | `agreements.rs` | 817 | `the_departed_members_entry_records_who_left` | retired | GONE |
| 18 | `agreements.rs` | 854 | `a_constitutional_version_changing_a_judge_needs_both_rules` | retired | LANG |
| 19 | `agreements.rs` | 879 | `terms_carrying_the_split_fields_are_refused` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 20 | `agreements.rs` | 912 | `a_publications_plan_round_trips_and_refuses_the_owners_line` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 21 | `agreements.rs` | 949 | `f219_refund_terms_are_a_point_on_the_time_reference` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 22 | `agreements.rs` | 997 | `a_seat_weight_is_out_of_format_3_8d` | retired | LANG |
| 23 | `agreements.rs` | 1021 | `rules_by_share_have_their_fields_3_7ah` | retired | GONE |
| 24 | `agreements.rs` | 1084 | `a_holders_rule_is_a_collectives_only_1_9g_3_7aj` | retired | GONE |
| 25 | `agreements.rs` | 1142 | `owners_who_vote_on_membership_can_be_declared_absent_3_7an` | retired | GONE |
| 26 | `agreements_collective.rs` | 785 | `a_collective_exists_only_when_every_founder_signed` | retired | GONE |
| 27 | `agreements_collective.rs` | 798 | `acts_fall_in_the_lanes_the_terms_give` | retired | POWER, GONE |
| 28 | `agreements_collective.rs` | 847 | `receipts_count_only_on_rails_the_collective_named` | retired | GONE |
| 29 | `agreements_collective.rs` | 883 | `the_treasurer_adopts_a_cmip_and_the_record_places_it` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 30 | `agreements_collective.rs` | 960 | `false_marks_sink_clones_and_areas_are_exclusive` | retired | GONE |
| 31 | `agreements_collective.rs` | 1085 | `a_departure_takes_effect_at_the_labels_line` | retired | GONE |
| 32 | `agreements_collective.rs` | 1173 | `a_records_registrations_stand_without_its_clone` | retired | GONE |
| 33 | `agreements_collective.rs` | 1192 | `a_rotation_declares_the_membership_clone_with_its_signatures` | retired | GONE |
| 34 | `agreements_collective.rs` | 1246 | `a_number_never_asks_for_more_voices_than_remain` | retired | GONE |
| 35 | `agreements_collective.rs` | 1280 | `a_member_removed_where_the_constitution_allows_it` | retired | GONE |
| 36 | `agreements_collective.rs` | 1309 | `a_departed_holders_stake_never_shrinks_without_them` | retired | GONE |
| 37 | `agreements_collective.rs` | 1390 | `an_emptied_area_ends_its_grants` | retired | POWER, GONE |
| 38 | `agreements_collective.rs` | 1545 | `a_revocation_ends_the_grant_key` | retired | POWER, GONE |
| 39 | `agreements_collective.rs` | 1624 | `a_grant_reaches_only_its_scope_and_its_limits_answer_unknown` | retired | POWER, GONE |
| 40 | `agreements_collective.rs` | 1761 | `a_collectives_negotiation_is_talk` | retired | GONE |
| 41 | `agreements_collective.rs` | 1779 | `co_holders_carry_on` | retired | GONE |
| 42 | `agreements_collective.rs` | 1804 | `an_area_keeps_its_number_and_its_id` | retired | GONE |
| 43 | `agreements_collective.rs` | 1851 | `concurrent_lines` | rewritten | FORK |
| 44 | `agreements_collective.rs` | 1907 | `an_omitted_fork_a_keeper_and_a_backdated_fork` | rewritten | FORK |
| 45 | `agreements_collective.rs` | 1940 | `the_keepers_of_the_agreement_in_force_place` | rewritten | KEEPWHERE |
| 46 | `agreements_collective.rs` | 1967 | `a_members_own_rotation_is_registered_on_the_line` | retired | GONE |
| 47 | `agreements_collective.rs` | 2010 | `open_formats_are_refused_not_guessed` | rewritten | E4 |
| 48 | `agreements_collective.rs` | 2045 | `a_rotation_declaring_nothing_carries_the_agreement_forward` | retired | GONE |
| 49 | `agreements_collective.rs` | 2100 | `a_clone_of_one_branch_recorded_after_both_lines_resolves_the_fork` | rewritten | FORK |
| 50 | `agreements_collective.rs` | 2141 | `a_fork_is_resolved_from_the_latest_clone_of_a_branch` | rewritten | FORK |
| 51 | `agreements_collective.rs` | 2215 | `a_declaration_removes_a_voice_at_the_labels_line` | retired | LANG |
| 52 | `agreements_collective.rs` | 2334 | `a_declaration_is_the_authoritys_judgment_with_no_anchors` | retired | LANG |
| 53 | `agreements_collective.rs` | 2367 | `under_a_period_module_the_core_reads_no_anchor` | rewritten | CLOCK |
| 54 | `agreements_collective.rs` | 2387 | `abandonment_key_2_is_retired_and_key_3_names_a_cmip` | retired | LANG |
| 55 | `agreements_collective.rs` | 2427 | `the_absence_proof_cmip_is_a_judge` | retired | LANG |
| 56 | `agreements_collective.rs` | 2444 | `absence_proof_is_task_14_in_the_chain_of_judgment` | retired | LANG |
| 57 | `agreements_collective.rs` | 2480 | `under_an_absence_proof_cmip_a_declaration_counts_only_where_accepted` | retired | LANG |
| 58 | `agreements_collective.rs` | 2549 | `a_later_act_of_the_party_never_undoes_the_line` | rewritten | PREV |
| 59 | `agreements_collective.rs` | 2596 | `a_threshold_authority_is_counted_at_the_line` | retired | LANG |
| 60 | `agreements_collective.rs` | 2685 | `a_declaration_against_the_key_holder_takes_effect_at_the_recovery_rotation` | retired | LANG |
| 61 | `agreements_collective.rs` | 2743 | `a_threshold_declaration_at_the_recovery_rotation` | retired | LANG |
| 62 | `agreements_collective.rs` | 2813 | `only_the_recovery_rotation_names_a_declarations_signatures` | retired | LANG |
| 63 | `agreements_collective.rs` | 2851 | `a_seat_passes_by_nomination_after_a_declaration` | retired | LANG |
| 64 | `agreements_collective.rs` | 2908 | `a_seat_passes_by_automatic_succession` | retired | LANG |
| 65 | `agreements_collective.rs` | 3082 | `what_b14_leaves_open_is_refused` | rewritten | E4 |
| 66 | `agreements_collective.rs` | 3116 | `a_sole_chain_key_holders_successor_names_their_own_successor` | retired | GONE |
| 67 | `agreements_collective.rs` | 3199 | `a_succession_clone_adds_no_plan_where_the_key_is_shared` | retired | GONE |
| 68 | `agreements_collective.rs` | 3225 | `a_deal_changes_only_with_everyone` | retired | NOVERS |
| 69 | `agreements_collective.rs` | 3305 | `in_a_deal_a_declaration_draws_its_own_line` | retired | LANG |
| 70 | `agreements_collective.rs` | 3413 | `in_a_deal_the_absence_authority_is_one_identity` | retired | LANG |
| 71 | `agreements_collective.rs` | 3504 | `scenario_1_step_9_absence_is_the_authoritys_judgment` | retired | LANG |
| 72 | `agreements_collective.rs` | 3586 | `the_reference_absence_proof_module_judges_by_anchors` | retired | LANG |
| 73 | `agreements_collective.rs` | 3739 | `a_threshold_declarations_signers_do_not_acknowledge_it` | retired | LANG |
| 74 | `agreements_collective.rs` | 3780 | `an_identity_area_shows_its_consent_on_a_rotation` | retired | GONE |
| 75 | `agreements_collective.rs` | 3807 | `a_specification_serving_two_layers_needs_both_lanes` | retired | POWER, GONE |
| 76 | `agreements_collective.rs` | 3834 | `the_development_lane_adopts_extensions` | retired | POWER, GONE |
| 77 | `agreements_collective.rs` | 4084 | `founding_terms_carry_stakes_in_the_collective_itself` | retired | GONE |
| 78 | `agreements_collective.rs` | 4121 | `a_group_splits_off_and_its_members_become_departed_holders` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 79 | `agreements_collective.rs` | 4163 | `a_removal_under_a_lower_rule_completes` | retired | GONE |
| 80 | `agreements_collective.rs` | 4216 | `every_payout_matches_its_stake` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 81 | `agreements_collective.rs` | 4396 | `a_split_service_cannot_steer_ties_by_grinding_salts` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 82 | `agreements_collective.rs` | 4481 | `a_split_service_citing_no_previous_split_resets_the_count_a_deviation` | retired | E3 |
| 83 | `agreements_collective.rs` | 4509 | `two_splits_citing_the_same_previous_fork_the_chain_a_deviation` | rewritten | FORK |
| 84 | `agreements_collective.rs` | 4553 | `a_split_is_the_named_services_act_under_the_version_in_force` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 85 | `agreements_collective.rs` | 4687 | `a_collectives_owners_line_is_read_from_the_version_its_receipt_names` | retired | GONE |
| 86 | `agreements_collective.rs` | 4735 | `a_split_service_is_held_to_account` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 87 | `agreements_collective.rs` | 4862 | `f262_f265_an_absentees_share_follows_the_collectives_rules_and_the_closing_counts` | retired | GONE |
| 88 | `agreements_collective.rs` | 4926 | `the_pointer_check` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 89 | `agreements_collective.rs` | 4995 | `leftovers_go_by_largest_remainder_whatever_the_order` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 90 | `agreements_collective.rs` | 5068 | `a_collective_forks` | retired | GONE |
| 91 | `agreements_collective.rs` | 5310 | `a_fork_hands_out_its_whole_history` | rewritten | FORK |
| 92 | `agreements_collective.rs` | 5452 | `a_member_who_signs_no_side` | retired | GONE |
| 93 | `agreements_collective.rs` | 5506 | `what_is_not_a_fork` | rewritten | FORK |
| 94 | `agreements_collective.rs` | 5576 | `a_fork_resting_on_a_readers_own_attempt_is_unknown` | rewritten | FORK |
| 95 | `agreements_collective.rs` | 5631 | `a_work_is_released_to_the_public_domain` | retired | ENVELOPE |
| 96 | `agreements_collective.rs` | 5727 | `a_release_is_judged_by_the_agreement_in_force` | retired | LANG |
| 97 | `agreements_collective.rs` | 5786 | `two_complete_versions_of_a_deal` | retired | NOVERS |
| 98 | `agreements_collective.rs` | 5861 | `a_deals_fork_is_settled_by_a_version_naming_both_branches` | rewritten | FORK |
| 99 | `agreements_collective.rs` | 5886 | `a_payment_naming_another_branch_raises_the_alarm` | rewritten | FORK |
| 100 | `agreements_collective.rs` | 5942 | `a_timed_release` | rewritten | ENDING, DISSOLVE |
| 101 | `agreements_collective.rs` | 6018 | `a_collective_releases_its_work_and_closes` | retired | GONE |
| 102 | `agreements_collective.rs` | 6125 | `a_bankrupt_collective_settles_by_stakes_and_a_release` | retired | GONE |
| 103 | `agreements_collective.rs` | 6188 | `the_clause_in_force_judges_a_party_removed_before_a_judicial_change` | retired | LANG |
| 104 | `agreements_collective.rs` | 6222 | `a_creditors_release_has_one_format` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 105 | `agreements_collective.rs` | 6257 | `an_act_in_the_collectives_name_is_done_once_sealed_wherever_held` | retired | GONE |
| 106 | `agreements_collective.rs` | 6319 | `terms_field_25_is_withdrawn` | rewritten | E4 |
| 107 | `agreements_collective.rs` | 6336 | `a_collective_releases_a_debt_by_its_money_lane` | retired | GONE |
| 108 | `agreements_collective.rs` | 6374 | `a_collective_keeps_two_chains` | retired | GONE |
| 109 | `agreements_collective.rs` | 6443 | `a_record_not_done_is_no_line` | retired | GONE |
| 110 | `agreements_collective.rs` | 6476 | `the_ending_wins` | rewritten | ENDING, DISSOLVE |
| 111 | `agreements_collective.rs` | 6539 | `a_payment_racing_a_publications_ending_is_settled_by_the_split_service` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 112 | `agreements_collective.rs` | 6584 | `an_ending_is_judged_on_its_own_history` | retired | LANG |
| 113 | `agreements_collective.rs` | 6626 | `a_closing_must_be_done` | rewritten | ENDING, DISSOLVE |
| 114 | `agreements_collective.rs` | 6658 | `a_closing_whose_history_names_an_act_not_held_is_unknown_3_9af` | retired | E3 |
| 115 | `agreements_collective.rs` | 6685 | `a_persons_grant_key_is_added_and_revoked_by_everyday_acts` | retired | POWER, GONE |
| 116 | `agreements_collective.rs` | 6808 | `a_publications_backups_are_its_fields_11_and_12` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 117 | `agreements_collective.rs` | 6845 | `f260_a_direct_buyer_tries_the_services_in_order` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 118 | `agreements_collective.rs` | 6944 | `a_receipt_pays_a_debt_only_with_the_rails_answer_and_in_its_unit` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 119 | `agreements_collective.rs` | 6981 | `a_debt_is_paid_only_where_the_creditors_rules_let_it_count` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 120 | `agreements_collective.rs` | 7065 | `a_debt_paid_through_a_readers_own_attempt_is_unknown` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 121 | `agreements_collective.rs` | 7123 | `a_payers_claim_counts_and_shows_what_the_receiver_hides` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 122 | `agreements_collective.rs` | 7181 | `the_next_line_counts_the_voices_a_mark_names` | retired | GONE |
| 123 | `agreements_collective.rs` | 7242 | `a_broken_collective_rolls_back` | retired | GONE |
| 124 | `agreements_collective.rs` | 7343 | `a_rollback_may_change_nothing_and_needs_every_voice_that_remains` | retired | GONE |
| 125 | `agreements_collective.rs` | 7408 | `no_rollback_once_every_voice_has_resigned` | retired | GONE |
| 126 | `agreements_collective.rs` | 7524 | `f187_5_the_broken_clone_is_never_the_rollbacks_clone` | retired | GONE |
| 127 | `agreements_collective.rs` | 7554 | `f187_6_a_departing_members_placed_signature_counts_at_the_rollback` | retired | GONE |
| 128 | `agreements_collective.rs` | 7594 | `f187_7_a_stretch_acknowledgement_places_no_signature_on_a_declaration` | retired | LANG |
| 129 | `agreements_collective.rs` | 7626 | `rb4_a_missing_or_unreadable_declaration_is_a_break_with_a_rollback` | retired | LANG |
| 130 | `agreements_collective.rs` | 7659 | `rb3_a_rollback_registers_a_declaration_of_absence` | retired | LANG |
| 131 | `agreements_collective.rs` | 7715 | `rb1_a_grant_is_quarantined_during_the_broken_stretch` | retired | POWER, GONE |
| 132 | `agreements_collective.rs` | 7791 | `rb2_bq2_bq3_what_a_broken_collective_keeps_is_judged_by_the_publication_named` | retired | LANG |
| 133 | `agreements_collective.rs` | 7865 | `rb6_a_broken_collective_cannot_close_before_the_rollback` | retired | GONE |
| 134 | `agreements_collective.rs` | 7927 | `a_payment_during_a_fork_pays_the_reference` | rewritten | FORK |
| 135 | `agreements_collective.rs` | 7961 | `published_resignations_and_declarations_naming_a_party` | retired | LANG |
| 136 | `agreements_collective.rs` | 7986 | `rb2_a_payment_to_the_collective_itself_during_the_stretch_is_owed_back` | retired | GONE |
| 137 | `agreements_collective.rs` | 8039 | `f189_1_an_old_resignation_cannot_take_a_returned_members_voice` | retired | GONE |
| 138 | `agreements_collective.rs` | 8168 | `f189_2_no_draft_or_strangers_act_makes_a_forked_deal_unreadable` | rewritten | FORK |
| 139 | `agreements_collective.rs` | 8201 | `f189_4_what_grows_on_the_discarded_branch` | rewritten | FORK |
| 140 | `agreements_collective.rs` | 8229 | `f189_5_a_settling_version_names_the_discarded_tip` | rewritten | FORK |
| 141 | `agreements_collective.rs` | 8252 | `f189_6_a_settling_version_cites_the_version_it_settles` | rewritten | FORK |
| 142 | `agreements_collective.rs` | 8278 | `f188_dq1_to_dq4_a_tangled_fork_stays_on_the_reference` | rewritten | FORK |
| 143 | `agreements_collective.rs` | 8332 | `f188_a_buyer_under_a_tangled_version_pays_the_reference` | rewritten | FORK |
| 144 | `agreements_collective.rs` | 8363 | `f188_dq5_the_parties_of_both_branches_sign_the_settlement` | rewritten | FORK |
| 145 | `agreements_collective.rs` | 8391 | `f189_3_a_payment_naming_a_version_the_seller_does_not_hold_raises_the_alarm` | rewritten | FORK |
| 146 | `agreements_collective.rs` | 8435 | `f189_7_no_closing_counts_while_broken_whatever_its_line` | retired | GONE |
| 147 | `agreements_collective.rs` | 8461 | `f189_7_money_owed_back_from_the_stretch_is_a_debt_before_closing` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 148 | `agreements_collective.rs` | 8508 | `f189_8_a_declaration_counts_only_if_public_or_addressed_to_the_member` | retired | LANG |
| 149 | `agreements_collective.rs` | 8539 | `bq1_after_a_rollback_a_grantees_act_counts_once_it_cites_the_rollback` | retired | E3 |
| 150 | `agreements_collective.rs` | 8584 | `bq4_a_contest_names_the_declaration_and_is_signed_by_the_party_named` | rewritten | CONTEST |
| 151 | `agreements_collective.rs` | 8616 | `f188_dq8_the_arbitrator_settles_a_fork_only_on_a_partys_request` | rewritten | RESOLVEPOWER, LANG |
| 152 | `agreements_collective.rs` | 8674 | `f188_dq6_one_numbering_across_a_deals_splits_shows_a_hidden_branch` | rewritten | FORK |
| 153 | `agreements_collective.rs` | 8722 | `f192_replaces_qf1_a_version_beyond_the_settled_tip` | rewritten | FORK |
| 154 | `agreements_collective.rs` | 8756 | `f190_qf3_a_tangled_deal_settles_cleanly` | rewritten | FORK |
| 155 | `agreements_collective.rs` | 8852 | `f190_qf3_the_parties_of_every_branch_sign` | rewritten | FORK |
| 156 | `agreements_collective.rs` | 8880 | `f190_qf2_the_reference_names_the_judge_of_forks` | rewritten | RESOLVEPOWER, LANG |
| 157 | `agreements_collective.rs` | 8976 | `f190_qf4_a_missing_or_repeated_number_breaks_the_plan` | rewritten | FORK |
| 158 | `agreements_collective.rs` | 9018 | `f190_qf5_money_owed_back_is_repaid_by_a_payment_naming_it` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 159 | `agreements_collective.rs` | 9080 | `f190_qf6_an_old_stepping_down_is_spent_once_the_member_holds_the_area_again` | retired | GONE |
| 160 | `agreements_collective.rs` | 9125 | `f184_a_delivery_record_counts_only_when_the_payers_claim_acknowledges_it` | retired | WORLD |
| 161 | `agreements_collective.rs` | 9233 | `review_f190_1_a_party_left_alone_on_a_dropped_branch_reopens_nothing` | rewritten | FORK |
| 162 | `agreements_collective.rs` | 9284 | `review_f190_2_the_judge_speaks_once_and_no_plain_version_decides` | retired | LANG |
| 163 | `agreements_collective.rs` | 9322 | `review_f190_5_the_payer_the_service_names_acknowledges_nothing` | retired | E3 |
| 164 | `agreements_collective.rs` | 9411 | `review_f190_6_an_old_stepping_down_never_registered_is_spent` | retired | GONE |
| 165 | `agreements_collective.rs` | 9446 | `review_f190_7_a_complete_version_naming_a_tip_nobody_holds_is_a_plain_version` | rewritten | FORK |
| 166 | `agreements_collective.rs` | 9467 | `review_f190_5b_a_delivery_record_counts_on_a_purchase_naming_the_tag_of_the_publication_that_sells_it` | retired | WORLD |
| 167 | `agreements_collective.rs` | 9552 | `review_f190_held_the_judge_cannot_overturn_the_parties_clean_settlement` | retired | LANG |
| 168 | `agreements_collective.rs` | 9627 | `f192_a_late_version_on_a_dropped_branch_reopens_nothing` | rewritten | FORK |
| 169 | `agreements_collective.rs` | 9672 | `f192_a_version_held_back_and_published_late_reopens_nothing` | retired | NOVERS |
| 170 | `agreements_collective.rs` | 9691 | `f192_a_settlement_that_saw_a_newer_tip_and_named_an_older_settles_nothing` | rewritten | FORK |
| 171 | `agreements_collective.rs` | 9718 | `f192_a_party_alone_on_a_dropped_branch_reopens_nothing` | rewritten | FORK |
| 172 | `agreements_collective.rs` | 9751 | `f192_the_judge_speaks_once` | retired | LANG |
| 173 | `agreements_collective.rs` | 9773 | `f192_rival_settling_versions_of_the_parties_and_a_third` | rewritten | FORK |
| 174 | `agreements_collective.rs` | 9800 | `f196_a_settlement_naming_a_version_nobody_holds_is_a_plain_version` | rewritten | FORK |
| 175 | `agreements_collective.rs` | 9815 | `f196_once_held_the_settlement_counts` | rewritten | FORK |
| 176 | `agreements_collective.rs` | 9837 | `qg4_the_judge_of_forks_follows_the_chain_of_judgment` | rewritten | RESOLVEPOWER, LANG |
| 177 | `agreements_collective.rs` | 9991 | `f193_only_the_payer_the_payment_commits_to_acknowledges_a_delivery` | retired | WORLD |
| 178 | `agreements_collective.rs` | 10016 | `qg3_any_act_offered_as_evidence_needs_the_payers_acknowledgement` | retired | WORLD |
| 179 | `agreements_collective.rs` | 10034 | `f194_no_service_is_paid_on_its_own_record_alone` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 180 | `agreements_collective.rs` | 10048 | `f195_a_resignation_never_registered_is_spent_by_coming_back` | retired | GONE |
| 181 | `agreements_collective.rs` | 10155 | `qg2_money_owed_back_follows_the_debt_rule` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 182 | `agreements_collective.rs` | 10183 | `f255_the_vault_limit_protects_a_refund_to_the_refund_rail` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 183 | `agreements_collective.rs` | 10215 | `qg2_the_pointer_the_payers_own_acts_hold` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 184 | `agreements_collective.rs` | 10240 | `a_refund_to_a_fresh_identity_is_repaid_at_the_refund_rail_its_claim_names` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 185 | `agreements_collective.rs` | 10308 | `a_gift_owes_nothing_back_and_does_not_block_a_closing` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 186 | `agreements_collective.rs` | 10324 | `f197_a_notice_with_a_deadline_then_the_collective_may_close` | retired | GONE |
| 187 | `agreements_collective.rs` | 10398 | `review_fdb_1_today_a_hidden_sibling_revealed_after_a_settlement_reopens_nothing` | rewritten | FORK |
| 188 | `agreements_collective.rs` | 10424 | `review_fdb_2_today_a_hidden_child_and_a_hidden_sibling_lose_alike` | rewritten | FORK |
| 189 | `agreements_collective.rs` | 10451 | `review_fdb_3_before_any_settlement_a_hidden_sibling_already_sends_the_deal_to_its_reference` | rewritten | FORK |
| 190 | `agreements_collective.rs` | 10487 | `review_fdb_4_today_a_second_settlement_from_the_reference_naming_the_first_changes_nothing` | rewritten | FORK |
| 191 | `agreements_collective.rs` | 10518 | `f207_a_resignation_names_the_drafts_it_leaves_behind` | retired | GONE |
| 192 | `agreements_collective.rs` | 10554 | `f207_a_stepping_down_names_the_drafts_it_leaves_behind` | retired | GONE |
| 193 | `agreements_collective.rs` | 10594 | `review_2_6_a_settlement_request_counts_only_where_it_reaches_the_judge` | rewritten | RESOLVEPOWER, LANG |
| 194 | `agreements_collective.rs` | 10690 | `review_2_1_to_2_3_every_party_signs_a_publication` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 195 | `agreements_collective.rs` | 10724 | `of4_a_publications_chain_of_versions` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 196 | `agreements_collective.rs` | 10748 | `f215_a_lone_sellers_publication_is_the_agreement_with_the_buyer` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 197 | `agreements_collective.rs` | 10772 | `t1_a_purchase_under_either_agreement_holding_a_stake_in_the_work` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 198 | `agreements_collective.rs` | 10851 | `review_7_2_a_role_share_is_named_by_its_role` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 199 | `agreements_collective.rs` | 10894 | `f214_a_skipped_fee_is_the_services_open_obligation` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 200 | `agreements_collective.rs` | 10924 | `review_2_7_a_measurer_never_weighs_its_own_share` | retired | WORLD |
| 201 | `agreements_collective.rs` | 10969 | `f210_one_record_is_spent_for_its_payers_other_claims` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 202 | `agreements_collective.rs` | 11001 | `f219_a_refund_past_its_terms_is_ended` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 203 | `agreements_collective.rs` | 11051 | `f218_the_default_holder_is_the_creator_who_opened_the_claim` | retired | ENVELOPE |
| 204 | `agreements_collective.rs` | 11101 | `f217_a_stakes_sale_takes_effect_on_the_sellers_own_line` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 205 | `agreements_collective.rs` | 11155 | `f216_a_publication_carries_two_agreements` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 206 | `agreements_collective.rs` | 11229 | `draft_11_f254_an_agreement_is_named_by_its_line_and_carries_what_it_signed` | rewritten | PARTY, ONELEVEL |
| 207 | `agreements_collective.rs` | 11274 | `draft_11_f254_no_loops` | rewritten | PARTY, ONELEVEL |
| 208 | `agreements_collective.rs` | 11330 | `f254_a_draft_of_the_song_naming_the_album_does_not_undo_the_album` | rewritten | PARTY, ONELEVEL |
| 209 | `agreements_collective.rs` | 11346 | `f254_a_loop_every_party_signed_is_still_refused` | rewritten | PARTY, ONELEVEL |
| 210 | `agreements_collective.rs` | 11368 | `f254_a_clone_its_drafters_alone_signed_gives_no_consent` | rewritten | PARTY, ONELEVEL |
| 211 | `agreements_collective.rs` | 11392 | `f254_a_loop_through_a_clone_after_an_absence_is_refused` | rewritten | PARTY, ONELEVEL |
| 212 | `agreements_collective.rs` | 11434 | `draft_11_f254_nesting_is_bounded_at_8` | rewritten | PARTY, ONELEVEL |
| 213 | `agreements_collective.rs` | 11459 | `draft_11_f254_a_manifest_neither_claims_its_parts_nor_is_reached_by_them` | rewritten | PARTY, ONELEVEL |
| 214 | `agreements_collective.rs` | 11479 | `of24_of23_a_request_reaches_its_judge_and_presence_is_shown` | rewritten | RESOLVEPOWER, LANG |
| 215 | `agreements_collective.rs` | 11519 | `f206_a_a_judge_that_contradicts_itself_has_spoken_for_nothing` | retired | LANG |
| 216 | `agreements_collective.rs` | 11555 | `f206_b_the_parties_settlement_beats_a_judges_neither_holding_the_other` | retired | LANG |
| 217 | `agreements_collective.rs` | 11605 | `f246_the_chain_runs_per_question_a_judge_whose_stage_passed_is_void_on_it` | retired | LANG |
| 218 | `agreements_collective.rs` | 11637 | `f246_only_the_active_link_settles_on_any_request_on_the_question` | retired | LANG |
| 219 | `agreements_collective.rs` | 11669 | `f246_ql2_the_later_links_settlement_stands` | retired | LANG |
| 220 | `agreements_collective.rs` | 11692 | `f246_a_settlement_outside_its_links_active_window_counts_for_nothing` | retired | LANG |
| 221 | `agreements_collective.rs` | 11745 | `f223_from_the_services_first_split_citing_the_transfer_the_buyer_is_owed` | retired | E3 |
| 222 | `agreements_collective.rs` | 11804 | `f224_a_stake_sold_twice_is_settled_on_the_sellers_own_line` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 223 | `agreements_collective.rs` | 11857 | `f224_a_buyers_client_pays_only_once_the_transfer_is_placed_and_fits` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 224 | `agreements_collective.rs` | 11908 | `f235_an_owner_that_is_an_ownership_agreement_is_paid_through_it` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 225 | `agreements_collective.rs` | 11936 | `f235_three_layers_a_pool_a_publication_and_a_work` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 226 | `agreements_collective.rs` | 11960 | `f244_a_lone_owners_agreement_is_paid_at_its_owner` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 227 | `agreements_collective.rs` | 11984 | `f221_a_client_never_signs_two_successors_of_one_version_silently` | retired | GONE |
| 228 | `agreements_collective.rs` | 12019 | `f222_a_newcomers_client_looks_for_another_successor_and_warns` | retired | GONE |
| 229 | `agreements_collective.rs` | 12128 | `f270_f274_a_departed_holder_signs_a_split_agreement_version_that_pays_it_less` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 230 | `agreements_collective.rs` | 12178 | `f279_a_declaration_passes_the_stake_to_the_successor` | retired | LANG |
| 231 | `agreements_collective.rs` | 12224 | `f279_with_no_successor_outcome_1_shares_the_stake_out` | retired | GONE |
| 232 | `agreements_collective.rs` | 12274 | `f279_a_threshold_authority_moves_the_stake_at_the_line` | retired | LANG |
| 233 | `agreements_collective.rs` | 12341 | `f284_a_deal_on_a_vow_names_its_signer_as_the_stakes_holder` | retired | GONE |
| 234 | `agreements_collective.rs` | 12377 | `f285_a_publication_selling_a_vow_counts_under_its_ownership_agreement` | retired | GONE |
| 235 | `agreements_collective.rs` | 12401 | `f285_a_publication_selling_anothers_vow_with_no_ownership_agreement_is_its_drafters` | retired | GONE |
| 236 | `agreements_collective.rs` | 12418 | `f284_in_a_collective_the_vows_signer_holds_its_stake` | retired | GONE |
| 237 | `agreements_collective.rs` | 12464 | `a_hole_in_the_history_voids_nothing_3_7aa` | retired | E3 |
| 238 | `agreements_collective.rs` | 12508 | `what_the_line_placed_stays_placed_3_7z` | rewritten | PREV |
| 239 | `agreements_collective.rs` | 12565 | `an_endings_finality_rests_on_chain_keys_and_the_collectives_chain_3_9ae` | retired | GONE |
| 240 | `agreements_collective.rs` | 12598 | `a_version_relied_on_stays_complete_1_9g` | rewritten | RELIED |
| 241 | `agreements_collective.rs` | 12641 | `a_sold_stake_is_asked_through_the_version_1_9h` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 242 | `agreements_collective.rs` | 12701 | `f436_10_a_party_left_out_needs_the_mark_unless_its_place_already_ended` | retired | NOVERS |
| 243 | `agreements_collective.rs` | 12854 | `a_holders_rule_3_7aj` | retired | GONE |
| 244 | `agreements_collective.rs` | 12910 | `a_disowned_vote_stays_placed_3_7ab` | retired | GONE |
| 245 | `agreements_collective.rs` | 12933 | `who_holds_what_at_the_vote_3_7ad` | retired | GONE |
| 246 | `agreements_collective.rs` | 12970 | `an_ending_is_counted_by_share_at_its_line_f330` | retired | GONE |
| 247 | `agreements_collective.rs` | 13023 | `an_owner_who_is_no_member_signs_an_ending_by_chain_signature_f331` | retired | GONE |
| 248 | `agreements_collective.rs` | 13065 | `a_fork_is_counted_by_share_at_its_line_f330` | rewritten | FORK |
| 249 | `agreements_collective.rs` | 13107 | `counting_by_share_3_7ah` | retired | GONE |
| 250 | `agreements_collective.rs` | 13149 | `a_sale_of_works_is_an_owners_matter_3_9ah` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 251 | `agreements_collective.rs` | 13200 | `a_forks_founding_plans_3_9ag` | rewritten | FORK |
| 252 | `agreements_collective.rs` | 13334 | `an_issuance_3_7ac` | retired | GONE |
| 253 | `agreements_collective.rs` | 13488 | `proxies_3_7ak` | retired | GONE |
| 254 | `agreements_collective.rs` | 13569 | `the_collectives_own_reserve_3_7ai` | retired | GONE |
| 255 | `agreements_collective.rs` | 13647 | `a_departed_holder_vanishes_3_7ag` | retired | GONE |
| 256 | `agreements_collective.rs` | 13760 | `owners_see_the_money_3_7af` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 257 | `agreements_collective.rs` | 13829 | `a_successor_with_no_plan_3_8c` | retired | GONE |
| 258 | `agreements_collective.rs` | 13863 | `owners_choose_the_operators_3_7ae` | retired | GONE |
| 259 | `agreements_collective.rs` | 14148 | `owners_verdicts_do_not_depend_on_order` | retired | GONE |
| 260 | `agreements_collective.rs` | 14217 | `a_collectives_text_names_its_own_decision_f334` | retired | GONE |
| 261 | `agreements_collective.rs` | 14291 | `a_post_under_a_grant_names_its_grant_f343` | retired | POWER, GONE |
| 262 | `agreements_collective.rs` | 14356 | `a_grants_limits_take_a_clients_verdict_f345` | retired | POWER, GONE |
| 263 | `agreements_collective.rs` | 14387 | `a_persons_lane_signs_its_receipts_and_claims_f350` | retired | POWER, GONE |
| 264 | `agreements_collective.rs` | 14568 | `members_act_with_their_own_keys` | retired | GONE |
| 265 | `agreements_collective.rs` | 14620 | `a_collectives_pointer_signed_by_its_money_area_f358` | retired | GONE |
| 266 | `agreements_collective.rs` | 14661 | `a_lanes_limits_ask_a_second_key_above_them` | retired | POWER, GONE |
| 267 | `agreements_collective.rs` | 14726 | `a_keepers_sequence_is_read_from_its_records` | retired | KEEPORDER |
| 268 | `agreements_collective.rs` | 14768 | `a_deals_keeper_keeps_a_disowned_act_disputed` | rewritten | KEEPWHERE |
| 269 | `agreements_collective.rs` | 14802 | `a_deadline_met_missed_or_undetermined_rule_33` | rewritten | CLOCK |
| 270 | `agreements_collective.rs` | 14856 | `an_act_a_revocation_misses_is_void_or_disputed_rule_76` | retired | POWER, GONE |
| 271 | `agreements_collective.rs` | 14904 | `a_member_keys_text_names_its_version_text_rule_14` | retired | POWER, GONE |
| 272 | `agreements_collective.rs` | 14926 | `a_member_key_signs_every_money_act_of_its_area_money_rule_7` | retired | POWER, GONE |
| 273 | `agreements_collective.rs` | 14951 | `several_keepers_each_against_its_own_record_of_the_rotation_rule_38` | retired | KEEPORDER |
| 274 | `agreements_collective.rs` | 14980 | `a_keepers_later_rotation_never_undoes_what_its_records_placed_rule_42` | retired | KEEPORDER |
| 275 | `agreements_collective.rs` | 15000 | `a_receipt_belongs_to_a_deal_through_what_it_fulfils` | retired | E3 |
| 276 | `agreements_collective.rs` | 15038 | `s7g_an_over_sale_turns_no_payout_receipt_into_a_debt` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 277 | `agreements_collective.rs` | 15064 | `s7g_a_split_follows_the_stakes_transfers` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 278 | `agreements_collective.rs` | 15094 | `s7g_a_split_that_does_not_sum_matches_no_receipt` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 279 | `agreements_collective.rs` | 15117 | `s7j_a_referral_through_a_route_is_the_first_payers` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 280 | `agreements_collective.rs` | 15169 | `s7n_a_publication_needs_the_rule_for_agreements_besides_the_area` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 281 | `agreements_collective.rs` | 15209 | `s7n_a_removal_leaves_the_parameters_to_the_model` | retired | GONE |
| 282 | `agreements_collective.rs` | 15230 | `s7n_an_overreaching_answer_is_set_aside` | waiting for Money draft 15 | CTRL |
| 283 | `agreements_collective.rs` | 15371 | `the_five_acts` | retired | GONE |
| 284 | `agreements_collective.rs` | 15541 | `the_five_acts` | retired | GONE |
| 285 | `agreements_collective.rs` | 15570 | `s7n3_the_query_answer_lists_powers_by_share` | waiting for Money draft 15 | CTRL |
| 286 | `agreements_draft_10.rs` | 51 | `step_5_3_a_negotiation_record_is_proven_complete_by_agreements_messages` | retired | LANG |
| 287 | `agreements_draft_10.rs` | 115 | `negotiation_message_shapes` | retired | LANG |
| 288 | `agreements_draft_10.rs` | 165 | `step_2_4e_a_split_services_receipt_evidences_a_rail_module_the_owners_published` | retired | WORLD |
| 289 | `agreements_draft_10.rs` | 211 | `rule_32_a_refund_is_owed_to_the_payer_named_or_to_nobody_for_a_gift` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 290 | `agreements_draft_14.rs` | 33 | `an_agreements_act_outside_its_format_is_invalid_a6` | rewritten | E4 |
| 291 | `agreements_draft_14.rs` | 76 | `the_owners_acts_have_their_formats` | retired | GONE |
| 292 | `agreements_invariants.rs` | 2073 | `collective_promises_hold` | retired | GONE |
| 293 | `agreements_invariants.rs` | 2094 | `leftovers_ignore_the_order_of_holders` | retired | GONE |
| 294 | `agreements_invariants.rs` | 2161 | `collective_verdicts_do_not_depend_on_order` | retired | GONE |
| 295 | `agreements_invariants.rs` | 3070 | `deal_promises_hold` | rewritten | COMPLETE |
| 296 | `agreements_invariants.rs` | 3086 | `deal_verdicts_do_not_depend_on_order` | rewritten | FORK |
| 297 | `agreements_invariants.rs` | 3208 | `collective_stakes_move_only_with_their_holders` | retired | GONE |
| 298 | `agreements_invariants.rs` | 3241 | `ic1_a_debt_citing_nothing_binds_no_one` | retired | E3 |
| 299 | `agreements_invariants.rs` | 3262 | `ic2_only_the_creditors_receipt_pays_a_debt` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 300 | `agreements_invariants.rs` | 3279 | `ic3_a_revoked_act_stays_void_inside_a_forks_history` | rewritten | FORK |
| 301 | `agreements_invariants.rs` | 3315 | `ic4_one_payment_one_verdict_after_the_owners_ended` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 302 | `agreements_invariants.rs` | 3337 | `ic5_no_successor_owes_a_debt_outside_the_forks_history` | rewritten | FORK |
| 303 | `agreements_invariants.rs` | 3355 | `ic10_a_fork_hands_out_only_debts_that_bind` | rewritten | FORK |
| 304 | `agreements_invariants.rs` | 3380 | `ic6_explanations_do_not_depend_on_arrival_order` | rewritten | ENDING, DISSOLVE |
| 305 | `agreements_invariants.rs` | 3393 | `ic7_sums_that_overflow_never_pass` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 306 | `agreements_invariants.rs` | 3419 | `f266_turns_run_across_a_deals_versions` | retired | NOVERS |
| 307 | `agreements_invariants.rs` | 3442 | `f266_a_split_under_a_version_that_stopped_counting_stays_in_the_chain` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 308 | `agreements_invariants.rs` | 3465 | `ic8_a_record_after_the_ending_registers_nothing` | retired | GONE |
| 309 | `agreements_invariants.rs` | 3486 | `ic9_a_departure_racing_a_citation_takes_no_voice` | retired | E3 |
| 310 | `agreements_invariants.rs` | 3525 | `it1_a_complete_ending_is_final` | rewritten | ENDING, DISSOLVE |
| 311 | `agreements_invariants.rs` | 3572 | `u1_a_signers_chain_orders_two_endings` | rewritten | ENDING, DISSOLVE |
| 312 | `agreements_invariants.rs` | 3610 | `u2_a_third_ending_naming_both_settles_a_tie` | rewritten | FORK |
| 313 | `agreements_invariants.rs` | 3643 | `u4_an_old_proposal_finished_late_counts_for_nothing` | retired | GONE |
| 314 | `agreements_invariants.rs` | 3680 | `u4b_a_drafter_names_the_endings_they_signed` | rewritten | ENDING, DISSOLVE |
| 315 | `agreements_invariants.rs` | 3723 | `it2_a_cited_act_is_adopted` | retired | GONE |
| 316 | `agreements_invariants.rs` | 3754 | `it2b_a_stale_line_is_a_stated_cost` | rewritten | PREV |
| 317 | `agreements_invariants.rs` | 3788 | `it3_the_payments_claim_decides` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 318 | `agreements_invariants.rs` | 3827 | `of1_a_record_naming_an_agreement_not_in_force_registers_nothing` | retired | GONE |
| 319 | `agreements_invariants.rs` | 3892 | `of2_a_fork_leaves_out_a_debt_a_revocation_voided` | rewritten | FORK |
| 320 | `agreements_invariants.rs` | 3938 | `of3_a_departure_racing_a_debt_freezes_the_lane_for_it` | retired | POWER, GONE |
| 321 | `agreements_invariants.rs` | 3986 | `of4_a_departure_before_the_citation_is_not_set_aside` | retired | E3 |
| 322 | `agreements_invariants.rs` | 4042 | `of5_a_grant_racing_the_line_that_empties_its_area_never_counts` | retired | POWER, GONE |
| 323 | `agreements_invariants.rs` | 4093 | `of6_a_pointer_left_outside_a_fork_counts_for_payments_already_made` | rewritten | FORK |
| 324 | `agreements_invariants.rs` | 4113 | `of7_a_departure_after_a_fork_never_changes_whether_it_took_effect` | rewritten | FORK |
| 325 | `agreements_invariants.rs` | 4136 | `of6b_a_pointer_whose_taking_on_a_fork_left_out_counts_for_payments_already_made` | rewritten | FORK |
| 326 | `chain.rs` | 510 | `only_identity_money_and_agreements_acts_acknowledge_f110` | rewritten | E3 |
| 327 | `chain.rs` | 559 | `a_witness_act_names_what_it_witnesses` | rewritten | E3 |
| 328 | `chain.rs` | 613 | `a_text_or_envelopes_act_carrying_acks_is_invalid_without_the_money_and_agreements_hashes` | rewritten | E3 |
| 329 | `development_draft_10.rs` | 51 | `each_kind_carries_its_required_fields_8_8_8_10` | not Agreements | — |
| 330 | `development_draft_10.rs` | 88 | `content_not_in_the_format_is_no_specification_8_3` | not Agreements | — |
| 331 | `development_draft_10.rs` | 138 | `two_publications_of_one_text_differing_in_optional_fields_are_two_specifications_8_8` | not Agreements | — |
| 332 | `development_draft_10.rs` | 187 | `the_six_mir_hashes_follow_from_their_texts_8_1` | not Agreements | — |
| 333 | `development_draft_10.rs` | 206 | `a_payment_cmip_is_told_by_its_own_field_2` | not Agreements | — |
| 334 | `drafts_after_step_15.rs` | 157 | `text_strictness_needs_the_text_hash` | rewritten | E3 |
| 335 | `drafts_after_step_15.rs` | 228 | `prev_absent_or_with_two_entries_is_invalid_act_by_act_5_5d` | rewritten | E3 |
| 336 | `drafts_after_step_15.rs` | 309 | `invalid_beats_unknown_t3` | rewritten | E3 |
| 337 | `drafts_after_step_15.rs` | 415 | `a_kept_act_whose_line_is_not_held_is_unknown_5_5c` | rewritten | E3 |
| 338 | `drafts_after_step_15.rs` | 449 | `a_scoped_act_whose_binding_is_not_held_is_unknown_5_5c` | rewritten | E3 |
| 339 | `keyless_collective.rs` | 100 | `a_collectives_genesis_declares_no_signing_key_and_it_signs_no_everyday_act` | retired | GONE |
| 340 | `keyless_collective.rs` | 116 | `a_members_act_naming_the_collective_counts_under_its_layers_rule` | retired | GONE |
| 341 | `keyless_collective.rs` | 141 | `a_strangers_act_naming_the_collective_is_nobodys` | retired | GONE |
| 342 | `keyless_collective.rs` | 179 | `any_member_draws_the_record_and_a_membership_clone_comes_into_force_by_record` | retired | GONE |
| 343 | `keyless_collective.rs` | 242 | `a_collectives_grant_carries_no_key_and_its_grantee_acts_with_its_own` | retired | GONE |
| 344 | `keyless_collective.rs` | 271 | `a_collectives_homeless_rotation_is_its_own_escape_endorsement` | retired | GONE |
| 345 | `keyless_collective.rs` | 304 | `a_grant_in_an_area_counts_once_the_areas_rule_is_met_its_drafter_signing_by_drafting` | retired | GONE |
| 346 | `money_f145.rs` | 284 | `the_payees_pointer_is_found_through_its_own_acts_only` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 347 | `money_f145.rs` | 322 | `an_iou_counts_only_to_the_vault_until_the_creditor_acknowledges_it` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 348 | `money_f145.rs` | 371 | `an_offer_is_the_payees_own_act_only_when_the_payee_signed_it` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 349 | `money_f145.rs` | 435 | `a_payee_accepting_anothers_offer_is_paid_by_what_its_acceptance_holds` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 350 | `money_f145.rs` | 460 | `the_payers_claim_decides_the_purpose_where_the_rail_binds_none` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 351 | `money_price_tag.rs` | 44 | `a_tag_under_a_publication_is_agreements_to_judge` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 352 | `money_price_tag.rs` | 123 | `a_money_only_wallet_refuses_to_tip_a_bake_naming_a_collective` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 353 | `private_links.rs` | 141 | `a_found_private_link_binds_nothing_on_the_fetch_alone` | rewritten | E3 |
| 354 | `private_links.rs` | 260 | `a_private_link_signed_by_a_scoped_key_is_invalid` | rewritten | E3 |
| 355 | `purchase_contest.rs` | 125 | `the_buyer_contests_the_purchase` | rewritten; waiting for Money draft 15 | CONTEST, SETTLE |
| 356 | `purchase_contest.rs` | 145 | `signed_by_anyone_else_it_shows_nothing` | rewritten; waiting for Money draft 15 | CONTEST, SETTLE |
| 357 | `purchase_contest.rs` | 157 | `a_free_purchase_is_contested_by_its_signature_act` | rewritten; waiting for Money draft 15 | CONTEST, SETTLE |
| 358 | `purchase_contest.rs` | 173 | `no_purchase_no_contest` | rewritten; waiting for Money draft 15 | CONTEST, SETTLE |
| 359 | `purchase_contest.rs` | 187 | `a_vows_sale_keeps_its_own_form` | rewritten; waiting for Money draft 15 | CONTEST, SETTLE |
| 360 | `read_publication.rs` | 38 | `a_payload_read_before_signing_is_the_publication_the_signed_act_carries` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 361 | `read_publication.rs` | 51 | `a_payload_outside_the_format_is_refused_before_signing` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 362 | `review_announcements.rs` | 230 | `a_vow_is_sold_without_count_each_sale_with_its_own_state` | retired | GONE |
| 363 | `review_announcements.rs` | 261 | `voiding_a_vow_voids_its_signers_acts_never_the_name_others_wrote_down` | retired | GONE |
| 364 | `review_announcements.rs` | 303 | `what_a_vow_became_is_the_cmips_and_the_core_reads_only_its_chain` | retired | GONE |
| 365 | `review_announcements.rs` | 355 | `an_offer_naming_a_vow_under_a_second_agreement_is_shown_outside_the_first` | retired | GONE |
| 366 | `review_live_work.rs` | 138 | `today_a_work_claim_binds_any_hash_before_any_content_exists` | retired | ENVELOPE |
| 367 | `review_live_work.rs` | 178 | `an_offer_naming_a_streams_vow_is_judged_apart_from_any_claim_on_its_name` | retired | ENVELOPE |
| 368 | `review_live_work.rs` | 231 | `a_payment_to_a_bare_bake_is_its_uploaders_and_a_publication_outside_the_claim_is_shown` | retired | ENVELOPE |
| 369 | `review_live_work.rs` | 266 | `today_a_publication_under_any_name_is_sold_under_the_agreement_claiming_that_name` | retired | ENVELOPE |
| 370 | `review_live_work.rs` | 315 | `today_the_recording_and_the_live_name_are_two_works_with_no_tie_the_core_reads` | retired | ENVELOPE |
| 371 | `vectors.rs` | 262 | `verdict_vectors` | rewritten | ENCCODE |
| 372 | `vows.rs` | 209 | `a_sale_is_pending_then_confirmed_by_what_the_buyer_acknowledges` | retired | GONE |
| 373 | `vows.rs` | 243 | `only_the_buyer_confirms_or_contests_and_a_contest_prevails` | retired | GONE |
| 374 | `vows.rs` | 274 | `a_free_offer_is_signed_onto_by_a_signature_act` | retired | GONE |
| 375 | `vows.rs` | 301 | `a_payment_nobody_signed_onto_carries_no_state` | retired | GONE |
| 376 | `vows.rs` | 322 | `an_offer_naming_a_vow_carries_its_words_and_names_a_vow` | retired | GONE |
| 377 | `vows.rs` | 369 | `draft_11_f253_a_contest_names_the_sale_not_the_vow` | retired | GONE |
| 378 | `vows.rs` | 396 | `draft_11_q3_the_promise_not_kept_is_optional` | retired | GONE |
| 379 | `vows.rs` | 424 | `draft_11_f253_a_confirmation_names_the_sale` | retired | GONE |
| 380 | `vows.rs` | 447 | `draft_11_q2_a_vows_reference_to_another_vow_confirms_nothing` | retired | GONE |
| 381 | `vows.rs` | 505 | `draft_11_f261_a_proven_offer_is_judged_by_its_cmips_checker` | retired | GONE |
| 382 | `vows.rs` | 532 | `f268_only_a_cmip_declaring_it_checks_proofs_of_delivery` | retired | GONE |
| 383 | `vows.rs` | 553 | `f268_the_specification_field_marks_a_proof_checker` | retired | GONE |
| 384 | `vows.rs` | 577 | `draft_11_f264_a_key_delivered_under_a_vow_is_evidence_not_a_state` | retired | GONE |
| 385 | `agreements_invariants.rs (via verifier2/export/export.rs)` | — | `verifier2_export::verifier2_export *(ignored)*` | retired | GONE |

Totals of this appendix, by mark (counted): not Agreements: 5; retired: 215; retired; waiting for Money draft 15: 36; rewritten: 92; rewritten; waiting for Money draft 15: 5; waiting for Money draft 15: 32; in all 385.

## Appendix 2. Every Agreements vector case in `core/vectors/verdicts.json`, one line each

*Counted from the JSON (`cases.agreements`, in file order, numbered from 1). The question's mark is section 3.4's; the case's own mark is* ***inferred*** *from its name, question and rule label, and differs from the question's where the case's subject does.*

| # | Question | Case | Rule label in the vector | Question's mark | Case's mark (inferred) |
|---|---|---|---|---|---|
| 1 | agreement exists | a deal one party has not signed: does not exist | Agreements rule 1 | rewritten | rewritten (COMPLETE) |
| 2 | agreement exists | a deal every party signed: exists | Agreements rule 1 | rewritten | rewritten (COMPLETE) |
| 3 | deal fork | two complete versions of one version: a fork, the version before it the reference | Agreements rule 47 | rewritten | rewritten (FORK) |
| 4 | consent counts | a collective's act its layer's rule needs two members for, signed by one: does not count | Agreements rules 60 and 65 | retired | retired (GONE) |
| 5 | consent counts | the same signed by both members it names: counts | Agreements rules 60 and 65 | retired | retired (GONE) |
| 6 | backing | an act of a grant key within its reach, the grant accepted: backed | Agreements rules 73 and 80 | retired | retired (POWER, GONE) |
| 7 | backing | an act the revocation's history holds: binds | Agreements rule 76 | retired | retired (E3) |
| 8 | backing | an act the revocation misses, nobody else acknowledging it: void | Agreements rule 76 | retired | retired (E3) |
| 9 | backing | an act the revocation misses, another identity acknowledging it: disputed | Agreements rule 76 | retired | retired (E3) |
| 10 | backing | an act the revocation misses, only its grantee acknowledging it: void | Agreements rule 76 | retired | retired (E3) |
| 11 | backing | an act the revocation misses, recorded by a keeper of a deal it belongs to before the revocation: disputed | Agreements rule 76 | retired | rewritten (KEEPWHERE) |
| 12 | status after keepers | a deal's keeper recorded the act before the rotation: disputed | Agreements rule 41; Identity rule 34 | retired | retired (KEEPORDER) |
| 13 | status after keepers | the deal's keeper recorded the act only after the rotation: void | Agreements rule 41; Identity rule 34 | retired | retired (KEEPORDER) |
| 14 | status after keepers | a keeper's record of an act belonging to its deal at depth two, before the rotation: disputed | Agreements, "Belongs to" (no fixed depth); rules 41 and 42; Identity rule 34 | retired | retired (KEEPORDER) |
| 15 | status after keepers | the same at a verifier not holding the obligation: unknown | Agreements, "Belongs to": unknown beyond an act not held; Identity, "A verifier that cannot tell answers unknown" | retired | retired (KEEPORDER) |
| 16 | status after keepers | a party's contest naming an obligation of the deal in objects, recorded by the deal's keeper before the rotation: disputed | Agreements, "Belongs to" (each objects entry one step, whatever the act named is); rules 41, 42 and 54; Identity rule 34 | retired | rewritten (CONTEST) |
| 17 | status after keepers | an act naming the founding, its history holding a clone in force: the clone's keeper recorded it before the rotation: disputed | Agreements, "Belongs to": its keepers are those of the version in force for the act; rules 41 and 42 | retired | retired (KEEPORDER) |
| 18 | status after keepers | the same recorded only by the founding's keeper, whom the clone replaced: void | Agreements, "Belongs to": its keepers are those of the version in force for the act; rules 41 and 42 | retired | rewritten (KEEPWHERE) |
| 19 | consent counts | a collective's act of the payment cMIP an operational clone names, after the record putting that clone in force: counts | Agreements, record (type 17): an operational clone recorded is in force at once; rules 60 and 65 | retired | retired (GONE) |
| 20 | consent counts | the same kind of act signed before the record: does not count | Agreements, record (type 17); rule 60 | retired | retired (GONE) |
| 21 | consent counts | a record naming the signatures that meet its clone's mark: the clone in force, a collective's act of the cMIP it names counts | Agreements, record (type 17); rule 65 | retired | retired (GONE) |
| 22 | consent counts | a record naming valid signatures short of its clone's mark: the clone not in force | Agreements, record (type 17): the clone complete at the record only if the signatures it names meet its mark; rule 65 | retired | retired (GONE) |
| 23 | consent counts | a record naming a clone whose parent is not the agreement in force for it: the clone not in force | Agreements, record (type 17): the clone's parent is the agreement in force for the record | retired | retired (GONE) |
| 24 | closing | a collective's closing signed by every member with a chain signature: complete | Agreements rule 91; Identity, chain signatures | retired | retired (GONE) |
| 25 | closing | the same, one member's chain signature not held: not complete | Agreements rule 91 | retired | retired (GONE) |
| 26 | consent counts | an act of the collective after its closing: it does not count | Agreements rules 60 and 91 | retired | retired (GONE) |
| 27 | closing | a refund owed on a payment to a collective that its closing's line does not place: it does not block the closing | Agreements, "Closing (type 20)": the collective owes nothing, a refund owed on a payment to it among its debts | retired | retired (GONE) |
| 28 | consent counts | an act of the collective before its closing: it still counts | Agreements rules 60 and 91 | retired | retired (GONE) |
| 29 | closing | a collective's closing signed by every remaining member after a registered resignation: complete | Agreements rule 91; "Closing"; Resignation, registered by a record | retired | retired (GONE) |
| 30 | closing | a collective's closing under a constitutional rule counted by shares, signed by a member holding more than the share: complete | Agreements rules 65 and 91; "Closing" | retired | retired (GONE) |
| 31 | fork | a collective's fork into two sides, each successor founded first, signed by every member with a chain signature: complete | Agreements rule 91; Identity, chain signatures | retired | retired (GONE) |
| 32 | fork | the same, one member's chain signature not held: not complete | Agreements rule 91 | retired | retired (GONE) |
| 33 | consent counts | an act of the original after its fork: it does not count | Agreements rules 60 and 91 | retired | rewritten (FORK) |
| 34 | consent counts | an act of the original before its fork: it still counts | Agreements rules 60 and 91 | retired | rewritten (FORK) |
| 35 | agreement exists | a deal one of whose parties is an agreement, signed by the other party and by every party of that agreement: exists | Agreements rule 1; an agreement as a party, named by its line | rewritten | rewritten (COMPLETE) |
| 36 | agreement exists | the same without one party of the inner agreement signing it: does not exist | Agreements rule 1 | rewritten | rewritten (COMPLETE) |
| 37 | agreement exists | a deal one of whose parties is an agreement standing forked, unsettled, signed by the other party and by every party of the inner agreement's reference: exists | Agreements rules 1, 46 and 47; an agreement as a party, its version in force signing | rewritten | rewritten (FORK) |
| 38 | version in force | a deal's fork settled by the judge its terms name, within its period: the version kept is in force | Agreements rules 35 and 47 | retired | retired (LANG) |
| 39 | version in force | the next link of the chain settling while the first judge's period runs: the deal stays on its reference | Agreements rule 35 | retired | retired (LANG) |
| 40 | version in force | the first judge's period passed with no answer: the next link settles, keeping B | Agreements rule 35 | retired | retired (LANG) |
| 41 | version in force | the first judge answering after its period: counts for nothing, the next link's settlement stands | Agreements rule 35 | retired | retired (LANG) |
| 42 | version in force | a judge's two first settlements keeping different versions: the next link active, its settlement in force | Agreements rule 35; the chain of judgment | retired | retired (LANG) |
| 43 | version in force | a judge's settlement naming every tip it saw: the version kept is in force | Agreements rule 47, "What a settlement could see"; "The judge of forks" | retired | retired (LANG) |
| 44 | version in force | a judge's settlement omitting a tip it saw: it counts for nothing | Agreements rule 47, "What a settlement could see": it counts only where it names every tip it saw | retired | retired (LANG) |
| 45 | deadline | a deadline met by an anchor of the act | Agreements rule 33 | rewritten | rewritten (CLOCK) |
| 46 | deadline | a deadline met by both keepers' records lying before their records anchored by the point | Agreements rule 33 | rewritten | rewritten (KEEPWHERE) |
| 47 | deadline | a deadline missed: both keepers' sequences anchored past the point hold no record of the act | Agreements rule 33 | rewritten | rewritten (KEEPWHERE) |
| 48 | deadline | a deadline with no anchor: undetermined | Agreements rule 33 | rewritten | rewritten (CLOCK) |
| 49 | deadline | an anchor of the act wins over the keepers' silence | Agreements rule 33 | rewritten | rewritten (KEEPWHERE) |
| 50 | purchase contests | a buyer's contest of their purchase: shown beside it | Agreements rule 54; "Contest (type 14)" | rewritten; waiting for Money draft 15 | rewritten; waiting for Money draft 15 (CONTEST, SETTLE) |
| 51 | purchase contests | the same contest signed by another identity: shows nothing | Agreements rule 54; "Contest (type 14)" | rewritten; waiting for Money draft 15 | rewritten (CONTEST) |
| 52 | version in force | a judge's settlement keeping A and dropping B, its request's history holding a third version C: it counts for nothing | Agreements rule 47, "What a settlement could see": what it cites, each with its own history | retired | rewritten (RESOLVEPOWER, LANG) |
| 53 | version in force | the same settlement naming C among the tips it drops: the version kept is in force | Agreements rule 47, "What a settlement could see" | retired | rewritten (FORK) |
| 54 | purchase | a sale of a collective's work under its publication, naming the collective's own ownership agreement: a purchase | Agreements rule 12; the glossary, "Stake": a stake in the collective itself is a share of all its income | retired; waiting for Money draft 15 | retired (GONE) |
| 55 | purchase contests | the fan's contest of that purchase: shown beside it | Agreements rule 54; "Contest (type 14)" | rewritten; waiting for Money draft 15 | rewritten; waiting for Money draft 15 (CONTEST, SETTLE) |
| 56 | version in force | a deal's fork settled by its parties: a complete version on one branch naming the other's tip, the version in force | Agreements rule 47, "The settling version" | retired | rewritten (FORK) |
| 57 | deal fork | two settlements of the parties, neither holding the other, keeping different lines: tangled, on the reference | Agreements rule 47, "Two settlements of one fork, neither holding the other" | rewritten | rewritten (FORK) |
| 58 | version in force | the parties' settlement against the judge's, neither holding the other: the parties' holds | Agreements rule 47, "Two settlements of one fork, neither holding the other" | retired | retired (LANG) |
| 59 | version in force | a settling version naming a tip this verifier does not hold: a plain version, the deal on its reference | Agreements rule 47, "A settling version naming a version this verifier does not hold" | retired | rewritten (FORK) |
| 60 | version in force | the same once the verifier holds the tip it names: the settlement counts | Agreements rule 47, "A settling version naming a version this verifier does not hold" | retired | rewritten (FORK) |
| 61 | status after keepers | a deal with two keepers under the rule "every keeper", only one recording the act before the rotation: void | Agreements rules 41 and 42; Identity rule 34 | retired | rewritten (KEEPWHERE) |
| 62 | status after keepers | the same under the rule "at least one keeper": disputed | Agreements rules 41 and 42; Identity rule 34 | retired | rewritten (KEEPWHERE) |
| 63 | purchase | a payment naming a claimed work's bake, no price tag: a tip to its uploader, no payment for a work | Money rule 18: a payment naming a bake without a tag is a tip to its uploader, no purchase; Agreements rule 12 | retired; waiting for Money draft 15 | rewritten (FORK) |
| 64 | purchase | the same payment naming the publication's price tag, the receipt naming the ownership agreement: a purchase | Agreements rule 12; Money rule 18 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 65 | purchase | a payment of a lone seller's price tag, naming no ownership agreement: a purchase | Agreements rules 11 and 12: a lone seller's publication; its split service's receipt carries no field 9 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 66 | purchase | a payment of a publication's tag, the ownership terms it names signed by nobody: no purchase | Agreements rules 11 and 15 with rule 1: the owners' side signs only as an agreement that exists | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 67 | purchase | the same terms signed by their drafter alone: still no purchase | Agreements rule 1: an agreement exists once every party signed | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 68 | purchase | the same terms once every party signed: the agreement signs the publication, and the payment is a purchase | Agreements rules 1, 11 and 12 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 69 | purchase | a purchase of the publication's tag naming its ownership agreement, its version a release of another work under another agreement: a wrong receipt | Agreements rule 12: "a receipt naming a version on no line of the agreement the publication names is a wrong receipt" | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 70 | purchase | the same purchase, its version the ownership agreement's founding version: a purchase | Agreements rule 12: field 9 names "a version on that agreement's line" | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 71 | version in force | a deal's complete version nothing relies on, a signer's rotation disowning its signature: the version before it in force | Agreements rule 47, "What others relied on stands": a version nothing relies on yet is judged by its signatures as Identity judges them | retired | rewritten (RELIED) |
| 72 | version in force | a later complete version cloning a deal's version, then a signer's rotation disowning its signature on that version: the later version in force | Agreements rule 47, "What others relied on stands": a later version cloning it (rule 45) | retired | retired (GONE) |
| 73 | version in force | a later version cloning a deal's version, signed by its drafter alone, then a signer's rotation disowning its signature on that version: nothing relied on it, the founding in force | Agreements rule 47, "What others relied on stands": a clone relies on a version only once it is itself complete | retired | rewritten (RELIED) |
| 74 | version in force | a deal's fork settled by its judge on the request of a stake holder who is no party: it counts for nothing, the deal on its reference | Agreements rule 47 ("The judge of forks acts only once activated by one of the signing parties"); settlement request (type 22): signed by a party who signed the reference; rule 35 | retired | rewritten (RESOLVEPOWER, LANG) |
| 75 | version in force | the same settlement on the request of a party who signed the reference: the version kept is in force | Agreements rule 47; settlement request (type 22); rule 35 | retired | rewritten (FORK) |
| 76 | purchase | a payment under co-owners' publication every party of their ownership agreement signed, naming the agreement: a purchase | Agreements rule 11 (every party signs a publication: the owners' side by every party of their agreement); rule 12 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 77 | agreement exists | a deal one of whose parties is a deal, signed by every party of that deal's version in force: exists | Agreements rule 15: a deal that is a party of another deal signs it where every party of its version in force signs it | rewritten | retired (NOVERS) |
| 78 | agreement exists | a deal one of whose parties is an agreement this verifier does not hold, every other signature held: unknown | Agreements rule 15: a verifier that cannot follow every layer of it answers unknown | rewritten | rewritten (PARTY, ONELEVEL) |
| 79 | agreement exists | the same at a verifier holding the inner deal: exists | Agreements rule 15 | rewritten | rewritten (PARTY, ONELEVEL) |
| 80 | vow | a free sale confirmed by the buyer's act acknowledging both the door's record of the vow and the buyer's own sign-on: confirmed | Agreements rule 13: for a free sale, the buyer's act acknowledges both the act about the vow and its own signature act on the publication | retired | retired (GONE) |
| 81 | backing | a collective's grant whose acceptance an act of the collective acknowledged, after the grantee's rotation disowns it: the grantee's act is backed | Agreements, "Grant (type 9)": "the grantee's acceptance is placed as a member's signature is"; "Made before, made after", 2 and 4 | retired | retired (GONE) |
| 82 | backing | the same, the acceptance acknowledged by no act of the collective: not backed | Agreements, "Grant (type 9)": "the grantee's acceptance is placed as a member's signature is"; "Made before, made after", 2 and 4 | retired | retired (GONE) |
| 83 | agreement invalid | a clone marked with a succession plan alone that places the seat successor after the other parties, not in the party's place: invalid | Agreements rule 83 ("A clone marked with the plan alone that changes anything more is invalid"); rule 46 | rewritten; its cases retired | retired (LANG) |
| 84 | agreement invalid | the same clone with the seat successor in the party's own place among the parties: not invalid | Agreements rule 83 ("A clone marked with the plan alone that changes anything more is invalid"); rule 46 | rewritten; its cases retired | retired (LANG) |
| 85 | backing | a grantee's obligation for the collective that the collective pays on, its grant revoked by a revocation not holding it: binds | Agreements rule 76 ("The grantor may adopt a void or disputed act of a grant key as its own": "pays on it"); "Made before, made after", 7 | retired | retired (GONE) |
| 86 | backing | the same obligation the collective never paid on, acknowledged, nor cited: void | Agreements rule 76 ("The grantor may adopt a void or disputed act of a grant key as its own": "pays on it"); "Made before, made after", 7 | retired | retired (GONE) |
| 87 | liveness | a member's public liveness on the collective's agreement, acknowledged by an act of the collective: shows presence | Agreements, "Liveness (type 12)": "In a collective, it counts only where the collective placed it"; "Made before, made after", 2 | retired | retired (GONE) |
| 88 | liveness | the same liveness no act of the collective placed: shows nothing | Agreements, "Liveness (type 12)": "In a collective, it counts only where the collective placed it"; "Made before, made after", 2 | retired | retired (GONE) |
| 89 | transfer | 9.1 Ana's transfer of her whole share to Cy, Cy's signature and Ana's chain signature placed: it takes effect | Agreements rule 10; Identity, chain signatures | retired | retired (GONE) |
| 90 | transfer | 9.1 the same transfer, Ana's signature alone: it does not take effect yet | Agreements rule 10 | retired | retired (GONE) |
| 91 | purchase | 9.1 a purchase under the label's publication after the transfer: a purchase, neither publication changed | Agreements rules 12 and 15 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 92 | split | 9.1 its split, following the complete transfer, paying Cy 400,000 of every million left on the owners' line: the plan kept | Agreements rules 10 and 15; split key 8 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 93 | split | 9.1 once the transfer is complete, a split under the self-published publication paying Ana for the share: it breaks the plan | Agreements rules 10 and 30 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 94 | split | 9.1 the same split, the transfer bearing only Ana's signature: it still pays Ana, the plan kept | Agreements rule 10 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 95 | transfer | 9.1 a payout receipt Ana signs for the share, bound to a rotation after her transfer's chain signature: a wrong receipt | Agreements rules 10 and 30 | retired | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 96 | record | 9.2 a record registering Cy's resignation, drawn by Ben, naming the band and its previous decision: the line | Agreements rules 69 and 70 | retired | retired (GONE) |
| 97 | status | 9.2 the rotation of the band's chain key, rebuilt from Ana's and Ben's shares, declaring the clone without Cy: valid | Agreements rule 69; Identity rule 7 | retired | retired (GONE) |
| 98 | consent counts | 9.2 Cy's text for the band before the line: it counts | Agreements rule 58; "Made before, made after", 3 | retired | rewritten (PREV) |
| 99 | consent counts | 9.2 a pointer of the band Cy signed before the line: his signature still counts for it | Agreements rules 58 and 70; "Made before, made after", 3 | retired | waiting for Money draft 15 (SETTLE, MONEY14) |
| 100 | consent counts | 9.2 Cy's text naming the band after the line: it counts for nothing | Agreements rules 58 and 70 | retired | rewritten (PREV) |
| 101 | consent counts | 9.2 a pointer after the line, drafted by Ana and signed by Cy: it does not count | Agreements rules 58 and 70 | retired | waiting for Money draft 15 (SETTLE, MONEY14) |
| 102 | consent counts | 9.2 the same pointer once Ben signs it too: it counts | Agreements rules 58 and 60 | retired | waiting for Money draft 15 (SETTLE, MONEY14) |
| 103 | status | 9.2 Cy's own post after he left: valid, untouched | Agreements rule 70; "Made before, made after", 3 | retired | retired (GONE) |
| 104 | consent counts | 9.2 a pointer after the line drafted by Cy, Ana and Ben both signing it: it counts for nothing | Agreements rule 58 | retired | waiting for Money draft 15 (SETTLE, MONEY14) |
| 105 | record | 9.3 a record registering the abandonment authority's declaration of Ben: the line | Agreements rules 69 and 83 | retired | retired (LANG) |
| 106 | agreement invalid | 9.3 the clone marked with Ben's plan, Dee in his place, every threshold unchanged, his share to his two children: not invalid | Agreements rules 64 and 83 | rewritten; its cases retired | retired (GONE) |
| 107 | agreement invalid | 9.3 the same clone changing the words too: invalid | Agreements rule 83 | rewritten; its cases retired | retired (NOVERS) |
| 108 | agreement invalid | 9.3 the same clone leaving Ben's share where it was, his plan naming his children: invalid | Agreements rules 64 and 83 | rewritten; its cases retired | retired (GONE) |
| 109 | status | 9.3 the rotation declaring the succession clone: valid | Agreements rules 69 and 83; Identity rule 7 | retired | retired (GONE) |
| 110 | consent counts | 9.3 Dee's text for the band, citing the rotation: it counts | Agreements rules 58 and 83 | retired | retired (E3) |
| 111 | agreement invalid | 9.3 a founding naming a single chain-key holder with a successor and an escrowed share: not invalid | Agreements rule 59 | rewritten; its cases retired | waiting for Money draft 15 (SETTLE, MONEY14) |
| 112 | agreement invalid | 9.3 a founding naming a single chain-key holder with neither: invalid | Agreements rule 59 | rewritten; its cases retired | retired (GONE) |
| 113 | fork | 9.4 a fork drawn by a member, naming the band, its line and the successors, chain-signed by every member: complete | Agreements rule 91 | retired | rewritten (FORK) |
| 114 | consent counts | 9.4 a text for the band after its fork: it counts for nothing | Agreements rule 91 | retired | rewritten (FORK) |
| 115 | purchase | 9.4 a payment under the band's own publication made before the fork, which the fork's history does not hold: racing it, no purchase | Agreements rule 12, "Owners that ended"; "Made before, made after", 7 | retired; waiting for Money draft 15 | rewritten (FORK) |
| 116 | purchase | 9.4 a payment under the band's own publication after the fork: no purchase, owed back | Agreements rules 12 and 91 | retired; waiting for Money draft 15 | rewritten (FORK) |
| 117 | closing | 9.4 a closing of a band that still holds half a song's stake: not complete | Agreements rule 91 | retired | retired (GONE) |
| 118 | transfer | 9.4 the band's transfer of its whole half to Dee, drawn by a member, completed by Dee, chain-signed by the band: it takes effect | Agreements rules 10 and 95 | retired | retired (GONE) |
| 119 | closing | 9.4 the band's closing citing that transfer, chain-signed by every member: complete | Agreements rule 91; "Closing (type 20)" | retired | retired (E3) |
| 120 | status | 9.5 the band's genesis, declaring its founding and no signing key, signed by a chain key revealed in its signature: valid | Identity rule 1 | retired | retired (GONE) |
| 121 | status | 9.5 the band's rotation, signed with its chain key, receipted by its home: valid | Identity rule 7 | retired | waiting for Money draft 15 (SETTLE, MONEY14) |
| 122 | chain | 9.5 the band's homeless rotation, its old home objecting: it counts, its own escape endorsement | Identity rule 53, "The escape endorsement" | retired | retired (GONE) |
| 123 | status | 9.5 a person's homeless rotation under the same objection, with no endorsement: void | Identity rule 49; rule 53, "The escape endorsement" | retired | retired (GONE) |
| 124 | purchase | 9.6 a payment the split service received on a push rail before the ending: a purchase, past sales standing | Agreements rules 11 and 12 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 125 | purchase | 9.6 a payment the service recorded after its own signature on the version ending the publication: racing it, no purchase | Agreements rules 11 and 12 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 126 | owed back by | 9.6 who owes that payment back, the service having paid out the label's share and the owners' line: each party in the share it received | Agreements rules 11 and 30 | waiting for Money draft 15 | waiting for Money draft 15 (SETTLE, MONEY14) |
| 127 | purchase | 9.6 a payment following the tag's later version with no price, its signer's alone: no purchase | Money rule 18; Agreements rule 12 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 128 | purchase | 9.6 the sale before the withdrawal: still a purchase | Money rule 18; Agreements rule 12 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 129 | purchase | 9.6 a payment naming the tag's earlier, priced version, receipted on a push rail after the withdrawal is in the service's history: no purchase | Agreements rule 12; Money rule 18 | retired; waiting for Money draft 15 | retired (E3) |
| 130 | status | 9.7 the bake that crosses, its bytes and work hash: valid | MICS, "MOR 2"; Envelopes, bake (type 0) | retired | retired (GONE) |
| 131 | status | 9.7 the claim that crosses, naming who made the work: valid | MICS, "MOR 2"; Agreements, claim (type 3) | retired | retired (ENVELOPE) |
| 132 | agreement exists | 9.7 the ownership agreement that crosses, naming who owns what share: it exists | MICS, "MOR 2"; Agreements rule 8 | rewritten | retired (GONE) |
| 133 | agreement invalid | a collective's terms naming a rule for every layer, 1 to 5: not invalid | Agreements rule 60, field 19 | rewritten; its cases retired | retired (GONE) |
| 134 | agreement invalid | a collective's terms naming no rule for one layer: invalid | Agreements rule 60, field 19 | rewritten; its cases retired | retired (GONE) |
| 135 | agreement invalid | a collective's terms naming a rule for layer 0: invalid | Agreements rule 60, field 19 | rewritten; its cases retired | retired (GONE) |
| 136 | agreement invalid | a collective's terms naming a rule for a layer above 5: invalid | Agreements rule 60, field 19 | rewritten; its cases retired | retired (GONE) |
| 137 | agreement invalid | a collective's terms whose rule for a layer is counted by shares: invalid | Agreements rule 60, field 19 | rewritten; its cases retired | retired (GONE) |
| 138 | agreement invalid | a collective's terms with a finer area reaching acts of one type: not invalid | Agreements rule 60, field 34 | rewritten; its cases retired | retired (GONE) |
| 139 | agreement invalid | a collective's terms with a finer area reaching a whole layer: invalid | Agreements rule 60, field 34 | rewritten; its cases retired | retired (GONE) |
| 140 | record | a record naming the collective drawn by someone who is no member: no line, nothing in force | Agreements rules 58 and 69 | retired | retired (GONE) |
| 141 | record | the same record drawn by Cy, a member holding nothing in particular: the clone in force | Agreements rule 69 | retired | retired (GONE) |
| 142 | record | a record of a constitutional clone adding a member, the key grammar unchanged: the clone in force | Agreements rule 69 | retired | retired (GONE) |
| 143 | record | a record of a clone changing the key grammar: a line, but nothing put in force | Agreements rule 69 | retired | retired (GONE) |
| 144 | status | the rotation declaring that clone, Dee's share dealt: valid | Agreements rule 69; Identity rule 7 | retired | retired (GONE) |
| 145 | purchase | a platform's publication of a worker's vow, no ownership agreement claiming it: a purchase, its drafter the owners' side | Agreements rule 14, "A vow has an owner"; rule 11 | retired; waiting for Money draft 15 | retired (GONE) |
| 146 | consent counts | a grant in an area of number one, drawn by one of the area's holders, no other signing: its grantee's act within it counts | Agreements rules 58, 60 and 74 | retired | retired (POWER, GONE) |
| 147 | consent counts | the same grant drawn by a member holding no part of the area, no holder signing: its grantee's act counts for nothing | Agreements rules 58, 60 and 74 | retired | retired (POWER, GONE) |
| 148 | purchase | a payment to a backup the publication lists, still naming the tag, receipted by the backup in its own name: a purchase | Agreements rule 17; rule 12 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 149 | agreement invalid | a succession clone putting the seat successor in the departing member's place in the rule for Text: not invalid | Agreements rules 64 and 83 | rewritten; its cases retired | retired (LANG) |
| 150 | agreement invalid | the same clone leaving the rule for Text naming the departed member: invalid | Agreements rules 60 and 83 | rewritten; its cases retired | retired (GONE) |
| 151 | agreement invalid | the same clone also adding another member to the rule for Text: invalid | Agreements rules 64 and 83 | rewritten; its cases retired | retired (GONE) |
| 152 | transfer | 3.9ak Ben's transfer to Carla, chain-signed and receipted, Carla's signature placed: it takes effect | Agreements rule 10 | retired | waiting for Money draft 15 (SETTLE, MONEY14) |
| 153 | chain | 3.9ak Ben then escapes at that position, abandoning his chain signature: the escape counts | Identity, "Escape with both keys" | retired | retired (LANG) |
| 154 | transfer | 3.9ak the complete transfer stands after the escape, the escape shown as a dispute on it | Agreements rule 10 (draft 24): a chain signature's placing stands once the act is complete; Identity rule 29 | retired | retired (GONE) |
| 155 | publication | 7.7 the owners' side alone replaces a split service that does not sign, the new service accepting: it counts | Agreements rule 11 (draft 24): the owners' side's exit; rule 31 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 156 | publication | 7.7 the same version also raising the partner's share, the partner not signing: it does not count | Agreements rule 11: every other version needs every party | retired; waiting for Money draft 15 | retired (GONE) |
| 157 | publication | 7.7 the owners' side alone ends the publication by a version selling nothing: it counts, and ends it | Agreements rule 11 (draft 24) | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 158 | vow | two claims naming a rail Module the payee never listed, unanswered: they count for nothing, and the vow's sales stand | Money rule 4: a receipt or claim naming any other rail Module counts for nothing, whatever its rail's proof shows | retired | retired (GONE) |
| 159 | split judged | a relay's role share, its use record acknowledged in the payer's claim: evidenced | Agreements rule 22 | retired; waiting for Money draft 15 | retired (WORLD) |
| 160 | split judged | the same role share, its record acknowledged by no claim: evidence of nothing | Agreements rule 22 | retired; waiting for Money draft 15 | retired (WORLD) |
| 161 | split judged | a relay's delivery record naming the media the payment was for, acknowledged: evidenced | Agreements rule 22; "Publication (type 6)": a delivery record counts where its object is the media of a bake the publication sells | retired; waiting for Money draft 15 | retired (WORLD) |
| 162 | split judged | a relay's delivery record naming another object, acknowledged: evidence of nothing | Agreements rule 22: the object it names is the one the payment was for | retired; waiting for Money draft 15 | retired (WORLD) |
| 163 | split judged | a metric payout to a holder the owners' line pays nothing: one the plan already pays | Agreements rule 30 (draft 24): "already pays", paid or not | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 164 | split judged | a metric payout whose measurer is the split service: wrong | Agreements rule 29: the measurer is never the split service | retired; waiting for Money draft 15 | retired (WORLD) |
| 165 | record | a collective naming no control model: a clone marked with the clone rule, nothing in force | Agreements rule 98 | retired | waiting for Money draft 15 (CTRL) |
| 166 | record | the same collective: the same clone marked with the constitutional change rule, every member signing: in force | Agreements rule 98 | retired | retired (GONE) |
| 167 | record | a collective's operational clone, at a verifier that does not hold its control model: unknown | Agreements rules 98 and 99 | retired | waiting for Money draft 15 (CTRL) |
| 168 | record | a constitutional clone adding a member, at a verifier that does not hold the collective's control model: in force | Agreements rule 98 | retired | waiting for Money draft 15 (CTRL) |
| 169 | record | a clone changing the constitution's words, marked with a power a model names: nothing in force | Agreements rule 98 | retired | waiting for Money draft 15 (CTRL) |
| 170 | record | two of three change one word of the constitution and the arbitrator, marked with the constitutional change rule alone: nothing in force | Agreements rules 67 and 98 | retired | rewritten (RESOLVEPOWER, LANG) |
| 171 | record | the same, marked with both rules and signed by every member: in force | Agreements rules 67 and 98 | retired | retired (GONE) |
| 172 | record | an issuance under no holders' rule, one holder not signing: nothing in force | Agreements rules 48 and 98.2 | retired | retired (GONE) |
| 173 | record | the same issuance, every holder signing: in force | Agreements rules 48 and 98.2 | retired | retired (GONE) |
| 174 | record | an issuance under a holders' rule by share, a buyer who bought under it not signing: in force | Agreements rules 48 and 98.2 | retired | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 175 | record | an issuance under a holders' rule by share that a holder never signed, that holder not signing: nothing in force | Agreements rules 48 and 98.2 | retired | retired (GONE) |
| 176 | record | the buyer bait: a holders' rule added after a sale was signed and before the line placed it, then an issuance under it, the buyer not signing: nothing in force | Agreements rule 48 | retired | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 177 | control answer | a control model's answer: a clone's answer naming an area's power, counted among its one holder, any one of them: a clone *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 178 | control answer | a control model's answer: a clone's answer naming the rule for Money and the clone rule, any two of two holders: a clone *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 179 | control answer | a control model's answer: a clone's answer letting a stake's holders' rule stand in for a holder: a clone *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 180 | control answer | a control model's answer: a clone's answer naming the constitutional change rule: overreaching *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 181 | control answer | a control model's answer: a clone's answer naming the judicial tier's rule: overreaching *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 182 | control answer | a control model's answer: a clone's answer naming a succession plan: overreaching *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 183 | control answer | a control model's answer: a clone's answer whose parties are not ascending: overreaching *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 184 | control answer | a control model's answer: a clone's answer naming the rule for Money as a stand-in for a holder: overreaching *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 185 | control answer | a control model's answer: an act's answer: the area of id 3 reaches it *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 186 | control answer | a control model's answer: an act's answer: no area reaches it, its layer's rule counting *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 187 | control answer | a control model's answer: a refusal: refused, the act or clone invalid *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 188 | control answer | a control model's answer: unknown *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 189 | control answer | a control model's answer: an answer of a kind rule 99 does not define: overreaching *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 190 | record | a clone adding a member and naming a second payment cMIP, marked with the constitutional change rule alone: nothing in force | Agreements rules 98 and 99 | retired | waiting for Money draft 15 (SETTLE, MONEY14) |
| 191 | record | the same clone marked with the constitutional change rule and the rule for Money, every member and the member named for Money signing: in force | Agreements rules 98 and 99 | retired | waiting for Money draft 15 (SETTLE, MONEY14) |
| 192 | record | a member's proxy, an act of the default control cMIP's own specification, registered by a record: the line | Agreements rule 99 | retired | waiting for Money draft 15 (CTRL) |
| 193 | status | the same proxy under the Agreements MIR's hash, type 27: invalid | Agreements rule 99, "Act formats" | retired | retired (GONE) |
| 194 | consent counts | a payee pointer by share: drafted by the member holding 30 per cent alone, the model asking more than half: it does not count | Agreements rules 65 and 99 | retired | waiting for Money draft 15 (CTRL) |
| 195 | consent counts | the same pointer signed by the member holding 20 per cent too: half, not more than half: it does not count | Agreements rules 65 and 99 | retired | waiting for Money draft 15 (SETTLE, MONEY14) |
| 196 | consent counts | the same pointer signed by the member holding half too: it counts | Agreements rules 65 and 99 | retired | waiting for Money draft 15 (SETTLE, MONEY14) |
| 197 | consent counts | the pointer drafted by the member holding 30 per cent alone, the model's power for it written by head: overreaching, set aside: it counts under the collective's rule for Money, that member alone | Agreements rule 99 | retired | waiting for Money draft 15 (CTRL) |
| 198 | control answer | a control model's answer: an act's answer giving it a power by share: an act, by share *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 199 | control answer | a control model's answer: an act's answer giving it a power by head where by share is asked: overreaching *(Python-checked)* | Agreements rule 99 | waiting for Money draft 15 | waiting for Money draft 15 (CTRL) |
| 200 | record | a change of control model: the record putting in force the clone naming another model, every member signing: the line | Agreements rules 98 and 99 | retired | waiting for Money draft 15 (CTRL) |
| 201 | backing | the agent's pointer under a grant within the Money area, before the change of model: backed | Agreements rule 74 | retired | retired (POWER, GONE) |
| 202 | backing | the agent's pointer under the same grant after the change of model, the new model giving an area of the same id: not backed | Agreements rule 74 | retired | waiting for Money draft 15 (CTRL) |
| 203 | consent counts | a grant reaching the payee pointers a power by share reaches, drawn by the member holding 30 per cent and signed by the one holding 20: exactly half, it does not count | Agreements rules 74 and 99 | retired | waiting for Money draft 15 (CTRL) |
| 204 | backing | the agent's pointer under that grant: not backed | Agreements rules 74 and 80 | retired | retired (POWER, GONE) |
| 205 | consent counts | the same grant signed by the member holding half too: it counts | Agreements rules 74 and 99 | retired | retired (POWER, GONE) |
| 206 | backing | the agent's pointer under that grant: backed, asking no further share | Agreements rules 74 and 80 | retired | retired (POWER, GONE) |
| 207 | consent counts | a payee pointer whose power by share the model answers otherwise than its query answer lists for payee pointers: overreaching, set aside: it counts under the rule for Money, its drafter alone | Agreements rule 99 | retired | waiting for Money draft 15 (CTRL) |
| 208 | status | a claim a member signs for the collective, naming the collective its one creator: the collective's claim, the collective the default holder | Agreements, "Claim (type 3)": its opener among its creators; rules 15, 58 and 60 | retired | retired (GONE) |
| 209 | work owners | the same: the collective the default holder of the work | Agreements, "Claim (type 3)": its opener among its creators; rules 15, 58 and 60 | retired | retired (GONE) |
| 210 | work owners | a member's claim for the collective listing that member beside it, the member's own signature act not yet given: not bound | Agreements, "Claim (type 3)": its opener among its creators; rules 15, 58 and 60 | retired | retired (GONE) |
| 211 | work owners | the same, Ben's own signature act naming it: bound, the collective the default holder | Agreements, "Claim (type 3)": its opener among its creators; rules 15, 58 and 60 | retired | retired (GONE) |
| 212 | work owners | a stranger's claim naming the collective its creator: nobody's claim | Agreements, "Claim (type 3)": its opener among its creators; rules 15, 58 and 60 | retired | retired (GONE) |
| 213 | work owners | a member's claim naming the collective, the member its only creator: the collective's act, its opener not among its creators, counting for nothing | Agreements, "Claim (type 3)": its opener among its creators; rules 15, 58 and 60 | retired | retired (GONE) |
| 214 | status | a claim naming neither its signer nor the collective it names among its creators: invalid | Agreements, "Claim (type 3)": its opener among its creators | retired | retired (GONE) |
| 215 | work owners | a collective's claim listing beside it a person who is no member, their signature act not yet given: not bound | Agreements, "Claim (type 3)": a claim made for a collective may list any co-creators, members or not, persons or collectives, a collective counting as one; rules 15, 58 and 60 | retired | retired (GONE) |
| 216 | work owners | the same, the non-member's own signature act naming it: bound, the collective the default holder | Agreements, "Claim (type 3)": a claim made for a collective may list any co-creators, members or not, persons or collectives, a collective counting as one; rules 15, 58 and 60 | retired | retired (GONE) |
| 217 | work owners | a collective's claim listing another collective beside it, that collective's signature act not yet given: not bound | Agreements, "Claim (type 3)": a claim made for a collective may list any co-creators, members or not, persons or collectives, a collective counting as one; rules 15, 58 and 60 | retired | retired (GONE) |
| 218 | work owners | the same, a member's signature act for the other collective naming it: bound, the opening collective the default holder | Agreements, "Claim (type 3)": a claim made for a collective may list any co-creators, members or not, persons or collectives, a collective counting as one; rules 15, 58 and 60 | retired | retired (GONE) |
| 219 | work owners | the same, a stranger's signature act naming the other collective: not bound | Agreements, "Claim (type 3)": a claim made for a collective may list any co-creators, members or not, persons or collectives, a collective counting as one; rules 15, 58 and 60 | retired | retired (GONE) |
| 220 | consent counts | a collective's key delivery sealed only to the member its Envelopes rule names: counts | Agreements rule 57, beside it, and rule 60: a collective's key delivery is sealed to the members acting for it in Envelopes | retired | retired (GONE) |
| 221 | consent counts | a collective's key delivery sealed to the other members but not to the one its Envelopes rule names: not done | Agreements rule 57, beside it, and rule 60: a collective's key delivery is sealed to the members acting for it in Envelopes | retired | retired (GONE) |
| 222 | purchase | a payment naming a tag's earlier price on a push rail, the seller's receipt recorded after a later version changing the price: no purchase, owed back | Agreements rule 12: a price change settled as a withdrawal is; Money rule 18 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 223 | purchase | the same payment, the seller's receipt recorded before the later version: a purchase at the earlier price | Agreements rule 12: a price change settled as a withdrawal is; Money rule 18 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 224 | specification claim, reading Agreements | a specification naming a collective its creator, published by a member for it: the collective's | Development rule 3: an act for a collective that Agreements counts, or under a grant key Agreements backs, is the creator's | retired | retired (GONE) |
| 225 | specification claim, reading Agreements | the same naming the collective, published by a stranger: unclaimed | Development rule 3: an act for a collective that Agreements counts, or under a grant key Agreements backs, is the creator's | retired | retired (GONE) |
| 226 | specification claim, reading Agreements | a specification naming a person its creator, published under her grant key that Agreements backs: hers | Development rule 3: an act for a collective that Agreements counts, or under a grant key Agreements backs, is the creator's | retired | retired (ENVELOPE) |
| 227 | agreement exists | a deal one of whose parties is a deal, signed by every party of that deal's version in force at the time: exists | Agreements rule 15: an inner deal signs by its version in force at that consent, read from each signature act's history; a consent so given stands for every later version | rewritten | retired (NOVERS) |
| 228 | agreement exists | an inner deal already re-versioned, Lu in Kai's place, the outer deal then signed by Jo and Kai: it does not exist | Agreements rule 15: an inner deal signs by its version in force at that consent, read from each signature act's history; a consent so given stands for every later version | rewritten | rewritten (PARTY, ONELEVEL) |
| 229 | agreement exists | the outer deal signed by Jo and Kai under the inner deal's founding, the inner deal then re-versioned: the consent stands, the outer deal exists | Agreements rule 15: an inner deal signs by its version in force at that consent, read from each signature act's history; a consent so given stands for every later version | rewritten | rewritten (PARTY, ONELEVEL) |
| 230 | closing | a closing of a collective owing a refund on a payment its own receipt records before the line: not complete | Agreements, "Closing (type 20)": the collective owes nothing, a refund owed on a payment to it before its line among its debts, save what field 4 leaves open | retired | retired (GONE) |
| 231 | closing | the same, the fan's receipt of the refund acknowledged by an act of the band before the line: complete | Agreements, "Closing (type 20)": the collective owes nothing, a refund owed on a payment to it before its line among its debts, save what field 4 leaves open | retired | retired (E3) |
| 232 | closing | a closing of a collective whose own receipt before the line records a payment naming no payer, naming another seller's tag: complete | Agreements, "Closing (type 20)": the collective owes nothing, a refund owed on a payment to it before its line among its debts, save what field 4 leaves open | retired | retired (GONE) |
| 233 | status | a closing whose field 4 names a payment with a null notice: invalid | Agreements, "Closing (type 20)": field 4's `notice: hash` | retired | waiting for Money draft 15 (SETTLE, MONEY14) |
| 234 | publication | 7.7b the owners' side alone ends a publication before its termination terms' minimum term: not yet met, the version does not count | Agreements, "Termination"; task 15 | retired; waiting for Money draft 15 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 235 | termination | 7.7b the same act read as a termination: the publication and every place in it stay active | Agreements, "Termination" | rewritten | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 236 | publication | 7.7b the version before it still counts: sales under it stand | Agreements rule 11; "Termination": what stands | retired; waiting for Money draft 15 | retired (NOVERS) |
| 237 | termination | 7.7b after the minimum term the owners' side alone ends it: met, it counts, the publication terminated | Agreements, "Termination"; rule 11 | rewritten | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 238 | publication | 7.7c a reader without the termination terms' cMIP reads the terminating act: unknown | Agreements, "Termination"; rule 35 | retired; waiting for Money draft 15 | rewritten (ENDING, DISSOLVE) |
| 239 | termination | 7.7c the same reader: the publication's state unknown from that act on, never active, never terminated | Agreements, "Termination" | rewritten | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 240 | publication | 7.7c the same reader: the version before the act still counts | Agreements rule 11 | retired; waiting for Money draft 15 | retired (NOVERS) |
| 241 | termination | 7.7b the owners' side alone drops the label before the minimum term: not yet met, the label's place stays active | Agreements, "Termination"; rule 11 | rewritten | retired (GONE) |
| 242 | termination | 7.7b the owners' side alone drops the label after the minimum term: met, the label's place terminated, the publication active | Agreements, "Termination"; rule 11 | rewritten | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 243 | termination | 7.7c a reader without the cMIP reads the owners' side dropping the label: unknown for the label's place, the publication active | Agreements, "Termination"; rule 35 | rewritten | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 244 | termination | 7.7d after the minimum term the label alone drops itself from field 2: met, its place terminated, the publication active | Agreements, "Termination": termination terms may widen who terminates | rewritten | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| 245 | termination | 7.7d the same version by the label before the minimum term: not yet met, it does not count | Agreements, "Termination" | rewritten | retired (NOVERS) |
| 246 | termination | 7.7d with no termination terms, a partner alone drops itself: it does not count, the default being the owners' side's | Agreements, "Termination": the defaults, by kind; rule 11 | rewritten | retired (GONE) |
| 247 | termination | 7.7d with no termination terms, the owners' side alone drops the partner: it counts, the partner's place terminated | Agreements, "Termination"; rule 11 | rewritten | retired (GONE) |
| 248 | agreement invalid | a deal naming termination terms (field 36): not invalid | Agreements, "Termination"; "Terms (type 0)" | rewritten; its cases retired | rewritten (ENDING, DISSOLVE) |
| 249 | agreement invalid | a deal whose field 36 and field 2's task 15 name different cMIPs: invalid | Agreements, "Terms (type 0)" | rewritten; its cases retired | rewritten (E4) |
| 250 | agreement invalid | a collective's terms naming termination terms: invalid | Agreements, "Termination": a collective names no termination terms | rewritten; its cases retired | retired (GONE) |
| 251 | termination | 1.9i a deal's marked clone, every party signing, before its notice has run: not yet met, it does not count, the deal active | Agreements rule 47, "Termination"; terms field 37 | rewritten | retired (NOVERS) |
| 252 | termination | 1.9i the same marked clone after the notice has run: met, it counts, the deal terminated | Agreements rule 47, "Termination"; terms field 37 | rewritten | retired (NOVERS) |
| 253 | termination | 1.9i a reader without the termination terms' cMIP reads the marked clone: unknown from it on | Agreements, "Termination"; rule 35 | rewritten | retired (NOVERS) |
| 254 | agreement exists | 1.9i the same reader asks whether the marked clone exists: unknown | Agreements rule 47; "Termination" | rewritten | retired (NOVERS) |
| 255 | termination | 1.9i a clone without the termination mark stating no further obligations: no terminating act, the deal active | Agreements rule 47, "Termination": a clone without the mark terminates nothing | rewritten | retired (NOVERS) |
| 256 | agreement exists | 1.9i the unmarked clone is a version of the deal like any other: it exists once complete | Agreements rule 47 | rewritten | retired (NOVERS) |
| 257 | termination | 1.9i a marked clone naming one party's place, after the notice: that place terminated, the deal active | Agreements, "Termination"; terms field 37 | rewritten | retired (NOVERS) |
| 258 | agreement invalid | 1.9i a clone leaving out a party of the parent without the termination mark: invalid | Agreements rule 47; "Terms (type 0)": the termination mark | rewritten; its cases retired | retired (NOVERS) |
| 259 | agreement invalid | a mark naming a party the clone still lists: invalid | Agreements, "Terms (type 0)": the termination mark | rewritten; its cases retired | retired (NOVERS) |
| 260 | agreement invalid | a mark naming someone who is no party of the parent: invalid | Agreements, "Terms (type 0)": the termination mark | rewritten; its cases retired | retired (NOVERS) |
| 261 | agreement invalid | founding terms carrying the termination mark: invalid | Agreements, "Terms (type 0)": the termination mark | rewritten; its cases retired | retired (GONE) |
| 262 | agreement invalid | a deal's clone carrying the termination mark naming the deal, drafted: not invalid | Agreements, "Terms (type 0)": the termination mark | rewritten; its cases retired | retired (NOVERS) |
| 263 | agreement invalid | a collective's terms carrying the termination mark: invalid | Agreements, "Terms (type 0)": the termination mark; "Termination" | rewritten; its cases retired | retired (GONE) |
| 264 | declaration | 3.7bb the judge the new clause names declares the buyer absent, field 1 the latest version: counts for nothing | Agreements rules 85 and 87 (draft 24) | retired | retired (LANG) |
| 265 | declaration | 3.7bb the authority of the clause the buyer accepted declares it, field 1 that version: counts | Agreements rules 85 and 87 | retired | retired (LANG) |
| 266 | declaration | 3.7bc Cy, departed, declared absent by the authority of the clause it last signed: counts, its stake passing by succession | Agreements rules 85, 87 and 89 | retired | retired (LANG) |
| 267 | status | 3.7bc the rotation declaring the clone, put in force under that declaration, that passes Cy's stake to its successor: valid | Agreements rules 69, 83 and 89 | retired | retired (LANG) |
| 268 | declaration | 3.7bc the judge the clause names since Cy's resignation declares the successor absent, field 1 the latest version: counts for nothing | Agreements rule 85: a stake passes with the clause that bound its holder | retired | retired (LANG) |
| 269 | declaration | 3.7bc the authority of the clause that bound Cy declares the successor absent, field 1 that version: counts | Agreements rules 85 and 87 | retired | retired (LANG) |

Totals of the case marks (inferred, counted): retired: 152; retired; waiting for Money draft 15: 32; rewritten: 44; rewritten; waiting for Money draft 15: 2; waiting for Money draft 15: 39; in all 269.

### Cases of other layers that name Agreements

*Counted: a case of another layer is listed where its `rule`, `name`, `why` or `ask` names Agreements. Marks inferred.*

| Layer | # in layer | Case | Rule label | Mark (inferred) |
|---|---|---|---|---|
| development | 18 | a Module under a split cMIP, without fields 11 and 13: a specification | Development, "A rail Module's kind and binding" | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| development | 23 | field 10 naming layer 4, Agreements: a specification | Development, "Layers an extension acts on"; MICS, "Structure" | rewritten (E4) |
| envelopes | 11 | a reaction under a cMIP carrying acks: invalid | Envelopes rules 18 and 19; "A like is never an acknowledgement" | retired (E3) |
| identity | 9 | a disowned act its deal's keeper recorded before the rotation: disputed | Identity rule 34; Agreements rules 41 and 42, "Belongs to", "Keeper record (type 2)" | retired (KEEPORDER) |
| identity | 10 | the same recorded by a keeper the deal does not name: void | Agreements rule 42; Identity rule 34 | rewritten (KEEPWHERE) |
| identity | 54 | a collective's genesis, declaring its founding agreement and no signing key, signed by the chain key its signature reveals: valid | Identity rule 1 | retired (GONE) |
| identity | 55 | a genesis with no signing key that declares no founding agreement: invalid | Identity rule 1 | retired (GONE) |
| identity | 58 | an everyday act signed as the collective itself, bound to its genesis: invalid | Identity rule 1; Agreements rule 58 | retired (GONE) |
| money | 4 | a price tag under a publication, to a verifier reading Money: unknown | Money rule 18; Agreements rule 12 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| money | 8 | a receipt and a claim of one payment agreeing: no question on the receiver | Money rule 11 | waiting for Money draft 15 (SETTLE, MONEY14) |
| money | 9 | a receipt for less than the claim: a question on the receiver | Money rule 11 | waiting for Money draft 15 (SETTLE, MONEY14) |
| money | 17 | a vow's sale, the rail's answer stated: one sale, pending | Money rule 12; Envelopes, "Vows"; Agreements rule 13 | retired (GONE) |
| money | 21 | a vow's sale whose buyer's claim has no verification answer: unknown, not pending | Money rules 8 and 10; Agreements rule 13; Envelopes, "Vows" | retired (GONE) |
| money | 22 | a refund owed on a payment, repaid by the payer's receipt naming its claim of that payment, the rail's answer stated: repaid | Money rules 12 and 17; Agreements rule 93 | waiting for Money draft 15 (SETTLE, MONEY14) |
| money | 24 | a payee's receipt signed with its grant key: backed | Money rule 7; Agreements rules 73 and 80 | retired (POWER, GONE) |
| money | 25 | a collective's receipt signed by the member the rule for Money names, with his own key: counts | Money, "A collective's Money acts"; Agreements rules 58 and 60 | retired (GONE) |
| money | 26 | the same signed by a member the rule for Money does not name: does not count | Agreements rule 60 | waiting for Money draft 15 (SETTLE, MONEY14) |
| money | 27 | a payment to oneself naming one's own genesis: valid, and it pays no obligation | Money, "What a payment fulfils" | waiting for Money draft 15 (SETTLE, MONEY14) |
| money | 28 | a buyer's payment of a publication's price tag to its split service's own pointer: counts | Money rule 4; Agreements rule 11 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| money | 44 | money paid back, shown by the payer's receipt signed with its grant key reaching receipts: repaid | Money rules 7 and 17; Agreements rule 80 | retired (POWER, GONE) |
| money | 45 | the same receipt, the grant revoked and the revocation's history not holding it: void | Agreements rules 76 and 80 | retired (E3) |
| money | 46 | the same: the money back is not shown repaid by that receipt | Money rule 7: a receipt under a grant that the grant's revocation does not hold counts for nothing (Agreements rule 80); rule 17 | waiting for Money draft 15 (SETTLE, MONEY14) |
| money | 50 | a receipt and a claim of one payment naming different previous hops: a question on the receiver | Money rule 11: a claim and a receipt of the same payment that disagree in amount, payee, what the payment fulfils, or, on a route, the previous hop's receipt it passes on: an open question on the receiver | waiting for Money draft 15 (SETTLE, MONEY14) |
| money | 51 | the same receipt naming the previous hop the claim names: no question | Money rule 11: a claim and a receipt of the same payment that disagree in amount, payee, what the payment fulfils, or, on a route, the previous hop's receipt it passes on: an open question on the receiver | waiting for Money draft 15 (SETTLE, MONEY14) |
| money | 52 | a tip to dee's own pointer naming a claim in field 9: no purchase, and no payment for a work | Money rule 18: a payment to an identity's own pointer (a tip) or toward an obligation is no purchase and names nothing | rewritten (FORK) |
| money | 53 | a payment toward fay's debt to dee naming a claim in field 9: no purchase, and no payment for a work | Money rule 18: a payment to an identity's own pointer (a tip) or toward an obligation is no purchase and names nothing | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| money | 85 | the same: the last hop a purchase under the seller's publication | Money rule 18; Agreements rule 12 | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| money | 88 | the second service takes the stablecoin and never pays on-chain: the route stops at its hop, the forward its open obligation to the seller | Money rules 27 and 28: the exact hop and agreement that failed | waiting for Money draft 15 (SETTLE, MONEY14) |
| money | 91 | a purchase paid through a swap, the first payer's claim of the first hop citing the seller's tag: the first payer is the buyer | Money rule 24, its last sentence; Agreements, "A contest of a purchase" | retired (E3) |
| money | 92 | the same: the first payer's contest naming their claim of the first hop, shown beside the purchase | Agreements, "A contest of a purchase"; rule 54 | rewritten; waiting for Money draft 15 (CONTEST, SETTLE) |
| money | 93 | the same, the swap's contest naming its own claim of the last hop: shows nothing, the swap a carrier | Agreements, "A contest of a purchase": a conversion service carries | rewritten (CONTEST) |
| money | 95 | the same route, the first payer's claim citing another seller's tag: the swap bought for its own account, the first payer's money astray | Money rule 24, its last sentence; Agreements, "A contest of a purchase" | retired (E3) |
| money | 96 | the same: the first payer's contest naming that claim shows nothing | Agreements, "A contest of a purchase" | rewritten (CONTEST) |
| money | 97 | the same route, the first payer signing no claim: the swap bought for its own account, the first payer without standing | Money rule 24, its last sentence; Agreements, "A contest of a purchase" | waiting for Money draft 15 (SETTLE, MONEY14) |
| money | 98 | the first payer's claim citing the tag, its rail's answer not held: the buyer unknown yet | Money rule 24, its last sentence; Agreements, "A contest of a purchase" | retired (E3) |
| money | 99 | the same: the first payer's contest shows nothing yet | Agreements, "A contest of a purchase": a contest shows nothing yet while the route is unknown | rewritten (CONTEST) |
| money | 100 | the first payer's claim citing the tag, the last hop's rail answer not held: the buyer unknown yet | Money rule 24, its last sentence; Agreements, "A contest of a purchase" | retired (E3) |
| money | 101 | the swap never pays the seller: no purchase at the seller, the first payer's contest shows nothing | Agreements, "A contest of a purchase"; Money rule 27 | rewritten; waiting for Money draft 15 (CONTEST, SETTLE) |
| money | 102 | a receipt naming no previous hop: no route, its buyer read by the ordinary rule | Money rule 24, its last sentence; Agreements, "A contest of a purchase" | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| money | 103 | a vow's seat paid through a swap, the fan's claim of the first hop citing the club's tag: one sale, the fan's, pending | Agreements rule 13: a vow's sale, its buyer through a route the first payer (Money rule 24) | retired (GONE) |
| money | 104 | the same, a later claim of the fan's of the first hop acknowledging the door's record of the vow: confirmed | Agreements rule 13: a vow's sale, its buyer through a route the first payer (Money rule 24) | retired (GONE) |
| money | 105 | a payment through a swap naming the seller's withdrawn tag: the refund owed back hop by hop, the seller to the swap, the swap to the buyer | Money rule 28: a refund owed on a purchase paid through a route runs back hop by hop | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| money | 106 | the same through two converters: owed back by the seller to the second, by the second to the first, by the first to the buyer, each in its hop's unit | Money rule 28: a refund owed on a purchase paid through a route runs back hop by hop | retired; waiting for Money draft 15 (PRICE, SETTLE) |
| money | 107 | the same, the seller repaying the second converter, who passes nothing back: the refund stops there, the second converter owing the first | Money rule 28: a refund owed on a purchase paid through a route runs back hop by hop | waiting for Money draft 15 (SETTLE, MONEY14) |
| text | 4 | a text act naming another identity's chain: invalid | Text rule 14 | rewritten (E4) |
| text | 5 | an individual's text naming its own chain: invalid where Agreements is read | Text rule 14 | rewritten (E4) |
| text | 6 | a member's text for the collective naming its latest decision: valid | Text rule 14, second case; Agreements rule 58 | retired (GONE) |
| text | 7 | a member's text for the collective, the rule for Text naming her: it counts | Text rule 14; Agreements rules 58 and 60 | retired (GONE) |
| text | 8 | the same text by a member the rule for Text does not name: it does not count | Agreements rule 60 | retired (GONE) |
| text | 20 | a member's text for a collective naming a record of the collective: valid | Text rule 14, second case; Agreements rule 58 | retired (GONE) |
| text | 21 | the same, Ana holding the rule for Text: its consent counts | Agreements rules 58 and 60 | retired (GONE) |
| text | 26 | a text naming as its collective an identity that declares no founding agreement: invalid | Text rule 14 | retired (GONE) |
| text | 27 | a member's text for a collective whose rule for Text names another member: valid, its consent does not count | Text rule 14; Agreements rules 58 and 60 | retired (GONE) |
| text | 28 | a grant key's text naming its grant: valid under Text, and backed | Text rule 14, second case; Agreements rules 73 and 80 | retired (POWER, GONE) |
| text | 31 | a collective's grantee's text, with its own key, naming its grant: valid | Text rule 14, second case; Agreements rules 58 and 73 | retired (GONE) |
| text | 32 | the same: its consent counts | Agreements rules 58 and 73 | retired (POWER, GONE) |
| text | 33 | a grant for a collective naming a key: it does not count | Agreements rule 73, field 7 | retired (GONE) |

Counted: development 2; envelopes 1; identity 5; money 36; text 13; in all 57.

## Appendix 3. The WebAssembly bindings that reach Agreements

*Counted from `wasm/src/*.rs`: a binding is a `pub fn` under `#[wasm_bindgen]`. Listed: those whose name is an Agreements one (`agreements_*`, the Agreements payload builders and readers) and the collective chain-key bindings. Marks* ***inferred*** *from the name.*

| # | File | Line | Binding | Mark | Ground |
|---|---|---|---|---|---|
| 1 | `wasm/src/lib.rs` | 528 | `agreements_divide_stake` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 2 | `wasm/src/lib.rs` | 560 | `agreements_split_tally` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 3 | `wasm/src/lib.rs` | 1557 | `price_tag` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 4 | `wasm/src/lib.rs` | 1953 | `agreements_control_pack` | waiting for Money draft 15 | CTRL |
| 5 | `wasm/src/lib.rs` | 1970 | `agreements_control_cmip` | waiting for Money draft 15 | CTRL |
| 6 | `wasm/src/lib.rs` | 1982 | `agreements_query_answer` | waiting for Money draft 15 | CTRL |
| 7 | `wasm/src/lib.rs` | 1995 | `agreements_control_answer` | waiting for Money draft 15 | CTRL |
| 8 | `wasm/src/lib.rs` | 2004 | `check_terms` | rewritten | E4 |
| 9 | `wasm/src/lib.rs` | 2361 | `read_terms` | rewritten | E4 |
| 10 | `wasm/src/lib.rs` | 2587 | `read_grant` | retired | POWER, GONE |
| 11 | `wasm/src/lib.rs` | 2627 | `agreements_clone_plan` | retired | NOVERS |
| 12 | `wasm/src/lib.rs` | 2684 | `agreements_rollback_plan` | retired | GONE |
| 13 | `wasm/src/lib.rs` | 2699 | `signature_payload` | rewritten | COMPLETE |
| 14 | `wasm/src/lib.rs` | 2710 | `resignation_payload` | retired | GONE |
| 15 | `wasm/src/lib.rs` | 2729 | `settlement_request_payload` | rewritten | RESOLVEPOWER, LANG |
| 16 | `wasm/src/lib.rs` | 2740 | `fork_settlement_payload` | rewritten | FORK |
| 17 | `wasm/src/lib.rs` | 2760 | `notice_payload` | retired | GONE |
| 18 | `wasm/src/lib.rs` | 2769 | `contest_payload` | rewritten | CONTEST |
| 19 | `wasm/src/lib.rs` | 2780 | `vow_contest_payload` | retired | GONE |
| 20 | `wasm/src/lib.rs` | 2792 | `purchase_contest_payload` | rewritten; waiting for Money draft 15 | CONTEST, SETTLE |
| 21 | `wasm/src/lib.rs` | 2804 | `declaration_payload` | retired | LANG |
| 22 | `wasm/src/lib.rs` | 2830 | `record_payload` | retired | GONE |
| 23 | `wasm/src/lib.rs` | 3055 | `agreements_agreement` | rewritten | COMPLETE |
| 24 | `wasm/src/lib.rs` | 3076 | `agreements_rollback_agreement` | retired | GONE |
| 25 | `wasm/src/lib.rs` | 3097 | `agreements_declared` | retired | GONE |
| 26 | `wasm/src/lib.rs` | 3108 | `agreements_in_force` | retired | INFORCE, NOVERS |
| 27 | `wasm/src/lib.rs` | 3117 | `agreements_consent` | retired | POWER, GONE |
| 28 | `wasm/src/lib.rs` | 3227 | `agreements_record` | retired | GONE |
| 29 | `wasm/src/lib.rs` | 3240 | `agreements_current` | retired | NOVERS |
| 30 | `wasm/src/lib.rs` | 3262 | `agreements_broken` | retired | GONE |
| 31 | `wasm/src/lib.rs` | 3274 | `agreements_next_voices` | retired | GONE |
| 32 | `wasm/src/lib.rs` | 3303 | `agreements_broken_act` | retired | GONE |
| 33 | `wasm/src/lib.rs` | 3328 | `agreements_rollback_voices` | retired | GONE |
| 34 | `wasm/src/lib.rs` | 3358 | `agreements_rollback_registers` | retired | GONE |
| 35 | `wasm/src/lib.rs` | 3376 | `agreements_published_resignations` | retired | GONE |
| 36 | `wasm/src/lib.rs` | 3391 | `agreements_split_numbers` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 37 | `wasm/src/lib.rs` | 3416 | `agreements_purchase_contests` | rewritten; waiting for Money draft 15 | CONTEST, SETTLE |
| 38 | `wasm/src/lib.rs` | 3423 | `agreements_declarations_naming` | retired | LANG |
| 39 | `wasm/src/lib.rs` | 3459 | `agreements_work_owners` | retired | ENVELOPE |
| 40 | `wasm/src/lib.rs` | 3478 | `agreements_owed_back` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 41 | `wasm/src/lib.rs` | 3509 | `agreements_version_in_force` | retired | INFORCE, NOVERS |
| 42 | `wasm/src/lib.rs` | 3516 | `agreements_deal_fork` | rewritten | FORK |
| 43 | `wasm/src/lib.rs` | 3536 | `agreements_fork_alarm` | rewritten | FORK |
| 44 | `wasm/src/lib.rs` | 3559 | `agreements_before` | rewritten | PREV |
| 45 | `wasm/src/lib.rs` | 3567 | `agreements_backing` | retired | POWER, GONE |
| 46 | `wasm/src/lib.rs` | 3594 | `agreements_fork` | retired | GONE |
| 47 | `wasm/src/lib.rs` | 3628 | `agreements_hand_out` | retired | GONE |
| 48 | `wasm/src/lib.rs` | 3639 | `agreements_line_unheld` | retired | E3 |
| 49 | `wasm/src/lib.rs` | 3650 | `agreements_ending_acts` | retired | GONE |
| 50 | `wasm/src/lib.rs` | 3658 | `agreements_closing` | retired | GONE |
| 51 | `wasm/src/lib.rs` | 3678 | `agreements_collective_of` | retired | GONE |
| 52 | `wasm/src/lib.rs` | 3693 | `agreements_split_turns` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 53 | `wasm/src/lib.rs` | 3705 | `agreements_obligation_binds` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 54 | `wasm/src/lib.rs` | 3718 | `agreements_paid` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 55 | `wasm/src/lib.rs` | 3822 | `agreements_pointer_holding` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 56 | `wasm/src/lib.rs` | 3837 | `agreements_debtors` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 57 | `wasm/src/lib.rs` | 3847 | `agreements_debt_release` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 58 | `wasm/src/lib.rs` | 3863 | `agreements_done` | retired | E3 |
| 59 | `wasm/src/lib.rs` | 3885 | `agreements_purchase` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 60 | `wasm/src/lib.rs` | 3919 | `agreements_vow` | retired | GONE |
| 61 | `wasm/src/lib.rs` | 3953 | `agreements_owes` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 62 | `wasm/src/lib.rs` | 3964 | `agreements_pointer_check` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 63 | `wasm/src/lib.rs` | 4005 | `agreements_split` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 64 | `wasm/src/lib.rs` | 4056 | `agreements_service_account` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 65 | `wasm/src/lib.rs` | 4069 | `agreements_release` | retired | ENVELOPE |
| 66 | `wasm/src/lib.rs` | 4089 | `agreements_claim_after_release` | retired | ENVELOPE |
| 67 | `wasm/src/lib.rs` | 4422 | `deal_chain_key` | retired | GONE |
| 68 | `wasm/src/lib.rs` | 4488 | `verify_share` | retired | GONE |
| 69 | `wasm/src/lib.rs` | 4523 | `share_on_paper` | retired | GONE |
| 70 | `wasm/src/lib.rs` | 4567 | `rebuild_chain_key_from_paper` | retired | GONE |
| 71 | `wasm/src/lib.rs` | 4598 | `rebuild_chain_key` | retired | GONE |
| 72 | `wasm/src/money_js.rs` | 1151 | `agreements_choose` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 73 | `wasm/src/money_js.rs` | 1165 | `agreements_pointer` | waiting for Money draft 15 | SETTLE, MONEY14 |
| 74 | `wasm/src/publication_js.rs` | 207 | `publication_payload` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 75 | `wasm/src/publication_js.rs` | 265 | `read_publication` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 76 | `wasm/src/publication_js.rs` | 324 | `agreements_publication` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 77 | `wasm/src/publication_js.rs` | 356 | `agreements_tag_under` | retired; waiting for Money draft 15 | PRICE, SETTLE |
| 78 | `wasm/src/tip_js.rs` | 28 | `agreements_publication_tip` | retired; waiting for Money draft 15 | PRICE, SETTLE |

Counted: 78 of the 168 bindings reach Agreements; by mark: retired: 39; retired; waiting for Money draft 15: 13; rewritten: 10; rewritten; waiting for Money draft 15: 2; waiting for Money draft 15: 14.

