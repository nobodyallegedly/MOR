*Data taken from the current Money chapter of `docs/mir/MIR.md` on main (lines 1340 to 1615), as data and not as text, for the session that writes Money fresh: its rule numbers with their titles, its act types, the formats of its acts field by field (there is no code for them yet: `core/src/money.rs` is of an older draft and is not a source), its declarations, its header lines, its tasks, its open values. Rule numbers are kept because the other chapters cite them. Not a source of rules; the formats are the bytes as far as they are fixed.*

## Rules, by number and title

- Rule 1. The pointer that counts.
- Rule 2. The two pots change with different keys.
- Rule 3. Which pot: the receiver's to say.
- Rule 4. For an agreement.
- Rule 5. The payee accepts its rails.
- Rule 6. The payment cMIP is the rail Module's.
- Rule 7. Who signs an invoice.
- Rule 8. An invoice binds nobody.
- Rule 9. Checked by the rail Module's rule.
- Rule 10. A trusted party, named.
- Rule 11. Who brings a receipt in.
- Rule 12. What a receipt carries of the payer.
- Rule 13. A payment names what it answers.
- Rule 14. Who closes an invoice.
- Rule 15. Settled or not settled.
- Rule 16. The refund route.
- Rule 17. Client conformance.
- Every number from 1 to 17 is written; none is not written.

## Act types

| Type | Name | Public or private |
| --- | --- | --- |
| the encoding's | Payee pointer | public |
| the encoding's | Invoice | private by default |
| the encoding's | Receipt | private by default |
| the encoding's | Invoice end | private by default |

*The type numbers and the keys are "the encoding's": open, to be fixed with the codemeister once the chapter is written. The field tables below are the formats as the current chapter fixes them, kept as data.*

## Formats, field by field

#### Payee pointer
| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `payee` | yes | the identity this pointer is for, its signer; or, made for an agreement (rule 4), that agreement's root | rules 1, 4 |
| `version` | yes | a counter of new acts: 1, then the previous version plus one | rule 1 |
| `previous` | from version 2 | the previous payee pointer for this payee | rule 1 |
| `rails` | yes | one or more `rail`, in order of preference | rules 3, 5 |
| `text` | yes | the Text act this pointer links to, by act id (the frame, §4) | a client; no rule |
#### Vault, routing declaration and custody declaration
| Declaration | What its value holds | Read by |
| --- | --- | --- |
| Vault | `entries`: one or more entries, each a unit (its act id), a rail Module, and a `source`: what the rail Module needs to obtain a fresh receiving address (a descriptor or extended key, the key of a node that issues one, or a fixed address for rails with neither) | rules 2, 3, 5 |
| Routing declaration | `routing`: the cMIP filling the routing task (task 16), by fingerprint, and its parameters, which only that cMIP reads | rule 3 |
| Custody declaration | `custody`: the cMIP filling the custody task (task 17), by fingerprint, and its parameters, which only that cMIP reads | rule 5 |
#### Invoice
| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `payee` | yes | the identity to be paid, whose pointer and vault the payment lands in; or, for an invoice made for an agreement (rule 4), that agreement's root | rules 3, 5, 7 |
| `amount` | yes | an `amount` | rules 15, 17 |
| `to` | no | the payer it is addressed to, an identity | rules 8, 11, 16 |
| `serves` | no | the act of Agreements that makes this invoice due, by act id | rules 8, 13 |
| `text` | where `serves` is absent; allowed beside it | the Text act this invoice links to, by act id (the frame, §4) | a client; no rule |
#### Receipt
| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `rail` | yes | the rail Module that carried the payment | rules 5, 6, 9 |
| `proof` | yes | the rail's proof, as the payment cMIP and that rail Module define it | rules 9, 10, 11 |
| `amount` | yes | how much was received, an `amount`: its unit named by act id, the value the rail Module's answer states (rule 9) | rules 11, 15 |
| `paid` | yes | the pointer entry paid: the payee pointer act and the rail in it, or the vault declaration and the entry in it; or, for a payment to a refund route, the receipt refunded, which names that route (rule 16) | rules 3, 5, 16 |
| `answers` | no | the invoice this payment answers, by act id | rules 11, 13, 15 |
| `text` | where `answers` is absent; allowed beside it | the Text act this receipt links to, by act id (the frame, §4) | a client; no rule |
| `refund route` | no | a `rail`: where money owed back on this payment is to be paid; counted only in a receipt the payer brings in (rule 16) | rule 16 |
#### Invoice end
| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `closes` | yes | the invoice it closes, by act id | rules 14, 15 |
| `settled by` | no | the receipt that settled it, by act id; absent, a close without a transaction | rule 15 |
#### The header lines

## The header lines

| # | Name | Translates | Statement or pointer | Carried | Form |
| M1 | `receiver` | the field that names who is paid: Payee pointer, `payee`; Invoice, `payee`; Receipt, `paid` (the invoice end names none) | pointer: the identity paid, or the agreement | wherever present | for `payee`, the identity's `mid`, or, where it names an agreement, `agreement` and its root, `mact`; for a receipt's `paid`, the `payee` of the payee pointer it names, or the identity whose vault declaration it names, written as for `payee`, then `, through` the act `paid` names, `mact`, and `rail` or `entry` and its position. **The comparison**: on an invoice whose `serves` names Terms, or an act made within them, read through to the Terms as C4's route reads it, a client that shows it writes after the value, from the bytes, `; ` and one of: `a signer the Terms name`, where `payee` names a party those Terms name as a signer; `the agreement's own pointer`, where `payee` names the agreement's root, those Terms' own act id (rule 4); or `neither`. It is a line the client shows, no rule: never written in a text's header, which holds the line without it; shown: not a line to compare; no verifier reads it |
| M2 | `refund route` | Receipt, `refund route` | statement, with a pointer: the rail Module | wherever present | `exists, through` the rail Module's `mspec`; never that a refund will be made. Whether it counts (rule 16: only in a receipt the payer brings in) is Money's answer, which a client MAY show beside the line and never writes in a header; rule 3's entry does not bound it, and any bound on it is the routing cMIP's (rule 16, task 16), never a line |
| M3 | `your signature` | Invoice, `serves`, and the signer (C2) and `for` of the act it names, with the reader's own assents, their `terms` (Agreements, §3) | statement | on an invoice a client shows to its reader; never written in a text's header, which is written before any reader is known; shown: not a line to compare | one of: `serves an act you signed`, where the act `serves` names is signed by the reader and carries no `for` (an assent of theirs, or Terms they published, which are their assent: Agreements); `serves Terms you assented to`, where it names Terms the reader did not sign, and the reader signed an assent, with no `for`, whose `terms` names them; `serves an act made for` and `agreement` and its root, `mact`, where the act `serves` names carries `for`, whoever signed it, since such an act is made in no one's own name (the frame, §4): it shows a claim, and beside it a client shows the served act's two answers, Money's and Agreements' (the frame, §5); `serves nothing you signed`, where none of these holds, or where the invoice carries no `serves`. The words say what the bytes say, and never that the reader agreed to the invoice: `serves` is the invoice's signer's to write. The invoice's `to` takes no line |
| M4 | `amount` | Invoice, `amount`; Receipt, `amount` (its unit named by act id, its value the one the rail Module's answer states, rule 9) | statement: the amount | wherever present | its value in the unit's smallest part, a space, then the unit's `mact` (its specification). On a receipt the line is shown: not a line to compare: a receipt states what came, and whether it settles its invoice is Money's answer, settled or not settled (rule 15), which a client MAY show beside the line and never writes in a header |

## Tasks

| # | Task | Its one question | Accepts | Produces |
| 6 | Payment (through the rail Module a receipt's `rail` names: its field 5, rule 6) | How is a payment on a rail carried and proven? | the invoice answered, if any; an amount; the entry paid | how rail Modules plug in, one per rail; how a payment on a rail carries what its receipt will say (who is paid, how much, for which invoice); how a receipt carries a rail's proof; how a verifier checks it, by the named rail Module's rule: valid, invalid, pending, unknown, and the trusted party it rests on |
| 16 | Routing | Which entry does this payment land in? | the routing declaration's parameters, and the bytes the payer sees: the amount, its unit, the rail, the invoice and what it serves | one entry of the payee's pointer or vault; with no cMIP declared, the flow, by default |
| 17 | Custody | Which receipt counts after a change of the chain key? | the custody declaration's parameters; a receipt; the payee's chain as the acts held show it, before the change and after; the rail's proof or an anchoring (the frame, §3) that orders the payment against the change, where there is one | which receipt counts after a change of the chain key, for a vault |

## Open values, as the current chapter lists them

- **The keys of the three payment acts and of the payee pointer**, and the numbers of their types (§3): the encoding's.
- **The routing declaration's kind and the custody declaration's kind** in the declarations slot, of the specification `MONEY`: the encoding's.
- **The vault entry's form**: the encoding's.
- **The specification an act of Money names** (`MONEY`, §3): this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text.
- **The payment commitment**: whether a payment on a rail carries one hash over the payee, the amount, the invoice answered and the entry paid, and how: the payment cMIP's and its rail Modules', as is how a payment on a rail carries what its receipt will say.
- **Rail proof formats and vault-source formats**: each rail Module's.
- **The unit's name**: the act id of the unit's specification (§2; M4; Development, §3, "A unit"). What a unit's text says is Development's.
