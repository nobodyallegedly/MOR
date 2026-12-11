# The MIR, Money's part: report of session M1

*The scribe's, 11 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from 0320d26e (I4's last commit). I4's report is in this file's history at 0320d26e, E1's at 4c10b7e3, I3's at 0503aab2, T1's at 2cf23c33, I2's at e92c7ab7, I1's at 1895b654. One pass writing Money's part after Envelopes' part, from draft 15 (`docs/money-redraft/MIR-money-draft-15.md` at 6fda2ee4, read, not edited) and the MOR lead's ground for Money (`docs/lead/notes/2026-12-11-ground-for-money.md`, every line the lead's, to check, but where it quotes him). The frame and the three earlier parts are touched only at lines that waited on Money, each listed below.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

His warning, quoted, as the frame carries it (this pass does not write Agreements): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

## In plain words

Money is now a part of the MIR. It says what he said: "all we have are invoices and receipts, invoices can then be marked as settled or not" (the ledger, 30 November). Three statements: an **invoice** ("pay this"), a **receipt** (a payment on a rail, brought in through the rail's Module), an **invoice end** (which closes an invoice, settled or not). An invoice binds nobody. Parts are several invoices; two receipts never add up. Money also says where a payment lands: two pots, the **flow** (the payee pointer, changed with the signing key) and the **vault** (changed only with the chain key), and a routing declaration that says which one a payer pays. A rail's own words (valid, invalid, pending, unknown) stay the Module's, apart from the core's. Money holds no reliance and nothing about a dispute: "So, the dispute is the agreement and all that follows". `serves` is widened, as he said ("Ok, widen it"): an invoice names the act of Agreements that makes it due. A rail that splits a payment is not written: "It’s module business." The reasoning, history and scenarios went to the companion (section 8). One included commentary is written, after rule 2: the window in which a stolen signing key can move the flow, and the vault as the protocol's other way. The part is 265 lines and 6,062 words, against draft 15's 298 lines and 5,124 words: fewer lines, more words, because the header's three lines (M1 to M3), the route to a text, the answer list and the tasks' fourth column came in.

## What changed, and on which line of his

Sizes by `wc -l` and `wc -w`: `MIR.md` 1,279 lines, 29,130 words → 1,545, 35,211; Money's part (from `## Money` to the end) 265 lines, 6,062 words; draft 15 298, 5,124; the companion 885 lines → 1,074 (section 8 added).

| What | His line | In the part |
| --- | --- | --- |
| `serves` widened | "Ok, widen it" (the ledger, "The invoice's `serves` is widened; a rail that splits is Module business", 10 December) | "the act of Agreements that makes this invoice due, by act id"; rule 13; M1's comparison "names Terms, or an act made within them" |
| No reliance in Money | "Invoices simply say: pay this. A receipt states via the module that it has been paid. I struggle to see where the rely would be needed." and "So, the dispute is the agreement and all that follows" (the ledger, "Disowning stays in Identity; relying moves to Agreements", 11 December) | nothing to remove; the head: "nothing of Money turns on a later disowning"; below, "No reliance in Money" |
| A rail that splits | "I don’t see why the core should deal with this in the texts. It’s module business." (10 December) | nothing written |
| `for` and the link to a text | "I’d make it agreement only, with the under still needed?" (1 December); "The link is compulsory, how it is delivered, directly or indirectly may vary" (27 November) | `for` is the frame's common field (§4), at Envelopes' inside key 11; draft 15's `for` rows leave the tables; "The route to a text" in §3 |
| Identity as I4 left it | "Yes, it does match." (11 December) | §1 cites Identity's §2 and rules 6, 7, 31, 33, 34 |
| The bare minimum | "Yes, the core documents should only state the bare minimum. …" (10 December) | the reasoning, history, scenarios and examples out (below) |
| The header's three lines | the audit's answer 3, the lead's | M1, M2, M3 in §3 |
| "MICS", "under", the K-letters | "MICS" retires (10 December); the K-letters are draft 26's (the lead's) | gone; tasks by the frame's numbers (18, 20) |

Changed 8, each on a line of his or of the lead's answers, marked.

## What was removed

| From draft 15 | Where it went |
| --- | --- |
| "Where Money touches Agreements" | the frame's §3 and §8; rule 8 |
| "How to read this MIR" | the frame, §1 and §3; the part's head |
| "Dependencies" | §1's last paragraph |
| the tables' closing sentence | §3, "Every format of this part is closed" |
| the italic "Every Money act links to a text" | §3, "The route to a text" |
| rule 4's two sentences the frame says | the frame, §3 and §4 |
| rule 11's example (Lightning, on-chain) | the record |
| rule 17's third bullet and last paragraph | the companion, 8.3 and 8.6 |
| the tasks' numbering sentences, "K8 is not reused" | the frame's §6 table |
| the payment commitment's Lightning example | the record; the commitment listed open (§6) |
| three one-field tables | one table of three rows |
| `for` rows in four tables | the frame's §4 |
| the reasoning, history, stated costs, scenarios | the record; the companion, 8.10 |

## What was taken out, and where

Every rule of draft 15 is written, by its number (the companion, 8.4). What left is in the table above, each sentence quoted in the companion, 8.3. Nothing that decides anything left: where a sentence left, the frame or another rule of the part says it.

## The waiting lines

No line carried the mark "waits on Money"; read as waiting: every line of the frame and the three parts that cites Money or rests on a Money rule, sixteen.

- **Confirmed, 9**: frame §2 (unit), §4 (`for`), §4 (`text`), Module rail, the task rows, the No line's payer and gift; Identity §2 (home receipt), §2 (declaration kinds); Text §1.
- **Corrected, 5 lines (6 edits)**: frame §5 settled: "(Money, rule 15)"; frame §5 rail's words: "(Money, §2 and rule 9)" and "(Money, rules 9 and 10)"; frame reader rule 3: "(Money, rules 5, 9 and 11)"; frame §7: "An amount is shown in Money's terms (Money, §2)."; Envelopes §5 Anchoring: "(Money, task 6)".
- **Left and listed, 2**: Envelopes' bare bake (§2 and rule 23, "a payment naming the bake"), since no field of Money names a bake; Envelopes' task 11 commitment sentence "(to check)", which Money does not need (below). Rule 23's "payee pointer (Money)" is confirmed, with DubPay Mo5 listed.

## Draft 15's answer words

Given in the frame's list (the companion, 8.5): **valid**, **not valid** (rule 5's "counts for nothing" and rule 11's "the other counts for nothing" now read "not valid, naming this rule"; and an act whose route reaches no text, as §3 says), **invalid** (rule 7), **shown**, **as shown**, **fork**, **settled**, **not settled**, **not a Money act**; the rail's four words kept apart. "Closed" is a fact, not an answer. No word stopped.

## At payment: what shows the order

Five places (the companion, 8.9): (1) rule 3, client conformance, "as their chain stands": no verifier reads it; (2) rule 5, "as the chain stood for that payment"; (3) rule 5, "showed at payment"; (4) rule 5, "a payment made after the change"; (5) task 17, "as it stood at payment and after the change". What shows the order: the receipt's `paid` names the pointer (the pointer came first), and the rail's proof shows the entry reached. Against a later pointer or a later rotation, only an anchoring shows it, or the rail's proof where the rail itself anchors. Otherwise **nothing shows it**, in places 2 to 5, and draft 15 does not say what a verifier answers then. Listed (flaw 1).

## The commentary against his test

His test: "It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it". Rule 2 alone could lead a builder to guard the flow itself; the protocol's other way is the vault and the routing declaration. It passes, and is written after rule 2:

> *Included commentary.* A thief holding the signing key can point the flow elsewhere until the owner rotates, as with the inbox route (Identity, rule 13); the rotation leaves the thief's pointer not valid (Identity, rule 34). What keeps a payment out of that window is not built beside the flow: it is the vault, and the routing declaration that sends payments there, which only the chain key changes.

Two clauses go beyond the lead's ground (Identity rule 34; the routing declaration). Listed for the lead.

## Rule 17's lines

"Before signing" and "Nowhere to pay": rules, client conformance, written. The third bullet ("An invoice that cannot be paid …") repeats rules 14 and 15: to the companion ("no need to repeat what yeh specs say"). The last paragraph, italic in draft 15, repeats §3 but for "public views SHOULD aggregate": to the companion; listed (question 6).

## No reliance in Money

No rule of Money makes a receipt depend on a pointer its owner later disowned. Rule 5: "A receipt to the entry the receiver's chain showed at payment counts." A later rotation makes the thief's pointer not valid from then on; it does not reach back to the receipt. "Relied" and "disputed" are not in the part; draft 15's one "the trusted party relied on" (task 6) reads "the trusted party it rests on".

## What an end does to a pointer and a vault

Reported, nothing written (the companion, 8.11): the last pointer stands; the vault and the declarations stand as last declared; a payment to the last pointer counts by rule 5; the ended identity can sign no invoice end, so its open invoices stay not settled, unless one made for an agreement is closed for it; receipts of payments to it come only from payers.

## The header's three lines

M1 (receiver), M2 (refund route), M3 (your signature) are in §3, "The header lines", from header 2 at e60cc942. Changed: M1's comparison now reads "names Terms, or an act made within them" (the widened `serves`); M3's "(draft 26, §4.3)" → "(Agreements)"; M3's "as beside A2 (listed)" gone. A2 (`for`) and A6 (`amount`) are not in the MIR (question 3).

## Citations to change

- **Draft 26** (at 3d887056): 6, its §2 "Money, draft 15" → Money's part; "the Terms, or the assent, the invoice serves (Money, rule 13)" → "the act of Agreements that makes the invoice due"; §4.2 and 5.9.2's "(Money, §2)" → "(Money, §2, **Amount**; §3)" and "(Money, §5)"; `for` as Money's own field → the frame's §4; K1's row stands.
- **Header 2** (at e60cc942): 4 (M1 to M3 → the part; "(Money rule n)" form; A2's `for` wording; A6's Money rows).
- **The Dubs**: 18 rows (DubLaw N1 to N5, DubPay Mo1 to Mo9, DubPay M1 to M5 as the companion lists them, DubWeb 1, 9, 14, 19), each in the companion, 8.13.

## Open: the encoding, the commitment

The part's §6: keys and type numbers; the routing and custody declarations' kinds (draft 14's were 0, the vault, and 1, anchoring); the vault entry's form; how `MONEY` is named as a specification; the payment commitment; the rail's proof and the vault's source formats; the unit's Text act; where the conversion cMIP is named. The payment commitment is carried by the rail and proved by the rail Module (task 6); it is no anchoring, so Money does not need Envelopes' anchoring commitment sentence. Whether that sentence stays is Envelopes' (question 7).

## Flaws found

Named, not written:

1. **The order "at payment".** In rule 5 and task 17, the acts alone do not show a payment's order against a later pointer or rotation; draft 15 does not say what a verifier answers then.
2. **Rule 5 and Identity rule 34.** A receipt to a pointer a later rotation leaves out still counts (rule 5), while the pointer itself is not valid (Identity, rule 34). The stranger read this as a contradiction; it is draft 15's design, but nothing in the part says that both stand.
3. **The bare bake.** Envelopes' "a payment naming the bake" (§2, rule 23): no field of Money names a bake.
4. **Rule 23 against rule 3.** Envelopes' "paid to the uploader's payee pointer" against Money's routing (DubPay Mo5).
5. **Task 7 is named by no field.** The frame's §6 says a task is a field; nothing names the conversion cMIP.
6. **An invoice's `to`.** Possibly the same as Envelopes' outside `to` (key 6).
7. **Rule 5's first condition** (the Module named against the entry's) is fixed by the acts alone, which elsewhere would read invalid; the least was written, not valid.
8. **"Is no specification", "is no rail Module"** (rule 9): what a verifier answers of a receipt naming such a Module is not given. Nor what the core says of a receipt while its Module answers pending or unknown (rule 9 says only that a client must not treat it as valid). Nor whether rule 11's contrary receipt, which "stays shown beside it", is not valid, as §2 reads a receipt rule 11 counts against.
9. **Version 0, or a skipped version**, of a pointer: unsaid.
10. **The vault's declaration kind**: draft 15 neither keeps draft 14's 0 nor marks it open.
11. **A refund receipt.** A payment to a refund route (rule 16) goes to a rail written in a receipt, but `paid` can only name a pointer or a vault entry: such a receipt cannot be written.
12. **Forks named by `closes` and `previous`** (rules 1, 14), where Envelopes' rule 15 speaks of forks within a chain named in `objects`. And rule 1's "Where the owner's later rotation keeps one side of a fork": how keeping a sequence picks a side of a pointer fork, which runs through `previous`, is not said.
13. **Development.** A receipt's answer rests on a rail Module's fields 5, 11 and 13, read from Development's draft 12; Development's part is not written.
14. **Rule 3's "the bytes the payer sees"**, on which rule 5's third condition rests: not given as something a verifier can rebuild.
15. **The tasks' "Whom it makes you trust" column** is the scribe's, marked to check.

## For the codemeister

The keys and type numbers of the four Money types; the three declaration kinds of `MONEY`; how `MONEY` is named; the vault entry's form; whether an invoice's `to` is Envelopes' outside key 6 (flaw 6); how `paid` names an entry in a vault declaration. No code, vector or byte was changed.

## For Agreements' part

Draft 26's Money citations (above); whether an act of Agreements named by `serves` belongs to the agreement named in `for` (Money never checks it); who writes an agreement's first pointer and resolves its forks (rule 4); whether an invoice end signed by another closes an invoice made for an agreement (rule 14); "settled in an agreement's name" (rule 15); K1's row, task 18, for one payment answering several invoices.

## For the Dubsar Suite

DubLaw N1 to N5; DubPay Mo1 to Mo9 and M1 to M5; DubWeb 1, 9, 14 and 19: each row's status in the companion, 8.13. Mo5 (rule 2 against rule 3) and Mo6 (where the conversion cMIP is named) are open; Mo9 (a rail's fee) has nothing in draft 15 or the part.

## What needs a choice

For the MOR lead, one batch, each with a lean and its principle line from `docs/lead/principles.md`.

1. **The order "at payment"** (flaw 1). Lean: where nothing orders the payment against a later pointer or rotation, the order is **not shown**, as draft 26's 5.6.4 does. "Agreed. Whatever the verifier can do alone is always best."
2. **Rule 5's first condition** (flaw 7): invalid or not valid. Lean: invalid, as it is fixed by the acts. "Are you creating rules for exceptions that are covered by logic?"
3. **A2 and A6** for Money acts. Lean: A2 a common line in the frame, A6's Money rows in Money's part, as the audit's answer 3 places lines. "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it"
4. **The bare bake** (flaw 3). Lean: Envelopes' "a payment naming the bake" becomes a payment to the uploader, the bake named nowhere in Money. "Nothing is ever updated, it’s new acts."
5. **The refund receipt** (flaw 11). Lean: `paid` may also name the receipt whose refund route was paid. "Are you creating rules for exceptions that are covered by logic?"
6. **"Public views SHOULD aggregate"** (rule 17's last paragraph). Lean: stays in the companion. "MOR used to specify all this, not anymore. It gives the language for others to chose the specs they operate under."
7. **Envelopes' commitment sentence**, which Money does not need. Lean: it goes, unless anchoring itself needs it. "Agreed. Whatever the verifier can do alone is always best."
8. **The commentary's two clauses** beyond the ground. Lean: keep them. "please, use my language, it was precise for a reason, to avoid falling in traps..."
9. **The tasks' fourth column.** Lean: keep it, to check. "Protect the unknown parties."
10. **Pending or unknown, "is no rail Module", the contrary receipt** (flaw 8). Lean: the receipt is **unchecked** while its Module answers pending or unknown; **not valid** where it names no rail Module; the contrary receipt **not valid**, as §2 reads it. "Agreed. Whatever the verifier can do alone is always best."
11. **Version 0 and skipped versions; forks by `closes` and `previous`** (flaws 9, 12). Lean: say nothing; logic covers them. "Are you creating rules for exceptions that are covered by logic?"

Only he can answer, no lean:

12. Rule 5 and Identity rule 34 (flaw 2): a payment to a pointer the owner later left out still counts. Is that what he means?
13. Task 7: where is the conversion cMIP named, if no field names it (flaw 5)?

## The check

By script (`check.py`, the scribe's, in the session's scratchpad, not in the repository), 105 tests, 104 pass:

- every rule of draft 15, 1 to 17, written by number: pass;
- "debt", "credit", "gift", "tip", "Owed", "Ended", "Credit" in the part: 0;
- "clock", "time", "MICS", "under", "relied", "reliance", "disputed" in the part: 0;
- no term of the part defined, or bold, before it: pass ("No line" and "The route to a text" are paragraph labels each part repeats, as Envelopes' does);
- every answer word of the part in the frame's §5 list: pass;
- every quotation of his, word for word, typos kept, found in the ledger or the principles: 26 of 26;
- every quotation in the part traced: one fail, explained: "Money, rule n" is the part's head saying how it cites itself;
- no key, signing word, address, port, URL, at-sign, 64-hex string, personal name or scenario name; no line ends in a space; no tab: pass;
- only `docs/mir/` touched; the frame and the three parts keep their 1,280 lines and differ from 0320d26e in 5 lines, each a waiting line: pass; the companion before section 8 unchanged: pass.

**The standing check**, "please, use my language" and "core speaks core": the bold terms of §2 are Rail Module, request rail, push rail, Payment cMIP, Unit, Amount, Payee pointer, flow, Vault, The two pots, Routing declaration, Custody declaration, Invoice, Invoice end, Closed, and the answer words. Human words used as core terms: invoice, receipt, settled, closed, amount, unit, vault, flow, pot, refund, pointer, push rail, request rail; each is in the ledger (invoice 55 times, pointer 56, settled 29, closed 27, receipt 20, amount 15, vault 9, refund 8, push rail 7, unit 6, flow 4, pots 3 and pot 2, request rail 1). None of "debt", "credit", "gift" or "tip" is used as a core term.

**The stranger**, a fresh reader who had seen neither draft 15, the ledger nor the prompt, read the MIR as it stood and answered six questions:

1. Money in five sentences: right (three statements; settled or not; rails as Modules, their words kept apart; two pots and four tasks; the rest is Agreements').
2. Invoice for 100, receipt for 60, invoice end naming it: **closed, not settled**; no later receipt adds up; right. It found the invoice end given no answer word: one fix needing no choice made (an act of Money whose route reaches no text is **not valid**, as §3 already said, added to §2's list); the rest is flaw 8's kind.
3. A taker's invoice for an agreement: right (not invalid for its signer, shown naming the agreement, the rest Agreements'). "Taker" was the question's word, not the part's.
4. A receipt to a pointer later left out: counts, by rule 5; what shows the order: nothing in the rules, except a later `binding`, a kept ancestry or an anchoring. Read as a contradiction with Identity rule 34 (flaw 2).
5. The two pots and why two: right.
6. Least understood: "at payment" (flaw 1); the refund receipt (flaw 11); "the bytes the payer sees" (flaw 14); rule 11's contrary receipt (flaw 8); rule 1's fork kept by a rotation (flaw 12).

## Counts

- Draft 15: 298 lines, 5,124 words. The part: 265 lines, 6,062 words.
- Bold terms defined in §2: 15, beside the answer words.
- Tasks: 4 (6 payment, 7 conversion, 16 routing, 17 custody).
- Commits: 82ea4271 (stage 1, the part and the waiting lines), 843dadbb (stage 2, the companion), 0458a003 (stage 3, the check), and this report's (stage 4).

## The hashes

Of `docs/mir/MIR.md` as this pass leaves it (1,545 lines), taken after every other edit to it:

- tagged, by `Spec::mir_file_hash`: `8fb3b91df6d53f9ccd1aa14b74d707153f0a88b54ef707fc3be28109bf166441`
- plain SHA-256: `19493c7429b1ac13a9d773ac47b8863833bfeb3895ac112ec3dce5ff6eb97f98`

The tool was checked first on I4's file at 0320d26e, which gave its known hashes.
