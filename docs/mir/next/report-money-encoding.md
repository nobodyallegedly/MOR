*The codemeister's report on Money's encoding, 29 December 2026: a record of work and no decision. The numbers and forms it describes are a proposal, in `docs/mir/next/money-encoding.md`.*

# Money: the encoding, the code and the vectors

## 1. What was read, and where the work is

- **The text**: `docs/mir/next/MIR.md` at commit `644ad89c` (sha256 `1e887822…`). It was the same file on `main` when the branch was cut, at `3bf1819`.
- **The branch**: `claude/money-encoding`. The code, the vectors and the proposal are commit `7e436f97`; this report is the commit after it.

## 2. The numbers

| what | numbers | not written, and never reused |
| --- | --- | --- |
| types | 0 payee pointer, 2 receipt, 6 invoice, 7 invoice end | 1, 3, 4, 5 |
| payee pointer (0) | 0 payee, 1 version, 2 previous, 3 rails, 4 text | |
| receipt (2) | 0 rail, 1 proof, 4 amount, 10 paid, 11 answers, 12 text, 13 refund route | 2, 3, 5 to 9 |
| invoice (6) | 0 payee, 1 amount, 2 to, 3 serves, 4 text | |
| invoice end (7) | 0 closes, 1 settled by | |
| declaration kinds, under `MONEY` | 0 vault, 2 routing declaration, 3 custody declaration | 1 |

The reasons:

- **The types that survive keep their numbers** (payee pointer 0, receipt 2). Identity, Envelopes, Agreements and Development all kept the numbers of what survived their drafts and named the rest "not written, and never reused"; Money would be the one part that started again.
- **1, 3, 4 and 5 are left out** because the older draft gave them to the obligation, the claim, the release and the price tag, and code and vectors still hold such acts. An invoice numbered 1 would share its number with an old debt.
- **The receipt's fields** follow the same practice: what survives (rail, proof, amount) stays where it was, the seven fields that went are named, and the new ones start at 10.
- **The two new types** number their fields in the order of the text's tables.
- **Kind 1** was the older draft's clock, which the text no longer has.
- **What it gains, tested**: no act of the older draft, and neither of its declarations, reads as one of the text's.

The other way is to number afresh: types 0 to 3, fields without gaps, kinds 0 to 2. It is tidier to read and costs only that separation: an act names its part by fingerprint, so two drafts could not be confused after the freeze either way. The choice is his.

## 3. The forms

- **The vault entry** is `[ unit: hash, module: hash, source: bstr ]`. The source is a byte string, as a `rail`'s `address` is in the text: both are data only the rail Module reads. With `any`, the frame would check text strings and nesting inside bytes that are the Module's alone.
- **`paid`** is `[0, pointer, position]`, `[1, chain act, position]` or `[2, receipt]`. The first item alone tells the case. It is needed: all three name an act by 32 bytes, and a verifier that does not hold the act could not otherwise tell which is meant. The entry is named by its position, counted from 0, as the header's line M1 already reads it.
- **The declarations' values** are the forms themselves: a list of vault entries; `[cmip, params]` for routing and for custody, `null` for a cMIP that takes no parameters, as Agreements writes a socket. The cMIP must be a hash in the bytes.
- **A receipt's `proof`** is a byte string. The text gives it no kind ("in the form the payment cMIP and that rail Module define"); the reason is the source's.
- **Every case the text describes can be told apart by the bytes.** What the bytes cannot show is whether the act named is what the case says it is (part 5, item 8).

## 4. The code

- **New**: `core/src/money.rs`, the four types, the three declarations, `amount`, `rail`, the vault entry and `paid`, read and written, and the answer "not a Money act" with where the fault lies. It refuses to write what it would refuse to read. It has no rule of §4, and says so at its head.
- **Moved, not deleted.** The older draft's file is now `core/src/agreements/old_money.rs`, whole. Deleting it was not a small change: the older Agreements module is built on its obligations, claims and price tags throughout.
- **What another module needed**, each a change of path and nothing else: `core/src/agreements/` (`control.rs`, `mod.rs`, `open_formats.rs`, `pay.rs`, `view.rs` and six files under `view/`); `core/src/chain.rs`; the wasm crate (`lib.rs`, `money_js.rs`); the older tests, `core/test-support/control/acts.rs` and the example files that use the old types. `agreements_new/`, `identity.rs`, `envelopes.rs` and `development.rs` are untouched.
- **The chain verifier still judges the older Money.** `core/src/chain.rs` checks an act under the Money fingerprint it is given with the old formats, because the older Agreements tests need it. Given the text's fingerprint, it would answer wrongly of the text's acts. Nothing does that today; the next session must switch it.
- **The TypeScript bindings** also still speak the older draft.
- **Tests**: `mor-core` 583 pass, 0 fail, 1 ignored (579 before). The wasm crate builds for its target; its tests and the tools' pass.
- **Vectors**: 163 new, in `core/vectors/money.json`: 98 acts (13 within a format, 84 not a Money act, 1 not an act), 27 declarations (9 within, 18 outside), 38 values of the forms on their own. Both the library and `core/vectors/money_check.py`, written from the proposal and not from the Rust, agree on all of them. `check.py` in all: 732 agree. No earlier vector changed.
- **A file and a stand-in of their own.** The vectors are not in `verdicts.json`, whose Money cases are the older draft's, and they use another stand-in for `MONEY`, so that no act is read as both.
- **One repair outside Money**: `check.py` did not know the inside's field 11, `for`, and now reads it as a hash.
- **`cargo fmt`** was run on the new files only. The tree as it stands is not formatted, and formatting it would bury this change.

## 5. What writing the bytes found

Twenty items, reported and not fixed. Items 1 to 8 and 13 need an answer before the rules can be coded; the rest are smaller.

**One fault, two answers, or none**

1. **An invoice or a receipt that reaches no text.** The tables make `text` required "where `serves` is absent" (and "where `answers` is absent"), so an invoice with neither lacks a required field and is *not a Money act*. The sentence under the table says it "reaches no Text act (the frame, §4)", which is *not valid* (§7). One fault, two words. The code answers *not a Money act*.
2. **A declaration outside its form has no answer.** §3 gives "not a Money act" to acts, and says the declarations "are not acts of this part". Nor does anything say what follows: a rotation carrying a broken vault still counts, and "the latest value in the counting chain stands" (Identity, rule 14). Whether the earlier vault then holds, or the payee has none, is not said. Money may turn on it (rules 2 and 5).
3. **Two vaults in one chain act.** Neither Identity nor Money forbids two declarations of one kind in one genesis or rotation, or says which stands. `paid` then names an entry of one of two vaults, and no byte says which (rules 2 and 5).
4. **The payee pointer's version.** The text says `previous` is "absent only at version 1", which does not quite say that version 1 must lack it, and gives version 0 no answer. The proposal puts both outside the format. The same faults in the core's two other numbered lines, Identity's routes and Envelopes' encryption key, are answered *invalid*.
5. **A private payee pointer.** "A public act" (§3), with no answer for one that is not. Envelopes says that a private encryption key is invalid. The code does not check it.
6. **A payee pointer signed by someone else.** The table calls `payee` "its signer", and no rule gives the answer when it is not. Rule 7 does so for the invoice only. Read by the letter, rule 5(b) asks only for "a payee pointer whose `payee` names the payee", so a stranger's pointer naming the victim would pass it, or would fork the victim's line at version 1 (rule 1).
7. **An act made for one payee that names another.** Rule 4: "a payee pointer or an invoice so made names in `payee` that agreement's root". No answer where `for` names an agreement and `payee` names the signer, or another agreement. Rule 7 lets the first pass, the payee being the signer.

**Cases the bytes admit and no rule answers**

8. **`paid` pointing at nothing.** A position past the end of the list; a chain act that carries no vault; an act that is no payee pointer, chain act or receipt. For `answers` and `closes`, rules 13 and 14 say *not valid* of a held act of another kind; for `paid`, rule 5 speaks only of an act not held.
9. **The same entry twice.** Nothing forbids one rail, or one vault entry, twice in a list. Rule 5(a) asks that the entry the Module states as paid "is that entry"; the Module sees an address, and the receipt names a position.
10. **The unit is never compared with the entry.** A vault entry names a unit. A receipt in one unit paid to an entry for another passes rule 5(a), which compares only the rail Module.
11. **A receipt whose amount the proof denies.** Rule 9: the Module's answer decides "where they differ", which leaves the receipt standing. §7, under rule 11: *not valid* for "a receipt that states what the proof, or the payer's receipt, denies". Rule 11's own procedure is for two receipts that disagree; for one alone the two sentences pull apart.
12. **Rule 5(a) and rule 9 give different words for one receipt.** One whose `rail` is no rail Module fails both: *invalid* by 5(a), *not valid* by 9. And 5(a) is read from the pointer act and the Module's answer, where the frame's *invalid* is of "the act's own bytes", or of a part's check that no act not held could change (§5).
13. **A refund.** `paid` is required, and the text says that such a receipt "MAY name the receipt refunded in `paid`" (rule 16). There is no fourth case: a refund route is no entry of a pointer or a vault, so a refund that does not name the receipt can say nothing true in `paid`. The bytes make it a must. And where the receipt named carries no refund route, or one that does not count, no rule gives the answer.
14. **A payer that is an agreement.** Rule 11 speaks of "the payee or the payer, a side that is an agreement". The invoice's `to` is "an identity", and a receipt is the payer's only "where its signer is the identity that invoice names in `to`". An agreement cannot be named as a payer, nor bring in a payer's receipt.

**Fields read two ways, or by no rule**

15. **`text` beside `serves`, or beside `answers`.** It is allowed, and no rule reads it: the route goes by `serves` or `answers`, "and otherwise by `text`". Where the act `serves` names is not held, the invoice is unchecked even with its own text at hand.
16. **Two fields called `to`.** The invoice's field 2 is its payer; the outside's field 6 is the act's recipients. §3 names both `to` a few lines apart, and an invoice may carry both with different identities.
17. **`rail` is three things**: the network (§2), the form `[module, address]`, and the receipt's field 0, which is only the Module's hash.
18. **Development's `needs` cannot reach a declaration.** Its field 14 names fields "by their numbers in the format of the layer whose socket it fills". The sockets of tasks 16 and 17 are declarations, which have no numbered fields, so a routing or a custody cMIP can state no need there.

**Sentences that read differently once numbered**

19. **"The vault's value carries `entries`"**, and the same of `routing` and `custody`, reads as a field inside a map. The value is the list, or the pair, itself. The replacement says so.
20. **Two places outside Money's §3** still leave the bytes to the encoding: Money's §6 (two bullets) and the frame's §8, "Money's is the encoding's". The frame's opening also says that numbers retired before the freeze "are already so named, and stay so": true once Money names its own.

One correction to the task, for the record: a payload key that is not an unsigned integer is not refused by the encoding, only a key that appears twice is. The frame puts the first outside the shape; in a payload the answer is *not a Money act*, the second's is *not an act*. The vectors hold one of each.

## 6. What the rules' session will need

- **Answers to part 5**, items 1 to 8 and 13 first. Items 1, 4 and 5 would also change this code and its vectors.
- **The shape of a rail Module's answer.** Rules 5, 9 and 11 read from it the word, the amount, the entry reached, which payment a proof is, and the trusted party. The text says what it holds and gives no form; the code needs one for its own boundary with a Module, as does the entry: whether the Module names it by position or by address.
- **The shape of a routing cMIP's answer** (task 16): "one entry of the payee's pointer or vault". The first two cases of `paid` would serve.
- **How a payment is ordered against a rotation or a later pointer** (rule 5). The text says that the proof "is what would show it", and task 6 does not list it among what a Module produces.
- **The other parts' code at the text**: Identity's declarations and rule 17 as the text has them; Agreements' power and `resolve` for a pointer made for an agreement (rule 4), which stay *shown* until then; Development's rail Module fields. And `core/src/chain.rs` moved off the older Money.
