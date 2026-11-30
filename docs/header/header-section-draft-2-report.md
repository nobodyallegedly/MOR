# The header, draft 2: the report of the second pass

*The scribe's session H4, 30 November 2026, to the MOR lead and Nobody, allegedly. A record of work, not a decision: nothing in it is chosen. Beside `docs/header/header-section-draft-2.md` (the rules) and `docs/header/header-section-draft-2-companion.md` (why, what changed, the eight scenarios, what each rewrite must add, the listed choices, the check, the stranger). The first pass's report (H3) is in this file's history at 565b793d. Draft 1's files are untouched.*

**The wish** (Nobody, allegedly, 26 November, 16:46): "We need to change the current wish to updating the core after the findings"

**His warning** (28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

**His test** (29 November, 09:48): "what is needed in order to decide must have the human translation of the bytes"

## In plain words

Draft 2 of the header left twenty-one questions. The MOR lead answered them (pull request 515). This pass writes the answers in, and brings every line to Money draft 15 at 50dc49b6 and Agreements draft 26 at 927ac990, and nothing else. The main change answers his words on the receiver line, "Absolutely. So, impersonators have a tougher game to play": where an invoice serves Terms, the client adds to the receiver line whether the one paid is a signer the Terms name, the agreement's own pointer, or neither. A person deciding whether to pay sees "neither" before paying. It is a line the client shows, never compared, and no verifier reads it. Every Money act now finds its text. The closing pointer's line is in his words. Where a cMIP gives no translation of its parameters, the line says `no translation given`. The template is still 25 lines.

## What H4 changed

**By answer** (the companion, section 2.1; COUNTED): 21 of 21 written. 13 by a change in the section (1, 3, 4, 5, 7, 10, 11, 12, 14, 17, 18, 19, 21); 8 standing as H3 wrote them (2, 6, 8, 9, 13, 15, 16, 20); none listed instead. Answer 5 went against H3's lean, as the lead wrote it; answer 1 withdrew the lead's "closes agreement X".

**By line**: **0 added, 10 changed, 0 dropped**; 15 unchanged. The changed lines: C3 (a separator, after the stranger), C5 (the closing pointer in his words; a fork of two invoice ends, beside), M1 (the comparison; the receipt's form no longer listed), M2 (rule 16's bound), A2 (Money's `for` and `under`, once common), A3 (where a dissolution stands; met or not met beside the body's D1), A6 (a receipt's unit listed; a space before the unit), A7 (the keepers' socket; `none` alone), D3 (`Money 17`), D5 (`no translation given`). **The template's lines by layer: 25**: common 5, Envelopes 5, Money 3, Agreements 8, Development 4 (the same as H3).

**Paragraphs and tables**: the routes table's four Money rows each have a route now (no "none today" left for Money); the blocks and matching paragraphs gain A8 against A1's entry, a D group no block names shown, and the comparison shown, not compared; the declarations sentence names the custody declaration; the "No line" list is word for word as H3 left it. The companion: scenarios 3.1, 3.5, 3.6 and 3.7 walked again, 3.8 added (an invoice serving Terms, paid to neither); "what each rewrite must add" 31 rows, 13 written (H3: 6), 2 dropped or gone. The letter [w] (P17's row a) is in draft 1's companion only, which is left as it is; no file of draft 2 holds it.

## For Agreements

1. "The keepers' socket" is named in §4.1 and §4.4, case 2; its naming in §4.2 is the lead's P17 answer, not yet in the text. A7 cites §4.1.
2. `role` still carries no "(header: …)" mark in §4.3; A8 reads it.
3. §4.2 `amount` and 5.9.2 name the unit "by fingerprint"; encoding 3's key 22 and A6 read the unit's Text act id, as Money draft 15 gives it.
4. The comparison on M1 reads the Terms' signers in `parties` and their own root: nothing to write in draft 26, as no rule is added.

## For Money

1. MO2's answer 8 (a receipt's amount in a unit named by act id) is not yet in the text; A6 shows the unit by its Text act's `mact`, listed (N5).
2. MO2's answer 6 (`text` allowed beside `serves` or `answers`): C4 reads the route by `serves` or `answers`, and `text` takes no line there (N7).
3. The comparison reads the invoice's `payee` against the Terms its `serves` names; an invoice serving an assent gets none (N1).
4. Two invoice ends for one invoice are a fork (rule 14), shown beside C5's `closes` entries; rule 15 per end is MO2's answer 1, beside, never a line.
5. M3 stays rule 8's client conformance, shown as a line.

## For the MICS

1. The section, its matching paragraph now naming the comparison (shown, not compared), A8 against A1, and where a dissolution stands among the answers beside; the matching rule is stated in "Blocks" and in the matching paragraph alike (S1).
2. `for`, `under` and `text` as fields common to every layer: A2 reads Money's once they are.
3. The forms of a keeper's identifier (encoding 3's stand-in until Identity and Envelopes give a relay its own) and of a clock's identifier.
4. The renumbering when it takes the section in (D2's number), which would reach the comparison's value `a signer A1 names` (N2).

## For the Dubsar Suite

1. The comparison in every client that shows an invoice serving Terms: `a signer A1 names`, `the agreement's own pointer` or `neither`, before paying.
2. An invoice serving a taker's assent gets no comparison (N1); with the investigation of how an agreement gives each taker an invoice.
3. `no translation given` on D5 until each cMIP's specification gives its parameters' translation, in Development's form.
4. The custody cMIP (Money's task 17), shown on D3 as `Money 17`.
5. M3 and positions from 1, as before.

## What waits on the codemeister

H3's five items for Agreements' keys are written in encoding 3 at 927ac990 (`closing_pointer` key 21, the keepers' socket key 20, `role` Statement key 12, `amount` key 22, key 10 retired). What remains for the header:

1. Money's keys: the three statements and the payee pointer, `text` included.
2. Tasks 16 and 17 in Development's table, as the lead's note on MO2's eleven gives them.
3. The keeper identifier's stand-in (encoding 3, E6), until Identity and Envelopes give a relay its own identifier.

## What needs a choice

**For the MOR lead, one batch, each with the scribe's lean** (the companion, section 6, H4's list):

1. **N1, the comparison's reach.** It covers an invoice whose `serves` names Terms; one serving an assent (3.6) gets none, and still reads like the true one. *Lean*: read through the assent to the Terms its `terms` names, as C4's route already does.
2. **N2, the comparison's words.** `a signer A1 names` shows people a line's number; the MICS may renumber. *Lean*: as written, the note's words, renumbered with the lines.
3. **N3, an agreement named as a party, or a filling's holder, as payee.** Both read `neither`. *Lean*: as written; the note names signers and the agreement's own pointer only.
4. **N4, the comparison's limits.** It says whether the payee is a signer, not which signer the words say to pay; never in a text's header, never compared. *Lean*: as written; a mismatch is the client's call.
5. **N5, a receipt's unit.** *Lean*: the Text act's `mact`, once Money writes MO2's answer 8.
6. **N6, a keeper's identifier.** Encoding 3 now gives 32 bytes, the relay operator's identity hash, a labelled stand-in. *Lean*: as written ("the form the encoding fixes"), until Identity and Envelopes give a relay's own identifier.
7. **N7, `text` beside `serves` or `answers`.** *Lean*: as written; the route is by `serves` or `answers`.
8. **S1, the matching rule stated twice.** *Lean*: one points to the other when the MICS takes the section in.
9. **The stranger's four separators** (C3 `, `; C5 a space and `; `; A6 a space; A7 `none` alone), written as every scenario already wrote them. *Lean*: as written, mechanical, for the lead to overrule.

**For Nobody, allegedly: none.** His principles answer each: "It”s often my reply “use the core differently then."" (1); "please, use my language, it was precise for a reason, to avoid falling in traps..." (2); "Are you creating rules for exceptions that are covered by logic?" (3, 7, 8, 9); "Agreed. Whatever the verifier can do alone is always best." (4); 5 and 6 rest on other texts (Money's answer 8; Identity's and Envelopes' rewrites).

## The check

By script, kept in the scratchpad, outside the repository; COUNTED (the companion, section 7). The twenty-one: 21 written, 0 listed. Tracing: 23 of 25 lines pass; 2 explained (C3's `type`, which Envelopes draft 12 names without a field name; D5, resting on draft 26's "One cMIP per socket, with its parameters" and a Development "must add" row). No line the "no line" list names, the list unchanged. No line with no byte but D5, as explained. Quotations: every span of 20 characters or more found word for word (section 6, companion 191, this report checked with them). Nothing forbidden; in this report, two hexadecimal hashes in full, the hashes below, and three shortened, as the hashes' check cites them. Only draft 2's three files touched since 565b793d; draft 1 untouched. **The standing check**, human words in the template and the least form, listed: payee, paid, receiver, refund route, price, payer, you, your, agreed, signed, closes, contested, claims, none, empty, and, new, neither, the agreement's own pointer, no translation given, custody.

**The stranger** wrote both sides of both scenarios from draft 2 alone and stopped at 11 places: 4 fixed with no choice (C3's, C5's and A6's separators; A7 with no keeper), 4 listed (L6 as answered, N3, N4, S1), the rest no fault (the companion's "(listed)", each cMIP's specification, the MICS's forms, `role` in a named signer's assent, C1's status, the specification's route, the words beside the closing pointer).

## The counts

Commits: 4 before this report (stages 1, 2, 3 and the check's quotation), 1 with it. Section: 129 lines, 25 template lines; 10 changed, 0 added, 0 dropped. The twenty-one: 21 written, 0 listed. Companion: eight scenarios (3.9: "match" 38, no byte, form or key today 7, not in the header 5, shown not compared 6); H4's list 8 (N1 to N7, S1). Lists: Agreements 4, Money 5, the MICS 4, the Dubsar Suite 5, the codemeister 3. Questions for the MOR lead 9; for him 0.

## The hashes

Of `docs/header/header-section-draft-2.md`, computed last, after every other edit of it:

- **The tagged hash**, by the core library's `Spec::mir_file_hash`, run from a scratch crate on the file, as H3 ran it (the same binary gives H3's file `f66f662388e1333b…`, Money draft 15 at 50dc49b6 MO2's `4a04c0cb132a7a5b…` and draft 26 at 927ac990 P17's `ff4f47006e1dad12…`): `d1884b62c6440966a288639b3ff5c1103e3b664a4bbc1b8fbf47cfe483f15b86`.
- **The plain sha256**, `sha256sum header-section-draft-2.md`: `7c73a115a2894451f38029a870b572ee367d51cc8876fab5e92aa974725bd0d7`.
