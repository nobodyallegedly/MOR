*A proposal by the codemeister, 29 December 2026, and no decision: the bytes of Money, as they would stand in `docs/mir/next/MIR.md` once Nobody, allegedly, has seen them. Read against the text at commit `644ad89c`. Nothing in Money's rules or names changes. The words are the text's wherever the text has them; what is new is the numbers, the forms, and the sentences that say what is outside a format. The reasons, and what writing it found, are in `docs/mir/next/report-money-encoding.md`.*

*Each part below says which passage of Money it replaces. Everything not named here stays as it is.*

## A. Money's conventions (§3): four bullets replaced

- **Four types.** This part defines the payee pointer (type 0), the receipt (type 2), the invoice (type 6) and the invoice end (type 7). Types 1, 3, 4 and 5 are not written, and never reused. Each is an everyday act (Identity, §2). The payee pointer is a public act; the other three are private by default. Bytes that name this part with a type it does not define, or that fall outside the format of the type they name, are not a Money act (the frame, §3, Closed formats).

- **Three declarations.** The vault, the routing declaration and the custody declaration are not acts of this part: each is a declaration (Identity, §3, `declaration`) carried by a genesis or a rotation, under this part's fingerprint `MONEY` and the kind the table gives, so each is made and changed by the chain key alone (Identity, rule 14). A declaration carries no `for` (Identity, §3). Kind 1 is not written, and never reused.

| kind | name | value |
| --- | --- | --- |
| 0 | vault | `entries`: one or more entries, several of one unit allowed on different rails |
| 1 | | not written, and never reused |
| 2 | routing declaration | `routing`: the cMIP that fills task 16, by fingerprint, and the parameters only that cMIP reads |
| 3 | custody declaration | `custody`: the cMIP that fills task 17, by fingerprint, and the parameters only that cMIP reads |

```cddl
entries = [+ vault-entry]
routing = [ cmip: hash, params: any ]   ; exactly two items; params: null for a cMIP that takes none
custody = [ cmip: hash, params: any ]   ; as routing
```

  A declaration's value is one of these forms itself, with no map around it. `null` in its place removes the kind (Identity, §3 and rule 14).

- *(Among the forms of this part's fields, the bullet of the vault entry)* `vault-entry = [ unit: hash, module: hash, source: bstr ]`: a unit, by act id; a rail Module, by fingerprint; and a source, what the rail Module needs to obtain a fresh receiving address for each payment, a descriptor or an extended key, the key of a node that issues one, or a fixed address for a rail with neither; the bytes of the source are in the rail Module's own form, and only that rail Module reads them. *Stated cost*: a source published in a chain act is readable by all, and what it reveals of the payee's receipts on that rail is the rail Module's to state.

- *(Among the same forms, the bullet of `paid`)* `paid`: the entry a payment landed in, in one of three cases, told apart by its first item alone: 0, a payee pointer act and the rail in it, by its position in `rails`; 1, a chain act carrying a vault declaration and the entry in it, by its position in `entries`; 2, for a payment to a refund route, the receipt refunded (rule 16). A position counts from 0.

```cddl
paid = [ 0, pointer: hash, rail: uint ]      ; the payee pointer act; the position of the rail in its rails
     / [ 1, chain-act: hash, entry: uint ]   ; the genesis or the rotation; the position of the entry in its vault
     / [ 2, receipt: hash ]                  ; the receipt refunded
```

`amount = [ unit: hash, value: uint ]` and `rail = [ module: hash, address: bstr ]` stay as the text gives them.

## B. The four types (§3): "Payee pointer", "Invoice", "Receipt" and "Invoice end" replaced

*In the order of their numbers, as the other parts have theirs.*

### Type 0, Payee pointer

Signed with the signing key; adds to the signer's sequence. A public act.

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | payee | a hash: the identity this pointer is for, its signer; or, made for an agreement (rule 4), that agreement's root | yes |
| 1 | version | `uint`: 1 for the payee's first payee pointer, then the previous version plus one | yes |
| 2 | previous | a hash: the payee pointer this one replaces; absent only at version 1 | from version 2 |
| 3 | rails | `[+ rail]`: the entries, in order of preference | yes |
| 4 | text | a hash: the Text act this pointer links to (the frame, §4) | yes |

No other field is written. Which payee pointer counts is rule 1.

A payload with a key not listed, without field 0, 1, 3 or 4, with a value of another kind or length, with no rail in field 3, with version 0, with field 2 at version 1, or without field 2 from version 2, is not a Money act.

### Type 2, Receipt

Signed with the signing key; adds to the signer's sequence. Private by default.

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | rail | a hash: the rail Module that carried the payment | yes |
| 1 | proof | `bstr`: the rail's proof, in the form the payment cMIP and that rail Module define | yes |
| 2, 3 | | not written, and never reused | no |
| 4 | amount | an `amount`: how much was received, its unit by act id, its value the one the rail Module's answer states (rule 9) | yes |
| 5 to 9 | | not written, and never reused | no |
| 10 | paid | a `paid`: the entry paid, or the receipt refunded (rule 16) | yes |
| 11 | answers | a hash: the invoice this payment answers | no |
| 12 | text | a hash: the Text act this receipt links to (the frame, §4) | where `answers` is absent; allowed beside it |
| 13 | refund route | a `rail`: where money owed back on this payment is to be paid; counted only in a receipt the payer brings in (rule 16) | no |

No other field is written.

A payload with a key not listed, without field 0, 1, 4 or 10, with a value of another kind or length, with a field 10 that is none of the three cases of `paid`, or with neither field 11 nor field 12, is not a Money act.

### Type 6, Invoice

Signed with the signing key; adds to the signer's sequence. Private by default.

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | payee | a hash: the identity to be paid, whose pointer and vault the payment lands in; or, made for an agreement (rule 4), that agreement's root | yes |
| 1 | amount | an `amount` | yes |
| 2 | to | a hash: the payer it is addressed to, an identity | no |
| 3 | serves | a hash: the act of Agreements that makes this invoice due | no |
| 4 | text | a hash: the Text act this invoice links to (the frame, §4) | where `serves` is absent; allowed beside it |

No other field is written. An invoice that carries neither `serves` nor `text` reaches no Text act (the frame, §4).

A payload with a key not listed, without field 0 or 1, with a value of another kind or length, or with neither field 3 nor field 4, is not a Money act.

*(The last sentence of the paragraph before is the text's, kept. It and this one give one fault two answers; which stands is his to say: the report, part 5, item 1.)*

### Type 7, Invoice end

Signed with the signing key; adds to the signer's sequence. Private by default.

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | closes | a hash: the invoice it closes | yes |
| 1 | settled by | a hash: the receipt that settled it; absent, a close without a transaction | no |

No other field is written.

A payload with a key not listed, without field 0, or with a value of another kind or length, is not a Money act.

## C. What is outside a declaration's format (§3): new, after the three declarations

- **The vault** (kind 0): a value that is not a list, a list of no entry, or an entry that is not exactly a hash, a hash and a byte string.
- **The routing declaration** (kind 2): a value that is not exactly two items, or whose first is not a hash. What the parameters hold is never outside the format: only the cMIP reads them.
- **The custody declaration** (kind 3): the same.
- **A kind this part does not define**, kind 1 among them, whatever its value, `null` included.

The answer is given of the declaration, under its kind, and never of the chain act that carries it, which is Identity's to judge. The code gives it in the words "not a Money act", as the task for this encoding asked; the text has no words of its own for a declaration (the report, part 5, item 2).

## D. Open technical parameters (§6)

- The bullet **The type numbers**, **the numbers** and **the kinds**: goes. §3 gives the types 0, 2, 6 and 7, the numbers of their fields, and the kinds 0, 2 and 3.
- The bullet **The vault entry's form, and the form of `paid`**: goes. §3 gives both.
- **The fingerprint of this part**, and every other bullet: stay as they are.

If §6 should rather keep a line, as Development's §6 does for its fields 14 to 16: "**The numbers of the types, of their fields and of the declarations' kinds, and the forms of the vault entry and of `paid`**: as §3 gives them."

## E. One line outside Money

The frame, §8, "The field of `text`": "in each layer's formats is that layer's part's; Money's is the encoding's" would end at "that layer's part's". Money's is field 4 of the payee pointer and of the invoice, and field 12 of the receipt; an invoice end carries none.
