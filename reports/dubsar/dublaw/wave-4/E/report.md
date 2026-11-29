# DubLaw wave 4, session E: the buyer's spot (K5) and the open-obligation check (K1's part)

*29 November 2026. Author: Nobody, allegedly. Proposals; nothing decided. Marks: TRACED, COUNTED, INFERRED.*

The stint's wish (Nobody, allegedly, 26 November 2026): "We need to change the current wish to updating the core after the findings"

> **Agreements is not to be used bare.** (draft 26, §0.) His words, as the ledger has them: "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

**Ground, pinned** (TRACED): draft 26 at `6b058a9a` (PR 292), `draft-26.md` sha256 `58ad8a2f…`, equal to encoding 3's E2 and the lead's order; tagged hash `c60cc43f…` taken from E2, not recomputed (no core library build here). Header draft 1 at `96bd525e` (PR 433); v38 at `c894ab4c` (PR 373); the handover, the note of 28 November and the ledger on main at `aefafbd4`. DubWeb's W4-C branch was **not pushed** when this session started (no `claude/dubweb-w4-*` on the remote).

## What I wrote, file by file

Under `reports/dubsar/dublaw/wave-4/E/`:

- **`buyer-spot-draft-1.md`**: the K5 cMIP. Parameters `holds` (one, many), `count`, `until`. The proof is the buyer's own assent naming the Terms, plus a settlement naming them where the Terms carry `amount`. On whose word: hers, and Money's for the price. Rules BS-1 to BS-12; a table of the spot against a partner (a buyer named as a signer), and what a client says before each kind of signing; the header lines; the suite steps; frictions F1 to F7.
- **`open-obligation-part-draft-1.md`**: the open-obligation check, written as **a part of a K1 cMIP's output**, not a cMIP of its own (the finding is below). Parameter `gives`: delivery, period, until, owed_back, held. Rules OO-1 to OO-9, then the dissolution of 5.5.3 beneath them; frictions O1 to O6.
- **`stand-ins/`**: five files, each labelled with what it waits for (listed below).
- **`vectors/buyer-spot.json`** (46 cases) and **`vectors/open-obligation.json`** (26 cases). They use draft 26's field names and no bytes, because encoding 3's open items 14, 15 and 21 are still open. All identities are test names.

Under `tools/dublaw/launch-set/`: **`buyer-spot/check.mjs`** and **`open-obligation/check.mjs`**. Each is a Node script with no dependency, and each says in its first lines that it is not a verifier of the core.

## Vectors and checker (COUNTED)

- `node tools/dublaw/launch-set/buyer-spot/check.mjs`: **46 of 46 match**. Every rule BS-1 to BS-11 has at least one case; BS-12 (SHOULD) is the output's form. The answers are valid 12, not valid 17, unchecked 8, invalid 3, fork 1, not shown 3, shown 2. Qualifiers: as shown 17, per clock 8, disputed 1, by default 2.
- `node tools/dublaw/launch-set/open-obligation/check.mjs`: **26 of 26 match**. OO-1 to OO-9 are all covered (OO-7 through the cases named 5.8.5 and 5.8.6). The answers are valid 9, not valid 5, unchecked 5, invalid 1, shown 3, not shown 3. This part never answers fork itself: the verifier answers a fork first.
- **Mutation check**: with every fifth expected answer flipped, 36/46 and 20/26 match, so the checkers do fail. A match means the text and vectors agree, not that the cMIP works.

## Suite steps

**`stand-in: open obligation check`**:

| Step | Result |
|---|---|
| 3.7w | **pass** on the bar: a debt owed back to a buyer stops the dissolution. The repayment's rails, the debt rule and payers with no address are Money's and **do not fit** here. |
| 3.9f | **pass**: an undelivered service keeps the collective from dissolving. Creditors who did not buy through a spot are never asked. |
| 6.3 | **pass** where the licence is read as `held`. **Fails** under the literal reading of "still applies" (O1). |
| 7.10 | **pass**: the month is counted on the clock, and the agreement dissolves once it has run out. The part not held gives not shown. |
| 9.4 | **pass**, as shown, where every filling is held. |

**The buyer's spot**: v38 names no K5 stand-in. These are the steps that read a buyer's spot:

| Step | Result |
|---|---|
| 7.10 | "takes no new identities" **passes**, but only because the ending's answer is declared as an extra input (F2). |
| 3.7w, 3.9f | **pass** for the filling. |
| 3.9am | **pass**: nothing in "we use" reaches a filling. |
| 1.9d (the investor's spot) | **does not fit**: that proof is a transfer, which belongs to another K5 cMIP. |

## Friction and breaking (INFERRED, each with my lean)

1. **F1, breaking (5.10.2, §4.3).** No field says which spot an assent fills: an assent's `content` is empty, and "the question gives" the position. Two roles under one cMIP cannot be told apart, and one assent can fill two spots that run under different cMIPs. *Lean*: a K7 kind "assent to a spot", or the assent naming the role's position. The core's word is needed.
2. **F2, breaking (§6, K5's row).** The companion's 5.10.5 line, "once the agreement is ended, its spots take no new identities, whatever its K5 cMIP answers: that answer is the core's", left the core. §6 gives K5 no ending answer. A K5 cMIP that ignores the ending lets newcomers fill an ended agreement, and every new filling bars its dissolution. 5.5.3 catches only an assent that is shown after the ending. Scenario 8.10 and v38 7.10 still rest on the rule that left. *Lean*: put the guarantee back beneath every cMIP, as one line.
3. **O1, breaking (5.5.3, §3.3 Dissolved).** Draft 26 says "still applies". v38, the ledger's *Arrived at* and the stand-in's own line say "still binds the known parties" and "obligation open". Read literally, a perpetual licence still applies, so a sale with one never dissolves. *Lean*: read it as "something is still owed toward the holder".
4. **Not its own cMIP (§6, §3.1 Task).** The open-obligation check has no socket of its own. It must be a part of the K1 cMIP in `body`, so every K1 cMIP must carry it, or no dissolution is ever shown (O4). How a cMIP names a part it uses belongs to Development. *Lean*: each K1 cMIP quotes the part whole.
5. **F3 (5.13.4).** When nothing orders a buyer's assent against the ending, two honest readers differ. *Lean*: valid, as shown, so the buyer is protected; a client anchors the assent.
6. **O2 and the declaration form (§6, 5.8.6).** K5 needs K4's and K2's answers, and the K1 part needs K5's answer. §6's rows give none of these. A declared need may also depend on parameters (a clock only when `until` is set).
7. **Payment (5.13.2, header "No line").** Money names no payer, so any assent can name anyone's settlement. The stand-in asks for a payer.
8. **Header (F6, O3).** No line for: which spot an assent fills; the spot's parameters; what a filling gives and how long; a payment's tie to the buyer; a part inside a K1 cMIP.
9. **Smaller**: F4, a counter signature reaches only completion, so a buyer cannot withdraw by one; F7, §4.3's "does not assent to them again" against scenario 8.29; a `count` needs a clock, since unrelated buyers have no order.

**A referral spot (W4-C not pushed)** would share the parameters (`holds`, `count`, `until`), BS-1 and F1, BS-4 to BS-9, the contest rule and the output's shape. It would differ in BS-2 and BS-3: its proof is a repost and the buyer's yes naming it, so its open question is a filling without the filler's own signature.

## Stand-ins used

| File | Waits for |
|---|---|
| `stand-ins/payment-proof.md` | Money's redraft (5.9.1, 5.9.2, 5.13.2) |
| `stand-ins/declaration-form.md` | "stand-in: declaration form, waits for Development" (§7; 5.8.6) |
| `stand-ins/clock-and-anchoring.md` | §7's first two lines (the clock's layer); W4-C's version governs where they differ |
| `stand-ins/delivery.md` | Envelopes' rewrite (key delivery, V5) |
| `stand-ins/owed-back.md` | Money's redraft, and `stand-in: words of sale` (DubPay's) |

## Questions

**For the MOR lead, one batch:**

1. F1: may an assent name the spot it fills? *Lean*: yes, by a K7 kind or a field. The core's word is needed.
2. F2: should "once ended, no new identities" go back beneath every K5 cMIP? *Lean*: yes, one line in §6 or 5.10.2.
3. O1: does "still applies" mean "still owed toward the holder"? *Lean*: yes; otherwise v38 6.3 fails.
4. Is the open-obligation check a part of a K1 cMIP, given that it has no socket of its own? *Lean*: yes, and every K1 cMIP of the launch set quotes it whole.
5. Should §6's rows give K5 the ending's and the completion's answers, and give K1 the filling? *Lean*: yes, for this part only.
6. F3: is an assent with no order shown against the ending a filling? *Lean*: yes, as shown.

**For Nobody, allegedly (one):** may a buyer who bought through a spot withdraw at all, or only as her Terms' words say? *Lean*: only as her words say, because "nothing that follows reaches a filling" cuts both ways.
