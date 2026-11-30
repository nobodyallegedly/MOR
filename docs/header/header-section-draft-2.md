# The header: a section for the MICS, draft 2

*The scribe's session H3, 30 November 2026; its second pass, the scribe's session H4, the same day. A draft, for Nobody, allegedly, and the MOR lead to read; not a part of the MICS until they take it in. Draft 1 (`docs/header/header-section-draft-1.md` at 96bd525e, pull request 433) brought forward by H3 to Agreements draft 26 at 6e9f0723 (pull request 292) and Money draft 15 at d0f77ae1 (pull request 509), with the items the MOR lead's ground parked for this session (`docs/lead/notes/2026-11-30-ground-for-the-header-draft-2.md`, pull request 511); by H4, with the MOR lead's answers to H3's twenty-one (`docs/lead/notes/2026-11-30-answers-h3.md`, pull request 515), to Agreements draft 26 at 927ac990 and Money draft 15 at 50dc49b6. Rules only: why each line is there, what changed from draft 1, the seven scenarios, what each layer must add and the questions are in the companion, `docs/header/header-section-draft-2-companion.md`. Where this draft writes the least of a choice the ledger and the lead's readings do not make, the row or the paragraph is marked "(listed)" and the choice is in the companion. A line marked "(the lead's, to check)" rests on the MOR lead's reading, not on words of Nobody, allegedly. No MIR is changed by it. Draft 1's files are left as they are.*

## The header

### What the header is

**The header is the client's, never the verifier's.** It is the human translation of the bytes of the few fields a person needs in order to decide, written by a tool into the text an act finds, so that a person can compare an act's lines with that text by eye; no verifier reads it, and no answer of any MIR rests on it.

**The test for a line.** A field takes a line only where what is needed in order to decide must have the human translation of its bytes. A line with no byte behind it has no place in the template.

**Which acts.** Every act of Envelopes, Money, Agreements and Development MUST have a way to find its text, a Text act, directly by a field or through the act it names (the routes, below). Acts of Identity and of Text find no text, and carry no header lines. Until a layer's rewrite gives an act type its route, this rule is unmet for that type, as the routes table shows.

**One template.** The template below is the one form of the header for every MIR. An act's header is the lines the template gives the fields that act carries, and no others.

**Positions.** A position in a list (a party among `parties`, an entry of `powers`, a rail of a payee pointer, an entry of a vault) is counted from 0 in the bytes, as the encoding counts it, and MUST be shown to people counted from 1: the bytes' position 0 is written `party 1`.

### The template

Each line is one row: its name as it is written in a text; the field it translates, by layer, act type and field; whether it is a **statement** (a value shown) or a **pointer** (a fingerprint shown, naming what the row says); when an act carries it; and the form its value is shown in. A pointer is shown in the forms of "Written for people" (`mid`, `mact`, `mspec`, `mwork`). A value is shown in the core's names only: never a human word for what acts amount to. An amount is shown in Money's terms. Where a row says "wherever present", an act whose field is absent carries no such line. Where a row says "always", the line is written even where the field is absent, with the value the row gives for its absence.

**The common lines**, for every act of the four layers:

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| C1 | `act` | the act's own act id, computed from its outside (Envelopes, "The act") | pointer: the act | always | `mact`; in a text, the line opening the block, `act` and its number (the bytes of the words' header), which says which act the block is for and is not itself compared |
| C2 | `signer` | every act: outside, field 0, `signer` | pointer: the identity that signed | always | `mid` |
| C3 | `kind` | every act: inside, field 0, `spec`, and field 1, `type`; an Agreements Statement: `kind` | statement | always | the layer's name and the act type's name, separated by `, `, as its MIR names them: for Agreements, `Agreements, Terms` or `Agreements, Statement`; for Money, `Money, Payee pointer`, `Money, Invoice`, `Money, Receipt` or `Money, Invoice end`; for a Statement, `Agreements, Statement`, then its kind: `assent`, `counter_signature`, `contest` or `resolve`, or `under` and the cMIP of a K7 kind; where `spec` names a cMIP's act type, that cMIP and the type's number |
| C4 | `text` | the field of the act's route (the routes, below) | pointer: the Text act the act finds | always | `mact`, then `, directly, by` and the field; or `through` the act the act's own route field names, `mact`, and `, by` that field, the rest of the route being that act's own line; in a text, the text itself is written `this text`, since its own act id is computed over the header, and an act of another block `act` and its number |
| C5 | `chain` | each field of the act that names an act it stands on, as the chain's own table below lists them | pointer: each act named, with the field | wherever one of those fields is present | `mact` for each entry, after its field's name and a space, entries separated by `; `; an entry of `relies_on` written `relied on`; an entry of `closing_pointer` written `closing_pointer`, the root's `mact`, then, as the claim of the Terms that carry it, in his words, `, claims no longer valid, and it once existed`: whether it dissolves the agreement it names, and where that dissolution stands, are the verifier's answers (draft 26, 5.5.4; 5.5.3, "Where a dissolution stands"), which a client MAY show beside the entry and never writes; on a Statement of kind `contest`, its entry of `terms` written `contested`. Two invoice ends that close one invoice are a fork (Money rule 14): Money's answer, which a client MAY show beside the `closes` entry of each, and never a line |

**The chain's fields**, for line C5:

| Layer | Act type | Fields |
| --- | --- | --- |
| Money | Invoice | `serves` |
| Money | Receipt | `answers` |
| Money | Invoice end | `closes`, `settled by` |
| Agreements | Terms | `relies_on`, `closing_pointer`, `envelope_at` |
| Agreements | Statement | `terms`, `relies_on`, `settlement`, `resolves`, `continues` |
| Development | a specification | field 8, predecessor |

A field of the signer's own line (`prev`, `previous`, a payee pointer's `previous` among them) and a reference (`refs`) are never entries of C5.

**Envelopes' lines:**

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| V1 | `media` | Envelopes, Bake (type 0), field 0, the media module | pointer: the media module | always on a bake | `mspec` |
| V2 | `work` | Envelopes, Bake (type 0), field 1, the work hash | pointer: the work | always on a bake | `mwork` |
| V3 | `size once unlocked` | Envelopes, Bake (type 0), field 3 | statement | always on a bake | a number of bytes |
| V4 | `locked or public` | Envelopes, Bake (type 0), field 5, the media's content key: its presence | statement | always on a bake | `locked` where field 5 is absent, `public` where it is present |
| V5 | `opens` | Envelopes, Key delivery (type 1), field 0, with field 2 | pointer: the act whose key it carries, or the bake whose media key it carries | always on a key delivery | `mact`; where field 2 is present, `the media of` and the bake's `mact` |

**Money's lines:**

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| M1 | `receiver` | the field that names who is paid: Money, Payee pointer, `payee`; Invoice, `payee`; Receipt, `paid` (the invoice end names none) | pointer: the identity paid, or the agreement | wherever present | for `payee`, the identity's `mid`, or, where it names an agreement, `agreement` and its root, `mact`; for a receipt's `paid`, the `payee` of the payee pointer it names, or the identity whose vault declaration it names, written as for `payee`, then `, through` the act `paid` names, `mact`, and `rail` or `entry` and its position. **The comparison** (the lead's, to check): on an invoice whose `serves` names Terms (listed), a client that shows it writes after the value, from the bytes, `; ` and one of: `a signer A1 names`, where `payee` names a party those Terms name as a signer; `the agreement's own pointer`, where `payee` names the agreement's root, those Terms' own act id (Money rule 4); or `neither`. It is a line the client shows, no rule: never written in a text's header, which holds the line without it, and never compared; no verifier reads it |
| M2 | `refund route` | Money, Receipt, `refund route` | statement, with a pointer: the rail Module | wherever present | `exists, through` the rail Module's `mspec`; never that a refund will be made. Whether it counts (Money rule 16: only in a receipt the payer brings in) is Money's answer, which a client MAY show beside the line and never writes in a header; rule 3's entry does not bound it, and any bound on it is the routing cMIP's (Money rule 16, task 16), never a line |
| M3 | `your signature` | Money, Invoice, `serves`, and the signer (C2) of the act it names (the lead's, to check) | statement | on an invoice a client shows to its reader; never written in a text's header, which is written before any reader is known, and never compared | `you agreed to this`, where the act `serves` names is signed by the reader (an assent, or Terms they published); `nothing you signed`, where it is not, or where the invoice carries no `serves`. The invoice's `to` takes no line |

**Agreements' lines:**

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| A1 | `parties` | Agreements, Terms, `parties` | statement: the list, in its order, with pointers inside | always on Terms | for each party, `party` and its position, a comma, a space, then one of: `signer` and its `mid`; `spot`, and `under` and the cMIP of its spot, what the spot asks being that cMIP's parameters (K5), shown through the spot's D group; or `agreement` and its root, `mact` |
| A2 | `for` | Agreements, Statement, `for` and `under`; Money, Payee pointer, Invoice, Receipt and Invoice end, `for` and `under` (Money rule 4), once the MICS gives them as fields common to every layer (the lead's, to check) | pointer: the signer or the agreement in whose name the act is signed, and the Terms that give the power | wherever `for` is present | the signer's `mid` or the agreement's root, then `under` and the Terms' `mact`. It states the claim only: whether the signer acts for it is the verifier's answer (draft 26, §5.6; for a Money act, Agreements' to answer, Money rule 4), shown by the client beside the line and never written in a header |
| A3 | `ending` | Agreements, Terms, `condition` | statement, with a pointer: the cMIP | always on Terms | `conditions exist under` and the cMIP's `mspec`; or `empty`, written only where the socket holds no cMIP. Never what the conditions are. A client MAY label `empty` with the default, marked "by default", beside the line; a default a cMIP gives itself is never so labelled. Whether the agreement is dissolved or not dissolved, with its reason ("an open obligation is not met"), where a dissolution stands ("the later of the acts that meet the ending condition and the ground K1 gives for the last obligation met; where the Terms name a clock, as anchored to it"), and whether an obligation is met or not met, are the verifier's answers (draft 26, 5.5.3), which a client MAY show beside the line in those words and never writes in a header; met or not met, the body's cMIP's answer (K1), also beside the D1 line of the body's socket (the lead's, to check) |
| A4 | `clock` | Agreements, Terms, `clock` | pointer: the clock | always on Terms | the clock's identifier, in the form the layer that gives clocks fixes; `none` where `clock` is absent. Where the Terms name a clock, an act that would dissolve the agreement counts only once anchored to it (draft 26, 5.5.5): an answer of the verifier, never a line |
| A5 | `envelope` | Agreements, Terms, `envelope` | pointer: the bake the Terms are for | wherever present | `mact` |
| A6 | `amount` | Agreements, Terms, `amount` (draft 26, §4.2, 5.9.2), one per Terms; Money, Invoice, `amount`; Receipt, `amount` | statement: on Terms, the price; on Money's acts, the amount | wherever present | Money's `amount`: its value in the unit's smallest part, a space, then the unit's `mact` (its Text act; for a receipt's, whose unit Money draft 15 gives as the rail's, listed) |
| A7 | `keepers` | Agreements, Terms, `keeper`, and the keepers' socket beside it (task K9; draft 26, §4.1, §4.4, case 2) | pointers: each keeper, and the cMIP | always on Terms | each keeper's identifier, in the form the encoding fixes (listed), separated by `; `; then `; at how many: under` and the cMIP's `mspec`, or `; at how many: empty`; `none` alone where `keeper` is absent, the keepers' socket being then absent too (draft 26, §4.1). The number is in the cMIP's parameters, shown by the cMIP's D5 line |
| A8 | `role` | Agreements, Statement, `role` | statement | wherever present | `party` and the position of the role whose spot the assent fills, among the parties of the Terms its `terms` names |

**Development's lines: every cMIP an act uses.** For each cMIP an act names by fingerprint, in one of the fields below, the act carries the lines D1, D3, D4 and D5, as one group, the groups in the order of the fields listed here; D2's number is not used, and the lines are renumbered when the MICS takes the section in. A field names the cMIP's Development act, whose route reaches its text. The fields: in Agreements' Terms, the socket of `body` (task K1), `completion` (K2), each entry of `powers` (K3), `condition` (K4), the spot of each role in `parties` (K5), and the keepers' socket beside `keeper` (K9); in a Statement, `kind` where it names a cMIP (K7); in every act, inside field 0, `spec`, where it names a cMIP. A Module (a media module, a rail Module) is shown by V1 or M2 only, with no group.

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| D1 | `cmip` | the field of the act that names the cMIP's Development act, as listed above | pointer: the cMIP, by its fingerprint, which is its MOR name | for each cMIP named | `mspec`, then `in` and the field's name; for an entry of a list, its position: `in parties, party 3`, `in powers, entry 1`; for an entry of `powers`, then `, sort` and its sort: `assent`, `counter_signature`, `contest`, `resolves`, or the K7 cMIP's `mspec` |
| D3 | `tasks` | the cMIP's specification, Development, field 2, the tasks it fills | statement | for each cMIP named | each task, as the layer's name and the task's name in that layer: `Agreements K4`, `Money 16` (the routing task, Money draft 15), `Money 17` (the custody task); every task it declares, not only the one it is named for |
| D4 | `fee` | the cMIP's specification, Development, field 7, its fee | statement | wherever the specification states a fee | the rate (millionths of each payment, or an amount in Money's terms) and who is paid (absent: the creator) |
| D5 | `parameters` | the parameters the socket holds beside the cMIP | statement | wherever the socket holds parameters | `as` the cMIP's `mspec` `reads them:`, then the translation of those bytes that the cMIP's own specification gives; where it gives none, `no translation given` (the lead's, to check); never a translation of the header's own, and never a fingerprint of the parameters. The form in which a specification gives it is Development's to add |

**A specification's own act** carries one D group for itself, its D1 written `this act`.

**No line.** The template never carries a line for any of these: whom an act is addressed to (`to`, an invoice's among them); a title, or any name of an act; the payer, or a gift; a referral; the version a purchase names; any act of Identity, or any of its fields, a vault and a routing declaration among them; what a payment answers, a settlement or a closing pointer, as lines of their own (each is an entry of C5); the grantee of a grant; an agreement's authors (`authors`), which stay in the bytes; a cMIP's author, its text, or a name of it apart from its fingerprint; any answer of a verifier: whether an act is valid or not valid, the latest, a fork, anchored, an agreement dissolved or not dissolved, an obligation met or not met, an answer relied on, set aside, an invoice settled or not settled; what the words mean; a human word for what acts amount to (an offer, a sale, a subscription).

### The bytes of the words' header

**The words' header is lines inside the text.** A text that acts are to find carries its header as lines of its own canonical text, written by a tool from the bytes of every act the text is used for, directly or indirectly. A header MUST NOT be written by hand: a tool writes it, from bytes, and from nothing else.

**Text first.** The text is published first, and the acts that find it after, each pointing back to it. The software prepares, from what the person asks, every act beneath the request, writes the text with its header from their fields, publishes the text, then the acts that point to it.

**Blocks.** The header holds one block for each act the software prepares with the text, the acts that point to it right after it is published. An act made before the text is named in the lines of a block by its fingerprint. Every act made after the text and not prepared with it has no block of its own: its lines but C1 to C5, A2 and M3 are compared with the block of the nearest act on its route that has one, a D group with the group there whose D1 names the same cMIP, and an A8 with that block's A1 entry at the position A8 names, which matches only where that entry is a `spot` (the lead's, to check); its common lines and A2, and a D group whose cMIP no group there names, are shown, not compared (the lead's, to check). Two blocks of one kind whose `signer` is `to come` are told apart by their `for`.

**The least form**, for a tool and a reading eye:

1. The header is the first lines of the text: a line `MOR header`, then the blocks, then a line `MOR header end`, then one empty line, then the words.
2. A block opens with a line `act` and its number, counting from 1 in the order the acts are published. That number stands for the act, which has no act id yet.
3. Every other line is the line's name, a colon, one space, and its value, in the template's form: `signer: mid1…`.
4. A block's lines are in the template's order: C2 to C5, then Envelopes', Money's and Agreements' lines in their tables' order, then one D group (D1, D3, D4, D5) for each cMIP. A line whose field the act does not carry is left out, but a line the template carries "always".
5. Entries of a list are separated by `; `. A value that names an act of another block is written `act` and that block's number. A value the tool cannot know from bytes when it writes the text (the signer of an act made for an agreement, where the agreement's power decides who signs) is written `to come`.
6. Every line is canonical text (Text): no tab, no space at the end of a line.

### The routes

Each act type of Envelopes, Money, Agreements and Development finds its text as its row says. Where a row says "none today", its layer's rewrite adds the field that gives it one; no field is added by this section. How a verifier answers an act whose fields reach no text, or whose route runs through an act it does not hold, is each layer's rewrite's, which states its acts' routes; Agreements draft 26 states its own (5.2.4), and Money draft 15 its own (the line closing "The data each act carries"), where a Money act lacking a required `text` is not a Money act.

| Layer | Act type | How it finds its text | Where there is none today, the field to add |
| --- | --- | --- | --- |
| Envelopes | Bake (type 0) | none today | a field naming its text, by act id (the bake's) |
| Envelopes | Key delivery (type 1) | through the act it names, field 0 (the act whose key it is, or the bake) | |
| Envelopes | Encryption key (type 4) | none today | none: read as Identity's, it finds no text |
| Envelopes | Vow (type 5) | none today | none: the type leaves Envelopes in its rewrite |
| Money | Payee pointer | directly, by `text` (Money draft 15, "The data each act carries") | |
| Money | Invoice | through `serves`, the Terms or the assent it serves; where `serves` is absent, directly, by `text` | |
| Money | Receipt | through `answers`, the invoice it answers; where `answers` is absent, directly, by `text` | |
| Money | Invoice end | through `closes`, the invoice it closes | |
| Agreements | Terms | directly, by `body` (draft 26, 5.2.4) | |
| Agreements | Statement | through `terms`, the Terms it is made within (draft 26, 5.2.4) | |
| Development | a specification (today a bake under the Development MIR's media spec, its text inline in field 9) | none today | a Development act type naming its specification's Text act, by act id; a socket names that act, whose route reaches the text |

A vault, a routing declaration and a custody declaration are declarations in Identity's declarations slot (Money draft 15): acts of Identity, they find no text.

### Client conformance: matching

*Client conformance.* A client that shows an act with its text compares each line the act's bytes give, by the template, with the text's header, line by line, by value (a pointer by the fingerprint it shows, whatever is written beside it, such as a party's position; `this text` read as the text's own act id, and `act` and a number as the act that block was matched with): with the block of that act, which is the block whose `kind` is the act's, whose `signer` is the act's or written `to come` (then, whose `for` is the act's), and whose act finds this text by its route; or, for an act with no block, with the block of the nearest act on its route that has one, each of its lines but C1 to C5, A2 and M3 against the line of the same name there, a D group against the group whose D1 names the same cMIP, an A8 against the A1 entry at the position it names, matching only where that entry is a `spot`, its common lines and A2, and a D group whose cMIP no group there names, shown and not compared; so the Terms' `amount` is compared with what an invoice asks and a receipt states was received. It shows each line as matching or not matching, and a line the header does not hold, or holds as `to come`, as not in the header. It shows M3 beside an invoice, from the bytes, for its reader, and, on an invoice whose `serves` names Terms, M1's comparison (`a signer A1 names`, `the agreement's own pointer` or `neither`), shown and not compared. It MAY show beside a line the verifier's answer that bears on it, in the words of the MIR that gives it (valid or not valid; a fork; dissolved or not dissolved, with its reason, and where a dissolution stands; met or not met; relied on, set aside; settled or not settled), marked as the verifier's, and never as a line of the header. What a client does on a mismatch is its own decision: a good client refuses the act, labels it "not matching" and makes it non-actionable. No verifier can check this: what a client showed a person leaves no act.
