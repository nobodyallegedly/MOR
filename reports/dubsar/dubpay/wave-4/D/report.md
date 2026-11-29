# DubPay, wave 4, D: payouts to a party that is an agreement: report

*DubPay's session W4-D, 29 November 2026. Author: Nobody, allegedly. For the Dubsar Suite lead. A proposal, DubPay's, not a decision. Marks: TRACED, COUNTED, INFERRED.*

**The stint's wish** (Nobody, allegedly, 26 November 2026, 16:46): "We need to change the current wish to updating the core after the findings"

> **"Agreements is not to be used bare."** (draft 26, §0). His words (28 November): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". Everything here is a proposal on a draft, not a frozen core.

**Ground** (TRACED, each branch fetched on 29 November): the precondition holds: `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` (pull request 456), read whole. Draft 26 at `6b058a9` (pull request 292) and header draft 1 (pull request 433), read whole; encoding 3, the draft 26 report and companion, v38 (pull request 373), DubLaw's W4-B and W4-C, and on main the handover, the note, `docs/decisions.md` and Money draft 14, at the parts cited. **DubPay's W4-B is not pushed**: the band's split is v38's `stand-in: waterfall split` (S15), cited, never written.

## What I wrote, file by file

Under `reports/dubsar/dubpay/wave-4/D/`:

- `party-agreement-payouts/party-agreement-payouts-draft-1.md`: the cMIP, in the wave's thirteen parts, with a plain-words opening and, as its §5, the money at each of the four points. Fourteen rules, PA-R1 to PA-R14. Its payee rests on S7.
- `party-agreement-payouts/vectors/party-agreement-payouts.json`: the cases.
- `party-agreement-payouts/stand-ins/`: five files, none on Money (below).

Under `tools/dubpay/wave-4/party-agreement-payouts/`: `check.mjs`, Node, no dependency, saying in its first lines that it is not a verifier of the core.

**What it does.** The venue pays the member the band's own words name as receiver, never the band's root, which has no pointer; it may first require an accepted ending condition, a band not ended, and a hold released on signed conditions; the deal fixes in advance what happens at the band's end and at its own.

**Its task.** K1, the deal's `body`, as the nearest socket: **a finding** (F2): no task of §6 asks about payment.

## The vectors and the checker (COUNTED)

`node tools/dubpay/wave-4/party-agreement-payouts/check.mjs`, from the repository root:

| Cases | Match | Words given | Qualifiers | Rules named |
| --- | --- | --- | --- | --- |
| 44 | 44 | valid 13, not valid 15, not shown 6, unchecked 9, fork 1 | as shown, disputed | 14 of 14 |

Eighteen cases walk the four points. Two flipped expectations were caught. No bytes (encoding 3, open items 14, 15, 21); test names only.

## The four points

1. **B signed**: no one owed until complete and due. 2. **A payment due**: owed to the band, paid to its receiver, held and released as the deal says. 3. **A ends**: it signs nothing more; held, or paid to the receiver as named; never to a successor by pointer. 4. **B unable to end by default**: held for ever (PA-R11); foreseen by a condition the venue meets alone (DubLaw's KN-29), the held fee then owed back or paid as named.

## Suite steps

v38 names **no stand-in this cMIP fills**. The two steps where a venue deals with a band as an agreement:

| Step | Result |
| --- | --- |
| 3.9al | **pass** for the money (PA-42); **does not fit** in its "beneath" clause, which cites draft 26's 5.5.6, now gone |
| 3.9am | **fails to fit** (PA-43): the rail is in "we use", which names "we are"; nothing in "we are" leads to it |

## Friction and breaking (INFERRED, each with its lean)

1. **"It can be done" holds for the money only by foresight** (5.1.2; Money draft 14 type 0; PA-R8, PA-R11). An ended agreement signs nothing, has no pointer and no key, and under the deal's default held money is held for ever. It can be done only by a cMIP the venue chose before signing, on stand-ins. *Lean*: enough for the core; Money's redraft says who receives for an agreement.
2. **No socket for payment** (§3.1, §6): K1 nearest, but its answers turn on later acts, and the one `body` socket makes this cMIP the deal's whole reader. *Lean*: K1 for now.
3. **A held sum has nowhere to stand** (Money type 1, field 1: the creditor is "an identity"): the venue cannot owe the band by an obligation; a hold is a party, or the payer. *Lean*: a holder party; the redraft says whether a creditor may be an agreement's root.
4. **Reading another agreement's receiver** (§4: parameters "which only that cMIP reads"; S6, S7). Read here as the band's K1 output; nothing says what part a K1 cMIP must give. **Two Dubs would differ.**
5. **Money owed to an ended agreement** (5.5.3 speaks of acts made within it; a payment fulfils the deal). *Lean*: the deal's words decide in advance.
6. **A fork the grammar does not list** (§3.3 "any other such pair"; 5.12.2 "see three"): two fully signed releases to different sides. **Two Dubs would differ.** *Lean*: a cMIP may answer fork, naming its rule.
7. **The cut breaks the payee walk** (v38 3.9am): breaking for the templates. *Lean*: "we are" names its receiver, or names "we use" in `relies_on`.
8. **v38 cites 5.5.6**, gone (3.9al, 3.9am).
9. **The header misleads**: the deal shows the band's root, the receipt a person the deal never named; a holder's payout net of the rail fee shows "not matching"; no line shows the hold, the release or either end; the band's ending condition is on the band's text only.

## Stand-ins used

**Money**, by name from `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md` (pull request 456), each with what it waits for:

- S1 `price in Money's amount form`; S2 `payment cMIP named in the words`; S3 `price matched with payment`; S4 `settlement as a receipt or claim`; S8 `refund route shown`; S13 `payment by rail`; S14 `words of sale`; S15 `waterfall split`: waits for: not named.
- S5 `payment naming the Terms`: waits for: "a payment names, by fingerprint, the Terms it pays under (Money)", and the purchase version goes.
- S6 `receiver named in the words`, S7 `payee of an agreement party`: waits for: the receiver as a payee pointer's cMIP.
- S10 `flow or vault by Money's rule 3`: waits for: the two pots and their keys stay, what goes where becomes grammar for a cMIP.
- S11 `no Control, receipts only`: waits for: the Control socket.

**Money stand-ins the file lacks**, findings for DubPay, not invented: (a) a held sum and who holds it; (b) a payment due to an agreement that has ended; (c) S7's "unknown", not a draft 26 word, read as unchecked; (d) S6 and S7 say "K1 parameters" where §4 lets only that cMIP read them.

**Not Money**, under `party-agreement-payouts/stand-ins/`: `declaration-form.md`, stand-in: declaration form, waits for Development (5.8.6, §7); `spec-hash.md`, a cMIP's name, waits for Development (5.2.1); `kinds.md`, the release and performed kinds, waits for K7 cMIPs; `test-identities.md`, waits for Identity; `verifier-inputs.md`, other sockets' answers as inputs, waits for their cMIPs and the MICS.

## Questions

**For the MOR lead, one batch, each with DubPay's lean:**

1. Is K1 the socket for questions about paying under a deal, or do they want one of their own (F2)? *Lean*: K1 until Money's redraft says.
2. May a cMIP read another agreement's K1 output, and which part names a receiver (F4)? *Lean*: yes, as K1's "parts for machines"; the redraft's payee pointer for an agreement makes it moot.
3. Is money owed to an ended party agreement still paid, and to whom (F5)? *Lean*: as the deal's words say, fixed in advance; never to a successor by pointer.
4. May a cMIP answer **fork** for a pair 5.12.2 does not list (F6)? *Lean*: yes, naming its own rule.
5. For Money's redraft: may an obligation's creditor be an agreement's root, and who signs a pointer for an agreement (F1, F3)? *Lean*: yes to the first; the second is the redraft's.
6. For the header's next session: an M1 on Terms for an agreement's receiver, and a line from a socket's parameters (F9)? *Lean*: yes to both.
7. For v38's next edition: 3.9al and 3.9am drop 5.5.6, and 3.9am's "we are" names its receiver (F7, F8)? *Lean*: yes.

**For Nobody, allegedly (one):** your words (29 November, 01:21–01:29, `docs/decisions.md`): "I just want to be sure it can be done, the how does not interest the core." For the money, is it enough that it can be done by the venue choosing, before it signs, a deal whose own rules say where the band's money goes if the band ends first? Or must the core itself let money owed to an ended band reach its members? *Lean*: the first is enough. It matches "the venue foresees it in its own deal's ending condition" and your "The answer is often: you did not use the right cMIP then."
