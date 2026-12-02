# The header, draft 2: the report of the third pass

*The scribe's session H5, 2 December 2026, to the MOR lead and Nobody, allegedly. A record of work, not a decision: nothing in it is chosen. Beside `docs/header/header-section-draft-2.md` (the rules) and `docs/header/header-section-draft-2-companion.md` (why, what changed, the eleven scenarios, what each rewrite must add, the listed choices, the check, the stranger). The second pass's report (H4) is in this file's history at 54e5566a, the first pass's (H3) at 565b793d. Draft 1's files are untouched.*

**The wish** (Nobody, allegedly, 26 November, 16:46): "We need to change the current wish to updating the core after the findings"

**His warning** (28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

**His test** (29 November, 09:48): "what is needed in order to decide must have the human translation of the bytes"

**His decisions behind this pass**, each read whole in `docs/decisions.md` on main: "No one acts in a person's name" ("Agreed. Grants can be built with safer mechanics elsewhere"); "Only agreements are acted for; one field, `for`" ("I’d make it agreement only, with the under still needed?"); "The direction of the relationship" ("So the MICS only need to add the direction of the relationship"); "The receiver line" ("Absolutely. So, impersonators have a tougher game to play"); "Delegation's two homes; don't mess with identity" ("Something tells me… don’t mess with identity").

## In plain words

Since the header's last pass, Nobody, allegedly, decided two things that reach it: no one acts in a person's name, and only agreements are acted for, through one field, `for`. So the `for` line now names the agreement an act is made for, in whose name it claims to count, never a person and never "you" of whoever signed it; beside the claim, a client shows the verifier's answer, valid naming the cMIP, or shown, and where Money and Agreements both answer, two answers, never one. The MOR lead answered the last pass's nine questions, and DubWeb reread draft 2 and found eight things. This pass writes all of it in, and brings every line to Agreements draft 26 at bbcdb0a0 and Money draft 15 at 31cdcbf0, and nothing else. The visible changes for a person: an invoice's `your signature` line says what the bytes say (serves an act you signed, serves Terms you assented to, serves nothing you signed) and never "you agreed to this", which anyone could make a line say; the receiver line's comparison now reaches a taker's invoice through their assent, so an impersonator's invoice reads `neither` there too, and its value names no line number; a receipt's amount is shown, not compared, so a receipt that brought less than the price is no longer labelled "not matching", and settled or not settled stands beside it as Money's; a power may be for another layer's act, an invoice among them; a payer sees `dissolved` beside an invoice of a dissolved agreement before paying. Identity's acts carry no lines: a note, nothing more. The template is still 25 lines. Three scenarios are added, the ground's three screens: a taker about to assent, a payer reading an invoice made for an agreement, a receipt that does not meet its invoice.

## What H5 changed

**By item** (the companion, section 2.1; COUNTED): H4's nine, 9 answered: 8 written, by a change or as H4 left them (1, 2, 3, 4, 5, 6, 7, 9), 1 held (8, S1: "one points to the other when the MICS takes the section in"); answer 2 went against H4's lean, as the lead wrote it. The ground's five from the texts since: 5 written, 3 with a listed part (`under`, the word kept before a cMIP; the claim's M3 case; `dissolved` as what the client shows). DubWeb's eight: 8 taken as leaned, 7 written in the section, 1 a note (Identity).

**By line**: **0 added, 7 changed, 0 dropped**; 18 unchanged. The changed lines: C4 (`none` where an act's type has no route today), M1 (the comparison through an assent to its Terms; `a signer the Terms name`), M3 (`serves an act you signed`, `serves Terms you assented to`, `serves an act made for` an agreement, `serves nothing you signed`), A2 (`for` alone, the agreement's root; never a person, never `you` of its signer; the answer beside; two answers, never one; Money's `for` translated now), A6 (a receipt's shown, not compared; the unit by act id), A7 (the keepers' socket cited to §4.2), D1 (the pair sort as a layer's name and the act's). **The template's lines by layer: 25**: common 5, Envelopes 5, Money 3, Agreements 8, Development 4 (the same as H3 and H4).

**Paragraphs and tables**: "Which acts" says once where a tool reads an act's layer (the inside's field 0); the blocks and matching paragraphs add a receipt's A6 to the lines shown, not compared, M3's values, the comparison's reach and value, "shown, naming the agreement" among the answers beside, two answers beside A2, and `dissolved` beside an invoice of a dissolved agreement. The chain's table, the routes table, the least form and the "No line" list are word for word as H4 left them. The companion: scenarios 3.1, 3.3, 3.6, 3.7 and 3.8 walked again, 3.9 to 3.11 added; "what each rewrite must add" 39 rows, 17 written (H4: 31 and 13), with the MICS's sentences for `for` and the direction among its rows, and Identity's note. The word "under" is in no line's value where it translated the field; it stands before a cMIP's fingerprint in C3, A1 and A3 (A3's is his: "condition exist under cMIPx"), as DubWeb's finding 5 leans (question 3).

## For Agreements

1. `for` alone, never a person (§4.3, 5.1.2, 5.6.1(b), 5.6.3), the pair sort (§4.1, §4.2) and the stated where for an act of another layer (5.8.2) are written at bbcdb0a0; A2 and D1 read them. Nothing of P18's nine was needed by a line.
2. The answer word where an act of another layer carries `for` and the Terms give no power of its type: §3.6 gives valid and not valid for checks under a socket only; 5.6.1(b) asks a power; the lead's P18 answer 3 makes such an act the agreement's only under one. What a client shows beside A2 there waits on Agreements' word (the companion, 3.8's [IA]; H5's list, Q5).
3. `role` still carries no "(header: …)" mark in §4.3; A8 reads it (as H4 listed).
4. The comparison reads the Terms' signers in `parties` and their own root, now also through an assent's `terms`: nothing to write in draft 26, as no rule is added.
5. Draft 26's §2 still names "Money, draft 14" and 5.13.2 reads the payment as before MO3 (P18's question 6): no line of the header rests on either.

## For Money

1. `for` alone on the four acts, the payee pointer's `for` row, and Money answering shown, naming the agreement (rules 4, 5, 7, 14, 15) are written at 31cdcbf0; A2 translates Money's `for` now, as Money's own field until the MICS gives it ("Open technical parameters"; MO3's "For the header", 1), where H4 wrote "once the MICS gives them" (question 2).
2. The receipt's amount in a unit named by act id (the receipt's `amount` row, MO2's answer 8) is written: A6's "(listed)" is gone.
3. A receipt's A6 is shown, not compared; settled or not settled (rule 15) and closed, not settled (rule 14) stand beside it: the companion's 3.11.
4. M3 reads rule 8's client conformance in three values that say what the bytes say; "you agreed to this" is gone. Rule 8's words, "whether it serves an act that user signed, and which", are M3's ground.
5. MO3's seven: none needed by a line; rule 7's rewording (MO3's 3, "whose `for` names the root its `payee` names") would change no line.

## For the MICS

1. `for` as the one field common to every act, naming an agreement by its root; `under` no field; `text` with it (the companion, section 4, the MICS's rows). A2 reads Money's `for` as Money's own until then.
2. The direction sentence, once for every layer, starting above Identity: draft 26 states Agreements' side (§2, **The direction**) and Money its own (Dependencies; rule 4); the header shows both layers' answers beside A2 as two, never one.
3. "Shown" as the answer word of a layer for what rests above it, among the words a client shows beside a line.
4. As H4 listed: the section, its matching paragraph; the forms of a keeper's and a clock's identifier; the renumbering when it takes the section in, which no longer reaches the comparison's value (N2, "a signer the Terms name").
5. S1, held: the matching rule stated twice, in "Blocks" and in the matching paragraph, in the same words; one points to the other when the MICS takes the section in (the lead's answer 8 to H4's nine).

## For Identity

The note, nothing more: acts of Identity carry no header lines ("Acts of Identity and of Text find no text, and carry no header lines"), by his "Something tells me… don’t mess with identity". So a succession, a recovery or a change of key, the acts where a person can lose an identity, have no human translation by this section's rule; whether they should have one, and in what form, is for Identity's writing, which starts from that line; until then the Dubsar standard carries those screens (DubWeb's reread, finding 7, as the lead leaned). Nothing is written.

## For the Dubsar Suite

1. M3's three values in every client that shows an invoice to its reader: `serves an act you signed`, `serves Terms you assented to`, `serves nothing you signed`; never "you agreed to this". The fourth, `serves an act made for` an agreement, is listed (question 1).
2. The comparison on an invoice serving a taker's assent, read through to the Terms (N1): `a signer the Terms name`, `the agreement's own pointer` or `neither`, before paying; the words name no line number (N2).
3. A receipt's amount shown, not compared, with settled or not settled beside it as Money's (DubWeb's 1): no honest receipt reads "not matching".
4. Beside an act made for an agreement, two answers, each its layer's: Money's shown, naming the agreement; Agreements' valid naming the cMIP, or not valid. A client that reads Money alone shows shown alone.
5. `dissolved` beside an invoice whose `serves` reaches Terms of a dissolved agreement, before paying.
6. The layer of an act read from the inside's field 0 for every act, those with no C3 among them (DubWeb's 8); C4 `none` for a bake or a specification today (DubWeb's 4).
7. A power's sort that names Money's invoice, shown on D1 as `Money, Invoice`: the open-offer power DubPay investigates.
8. As H4 listed: `no translation given` on D5; the custody task as `Money 17`; positions from 1.

## What waits on the codemeister

1. Money's keys: the three statements and the payee pointer, `for` and `text` included, no key for `under` (MO3's list).
2. Encoding 3: Statement key 5, `under`, retired; E11's `who` to `[2, root: hash]` only; E14, the pair form of a power's sort and how the checker tells it from a K7 kind's bare hash (P18's list). D1 writes the pair as a layer's name and a type's name; how the pair's bytes name the layer (its specification by its Text act id) is theirs.
3. Tasks 16 and 17 in Development's table (the lead's note on MO2's eleven).
4. The keeper identifier's stand-in (encoding 3, E6), until Identity and Envelopes give a relay its own.

## What needs a choice

**For the MOR lead, one batch, each with the scribe's lean** (the companion, section 6, H5's list; questions 10 and 11 the stranger's, section 8):

1. **Q1, M3's fourth value.** Where the act an invoice `serves` carries `for`, the lead's three values do not fit: "serves an act you signed" says "you" of a signer who signed for an agreement (draft 26, 5.6.3), and "serves nothing you signed" denies the bytes. The section writes `serves an act made for` and the agreement's root, marked "(listed)". *Lean*: as written, the fourth value from 5.6.3 and the lead's own "the words say what the bytes say".
2. **Q2, A2 on Money's acts now.** H4 wrote A2 from Money's `for` "once the MICS gives them as fields common to every layer"; H5 translates it now, Money's own field until then (31cdcbf0, "Open technical parameters"; MO3's "For the header", 1), since the ground's second screen needs the line on an invoice today. *Lean*: as written.
3. **Q3, the word "under" before a cMIP.** Kept in C3 (a K7 kind), A1 (a spot) and A3 (`conditions exist under`, his "condition exist under cMIPx"), gone from A2; the ground's "leaves A2, C3, A1 and A3 wherever it translated the field" read as DubWeb's 5 leans ("keep the word for cMIPs only"). *Lean*: keep; in those three it never translated the field.
4. **Q4, S1 held.** The matching rule stays stated twice, in the same words. *Lean*: as the lead answered, one points to the other when the MICS takes the section in; nothing now.
5. **Q5, beside A2 with no power of that type.** An act of another layer made for an agreement whose Terms give no power of its type (3.8's [IA]): no check under a K3 socket exists, so neither valid nor not valid is said (§3.6), and 5.6.1(b) and the lead's P18 answer 3 leave it counting in no name, in no answer word. The section writes the answer for the case with a power and nothing for the case without. *Lean*: Agreements' to word (its list, 2); the header shows whatever word it gives, beside, as the verifier's.
6. **Q6, `dissolved` as "it shows".** Written as what the client shows, not a MAY, from the lead's "what a payer sees before paying", marked the lead's, to check. *Lean*: as written; a stated cost's remedy that a MAY would not give.
7. **Q7, DubWeb's reverse case.** "an invoice that `serves` Terms the reader assented to but did not publish", which DubWeb left open, is read as the lead's second value, `serves Terms you assented to`: 3.1's [I] after [AY] and 3.8's three invoices read so. *Lean*: closed by the lead's wording; nothing more to write.
8. **Q8, a receipt's A6 with a block of its own.** Shown, not compared, "whatever block it is read against", also where a receipt was prepared with the text, a case no scenario has. *Lean*: as written; one rule for the line.
9. **Q9, C4's `none`.** It reaches a bake and a specification today, the routes table's "none today"; an act of Identity or Text has no C4 at all. *Lean*: as written, as A4 writes `none`.

10. **Q10, a receipt's `rail` and `proof`** (the stranger's). They take no line, by "An act's header is the lines the template gives the fields that act carries, and no others", and the "No line" list, kept word for word, does not name them. *Lean*: as written; the list names what was asked for and refused, not every field without a line.
11. **Q11, D1's separators** (the stranger's). On a power whose sort is a pair, `, ` serves three times in one line (`in powers, entry 1, sort Money, Invoice`). *Lean*: as written; the words `in` and `sort` tell the parts apart, as every scenario writes them.

**For Nobody, allegedly: none.** His principles answer each: "please, use my language, it was precise for a reason, to avoid falling in traps..." (1, 3, 7); "Are you creating rules for exceptions that are covered by logic?" (4, 8, 9, 10, 11); "Agreed. Whatever the verifier can do alone is always best." (5, 6); 2 rests on Money's text at its version and MO3's reading.

## The check

By script, kept in the scratchpad, outside the repository; COUNTED (the companion, section 7). The two texts read were checked first: `draft-26.md` at bbcdb0a0 and `MIR-money-draft-15.md` at 31cdcbf0 have the sha256 the ground names. H4's nine and DubWeb's eight: 22 markers found in the section by their wording; S1 held (question 4); M3's `for` case marked "(listed)" (question 1). No "under" where it translated the field: A2 holds none; the five left stand before a cMIP's fingerprint (C3, A1, A3, A7) or in prose (the routes table). No "you agreed" in any line of the section; in the companion 8, each a record of what was corrected. Tracing: 25 of 25 lines by field name; every rule and section of draft 26 cited found at bbcdb0a0, every Money rule at 31cdcbf0. No line the "no line" list names, the list unchanged. No line with no byte but D5, explained as H4 explained it. Quotations: 283 spans of 20 characters or more found word for word (two fixed before the count, a first letter and a cut at an ellipsis). Nothing forbidden; in the companion, six hexadecimal hashes in full, the texts' sha256 as the grounds cite them; in this report, two in full, the hashes below. Only draft 2's three files touched since 54e5566a; draft 1 untouched; no MIR, code, vector, byte or key. **The standing check**, human words in the template and the least form, listed: payee, paid, receiver, refund route, price, payer, you, your, signed, assented, serves, made for, claims, claims to count, closes, contested, none, empty, neither, the agreement's own pointer, no translation given, custody, dissolved, shown, opens, locked, public, exists, to come, this text, this act; *agreed* once, in prose, in no value.

**The stranger** (a fresh Fable 5.1, given the section alone and the three screens) wrote both sides of all three: the taker's screen with every line of the Terms matching and the assent's `role` matching the spot; the payer's with `receiver: agreement [T']; the agreement's own pointer`, `for: agreement [T']` and two answers beside, the amount matching, `serves an act you signed`, and the signer shown with no verdict, "only by eye" against the parties line; the receipt's with `amount: 900 [U]` shown, the gap appearing only as Money's "not settled" beside it. It stopped at 14 places: 4 fixed with no choice (C3's `, ` before a kind; "and" means one space, a part in backquotes is literal; a receipt's M1 compared by the identity's fingerprint; 3.11's "closed" made Money's fact, not an answer), 2 listed (questions 10 and 11), the rest no fault (the MICS's forms; the clock's and a keeper's identifier; the Text act's block number; C1 before signature; the answers the scenario did not give; the route through a block-less act; the scenario's own gaps). The four sentences it understood least are quoted in the companion, section 8; none changed but the receipt's M1.

## The counts

Commits: 3 before this report (stages 1, 2 and 3), 1 with it. Section: 129 lines, 25 template lines; 0 added, 8 changed, 0 dropped; by layer, common 5, Envelopes 5, Money 3, Agreements 8, Development 4. Items: H4's nine, 8 written and 1 held; the ground's five, 5 written, 3 with a listed part; DubWeb's eight, 8 taken, 7 written, 1 a note. Companion: 730 lines; eleven scenarios (3.12: "match" 50, no byte, form or key today 7, not in the header 6, shown not compared 14); "what each rewrite must add" 39 rows, 17 written; H5's list 11 (Q1 to Q11). Lists: Agreements 5, Money 5, the MICS 5, Identity 1 (the note), the Dubsar Suite 8, the codemeister 4. Questions for the MOR lead 11; for him 0.

## The hashes

Of `docs/header/header-section-draft-2.md`, computed last, after every other edit of it:

- **The tagged hash**, by the core library's `Spec::mir_file_hash`, run from a scratch crate on the file, as H3 and H4 ran it (the same binary gives H4's file `d1884b62c6440966…` and draft 26 at bbcdb0a0 P18's `3be8a033724cd1f4…`): `bd7ef631ac9cbc6deab0bd5e5c8d8a26f16a404244af2775d6fd2e9af74527b5`.
- **The plain sha256**, `sha256sum header-section-draft-2.md`: `7514417a79ed2fd019de86a41c36967b694c40db5ce766336f96e5fb03963ed4`.
