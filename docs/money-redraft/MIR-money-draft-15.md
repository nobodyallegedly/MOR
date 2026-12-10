# MIR: Money

*Draft 15, for Nobody, allegedly, and the MOR lead to read; draft 14 stays LATEST until they take this one in.*

## Where Money touches Agreements

**Every Money act made for an agreement, or answering one, stands on Agreements. In the words of Nobody, allegedly: "This version of agreements is not to be used bare. Big warning needs to be placed on it." And: "If agreements it’s always a cMIP".**

**Money reads nothing above it. Why anyone should pay an invoice is never Money's: it sits in an agreement, read by the cMIPs that agreement names, or in a person's mind.**

## How to read this MIR

Normal text is the protocol. Italic text is commentary; where the two seem to differ, the rule decides. Rules are numbered in reading order. A rule of another text is cited by the text's name and the rule's number or section ("Development rule 9", "Agreements, §5.6"). The reasoning behind each rule, and where each rule of draft 14 went, are in the companion, `MIR-money-draft-15-companion.md`, which no verifier reads.

*Client conformance* marks a duty of clients the bytes cannot check, stated for builders. *Stated cost* marks a weakness accepted knowingly.

## Purpose

Money gives three statements, the same on every payment rail: the **invoice**, which says "pay this"; the **receipt**, a payment that happened on a rail, brought into MOR; and the **invoice end**, which closes an invoice. An invoice is **settled** or **not settled**, nothing between. In the words of Nobody, allegedly: "all we have are invoices and receipts, invoices can then be marked as settled or not".

Money also gives where a payment lands: the **payee pointer** and the **vault**, the two pots, each changed by its own key, and sockets for the cMIPs that say which pot a payment goes to and which receipt counts after a change of the chain key.

Money never defines a rail. A rail is used through a rail Module, whose rule checks the rail's proof. Money does no sums, holds no state between settled and not settled, and passes nothing to anyone new: what is paid to someone stays theirs, and anything that moves, moves through agreements.

## Dependencies

- **Identity, draft 16.** Identities, the signing key and the chain key (Identity rules 6 and 7); the declarations slot, written only with the chain key, in genesis or a rotation that counts (Identity rule 31); a fresh identity hosted by itself (Identity rule 4).
- **Envelopes, draft 12.** The act, its signature, `objects` and `refs`; chains and forks (Envelopes rules 14 and 15); private acts and the sealed container (Envelopes rules 9 and 11); money sent to a bare bake (Envelopes rule 23).
- **Text, draft 11.** The Text act (Text rule 14), by whose act id a unit is named, and to which a Money act links (`text`).
- **Development, draft 12.** A specification's fields 5 (what a Module implements), 11 (a rail's kind) and 13 (what a rail's proof binds); one cMIP per task (Development rule 8); Modules under a cMIP, signing nothing (Development rule 9); usage evidenced by a party (Development rule 15); the task table (Development rule 6).
- **Agreements, read by nothing in this MIR.** Money judges by Money's rules and those below; of an act made for an agreement (rule 4, `for`) it answers shown, naming the agreement. Whether such an act counts in the agreement's name is Agreements' to answer (Agreements, §5.6; task K3). A client that reads Money and not Agreements is a complete Money client, and shows such an act as shown, naming the agreement it is made for, never valid in that name.

## Definitions

### Rails and units

- **Rail.** A payment system outside MOR (Lightning, on-chain Bitcoin, ecash, stablecoins, cards, bank transfers).
- **Rail Module.** A Module for one rail: its address and vault-source formats, its proof format and its verification rule. Its specification states the rail's kind, a request rail (0), on which the payee asks before it is paid (a pull rail), or a push rail (1), on which the payer pays with no request (Development, field 11), and which of payee (0), purpose (1) and previous hop (2) its proof binds (Development, field 13), the purpose being what the payment answers, its invoice; a verifier reads both there, never from the Module's code. A request rail's proof binds payee and purpose: a request rail Module whose field 13 lacks either is no specification. Its field 5 names the payment cMIP it implements (Development rule 9).
- **Payment cMIP.** The cMIP that fills the payment task (task 6): how rail Modules plug in, how a receipt carries a rail's proof, and how a verifier checks it. It is the one the rail Module of the rail paid names in its field 5 (rule 6).
- **Unit.** What an amount is counted in, in its smallest indivisible part, named by the act id of the Text act that defines it. Two amounts are in one unit only where they name the same act id.
- **Amount.** A value in a unit: the unit's act id, and the value in its smallest part.

### Where a payment lands

- **Payee pointer**, or **flow.** An identity's act naming one or more rails, in order of preference, each a rail Module and the rail-specific data only that Module reads. Changed with the signing key.
- **Vault.** An identity's declared set of receiving entries, each a unit, a rail Module and a source from which that Module obtains a fresh receiving address. Changed only with the chain key.
- **The two pots.** The flow and the vault.
- **Routing declaration.** A declaration in the identity's declarations slot naming the cMIP that fills the routing task (task 16) and its parameters. Changed only with the chain key.
- **Custody declaration.** A declaration in the identity's declarations slot naming the cMIP that fills the custody task (task 17) and its parameters. Changed only with the chain key.

### The three statements

- **Invoice.** A MOR act that says "pay this": an amount, to a payee. An invoice alone binds nobody.
- **Receipt.** The confirmation of a transaction, translated from the rail back into MOR: a rail Module's proof that money reached a pointer entry, with its amount. It may answer an invoice, or stand alone.
- **Invoice end.** The act that closes one invoice: naming the receipt that settled it, or naming none, a close without a transaction.
- **Settled**, **not settled.** The one answer Money gives about an invoice (rule 15).
- **Closed.** A fact about the acts held: an invoice end closes its invoice (rule 14). It is no third answer: an invoice is settled or not settled.

### Answers

- **The rail's four words.** A rail Module's rule answers a proof **valid**, **invalid**, **pending** or **unknown** (rule 9).
- **The core's words.** Money's other answers are **valid** (the bytes and the rules agree), **shown** (an act is held and its bytes are read, the rules giving no further answer), **as shown** (an answer that rests on which acts the verifier holds, so as far as they show) and **fork** (two acts naming the same predecessor, neither replacing the other).

## The data each act carries

All acts are Envelopes acts. Payee pointers are public; invoices, receipts and invoice ends are private by default, visible to whom their signer gives them (Envelopes rules 9 and 11). Fields are named here by name; their keys are the encoding's (open technical parameters).

```cddl
amount = [ unit: hash, value: uint ]      ; unit: the act id of the unit's Text act; value in its smallest part
rail   = [ module: hash, address: bstr ]  ; a rail Module, and the rail-specific data only that Module reads
```

### Payee pointer

| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `payee` | yes | the identity this pointer is for, its signer; or, made for an agreement (rule 4), that agreement's root | rules 1, 4 |
| `version` | yes | 1, then the previous version plus one | rule 1 |
| `previous` | from version 2 | the previous payee pointer for this payee | rule 1 |
| `rails` | yes | one or more `rail`, in order of preference | rules 3, 5 |
| `text` | yes | the Text act this pointer links to, by act id (Text rule 14) | a client; no rule |
| `for` | no | the agreement this pointer is made for, by its root (rule 4), the same root `payee` names | rule 4 |

### Vault

Declared in the declarations slot (Identity rule 31), so only the chain key changes it; a null value removes it.

| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `entries` | yes | one or more entries, each: a unit (its act id), a rail Module, and a `source`: what the rail Module needs to obtain a fresh receiving address (a descriptor or extended key, the key of a node that issues one, or a fixed address for rails with neither) | rules 2, 3, 5 |

For each payment a fresh receiving address is obtained under the source as its rail Module defines. Several entries may share a unit, on different rails.

### Routing declaration

Declared in the declarations slot (Identity rule 31), so only the chain key changes it; a null value removes it.

| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `routing` | yes | the cMIP filling the routing task (task 16), by fingerprint, and its parameters, which only that cMIP reads | rule 3 |

### Custody declaration

Declared in the declarations slot (Identity rule 31), so only the chain key changes it; a null value removes it.

| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `custody` | yes | the cMIP filling the custody task (task 17), by fingerprint, and its parameters, which only that cMIP reads | rule 5 |

### Invoice

| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `payee` | yes | the identity to be paid, whose pointer and vault the payment lands in; or, for an invoice made for an agreement (rule 4), that agreement's root | rules 3, 5, 7 |
| `amount` | yes | an `amount` | rules 15, 17 |
| `to` | no | the payer it is addressed to, an identity | rule 8 |
| `serves` | no | the act it serves: Terms, or an assent (Agreements), by act id | rules 8, 13 |
| `text` | where `serves` is absent; allowed beside it | the Text act this invoice links to, by act id (Text rule 14) | a client; no rule |
| `for` | no | the agreement this act is made for, by its root (rule 4) | rule 4 |

### Receipt

| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `rail` | yes | the rail Module that carried the payment | rules 5, 6, 9 |
| `proof` | yes | the rail's proof, as the payment cMIP and that rail Module define it | rules 9, 10, 11 |
| `amount` | yes | how much was received, an `amount`: its unit named by act id, the value the rail Module's answer states (rule 9) | rules 11, 15 |
| `paid` | yes | the pointer entry paid: the payee pointer act and the rail in it, or the vault declaration and the entry in it | rules 3, 5 |
| `answers` | no | the invoice this payment answers, by act id | rules 11, 13, 15 |
| `text` | where `answers` is absent; allowed beside it | the Text act this receipt links to, by act id (Text rule 14) | a client; no rule |
| `refund route` | no | a `rail`: where money owed back on this payment is to be paid; counted only in a receipt the payer brings in (rule 16) | rule 16 |
| `for` | no | the agreement this act is made for, by its root (rule 4) | rule 4 |

### Invoice end

| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `closes` | yes | the invoice it closes, by act id | rules 14, 15 |
| `settled by` | no | the receipt that settled it, by act id; absent, a close without a transaction | rule 15 |
| `for` | no | the agreement this act is made for, by its root (rule 4) | rule 4 |

An act of Money that has a field these tables do not give, lacks a required field, or holds in a field another kind of value than its own, is not a Money act.

*Every Money act links to a text, directly or through the acts it names: the payee pointer by `text`; an invoice through the act it `serves`, or by `text` where it serves none; a receipt through the invoice it `answers`, or by `text` where it answers none; an invoice end through the invoice it `closes`.*

The vault, the routing declaration and the custody declaration link to no text: they sit in Identity's declarations slot (Identity rule 31).

## Validity rules

### Where a payment lands

#### Rule 1. The pointer that counts

The payee pointer that counts is the latest of an unbroken chain from version 1, each naming the one before in `previous`, all signed for the same `payee`. Two pointers naming the same predecessor (or both naming none) are a **fork**: a client uses the last pointer before the fork, and shows the fork to the owner. Where the owner's later rotation keeps one side of a fork, that rotation decides it (Identity rule 33).

#### Rule 2. The two pots change with different keys

A payee pointer is changed with the signing key. The vault, the routing declaration and the custody declaration are changed only with the chain key, in genesis or a rotation that counts (Identity rules 7 and 31). An identity that declares no vault has one pot, the flow. A bake has no pointer of its own: money sent to a bare bake goes to its uploader's pointer (Envelopes rule 23).

#### Rule 3. Which pot: the receiver's to say

Where a payment lands is the receiver's to say. Where the payee's chain declares a routing cMIP, the entry to pay is that cMIP's answer (task 16), read from the bytes the payer sees; with none declared, the flow.

*Client conformance:* a payer's client works out the entry before paying, on request rails and push rails alike, from the payee's pointer, vault and routing declaration as their chain stands, and pays only there. A payer's client that cannot run the routing cMIP the payee declares says so before paying.

#### Rule 4. For an agreement

An invoice, a receipt, an invoice end or a payee pointer MAY be made for an agreement: it then carries `for`, the agreement's root, and nothing more of the agreement, and is signed by whoever acts for it. Money reads nothing of the agreement: whether such an act counts in the agreement's name is Agreements' to answer (Agreements, §5.6; task K3). Money judges by its own rules and those below it; of what rests on the agreement it answers **shown**, naming the agreement the act is made for. Where a rule of this text asks whether an act is an agreement's own, or counts in its name, Money answers from its own facts (who signed, the amount, the pointer entry, a receipt meeting an amount) and answers shown for the rest: settled, closed or invalid in an agreement's name is never Money's alone. A client that reads Money and not Agreements shows such an act as shown, naming that agreement.

An agreement holds a payee pointer only through acts made for it; it has no vault, no routing declaration and no rotation. Who writes its first pointer, and what decides a fork of its pointers, where rule 1's rotation is none, are Agreements': Money shows such pointers and decides nothing between them.

#### Rule 5. The payee accepts its rails

A receipt counts only if all of these hold:

- the rail Module its `rail` names is the one named by the rail or vault entry its `paid` names, and the entry the rail Module's answer states (rule 9) is the one `paid` names;
- that pointer or vault is the payee's own, the vault declared in the payee's chain or the pointer whose `payee` names the payee, and counts by rules 1 and 2 as the chain stood for that payment; where the payee is an agreement, Money reads that the pointer names it and is made for it (rule 4), and answers shown for whether it is the agreement's own, naming the agreement;
- that entry is the one rule 3 gives for that payment.

A receipt that fails any of them counts for nothing, whatever its rail's proof shows. A payer whose rail the payee does not accept cannot pay on it.

A receipt to the entry the receiver's chain showed at payment counts. Where the payee's chain declares a custody cMIP, that cMIP answers which receipt counts after a change of the chain key (task 17), and only what the sentence before does not reach, such as a payment made after the change; with none declared, that sentence alone.

#### Rule 6. The payment cMIP is the rail Module's

The payment cMIP under which a receipt is checked is the one the rail Module of the rail paid names in its field 5 (Development rule 9). Nothing else names it: no field of an invoice, a receipt or an invoice end, and no field of the Terms an invoice serves.

### The invoice

#### Rule 7. Who signs an invoice

An invoice is signed by its `payee`, the one asking to be paid. An invoice whose `for` names the root its `payee` names (rule 4) is not invalid for its signer: Money shows it, made for that agreement, and whether it counts in the agreement's name is Agreements'. An invoice whose signer is neither its `payee` nor so acting for a payee agreement is invalid.

#### Rule 8. An invoice binds nobody

An invoice alone binds nobody, addressed or not. It may roam in the open, naming no payer, or name in `to` the payer it is addressed to. Whether a payer owes it is never Money's: it is read from the act it `serves`, by the agreement layer, or sits in a person's mind.

*Client conformance:* a client shows, beside an invoice addressed to its user, whether it serves an act that user signed, and which. An invoice that serves nothing its user signed is shown so.

#### Rule 9. Checked by the rail Module's rule

A receipt's proof is checked by running the rule of the rail Module its `rail` names, as that Module's specification gives it. The answer is valid, invalid, pending or unknown, with that Module's fingerprint, and the trusted party it rests on where there is one (rule 10). Anyone can run the same rule. The answer states the amount the payment moved, read from the proof, and the entry it reached; a Module whose proof shows no amount, or no entry, is no rail Module.

A client MUST NOT treat a receipt as valid unless its proof's answer is valid.

#### Rule 10. A trusted party, named

Where a rail cannot give a proof anyone can check, as with card and bank rails, the rail Module's rule MAY rest on a named trusted party's signed confirmation. The answer MUST name that party.

### The receipt

#### Rule 11. Who brings a receipt in

A receipt is signed by whoever brings it in: the payee that received, or the payer that paid; where either is an agreement, a receipt brought in on its side is made for it (rule 4). Either is evidence on equal footing. A specification never signs one (Development rule 9).

**One payment, one count.** Which payment a proof shows is its rail Module's answer (on Lightning the payment hash; on-chain the output the transaction created); two proofs of one payment are one payment, counted once. Receipts of one payment are records of one payment, never shares of it.

**Where two receipts of one payment disagree** in payee (read from `paid`, whose pointer or vault names it), in the invoice they answer, or in amount:

- for each of payee and purpose that the rail Module's field 13 holds, the proof decides: the receipt naming what the proof commits to counts, the other counts for nothing;
- for the purpose, where field 13 does not hold it, the payer's receipt decides, and the payee's contrary receipt stays shown beside it;
- for the payee, where field 13 does not hold it, neither receipt decides: the entry the rail Module's answer shows paid (rule 5) decides whose payment it is;
- the amount received is the one the rail Module's answer states (rule 9).

Where a payer holds a valid proof and the payee has brought in no receipt, the payer's receipt alone shows the money arrived.

#### Rule 12. What a receipt carries of the payer

A receipt carries what proves the money arrived, as its rail Module's specification defines that proof, and nothing more of the payer. A link to the payer's MOR identity is the payer's to add, by an act of the payer's own; a payee adds none. Where a rail's proof cannot be checked without what identifies the payer, that is the rail's stated cost, said in its Module's specification; the receipt's signer may seal it (Envelopes rule 11).

*Stated cost:* anyone holding a push rail's public proof can bring it in as a receipt; where it names no payer, it names nobody.

#### Rule 13. A payment names what it answers

A receipt that answers an invoice names it in `answers`; through that invoice it names the act the invoice serves. That is how a payment names the Terms it read: the receipt names the invoice, the invoice names the Terms or assent. A receipt that answers no invoice is shown, answering nothing.

A receipt answers one invoice at most. One payment answering several invoices is the split cMIP's, by its own rules: that cMIP plugs into Agreements' task K1, the words' task, and Money keeps only the receipt naming its invoice.

### The invoice end, and settled or not

#### Rule 14. Who closes an invoice

An invoice end is signed by the invoice's signer. An invoice end made for the agreement its invoice was made for (rule 4), by a signer other than the invoice's, Money shows, made for that agreement; whether it closes the invoice in the agreement's name is Agreements'. An invoice end signed by anyone else closes nothing. It closes one invoice, whole.

Whether its signer may close the invoice without a transaction is the agreement's condition, read above Money; Money checks only who signed.

An invoice end closes its invoice whatever receipt it names: where that receipt does not settle it (rule 15), the invoice is closed, not settled. Two invoice ends that close one invoice are a **fork**, two acts naming the same predecessor in `closes`, shown.

#### Rule 15. Settled or not settled

An invoice is **settled** where an invoice end that closes it names, in `settled by`, a receipt that:

- is valid (rules 5, 9 and 11);
- answers that invoice;
- moved an amount, in the invoice's unit, that meets the invoice's amount: at least that amount.

Otherwise the invoice is **not settled**: where no invoice end closes it; where its invoice end names no receipt; and where the receipt it names fails any of the three. A receipt never settles an invoice by itself; where it answers one, the invoice end says so. Money does no sums: two receipts never add up to one invoice's amount. An invoice paid in parts is several invoices, each settled or not settled whole. What a receipt moved beyond its invoice's amount answers nothing.

The answer is **as shown**: it rests on the invoice ends and receipts the verifier holds. Where two invoice ends close one invoice (rule 14, a fork), the answer is given for each end, beside the fork, as shown; no end wins. Where the invoice, its end or the pointer paid is made for an agreement (rule 4), Money answers settled or not settled from its own facts alone, who signed each act, that the receipt answers the invoice and that its amount meets the invoice's, and answers shown, naming the agreement, for whether those acts count in its name: settled in an agreement's name is never Money's alone.

#### Rule 16. The refund route

A receipt the payer brings in MAY name a `refund route`: where money owed back on that payment is to be paid. Whether anything is owed back is never Money's. A payment to the refund route a payer's receipt names meets rule 5's first two conditions as a payment to a rail of the payer's own naming; the third does not apply to it, and any bound on it is the payer's routing cMIP's (task 16). A refund route in a receipt the payee brings in is shown, and counts for nothing.

### The owner is told

#### Rule 17. Client conformance

- **Before signing.** The payee's client SHOULD warn before its user signs an invoice in a unit that no rail of its pointer and no entry of its vault carries: nobody could pay it.
- **Nowhere to pay.** A payer's wallet that finds nowhere to pay under rules 3 and 5 SHOULD send the payee an ordinary message to its inbox route (Identity; Envelopes), saying what it tried to pay, in which unit, and why it could not. The message is a text act like any other: it is no Money act.
- **An invoice that cannot be paid** stays not settled; its signer may give a rail that carries its unit, or close it, not settled (rule 14).

*A receiver's identity is always public: a payee pointer is public. Who may see its receipts is its choice, from counterparties only, the default, to public; public views SHOULD aggregate. A payer's own receipt, made public, is the payer's own choice of disclosure.*

## Tasks handed to cMIPs

| # | Task | Its one question | Accepts | Produces |
| --- | --- | --- | --- | --- |
| 6 | Payment | How is a payment on a rail carried and proven? | the invoice answered, if any; an amount; the entry paid | how rail Modules plug in under it, one per rail; how a payment on a rail carries what its receipt will say (who is paid, how much, for which invoice); how a receipt carries a rail's proof; how a verifier checks it, by the named rail Module's rule: valid, invalid, pending, unknown, and the trusted party relied on |
| 7 | Conversion | How is a conversion priced and evidenced? | a conversion service's stated rate, and a payment received on one rail or unit | how the service's onward payment on another rail or unit is evidenced, as invoices and receipts of its own |
| 16 | Routing | Which entry does this payment land in? | the routing declaration's parameters, and the bytes the payer sees: the amount, its unit, the rail, the invoice and what it serves | one entry of the payee's pointer or vault; with no cMIP declared, the flow |
| 17 | Custody | Which receipt counts after a change of the chain key? | the custody declaration's parameters; a receipt; the payee's chain as it stood at payment and after the change | which receipt counts after a change of the chain key; the custody declaration names the cMIP in the chain key's slot |

Each rail Module defines its rail's address and vault-source formats, how a fresh receiving address is obtained under a source, its proof format and its verification rule; its specification states its kind (field 11) and what its proof binds (field 13), and the payment cMIP reads both there. The cMIPs and their Modules sign nothing. Tasks 16 and 17 take the next free numbers in Development's table; numbers are never reused.

The evidence that a rail Module carried a payment is a receipt naming it in `rail`, signed by a party (Development rule 15).

**The split is no task of Money's.** The split cMIP plugs into Agreements' task K1, the words' task (Agreements, 5.9.2: "Anything more (a split, a price per unit, payouts) is in the words and the cMIPs"); Money keeps only the receipt naming its invoice (rule 13). K8 is not reused.

## Open technical parameters

- **The keys of the three statements and of the payee pointer** (the data each act carries): the encoding's. Draft 14's act types 1 to 5 and their keys are not carried over by this text.
- **The routing declaration's kind and the custody declaration's kind** in the declarations slot: the encoding's. Draft 14's kinds were 0, the vault, and 1, the anchoring declaration.
- **The vault entry's form** without its limit: the encoding's.
- **How a payment on a rail carries what its receipt will say:** the payment cMIP's and its rail Modules'. *A payment commitment, one hash over the payee, the amount, the invoice answered and the entry paid, carried on the rail (for Lightning, as the invoice's description hash, signed by the payee's node), is one such way.*
- **Rail proof formats and vault-source formats:** each rail Module's.
- **The unit's Text act:** what its text says, Development's.
- **`for` and `text`:** written here as Money's fields until the MICS gives them as fields common to every layer; their form then the MICS's.
