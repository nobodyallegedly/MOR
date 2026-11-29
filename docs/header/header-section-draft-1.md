# The header: a section for the MICS, draft 1

*The scribe's session H1, 29 November 2026. A draft, for Nobody, allegedly, and the MOR lead to read; not a part of the MICS until they take it in. Rules only: why each line is there, the five scenarios, where the research differs, what each layer must add and the proposals are in the companion, `docs/header/header-section-draft-1-companion.md`. Where this draft makes a choice the ledger does not make, the row or the paragraph is marked "(proposal)" and listed there. No MIR is changed by it. The scribe's session H2, the same day, brought in his two answers and the MOR lead's twelve, each edit listed in the companion's section 8, "H2". The scribe's session P13 brought A1, C3 and A6 to draft 26 as P13 left it, listed there under "P13".*

## The header

### What the header is

**The header is the client's, never the verifier's.** It is the human translation of the bytes of the few fields a person needs in order to decide, written by a tool into the text an act finds, so that a person can compare an act's lines with that text by eye; no verifier reads it, and no answer of any MIR rests on it.

**The test for a line.** A field takes a line only where what is needed in order to decide must have the human translation of its bytes. A line with no byte behind it has no place in the template.

**Which acts.** Every act of Envelopes, Money, Agreements and Development MUST have a way to find its text, a Text act, directly by a field or through the act it names (the routes, below). Acts of Identity and of Text find no text, and carry no header lines. Until a layer's rewrite gives an act type its route, this rule is unmet for that type, as the routes table shows.

**One template.** The template below is the one form of the header for every MIR. An act's header is the lines the template gives the fields that act carries, and no others.

### The template

Each line is one row: its name as it is written in a text; the field it translates, by layer, act type and field; whether it is a **statement** (a value shown) or a **pointer** (a fingerprint shown, naming what the row says); when an act carries it; and the form its value is shown in. A pointer is shown in the forms of "Written for people" (`mid`, `mact`, `mspec`, `mwork`). A value is shown in the core's names only: never a human word for what acts amount to. An amount is shown in Money's terms. Where a row says "wherever present", an act whose field is absent carries no such line.

**The common lines**, for every act of the four layers:

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| C1 | `act` | the act's own act id, computed from its outside (Envelopes, "The act") | pointer: the act | always | `mact`; in a text, the line opening the block, `act` and its number (the bytes of the words' header), which says which act the block is for and is not itself compared |
| C2 | `signer` | every act: outside, field 0, `signer` | pointer: the identity that signed | always | `mid` |
| C3 | `kind` | every act: inside, field 0, `spec`, and field 1, `type`; an Agreements Statement: `kind` | statement | always | the layer's name and the act type's name, as its MIR names them; for a Statement, `Agreements, Statement`, then its kind: `assent`, `counter_signature`, `contest` or `resolve`, or `under` and the cMIP of a K7 kind; where `spec` names a cMIP's act type, that cMIP and the type's number |
| C4 | `text` | the field of the act's route (the routes, below) | pointer: the Text act the act finds | always | `mact`, with `directly, by` and the field, or `through` the act and `by` the field; in a text, the text itself is written `this text`, since its own act id is computed over the header |
| C5 | `chain` | each field of the act that names an act it stands on, as the chain's own table below lists them | pointer: each act named, with the field | wherever one of those fields is present | `mact` for each entry, after its field's name; an entry of `closing_pointer` written `no longer valid`, an entry of `relies_on` written `relied on` |

**The chain's fields** (proposal), for line C5:

| Layer | Act type | Fields |
| --- | --- | --- |
| Money | Settlement receipt (type 2) | field 5, `fulfils` |
| Money | Payment claim (type 3) | field 4, `fulfils` |
| Money | Obligation (type 1) | field 4, the agreement it arises from |
| Money | Creditor's release (type 4) | field 0, the obligation it ends |
| Money | Price tag (type 5) | field 0, the bake it prices |
| Agreements | Terms | `relies_on`, `closing_pointer`, `envelope_at` |
| Agreements | Statement | `terms`, `relies_on`, `settlement`, `resolves`, `continues` |
| Development | a specification | field 8, predecessor |

A field of the signer's own line (`prev`, `previous`) and a reference (`refs`) are never entries of C5.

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
| M1 | `receiver` | the field that names who is paid, whichever layer holds it: Money, Payee pointer (type 0) field 0, Obligation (type 1) field 1, Settlement receipt (type 2) field 3, Payment claim (type 3) field 2, Price tag (type 5) field 5; for Terms, the field the Money rewrite gives (today Agreements' Terms key 10, `receiver`, which no rule of draft 26 reads) | pointer: the identity paid | wherever present | `mid`; for Terms naming a party by position, `party` and its position, then the party's `mid` or root |
| M2 | `refund route` | Money, Payment claim (type 3), field 7; and the field Money's rewrite adds on the pipeline's side (the lead's answer 4) | statement, with a pointer: the rail Module | wherever present | `exists, through` and the rail Module's `mspec`; never that a refund will be made |

**Agreements' lines:**

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| A1 | `parties` | Agreements, Terms, `parties` | statement: the list, in its order, with pointers inside | always on Terms | for each party, `party` and its position, then one of: `signer` and its `mid`; `spot`, and `under` and the cMIP of its spot, what the spot asks being that cMIP's parameters (K5), shown through the spot's D group; or `agreement` and its root, `mact` |
| A2 | `for` | Agreements, Statement, `for` and `under` | pointer: the signer or the agreement in whose name the act is signed, and the Terms that give the power | wherever `for` is present | the signer's `mid` or the agreement's root, then `under` and the Terms' `mact`. It states the claim only: whether the signer acts for it is the verifier's answer, shown by the client beside the line and never written in a header |
| A3 | `ending` | Agreements, Terms, `condition` | statement, with a pointer: the cMIP | always on Terms | `conditions exist under` and the cMIP's `mspec`; or `empty`. Never what the conditions are. A client may label `empty` with the default, marked "by default", beside the line |
| A4 | `clock` | Agreements, Terms, `clock` | pointer: the clock | wherever present (proposal) | the clock's identifier, in the form the layer that gives clocks fixes |
| A5 | `envelope` | Agreements, Terms, `envelope` | pointer: the bake the Terms are for | wherever present | `mact` |
| A6 | `amount` | Agreements, Terms, `amount`, an optional field of Terms, in Money's terms (draft 26, §4.2, 5.9.2); and, written also from Money's amounts (the lead's answer 3), Obligation (type 1) field 2, Settlement receipt (type 2) field 4, Payment claim (type 3) field 3 | statement: the price; on Money's acts, the amount | wherever present | Money's `amount`: its value in the unit's smallest part, then the unit's `mspec` |
| A7 | `keepers` | Agreements, Terms, `keeper`, and the socket beside it (task K9) | pointers: each keeper, and the cMIP | wherever `keeper` is present | each keeper's identifier, in the form the encoding fixes, separated by `; `; then `; at how many: under` and the cMIP's `mspec`, or `; at how many: empty`. The number itself is in the cMIP's parameters, which no line shows |

**Development's lines: every cMIP an act uses.** For each cMIP an act names by fingerprint, in one of the fields below, the act carries the lines D1, D3 and D4, as one group, the groups in the order of the fields listed here (proposal); D2, a name line, is withdrawn (H2): a cMIP's fingerprint is its MOR name. A field names the cMIP's Development act, whose route reaches its text (the lead's answer 2). The fields: in Agreements' Terms, the socket of `body` (task K1), `completion` (K2), each entry of `powers` (K3), `condition` (K4), the spot of each role in `parties` (K5), and the socket beside `keeper` (K9); in a Statement, `kind` where it names a cMIP (K7); in every act, inside field 0, `spec`, where it names a cMIP.

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| D1 | `cmip` | the field of the act that names the cMIP's Development act, as listed above | pointer: the cMIP, by its fingerprint, which is its MOR name | for each cMIP named | `mspec`, then `in` and the field's name |
| D3 | `tasks` | the cMIP's specification, Development, field 2, the tasks it fills | statement | for each cMIP named | each task, as the layer's name and the task's name in that layer (proposal: `Agreements K4`); every task it declares, not only the one it is named for |
| D4 | `fee` | the cMIP's specification, Development, field 7, its fee | statement | wherever the specification states a fee | the rate (millionths of each payment, or an amount in Money's terms) and who is paid (absent: the creator) |

**A specification's own act** carries one D group for itself (settled: the lead's answer 12), its D1 written `this act`.

**No line.** The template never carries a line for any of these: whom an act is addressed to (`to`); a title, or any name of an act; the payer, or a gift; a referral; the version a purchase names; any act of Identity, or any of its fields; what a payment fulfils, a settlement or a closing pointer, as lines of their own (each is an entry of C5); the grantee of a grant; an agreement's authors (`authors`), which stay in the bytes; a cMIP's author, its text, or a name of it apart from its fingerprint; whether an act is valid, the latest, ended or anchored; what the words mean; a human word for what acts amount to (an offer, a sale, a subscription). A vault's limits take no line in this draft (proposal): Money's rewrite gives the grammar for them first.

### The bytes of the words' header

**The words' header is lines inside the text.** A text that acts are to find carries its header as lines of its own canonical text, written by a tool from the bytes of every act the text is used for, directly or indirectly. A header MUST NOT be written by hand: a tool writes it, from bytes, and from nothing else.

**Text first.** The text is published first, and the acts that find it after, each pointing back to it. The software prepares, from what the person asks, every act beneath the request, writes the text with its header from their fields, publishes the text, then the acts that point to it.

**Blocks.** The header holds one block for each act the software prepares with the text, the acts that point to it right after it is published. An act made before the text is named in the lines of a block by its fingerprint. Every act made after the text and not prepared with it has no block of its own (settled: the lead's answer 8): its lines but C1 to C5 are compared with the block of the act through which it reaches the text, and its common lines are shown, not compared. Two blocks of one kind whose `signer` is `to come` are told apart by their `for`.

**The least form** (proposal), for a tool and a reading eye:

1. The header is the first lines of the text: a line `MOR header`, then the blocks, then a line `MOR header end`, then one empty line, then the words.
2. A block opens with a line `act` and its number, counting from 1 in the order the acts are published. That number stands for the act, which has no act id yet.
3. Every other line is the line's name, a colon, one space, and its value, in the template's form: `signer: mid1…`.
4. A block's lines are in the template's order: C2 to C5, then Envelopes', Money's and Agreements' lines in their tables' order, then one D group (D1, D3, D4) for each cMIP. A line whose field the act does not carry is left out.
5. Entries of a list are separated by `; `. A value that names an act of another block is written `act` and that block's number. A value the tool cannot know from bytes when it writes the text (the signer of an act made for an agreement, where the agreement's power decides who signs) is written `to come`.
6. Every line is canonical text (Text): no tab, no space at the end of a line.

### The routes

Each act type of Envelopes, Money, Agreements and Development finds its text as its row says. Where a row says "none today", its layer's rewrite adds the field that gives it one; no field is added by this section. How a verifier answers an act whose fields reach no text, or whose route runs through an act it does not hold, is each layer's rewrite's, which states its acts' routes (the lead's answer 10), listed in the companion.

| Layer | Act type | How it finds its text | Where there is none today, the field to add |
| --- | --- | --- | --- |
| Envelopes | Bake (type 0) | none today | a field naming its text, by act id (the bake's) |
| Envelopes | Key delivery (type 1) | through the act it names, field 0 (the act whose key it is, or the bake) | |
| Envelopes | Encryption key (type 4) | none today | none: read as Identity's, it finds no text (the lead's answer 5) |
| Envelopes | Vow (type 5) | none today | none: the type leaves Envelopes in its rewrite |
| Money | Payee pointer (type 0) | none today | a field naming its text, by act id |
| Money | Obligation (type 1) | through field 4, the agreement it arises from, where present | where field 4 is absent, a route the rewrite gives |
| Money | Settlement receipt (type 2) | through field 5, `fulfils`, the act it follows (the Terms it read, once Money writes it) | |
| Money | Payment claim (type 3) | through field 4, `fulfils`, as the receipt | |
| Money | Creditor's release (type 4) | through field 0, the obligation it ends | |
| Money | Price tag (type 5) | through field 0, the bake it prices, once the bake has its field; field 1 names a publication, which draft 26 has not | |
| Agreements | Terms | directly, by `body` | |
| Agreements | Statement | through `terms`, the Terms it is made within | |
| Development | a specification (today a bake under the Development MIR's media spec, its text inline in field 9) | none today | a Development act type naming its specification's Text act, by act id; a socket names that act, whose route reaches the text (the lead's answer 2) |

### Client conformance: matching

*Client conformance.* A client that shows an act with its text compares each line the act's bytes give, by the template, with the text's header, line by line, by value (a pointer by the fingerprint it shows, whatever is written beside it, such as a party's position): with the block of that act, which is the block whose `kind` is the act's, whose `signer` is the act's or written `to come` (then, whose `for` is the act's), and whose act finds this text by its route; or, for an act with no block, with the block of the act through which it reaches the text, each of its lines but C1 to C5 against the line of the same name there, its common lines shown and not compared; so the Terms' `amount` is compared with what is paid (the lead's answer 3). It shows each line as matching or not matching, and a line the header does not hold, or holds as `to come`, as not in the header. What a client does on a mismatch is its own decision: a good client refuses the act, labels it "not matching" and makes it non-actionable. No verifier can check this: what a client showed a person leaves no act.
