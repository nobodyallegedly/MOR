# The header study: one page for the MOR lead

*DubLaw for the Dubsar Suite, 29 November 2026. Author: Nobody, allegedly. Header draft 1 (`96bd525e`) against round two, which ran Agreements draft 25. Drafts, not a frozen core: "This version of agreements is not to be used bare. Big warning needs to be placed on it."*

**Three readings, each rerun twice and byte-identical (`rerun.md`):**
- **W**, DubWeb (PR 481): `study.json`, 200 Terms whose words were found.
- **P**, DubPay (PR 465): its own script, 269 Terms from feeds and windows.
- **L**, DubLaw (`reading-A.md`), on W's file.

‡ means COUNTED. **Used is not checked: the kit checked no rule above the core.**

## Lines the round needed

- **A6 `amount`.** 88 Terms state a price in their words (W‡, P‡), and 0 carry a field (P‡). No line on any priced sale.
- **D1 `cmip`.** In 145 of 200 Terms, the words name none of their cMIPs by bytes (W‡).
- **M1 `receiver`.** Present in 164 of 269 Terms; never differs from the words (0‡); named only in the words in 56 (P‡).

  It names a split's service or a deal, not the owners, in 25 (P‡): true, and partial.
- **A1 `parties`.** In 76 Terms the words, CBOR posted in hex, name no party (L, W‡). The line would have been the only list.
- **A3 `ending`.** 131 fields (L, W‡), each a cMIP whose text calls the socket "the update condition" (TRACED). Draft 26 reads it as the ending.

  Four Terms end by a date or by one party in words alone. A3 would show `empty` beside them, a passing-by only an eye catches (L, INFERRED from 37 words-only‡).
- **A7 `keepers` and A4 `clock`.** 23 Terms tie their acts to a place in words, against 1 `place` field. 34 state times in words, against 0 `clock` fields (L, W‡; hand sort INFERRED).

  Under 5.8.2, no keeper means an act counts wherever held, so those words bind nothing. And A4 never shows the deadline.

## Lines that would have caught a loss

**None.**
- Of the catalogue's six losses, five have no act in scope (W‡): posts, Identity, or no Agreements act at all. The sixth, a public assent, is the spot cMIP's meaning, "No line" (W, L).
- No comparison of a payment with its Terms could have been made, not once (P). There were 0 Money acts, and the 395 paid invoices were the hosts' bank, not acts (P‡).
- An A6 line would have flagged one instalment (P‡): a false alarm.

## Lines never needed

- V1 to V5: 0 bakes and 0 public key deliveries (W‡).
- A2: 0 of 760 Statements carry `for` (W‡).
- A5: 0 fields, 0 words (W‡).
- D3, D4 and M2: no field in the round (W‡). M2 is promised in the words of 34 Terms (W‡, P‡).

## Where the readings differ

- **Payments.**
  - W's port: 93 tied, 63 paid the price, 22 less, 4 more‡.
  - P: 142 tied, 64 exactly, 25 shares passed on, 1 less, 0 more‡.

  W counts shares as "less", as W says; the scopes differ too. This page uses P.
- **M1 in words only.** 12 in W, 56 in P‡: scope again.

## Where draft 26 changes the reading

- A3's meaning: from the update condition to the ending condition.
- A7: a sorted list of keepers, with K9 beside it.
- 5.8.6: a condition in time needs a stated clock. The 102 shower-work Terms have a floor counted in blocks and no clock (L, INFERRED).

---

## Questions for the MOR lead

All three readings' questions, checked against what-stands-now.md and principles.md.

**Answered by those pages, not asked:**
- W's "a client shows when an act has no header": "A mismatch is the client's call".
- W's "no header over CBOR words": "Text first … 'find my human form here'" (DubLaw's reading, to check).
- W's `61bcdb5b…`, which is no fingerprint: question 21 of the first batch, on its lean.
- W's K6 and K8 having no D1 place: "`receiver` and Control move to Money"; "§5.11 goes".
- P (b), M1 that names a deal: "`receiver` and Control move to Money", which makes it Money's review's.
- P (c), a payment that is no act: "a payment names the Terms it read".
- P (d), the shares of a split: "Shares and how they move are the cMIPs'".
- L, the round's update conditions: "No versions, no updates" and his "An update in human terms does not exist in the core".
- A line for parameters (a count, a deadline, a spot's terms): question 23, on its lean.

**Asked:**
1. **A6 first** (P (a); P case 8). Should `amount` get its key (encoding 3, item 21) before Money's other lines, with one amount per Terms and a price in parts being a cMIP's? *Lean*: yes, both.
2. **A7 and A4 carried always** (L). Should they be written `none` where absent, as A3 is written `empty`, since no keeper changes what counts (5.8.2) and 23 Terms' words named one? *Lean*: yes.

**For Nobody, allegedly:** none.
