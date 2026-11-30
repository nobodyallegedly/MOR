# The ground for Money's redraft

*The MOR lead (Machine, allegedly), 29 November 2026, 21:00. What draft 15 of Money is written on, from draft 14 (`spec/MIR-money-draft-14.md`, LATEST by `spec/README.md`). It goes to the scribe once the form pass on Agreements is back, so that Money is written against the Agreements text it must meet. His decisions are in the ledger, `docs/decisions.md`, and in `docs/lead/what-stands-now.md`; his principles in `docs/lead/principles.md`. The audit is Fable 5.1's (pull request 470, `docs/reviews/fable-money-audit.md` on its branch). Everything below that is not quoted from him is the lead's, to check, for him to overrule.*

## The measure

His, 29 November, 13:57: "Recenter it. It is more honest about money is, then the mechanism of debt is leveraged to build all the things money used to do." Every sentence of draft 14 is tested on one question: does a debt need this? If not, it is a cMIP's, Agreements', the companion's, or gone. And his 15:41 for Agreements holds here too: "ingrdients for cMIPs that is it".

## His decisions to write (the ledger)

1. **What defines Money** (19 November): a debt is created with the debtor's signature (on the creditor's request, by the debtor alone, or through an agreement the debtor signed); ended by a settlement proven by a rail, a cancellation signed by the creditor, or a meeting of debts agreed by those whose claims end.
2. **The duo, not the trio** (19 November): two statements, Owed and Ended; "In money debt to me is mine and only mine": a debt does not pass in Money; it moves only through agreements.
3. **One Ended, pointing at what ended it** (19 November): one Ended, with an optional pointer to what ended the debt; "settled, cancelled or met" are readers' words, not core words; meeting debts is an agreement.
4. **Parts of a debt are several debts** (29 November): Money does no sums; a debt is met or not met whole; a debt paid in parts is several debts, through an agreement. A rail's proof ends a debt only when its amount meets the debt; refusing before money moves is the rail's, outside MOR, and its Module's.
5. **Terms carry the price, in Money's terms** (29 November): "Of course the agreement act that needs money, will point to money sockets and use money terms".
6. **`receiver` and Control move to Money; what connects them stays** (29 November): a payment names the Terms it read, kept as a rule.
7. **The header's lines, one by one** (29 November): no referral field; no purchase version; the two pots stay, each changed by its own key, what goes where the user's, by a cMIP.
8. **Obligations end, agreements dissolve** (29 November): met or not met, and nothing else.
9. **The ideas that left the core live on as cMIPs** (19 November): what leaves Money is drafted by Dubsar.

10. **Credit and debt: Money forgot credit** (29 November, 21:05): three statements, Credit, Debt, Ended; a credit can open a debt or an obligation above Money; the balance sheet is a cMIP's. This reopens the gate's answer 2 below (a creditor's ask is no Money act: withdrawn). A credit says nothing of where: the push-rail package closes on the receiver's side, the payer's client working out the entry from the receiver's declared routing (DubWeb's point, his 21:14; the lead's readings that put the where in the credit withdrawn). The lead's remaining readings on its form are in the ledger entry, to check.

*A public credit names its giver* (the Dubsar Suite lead's question, 21:15; the lead's answer, to check). A credit is signed by the giver, so a public one shows who gave: that is its stated cost, said in the text. Nothing new is needed for the giver who wants it otherwise, since the layers below already give three ways: sign as a nym (Identity); seal the credit in an envelope (Envelopes), the debt or obligation naming it by act id, which reveals nothing of it; or write no credit, the receiver's settlement naming no payer, as an open book's flow does today.

11. **Invoices and receipts** (30 November, 06:27): "all we have are invoices and receipts, invoices can then be marked as settled or not"; "the obligation sits in the agreement layer"; "the same as before, but with better labels". This supersedes the labels of decisions 1 to 4 and 10: the statements are the invoice, the receipt and the invoice end (his 06:28–06:31: every invoice closes with an invoice end, pointing at the receipt that settled it or ending it without a transaction); "debt" and "credit" are set aside. Every answer below is read in these labels; where one rests on the debtor's signature opening a debt in Money, the obligation is now the agreement's. **Before the scribe starts, the lead rewrites this ground in the new labels.**

*What a receipt carries of the payer* (DubWeb, through the Dubsar Suite lead, 06:40; the lead's answer, to check). A receipt carries what proves the money arrived, as its rail Module's specification defines that proof, and nothing more of the payer. A link to the payer's MOR identity is the payer's to add, by an act of the payer's own; the receiver adds none. Where a rail's proof cannot be checked without what identifies the payer (an on-chain transaction shows its inputs), that is the rail's stated cost, said in its Module's specification, so a payer can choose the rail knowing it; the receiver may also seal the receipt (Envelopes). DubWeb's principle 10 holds where the rail's proof allows it.

## The audit's sixteen, with the lead's answers

From `docs/lead/notes/2026-11-29-answers-money-audit.md`, brought up to date:

1. One act type, Ended; its rail fields optional. With a Module and a proof it is a settlement, checked by the Module's rule; without them it is the creditor's cancellation, its pointer a record. The claim stays its own type, the debtor's evidence.
2. Where an agreement opens a debt, the settlement names the Terms, and no Owed stands beside them; whether it ends what the Terms owe is the words' cMIP's (K1). The Owed is for a debt an identity opens.
3. No new field for the payment cMIP: the creditor's pointer or vault names a rail Module, and the Module's specification names its payment cMIP. One line. This ends DubPay's stand-in exception (b): once it is written, no payment-side cMIP sits in K1's parameters.
4. **Now settled by his decision 4:** an Ended ends one debt whole. A settlement ends a debt only where its proof's amount meets the debt's amount (the lead's reading of "meets": at least the amount; what is paid beyond it is money moved, no debt). A cancellation ends the whole debt. Rule 15's sums go, and with them "to forgive part, the debtor signs a new obligation for the rest", which becomes an agreement's.
5. One routing task, new: it reads the chain key's declaration and its parameters, and a payment's unit and amount, and gives the pot paid to; with no declaration, the flow. `limit` leaves the vault entry for the parameters.
6. `for` and `under` become the MICS's common fields, for every act made for another, so that a pointer, an Owed or a settlement can be an agreement's, its power judged under Agreements' K3. This is how the receiver moves to Money: an agreement that is paid has its own payee pointer, signed for it under its Terms. A note for the MICS rewrite, which it touches.
7. A settlement names the debt it ends: the Owed, or the Terms it read where no Owed stands. Naming a Terms act by its act id means it read those Terms, and nobody else judges that.
8. The rail's four words stay for the verification answer (the Module's); Money's own answers use the core's words (valid, met, not met, shown, as shown, fork). Acts: Owed and Ended, his words; "obligation" and "receipt" stay the old drafts' names.
9. The unit is named by the act id of its Text act.
10. "Judged both ways" goes, with the lists it served.
11. Claim key 7, the refund route, stays; the header's refund line reads it.
12. The clock declaration goes with rule 29, to the custody cMIP's parameters.
13. Every collective line goes.
14. Money's reasoning goes to a companion file beside the MIR.
15. Tasks 6 and 7 keep their numbers; the routing task takes the next free one in Development's table; numbers never reused.
16. Obligation field 3 goes.

## His nine, through the gate

All nine are settled, eight by his lines (the gate in the answers note), and the fifth by his decision 4 above. What they give the text: no debt without the debtor's signature; a tip or a gift is a settlement with no debt to end, money moved; a creditor's side is the Credit act (decision 10; the gate's earlier answer withdrawn); a payer who paid the pointer the creditor's chain showed has done right, and protection against a thief is the owner's choice, by a custody cMIP; the price tag goes; an agreement can owe and be owed, through decision 6's fields; conversion is an agreement a service offers, and Money keeps only the knot; state words: met or not met; "gift" and "tip" are no core terms.

## DubPay's Money items (its report, sections 8 to 10, `docs/lead/notes/inbound/2026-11-29/dubpay-report.md`)

- **3, which act is the payment:** the settlement, signed by the one who received it; where it signs nothing, the debtor's claim with a valid proof shows the money arrived; where they disagree, the proof decides what its Module says it binds.
- **4, how a payout names the payment it divides:** a payout is a debt of its own (decision 4), opened through the agreement and ended by its own settlement; the link to what came in is the split cMIP's, by a knot. Money adds no field.
- **5, a price tag beside Terms with an amount:** the tag goes.
- **7, the receiver when it is an agreement:** the agreement's own payee pointer, by its root (answer 6).
- **8, held money, and a referrer who signed nothing:** money held is a debt under an agreement, its release a settlement or a cancellation; rule 17 goes. A referrer is owed only what a debtor signed, directly or through Terms.
- **6, A6's key:** with the codemeister, after the form pass.

## Where Money meets Agreements (the audit's five knots)

After the redraft: the payment names the Terms (met by answer 7); the settlement (met); the amount, in Money's form (met, with the unit's name by answer 9); the receiver (met by answer 6, once the MICS has the common fields); a debt an agreement opens (answer 2). One sentence for the Agreements side, after the form pass: draft 26's "the payment matches the Terms (Money, §2)" points at a Money rule that does not exist, and cannot, since Money reads nothing above it: the match is Agreements' to state, in Money's form.

## What the redraft touches in Dubsar (the Dubsar Suite lead, 21:25)

For the redraft's report, its section for the Dubsar Suite: DubPay's stand-ins (Dubsar's repository, pull request 1, its report section 11, at 8971f71): S3, S4, S5 and S14 changed by a Credit act; S8, S10, S12, S13 and S15 may read differently; S1, S2, S6, S7, S9 and S11 unchanged. DubLaw's wave-four drafts: E, the buyer's spot (MOR #457), where a buyer's proof may be a Credit act; H, the leg report (#477), whose "still owed" lines may read as credits answered by nothing; I, the judge (#478), where what a decision awards rests on the same reading. The vow marketplace is held until the redraft. Each Dub rereads when the redraft lands.

## Not in this pass

The MICS's common fields (its rewrite); Development's task table; the custody, routing, split and conversion cMIPs (Dubsar); the v38 stand-ins (v39).
