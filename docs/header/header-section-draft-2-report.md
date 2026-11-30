# The header, draft 2: the report

*The scribe's session H3, 30 November 2026, to the MOR lead and Nobody, allegedly. A record of work, not a decision: nothing in it is chosen. Beside `docs/header/header-section-draft-2.md` (the rules) and `docs/header/header-section-draft-2-companion.md` (why, what changed, the scenarios, what each rewrite must add, the listed choices L1 to L20, the check, the stranger). Draft 1's files are untouched.*

**The wish** (Nobody, allegedly, 26 November, 16:46): "We need to change the current wish to updating the core after the findings"

**His warning** (28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

**His test** (29 November, 09:48): "what is needed in order to decide must have the human translation of the bytes"

## In plain words

The header is the set of lines a tool writes into a text from the bytes of the acts the text is used for, so a person can check by eye that the acts say what the text says. Draft 2 writes it again on Agreements draft 26 at 6e9f0723 and Money draft 15 at d0f77ae1. An agreement is now dissolved or not dissolved, its obligations met or not met: those are the verifier's answers, so the header never writes them, and a client may show them beside the ending line. Money's three statements (invoice, receipt, invoice end) give the receiver, the amount and the chain. An invoice shown to its reader says "you agreed to this" or "nothing you signed". A cMIP's parameters get a line in the cMIP's own translation; an assent shows which spot it fills; the clock and the keepers are always written, `none` where absent. The main thing the scenarios found: Terms no longer carry a receiver, so an invoice made after the text has its receiver compared with nothing, and an impersonator's invoice reads the same as the true one (L5).

## What draft 2 changed

COUNTED, by the companion's section 2: **3 lines added** (M3 `your signature`, A8 `role`, D5 `parameters`); **12 changed** (C3, C5, M1, M2, A1, A2, A3, A4, A6, A7, D1, D3); **0 dropped**. The template's lines by layer: **25**: common 5, Envelopes 5, Money 3, Agreements 8, Development 4 (draft 1: 22; 5, 5, 2, 7, 3). Tables: the chain's table 5 Money rows out, 3 in; the routes table 5 out, 4 in (11 act types, 5 with no route today, 2 with none in one case). "Must add": 31 rows (Envelopes 4, Money 9, Agreements 6, Development 6, the MICS 6), 6 marked written, 2 dropped or gone. Parked items: 24 rows, 22 written, 2 listed ("anchored" as a line, against his test; `resolves` as a line of its own); within written rows, the forms L1, L12 and L13 are listed too.

## For Agreements

1. The key for the assent's `role` (encoding 3, open item 25), which A8 reads.
2. `role` carries no "(header: …)" mark in draft 26's §4.3; draft 2 gives it A8.
3. Met or not met is K1's answer, shown beside A3, which translates `condition` (L19).
4. A contest's `relies_on` keeps draft 26's meaning, "relied on", while its `terms` reads `contested` (L2).

## For Money

1. The text field on the payee pointer and on an invoice with no `serves` (the lead's answer to MO1's 12), which the routes write "once Money writes it".
2. A route for a receipt with no `answers` (L14).
3. Money's `for` and `under` (rule 4) are not read by A2 (L7).
4. Rule 15's "at least that amount" against the header's comparison by value (L8).
5. A receipt's `paid` names an act; M1 reads the identity of the pointer or vault it names (L4).
6. Terms carry no receiver: where who is paid must be compared, an invoice, or the agreement's payee pointer, prepared with the text has a block (L5). M3 is Money rule 8's client conformance shown as a line.

## For the MICS

1. The section, its matching paragraph now naming the verifier's answers shown beside a line, each in its MIR's words.
2. `for`, `under` and the text field as fields common to every layer.
3. The forms of a keeper's and a clock's identifier (A4, A7; the stranger could not write them).
4. Positions: counted from 0 in the bytes, shown from 1.

## For the Dubsar Suite

1. M3, "you agreed to this" or "nothing you signed", in every client that shows an invoice (Money rule 8).
2. An invoice serving a taker's own assent, rather than the Terms, so that M3 reads "you agreed to this" (3.1, 3.6; L6).
3. An invoice or a payee pointer for the agreement prepared with the text, where who is paid must be compared (L5); whether an open invoice is how a deal offered to unknown parties asks for money is still Dubsar's investigation.
4. Each cMIP's specification giving the translation of its parameters, once Development gives the form (D5).
5. Clients showing positions from 1, and `none` and `empty` as two different things.

## What waits on the codemeister

1. `closing_pointer`'s key (encoding 3, open item 14).
2. The K9 socket's key (open item 15).
3. `role`'s key (open item 25).
4. `amount`'s key first (open item 26; DubPay's 6).
5. Key 10 (`receiver`) retired from Agreements.
6. Task 16, the routing task, confirmed as the next free number in Development's table.

## What needs a choice

**For the MOR lead, one batch, each with the scribe's lean** (the companion, section 6):

1. **L1, the closing pointer's words.** Draft 26's "claims no longer valid, and that it once existed", or the lead's "closes agreement X", `closes` being the invoice end's field too. *Lean*: draft 26's words, his own.
2. **L2, a contest's `relies_on`.** *Lean*: as written, "relied on".
3. **L3, a payee pointer's `previous`** as the payee's own line, no C5 entry. *Lean*: as written.
4. **L4, a receipt's M1** as the identity whose pointer `paid` names, then `through` it. *Lean*: as written.
5. **L5, who is paid on a later invoice**, compared with nothing; an impersonator's invoice reads like the true one. *Lean*: use the core differently: the software prepares the invoice, or the agreement's payee pointer, with the text; no rule added. The other way: compare M1 with A1's signers.
6. **L6, M3 reads only the signer of the act `serves` names**; its name `your signature`. *Lean*: as the lead wrote; a taker's invoice serves the taker's assent.
7. **L7, A2 from Money's `for` and `under`.** *Lean*: yes, once the MICS makes them common fields.
8. **L8, an amount received above the invoice's.** *Lean*: compared by value; settled is Money's answer, beside.
9. **L9, a unit shown by its Text act's `mact`.** *Lean*: as Money draft 15.
10. **L10, the nearest act on the route with a block.** *Lean*: as written.
11. **L11, a later act's D group matched by its cMIP.** *Lean*: as written.
12. **L12, D5 where a cMIP gives no translation.** *Lean*: written `no translation given`, until Development gives the form; DubWeb's fingerprint not added.
13. **L13, the power's sort on D1**, not a line of its own. *Lean*: as written.
14. **L14, a receipt with no `answers`.** *Lean*: Money adds the same text field.
15. **L15, "anchored" as a line.** *Lean*: no line: no byte of the act holds it.
16. **L16, `resolves` as a line of its own.** *Lean*: no; C5 names it.
17. **L17, a later assent's `role` never compared.** *Lean*: compared with A1's entry at that position, which must be a spot.
18. **L18, a later K7 act's D group never in the header.** *Lean*: shown, not compared, as A2.
19. **L19, met or not met beside A3.** *Lean*: beside A3 and the body's D1 line.
20. **L20, `terms` in C4 and C5; A7's inner `: `.** *Lean*: as draft 1 (its P7).
21. **H2's question 3, D2's number unused.** *Lean*: renumber when the MICS takes the section in.

**For Nobody, allegedly: none.** His principles answer each: "It”s often my reply “use the core differently then."" (5, 6, 14, 17); "Agreed. Whatever the verifier can do alone is always best." (8, 15, 19); "please, use my language, it was precise for a reason, to avoid falling in traps..." (1); "Are you creating rules for exceptions that are covered by logic?" (2, 3, 10, 11, 16, 18, 20).

## The check

By script, kept in the scratchpad, outside the repository; COUNTED; 0 failures (the companion, section 7): 25 lines each traced to a field of draft 26, Money draft 15, Envelopes draft 12 or Development draft 12, or to a "must add" row; no line the "no line" list names; no line with no byte behind it; every quotation of 20 characters or more found word for word; nothing forbidden (two hexadecimal hashes in the companion's opening, as cited, and three in this report's hashes); only the three `header-section-draft-2` files touched. **The standing check**, human words in the template and the least form, listed: payee, paid, receiver, refund route, price, payer, you, your, agreed, signed, closes, contested, claims, none, empty.

**The stranger** wrote both sides of both scenarios from draft 2 alone; it stopped at 15 places: 5 fixed with no choice (C3's Agreements names, C4's order and steps, the closing pointer's place, A1's separators, matching `this text` and `act` and a number), the rest listed (L5, L17 to L20) or blanks no line can fill today (identifier forms, D5's translations).

## The counts

Commits: 3 before this report, 1 with it. Section: 25 lines; companion: seven scenarios (3.8: "match" 28, no byte, form or key today 11, not in the header 5, shown not compared 6); listed choices 20; questions for the MOR lead 21; for him 0. Lists: Agreements 4, Money 6, the MICS 4, the Dubsar Suite 5, the codemeister 6.

## The hashes

Of `docs/header/header-section-draft-2.md`, computed last, after every other edit of it:

- **The tagged hash**, by the core library's `Spec::mir_file_hash`, run from a scratch crate on the file, as MO1 ran it (the same binary gives Money draft 15 `155a8f84516981f39f87d3ff149a27d4d1d3dbb4360c384095aff0f861ccc267`, MO1's value): `f66f662388e1333b494c0474848c9223e669588a0496b70882434e06298a160d`.
- **The plain sha256**, `sha256sum header-section-draft-2.md`: `6ad39edaa6759ba125f799c2ea047c7ebb9313155222ea99f61d6bea494dacba`.
