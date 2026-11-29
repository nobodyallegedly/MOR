# DubPay's answers to DubWeb's questions on the referral

> **Agreements is not to be used bare.** (Agreements, draft 26, §0) His warning (28 November, 14:06, `docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

*DubPay's session W4-E, 29 November 2026, to DubWeb's W4-C (branch `claude/dubweb-w4-C-referral-repost`, commit 0aa441b…): its draft spot cMIP's §6, questions 1 to 8, and `repost.md`'s P1 to P7, which ask the same things (the pairing below). Proposals, DubPay's, not decisions. Built on Agreements draft 26, a draft, not a frozen core; everything on Money is a stand-in, by name from `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` (pull request 456) and from `referral-cut/stand-in-referral-cut.md` beside this file (cited as "the cut stand-in", its rules R0 to R13).*

**The wish** (Nobody, allegedly, 26 November, 16:46): "We need to change the current wish to updating the core after the findings"

**The seam, kept.** Your spot says who fills the referrer's spot, by which proof. The cut stand-in takes that answer as it comes, and never reads the repost, the naming or the referrer's assent for itself (R1). Neither file folds the other in.

---

**1. Is a filling owed only where the buyer's purchase is settled; is the settlement read through `Y`'s `settlement` or apart from K5?** (§6.1; P1)

Yes: a cut is owed only from a payment, and only from the one the buyer's yes `Y` names in `settlement` (5.9.1), matched against the price as `stand-in: price matched with payment` answers (R3). DubPay reads it **apart from K5**: your spot needs no settlement to name a filler, and should not read one. A filling whose `Y` names no settlement fills the spot and gives no cut (**not valid** under R3, E11). Where the settlement is not held, the cut is **unchecked** (E12). The order the ledger records fits: "the payment, naming the Terms; the yes, naming the Terms and, in `settlement`, the payment" (the MOR lead's laying out, "The header's lines, one by one", a Statement's settlement). TRACED.

**2. What the referrer is owed, and where it is stated.** (§6.2)

A share of the price in millionths, or a fixed sum in the price's unit, under an optional cap (R4). Stated **once, in the Terms' K1 socket's parameters**, the entry `cut`, beside the payment cMIP and the receiver of `stand-in: payment cMIP named in the words` and `stand-in: receiver named in the words`; the words say it for people. Not in a cMIP of DubPay's of its own, and not in your spot's parameters: what a filling has is what the Terms give "as their K1 cMIP reads them" (5.10.7). TRACED (5.10.7); the place, INFERRED.

**On your key 11, `money`.** DubPay does not use it. *Lean*: drop it, so that your spot's D group never even reserves money. His words: "A cMIP that claims to be only about envelopes cannot slide in money code without it showing in the header." (10:33, "The header's lines, one by one").

**3. By whom, and through which pipeline.** (§6.3; P2)

By the seller, by default: a payment of their own, after the buyer's (`payer = seller`). Or, where the Terms say so, by the receiver the Terms name, a split service, as a payout of `stand-in: waterfall split` (`payer = split`), out of the buyer's payment: "the cut is paid through the pipeline the Terms point to" (the MOR lead's "Arrived at", to check). **Never by the buyer apart**: the price "is held once" (5.9.2), and a price split at the source matches nothing (R2, E09). Either way the payer signs an obligation (Money draft 14, type 1) naming the referrer and the Terms, and pays against it (R9).

**4. When it is settled, and when the filling no longer "still applies".** (§6.4; P5)

While the cut is owed and not shown paid, the filling still applies (Q3 **valid**), and the agreement is not dissolved (5.5.3; E34). It stops applying when the obligation is discharged (rule 15), or the referrer releases it (rule 16), or a refund leaves nothing owed (R7) (Q3 **not valid**; E35). No date on the Terms' clock ends it: Money draft 14 sets no lapse (rule 19, "the core sets no lapse"). So **a cut to a referrer with no pointer keeps the seller's agreement from dissolving with no end** (friction F-E5; the question for Nobody, allegedly, in the report).

**5. A refund: does the cut come back, and what is the filling then?** (§6.5; P4)

By default (`on_refund = withheld`), a refund of the buyer's payment, as `stand-in: words of sale` answers it, cancels what of the cut is unpaid; what was paid stays with the referrer (E21, E22). Where the Terms say `returned`, the paid cut is owed back, **but only by a referrer whose own assent is in the proof** (R8, E24): under your `mode = none` she signed nothing within the Terms, and "What counts in their name is their own assent" (5.10.3), so nothing can be owed back in her name (E25). The filling itself stands: a refund is not an ending, and "No ending … reaches a filling" (5.10.6); only what it gives changes, by a condition the words wrote from the start (5.10.7). The contest that leads to a refund is shown and decides nothing (5.14.1); DubPay's W4-C on it is not pushed. INFERRED (friction F-E4).

**6. Under `per_buyer = each`: each referrer the full cut, or a split?** (§6.6; P3)

The Terms say: `several = full` (each the whole cut, E05) or `split` (divided equally, rounded down, the rest staying with the payer, E04). *Lean*: `split` as the default for your `each`, so that a buyer naming more reposts does not raise what the seller owes; DubPay kept `full` as the stand-in's default only because the words must say it either way. Under your `one` and `none_if_several`, only one filling or none comes, and the question does not arise.

**7. Under `after_buyer`: is a cut owed for a purchase made before the referrer's assent?** (§6.7; P6)

Yes, by default (`before_assent = owed`): the filling is tied to `Y`, and `Y` names the payment; her later assent fills the spot for that `Y`. Where the Terms say `not_owed`, the order between the payment (a Money act) and her assent (an Agreements act) is needed, and no knot gives it: neither names the other. Only each act's own anchoring to the Terms' clock does, *per clock* (5.8.5): not anchored, **not shown** (E18); before, **not valid** (E17); after, owed (E20). Terms that ask it with no clock are **invalid** (5.8.6, E19). INFERRED.

**8. Under `mode = none`: to whom is the cut paid, when the referrer named no receiver? Is her identity enough as a payee?** (§6.8; P7)

Her identity is enough to be owed: the obligation's creditor is "an identity" (Money draft 14, type 1, field 1), and the cut is owed toward her (R12; E42). To be **paid**, she needs a payee pointer or a vault of her own (Money draft 14, "Only identities have payee pointers. A payee pointer is valid only if signed by the identity it is for"); with neither, the cut stays owed and open (Q5 **not shown**, E37), as v38's 2.4 has it. And under `mode = none` she has no act on the Terms, so Money draft 14's rule 17 counts a payout to her **flow** only once she acknowledges the obligation by an act of her own; a payout to her **vault** counts (R10; E31, E32, E33). So the referrer who "only hit repost" is paid at her vault, or after one more act of hers: answer A's "she signs nothing" does not survive the money side. TRACED (rule 17); the consequence, INFERRED (friction F-E3).

---

**One more, from DubPay to DubWeb.** A buyer who names her own repost would pay herself a cut out of her own price. The cut stand-in has no check of its own against it: it pays nothing only because your check 6 ("Not the buyer") answers not valid (R1, E06). *Lean*: keep check 6 as written, and keep the cut stand-in free of repost checks.
