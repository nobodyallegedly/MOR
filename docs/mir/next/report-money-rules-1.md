*The codemeister's report on Money's formats and first rules, 30 December 2026: a record of work and no decision.*

# Money: the formats to the text, and the rules the act's own bytes decide

## 1. What was read, and where the work is

- **The text**: `docs/mir/next/MIR.md` at commit `dcde58a7` (sha256 `f2360d96…`, 1,946 lines). It was the same file on `main` when the branch was cut, at `7b6f940c`.
- **The branch**: `claude/money-rules-1`. The code and the vectors are commit `bf2b56ac`; this report is the commit after it.
- **What passes**: `cargo build`; `cargo test -p mor-core`, 589 pass, 0 fail, 1 ignored (583 before); `check.py`, 767 vectors agree (732 before); `money_check.py`, 198 agree (163 before). The WebAssembly crate builds for its target. Every vector file regenerates byte for byte, and `money.json` is the only one that changed. No warning was added.
- **`cargo fmt`** was run on the new files and on those already formatted. 117 files of the tree are not, the older Agreements module and `chain.rs` among them, and formatting them would bury this change.

## 2. The formats

- **Names**: the invoice's field 2 is `payer`, the receipt's field 0 is `rail module`.
- **Now within the format**, and answered by a rule instead: the payee pointer's three version cases; an invoice with neither `serves` nor `text`; a receipt with neither `answers` nor `text`.
- **Now outside it**: an entry twice in `rails` (not a Money act) or in a vault (read as none).
- **A declaration outside its form**, or of a kind Money does not define, is read as none, under its kind. The code gives that as an outcome of its own, never as a fault of the chain act.
- **The second checker**, `money_check.py`, is written again from the text's §3 and the rules of part 3 below. It was given eleven wrong files, each with one thing changed, and refused all eleven.

| vectors in `money.json` | before | now |
| --- | --- | --- |
| payee pointer (type 0) | 3 within, 23 not a Money act | 6 within, 21 not a Money act |
| receipt (type 2) | 4 within, 29 not | 5 within, 28 not |
| invoice (type 6) | 4 within, 18 not | 5 within, 17 not |
| invoice end (type 7) | 2 within, 9 not, 1 not an act | the same |
| types Money does not define | 5 not | the same |
| vault (kind 0) | 3 within, 4 outside | 3 within, 5 read as none |
| routing and custody (kinds 2 and 3) | 6 within, 10 outside | 6 within, 10 read as none |
| kinds Money does not define | 4 outside | 4 read as none |
| values of the forms on their own | 38 | 38 |
| the rules of part 3 | none | 33: 17 payee pointers, 10 invoices, 6 receipts |
| **in all** | **163** | **198** |

## 3. The rules

They are in `core/src/money/rules.rs`. It gives one answer for each rule that has one, with the rule and the act it names. It never folds two into one, and never says valid: an empty list means only that these rules find nothing against the act.

| of what | the text's sentence | answer | vectors |
| --- | --- | --- | --- |
| payee pointer | type 0: "A public act, and a private one is invalid" | invalid | 2 |
| payee pointer | type 0: "Version 0, version 1 with `previous` written, or a later version without it, is invalid." | invalid | 4 |
| payee pointer | rule 1: "a payee pointer whose signer is neither is invalid, and is no act of the payee's line" | invalid | 3 |
| invoice | rule 7: "an invoice whose signer is neither the payee nor acting for a payee agreement is invalid" | invalid | 2 |
| payee pointer, invoice | rule 4: "one that carries `for` and whose `payee` is not the root `for` names is invalid" | invalid | 3, 2 |
| payee pointer, invoice | rule 4: "answers shown for the rest, naming the agreement"; of an invoice, rule 7 too: "this part showing it and Agreements deciding whether it counts" | shown, naming the agreement | 1, 1 |
| payee pointer, invoice, receipt | §3: "An act whose fields reach no Text act is not valid" (the frame, §4) | not valid | 3, 2, 2 |
| the same three | §3: "one whose route runs through an act the verifier does not hold, or holds and cannot open", "is unchecked" | unchecked, naming the act | 3, 2, 2 |

- One vector carries five faults and gets five answers. Seven get none.
- **How far the route is followed**: to the act `text` names, or, where the act carries no `text`, to the act `serves` or `answers` names, and no further. Where that last act is held the answer is unchecked, naming it: "A verifier that stops before it has followed every act an answer rests on answers unchecked, and says how far it followed" (the frame, §5). A test shows this, and no vector.
- **A Text act** here is an act of Text, type 0, its payload in the format (the frame, §4; Text, rule 14).
- **Of a receipt**, nothing but the route; **of an invoice end**, nothing beyond the format.

## 4. The chain verifier

**What it does now.** Told which specification Money is, and which Text is, `core/src/chain.rs` reads Money's acts by the formats and the rules above, and no longer by the older draft. It gives Money's answers apart from Identity's, and neither changes the other.

**What changed in its contract**, each the smallest change that carries the text's answers:

- `knowing_money(money, text)` is new. A verifier not told says nothing of Money, as of any specification it does not know.
- `Verifier::money(act)` is new: "not a Money act" with where the fault lies, or every answer with its ground.
- `Status` has one new word, `NotValid`. `status` gives one word for an act and cannot carry two parts' answers, so it is only kept from saying valid against Money: "not a Money act" and invalid are its `Invalid`, as for every other part; not valid is `NotValid`; unchecked is its `Unknown`; shown changes nothing.
- `Held.money` is gone. The older draft's check of its own acts sits in `Held.format`, with the other older formats.
- It holds an act only once opened. A Text act held and not opened is therefore answered as one not held: the same word, under the frame's §4 where the rules alone name Money's §3.

`price_tag` and `TagCount` keep their names, and their code moved to `core/src/chain/older_money.rs`. In `core/src/text.rs` the check of a Text act's payload is now a function of its own, unchanged, so that the route can ask it.

**What still rests on the older Money**: the older Agreements module, which was not touched, with what it asks of the verifier (`with_mirs`, `status`, `price_tag`); its tests, and the Money and Agreements cases of `verdicts.json`; and the browser bindings (`wasm/src/lib.rs`, `money_js.rs`). The bindings gained the new word because the build needs it. They never call `knowing_money`, so a page cannot yet ask about the text's Money.

## 5. What writing the rules found

Eighteen items, reported and not fixed. Items 1 to 4 come first: without them the next session cannot say which pointer counts, or what is settled.

**The payee's line, and what counts**

1. **A stranger's pointer that writes its victim in `for` too.** Item 6 of the earlier report was a stranger's pointer forking its victim's line. Rule 1 now ends that: "a payee pointer whose signer is neither is invalid, and is no act of the payee's line". But a stranger who writes the victim's identity in `payee` and also in `for` passes rules 1 and 4, `payee` being what `for` names, and is shown like any pointer made for an agreement. What speaks against it is the frame, §4: "where the act `for` names is held and is not one that begins an agreement, the act is not valid". Not valid is not invalid, and no sentence takes a pointer that is not valid off the payee's line. By the letter it forks the line from its start ("two of version 1", §7), as before. Rule 1 can also be read the other way: a person's identity is no "root", so the pointer is invalid and off the line once the victim's genesis is held. The two readings give two words and two outcomes. The code answers shown, and a test holds it. An invoice so written passes rule 7 in the same way.
2. **Which faults keep a pointer from counting.** Rule 1 counts "the latest act of that line while it is unbroken and unforked", and takes out a pointer for two faults: the wrong signer, and being left out or disowned. Of one invalid for its version, for being private or under rule 4, only the frame's general sentence speaks: "An invalid act counts for nothing" (§5). Of one that is not valid (its `text` names no Text act) or unchecked (its Text act is not held), nothing does. So a payer who holds a pointer and not its text cannot tell whether to pay by it. Of an agreement's line, Agreements says it: "one that does not count is no tip" (5.7.2).
3. **Settled, of an invoice that is not valid.** Rule 15 asks for an invoice end that closes the invoice, and "a receipt that is valid under rules 5, 9 and 11, answers that invoice (rule 13), and moved, in the invoice's unit, at least the invoice's amount". Nothing in it reads the invoice's own answer. An invoice with neither `serves` nor `text` is not valid, and by the letter it can be settled.
4. **A version that skips.** Field 1's cell says "then the previous version plus one", and §7 calls invalid "a payee pointer whose version departs from its format's rule". The sentence under the table names three cases, and version 5 naming a held version 2 is none of them. It is seen only by reading another act, so it is not the frame's invalid, "the act's own bytes show" (§5). It has no word. The code answers the three cases.
5. **Rule 1's letter refuses every agreement's pointer.** "a payee pointer whose signer is neither is invalid": the signer of a pointer made for an agreement is a person, neither the payee nor the root. Rule 7 says what is meant, "neither the payee nor acting for a payee agreement", and the code reads rule 1 so.
6. **Two first pointers of one agreement.** Two of version 1 are a fork (§7, rule 1). Rule 4 leaves a fork among an agreement's pointers to Agreements, whose sentence covers two acts that "name the same `previous`" (5.7.2). Two of version 1 name none, so by that letter a resolve has no fork to end.

**One thing, said two ways**

7. **An entry twice in a vault.** The bullet on `rail` (§3): "A list of `rails`, or of a vault's entries, with an entry twice is outside the format: not a Money act." "Outside a declaration's form" (§3) has "a list with an entry twice" among what is "read as none". A declaration is no act of this part, so the code reads it as none.
8. **Several entries of one unit.** The table of kinds (§3): "several of one unit allowed on different rails". "Outside a declaration's form" refuses only the same entry twice. Two entries of one unit on one rail Module, with two sources, are within the form, though the table seems not to allow them. The code admits them.
9. **Invalid, in an agreement's name.** Rule 4 makes an act with `for` invalid where `payee` is not the root, and then says that "settled, closed or invalid in an agreement's name is never this part's alone". Type 0's two sentences are this part's alone as well. The code answers invalid whether or not the act carries `for`.
10. **A wrong `text` beside a right `serves`.** §3: an invoice reaches a text "by `text` where it carries one, and otherwise through the act its `serves` names"; and "An act whose fields reach no Text act is not valid". Where `text` names no Text act and `serves` reaches one, the first sentence says not valid and the second does not. The code follows the first, and two vectors hold it, an invoice and a receipt.

**The answer's word, and the frame's definition**

11. **Read as none is no word of the frame's list.** "The list is closed: a verifier MUST give one of these words and no other" (the frame, §5). §7 has no row for it, though "a client displays such a declaration to the owner" (§3) and so must be told something. Of a kind Money does not define, "as the kind says" says nothing.
12. **Not valid, from the act's own bytes.** Rule 5 gives a reason for the word: "since each is read from acts beyond the receipt's own bytes". An invoice with neither `serves` nor `text` is not valid by its own bytes alone. The frame's §4 says so plainly, and the code follows it. A reader who takes rule 5's reason as the line between the two words will say invalid.
13. **A receipt whose `rail module` names a held act that is no specification.** Rule 9: "A receipt whose `rail module` names no rail Module is not valid." Development, §7: a verifier that holds such an act "answers unchecked for every act that names it as its specification, Module, unit, scheme or machine". One fault, two words.

**Cases the format admits and no rule answers**

14. **A held act of the wrong kind.** Rules 5, 13 and 14 say not valid of `paid`, `answers` and `closes`. Nothing gives the answer where a payee pointer's `previous` names a held act that is no payee pointer, or is another payee's; where `serves` names a held act that is none of Agreements' (rule 8 answers shown, whatever the act is); or where `unit` names a held specification that is no unit.
15. **A Text act that does not stand itself.** It may be invalid ("a Text act that carries `objects` is invalid", Text, rule 14), or left out or disowned by its signer's rotation (Identity, rule 17). Whether an act whose `text` names it reaches a Text act is not said. The code takes it as reached, and no vector holds it.
16. **A Text act not held has no row in §7.** The table has "a route through an act held and not opened", and the acts of Money and of Agreements not held. The frame's §4 gives the word, unchecked, and the code follows it.

**Two readings the next session's rules will meet**

17. **A list, or one entry.** Rule 3 takes task 16's answer, "one entry of the payee's pointer or vault"; with no routing declaration the answer is "the counting payee pointer's `rails`, in their order of preference". Rule 5(c) asks that the entry paid be "the one rule 3 gives for that payment". Whether a payment to the second rail of the flow passes, or is not valid, is not said.
18. **The signer, where an act carries `for`.** Rules 11 and 14 tell whose a receipt is, and who closes an invoice, first by the signer alone. They do not say what that signer's act does when it carries `for` another agreement, nor what an invoice end without `for` does to an invoice made for an agreement and signed by the same person. By the rules' letter both count. By the frame's (§4) an act with `for` "is made in that agreement's name", and one without "MUST NOT later be counted as made for anyone".

## 6. What the next session needs

From part 6 of the earlier report:

- **Answers to its part 5**: given, all twenty, and in the text. In their place now stand items 1 to 4, 17 and 18 above.
- **The shape of a rail Module's answer**: still open. Rules 5, 9 and 11 read from it the word, the amount and its unit, the entry reached, which payment a proof is, and the trusted party. The text says what it holds and gives no form, nor whether the Module names the entry by its position or by its address.
- **The shape of a routing cMIP's answer** (task 16): still open, item 17 with it; and of a custody cMIP's (task 17).
- **How a payment is ordered against a rotation or a later pointer** (rule 5): still open. Rule 5 says that the rail Module's answer under task 6 is what would show it, and task 6's list of what it produces names no order. Where the order is lacking, rule 5 says that condition (b) "is not shown", and not what the receipt is then.
- **The other parts' code at the text**: still open.
  - *Identity*: a chain act that carries one pair of specification and kind twice is not refused; a left-out or disowned act is still answered by the older draft's words, void or disputed.
  - *Agreements*: which acts begin an agreement (item 1); the power, and the resolve, for a pointer made for one (rule 4); the route from the act `serves` names to its Text act.
  - *Development*: `development.rs` reads a rail Module's fields 5, 11 and 13 as an earlier draft had them, to be checked against the text.
- **`chain.rs` off the older Money**: done, for acts under the text's `MONEY`.

New with this session:

- **The held-acts contract.** A rule that reads another act needs that act's own answers, from Money and from the parts below, and what each answer does to it (items 2 and 3). `rules.rs` has the three ways of holding an act: not held, held and not opened, opened. `chain.rs` holds opened acts only.
- **Answers that need nothing more from the text**, left out by this session's scope: `for` shown on a receipt and on an invoice end (rule 4); `serves` shown, or unchecked where not held (rule 8); a receipt without `answers` (rule 13), and its refund route, which cannot count (rule 16).
- **The inside's field 7.** `act.rs` still reads it, as the older draft's acknowledgements. The text says that it is not written, so an act that carries it is not an act; of one of Money's the chain verifier says unknown, or invalid.
