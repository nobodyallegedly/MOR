# Words of sale, draft 1

*Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

*DubPay, wave 4, session F, 29 November 2026. Author: Nobody, allegedly. A proposal and a record of work, DubPay's: nothing in it is chosen, and none of it is a rule of Money, of Agreements or of any core text. It fills v38's `stand-in: words of sale` (A's S14). Read at draft 26 commit `6b058a9` (pull request 292), header draft 1 on pull request 433, the freeze test suite v38 on pull request 373, Money draft 14 on main, DubPay's stand-ins file on pull request 456, and DubLaw's W4-E (branch `claude/dublaw-w4-e-buyer-spot`, commit `9e3a4f8`). Marks: TRACED (to a rule, a line, a step or an act), COUNTED (by the checker, rerunnable), INFERRED (DubPay's).*

> **Warning. Agreements is not to be used bare.** (draft 26, §0)
>
> His words (28 November, 14:06, `docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"
>
> This cMIP is a draft, built on a draft, and on stand-ins for Money and Development, which are not ready. Do not sell, pay or sign under it with anything of value. Test identities only; regtest or signet only.

**In plain words.** These are the words a seller's Terms are read by when money is paid. They say who is paid and by which payment rule book; whether a payment naming the Terms is a purchase, a tip, or money to be given back; what a purchase gives (a key, a month, access with a requirement); and when a refund is owed. They read a payment only against the Terms it names, as they stood: nothing that follows changes what a purchase bought.

**v38's "publication", read for draft 26.** Draft 26 has no publication. v38's line, "reads a payment naming a publication, or a sale naming none, under the publication's words", is read here as: a payment naming **Terms with an `amount`** (or with none, for a tip), or a payment naming no Terms of this agreement, under **these Terms' words**. Each place this reading does not fit is in section 13 (WS-F2), as A's F2 and F9 ask.

## 1. The task it plugs into

- **Task**: K1, Body (draft 26, §6). TRACED.
- **Socket**: Terms, `body`: "the cMIP beside the words" (§6, K1's row; §4.2, `body`). One socket per Terms act.
- **Its one question** (§6, quoted): "What do these words say?"
- One cMIP, one task, one socket. It carries two things that are not tasks of their own: the payment cMIP's name (A's S2), read by `payment-by-rail/`, and DubLaw's open-obligation part (W4-E, `open-obligation-part-draft-1.md`), which DubLaw writes as a part a K1 cMIP carries; this text carries it by name, does not restate it, and gives it its `owed_back` answer (WS-9).

## 2. Parameters

The body socket is `[this cMIP's fingerprint, params]`; only this cMIP reads `params` (§4). Each parameter is a proposal (INFERRED); the kinds are draft 26's (§4.1) where it has one.

| Parameter | Type | Meaning |
|---|---|---|
| `payment` | a fingerprint | the payment cMIP that settles payments under these Terms: `stand-in: payment cMIP named in the words` (file A) |
| `receiver` | a party, by its position among the Terms' `parties` | who is paid: `stand-in: receiver named in the words`; where that party is an agreement, `stand-in: payee of an agreement party`, one level |
| `refund_route` | a rail, in Money's form, optional | the pipeline's stated refund route: `stand-in: refund route shown`; read by no rule here: it says a route exists, never that a refund will be made |
| `gives` | a list, in DubLaw's open-obligation part's shape (`delivery`, `period` with `length`, `until` with `point`, `held`; and `access` with `requires`, a fingerprint, added here) | what a purchase gives; whether each entry is still owed is that part's answer, not this cMIP's |
| `mismatch` | the word `owed_back` or `tip`; optional, `owed_back` where absent | what a payment naming these Terms is when it does not match their price |
| `after_end` | the word `owed_back` or `tip`; optional, `owed_back` where absent | what a payment shown after the agreement's ending is |
| `refund` | `{within, kind}`, optional: a length on the Terms' clock, and the fingerprint of a K7 kind | a purchase is refunded where its payer's Statement of that kind, naming the payment in `settlement`, is anchored within `within` of the payment |

"Where absent" is this cMIP's own reading of words that say nothing, as v38 3.9aj has it ("where its words say nothing, it is owed back, as v37 had it (the MOR lead's answer 12)"); it is not the grammar's default, and answers never say "by default" for it.

## 3. Accepts and produces

**Accepts** (§6's row, TRACED): "the Text act `body` names, by its act id (5.2.2)", with, as every cMIP, "its own parameters, the acts held, and the answers of the clock the Terms name" (§6's opening). **Needs more, named** (INFERRED; each in section 6):

1. The record asked about (a Money receipt or claim, A's S4) and the payment cMIP's answer on it (`payment-by-rail/`: valid, not valid or unchecked, with the payer and the amount moved).
2. The ending condition's answer for these Terms (K4), with the acts that met it, or its point on the clock: §6's K1 row does not give it.
3. For an agreement receiver, that agreement's own receiver (S7).

**Produces** (§6's row: "a reading for people, and any parts for machines that other cMIPs and these grammar rules read"), for a record and a question, an answer **valid**, **not valid**, **unchecked**, **shown** or **not shown**, naming this cMIP and the rule, with its ground and qualifiers:

| Question | Answer, where it is so | And, for another cMIP |
|---|---|---|
| `purchase`: is it a purchase under these Terms? | **valid** (WS-8) | in the shape DubLaw's buyer's spot reads (`stand-ins/payment-proof.md` of W4-E): `terms_read`, `amount`, `payer`, `money_answer` |
| `tip`: is it a tip through them? | **valid** (WS-5, WS-6, WS-7) | |
| `owed_back`: is money owed back on it? | **valid** (WS-9, WS-10); **not valid**, "repaid" | in the open-obligation part's shape (OO-6): `owed`, `repaid`, `unchecked` |
| `after_end`: is it shown after the ending? | **shown** / **not shown** (WS-7) | |
| `refund`: is a refund owed on it? | **valid** (WS-10) | |
| `gives`: what does the purchase give? | **valid**, with the `gives` entries of the Terms it names (WS-11) | the open-obligation part's `gives` |

## 4. Encoding

No bytes. The vectors write Agreements acts in draft 26's field names (§4) and Money acts in Money draft 14's; encoding 3's keys for the keepers' cMIP, the closing pointer and the price are open (its open items 14, 15, 21). The price is read in Money's amount form, unit by fingerprint and value in its smallest part: `stand-in: price in Money's amount form` (file A); its key stays open item 21.

## 5. Where its answers and DubLaw's buyer's spot meet

*What a purchase gives the buyer is K1's under draft 26 (5.10.7: "exactly what the Terms its proof names give, as their K1 cMIP reads them"); the buyer's spot (K5, DubLaw's W4-E) proves the filling.* This cMIP keeps its answers in the shapes the spot and the part read (section 3). Where they differ, it says so here and settles nothing (INFERRED; each also in section 13, WS-F5, WS-F6):

1. **Who matches the price.** The spot's payment-proof stand-in matches `amount` itself; this cMIP matches it too (WS-5, by `stand-in: price matched with payment`); and the client matches A6 (header, "Client conformance: matching"). Three matches of one price, "held once" (5.9.2).
2. **A gift.** Money draft 14 rule 11: a payment naming no payer is a gift, and it pays. This cMIP answers it a purchase, `payer` none; the spot's BS-3 asks `payer` to be the assenting signer, so a gift fills no spot.
3. **`money_answer`.** The spot reads Money's own answer (`settled`, `not settled`, `unchecked`); this cMIP reads the payment cMIP's (valid, not valid, unchecked) and gives `settled` only with a purchase. A payment that is no purchase (a mismatch) the spot answers "does not meet"; this cMIP answers it owed back.
4. **Never owed.** OO-6's shape has `owed`, `repaid`, `unchecked`, and no word for a payment on which nothing was ever owed (a tip, a gift, a purchase without a refund): this cMIP answers **not valid** there and gives no OO value.
5. **The order against the ending.** The spot's BS-5 reads the buyer's assent against the ending; this cMIP reads the payment. Both lean to the buyer where nothing orders them (valid, as shown, with the note).

## 6. What it declares it needs

In plain words; **the form is Development's and not written** (draft 26, §7): `stand-ins/declaration-form.md`, labelled "stand-in: declaration form, waits for Development".

- **A clock**, where `gives` holds `period` or `until`, or `refund` is given: Terms that set one and state no `clock` do not supply what this cMIP declares, and are **invalid** (5.8.6; v38 7.9). Otherwise no clock.
- **No keeper.**
- **Beyond §6's K1 row**: the payment cMIP's answers; the ending condition's answer (K4) for the same Terms; for an agreement receiver, its own receiver.

## 7. The rules a verifier applies under it

Beneath (the grammar's, applied first, not this cMIP's): Terms whose body's cMIP is not named by fingerprint are **invalid** (5.2.1); Terms that do not supply a clock it declares are **invalid** (5.8.6); Terms that state a clock and are not yet anchored are **not shown** as anchored, "not yet anchored", and nothing counts under them (5.8.5); without this cMIP, every answer below is **unchecked** (§6). A fork of two endings is answered **fork** beneath (5.5.5); this cMIP reads the agreement as not ended.

Under this cMIP, each answer naming "words of sale, draft 1" (its fingerprint) and the rule. Every answer but **unchecked** rests on the acts held and is qualified **as shown**; one that rests on the clock also **per clock**; one about a record that rests on an act of a branch set aside also **disputed** (WS-13).

- **WS-1** (MUST) It reads only records whose `fulfils` names these Terms (`stand-in: payment naming the Terms`). A record naming any other act (a bake, a tag on it, a pointer) is **not valid** for every question, "names no Terms of this agreement: outside these Terms"; nothing is owed back under them (v38 2.1, 2.1c).
- **WS-2** (MUST) The payment cMIP is the one `payment` names. Absent: **unchecked**, "no payment cMIP named in the words' parameters". Not a fingerprint: **not valid**, "the payment cMIP is not named by fingerprint" (5.2.1, as this cMIP reads it: `payment-by-rail/`'s PR-F2). Not held, or its answer not held or **unchecked** (pending): **unchecked**, the payment cMIP's ground carried. **Not valid**: the payment counts for nothing (Money rule 8), **not valid**.
- **WS-3** (MUST) The record's payee is the receiver `receiver` names; for a party named as an agreement, its own one receiver (S7). Absent: **unchecked**. An agreement whose own receiver is an agreement: **unchecked**, "two levels". Another payee: **not valid**, "paid to another than the receiver these words name".
- **WS-4** (MUST NOT) Match a payout against the price: a record whose payer is the receiver is a payout of what it received, **not valid** for every question here, "a payout, never matched against the price" (`stand-in: price matched with payment`; its division is `stand-in: waterfall split`'s).
- **WS-5** (MUST) Where the Terms carry `amount`, the payment matches it, same unit and value (`stand-in: price matched with payment`). It does not: as `mismatch` says, owed back where it says nothing, or a tip.
- **WS-6** (MUST) Where the Terms carry no `amount`, a payment naming them is a tip through them: no purchase, nothing owed back (v38 2.4k, read for draft 26).
- **WS-7** (MUST) **The ending.** Where the Terms' ending condition answers **valid** (K4): a payment **shown** after the acts that met it (5.13.3: its record's knots, the receiver's own line among them, lead to them; v38 2.6), or anchored after the ending's point, **per clock** (v38 2.7), is read as `after_end` says: owed back where it says nothing, or a tip. A payment the ending is shown after is **not shown** after it, and read as before. Neither: **not shown**, "no order shown", and read as before, the purchase given with the note "not shown before or after the ending" (INFERRED: the buyer's side, as DubLaw's BS-5). A payment not anchored, against an ending on the clock: **not shown**, per clock, "not anchored", read as before with the note. An act the order needs, named and not held: **unchecked** (5.13.3). The ending **unchecked**: **unchecked**, unless the payment is shown before it (5.5.2(g)).
- **WS-8** (MUST) **A purchase**: **valid** where WS-1 to WS-7 hold and the payment matches the price. It is given with the Terms it names, the amount moved, the payer the payment commits to (none for a gift: "a gift: no payer named: no buyer for a spot (Money rule 11)"), and `money_answer` `settled`. Anything else is **not valid**, naming the rule that decided it.
- **WS-9** (MUST) **Owed back**: **valid** where WS-5 or WS-7 reads the payment owed back, owed by the receiver (and past what it holds, as `stand-in: waterfall split` answers), to the payer the payment commits to; a gift owes nothing back, **not valid** (Money rule 11). **Repaid**: a Money record naming the owed payment in `fulfils`, paid to its payer, valid under its payment cMIP, on the refund rail the payer's own claim names where it names one (Money rule 17; `stand-in: refund route shown`), for the whole amount: **not valid**, "repaid". Part of it: **valid**, "still owed: … of …". A repayment on another rail than the claim names repays nothing. A repayment whose payment answer is unchecked: **unchecked**. Its OO-6 shape: `owed`, `repaid`, `unchecked`.
- **WS-10** (MUST) **A refund**, where `refund` is given: on a purchase, the payer's own Statement of the kind `refund.kind` names (a K7 cMIP), naming the payment's record in `settlement` (5.9.1), anchored within `within` of the payment's anchoring: **valid**, per clock; a refund is then owed back as WS-9 says. Past it: **not valid**, per clock. Either not anchored: **not shown**, per clock. No request held: **not shown**, as shown. No `refund`: **not valid**, "these words give no refund".
- **WS-11** (MUST) **What a purchase gives**: the `gives` entries of the Terms the payment names, **valid**, for DubLaw's open-obligation part to answer whether each is still owed; a requirement (`access`, `requires`) is stated, and whether a delivery meets it is the checker it names (v38 6.1, 8.6). No purchase: **not valid**, "no purchase: nothing given".
- **WS-12** (MUST NOT) Read a later agreement, a closing pointer, an ending or any later act as changing what a purchase gave (5.10.6, 5.10.7; companion 8.11 (2)): a payment is read under the Terms it names, as they stand, whatever came after (5.5.3, as the companion's 8.10 reads it).
- **WS-13** (MUST) An answer about a record that rests on an act of a branch whose tip was set aside, signed by one who signed none of that branch, stands and is qualified **disputed** (5.12.6).

## 8. What it never does

The six guarantees §6 keeps beneath every cMIP (TRACED), and how this one leaves each whole (INFERRED):

- **Who signed** (§5.1, §5.4, §5.6, §5.7): it counts nothing in anyone's name; a purchase makes no one a party (the spot does, K5), and a refund request counts only as its payer's own Statement (5.6.1(a)).
- **What names what** (§5.13): it reads a payment's Terms by `fulfils`, a request's payment by `settlement`, an order by knots and the clock only; never a naming in an act's content.
- **A fork** (§5.12): two endings that are a fork leave the agreement not ended (5.5.5), and it never chooses between them; a payment resting on a set-aside branch is **disputed** (WS-13).
- **The stated where** (§5.8): a Money record is no act of the agreement, so the where does not reach it; the Statements it reads (the ending, a refund request) are given to it only where they are at the where (5.8.2).
- **An anchoring** (§5.8): it places a payment against a point, and a request against a window, only by their own anchoring to the Terms' clock, per clock; no reader's anchoring.
- **The unknown party's protection** (§5.10, 5.5.3): WS-12; what a purchase gives is read from the Terms it names, and an ending only decides what a *later* payment is.

## 9. The header lines a client shows for it

By header draft 1's line ids (TRACED): on the Terms, **C4** (`text`, directly by `body`), the body's **D1** (`cmip`, `in body`), **D3** (`tasks`: `Agreements K1`), **D4** (`fee`, where its specification states one), **A6** (`amount`), **A1** (`parties`, the receiver among them by position), **A3** (`ending`), **A4** (`clock`, where `gives` or `refund` needs one). On a payment, the lines of `payment-by-rail/` section 9; on a refund request, **C2**, **C3** (`under` the refund kind's cMIP), **C4**, **C5** (`terms`, `settlement`).

Lines a person needs to decide, which the header lacks (INFERRED; WS-F8): **who is paid** (M1 on Terms translates key 10, which no rule reads and S6 never writes, so a buyer sees no receiver at all); **which payment cMIP** settles the price; **what a purchase gives and for how long**, what a late or mismatched payment is, and the refund window (all parameters, which no line shows; "what the words mean" takes no line); the pipeline's refund route (M2 has no byte on that side). And one line misleads: A6 with its matching shows a payment of another amount as "not matching", where these words may read it as a tip.

## 10. Stand-ins

**Money**, cited by name only from `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` (pull request 456), never restated:

- `stand-in: words of sale` (S14), the one this cMIP fills; waits for: not named.
- `stand-in: price in Money's amount form` (S1); waits for: not named.
- `stand-in: payment cMIP named in the words` (S2); waits for: not named.
- `stand-in: price matched with payment` (S3); waits for: not named.
- `stand-in: settlement as a receipt or claim` (S4); waits for: not named.
- `stand-in: payment naming the Terms` (S5); waits for: the ledger's "a payment names, by fingerprint, the Terms it pays under (Money)", and "the purchase version goes".
- `stand-in: receiver named in the words` (S6); waits for: the receiver as a payee pointer's cMIP.
- `stand-in: payee of an agreement party` (S7); waits for: the receiver as a payee pointer's cMIP.
- `stand-in: refund route shown` (S8); waits for: not named.
- `stand-in: no Control, receipts only` (S11): it names no Control socket; waits for: the Control socket.
- `stand-in: payment by rail` (S13), its payment cMIP in the vectors; waits for: not named.
- `stand-in: waterfall split` (S15), for what is owed back past what the receiver holds, and for a payout; waits for: not named.

Not used: S9 (a fee), S10 (which pot a repayment goes to: Money's rule 3 is not run here, so a repayment's pot is not checked), S12 (a referral).

**Another Dub's cMIPs, by path, not stand-ins**: DubLaw's buyer's spot and open-obligation part, W4-E (`reports/dubsar/dublaw/wave-4/E/`, branch `claude/dublaw-w4-e-buyer-spot`).

**Development, Envelopes and the clock's layer**, in this folder's `stand-ins/`:

- `stand-ins/declaration-form.md`: stand-in: declaration form, waits for Development (draft 26, §7; 5.8.6).
- `stand-ins/clock-and-anchoring.md`: the `anchor` of the vectors, waits for draft 26 §7's first two lines (the clock's layer).
- `stand-ins/signer-line.md`: a Money record's `prev`, the signer's line across layers, waits for Envelopes' rewrite.

## 11. Vectors

`vectors/words-of-sale.json`: 55 cases, run by `tools/dubpay/wave-4/words-of-sale/check.mjs` (COUNTED: 55 match, 0 mismatch). Every rule WS-1 to WS-13 has at least one case, and four cases walk the grammar beneath. The answers it can give each appear: **valid** 20, **not valid** 17, **unchecked** 9, **not shown** 6, **shown** 1; beneath, **invalid** 2 (COUNTED); qualifiers **as shown** 43, **per clock** 6, **disputed** 1 (COUNTED). It never gives **fork** (the grammar's, beneath; ws-ending-fork reads it). No bytes: encoding 3's keys for the keepers' cMIP, the closing pointer and the price are open (its open items 14, 15, 21). Identities are test names.

## 12. Suite steps

v38's thirty steps that name `stand-in: words of sale` (COUNTED, as A's N27), with this cMIP in the Terms' body socket and "publication" read as Terms with an `amount` (INFERRED). **Passes** means the step's answer from the stand-in is one this cMIP gives, walked in the vectors where named; **does not fit** names what draft 26's reading cannot carry.

| Step | With this cMIP in the socket | Result |
|---|---|---|
| 1.7 | A payment under the old Terms or the new is read by each one's own words (WS-12). | **Passes** (ws-closing-pointer). |
| 2.1 | The co-writer's own Terms: a payment naming them is a purchase, nothing owed back (ws-purchase, ws-purchase-not-tip). | **Passes**; "outside the claim's ownership agreement" is the client's showing. |
| 2.1c | A payment naming a bare bake, or a tag on it: outside these Terms, nothing owed back (ws-outside, ws-outside-owed). | **Passes**. **Does not fit**: Money's price tag on the bake prices the same work a second time (WS-F2 (e)). |
| 2.4 | A payment naming the Terms is a purchase whatever wallet pays (ws-purchase). | **Passes** for the purchase. **Does not fit**: "naming the tag", the stablecoin route's last-hop receipt "names in field 9 the ownership agreement" (no field 9 under S5); the referral is S12's. |
| 2.4k | A payment naming Terms with no price: a tip (ws-no-amount-tip). | **Does not fit** as written: v38's tip names a priced publication "itself, with no tag"; Terms with an `amount` have no such sign; the bypassing tag has no act (WS-F2 (a), (b)). |
| 2.4l | A refund owed on a route's purchase: owed back, by the receiver (WS-9). | **Passes** for the answer. **Does not fit**: owed "by each to the one before, each in its hop's unit": the route's hops are Money's (rule 24), not the words'. |
| 2.6 | A receipt in the receiver's line after its own signature on the ending: owed back, to the anonymous payer's fresh identity (ws-after-end, ws-after-end-owed). | **Passes**; "by each party … in the share of it it received" is `stand-in: waterfall split`'s. |
| 2.7 | A payment anchored after the point: owed back, per clock; not anchored: not shown before or after (ws-anchored-after, ws-not-anchored); whether that one is a purchase: valid, as shown, per clock, with the note (ws-not-anchored-purchase). | **Passes**, on DubPay's lean (WS-F3). |
| 3.7w | Owed back, then repaid, part repaid, repaid to the wrong rail, a gift (ws-repaid, ws-part-repaid, ws-repaid-wrong-rail, ws-gift-not-owed). | **Passes** for these; the older pointer, the payer with no address and the notice are Money's (rule 17). |
| 3.7ap | The refund terms, read: `refund` (ws-refund-within). | **Passes** for the reading; who may change them is the collective's. |
| 3.9 | After the fork's line: owed back (WS-7, given the line as the ending's acts). | **Passes**, with the line given; who must sign the fork is `cmip-collective-control`'s. |
| 3.9f | A payment naming another seller's price: paid to another than these words' receiver (ws-other-payee); the refund it owes is not these Terms'. | **Passes**. |
| 3.9k | A sale in the fork's history: a purchase; after the line: owed back. | **Passes**, with the line given. "Void with the original's later acts" is the collective's. |
| 3.9t | — | **Does not fit**: a tag signed by an undesignated party, and a bypassing tag: no tags under draft 26 (WS-F2 (b)); the 50/50 is the split's. |
| 3.9x | The agent's sale: a purchase under the Terms it names (ws-purchase). | **Passes**; what the grant lets the agent sell is the collective's. |
| 3.9aj | — | **Does not fit**: the owner that ended is a party named as an agreement, not these Terms; WS-7 reads only the Terms' own ending (WS-F2 (d)). |
| 3.9al | The album's buyer keeps what she bought (WS-12). | **Passes** for the buyer. **Does not fit**: "what the merchandiser pays", a share of each sale, is a deal's split, not words of sale. |
| 3.9am | The album's buyers keep what they bought, whatever "we use" becomes (WS-12). | **Passes**. |
| 3b.7c | The refund terms, read (`refund`). | **Passes** for the reading; the powers are `cmip-collective-control`'s. |
| 6.1 | The words state the requirement: `access`, `requires` (ws-gives-requirement). | **Passes**; whether a delivery meets it is the checker's (step 8.6). |
| 6.3 | A payment racing the ending: owed back (ws-after-end-owed). | **Passes**. |
| 7.2 | What a month buys: `gives`, `period` (ws-gives-month). | **Passes**; the monthly obligation is Money's. |
| 7.5 | A lapsed month: no new keys. | **Passes** through DubLaw's part (OO-4) on the `gives` this cMIP gives; not this cMIP's own answer. |
| 7.6 | Cancelled: past access stands (WS-12). | **Passes**. |
| 7.7 | A payment naming the old Terms after their closing: read under the old words, owed back (WS-7, WS-12). | **Passes**. |
| 7.8 | The pool's payment to a creator group's Terms with no price: a tip through them, divided by their split (ws-no-amount-tip). | **Passes** as a tip. **Does not fit**: "what each publication's part of the pool is" is the pool's own words, another Terms act's K1. |
| 7.9 | Words selling a month, Terms with no clock: invalid (ws-month-no-clock); Terms not anchored: not shown (ws-terms-not-anchored). | **Passes**. |
| 7.10 | A payment after the ending: owed back; her keys still owed (WS-11 into DubLaw's part). | **Passes**; whether her filling is open is DubLaw's part's. |
| 9.4 | After the fork's line, read as 3.9aj: as for a closing of the Terms themselves, owed back. | **Passes** where the Terms themselves end; **does not fit** for "a publication whose ownership agreement names the closed collective as owner" (WS-F2 (d)). |
| 9.6 | A payment racing the ending, owed back by the receiver, past that by each party's share (ws-after-end-owed). | **Passes** for the answer; the shares are `stand-in: waterfall split`'s. |

## 13. Friction and breaking

Each with the rule, DubPay's lean, INFERRED.

- **WS-F1 (§6, K1; §3.1 Task) — two Dubs would build it differently.** One socket carries the words' reading, the payment cMIP (S2), the receiver (S6), the refund route (S8), what a filling gives and DubLaw's open-obligation part. Two K1 cMIPs that read different parameter names for the same thing (`gives`, `buys`) cannot share DubLaw's part; how a cMIP carries a part is Development's and not written. *Lean*: one parameter map for K1's money and obligation parts, agreed across Dubs; this text uses DubLaw's `gives`.
- **WS-F2 (v38's publication; A's F2, F9) — where the reading does not fit.** (a) A tip "naming publication B itself, with no tag": Terms with an `amount` have no such sign; a tip is only a payment under Terms with no price, or one the words read so (WS-5, WS-6). (b) Tags (signed by the split service, by a designated party, a bypassing one): no act carries them under draft 26. (c) The purchase version and the ownership agreement's versions (3.9o, 3.9z, field 9): no versions. (d) A publication "over an ended owner" (3.9aj, 9.4): the owner is a party agreement, whose ending draft 26 does not make the Terms'; this cMIP does not read it. (e) Money's price tag on a bake and Terms with `envelope` naming the same bake: two prices for one thing (rule 18). *Lean*: Money's redraft retires the publication's price tag and says what a tag on a bake is beside Terms; (d) for the lead: whether a party agreement's ending reaches a payment under Terms that name it.
- **WS-F3 (5.5.3, 5.13.3, 5.13.4).** A payment is no act of the agreement (§3.1, **Agreement**), so "nothing made within it after its ending counts under it" does not reach it; whether it is owed back is the words'. Its order against the ending rests on the receiver's own line (Envelopes' `prev`) or an anchoring; with neither, two honest readers differ (purchase or owed back). *Lean*: purchase, as shown, with the note, as DubLaw's BS-5 leans for the assent; a client anchors payments.
- **WS-F4 (5.14.1; §6, K7).** A refund on request needs a Statement of a K7 kind; what a contest does is "a K7 kind's, or the cMIP of a power of sort `contest`", and K1 is neither, so the buyer's contest cannot be her refund request here. This cMIP names the kind and reads only the request's `settlement` knot. *Lean*: as written; a refund kind is its own K7 cMIP, and the words name it.
- **WS-F5 (5.9.2, "held once") — the core lacks something.** The price is matched by this cMIP, by DubLaw's spot stand-in, and by the client: section 5, items 1 to 3. *Lean*: one match, by the words' cMIP, read by the spot; the client's A6 match labelled as the client's.
- **WS-F6 (DubLaw's OO-6).** No word for "never owed" (section 5, item 4). *Lean*: DubLaw's part reads a **not valid** owed-back answer as no entry.
- **WS-F7 (§3.6, *A task's output*; §6, K1) — two Dubs would build it differently.** §3.6 names one check under K1, "whether what a filling gave still applies"; purchase, tip, owed back and refund are "parts for machines", for which draft 26 gives no answer words. DubPay answers them valid or not valid, naming this cMIP; another Dub could answer "purchase" or "owed". *Lean*: §3.6 says that every part for machines a K1 cMIP gives is a check, answered so.
- **WS-F8 (header) — the header misleads.** The lines missing in section 9: the receiver, the payment cMIP, what a purchase gives; and A6's "not matching" for a payment the words read as a tip.
- **WS-F9 (§6, K1's "Trust": "none: format only") — the header and the core mislead.** A K1 cMIP that carries S2's entry decides who is paid, by which rule book, and what is owed back: it is money code in the format socket, and "Trust: none" says otherwise. And Terms that only *use* a payment rule book ("we use", v38 3.9am) must name a K1 cMIP of this kind to name it at all. *Lean*: Money's socket (PR-F1); until then K1's row says "none, but a part for machines it names".
- **WS-F10 (5.1.2; S7; Money draft 14, "Only identities have payee pointers").** A receiver that is an agreement is paid through one signer its own words name, one level; two levels **unchecked**. *Lean*: for Money's redraft, with "Money's payee pointer may name an agreement's root".
- **WS-F11 (5.8.6).** A clock is needed only when `gives` or `refund` asks for one: a need conditional on parameters, which DubLaw's declaration-form question 1 already raises. *Lean*: the form allows it.
