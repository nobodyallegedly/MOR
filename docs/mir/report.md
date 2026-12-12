# The MIR, Agreements' part: report of session A2

*The scribe's, 12 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from bf797643 (A1's last commit). A1's report is in this file's history at bf797643; M2's at 725019cb, M1's at 25f9a3ea, I4's at 0320d26e, E1's at 4c10b7e3, I3's at 0503aab2, T1's and I2's before them.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

His warning, quoted, as the part carries it at its head: "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

## In plain words

A1 wrote Agreements' part and its new rule, 5.12.10; he read it and took it with one change, and this pass places that change and the answers already given. A dispute no longer locks an agreement: where the ending condition is met and an obligation is disputed, the verifier says the condition is met and by whose signatures, says the obligation is disputed, and answers **disputed** for whether the agreement is dissolved. Every disputed answer names both sides, who disowned and who relied, each with their act; never one side alone. A spot may now be filled by an agreement. Terms may carry `for`, so an agreement may author Terms; how such Terms count as the agreement's could not be written without deciding something, so it is stopped and named. `for` is one field: the Statement's own `for` (encoding 3's payload key 4) is retired, and every act carries the frame's common `for`; that is the one move of bytes, written in the text and CDDL and listed line by line for the codemeister, who regenerates the vectors. The lead's ten answers are placed, confirmed or listed.

Five commits: stage 1 (his three), stage 2 (the lead's answers), stage 3 (the companion's section 9), stage 4 (the check's two fixes), and this report. Only `docs/mir/` is touched; no code, vector, byte or key outside it.

## His three, placed

His words, quoted from the ledger at 3728e9a6, read whole; the "Arrived at (to check)" and "The lead's, to check" lines there are the MOR lead's.

**1. A dispute does not lock an agreement; it is named.** ("The rule on a disputed act; a dispute does not lock an agreement, it is named", 12 December, 09:37–09:50.) "It”s a tough one, isn”t it. The same situation can be caused by various configurations of fair and cheaters." "I think we can assume that if a bad actor locks an agreement this way, the fair users will try to consider it void somehow, how?" "I think it does, “disputed by” points to the bad actor" "Yes go ahead."

5.5.3 before (A1): "An obligation that is disputed (5.12.10) is neither met nor not met: while one is open, the agreement is **not dissolved**, with the reason "an open obligation is disputed" (to check)."; and "It is dissolved once its ending condition answers valid (5.5.2) and no open obligation under it is not met."

5.5.3 after (A2): "It is dissolved once its ending condition answers valid (5.5.2) and no open obligation under it is not met or disputed." And: "**Disputed.** An obligation that is disputed (5.12.10) is neither met nor not met. Where the ending condition answers valid and an open obligation under the agreement is disputed, a verifier states that the ending condition is met, and by which signatures (5.5.2(d)); states that the obligation is disputed, naming who disowned, with the rotation, and who relied, with the act (5.12.10); and answers **disputed** for whether the agreement is dissolved. **Not dissolved** stays for an open obligation that is not met."

**2. The spot filled by an agreement: written.** ("An agreement is a party wherever a party can be", 12 December, 09:51–09:53.) "Based on my decisions, it should. If an agreement can be a party…" §2 (a role linked later "to a signer or to an agreement"; a filling links "a signer, or an agreement"; the parties in whose name acts may count include "the signers and agreements that fill a spot"); 5.10.2 (filled "by a signer or by an agreement", named by its root; "Whether a given spot admits an agreement is its cMIP's (task 22)"; an agreement's own act "one it signs as 5.1.2 has an agreement sign"); 5.10.3; task 22's row ("whether it admits an agreement"). 5.10.7 and 5.10.2's fence stand, unchanged.

**3. Terms an agreement authors: written in part, stopped in part.** "To keep the old collectives via agreements. Yes, it is possible" Written: 5.1.1, "Terms MAY carry `for`, naming an agreement by its root (the frame, §4; §3): an agreement may author Terms."; a `for` row in the Terms table. Stopped, named in 5.1.1 as waiting on the MOR lead: how such Terms are the agreement's, and what 5.3.1, 5.4.1 and an author's first act read for them. Four rules pull apart: no power can name Terms (a power's sort is a Statement's kind or another layer's act type, E14; a pair naming this part's own specification is not an Agreements act, E28); 5.1.2's fallback, one act by each signer, would make several Terms acts with several roots, against 5.5.1's one Terms act; 5.3.1 makes Terms invalid whose signer is not a party they name as a signer, and lets no agreement be an author, while 5.6.3 says an act with `for` never counts in its signer's own name; 5.4.1's default and §3's "An author's first act" count the Terms act as its signer's assent, and for Terms made in x's name the text does not say whether that act is x's assent or its signer's. "A reader follows an agreement made by an agreement one level unless the Terms say otherwise": confirmed in place, 5.1.2's "One level".

**`for` is one field.** The line the lead read the collision by is the ledger's entry of 1 December, headed "Only agreements are acted for; one field, `for`". The words "one field, `for`" are in its heading and its "Arrived at" line, both the lead's; his own words there are "I’d make it agreement only, with the under still needed?" and "That’s the old grant. Can’t that simply be cooked via agrément cMIP?" (question 5 below). Placed: Terms and Statements carry the frame's common `for` at the inside's key 11 (its key still to check, Envelopes, §6); the Statement's payload key 4 (E11, `who = [2, root: hash]`) is retired, never given again. Eleven format lines change in the part and one in the frame (the table in "For the codemeister"). The collision's five places, each confirmed as saying one field: the frame's §4 (confirmed in place) and §9 (corrected in place: "`for` is one field, the same in every act that carries it, Agreements' Terms and Statements included: the inside's key 11 (Envelopes, §3), to check"); Envelopes' §3 and §6 (confirmed, "to check" on the key kept); Money's §3 (confirmed). A1's flaws 1 and 6: resolved. The companion's 9.7: closed.

## The ten, placed

1. 5.5.3 and a disputed open obligation: written (above).
2. "Rests on" as his "meaningful way": nothing to write; said here.
3. Identity's not valid beside disputed: written, one sentence in 5.12.10: "Identity's answer, not valid, stands beside it, each answer marked as its layer's (the frame, §3)."
4. "Left unread": a note, confirmed in place (5.2.3).
5. 5.1.2's fallback: kept, confirmed in place, its mark "(to check)" kept.
6. "Disputed" among what no cMIP may break: written in the lead's form, to check, in the frame's list and in the part's §5. The item names the frame's §5; the list stands in the frame's §6, "Sockets", and it is written there (question 3).
7. Which cMIP settles: written, one clause in 5.12.10: "a contest is a Statement of a kind whose cMIP declares it a contest (task 23)". A1's "how it is settled is the cMIP's the Terms plugged in" leaves.
8. 5.4.1 against 5.5.2(e): nothing written; for the closing pass.
9. A2 as a common line: for the frame's next pass.
10. The keeper's identifier and the anchoring's 32 bytes: for the codemeister.

By count: 4 written (1, 3, 6, 7), 3 listed (8, 9, 10), 3 nothing to do or confirmed in place (2, 4, 5).

## Both names

Every place the MIR gives an answer of disputed, by place, checked by script ("disputed by" in MIR.md: 0):

| Place | How both are named |
| --- | --- |
| The frame, §5, **Disputed** | "Every such answer names who disowned and who relied" |
| The frame, §6, what no cMIP may break | "with who disowned and who relied" |
| Agreements, the included commentary at the head | "disputed, both sides named (5.12.10)" |
| §2, the definition of dissolving | "disputed, both sides named (5.5.3; 5.12.10)" |
| §2, "The answers" | "naming both sides as 5.12.10 says" |
| §3, A3's row | "for disputed, both sides, as 5.12.10 says" |
| 5.2.5 | "an answer of **disputed** naming both sides as 5.12.10 says" |
| 5.5.3 | "naming who disowned, with the rotation, and who relied, with the act" |
| 5.12.10 | "**Both names, always.**": who disowned, with the act and the rotation; who relied, with the act; "never worded as one side's alone" |
| The part's §5 | "with who disowned and who relied" |

Two places use the word and give no such answer: Agreements' "No line" (disputed is never a header line) and Money's rule 5 ("met, not met or disputed is Agreements' answer (Agreements, rules 5.5.3 and 5.12.10)"), which points to the two rules that name both; Money's part is not touched.

## What was removed

| What | Where it stood | Why |
| --- | --- | --- |
| The Statement's own `for`, payload key 4, `? 4 => who` | §3, the Statement's CDDL and table | `for` is one field; retired, never given again |
| `who = [2, root: hash]` (E11's form) | §3, "Kinds of value" | the same |
| "A `for` naming anything but an agreement's root, in the one form `[2, root]`, is not an Agreements act (E11)." | §3, "Presence, in a Statement" | the same; key 4 now falls under E4 as a retired key |
| A1's paragraph "`for`, and the frame's common field (to check)" and §6's "`for`: one field or two" | §3; §6 | the collision is closed |
| A1's "to check" sentence: "while one is open, the agreement is **not dissolved**, with the reason "an open obligation is disputed" (to check)" | 5.5.3 | his line: disputed, not "not dissolved" |
| "Every answer about it names the disowned act, the rotation, and the act that rests on it, with its signer." | 5.12.10 | replaced by "Both names, always" |
| "how it is settled is the cMIP's the Terms plugged in" | 5.12.10; the commentary at the head ("through the cMIP the Terms plugged in") | the lead's answer 7: the contest's cMIP (task 23) |
| "A spot may be filled many times." | §2, **Filling** | "more than once": the part holds no "time" |

## For the codemeister

The one move of bytes, `for` as one field. Before is encoding 3 and A1's part at bf797643; after is the part now.

| # | Place | Before | After |
| --- | --- | --- | --- |
| 1 | §3, "Kinds of value", party bullet | "…not a fault of form (5.10.1); `for` (E11) holds the agreement the act is made for, by its root, in one form:" | "…not a fault of form (5.10.1):" |
| 2 | §3, CDDL | `who = [2, root: hash]   ; …tag 0 (a signer) retired (section 2)` | removed |
| 3 | §3, Terms table | no `for` | row `for`: "the frame's common field, at the inside's key 11 (Envelopes, §3), not in the payload: the root of the agreement in whose name these Terms are made, an agreement authoring them (5.1.1) (header: A2)" |
| 4 | §3, Statement table, `for` | "the root of the agreement the act is made for…" | "the frame's common field, at the inside's key 11 (Envelopes, §3), not in the payload: the root of the agreement the act is made for…" |
| 5 | §3, Statement CDDL | `? 4 => who,              ; for: the agreement, by its root (E11) (header: A2)` | removed |
| 6 | §3, Statement CDDL, retired | `; retired, never given again under SPEC_DRAFT_26 (section 2): 0, 5, 7` | `…: 0, 5, 7; and 4, `for`, moved to the inside's key 11 (below)` |
| 7 | §3, "Presence, in a Statement" (E20) | "a retired key (0, 5 or 7)…"; "A `for` naming anything but an agreement's root, in the one form `[2, root]`, is not an Agreements act (E11)." | "a retired key (0, 4, 5 or 7)…"; the sentence removed |
| 8 | §3, the paragraph on `for` | "`for`, and the frame's common field (to check)…" | "**`for` is one field.** Terms and Statements carry `for` as every act but an act of Identity does…" |
| 9 | §3, "One signing" (E24) | "the same bytes under keys 1, 2, 3, 4, 9, 10, 11 and 12…" | "the same bytes under keys 1, 2, 3, 9, 10, 11 and 12…, and which carry the same `for`, at the inside's key 11" |
| 10 | §3, A2's row, "Translates" | "Statement, `for`; Money's payee pointer… `for`…" | "the frame's common field, at the inside's key 11…: of Terms and of a Statement; of Money's payee pointer…" |
| 11 | §6 | "`for`: one field or two…" | "The key of `for`: one field, the frame's common one, at the inside's key 11…, to check" |
| 12 | the frame, §9 | "The keys of `for` and `text`…: the encoding's." | "…: the encoding's. `for` is one field, the same in every act that carries it, Agreements' Terms and Statements included: the inside's key 11 (Envelopes, §3), to check." |

In bytes: a Statement made for an agreement carried `4: [2, root]` in its payload and now carries `11: root` (32 bytes) in its inside; Terms carried no `for` and may now carry `11: root` in the inside; a Statement whose payload carries key 4 is not an Agreements act (E4, a retired key); E24's one signing compares the inside's key 11 in place of payload key 4. Encoding 3's E11, its retired table and its E24 are the record, not edited.

The vectors to regenerate, on `claude/verifier-3` (read, not touched): `core/vectors/agreements-26/` (`grammar.json`, `invalid.json`, `reference-payloads.json`), with their generator `core/examples/gen_vectors_26.rs` and tests `core/tests/agreements_26_vectors.rs`: every Statement carrying `for` (among the scenarios, 8.20, 8.26, 8.41, 8.42, 8.44, 8.46, 8.47), every E11 rejection (8.43 among them, which becomes a retired key 4 under E4), and every E24 one signing.

The keeper's identifier and the anchoring's 32 bytes (A1's flaws 2 and 3; the lead's answer 10): with the codemeister, unchanged here. The byte check (`check.py`, the session's scratch) strips comments and compares every CDDL line of the part with encoding 3: 43 lines, all equal; the two lines gone are the moves 2 and 5.

## For the frame's next pass

- A2 (`for`) as a common line of the frame's §7 (the lead's answer 9).
- The frame's §4 needs nothing for `for`; §9 is corrected in place. Whether the frame's §4 should say that Terms carrying `for` are made in the agreement's name waits on the stop (question 1).
- The list of what no cMIP may break stands in §6, not §5 (question 3).

## For Envelopes' next pass

- Inside key 11, `for`: still the scribe's number, to check (Envelopes, §3 and §6). Agreements' Terms and Statements now read `for` there too.

## For the closing pass

- 5.4.1 against 5.5.2(e) (the lead's answer 8; A1's flaw 5): a party named as an agreement not counted in the completion's default, counted in the ending condition's.
- 5.12.10's clause (task 23) beside 5.14.1's two routes for what a contest does: a kind a cMIP defines (task 23), or kind `contest` with a power of sort `contest` (task 20) (question 4).
- 5.10.7's "an assent its holder signs in their own name (5.6.1(a))", read for a filling an agreement holds (question 6).
- 5.5.3's "no state lies between" beside the answer disputed for whether the agreement is dissolved (question 2).

## For Development's part

- Nothing new. A1's list stands: how a cMIP declares what it needs (5.8.4) and names a part (task 18); the specification an act names; the pair's `spec`; Development cited by its draft 12.

## Flaws carried

1. The keeper's identifier (A1's 2): Envelopes, rule 26, read with E18.
2. How Terms name their anchoring (A1's 3): 32 bytes against "a Module and its parameters".
3. "Statement" against "statement" (A1's 4).
4. The two defaults against a party named as an agreement (A1's 5).
5. New: Terms an agreement authors (stopped, above): no power sort names Terms; the fallback makes several roots; 5.3.1 and 5.6.3; 5.4.1 and an author's first act.

A1's 1 and 6 are resolved.

## What needs a choice

One batch, numbered, each with a lean and its principle line (`docs/lead/principles.md`).

For the MOR lead:

1. **Terms an agreement authors** (stopped). How Terms carrying `for` are the agreement's, and what 5.3.1, 5.4.1 and an author's first act read for them. Lean: a reading that moves no byte and keeps one Terms act: one of x's signers publishes the Terms with `for` naming x, x's other signers assent with `for` naming x, and the Terms are x's once 5.1.2's one signing is held; 5.3.1 then reads x, named among the parties as an agreement, as the author. Principle: "Whatever the verifier can do alone is always best."
2. **"No state lies between"** (5.5.3) beside the answer disputed for whether the agreement is dissolved. Lean: disputed is an answer, as not shown is, not a third state; no change. Principle: "MOR stops at what it can compute." (the ledger, 11 December).
3. **Where the frame's list stands.** Answer 6 names the frame's §5; the list "What no cMIP may break" is in §6, and it is written there. Lean: keep it in §6. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
4. **5.12.10's clause and 5.14.1.** The clause names task 23; 5.14.1 also lets a contest of kind `contest` act through a power of sort `contest` (task 20). Lean: both stand; read together at the closing pass. Principle: "Are you creating rules for exceptions that are covered by logic?"
5. **"one field, `for`" is not his quoted words.** The prompt and the note give it as his line; in the ledger it is the heading and the "Arrived at" line of 1 December, the lead's. The companion quotes the heading as a heading and his own words of that entry. Lean: cite it so from now on. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
6. **5.10.7 for a filling an agreement holds.** "An assent its holder signs in their own name (5.6.1(a))": for an agreement holder, read as one it signs as 5.1.2 says. Lean: that reading, written at the closing pass. Principle: "The known parties are protected by their signatures, or the signature scheme they agreed to."

Only he can answer, set apart, no lean: none this pass. Question 1 goes to him only if the lead finds his lines silent on it.

## The check

By script (`check.py`, the session's scratch), each line passing or its failure explained in one line:

| Check | Result |
| --- | --- |
| "disputed by" in MIR.md | 0: pass |
| Every disputed answer naming both sides, by place | pass: ten places ("Both names"); two places use the word and give no answer |
| "time", "clock", "moment", "MICS", "agent", "judges" in the part | 0 each: pass, after "filled many times" (a count, A1's) became "more than once" |
| "under" in the part | 35 lines: the frame's wording ("checked under", "invalid under 5.n", "obligation under", "counts under", "under a socket", "under the rules of", "under keys", "under them"), header 2's form words (`under` in A1's spot entry, "conditions exist under", "at how many: under") and encoding 3's comment ("never given again under SPEC_DRAFT_26"): listed |
| No K-letter | pass |
| The Statement's retired `for` key given nowhere but the retired list | pass: "4 => who" 0, "who =" 0; "[2, root]" once, in the sentence that retires it |
| Every CDDL line of the part equal to encoding 3's, save the listed moves | pass: 43 lines equal; 2 gone, moves 2 and 5 |
| Every answer word of the part in the frame's §5 | pass: 12 used, all there |
| Every quotation of his word for word, typos kept | pass: his eight of this pass in the companion and the ledger; the two at the part's head; fifteen quotations in the companion's 9.7 to 9.12 found in the ledger |
| No word defined twice | pass |
| Nothing forbidden (no key, signing word, address, port, access detail, personal name or nickname; no line ends in a space) | pass; the one pattern match is a time of day in a ledger citation ("09:37–09:50") |
| Only docs/mir/ touched | pass: MIR.md, MIR-companion.md, report.md |
| Identity's, Text's, Envelopes' and Money's parts byte for byte as at bf797643 | pass: no line of theirs said `for` is two fields or waited on this pass |
| The frame differing only at §4, §5 and §9 | fails in one line: it differs at §5, §6 and §9; §6 holds the list answer 6 names (question 3), and §4 needed no change |

## The counts

| | A1 (bf797643) | A2 |
| --- | --- | --- |
| The part's lines | 383 | 379 |
| The part's words | 16,252 | 16,605 |
| The MIR's lines | 1,933 | 1,929 |
| The MIR's words | 51,915 | 52,374 |
| CDDL lines of the part | 45 | 43 |
| Format lines that move | | 12 (11 in the part, 1 in the frame) |
| The ten | | 4 written, 3 listed, 3 nothing to do or confirmed |
| Questions | 10 for the lead, 3 for him | 6 for the lead, 0 for him |

## The hashes

The MIR after every edit of this pass (the report does not change `MIR.md`):

- tagged, by `Spec::mir_file_hash` (a scratch crate on `core`, `cargo build --release`; the recipe verified on bf797643's file, which gives A1's `1125ec169f323d926c76ae078373cf4f1ed8ef23693a63e0c3b821f1f2ada9f8`): `466bb15713564d06d9abd0a39fbc13693e21a0dc393b585774e81dafa8f061f0`
- plain, by `sha256sum docs/mir/MIR.md`: `dd532853138e84831ceb567a6066d9f17bcd94e60445ec7f4c76cfda4f7bb493`
