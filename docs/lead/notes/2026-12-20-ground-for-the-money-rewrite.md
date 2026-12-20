# Ground for Money's rewrite (the lead's, 20 December)

*The lead's. His decisions are in `docs/decisions.md`, quoted there; nothing here is his unless quoted. The method is his of 17 December, 19:46 ("Sounds sound"); Money follows the frame, Identity, Text and Envelopes in `docs/mir/next/`. His line on how for Money is put to him with this note and is not yet agreed. Same shape as the four ground notes before it.*

## What is different about Money

Money has no code of its own that matches its text: `core/src/money.rs` is of an older draft (obligations, claims, releases, a price tag) and is not a source. The bytes are fixed only as far as the current chapter's field tables fix them: the fields of each act, which are required, what each holds, which rule reads it. Those tables are given as data. The type numbers, the keys and the vault entry's form are "the encoding's", open, and stay open: the session writes the formats field by field as the data gives them and marks the numbers open once, in §6. The codemeister fixes the bytes with the chapter once it is approved, in the session on Money's byte format that was already planned.

## What the session is given, and nothing else

1. **The new frame, Identity, Text and Envelopes**, `docs/mir/next/MIR.md`, read whole. Money is written in the frame's words and under its answers; nothing the frame or the chapters before it say is said again.
2. **The ledger's decisions that touch Money**, each read whole (below), and any other entry of `docs/decisions.md` whose heading or text names Money, a payee pointer, an invoice, a receipt, an invoice end, a payer or payee, a rail or rail Module, the vault, the two pots, routing, custody, an amount or unit, settled, a refund, credit or debt, conversion, a price, or a disowned pointer.
3. **Money's data, as data**: `docs/mir/next/money-data.md`: seventeen rule numbers with titles, all written; the four types; the formats field by field; the three declarations; the header lines M1 to M4; the three tasks (6, 16, 17); the open values as the current chapter lists them. The session writes each rule fresh under its number and each format from its table.
4. **"For the chapters", Money's items**, from `docs/mir/next/report.md`, `report-identity.md`, `report-text.md` and `report-envelopes.md` (Envelopes' rule 23, "Money, rule 2", and the term "bare bake" among them).
5. **The warnings**, quoted at the head of the prompt, as always; Money does not carry them.

Not given: the current Money chapter (`docs/mir/MIR.md` lines 1340 to 1615); the other current chapters; every draft in `spec/`; `core/src/money.rs`; the companion; the sweep lists; the lead's notes but this one and the four ground notes before it.

## The ledger, by heading, each read whole

*His rule for the chapter:* "Ready to truly write" (the bare minimum). What a rule decides changes only where a decision in the ledger changes it; where the bare minimum would change what a rule decides with no such decision, the session stops and names it.

*What Money is:* "Money, recentred on the debt" (29 November); "Credit and debt: Money forgot credit"; "A credit shows; an unnamed giving skips MOR"; "Invoices and receipts" (30 November); "Parts of a debt are several debts"; "Obligations end, agreements dissolve"; "`receiver` and Control move to Money; what connects them stays"; "Control is gone; the core has what rebuilds it" (2 December); "We provide the sockets"; ""Who am I to decide?""; "Terms carry the price, in Money's terms".

*The payer, the payee, the pointer:* "The payer is a MOR identity tied to the payment" (12 December); "MOR stops at what it can compute: a payment to a disowned pointer is an unsettled dispute; conversion is an agreement above Money" (12 December); "The closing pointer: no longer valid, and it once existed" (28 November); "The chain signature leaves Identity; the vault stands" (the two pots, the declarations a chain key alone changes); "Why two keys; a client is published; what a thief signed and another relied on"; "The invoice's `serves` is widened; a rail that splits is Module business" (10 December).

*For an agreement:* "Only agreements are acted for; one field, `for`" and "No one acts in a person's name"; "How an agreement makes Terms is not for MOR to specify"; "An agreement is a party wherever a party can be"; his words of 14 December in "His reading of the nineteen sentences" on where money owed to an agreement lands ("Where money owed to an agreement lands is set by the rules that agreement designs… The core specifies no single way.") and on "settled" being computed, never written.

*Anchoring:* ""Anchoring" is the pointing; what is pointed at is the record" (17 December, 14:58): Money reads no anchoring; the rail's proof is the rail Module's.

*Voice:* "His reading of the nineteen sentences; the MIR is to be dry specs"; "Specs, included commentary, additional commentary".

*Earlier stints:* the entries the search in item 2 finds (the Money audit of 29 November and its answers; "An audit is research"); where two disagree, the later stands and the session says so.

## What Money holds, by section, as a list of topics only

1 Purpose. 2 Definitions (payee, payer, pointer, the two pots, rail and rail Module, amount and unit, invoice, receipt, invoice end, settled; nothing the frame defines). 3 The data each act carries: Money's own conventions; `for`; each type's format field by field, from the data; the three declarations; the header lines M1 to M4; the route to a text; line C5; matching. 4 The validity rules, by number, in the order of the numbers, each labelled where it is client conformance. 5 The three tasks (6 Payment, 16 Routing, 17 Custody), each with its question, what it accepts and produces. 6 Open technical parameters (the type numbers, keys, the declarations' kinds, the vault entry's form: the encoding's; the chapter's own name; the payment commitment; rail proof and vault-source formats; the unit's name).

## The checks, after the draft

- The compare, by a fresh Opus 5.5 subagent given the current Money chapter (`docs/mir/MIR.md` lines 1340 to 1615) and the new one: every rule, by number, found or listed as dropped with its decision; every format compared field by field with the data; every citation the other chapters make to Money (search the current `docs/mir/MIR.md` for "Money, rule" and "Money, §") still landing. Then the restore, by the frame's principle; then a second compare.
- One stranger, a fresh Opus 5.5, the new frame and the five chapters alone: (1) what an invoice, a receipt and an invoice end are and who signs each, in five sentences; (2) which pointer counts after a rotation, and what the two pots are; (3) when a debt is settled and who computes it; (4) a payment to a disowned pointer, and what is answered; (5) the five sentences it understood least.
- The hash last, plain sha256 of `docs/mir/next/MIR.md`, Money appended after Envelopes.

## Guards

No byte moves (there are none to move; the formats are written as the data gives them, the numbers open); no rule number reused; nothing of the frame or the earlier chapters said again; nothing of Agreements or Development written into Money; no anchoring; no word of his paraphrased into the MIR; no "clock", no "time", no "MICS", no "MIP", no "Control", no "obligation" as a type; no line ends in a space; nothing forbidden (keys, addresses, names). Where the bare minimum would change what a rule decides and no decision in the ledger does, the session stops and names it.
