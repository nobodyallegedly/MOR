# Money's twenty findings, laid out for the morning (the lead's, 29 December, evening)

*A proposal and a reading aid, no decision. The codemeister's Money encoding session (pull request 797, merged as 803) returned twenty findings in part 5 of `docs/mir/next/report-money-encoding.md`: things the bytes could not decide because the text gives one fault two answers, or none. Nobody, allegedly, set the morning for them ("Money with coffee tomorrow"). They are brought one at a time, in the order the report names as needed first (1 to 8, then 13, then the rest), each with the text's own words before the question, as he asked on 29 December ("I don't have the Mor definition of filling in mind, so I don't understand the sentence."). The text is `docs/mir/next/MIR.md`, sha256 `b863dcd4…`; Money is its lines 1001 to 1217. Each item ends with the lead's lean, labelled so, and with what changes if it is taken: the text, the code (`core/src/money.rs`), the vectors (`core/vectors/money.json`). Nothing here enters the text before his word; what he decides goes to `docs/mir/next/decided-edits.md` with his words, and the encoding (`docs/mir/next/money-encoding.md`, parts A to E) enters after, in one listed edit.*

*Four words of the frame, used throughout (the frame, §5): **not a Money act**: the bytes have the shape of an act and fall outside the format of the type they claim (a key the format does not list, a required key missing, a value of the wrong kind); **invalid**: the act's own bytes show it cannot count as what it claims, and no act the verifier does not hold could change the answer; **not valid**: the act is held fully and fails a check the core makes; **unchecked**: the verifier lacks something it would need. Nothing of these four words is new.*

## The order of the morning

1. Items 1 to 8, then 13: each needs his answer before Money's rules can be coded.
2. Items 9 to 12 and 14 to 20: smaller; several are wordings that enter with the encoding.
3. Then the encoding itself enters the text (parts A to E of the proposal), listed in `decided-edits.md`; the code and the vectors follow the answers; a fresh Opus 5.5 reads the result, as promised on 29 December.

---

## 1. An invoice, or a receipt, that reaches no text: one fault, two words

**The text.** The invoice's table: `text` is required "where `serves` is absent; allowed beside it". Under the table: "An invoice that carries neither `serves` nor `text` reaches no Text act (the frame, §4)." The frame, §4: "An act of those four layers whose fields reach no Text act is not valid". The frame, §3, Closed formats: "a required key missing … puts the bytes outside the format, and the answer is not an act of that layer". The receipt's `text` and `answers` read the same way.

**The finding.** Read as a format, an invoice with neither field lacks a required field: *not a Money act*. Read as the frame's §4 says, it is an act whose route reaches no text: *not valid*. The code answers *not a Money act*.

**How the other parts do it.** Where a part makes a field conditional, the fault is answered by a rule, not by the format: Identity's routes and Envelopes' encryption key say `previous` is "absent only at version 1", and a version 1 that carries it is *invalid* (a rule's word), not "not an Identity act". Agreements gives a Statement whose Terms reach no text *not valid* "as the frame says".

**Options.** (a) The frame's word: `text` is "no" in the required column, and the sentence under the table says the answer: "An invoice that carries neither `serves` nor `text` reaches no Text act and is not valid (the frame, §4)." The code's "not a Money act" for this case goes; the act is within the format and the rule answers. (b) The format's word: keep the conditional requirement and change the sentence under the table to "is not a Money act".

**The lead's lean: (a).** It is what the frame already says of every layer, and what the two other conditional fields of the core do. Changes: the text (two table cells, two sentences); the code (two cases); the vectors (two "not a Money act" become "within the format").

## 2. A declaration outside its form has no answer

**The text.** Money, §3, Three declarations: the vault, the routing and the custody declarations "are not acts of this part: each is a declaration (Identity, §3) carried by a genesis or a rotation … so each is made and changed by the chain key alone (Identity, rule 14)". Identity, rule 14: "For each pair of specification and kind, the latest value in the counting chain stands; a value of `null` removes the kind … What a declaration means, and what a verifier does with its value, is the specification it names, which reads it from the identity chain." Money's §7 gives answers of acts only.

**The finding.** A rotation that carries a vault whose value is garbage still counts (it is Identity's act, and Identity does not read the value). Identity says the latest value stands; Money says nothing of a value it cannot read. Whether the payee then has the earlier vault, or no vault, is not said; a receipt to a vault entry turns on it (rules 2 and 5). The same for a routing or custody declaration that names no hash, or has the wrong number of items.

**What cannot be the answer.** Not "invalid" of the chain act: the chain act is Identity's, and a Money mistake must not break an identity chain. Not "the earlier value stands": Identity says the latest stands, and an owner who meant to replace a vault after a compromise would keep the old one live without knowing.

**Options.** (a) Read as none: a declaration of this part whose value is outside its form is read as if the kind had been removed; from that chain act on, the payee has no vault, no routing declaration or no custody declaration, as the kind says, until a later chain act declares one. The consequences fall out of the existing rules: a receipt to such a vault fails rule 5(b), *not valid*; routing falls to the flow by default (rule 3); custody asks nothing (rule 5). A client displays it to the owner (client conformance). (b) Read as the earlier value, rejected above. (c) Make it Identity's: a declaration whose value its specification cannot read is "no declaration" for every specification, written once in rule 14. Same effect as (a), said once for all layers, but it reaches into Identity.

**The lead's lean: (a), in Money's §3,** one sentence after the proposal's part C (which already lists what is outside each form). Changes: the text; the code's answer for a declaration is already "outside the form" and only its reading changes; no vector.

## 3. Two vaults in one chain act

**The text.** Identity's genesis and rotation carry `declarations`, `? [+ declaration]`, a list; `declaration = [ spec, kind, value ]`. Rule 14 orders values by their place in the chain ("the latest value in the counting chain stands") and says nothing of two declarations of one specification and kind inside one chain act. Development, for its own lists: "A list of field 2, 13, 14 or 16 out of order, or with an entry twice, is outside the format: not a Development act".

**The finding.** One rotation can carry two vaults. `paid` names a chain act and a position; no byte says which vault's positions.

**Options.** (a) Identity's format: within one chain act, each pair of specification and kind appears once; a chain act that carries a pair twice is outside the format, not an Identity act. The pattern is Development's for a list with an entry twice. A genesis so written founds nothing; a rotation so written does not count and the owner rotates again. The fault is the owner's client's, under the chain key. (b) Identity's rule 14, lenient: where one chain act carries two declarations of one pair, the last in the list stands. Deterministic, breaks nothing, keeps a malformed act counting. (c) Money alone: two vault declarations in one chain act, none is read (item 2's "none"). It answers for Money's kinds only; the same fault exists for every specification's declarations.

**The lead's lean: (a).** The slot is keyed by the pair, and a key twice is refused everywhere else in the core. It is one sentence in Identity's §3 under the two `declarations` rows, and a row in Identity's §7. Changes: the text (Identity); Identity's code and a vector, in Identity's own session after the merge; Money's code, nothing.

## 4. The payee pointer's version: 0, or 1 with `previous`, or later without it

**The text.** The payee pointer's `version`: "1 for the payee's first payee pointer, then the previous version plus one"; `previous`: "from version 2 … absent only at version 1". The proposal puts version 0, version 1 with field 2, and a later version without it, outside the format: *not a Money act*. The two other numbered lines of the core say, in their §3: "Version 0, version 1 with field 1 written, or a later version without it, is invalid" (Identity's routes; Envelopes' encryption key, with a row in its §7).

**The finding.** One fault, three lines, two words.

**Options.** (a) Money says what the other two lines say: the sentence "Version 0, version 1 with field 2 written, or a later version without it, is invalid" under the payee pointer's table, a row in §7, and the format leaves the three cases inside. (b) Keep the proposal's word for Money, and leave the other two lines as they are: the three numbered lines then answer one fault with two words. (c) Move all three to the format's word; it reaches Identity and Envelopes.

**The lead's lean: (a).** The frame's §3 treats the three numbered lines as one thing read by three parts; one fault, one word. Changes: the text (one sentence, one §7 row); the code (three cases move from the format to a rule; the session said so); three vectors change their expected answer.

## 5. A private payee pointer

**The text.** Money, §3: "The payee pointer is a public act; the other three are private by default." Under the type: "A public act." No rule gives the answer for a payee pointer that is private. Envelopes, rule 4, for the core's other public line: "An encryption key (type 4) is a public act, and a private one is invalid", with a §7 row. Which acts are public is read from the outside (Envelopes decides how a private act is sealed and reaches its recipients).

**The finding.** A payee pointer sealed to a few recipients is a flow nobody else can see, on a line everyone must be able to follow; the text names no answer. The code does not check it.

**Options.** (a) As Envelopes says of the encryption key: "A payee pointer is a public act, and a private one is invalid", in rule 1 or under the type, with a §7 row. (b) Say nothing: a private pointer is one no payer can find, and the harm falls on the payee alone. But a private pointer in the line still makes the line's next version name it, so the public line has a hole in it that only the recipients can read; (b) leaves rule 1's "unbroken" unreadable for everyone else.

**The lead's lean: (a).** Changes: the text (one sentence, one row); the code (one check, read from the outside; the session said so); a vector.

## 6. A payee pointer signed by someone else

**The text.** The payee pointer's `payee`: "the identity this pointer is for, its signer; or, made for an agreement (rule 4), that agreement's root". Rule 7, for the invoice: "An invoice is signed by its payee: a verifier MUST check that the invoice's `payee` is its signer … an invoice whose signer is neither the payee nor acting for a payee agreement is invalid." No such sentence exists for the payee pointer. Rule 5(b) asks of a receipt that "the pointer or vault `paid` names is the payee's own, a payee pointer whose `payee` names the payee"; rule 1 reads the line from `previous` and `version`.

**The finding.** Read by the letter, a stranger can sign a payee pointer whose `payee` names the victim: rule 5(b) is met by the words "whose `payee` names the payee", and the stranger's version 1 forks the victim's line at its start (rule 1, two of version 1). Nothing says the pointer is nobody's.

**Options.** (a) Rule 1 gets the invoice's sentence: "A payee pointer is signed by its payee: a verifier MUST check that `payee` is its signer, or, where the pointer carries `for`, the root `for` names (rule 4); a payee pointer whose signer is neither is invalid, and is no act of the payee's line." Invalid fits the frame: the signer and `payee` are the act's own bytes. (b) Leave rule 1 and tighten rule 5(b) to "signed by the payee": it closes the receipt and leaves the fork of the line open.

**The lead's lean: (a).** Changes: the text (rule 1, and the §7 row that lists rule 7's invalid gains the pointer); the code (one check, when the rules are coded); a vector.

## 7. An act made for one payee that names another

**The text.** Rule 4: "a payee pointer or an invoice so made [for an agreement] names in `payee` that agreement's root". Rule 7: "an invoice whose `for` names the root its `payee` names is not invalid for its signer, this part showing it and Agreements deciding whether it counts". The frame, §4: "An act that carries `for` is made in that agreement's name."

**The finding.** No answer where `for` names agreement A and `payee` names the signer, or agreement B. Rule 7's letter lets the first case pass, the payee being the signer: an invoice made in A's name, asking that the signer be paid.

**Options.** (a) One sentence in rule 4: "A payee pointer or an invoice that carries `for` and whose `payee` is not the root `for` names is invalid." The contradiction is in the act's own bytes. (b) Shown, Agreements deciding: but Agreements has nothing to decide; the act claims two payees at once.

**The lead's lean: (a).** Changes: the text (one sentence; a §7 row); the code (one check); vectors.

## 8. `paid` pointing at nothing

**The text.** `paid`: "a payee pointer act and the rail in it; or a chain act carrying a vault declaration and the entry in it; or … the receipt refunded"; in the proposal, by position. Rule 5: "Where `paid` names an act the verifier does not hold, the receipt is unchecked." Rules 13 and 14, for `answers` and `closes`: "A receipt whose `answers` names a held act that is no invoice is not valid"; "An invoice end whose `closes` names a held act that is no invoice is not valid".

**The finding.** Three cases no rule answers: a position past the end of the list; a chain act held that carries no vault declaration; a held act that is neither a payee pointer, a chain act nor a receipt. The bytes cannot tell; only the act held can.

**Options.** (a) Rule 5 gets the sentence rules 13 and 14 have: "A receipt whose `paid` names a held act that is not of the kind its case says, a chain act that carries no vault declaration, or a position its list does not have, is not valid." (b) Invalid: wrong, since the act named must be held to tell.

**The lead's lean: (a).** Changes: the text (one sentence; the §7 row of rules 13 and 14 gains rule 5); the code (when the rules are coded); vectors of acts, not of formats.

## 13. A refund's `paid`

**The text.** The receipt's `paid` is required. Rule 16: "A payment to a refund route is read by rule 5 as if the payer had named the route as its own entry … Such a receipt MAY name the receipt refunded in `paid`". The proposal's third case of `paid` is "2, for a payment to a refund route, the receipt refunded".

**The finding.** A refund route is an entry of no pointer and no vault, so a refund receipt has nothing true to put in `paid` but the receipt refunded: the bytes make the MAY a must. And where the receipt named carries no refund route, or one that counts for nothing (rule 16: only the payer's receipt's counts), no rule gives the answer.

**Options.** (a) Rule 16: "Such a receipt names the receipt refunded in `paid`" (the MAY becomes the rule), and: "where the receipt named is held and carries no refund route that counts, the refund receipt is not valid; where it is not held, unchecked." The MAY on answering an invoice stays. (b) A fourth case of `paid` carrying the route itself: more bytes, and a route no act declared.

**The lead's lean: (a).** Changes: the text (rule 16, two sentences); the code (the format already has the case; the rule follows); a vector.

---

## 9. The same entry twice

**The text.** `rails`: `[+ rail]`, "the entries, in order of preference"; the vault's `entries`, "one or more entries". Development refuses a list "with an entry twice" in four of its fields. Rule 5(a) compares the entry the Module states as paid with "that entry"; the Module sees an address, the receipt names a position.

**The lead's lean.** The format refuses it, as Development's does: "A list of `rails`, or of a vault's `entries`, with an entry twice is outside the format." One sentence in §3; two vectors. Harmless either way for checking, since 5(a) compares entries and not positions; the sentence buys one answer where there would be two positions for one entry.

## 10. The unit is never compared with the entry

**The text.** A vault entry names a unit; a receipt's `amount` names a unit; rule 5(a) compares the rail Module and the entry, not the unit.

**The lead's lean.** Rule 5(a) adds: "and, where `paid` names a vault entry, the receipt's unit is the entry's". It joins item 12's word (not valid). One clause; one vector.

## 11. A receipt whose amount the proof denies

**The text.** Rule 9: "the receipt's `amount` is that amount, the Module's answer deciding where they differ (rule 11)". §7: "not valid | a receipt that states what the proof, or the payer's receipt, denies | rule 11". Rule 11's procedure is for two receipts that disagree; for one receipt alone the two sentences pull apart: rule 9 lets it stand with the Module's amount, §7 says not valid.

**The lead's lean.** One word: a receipt whose `amount` is not the amount the Module's answer states, in value or in unit, is not valid; rule 9's "the Module's answer deciding where they differ" goes, and rule 11's "on the amount, the Module's answer decides" becomes "a receipt whose amount is not the Module's is not valid". A receipt is a record of what the proof shows, and a record that states otherwise counts for nothing, which is what §7 already says. Changes: the text (rule 9, rule 11, §7 row by rule 9); the code when the rules are coded.

## 12. Rule 5(a) and rule 9 give one receipt two words

**The text.** Rule 5: "A verifier MUST answer invalid of a receipt that fails (a), and not valid of one that fails (b) or (c)". Rule 9: "A receipt whose `rail` names no rail Module is not valid." A receipt whose `rail` names no rail Module fails both. And (a) is read from the pointer act and the Module's answer, where the frame's invalid is "the act's own bytes", "never invalid where an act the verifier does not hold could change the answer" (§5).

**The lead's lean.** Rule 5's three conditions all answer not valid; the §7 row "invalid | a receipt whose `rail` is not the rail Module of the entry its `paid` names …" moves to not valid. Invalid stays for what the act's own bytes show (items 4 to 7). Changes: the text (one sentence in rule 5, one §7 row).

## 14. A payer that is an agreement

**The text.** Rule 11: "A receipt is signed by whoever brings the proof in, the payee or the payer, a side that is an agreement making it for the agreement (rule 4)". The invoice's `to`: "the payer it is addressed to, an identity". Rule 11: a receipt "is the payer's where its signer is the identity that invoice names in `to`". Rule 12 reads the payer from `to`.

**The finding.** Rule 11 speaks of a payer that is an agreement; `to` cannot name one, and no payer's receipt can be an agreement's.

**Options.** (a) `to` names "an identity, or an agreement's root"; the payer's receipt is one signed by the identity `to` names or made for the agreement `to` names (`for`), Agreements deciding whether it counts (rule 4). The refund route of such a receipt is the agreement's. (b) Agreements never pay: drop "a side that is an agreement" from rule 11. An agreement that pays a supplier is a plain case (a co-op paying), so (b) narrows what people can do.

**The lead's lean: (a).** His view is needed: whether an agreement is ever the payer. Changes: the text (`to`'s cell, rules 11 and 12, §2 Payer); the code's format does not change (a hash is a hash); the rules follow.

## 15. `text` beside `serves`, or beside `answers`

**The text.** §3, The route to a text: "An invoice reaches it through the act its `serves` names, by that act's own route (Agreements), and otherwise by `text`. A receipt reaches it through the invoice its `answers` names, and otherwise by `text`." `text` is "allowed beside" `serves` and `answers`, and no rule reads it there.

**The finding.** An invoice with its own text at hand is unchecked for its text whenever the act it serves is not held, because the route goes through `serves` first.

**The lead's lean.** Reverse the order: an invoice reaches its Text act by `text` where it carries one, and otherwise through the act its `serves` names; the receipt the same with `answers`. The act's own human form is then the one its header is compared with, and `serves` not held still makes `serves` unchecked on its own (rule 8), not the text. Changes: the text (two sentences in §3); no bytes.

## 16. Two fields called `to`

**The text.** The invoice's field 2 is `to`, "the payer it is addressed to"; the outside's field 6 is `to`, the act's recipients (the frame). An invoice may carry both, naming different identities. Money names the invoice's `to` in nine places (§2, rules 8, 11, 12, §8).

**The lead's lean.** Rename the invoice's field `payer`; the number stays 2. Names are the text's, not bytes. Changes: the text (nine places in Money, §8's "an invoice's `to` takes none" among them); the code's field names; no vector's bytes.

## 17. `rail` is three things

**The text.** §2: a rail is a network. §3: `rail = [ module: hash, address: bstr ]`, the form. The receipt's field 0 is `rail`, "a hash: the rail Module that carried the payment", only the Module.

**The lead's lean.** The receipt's field 0 becomes `rail module`; the form keeps `rail`; the concept keeps the word. Task 6's socket sentence follows ("Asked through a receipt's `rail module`"). Changes: the text (the field's name, rules 5, 6, 9, task 6, §7 rows); no bytes.

## 18. Development's `needs` cannot reach a declaration

**The text.** Development, field 14 `needs`: "the fields that an act naming this cMIP in a socket must carry for it … by their numbers in the format of the layer whose socket it fills" (written for Terms, Agreements 5.9.4). The sockets of tasks 16 and 17 are declarations, which have no numbered fields; a routing or custody cMIP can state no need.

**The lead's lean.** Development's row says: for a cMIP whose socket is a declaration, field 14 is not carried; what such a cMIP needs is in its parameters, in its own form. One clause in Development's §3, at field 14's row, whose kinds table says a cMIP "MAY carry … 14". Changes: the text (Development); Development's code in its own session.

## 19. "The vault's value carries `entries`"

**The text.** §3, Three declarations: "The vault's value carries `entries` … the routing declaration's value carries `routing`, and the custody declaration's `custody`". Once numbered, "carries" reads as a field inside a map; the value is the list, or the pair, itself.

**The lead's lean.** The proposal's part A already says it ("A declaration's value is one of these forms itself, with no map around it"). Enters with the encoding; nothing to decide.

## 20. Two places still leave the bytes to the encoding

**The text.** Money's §6, two bullets ("The type numbers … the encoding's, fixed with the chapter"; "The vault entry's form, and the form of `paid` … their encoding is the encoding's"); the frame's §8, "Money's is the encoding's".

**The lead's lean.** The proposal's parts D and E: the two bullets go (or one line stays, as Development's §6 does for its late fields: "as §3 gives them"), and the frame's sentence ends at "that layer's part's". Enters with the encoding; his choice between the bullet going and the one line staying.

---

## The correction the session recorded, for the record

A payload key that is not an unsigned integer is a key the format does not list: *not a Money act* (the frame, §3, Closed formats). A key that appears twice is refused by the encoding: *not an act* (the frame, §3, Keys). The vectors hold one of each. The session's reading of the frame; nothing to decide unless he reads it otherwise.

## What the rules' session needs after the answers (the report, part 6)

The shape of a rail Module's answer (the word, the amount, the entry reached, by position or by address, which payment a proof is, the trusted party); the shape of a routing cMIP's answer (the first two cases of `paid` would serve); how a payment is ordered against a rotation or a later pointer (rule 5 says the proof "is what would show it"; task 6 does not list it among what a Module produces); Identity's declarations and rule 17 in code; Agreements' power and `resolve` for a pointer made for an agreement; Development's rail Module fields; `core/src/chain.rs` moved off the older Money. None of these is a question for the morning; they are the next session's brief.

---

## The answers, as they come (his word, recorded in the ledger; the edits in `decided-edits.md`)

- **1.** Not valid ("So not valid it is", 10:46). `text` is "no" in the invoice's and the receipt's tables; the sentence under each table says not valid. Code: the two cases leave the format and become a rule's check; two vectors change their expected answer.
- **2.** Read as none, Money's own sentence in §3 under Three declarations ("Let’s use money’s own sentence pls", 10:57). Code: nothing in the formats; the reading is the rules' session's. A note for Development kept for later.
- **3.** Identity's format refuses it ("Yes pls", 11:02): a pair of specification and kind twice in one chain act is not an Identity act; a §7 row. Identity's code and vectors, in Identity's session; Money's code, nothing.
- **4.** Invalid, as the other two numbered lines ("Agreed, layers should, where possible, be “governed” in similar ways.", 11:05). Code: the three cases leave the format and become a rule's check; three vectors change their expected answer.
- **5.** Invalid, as Envelopes' encryption key ("Agreed", 11:06). Code: one check read from the outside; one vector.
- **6.** Rule 1 gets the invoice's sentence; invalid, and no act of the payee's line ("Agreed with your lean", 11:08). Code: one check; one vector.
- **7.** Invalid, one sentence in rule 4 ("Agreed", 11:10). Code: one check; vectors for the pointer and the invoice.
- **8.** Not valid, the sentence of rules 13 and 14 in rule 5 ("Agreed.", 11:12). Code: the rules' session; vectors of acts.
- **13.** The MAY becomes the rule; not valid where the named receipt carries no route that counts ("No need for more bytes if less can do. Agreed with your lean", 11:16). Code: the format has the case; the rules' session; one vector.
- **9.** Refused in the format ("Agreed with refusal. Shape it right or it won’t work", 11:18). Code: two checks in the formats module; two vectors.
- **12.** All three conditions of rule 5 answer not valid ("Agreed", 11:23); the §7 rows merged. No bytes.
- **11.** Not valid ("Agreed. Not valid. This is key. There is an act there is proof, matching them is key", 11:43); rules 9 and 11 and the §7 row. No bytes.
- **10.** The unit clause under rule 5(a), not valid ("Yes.", 11:52). Code: the rules' session; one vector.
- **14.** An agreement can be the payer; `to` may name a root; the payer's receipt is made for it (his framing of 12:00, recorded whole). No bytes.
- **15, 16, 17, 18.** The route by `text` first; `payer`; `rail module`; field 14 not carried for a declaration socket ("Agreed on all", 12:03). No bytes.
- **19, 20.** Enter with the encoding; nothing to decide.

*All twenty answered by 12:03 on 30 December; the encoding entered the text at 12:40 (pull request 836); the rules session and the stranger's second read returned at 14:53 (pull requests 840 and 841); their findings are folded in `2026-12-31-money-second-coffee.md`. Next: the encoding enters the text (the proposal's parts A to E with the names as they now stand), listed in `decided-edits.md`; then the codemeister's session for the code and the vectors against the answers above, with part 6 of the report as its brief; then a fresh Opus 5.5 read.*
