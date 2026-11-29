# DubPay W4-F: payment by rail and words of sale

*DubPay, wave 4, session F, 29 November 2026. Author: Nobody, allegedly. A record of work and a proposal, DubPay's, not a decision. Built on Agreements draft 26 (tagged hash c60cc43f…), a draft, not a frozen core.*

> **Agreements is not to be used bare.** (draft 26, §0) His words (28 November, 14:06, `docs/decisions.md`): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

**The wish** (Nobody, allegedly, 26 November, 16:46): "We need to change the current wish to updating the core after the findings"

**Started** after checking that pull request 456 holds file A (`reports/dubsar/dubpay/wave-4/A/stand-ins-money.md`), read whole. Marks: TRACED, COUNTED (by the two checkers, rerunnable), INFERRED (DubPay's).

## In plain words

1. **Payment by rail** is the rule book that says when a receipt proves money moved on a rail, and which of several receipts of one payment is the true one. **It has no place to plug in under draft 26**: the sockets that took it left Agreements. Today it is reached only through the words' parameters.
2. **Words of sale** is the cMIP of a seller's words (K1): who is paid, by which payment rule book; whether a payment is a purchase, a tip, or owed back; what a purchase gives; when a refund is owed. No later act changes what was bought.
3. So **every money decision of a Terms act rides on the cMIP of its words**, whose trust draft 26 calls "none: format only": the main breaking (PR-F1, WS-F9).

## What was written, file by file

Under `reports/dubsar/dubpay/wave-4/F/`:

- `payment-by-rail/`: `payment-by-rail-draft-1.md` (the cMIP, in DubLaw's thirteen-part form, rules PR-1 to PR-10), `vectors/payment-by-rail.json` (22 cases), `stand-ins/declaration-form.md` and `stand-ins/rail-module-specification.md`.
- `words-of-sale/`: `words-of-sale-draft-1.md` (the K1 cMIP, rules WS-1 to WS-13; its section 5 says where its answers meet DubLaw's buyer's spot and open-obligation part, W4-E), `vectors/words-of-sale.json` (55 cases), `stand-ins/declaration-form.md`, `clock-and-anchoring.md`, `signer-line.md`.
- `report.md`: this file.

Under `tools/dubpay/wave-4/`: `payment-by-rail/check.mjs`, `words-of-sale/check.mjs`; no dependency; each says first that it checks a text against its vectors and is not a verifier of the core.

## Vectors and checkers (COUNTED)

- `node tools/dubpay/wave-4/payment-by-rail/check.mjs`: **22 cases, 22 match, 0 mismatch.** Every rule PR-1 to PR-10 has a case; answers given: valid 9, not valid 5, unchecked 8; qualifier as shown 3.
- `node tools/dubpay/wave-4/words-of-sale/check.mjs`: **55 cases, 55 match, 0 mismatch.** Every rule WS-1 to WS-13 has a case, and four walk the grammar beneath; answers given: valid 20, not valid 17, unchecked 9, not shown 6, shown 1, and beneath, invalid 2; qualifiers as shown 43, per clock 6, disputed 1.
- Run on a copy with two expected answers changed, each checker reported 2 mismatches.
- No bytes anywhere: encoding 3's open items 14, 15 and 21 (the keepers' cMIP, the closing pointer, the price) are open. Every identity is a test name.

## Suite steps (INFERRED; each step's row is in its text's section 12)

**`stand-in: payment by rail`, 8 steps.** Pass: 3.1, 3.7g, 3.7ax, 3.9z, 3b.7e (5). Pass in part: 1.7 (does not fit: "a judge never handles what it judges", since no rule can compare a cMIP in parameters with one in a socket), 3.9o (does not fit: the division "by the new agreement that history holds" needs versions) (2). Passes on a condition: 3.9am, only if the "we use" Terms name a words cMIP that carries the payment entry (1). None fails.

**`stand-in: words of sale`, 30 steps.** Pass: 1.7, 2.1, 2.6, 2.7, 3.7w, 3.7ap, 3.9, 3.9f, 3.9k, 3.9x, 3.9am, 3b.7c, 6.1, 6.3, 7.2, 7.5 (through DubLaw's part), 7.6, 7.7, 7.9, 7.10, 9.6 (21). Pass in part: 2.1c, 2.4, 2.4l, 3.9al, 7.8, 9.4 (6). Does not fit: 2.4k (a tip "with no tag"), 3.9t (tags), 3.9aj (an owner that ended, which is a party agreement, not these Terms) (3). None fails: no step's answer comes out the opposite of v38's.

## Friction and breaking (INFERRED, with leans in each text's section 13)

**Where a cMIP cannot be built on the core as written**
- **PR-F1** (§3.1, §6): no socket takes a payment cMIP; Money draft 14 rule 4 expects one. *Lean*: Money's redraft gives the socket.
- **WS-F2 (b–d)**: v38's tags, versions and "an ended owner" have no act under draft 26.

**Where two Dubs would build the same thing differently**
- **PR-F2** (§3.1, 5.2.1, 5.8.6): is a cMIP named in a socket's parameters a task? The text says no and also "anywhere".
- **PR-F3**: Money's four answer words against draft 26's.
- **WS-F1**: one K1 socket carries reading, payment, receiver, refund route and DubLaw's part, with no form for composing them; parameter names must be agreed across Dubs.
- **WS-F3**: a payment with no order against the ending (purchase, or owed back).
- **WS-F7** (§3.6): K1's parts for machines have no answer words; DubPay used valid and not valid.

**Where the header misleads**
- **WS-F8, PR-F7**: no line shows who is paid on Terms (M1 translates a byte no rule reads), the payment cMIP, the rail Module, the payer, or what a purchase gives; A6 shows a payment the words read as a tip as "not matching", and a receipt's field 4 rather than what moved.
- **WS-F9**: K1's "Trust: none: format only", for a socket deciding money.

**Every case where the core lacked something**
- **WS-F5** (5.9.2): the price is matched in three places (this cMIP, DubLaw's spot stand-in, the client).
- **PR-F5**: a receipt and a claim naming two Terms are two knots; which one "names the Terms it read" (5.13.2) is not said.
- **WS-F4** (5.14.1): a refund request needs a K7 kind.
- **WS-F10, WS-F11**: a receiver that is an agreement has no payee pointer; a clock needed only by some parameters.

**With DubLaw's W4-E, not settled** (words of sale, section 5): a gift pays but fills no spot; OO-6 has no word for "never owed".

**A finding for DubPay** (PR-F9): file A has no stand-in for the rail's verification and sameness answers (Money draft 14, rules 8, 12), though S13 rests on them; not invented here.

## Stand-ins used

From `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` (pull request 456), by name, with what each waits for: `stand-in: price in Money's amount form` (S1), `stand-in: payment cMIP named in the words` (S2), `stand-in: price matched with payment` (S3), `stand-in: settlement as a receipt or claim` (S4), `stand-in: refund route shown` (S8), `stand-in: payment by rail` (S13, filled here), `stand-in: words of sale` (S14, filled here), `stand-in: waterfall split` (S15): waits for: not named. `stand-in: payment naming the Terms` (S5): waits for "a payment names, by fingerprint, the Terms it pays under (Money)" and the purchase version going. `stand-in: receiver named in the words` (S6) and `stand-in: payee of an agreement party` (S7): wait for the receiver as a payee pointer's cMIP. `stand-in: no Control, receipts only` (S11): waits for the Control socket.

DubPay's own, in each `stand-ins/`: declaration form, twice, and rail Module specification (wait for Development); clock and anchoring (waits for the clock's layer, draft 26 §7); the signer's line (waits for Envelopes' `prev`).

## Questions

**For the MOR lead, one batch** (each with DubPay's lean, INFERRED):

1. Where a payment cMIP plugs in until Money's redraft, and whether a cMIP named in a socket's parameters is a task (PR-F1, PR-F2, WS-F9). *Lean*: S2 as a stand-in, accepted by every Dub this wave; and a line in the core saying a cMIP in parameters is not a task but 5.2.1 reaches it.
2. Which answer words a K1 cMIP gives for its parts for machines (WS-F7), and Money's four words against draft 26's (PR-F3). *Lean*: valid, not valid, unchecked, naming the cMIP; "pending" in the ground.
3. Where "the payment matches the Terms" is made, once (WS-F5). *Lean*: by the words' cMIP, read by the spot; the client's A6 match labelled the client's.
4. Whether the ending of a party agreement reaches a payment under Terms that name it (WS-F2 (d), v38 3.9aj). *Lean*: no, by the unknown party's protection; v38's step rewritten for v39.
5. v38's steps on tags, versions and a tip "with no tag" (2.4k, 3.9o, 3.9t, 3.9z), for v39 (WS-F2). *Lean*: rewritten on Terms with an `amount`, each tag case dropped or moved to a Money step.

**For Nobody, allegedly, one question** (in plain words): today, under the new Agreements, the only way an agreement can say "pay me by this rule book" is inside the cMIP that reads its words. So the words' cMIP ends up deciding who is paid, how, and what is owed back. Should paying under an agreement have its own place, separate from the words? (His words in "Terms carry the price, in Money's terms", 29 November, 09:59–10:01, `docs/decisions.md`: "Of course the agreement act that needs money, will point to money sockets and use money terms".) *DubPay's lean*: yes, its own place, given by Money's redraft, so that money code always shows apart from the words.
