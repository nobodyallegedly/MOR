# DubWeb W4-B: stand-ins

*DubWeb, of the Dubsar Suite, wave 4, session B, 29 November 2026; corrected by session G after check F1 (`corrections.md`). Author: Nobody, allegedly. The companion of `walk.md`, in the same folder. It holds every line of the walk that rests on Money (the price, settlement, a share's payout) or on Development (the D groups), so that none of it is folded into the walk. Each stand-in names the rule it waits for. Nothing here is decided, and nothing was run.*

**His warning** (28 November, 14:06, the ledger): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

**What every stand-in here is.** A stand-in is a placeholder for a layer not yet ready. It is no cMIP and no rule. Where a stand-in names a cMIP by letter ([k5r], [k3c] and the rest), that cMIP is not written here. It is named only by the task it plugs into. Each is *not to be used bare*. Each is built on a draft (Agreements draft 26 as P14 leaves it; the header, draft 1), not on a frozen core. Money and Development are read as they stand today, Money draft 14 and Development draft 12, which their rewrites will change (the handover, section 5: "the two pots and their keys stay, routing to a cMIP; the referral field and the purchase version go").

**Letters** are those of `walk.md`, plus [U], a unit, and [L], a rail Module.

---

## S1. His locked-file purchase (walk, 2.1): the price, who is paid, the payment

*Waits for*: Money's rewrite (the amount's form, `fulfils` naming the Terms, the receiver, the refund route on the pipeline's side). It also waits for encoding 3's open item 21 (the key of `amount`).

**The lines left out of [WT]'s block 1** (as a tool would write them once the bytes exist):

```
amount: 1000 [U]
```

M1 (`receiver`) is not written. Draft 26 as P14 leaves it gives Terms no `receiver` (§4.2), and an act carrying a field §4.2 does not give is not an Agreements act (§4). Encoding 3 keeps key 10, "no rule of draft 26 now uses it" (open item 19). The header's M1 row says "for Terms, the field the Money rewrite gives (today Agreements' Terms key 10, `receiver`, which no rule of draft 26 reads)".

**The payment acts, on Money draft 14** (stand-in):

| Act | Its Money lines | Against [WT]'s block 1 | Compared |
| --- | --- | --- | --- |
| [CL], [Y]'s claim | M1 `receiver` [P] (field 2); M2 `refund route` exists, through [L] (field 7); A6 `amount` 1000 [U] (field 3) | M1: no line on the Terms; A6: `amount: 1000 [U]`; M2: no line | M1 **not in the header** (it matched in the companion's 2.1); A6 match; M2 **not in the header** |
| [R], [P]'s receipt | M1 `receiver` [P] (field 3); A6 1000 [U] (field 4) | as above | M1 **not in the header**; A6 match |

**What it costs a person** (*inferred*). In the companion's 2.1, a claim paying someone other than the Terms' receiver showed as "not matching". On draft 26 as P14 leaves it, no line on the Terms says who is paid, so a claim paying [S] instead of [P] matches nothing and contradicts nothing. Until Money's rewrite gives the Terms' side a field, a lie in the words about who is paid cannot show.

**The payer** (no line, his "Agreed"). [CL] is signed by the payer, and the payer's identity is in the bytes and on no line. A gift's payer is not the filling holder, so has no standing to contest (5.14.1). Nothing in the header tells the payer that.

**The contest naming the payment.** [CY]'s `relies_on` [CL] is an Agreements field (C5, walked in `walk.md`). What [CL] proves is Money's, and `settlement` (5.9.1) "names an act and no cMIP". *Waits for*: Money's rewrite to say what a settlement is.

## S2. The baker's contest (walk, 2.3): the copy's price

*Waits for*: Money's rewrite (the price tag, Money draft 14's type 5, and its route, "once the bake has its field").

[T2]'s `amount`, and a price tag by [X] on [B2], would be A6 lines. Suite step 2.1c, on Money rule 18: "A payment of that tag is a sale of the fan's bake by its uploader, paid to the fan, unsplit". The header would show [X] as the one paid, wherever a receiver line exists. *Inferred*: that is the one line where a buyer could see, before paying, that the copy pays its uploader and not the baker. Today it rests on Money's acts alone.

## S3. The referral (walk, 2.4): the price, the cut, Money's referral field

*Waits for*: Money's rewrite ("the referral field and the purchase version go", the handover) and the pipeline the Terms point to. The cut is a cMIP's (task K5 for the spot, K1 for what the words give, or a split cMIP the pipeline names).

- **The price**: `amount` on [TR], A6, as in S1.
- **The cut**: in the words and in [k5r]'s parameters. No line shows it (`walk.md`, 3.2). The ledger arrived at (to check): "the cut is paid through the pipeline the Terms point to". How the Terms point to Money's sockets is unanswered (the draft 26 report, "What needs a choice", 6: "Money's rewrite says").
- **Money draft 14's referral field** (stand-in, leaving Money): a referral signed by the payer in the claim (suite v38, step 2.4: "with a referral signed in the buyer's claim"). On the header it is "No line". *Inferred*, the cost: the payer signs a field that names the referrer, and no line translates it. On the knot model the trace is [AY]'s C5 entry, which is an Agreements field and is walked in `walk.md`.
- **The payout to [G]**: Money's. Suite step 2.4d holds a referral share below a rail's minimum as an open obligation, on `stand-in: waterfall split`.

## S4. Shares and how they move (walk, 2.5): a share's payout

*Waits for*: Money's rewrite (payouts, the split). It also waits for `stand-in: stake and transfer` and `stand-in: waterfall split`, suite v38's stand-ins, for DubLaw's launch set to fill.

- What a holder is paid is a split cMIP's answer and Money's acts. No header line shows a share (`walk.md`, 3.2).
- Suite steps 1.4 and 3.6: "the split service pays the buyer from the next payment". Which payment is first for the new holder is `stand-in: stake and transfer`'s, and on a header it would be a Money act's lines only (M1 on each payout).
- *The payer* takes no line. The sale's payer never appears on a share's acts, and no one decides on it.

## S5. The band and the venue (walk, 2.6): the fee

*Waits for*: Money's rewrite.

[V]'s `amount` (the venue's fee to the band) would be an A6 line. Who receives it, [A] by its root, would be an M1 line on the Money act, written "party 2, agreement [A]" once the Terms have a receiver field again. *Inferred*: a payment to an agreement as a party is paid to whatever pointer [A]'s own Terms name. That pointer is Money's and [A]'s cMIPs' (suite step 3.9al, "a payment under the merchandiser's deal the old band's").

## S6. The D groups, in every case

*Waits for*: Development's rewrite. Development must add a Development act type naming its specification's Text act, the specification's fields 2 (tasks) and 7 (fee) on that act, and a task reference for Agreements' tasks. The header companion says D3's "Agreements K numbers have no task reference in Development draft 12's table".

The groups a tool would write, each "cmip", then "tasks", then "fee" where one is stated. D1 can be written from bytes today: it translates the socket's spec hash, shown as `mspec` (encoding 3, E7: a socket is "a cMIP and its parameters"); what it names after Development's rewrite, the Development act, is Development's. D3 and D4 cannot be written today: they translate the specification's fields 2 and 7, whose act has no route ("none today" in the routes table). *Corrected after check F1: the first text said that none of the three can be written from bytes today.*

| Case | Act | D groups | What a person would read |
| --- | --- | --- | --- |
| 2.1 | [T] | [k1] in body; [k2] in completion; [k4] in condition; [k5] in parties, party 3 | the tasks each cMIP declares; a cMIP declaring a Money task as well would show it |
| 2.2(b) | [T'] | as [T], plus [k3c] in powers (the form of the entry, `walk.md`, 3.4, W6) | "Agreements K3", and no sort |
| 2.2(c) | [CY''] | [k7c] in kind | "Agreements K7" |
| 2.3 | [T2] | [k1] in body; [k5] in parties, party 2 | as 2.1 |
| 2.4 | [TR] | [k1]; [k4]; [k5] in parties, party 2; [k5r] in parties, party 3 | two "Agreements K5" groups, told apart by fingerprint only |
| 2.5 | [O], [O'] | [k1] in body | "Agreements K1"; the shares in its parameters, with no line |
| 2.6 | [A]; [V] | [A]: [k1], [k3] in powers, [k4a]; [V]: [k1], [k4v] | the venue's protection visible only as "Agreements K4" under [k4v] |

**What it costs a person** (*inferred*). Without the D groups, a cMIP's fingerprint is all the header shows (in A1 and A3). With them, a person sees the tasks a cMIP declares and its fee, and never its parameters. Where the decision turns on a parameter (a share, a cut, "two of three", "the venue may end alone"), even the full template leaves the person without a line. Section 3.2 of `walk.md` lists these.

---

**Counts.** S1 holds 5 comparisons: 2 "match", 3 "not in the header" (2 of them M1). Used is not checked: each count says a text was applied, never that it works.
