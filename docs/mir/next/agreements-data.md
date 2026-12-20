*Data taken from the current Agreements chapter of `docs/mir/MIR.md` on main (lines 1616 to 2003), as data and not as text, for the session that writes Agreements fresh: its guarantees by number under their subsections, the numbers not written, its two types, the formats of its acts field by field, the kinds of value, the header lines, its tasks, its open values. Numbers are kept because the other chapters, the vectors and the tools cite them; a number not written is named and never reused. The code (`core/src/agreements_new/`, of draft 25; `tools/agreements-check/`) gives keys and is read for them only. Not a source of rules; the formats are the bytes as far as they are fixed.*

## The subsections of the validity rules, and the guarantees written under each

- 5.1 An agreement as a party:
  5.1.1
  5.1.2
- 5.2 The words, and what the Terms use:
  5.2.1
  5.2.2
  5.2.3
  5.2.4
  5.2.5
  5.2.6
- 5.3 Authors:
  5.3.1
- 5.4 The completion, and what an assent counts for:
  5.4.1
  5.4.3
  5.4.5
- 5.5 The ending condition, and the closing pointer:
  5.5.1
  5.5.2
  5.5.3
  5.5.4
  5.5.5
- 5.6 In whose name an act counts:
  5.6.1
  5.6.3
  5.6.4
- 5.7 A signer's own line:
  5.7.1
  5.7.2
- 5.8 The keeper, and anchoring:
  5.8.1
  5.8.2
  5.8.3
  5.8.4
  5.8.5
  5.8.6
- 5.9 The settlement, and the price:
  5.9.1
  5.9.2
- 5.10 Spots, and the unknown party:
  5.10.1
  5.10.2
  5.10.3
  5.10.6
  5.10.7
- 5.12 Forks:
  5.12.1
  5.12.2
  5.12.3
  5.12.4
  5.12.5
  5.12.6
  5.12.10
  5.12.7
  5.12.9
- 5.13 Knots: what an act names, and "shown after":
  5.13.1
  5.13.2
  5.13.3
  5.13.4
- 5.14 The contest:
  5.14.1

- Not written, each named where it falls and never reused: 5.4.2, 5.4.4, 5.6.2, 5.10.4, 5.10.5, 5.11 whole, 5.12.8 (as the gaps in the numbering above show; the current chapter names each where it falls).

## Act types

- Terms, type 0; Statement, type 1. No other type; no number reused.

## Formats, field by field (the current chapter's tables)

#### Terms (type 0)
| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `parties` | yes | each party: a signer; or a role, with its spot socket (task 22); or an agreement, by its root. Each party is named once; a spot that several fill is one role, filled more than once (5.10) (header: A1) | 5.1, 5.4, 5.5, 5.6, 5.10, 5.14 |
| `authors` | yes | one or more of the parties, each by its position among the parties, each named as a signer (5.3.1) | 5.3, 5.10 |
| `body` | yes | the act id of the Text act that carries the words (5.2), and the socket of the cMIP that says how to read them (task 18); the act id names an act, not a cMIP, and is no task (header: C4; D1 for its socket) | 5.2, 5.13 |
| `relies_on` | if anything else is used | fingerprints of every other piece the Terms use, and of every act they relied on; the words and the body's cMIP, which `body` names, are not other pieces (header: C5) | 5.2, 5.13 |
| `closing_pointer` | no | the root of each earlier agreement these Terms say is no longer valid, and that it once existed: the only field whose naming attempts to dissolve another agreement (header: C5) | 5.5, 5.13 |
| `completion` | no | a socket (task 19): the cMIP saying which assents complete the Terms; empty means, for Terms that carry no `for`, the default of 5.4.1 (header: D1) | 5.4, 5.10 |
| `powers` | no | a list of powers, each a sort and a socket (task 20). A power whose sort is a kind a cMIP defines is for every Statement whose kind names that cMIP, whatever parameters the kind carries; one whose sort is a pair is for every act of that type made for this agreement. Where these Terms give two or more powers of one sort, an act they are for counts where the cMIP in any one of their sockets answers valid (5.6). Of two acts of another layer, of one type, made for this agreement, which counts in its name is that cMIP's answer; where both count, both are shown, and no rule chooses. A power may name whether its holder may end it (header: D1) | 5.6, 5.12, 5.14 |
| `keeper` | no | one keeper or several, each by its identifier (E6); not a task. Beside them, the keepers' socket (task 24): the cMIP that says at how many of them an act must be; empty means every keeper named (5.8.3) (header: A7) | 5.4, 5.5, 5.8 |
| `anchoring` | no | the anchoring this agreement's acts are anchored to, by its identifier (the frame, §3; E6; Envelopes, task 11) (header: A4) | 5.5, 5.8 |
| `bake` | no | the act id of the bake these Terms are for (header: A5) | a client; 5.13 (a knot to the bake: Envelopes, §4.8) |
| `bake_at` | exactly when `bake` is present | the act of that bake's chain these Terms relied on (5.13). Terms that name the bake name it in both fields. What follows from the act it names is Envelopes' (header: C5) | a client; 5.13 (a knot to the bake's chain: Envelopes, §4.5) |
| `condition` | no | a socket (task 21): the ending condition (5.5.2). Empty means the default, the signature of every known party (5.5.2(e)) (header: A3, D1) | 5.5, 5.6, 5.10, 5.12 |
| `amount` | no | the price, in Money's form (Money, §2) (5.9.2) (header: A6) | 5.9 |
| `previous` | yes | the signer's previous act in this agreement, or none: for a Terms act, none, since it is its signer's first act within it (5.7) | 5.7, 5.12 |
| `for` | no | the frame's common field, at the inside's key 11 (the frame, §3), not in the payload: the root of the agreement in whose name these Terms are made, an agreement authoring them (5.1.1) (header: A2) | 5.1 |
#### Statement (type 1)
| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `terms` | yes | the Terms act it is made within, by act id (header: C4, C5) | 5.2, 5.4, 5.5, 5.6, 5.7, 5.14 |
| `kind` | yes | `assent`, `counter_signature`, `contest`, `resolve`, or a socket (task 23): the cMIP that says what a Statement of this kind states. A Statement of such a kind whose cMIP declares it a contest is read by 5.14.1's standing (header: C3; D1 where it is a socket) | 5.4, 5.5, 5.6, 5.14, task 23 |
| `content` | as the kind requires | what is stated, by fingerprint or inline as the kind says | task 23 |
| `role` | in an assent that fills a spot | the position, among the parties of the Terms its `terms` names, of the role whose spot it fills (5.10.2) (header: A8) | 5.10 |
| `for` | no | the frame's common field, at the inside's key 11 (the frame, §3), not in the payload: the root of the agreement the act is made for: the agreement in whose name it counts, where 5.6 says so; never a signer (the frame, §4). The power is read from that agreement's own Terms, which its root names (header: A2) | 5.1, 5.6, 5.8, 5.12, 5.14 |
| `previous` | yes | the signer's previous act in this agreement, or none | 5.7 |
| `relies_on` | if anything else was relied on | every act, of this agreement or another, that this act relied on and names in no other field. An entry another field also names is read once, as one naming (header: C5) | 5.13 |
| `settlement` | no | the receipt this act is tied to, by act id (header: C5) | 5.9 |
| `resolves` | in a Statement of kind `resolve`, and in no other | the list of the tips' ids of a fork. A Statement of kind `resolve` carries `terms`, `kind`, `previous`, `resolves` and `continues`, and MAY carry `for` (a resolve made for the agreement through a power to resolve, 5.12), `relies_on` and `settlement`; it carries no `content` (header: C5) | 5.12 |
| `continues` | in a Statement of kind `resolve`, and in no other | one of the entries of `resolves`: the tip that continues. A `continues` that is not one of them is not an Agreements act (header: C5) | 5.12 |
#### Not an Agreements act, invalid, or not read

## Kinds of value (the encoding items E5 to E28, with their CDDL, as the current chapter gives them: the bytes)

#### Kinds of value

Each field holds one kind of value (E5 to E18); a field holding another kind is not an Agreements act, under the rule that gives the field's form (case 1), save the two exceptions named by the table of this section, "Not an Agreements act, invalid, or not read", below.

- **A fingerprint** (E5) is `hash`, a byte string of exactly 32 bytes: an act (a Terms act, a Statement, a Text act, a receipt) by its act id; the root of an agreement by the act id of its Terms act; the words by the act id of the Text act that carries them; a cMIP, or another layer's specification, as Development names every specification: by the act id of the act that publishes it, or, a chapter of this document, by the chapter's name (Development, rules 1 and 26; the vectors' stand-ins, spec hashes, until the codemeister moves them: E28); a signer by its identity hash; a unit by the act id of its specification (Money, §2). A verifier cannot tell two kinds of fingerprint apart by their bytes: the field says which it is.
- **An identifier** (E6) of a keeper or of an anchoring is `hash`. A keeper's identifier is the relay's: its operator's identity (Envelopes, rule 26; the frame, §9), the 32 bytes being the operator's identity hash. *Stated cost:* the identifier cannot tell two relays of one operator apart, so Terms cannot name two relays of one operator as two keepers (E18). An anchoring's identifier is 32 bytes, key 9: it names the anchoring, by its Module and that Module's parameters (Envelopes, §5); how the 32 bytes name them is the anchoring task's (Envelopes, task 11; §6).
- **A socket** (E7) is a cMIP and its parameters; a cMIP that takes no parameters is given `null` (E7); an empty socket is the field left out, and the default this part gives the field then applies.

```cddl
socket = [ cmip: any, params: any ]   ; exactly two items
```

- **The body** (E8) is the words, named by the act id of the Text act that carries them, and the socket of the cMIP that reads them (task 18):

```cddl
body = [ words: any, socket ]   ; words: the Text act's act id (E5)
```

- **A party** (E9) is named in one of three ways, told apart by its first item; **a role** (E10) is a closed map holding its spot socket (task 22), optional in the bytes because its lack is invalid, not a fault of form (5.10.1):

```cddl
party = [0, signer: hash]   ; a signer, by identity hash
      / [1, role]           ; a role (E10)
      / [2, root: hash]     ; an agreement, by its root
```

```cddl
role = {
  ? 2 => socket,    ; spot socket (task 22)
}
; keys 0 (sort) and 1 (what) retired, never given again under SPEC_DRAFT_26 (section 2)
```

- **Authors** (E13) are positions in `parties`, counted from 0; **a power** (E14) is its sort and its rule, the sort told apart by its CBOR major type alone (an unsigned integer one of the words, a byte string a cMIP's act id for a kind a cMIP defines, an array the pair); **a kind** (E15) is one of the words or a socket; **`previous`** (E17) is written as `prev` is:

```cddl
authors = [+ uint]   ; sorted, each once (E18)
```

```cddl
power = [ sort: 0 / 1 / 2 / 3 / hash / layer-type, rule: socket ]
; 0 assent, 1 counter_signature, 2 contest, 3 resolves; hash: the cMIP of a kind a cMIP defines (task 23);
; layer-type: an act type of another layer (below; E28)
; sort 4 (replaces) retired, never given again under SPEC_DRAFT_26 (section 2)

layer-type = [ spec: hash, type: uint ]   ; exactly two items: that layer's specification; the act type, numbered within it
```

```cddl
kind = 0 / 1 / 2 / 3 / [ cmip: hash, params: any ]   ; assent, counter_signature, contest, resolve, or a socket (task 23)
```

```cddl
previous = [] / [hash]   ; [] for none: the signer's first act in this agreement
```

- **The pair** (E14, E28): `spec` is that layer's specification, 32 bytes, and `type` the act type as the act format writes it (the frame, §3, inside key 1). A pair whose `spec` is this part's own specification is not an Agreements act (E28). What the pair names among the acts held is 5.2.6's. The grammar matches an act of another layer against the pair by the act's own `spec` and `type`; the pair's `spec` is a fingerprint, the name the act's own `spec` carries: a chapter's name, for an act of a layer of this document (Development, rule 26), or the act id of the specification that defines the type (Development, rule 1), compared byte for byte with the act's `spec` field; the vectors' stand-ins are spec hashes of draft 12's form, labelled so (E28), until the codemeister moves them at the one re-signing (§6). *Stated cost:* until then, 5.2.6 finds no held act in real use, and every pair gets the "not held" note.
- **Lists** (E18). A list field holds one or more entries: an empty list is not an Agreements act, save `previous`, which writes none as `[]`. `authors`, `relies_on`, `powers`, `resolves`, `keeper` and `closing_pointer` are sets: their entries in the bytewise lexicographic order of their deterministic encodings, each once; an entry out of order, or twice, is not an Agreements act. `parties` keeps the writer's order, because positions in it are named; the same party twice in it, by the same bytes, is not an Agreements act. One root in both `closing_pointer` and `relies_on` of the same Terms is not an Agreements act.
- Every text string anywhere in an act, a socket's parameters and a Statement's content included, is canonical text (Envelopes, rule 5).


## The header lines

| # | Name | Translates | Statement or pointer | Carried | Form |
| A1 | `parties` | Terms, `parties` | statement: the list, in its order, with pointers inside | always on Terms | for each party, `party` and its position, a comma, a space, then one of: `signer` and its `mid`; `spot`, and `under` and the cMIP of its spot, what the spot asks being that cMIP's parameters (task 22), shown through the spot's D group; or `agreement` and its root, `mact` |
| A2 | `for` | the frame's common field, at the inside's key 11 (the frame, §3 and §4), of every act of the four layers that carries it: a common line (the frame, §7) | pointer: the agreement in whose name the act claims to count | wherever `for` is present | `agreement` and its root, `mact`: the agreement the act is made for, in whose name it claims to count (5.6.3); never a person, and never `you` of its signer, in whose own name the act is not made. Its power is read from that agreement's own Terms, which the root names (5.1.2): no second fingerprint. It states the claim only. Beside it, the verifier's answer, shown by the client and never written in a header: of an Agreements act, valid, naming the cMIP of the power's socket (task 20), or not valid (5.6.1(b)); of a Money act, Money's answer, shown, naming the agreement (Money, rule 4), and Agreements' answer, valid naming the cMIP, or not valid, and, where the agreement's Terms give no power for an act of that type, not valid, naming those Terms as what it was checked under, with the reason "these Terms give no power for an act of this type" (5.1.2, 5.6.1(b)): where both answer, two answers, each marked as its layer's, never one |
| A3 | `ending` | Terms, `condition` | statement, with a pointer: the cMIP | always on Terms | `conditions exist under` and the cMIP's `mspec`; or `empty`, written only where the socket holds no cMIP. Never what the conditions are. A client MAY label `empty` with the default, marked "by default", beside the line; a default a cMIP gives itself is never so labelled. Whether the agreement is dissolved, not dissolved or disputed, with its reason (for disputed, both sides, as 5.12.10 says), where a dissolution stands, and whether an obligation is met or not met, are the verifier's answers (5.5.3), which a client MAY show beside the line in those words and never writes in a header; met or not met, the body's cMIP's answer (task 18), also beside the D1 line of the body's socket |
| A4 | `anchoring` | Terms, `anchoring` | pointer: the anchoring the Terms name (Envelopes, task 11) | always on Terms | the anchoring the Terms name, by its identifier, in the form the anchoring task fixes (5.8.5; Envelopes, task 11); `none` where `anchoring` is absent. Where the Terms name an anchoring, an act that would dissolve the agreement counts only once anchored to it (5.5.5): an answer of the verifier, never a line |
| A5 | `bake` | Terms, `bake` | pointer: the bake the Terms are for | wherever present | `mact` |
| A6 | `amount` | Terms, `amount` (5.9.2), one per Terms; Money's invoice and receipt, `amount` (Money, M4) | statement: on Terms, the price; on Money's acts, the amount | wherever present | Money's amount: its value in the unit's smallest part, a space, then the unit's `mact` (its specification). On a receipt the line is shown, not compared (Money, M4) |
| A7 | `keepers` | Terms, `keeper`, and the keepers' socket beside it (task 24) | pointers: each keeper, and the cMIP | always on Terms | each keeper's identifier, in the form E6 fixes, separated by `; `; then `; at how many: under` and the cMIP's `mspec`, or `; at how many: empty`; `none` alone where `keeper` is absent, the keepers' socket being then absent too. The number is in the cMIP's parameters, shown by the cMIP's D5 line |
| A8 | `role` | Statement, `role` | statement | wherever present | `party` and the position of the role whose spot the assent fills, among the parties of the Terms its `terms` names |

## Tasks

| # | Task | Its one question | Accepts | Produces |
| 18 | Body (Terms, `body`: the socket beside the words) | What do these words say? | the Text act `body` names, by its act id (5.2.2); for its parts about fillings, task 22's answers; it may ask, from the acts held, whether another agreement's ending condition is met, or whether it is dissolved (5.5.3) | a reading for people, and any parts for machines that other cMIPs and these rules read: among them, in every case, the part about obligations, which a body's cMIP MUST give, "none" being an answer, and, for each obligation, met or not met, with its ground, as anchored to the anchoring its Terms name (5.5.3, 5.10.6), or not shown where the Terms are not yet anchored (5.8.5); where Money settles an obligation by an invoice end, the ground is, where the Terms name an anchoring, the anchored Statement naming the receipt (5.9.1), otherwise the invoice end, its order by knots (5.13), or else unchecked; met may be answered from a valid receipt that meets the amount, with no invoice end, and a cMIP that waits for the invoice end states that cost; there, the payer is the identity the invoice names in `to` (Money, rule 11), and where Money answers the purpose not shown, met is not shown from that receipt. One payment answering several invoices is this task's (Money, rule 13). A cMIP that reads parts names them in its own parameters; the core gives no form (Development, §6; §6) |
| 19 | Completion (Terms, `completion`) | Are the assents that complete these Terms present? | the Terms that name it; it may ask whether an assent in a given name counts (5.4.1, 5.4.5, 5.1.2) | yes or no, and which assents it requires (5.4.1); for Terms carrying `for`, whether they are that agreement's (5.1.1); the same output for the same inputs, for anyone. Empty: for Terms that carry no `for`, the default of 5.4.1 |
| 20 | Power (Terms, each entry of `powers`) | Does this act, of the kind or type this power's sort names, count in the agreement's name, and in its parties' names: was it made by those who may? | the Terms that give the power; the act asked about (a Statement of that kind, or an act of that type, made for the agreement), and the acts its fields name, by fingerprint; for sort `resolves`, the fork's tips; it may ask whether an assent in a given name counts, as task 19 may | yes or no. For sort `resolves`: who may sign the resolve, and which one is accepted (5.12.5), the same output for the same inputs, for anyone. It never answers about the Terms themselves. No entry: no power |
| 21 | Ending condition (Terms, `condition`) | Do these acts meet the ending condition? | the Terms that name it, and the acts that would dissolve the agreement, with the signatures counted on them (5.5.2(a)); it may ask, from the acts held, whether another agreement's ending condition is met, or whether it is dissolved (5.5.3) | valid or not valid, with its ground: an act, or what it read from the anchoring the Terms name, as anchored; which acts meet it, and whose signatures they need, is part of that one answer (5.5.2); the same output for the same inputs, for anyone. Empty: the default, every known party (5.5.2(e)) |
| 22 | Spot (Terms, the socket of each role in `parties`) | Who fills this spot, by which proof, and on whose word; and does it still take new identities? | the role (its socket's parameters) as the Terms its proof names state it (5.10.2); the answers of the ending condition and of the completion | each filling: the signer, or the agreement by its root, who fills it, its proof (the acts it rests on, an act of its holder's own among them), and the Terms that proof names (5.10.7); or none; whether the spot holds one filling or many; whether it admits an agreement; whether it still takes new identities, and why; a dissolved agreement's spots take none (5.10.2) |
| 23 | Kind (Statement, `kind`, where it is a socket) | What does a Statement of this kind state, and which cMIPs read it? | the kind's cMIP, by fingerprint, the Statement's `content`, and the acts its fields name, by fingerprint | the meaning of `content`, and how cMIPs may read it; among them, whether a Statement of this kind would dissolve the agreement it is made within (5.5.2), or whether it is a contest (5.14.1). Acts it relies on are named in a field (5.13), never in `content` alone. A kind's cMIP declares what it needs as every cMIP does (Development, §3, field 14; 5.8.4); where the Terms the Statement is made within do not supply it, the kind's answer is **not shown**, naming the need |
| 24 | Keepers (Terms, the keepers' socket beside `keeper`) | Is this act at enough of the keepers named? | what the keepers named hold, for the act asked about, as the verifier fetched it | yes or no: whether the act is at enough of them, a count or a set, never an order (5.8.3); the same output for the same inputs, for anyone. Empty: every keeper named (5.8.3) |
- 11 Anchoring is Agreements' (the ledger, 17 December, 14:58), its socket the Terms' `anchoring` (key 9), which names the record by its Module and that Module's parameters; the Module names its cMIP. The definition of anchoring is the frame's (§3); any act can be anchored; only Agreements reads it. How an act is anchored and how a verifier holds the proof is the anchoring cMIP's (the ledger, 17 December, 15:07–18:59: nothing of "a Statement anchors" was decided).

## Open values, as the current chapter lists them

- **The specification an act of Agreements names** (`AGREEMENTS`, §3): this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text.
- **How Terms name their anchoring** (§3, `anchoring`; 5.8.5): how the 32 bytes of key 9 name an anchoring's Module and that Module's parameters (Envelopes, §5): the anchoring task's.
- **How an act is anchored** (5.8.5, 5.6.4): what the Module named gives, through the anchoring task (Envelopes, task 11), as an act's anchoring, and how a verifier holds it.
- **How a cMIP declares what it needs** (5.8.4; §5, "The tasks handed to cMIPs"): field 14 of its specification (Development, §3 and §5); **how a cMIP names a part** (task 18): a cMIP that reads parts names them in its own parameters; the core gives no form (Development, §6).
- **The pair's `spec`** (§3, E28): a fingerprint, a chapter's name or a specification's act id (Development, rules 1 and 26).
