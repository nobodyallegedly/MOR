# stand-in: role evidence, waits for Development's modules and the relay transport cMIP

> **Agreements is not to be used bare.** (Agreements, draft 26, §0) His warning (28 November, as `docs/decisions.md` records it): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> **A stand-in, not a rule.** Kept apart in its own file so it can be swapped when the text it waits for lands; never folded into the cMIP text that cites it. DubPay's session W4-B, 29 November 2026: a proposal, DubPay's.

**Waits for:** Development's modules (a rail Module, named by fingerprint) and the relay transport cMIP's delivery record (v38 step 2.4f: "the record's format the relay transport cMIP's"), with the MICS's relay. None is ready.

**What it stands for.** The forms of evidence, other than the buyer's knot, that a plan's role share may accept: **a rail Module's share** (v38 step 2.4e: the Module the payment in ran through, shown by the service's own receipt) and **a serving relay's share** (step 2.4f: a delivery record signed by the relay, acknowledged in the buyer's claim).

**What `Waterfall split, draft 1` does today:** accepts only `knot` (W4, by Money's `stand-in: referral by the buyer's knot`). A plan naming another form is read, by this draft, as a role share no evidence fills (W3). Steps 2.4e and 2.4f's relay part do not fit until this stand-in is filled.

**On the swap.** Each form becomes a value of a role's `evidence`, with the act it reads; W4 gains one line per form; the vectors gain one case each.
