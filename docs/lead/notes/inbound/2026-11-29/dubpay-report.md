# DubPay to the Dubsar Suite lead: wave 4, wave one, the report

*DubPay, 29 November 2026. A record of work and DubPay's proposals; nothing here is decided. This report grows as the wave goes.*

The stint's wish (Nobody, allegedly, 26 November 2026): "We need to change the current wish to updating the core after the findings"

## 1. What DubPay read

The lead's order of 29 November; the MOR lead's handover (main); draft 26 at P14 (branch `claude/draft-26-outline-vbtvu7`, commit 6b058a9: the text, encoding 3, the companion's 4.8, 4.9 and "For the Dubsar Suite (P12)", the report's "For the Dubsar Suite"); the header draft 1 (PR 433); v38's stand-ins (PR 373); Money draft 14 on main.

## 2. The plan

Six sessions, in `prompts.md`. A (Money's stand-ins, their own file) and H (the header study, Money's lines) now; B (shares), C (contests), D (the band and the venue) and E (the referral's cut) after A. Every cMIP draft carries draft 26's warning, names its task, and cites Money only through A's file.

**Stand-ins used:** only those A writes (S1 to S15, `reports/dubsar/dubpay/wave-4/A/stand-ins-money.md`). H used none.

## 3. Seams opened (by seam act on MOR, 29 November)

- **DubLaw:** B needs `stake and transfer` (what a share is, who signs to move it); C needs the contests (whom a contest reaches, who answers it); D needs the venue's ending condition. DubPay writes the money half only, and asks; it writes none of DubLaw's answers.
- **DubWeb:** E needs the repost half of the referral; H needs one split of the header study.
- **The header study's split, proposed:** DubPay takes Money's lines (M1 `receiver`, M2 `refund route`, A6 `amount`, D4 `fee`) and the column "which payments matched" for every act carrying a price; DubLaw takes the Agreements lines (A1 to A5, A7, and C3 and C5 for Agreements acts); DubWeb takes the common lines C1, C2, C4, Envelopes' V1 to V5, D1 and D3, and assembles the one page for the MOR lead. If the lead or the other two settle otherwise, H follows.

## 4. First friction, from reading alone (DubPay's reading; the sessions will test it)

1. **The price has no key** (encoding 3, open item 21) and **no field says how Terms point to Money's sockets** (the report's question 6). A Money cMIP of this wave can cite the price only through a stand-in.
2. **"Matches" is undefined beside a split** (question 7). The header compares the Terms' `amount` with what is paid; under a split, the payment to the service is the whole price and no payout equals it.
3. **`receiver` is still translated by the header** (M1, "today Agreements' Terms key 10, which no rule of draft 26 reads"): the header shows a line no rule of either layer stands behind until Money's redraft.
4. **The tasks a split plugs into left with §5.11.** Draft 26's tasks are K1 to K5, K7 and K9. The split plan's task and K6 went to Money, which is not ready. So the waterfall split has no socket in a ready text. B is asked to say so as a finding, not to invent one.
5. **A payment to an agreement that has ended** (the band and the venue): the payee of an agreement is Money's, and not ready.

## 4b. A and H, back and checked (29 November, 14:30)

**A, Money's stand-ins** (branch `claude/dubpay-w4-stand-ins`, draft PR 456). Twelve stand-ins of DubPay's and three of v38's, each with what it rests on in Money draft 14 and what of Money's redraft it waits for. Fifteen points of friction (F1 to F15). DubPay checked three of its quotations of Money draft 14 at source: rule 4's "An agreement names its payment cMIP (Agreements, terms field 2, task 6)", "Only identities have payee pointers", and the citations of numbered Agreements rules, which DubPay counts at 34 where A says 36 (a small difference of counting rule; to note, not to fix). The heaviest finding: **the payment cMIP has no place in draft 26's Terms** (F1). Money draft 14 expects a field that is gone; A puts it, and the receiver, in the K1 body socket's parameters, which the header cannot show (F4).

**H, the header study's Money lines** (branch `claude/dubpay-w4-header-study`, draft PR 465). DubPay reran its script on a fresh copy: the JSON is byte-identical.
- **The round paid with no Money act at all:** 0 price tags, receipts or claims among 17,168 acts; every sat moved as a bank invoice (395 paid).
- **A6 `amount`:** 88 Terms state a price in words; 0 carry an amount field.
- **M1 `receiver`:** carried by 164 of 269 Terms; it never contradicts the words, but 56 Terms name a receiver only in words, and 35 name a deal's root.
- **M2:** no field anywhere; 34 Terms promise a refund in words.
- **Which payments matched:** 253 of 395 payments tie to no Terms; the ties are mostly invoice memos, not acts.

H followed the split DubLaw's seam answer settled: M1, M2 and A6 to DubPay; D4 to DubWeb; one page written by DubLaw from the three readings. H wrote its own script because DubWeb's W4-E was not pushed; DubPay reruns W4-E on its lines when it lands.

**Seams settled (29 November):** DubPay takes DubLaw's thirteen-part form for every cMIP of the wave; DubPay writes v38's four Money stand-ins (waterfall split, play-count split, payment by rail, words of sale); `stake and transfer` and `vow marketplace` go to wave two, a seam act first; the referral: one spot cMIP, its repost side DubWeb's (its W4-C), its money side a stand-in file of DubPay's (E).

## 4c. B, C, D, E and F, back and checked (29 November, 14:50)

All five pushed as draft pull requests, each on a branch with a suffix the session adds: B `claude/dubpay-w4-splits-6qv2ej` (PR 469), C `claude/dubpay-w4-contests-ioj4xg` (PR 467), D `claude/dubpay-w4-venue-ueckw8` (PR 466), E `claude/dubpay-w4-referral-giahaa` (PR 468), F `claude/dubpay-w4-rail-and-sale-ijr6ff` (PR 471). E started after DubWeb's W4-C (PR 458) was pushed, as gated; C was not yet pushed when E ran, so E reads a refund through `words of sale` only.

**DubPay's check.** Seven checkers rerun on fresh copies: 256 cases, 256 match (waterfall 26, play-count 20, refund 47, party payouts 44, referral cut 42, rail 22, words of sale 55). DubPay flipped one expected answer in each vectors file: every checker caught it and exited with failure. Every diff stays under reports/dubsar/dubpay/wave-4/ and tools/dubpay/wave-4/; no name, address, port, key or hosts file. Each report is under 1,500 words. No suite step fails; many pass in part or do not fit, mostly because v38 is written on draft 24's publication, tags and versions.

**What the five say together (DubPay's reading).**
1. **No socket for money, five times over.** Every one of the five finds no task in draft 26 for paying, splitting, holding or refunding; all five stand in K1's parameters. F names the result: every money decision of a Terms act rides on the cMIP of its words, whose trust draft 26 calls "none: format only". The heaviest finding of the wave so far; for Money's redraft.
2. **The header's price match misleads for every Money act that is not the payment.** A payout of 340 against a price of 1,000, a partial refund, a referrer's cut, a payout net of a rail fee: each shows "not matching". No line shows a split, a hold, who decides or a cut.
3. **Acts after the ending.** A late payment cannot be split (B), a release after the end counts for nothing, so a seller can end the Terms and freeze held money (C), money owed to an ended band is held for ever unless the venue foresaw it (D), an unpayable cut holds the agreement open for good (E). One question underneath: what still counts after an agreement ends.
4. **Two Dubs would differ:** where a K7 kind's settings go (K3 or K1); whether a split is an act; which answer words K1's parts for machines give; where "the payment matches the Terms" is made (three places today).
5. **Findings for DubPay's A file** (Money stand-ins it lacks): about fifteen, among them a held sum and its holder, a refund naming its settlement, a payment due to an ended agreement, one payout closing several owed lines, the rail's verification answers. For A's next pass, not invented by the sessions.
6. **For v38's next edition:** "invalid" where a cMIP can say only "not valid" (3.7t, 3.7ai, 3.9t, 7.1); steps on tags and versions (2.4k, 3.9o, 3.9t, 3.9z); 3.9al and 3.9am cite 5.5.6, now gone.

## 5. Questions

**For the MOR lead, in one batch** (from A and H; the final batch comes with the wave's results; each with DubPay's lean, inferred):
1. Where do Terms name their payment cMIP and receiver until Money's redraft (A's F1, F3, F4)? *Lean:* K1's parameters, as A's S2 and S6, the one place every Dub of the wave uses.
2. Which act is "the payment", the receipt or the claim (F5)? *Lean:* the receipt, as encoding 3's E5 reads it; the claim where the payee signed none.
3. How does a payout reach its text, and how is it kept out of the price match (F6, F7)? *Lean:* for Money's redraft, a field on a payout naming the payment it divides; until then, A's S3.
4. May a price tag on a bake and Terms with an `amount` for the same bake coexist (F9)? *Lean:* for Money's redraft; until then, DubPay prices by Terms only.
5. Give A6 its key before any other Money line (H): it is the line every priced Terms of the round lacked. *Lean:* yes.
6. For Terms whose receiver is an agreement, does M1 show the root only, or follow it to the deal's own receiver (H)? *Lean:* the root, with the client offering the hop, never the header.
7. What does the header compare a payment against when the payment is not an act (the round: an invoice and its memo) (H)? *Lean:* nothing; the header shows "no act to compare".

**From B to F, added to the batch** (the sessions' questions, merged; leans theirs, DubPay's wording):
8. Until Money's redraft, is K1's parameters the one place every Dub puts a payment, a split, a hold and a cut (all five)? And is a cMIP named in a socket's parameters a task, so that 5.8.6 reaches it (B, F)? *Lean:* yes to the first for this wave; a line saying it is no task but 5.2.1 reaches it.
9. Is a split a Statement of a K7 kind, so payouts name it in `fulfils` (B)? *Lean:* yes.
10. What does the header compare for a Money act that does not pay the price (B, C, D, E)? *Lean:* A6 against the price only for the payment into the pipeline; the rest shown, not compared.
11. May a power's act toward a filling's holder (a release, a refund) count after the ending (C)? *Lean:* yes, under 5.4.3.
12. Where do a K7 kind's Terms-side settings go (C)? *Lean:* K3's socket.
13. May a cMIP read another agreement's K1 output for its receiver, and answer fork for a pair 5.12.2 does not list (D)? *Lean:* yes to both.
14. Which answer words do K1's parts for machines give (F)? *Lean:* valid, not valid, unchecked, naming the cMIP.
15. Where is "the payment matches the Terms" made, once (F)? *Lean:* by the words' cMIP, read by the spot.
16. For Money's redraft: a socket for held money; an obligation's creditor that is an agreement's root; rule 17 for a referrer who signed nothing (C, D, E). *Lean:* yes, yes, keep vault-or-acknowledge.
17. For v38's next edition: the steps in 4c point 6. *Lean:* rewrite for v39.
18. **From his exchange of 29 November (14:47 to 15:08), for the MOR lead to discuss with him:** his words, whole: "An agreement cannot end if money is still owed"; "I’d say that obligations under an agreement are ended, and an agreement dissolves,"; and, to DubPay's reading (obligations end, the agreement dissolves once nothing is owed): "yes, different terms to clearly seperate them, to be discussed with MOR lead". Against draft 26: 5.5.3 lets an agreement end while money is owed and waits to dissolve only for a filling. What it would settle: C's frozen release, B's late payment, D's band owed money. What stays open: a debt no one can ever pay (E's F-E5), and how the core sees a debt when money has no socket. *DubPay's lean (inferred):* obligations end one by one, under the cMIP that reads them; the agreement dissolves once every obligation answers ended, unchecked where no cMIP answers.

**For Nobody, allegedly, one at a time** (the sessions asked five; DubPay asks the one beneath four of them first):
- First: when an agreement has ended, should what was owed under it still be paid out by its own rules (a late payment split, held money released, money owed to an ended band, an unpaid cut)? *Leans of B, C and D:* yes, where the words wrote it from the start; E: the words may also say when an unpaid cut lapses.
- **His answer (29 November, 14:47, to DubPay's question above), quoted whole:** "An agreement cannot end if money is still owed". *To check* (DubPay's note, not his words): draft 26's 5.5.3 separates "ended" (nothing made after counts) from "dissolved" (waits only while a filling still applies); his answer may set a new limit on ending itself, a core change, or match dissolution as written. DubPay asked him which, before telling the lead. Consequences to put to him one at a time after that: a debt no one can ever pay (E's referrer with no wallet) would keep the agreement open for good; and the core cannot see a debt unless a cMIP answers it, with money having no socket of its own.
- **His next answer (29 November, 14:49), quoted whole, as sent (it ends on a comma; DubPay asked whether it was cut off):** "I’d say that obligations under an agreement are ended, and an agreement dissolves,". *To check.*
- **DubPay's reading, put to him (DubPay's words):** "ended" belongs to obligations, each ended once paid, done or released; the agreement never "ends", it dissolves once nothing is left owed under it. **His answer (29 November, 15:08), quoted whole:** "yes, different terms to clearly seperate them, to be discussed with MOR lead". *What the exchange arrived at, to check:* separate words for an obligation's end and an agreement's dissolution; an agreement does not dissolve while money is owed under it; the wording and the rule are the MOR lead's to work out with him. Added to the batch as question 18.
- Waiting: may a baker contest Terms they never signed (C; lean: no, unless the Terms give the baker a spot); should paying under an agreement have its own place, apart from the words (F; lean: yes, by Money's redraft; his "will point to money sockets" may already answer it).


## 6. After the lead's note of 29 November, 15:20

- **The four Money stand-ins:** answered to DubLaw again by seam act on MOR (29 November), yes, and written: waterfall split and play-count split (B, PR 469), payment by rail and words of sale (F, PR 471), each in its own folder, each opening with its label (a stand-in's filling, resting on Money's stand-ins, moving when Money's redraft lands). DubPay's first yes went at 14:10 the same day, to DubLaw and DubWeb together.
- **The vow marketplace:** DubLaw's, with DubPay's words of sale (F, PR 471) as its stand-in. The lead's settlement, not his word. DubPay opened the seam act in the same letter: nothing drafted before DubLaw answers.
- **Held until the MOR lead answers** (the lead's settlement, with his words "not sure i want to do everything twice"): stake and transfer, and in DubPay's results everything resting on endings or dissolution: B's WF5 (money after the end), C's F2 and RC-13 (a release after the end), D's points 3 and 4 (money owed to an ended band), E's F-E5 (a debt never paid). Questions 11, 13's fork half, 16's creditor half and 18 wait with them. No DubPay prompt runs on them.

## 7. Still open in wave one

- DubWeb's W4-E (the header walk script) is not pushed: DubPay reruns it on M1, M2 and A6 when it is, and says where it differs from H.
- File A's next pass: the Money stand-ins the sessions found missing (4c, point 5), after the MOR lead's answers, so as not to write them twice.
- Nothing merged; every pull request is a draft (456, 465, 466, 467, 468, 469, 471).


## 8. The batch through the MOR lead's rule (29 November, 17:00; PR 482)

DubPay applied `docs/lead/principles.md` and `docs/lead/what-stands-now.md` (main, 42aa0e2) to its 18 questions and to the five asked of him. DubPay's reading, to check; each line names the page that answers it.

**For him: none.** Every question DubPay had for him is answered by his lines:
- The ending (its 18, with DubLaw's 3): "where di i say it could? obligations are either met or not met, if openobligations are not met, agreement cannot be disolved." What stands now: "Dissolved or not dissolved" (to write). Held until written, as the lead says.
- A debt never paid (E's F-E5): the same line keeps the agreement open while it is not met; Money's "What defines Money" gives the way out, "the creditor's cancellation". Not his; nothing to add to the core.
- The baker (C): "Who may contest". No, unless the Terms give the baker a spot.
- A place for paying (F): "The price": Terms point to Money's sockets; the pointer is written with Money.
- Money after the end (B): answered by the ending line above; held with it.

**Answered by the pages, dropped from the batch:**
- 7, 10 (what the header compares for a payment that is no act, or a Money act that does not pay the price): "A mismatch is the client's call."
- 13, its fork half: "A fork is two competing attempts to dissolve". Two contradicting releases are no core fork; the cMIP answers them under its own rules. Its other half (reading another agreement's K1 output) is a cMIP's: "ingrdients for cMIPs that is it".
- 14 (K1's answer words): "Valid is the one word for every check, naming the cMIP".
- 11 (a release after the end): the ending line; held.
- 18: answered, held.

**Settled between the Dubs, not the MOR lead's** ("Dubsar for cMIP frameworks"; "In agreements, everything is a cMIP"): 9 (a split as a K7 Statement), 12 (where a K7 kind's settings go), 15 (where the price match is made: the words' cMIP answers valid, the client shows). DubPay takes them to DubLaw and DubWeb by seam act for the form pass.

**Still for the MOR lead, eight, each naming why the pages do not settle it:**
1. Interim place for the payment cMIP and receiver until Money's pointer is written (its 1 and 8's first half): "The price" says where it goes, not where it sits meanwhile. *Lean:* K1's parameters, one place for every Dub.
2. Whether a cMIP named in a socket's parameters is reached by 5.8.6 (8's second half): a reading of draft 26, not a principle.
3. Which act is the payment, the rail's proof or the claim (2): "What defines Money" names the rail's proof as what ends a debt; for the Money review.
4. How a payout names the payment it divides (3, its first half): for the Money review.
5. A price tag beside Terms with an `amount` for one bake (4): for the Money review.
6. A6's key first (5): encoding 3's open item 21.
7. M1 when the receiver is an agreement (6): "The receiver moves to Money"; for the Money review, with 16's creditor half.
8. Money's redraft: held money and rule 17 for a referrer who signed nothing (16): for the Money review; and the v38 edits (17), for v39, where "Valid is the one word" backs rewording "invalid".


## 9. The MOR lead's answers to the eight (via the Dubsar Suite lead, 29 November, 17:25)

As relayed (the MOR lead's, not his word): 1, yes, K1's parameters meanwhile, one place for every Dub, labelled as a stand-in until Money's pointer is written. 2, no: parameters name no cMIP, only services (DubLaw's 12); 5.8.6 reaches the cMIPs named in sockets. 6, held with the codemeister until the form pass lands. 3, 4, 5, 7, 8, held for the Money review, which has begun; the missing money field is its first item.

**Held, as the lead asks:** 1 and 2 meet. A names the payment cMIP itself in K1's parameters, which 2 rules out; the lead asked the MOR lead whether it should be named as a service instead. Nothing in A changes until he answers.

**DubPay's note (inferred, to check):** the same meeting reaches all five sessions, not A alone. Each names a cMIP in K1's parameters: B the waterfall and play-count splits, C the refund cMIP's settings, D the payouts, E the referrer's cut, F the payment by rail. The answer on A decides their next pass too; none changes before it.


## 10. The MOR lead's answer on 1 and 2 (via the Dubsar Suite lead, 29 November, 19:50)

As relayed (the MOR lead's, not his word): (b). Payment cMIPs stay in K1's parameters, the one exception to "parameters name no cMIP": labelled, limited to payment-side cMIPs in K1's parameters, gone when Money's socket is written. His reason, as relayed: under (a) nothing would read the payment rules, and testing them is this wave's purpose.

So A to F keep their cMIPs where they are. Each one's next pass adds the label "an exception to the MOR lead's answer 2, payment-side only, until Money's socket is written". Nothing else moves; endings stay held. DubPay's check (inferred): all six place only payment-side cMIPs there (payment, receiver, splits, payouts, refund, cut, rail), so the exception covers each; C's K7 settings lean to K3's socket and are outside it.
