# The ground for Money's redraft

*The MOR lead (Machine, allegedly). Written 29 November 2026, 21:00; rewritten 30 November, 07:09, in his labels of that morning (invoice, receipt, invoice end), the version of 29 November standing in this file's history. What draft 15 of Money is written on, from draft 14 (`spec/MIR-money-draft-14.md`, LATEST by `spec/README.md`), against Agreements draft 26 as the form pass and P16 leave it. His decisions are in the ledger, `docs/decisions.md`, and in `docs/lead/what-stands-now.md`; his principles in `docs/lead/principles.md`. The audit is Fable 5.1's (pull request 470, `docs/reviews/fable-money-audit.md` on its branch). Everything below that is not quoted from him is the lead's, to check, for him to overrule.*

## The measure

His, 29 November, 13:57: "Recenter it. It is more honest about money is, then the mechanism of debt is leveraged to build all the things money used to do." His, 30 November: "all we have are invoices and receipts, invoices can then be marked as settled or not" and "the same as before, but with better labels". And, the night before (ledger, "We provide the sockets", recorded 30 November, pull request 508): "Remember, we provide the sockets used to build solutions atop." Every sentence of draft 14 is tested on one question: does an invoice, a receipt or an invoice end need this? If not, it is a cMIP's, Agreements', the companion's, or gone. "ingrdients for cMIPs that is it".

## His decisions to write (the ledger)

1. **Invoices and receipts** (30 November, 06:03–06:31): three statements, on any rail. The **invoice**, a MOR act that says "pay this", even where the rail is a push rail ("MOR still asks: pay this even to the push rails"). The **receipt**, "the confirmation of a transaction translated from the rail back into MOR"; it may answer an invoice or stand alone ("Receipt is not always matching an invoice"). The **invoice end**, which closes an invoice: pointing at the receipt that settled it, or ending it without a transaction, as a cancellation ("the invoice could end without a transaction, a cancellation for example"). An invoice is settled or not.
2. **The obligation sits in the agreement layer** (30 November): "The why pay this sits elsewhere in a human mind or in an agreement"; "Whatever I end up being bound to by agreement, the condition of the agreement state how the invoice can be ended." An invoice alone binds nobody ("someone could adresss me an invoice for 1M USD, I have no reason to pay it if it sits alone"); a client shows what the payer agreed to and what not ("it can track what I agreed to and what I did not agree to").
3. **The Terms' price is not the invoice** (30 November, 07:01): "From a money layer point of view, no it is not the invoice. It is a condition that points to or creates one I believe". An open offer is a deal offered to unknown parties, an agreement; Money sees invoices only. How an agreement gives each taker an invoice is under investigation by Dubsar; the redraft leaves room for what that finds.
4. **Parts are several invoices; a payment that does not meet its invoice settles nothing** (29 November): Money does no sums; "a good rail would simply refuse the transaction"; "the module contributes to it, but so does what happens outside of Mor".
5. **A gift shows; an unnamed giving skips MOR** (29 November): a receipt answering no invoice; "The best way to give it without signing: skip MOR, straight to wathever payment rail. Only use MOr to fetch the info for the payment".
6. **Terms carry the price, in Money's terms** (29 November): "Of course the agreement act that needs money, will point to money sockets and use money terms".
7. **`receiver` and Control move to Money; what connects them stays** (29 November): the payment names the Terms it read, kept as a rule.
8. **The header's lines, one by one** (29 November): no referral field; no purchase version; the two pots stay, each changed by its own key, "What goes where is decided by the user. So, that part needs to become grammar for the cMIP that will rule it."
9. **"In money debt to me is mine and only mine"** (19 November, "The duo, not the trio"): nothing passes to someone new inside Money; "MOR can still find ways for debt to move around, but via agreements."
10. **The ideas that left the core live on as cMIPs** (19 November): what leaves Money is drafted by Dubsar.

The ledger's earlier Money entries ("What defines Money", "One Ended, pointing at what ended it", "Credit and debt", "A credit shows") stand as the steps that led here; their debt, Owed, Credit and Ended are read as the invoice, the receipt and the invoice end. Where one rested on the debtor's signature opening a debt in Money, that signature is now the payer's assent in the agreement layer.

## The form, the lead's readings

- **Invoice** (draft 14's obligation, type 1, renamed and turned round): signed by the one asking to be paid, or for an agreement under its Terms (below). It carries the amount, the payee's pointer or the agreement it is for, and optionally the payer it is addressed to and the act it serves (Terms, an assent, or nothing). Addressed or not, it binds nobody by itself; whether the payer owes it is read from the act it serves, by the agreement layer. Obligation field 3 goes.
- **Receipt** (draft 14's settlement receipt and payment claim, types 2 and 3): the rail's confirmation brought into MOR, signed by whoever brings it in, the receiver or the payer; either is evidence on equal footing, and where two disagree, the proof decides what its Module says it binds. It carries the rail Module, the proof, the amount and the pointer entry paid, and optionally the invoice it answers. Claim key 7, the refund route, stays; the header's refund line reads it.
- **Invoice end** (draft 14's creditor's release, type 4, widened): closes one invoice, whole; signed by the invoice's signer, or for the agreement under its Terms. It points at the receipt that settled it, or at nothing for an ending without a transaction. A receipt settles an invoice only where its amount meets the invoice's (the lead's reading of "meets": at least the amount; what is paid beyond it is a receipt answering nothing). Whether the signer may end it without a transaction is the agreement's condition, read above Money.
- **The pointer and the two pots** stay: the flow changed by the signing key, the vault by the chain key. A new routing task reads the chain key's declaration and its parameters and the bytes the payer sees (amount, unit, rail, the invoice and what it serves) and gives the entry to pay; with none declared, the flow. `limit` leaves the vault entry for the parameters. Where a payment lands is the receiver's to say; the payer's client works it out before paying, on push and pull rails alike.
- **For an agreement:** `for` and `under` become the MICS's common fields, so that an agreement can hold a pointer, issue invoices and end them, signed for it under its Terms, its power judged under Agreements' K3. A note for the MICS rewrite.
- **Words:** invoice, receipt, invoice end, settled, not settled, his. The rail's four words stay for the proof (the Module's answer); Money's other answers use the core's words (valid, shown, as shown, fork). "Debt", "credit", "gift" and "tip" are no core terms.
- **The unit** is named by the act id of its Text act. The payment cMIP is named by the rail Module in the receiver's pointer or vault, the Module's specification naming it; no new field. This ends DubPay's stand-in exception (b) in K1's parameters.

## What goes

The price tag (type 5) and the purchase version; rule 15's states and sums; rule 17's walk; the routes (rules 24 to 28, to an agreement a service offers, Money keeping the knot); rule 29 and the clock declaration (to a custody cMIP named in the chain key's slot; a payer who paid the entry the receiver's chain showed has done right); every collective line; "judged both ways"; the referral field. Money's reasoning goes to a companion file beside the MIR. Tasks 6 and 7 keep their numbers; the routing task takes the next free one in Development's table; numbers never reused.

## What a receipt carries of the payer

A receipt carries what proves the money arrived, as its rail Module's specification defines that proof, and nothing more of the payer. A link to the payer's MOR identity is the payer's to add, by an act of the payer's own; the receiver adds none. Where a rail's proof cannot be checked without what identifies the payer (an on-chain transaction shows its inputs), that is the rail's stated cost, said in its Module's specification; the receiver may also seal the receipt (Envelopes). An unnamed giver may also skip MOR entirely (decision 5).

## DubPay's Money items (its report, sections 8 to 10, `docs/lead/notes/inbound/2026-11-29/dubpay-report.md`)

- **3, which act is the payment:** the receipt, from whichever side brings it in; the proof decides.
- **4, how a payout names the payment it divides:** a payout is an invoice of its own, issued for the agreement, settled by its own receipt; the link to what came in is the split cMIP's, by a knot. Money adds no field.
- **5, a price tag beside Terms with an amount:** the tag goes (decision 3).
- **7, the receiver when it is an agreement:** the agreement's own pointer, by its root, signed for it.
- **8, held money, and a referrer who signed nothing:** money held is a receipt into an agreement's pointer, what it then owes being the agreement's; rule 17 goes. A referrer is paid only what an agreement says.
- **6, A6's key:** with the codemeister.

## Where Money meets Agreements

The receipt names the invoice it answers, and the invoice names the Terms or assent it serves: "a payment names the Terms it read" holds through that knot. A Statement's `settlement` names a receipt. The amount is in Money's form, its unit by Text act id. The receiver is an agreement's pointer, once the MICS has the common fields. One sentence for the Agreements side: draft 26's "the payment matches the Terms (Money, §2)" points at a Money rule that does not exist, and cannot, since Money reads nothing above it; the match is Agreements' to state, in Money's form.

## What the redraft touches in Dubsar (the Dubsar Suite lead, 29 November)

DubPay's stand-ins (Dubsar's repository, pull request 1, report section 11, at 8971f71): S3, S4, S5 and S14 were marked against a Credit act, S8, S10, S12, S13 and S15 as possibly reading differently; to be reread against invoice, receipt and invoice end. DubLaw's E (MOR #457), H (#477) and I (#478) likewise. The vow marketplace is held until the redraft. Dubsar's investigation of how an agreement gives each taker an invoice reports to the MOR lead; what it finds may add an ingredient.

## Not in this pass

The MICS's common fields (its rewrite); Development's task table; the custody, routing, split and conversion cMIPs (Dubsar); the v38 stand-ins (v39); Dubsar's investigation.
