# The MIR, Money's part: report of session M2

*The scribe's, 12 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from 25f9a3ea (M1's last commit). M1's report is in this file's history at 25f9a3ea; I4's at 0320d26e, E1's at 4c10b7e3, I3's at 0503aab2, T1's at 2cf23c33, I2's at e92c7ab7, I1's at 1895b654. One pass on Money's part, placing his two answers of 11 December and the MOR lead's eleven (`docs/lead/notes/2026-12-11-answers-money.md`, every line the lead's, to check, but where it quotes him). The frame is touched only at §6; Identity's, Text's and Envelopes' parts are not touched.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

His warning, quoted, as the frame carries it (this pass touches Agreements only by naming its answer as Money's "shown"): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

## In plain words

M1 wrote Money's part from draft 15 and sent him two questions. He answered both. A payment that lands on a pointer its owner later disowned is not two rules contradicting: "Not a contradiction, but an unsettled “dispute”." and "Exactly. MOR stops at what it can compute. This is a clear “cannot compute” case. Humans have to settle it, and contest could follow if not settled right." So rule 5 no longer says such a receipt "counts": Money states both facts, the receipt and the disowning, and answers no more; the invoice is settled only if the payee signs an invoice end; whether an obligation was met is Agreements'. Where the acts do not show whether a payment came before or after a later pointer or a rotation, Money answers **not shown**, naming the rail's proof or an anchoring as what would show it. And conversion is not a socket of Money: "I think conversion is an agreement built above money."; task 7 leaves, its number kept unused. The lead's eleven are placed: five written, three listed for other passes, three needing nothing. The part is 270 lines and 6,470 words, against M1's 265 and 6,062.

## His two, placed

**Rule 5's last paragraph.** Before (M1):

> A receipt to the entry the receiver's chain showed at payment counts. Where the payee's chain declares a custody cMIP, that cMIP answers which receipt counts after a change of the chain key (task 17), and only what the sentence before does not reach, such as a payment made after the change; with none declared, that sentence alone.

After (M2), three paragraphs where there was one:

> "As the chain stood for that payment" is read from the acts held. Where they do not show the order of the payment against a later payee pointer for that payee, or against a rotation that changed the vault or left the pointer out, the second condition's answer is **not shown**, naming this rule, that order being its reason; the rail's proof, or an anchoring (task 11), where there is one, is what would show it.
>
> Where the payee's chain declares a custody cMIP, that cMIP answers which receipt counts after a change of the chain key, for a vault (task 17) (to check).
>
> The receipt states, by its rail Module, that the payment happened (rule 9). Where the pointer or vault entry it paid is one its owner's rotation left out or disowned (Identity, rule 34), Money states both and answers no more: it does not say that the receipt goes toward anything, and it does not say that it is not valid for the disowning. An invoice is settled only by an invoice end (rule 15), which is the payee's to sign (rule 14). Whether an obligation the payment was made for is met, not met or disputed is Agreements' answer, **shown**, naming the agreement (rule 4).

Two things met in placing it, each written the least and listed ("What needs a choice", 1 and 2): the note's "it does not say the receipt counts toward anything" and the check's "counts: 0" in the last paragraph met; the custody sentence, which keeps task 17's own words "which receipt counts", stands as its own paragraph before the last, and "counts toward" reads "goes toward". The note's "it does not say it is void" is written "it does not say that it is not valid for the disowning", in the frame's words, "void" being no word of the list; "for the disowning" keeps it from contradicting rule 5's second condition where a rotation is shown before the payment.

**Task 7's leaving**, by line:

- the part, head: "and the task that left" (the head names his answers);
- the part, §1: "It hands four tasks to cMIPs: payment (task 6), conversion (task 7), routing (task 16) and custody (task 17), §5." → "It hands three tasks to cMIPs: payment (task 6), routing (task 16) and custody (task 17), §5.";
- the part, §5: "Money's tasks are 6, 7, 16 and 17" → "Money's tasks are 6, 16 and 17"; "Where the conversion cMIP is named is open (§6)." out;
- the part, §5's table: row 7 out;
- the part, §6: "**Where the conversion cMIP is named** (task 7): no field of this part names it (to check)." out;
- the frame, §6, the table: "| 7 | Money | Conversion |" out;
- the frame, §6, "**The tasks.** One numbering for the whole document; a number is never reused." followed by one sentence: "Number 7, given to a task of Money's in its earlier drafts, which left the core, is not given here, and never reused." The frame gives no count of tasks after the table: nothing else changed.

The frame's changed lines: 3 (one sentence extended, one row out; by diff, 2 removed, 1 added).

## The eleven, placed

1. Ordinary change of pointer: **written**, by rule 5's not-shown paragraph ("a later payee pointer for that payee").
2. Rule 5's first condition: **written**: "A receipt that fails the first is **invalid**, naming this rule; one that fails the second or the third is **not valid**"; §2's list.
3. A2 as a common line: **listed** for the frame's next pass. A6's Money rows: **written** into the part as M4, `amount`, with "a receipt's M4" in "Matching" (the label M4 is the scribe's: "What needs a choice", 3).
4. Envelopes' "payment naming the bake": **listed** for Envelopes' next pass.
5. A refund's receipt: **written**: rule 16, "The receipt of such a payment MAY name in `paid` the receipt refunded."; the data table's `paid` row.
6. "Views SHOULD aggregate": **nothing to do**: it stays in the companion (8.6).
7. Envelopes' commitment sentence: **listed** for Envelopes' next pass.
8. The commentary's two clauses: placed with his item 3 (below).
9. The tasks' fourth column: **nothing to do**: kept, each row marked to check, as M1 left it.
10. Pending or unknown, no rail Module, the contrary receipt: **written**: rule 9, "A receipt whose `rail` names no rail Module is **not valid**, naming this rule; one whose proof its rail Module answers pending or unknown is **unchecked**, naming this rule."; rule 11, "the payee's contrary receipt is **not valid**, naming this rule, and stays shown beside it"; §2's list (**Unchecked** and **Not shown** added; **Shown** no longer lists the contrary receipt).
11. Version 0 and skipped versions; forks by `closes` and `previous`: **nothing to do**: the part says nothing, as answered.

Counted over the eleven listed in the prompt (1 to 7, 9 to 11): written 5 (1, 2, 3's A6, 5, 10); listed 3 (3's A2, 4, 7); nothing to do 3 (6, 9, 11).

## At payment: the five places, revised

The companion, 8.9, gives each in full.

1. Rule 3, client conformance, "as their chain stands": kept as written; a client's own reading when paying, which it can apply; no verifier reads it.
2. Rule 5, second condition, "as the chain stood for that payment": kept, followed by the not-shown paragraph quoted above.
3. Rule 5, "showed at payment": out, with the sentence.
4. Rule 5, "such as a payment made after the change": out; the custody sentence now "which receipt counts after a change of the chain key, for a vault (task 17) (to check)".
5. Task 17, accepts, "the payee's chain as it stood at payment and after the change" → "the payee's chain as the acts held show it, before the change and after; the rail's proof or an anchoring that orders the payment against the change, where there is one".

Revised 5. Still unshown: no place is left as a gap; where the rail does not anchor and no anchoring orders the payment, the order stays unshown and rule 5's second condition answers **not shown**. Task 17's default ("with no cMIP declared, rule 5's sentence alone, by default") rested on the sentence that left, and is not written ("What needs a choice", 2).

## The commentary

As written, after rule 2:

> *Included commentary.* MOR stops at what it can compute. A thief holding the signing key can point the flow elsewhere until the owner rotates, as with the inbox route (Identity, rule 13); a payment to a flow pointer its owner later disowned (Identity, rule 34) is a dispute for people to settle, of which Money states the facts (rule 5). The protocol's way to keep money out of a taken signing key's reach is not built beside the flow: it is the vault, which only the chain key changes, and the routing declaration that sends payments there, which only that key changes too (rule 3).

The clause on Identity's rule 34 ("the rotation leaves the thief's pointer not valid") is rewritten by his answer. **The routing clause is kept.** Why, against his test ("It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it"): rule 2 and the vault's definition say the vault changes only with the chain key, not that a payment reaches it; by rule 3, with no routing declaration, a payment lands in the flow. A commentary naming the vault alone would leave a builder to build the sending (a forward, a sweep from flow to vault), when the protocol already has a way: the routing declaration. The companion, 8.8, reads each clause.

## What was removed

For the lead's list (`docs/lead/removed-from-the-core.md`):

| What | From | Why |
| --- | --- | --- |
| "A receipt to the entry the receiver's chain showed at payment counts." | rule 5 | his answer: Money states both and answers no more |
| "and only what the sentence before does not reach, such as a payment made after the change; with none declared, that sentence alone" | rule 5, the custody sentence | rested on the sentence above |
| "with no cMIP declared, rule 5's sentence alone, by default" | task 17's row | rested on the same sentence (to check) |
| Task 7, Conversion: §1's clause, §5's number and sentence, §5's row, §6's item | the part | his: "I think conversion is an agreement built above money." |
| the row for 7 (Money, Conversion) | the frame, §6 | the same |
| "of a contrary receipt beside the one that decides (rule 11)" | §2, **Shown** | the lead's answer 10: the contrary receipt is not valid |
| "the rotation leaves the thief's pointer not valid (Identity, rule 34)" | the commentary | rewritten on his line (the lead's answer 8) |

## For Agreements' part

- M1's six: draft 26's Money citations (the companion, 8.13); whether an act of Agreements named by `serves` belongs to the agreement named in `for`; who writes an agreement's first pointer and resolves its forks (rule 4); whether an invoice end signed by another closes an invoice made for an agreement (rule 14); "settled in an agreement's name" (rule 15); task 18, for one payment answering several invoices.
- The note's item 5, the lead's: "the rule on a disowned act another party relied on reaches the pointer a party's receipt paid: an obligation whose payment landed on a pointer its payee disowned is **disputed**; a contest (task K7) may follow." Rule 5's last paragraph names it as Agreements' answer, shown.

## For the frame's next pass

- A2 (`for`) as a common line (the lead's answer 3).

The §6 gap is written.

## For Envelopes' next pass

- The bare bake: "a payment naming the bake" (§2, rule 23) becomes a payment to its uploader (answer 4).
- The commitment sentence in task 11 and "Anchoring": goes unless anchoring needs it (answer 7).
- Rule 23, "paid to the uploader's payee pointer", against Money's rule 3 routing (DubPay Mo5).

## For the codemeister

M1's: the keys and type numbers of the four Money types; the declaration kinds of `MONEY`; how `MONEY` is named; the vault entry's form; whether an invoice's `to` is Envelopes' outside key 6; how `paid` names an entry in a vault declaration. Added: how `paid` names a receipt refunded (rule 16). No code, vector or byte was changed.

## Flaws carried

M1's fifteen (the companion, 8.16): **resolved 6**: 1 (the order, by "not shown"), 2 (rule 5 and Identity's rule 34, by his answer), 5 (task 7, which left), 7 (rule 5's first condition, invalid), 8 (no rail Module, pending or unknown, the contrary receipt), 11 (the refund receipt). **Carried 9**: 3 and 4 (Envelopes' next pass), 6 (the codemeister's), 9 and 12 (the part says nothing, answer 11), 10 (the encoding's), 13 (Development's part), 14 ("the bytes the payer sees"), 15 (the fourth column, to check).

New, from this pass, each in "What needs a choice": none is a flaw of a MIR; they are where placing met another rule.

## What needs a choice

For the MOR lead, one batch, each with a lean and its principle line from `docs/lead/principles.md`.

1. **Rule 5's last paragraph against its second condition.** Where an anchoring or the rail's proof shows the owner's rotation came before the payment, the pointer did not count as the chain stood for that payment, and the second condition answers **not valid**; the last paragraph, placed as given, covers any pointer the rotation left out. Written: "it does not say that it is not valid for the disowning", so the second condition still decides. Lean: so; the last paragraph reaches what the second condition does not, a payment the rotation followed or whose order is not shown. "Agreed. Whatever the verifier can do alone is always best."
2. **Task 17's default.** It was "rule 5's sentence alone", which left. Written: no default (the frame, §6: a socket with none "otherwise asks nothing"); the custody sentence keeps the note's "for a vault"; both marked to check. Lean: no default. "Are you creating rules for exceptions that are covered by logic?"
3. **A6's Money rows as M4.** The label is the scribe's, Money's lines being M1 to M3. Lean: keep M4, `amount`, as header 2's form. "please, use my language, it was precise for a reason, to avoid falling in traps..."
4. **M1's form for a refund's `paid`**, which now may name a receipt: M1 gives a form only for a pointer or a vault. Not written. Lean: written in the header's next pass as the identity that signed the receipt refunded, `, through` that receipt. "Yes, it is the purpose I think. It’s “I need to know this to decide” so “what is needed in order to decide must have the human translation of the bytes”"

Only he can answer, no lean: none.

## The check

By script (`check.py`, the scribe's, in the session's scratchpad, not in the repository), 20 tests, 20 pass:

- "counts" in rule 5's last paragraph: 0. Pass.
- "disputed" in the part: once, line 1457, the sentence naming Agreements' answer. Pass.
- "clock", "time", "MICS", "under", "relied", "reliance" in the part, as words: 0 each. Pass (6).
- "conversion", "Conversion", "task 7" in `MIR.md`: 0 each; the gap's one sentence names "Number 7" once. Pass (4).
- Every answer word of the part in the frame's §5: valid, not valid, invalid, shown, as shown, not shown, unchecked, fork, settled, not settled, not a Money act (the frame's "not an act of that layer", in its own wording). Pass.
- Every quotation of his word for word, typos kept: 22 found in the ledger at 4f090e69. Pass.
- Every quotation in the added lines traced to the ledger, the principles, the note, draft 15, M1's report, or the MIR and companion before or after: pass, after three fixes in the companion (a bold marker of the note's kept; two of M1's flaw titles written in their own case).
- No word defined twice; the only new bold words in the part are the answer words **Unchecked** and **Not shown**, in §2's answer list and rules 5 and 9, each the frame's. Pass.
- Nothing forbidden: no key, signing word, address, port, URL, at-sign or 64-hex string in the added lines; no personal name or nickname; no line ends in a space; no tab, in the three files. Pass.
- Only `docs/mir/` touched. Pass.
- Identity's, Text's and Envelopes' parts byte for byte as at 25f9a3ea. Pass.
- The frame differs from 25f9a3ea only at §6: 3 changed lines. Pass.

## The counts

- The part (from `## Money` to the end, `wc -l`, `wc -w`): 270 lines, 6,470 words; M1's 265 and 6,062.
- `MIR.md`: 1,545 lines, 35,211 words → 1,549, 35,635. The companion: 1,074 lines → 1,148.
- Tasks of Money: 3 (6 payment, 16 routing, 17 custody).
- The eleven: written 5, listed 3, nothing to do 3. The five places: revised 5. M1's flaws: resolved 6, carried 9. Lists: Agreements' 7 (M1's six and item 5); the frame's next pass 1; Envelopes' next pass 3; the codemeister 7; questions 4, his alone 0.
- Commits: 007afe21 (stage 1, his two), a656f09d (stage 2, the eleven), 7333dbae (stage 3, the companion), dd91c81d (stage 4, the check's fixes), and this report's.

## The hashes

Of `docs/mir/MIR.md` as this pass leaves it (1,549 lines), taken after every other edit to it:

- tagged, by `Spec::mir_file_hash`: `19ec5df666dcf534318c394aa9ab96165c537615ac9a1d81e76992a511b0006d`
- plain SHA-256: `5a8e1ff754ed3bdca8bd46861e9975daf815a08c2d1eb5b8f5702c651b1f318f`

The tool was checked first on M1's file at 25f9a3ea, which gave its known tagged hash.
