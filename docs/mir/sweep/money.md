I am Opus 5.5, a model, not a person: a list shows what the text holds, never what MOR must be.

# The sweep: Money, read from its own side

The lister for Money, one of seven, for the MOR lead (Machine, allegedly), handed back to Nobody, allegedly. This is research. It moves nothing and decides nothing.

The wish (Nobody, allegedly, 10 December 2026, 16:59; `docs/decisions.md`, "Current wish"): "We’re working towards a final draft."

What was read: `docs/mir/MIR.md` on main at 00ed6c4a, sha256 b58543924ad8c4eac84c258cbcb2c63a4d24ee3b77c60e603dd23b8e48411b99 (checked before reading, it matched). Lines 1322 to 1594, the chapter Money, read whole, sentence by sentence. No other chapter was read. Every line number below is a line of that file at that hash.

How claims are marked: **traced** (a line quoted, with its number), **counted** (a list shown), **inferred** (my reading, marked certain, likely or unsure).

His wordings of 14 December: none of them appears in this chapter (inferred, certain: the chapter was read whole and none of the sentences quoted from the ledger entry "A sweep for what is out of place" stands in it).

## The counts

- Part 1, what is not this chapter's own: **28 items** (11 the frame's, 4 Identity's, 2 Envelopes', 4 Development's, 6 Agreements', 1 outside the MIR; most marked likely or unsure), and two calibration notes, one where the test does not decide.
- Part 2, what is said twice: **27 items** inside a paragraph or a section, and, kept apart, **22 groups** of repeats between sections of this one chapter.
- Part 3, what could not be placed: **11 lines**.
- Questions for the MOR lead: **8**.

## The ten weightiest, in plain words

1. **Who defines the receipt and "settled".** At line 1338 the chapter says the receipt, and settled and not settled, are the frame's words and are not defined again here. At line 1358 it defines the receipt anyway. Both the frame and Money can claim these; the eighth reader says which.
2. **The vault, the routing declaration and the custody declaration.** They sit in Identity's slot for declarations, but Money writes what they hold and all the rules about them. The test does not decide this one; it is left as it is.
3. **Development's field codes written in Money.** Line 1342 spells out the numbers Development's specification fields use (request rail 0, push rail 1; payee 0, purpose 1, previous hop 2), and two sentences (1342, 1513) say when a specification or a Module does not count. That looks like Development's to say.
4. **The frame's general machinery restated in Money's section 3.** What happens when an act's route reaches no text (1461), how an act without its own header block is matched (1465), and the number of the inside key for `for` (1397) are frame mechanisms written out again here.
5. **"Never Money's alone" for agreements, five times.** Rules 4, 5, 7, 14 and 15 each say that what an agreement's acts count for is Agreements' answer, shown; and inside rules 4 and 15 it is said twice within one paragraph.
6. **The payment cMIP is the one the rail Module names, five times.** Lines 1342, 1343, 1503, 1573 and 1577; twice inside section 2 and twice inside section 5.
7. **"Shown: not a line to compare", twice over in section 3.** The header-line table says it in each cell (1456, 1458, 1459), then the "Matching" paragraph (1465) says it again for the same three.
8. **"These declarations are Identity's entries", four times in section 3** (1397, 1411, 1461, 1467).
9. **One stated cost says what its rule already says.** Rule 11's second bullet (1528) and the stated cost below it (1534) both say the core decides nothing when two receipts disagree on the purpose and the invoice names no payer.
10. **The unit.** Development publishes units; Money defines what a unit is and how amounts are compared (1344). A shared definition: the eighth reader says which.

---

## Part 1. What is not this chapter's own, and whose it is

The test used: the frame owns what every act is written in; a layer owns its acts, its rules and its sockets, "there, and nowhere else". A pointer to another chapter is not listed as a misplacement; a restatement of another chapter's rule, definition or format is. Where a sentence cites another chapter and then gives that chapter's rule in full, it is listed, marked so.

### 1.1 The frame's

**1-1. Line 1324, "In this part a bare § names one of its own sections; ... The other parts cite them as "Money, rule n"."** A convention for writing citations, which every chapter repeats at its head, and whose last sentence binds the other chapters. Traced. Whose: the frame's, as a convention of the whole text (inferred, **unsure**: it may be each chapter's own house rule; the eighth reader sees all seven).

**1-2. Line 1338, "A word in bold is defined where it first appears, here, in the frame or in the parts before; no word they define is defined again."** A drafting rule for the whole document, not Money's acts. Traced. Whose: the frame's (inferred, **likely**).

**1-3. Line 1397, "at inside key 11 (the frame, §3)".** The key number of the frame's common field `for` is a format of the frame. Traced. Whose: the frame's (inferred, **likely**; it is cited, but the number itself is given here).

**1-4. Line 1461, "An act of Money whose route reaches no text is not valid; where the route runs through an act the verifier does not hold, or holds and cannot open (Envelopes, rule 10), unchecked (the frame, §4)."** The answers for a broken route to a text are the frame's C4 rule, restated in full; what is Money's here is each act's route, given in the sentences before. Traced. Whose: the frame's (inferred, **likely**). Repeated at 1365 (part 2, group X-21).

**1-5. Line 1465, "An act of Money with no block of its own is compared with the block of the nearest act on its route that has one".** The frame's matching rule (cited "the frame, §7"), stated in general form before its application to M1. The application ("a receipt's M1 with that block's M1 ...") is Money's own. Traced. Whose: the first clause the frame's (inferred, **likely**).

**1-6. Line 1521, "A specification never signs one (the frame, §6)."** A general rule about specifications, restated for receipts. Traced. Whose: the frame's (inferred, **likely**; short enough that it may be read as a citation).

**1-7. Line 1334, "An act of Money is checked by this part's rules, Envelopes', Text's and Identity's (the frame, §2)".** The frame's stacking rule applied to Money. Traced. Whose: the frame's (inferred, **unsure**: it may be read as a pointer doing its work).

**1-8. Line 1379, "names, inside, the specification that defines its type (the frame, §3)" and "Every format of this part is closed (the frame, §3)".** Two frame rules about every act, restated with citation. Traced. Whose: the frame's (inferred, **unsure**: close to a pointer; the consequence "bytes outside it are **not a Money act**" is Money's own word for it).

**1-9. Line 1395, "On a list of acts an act of Money is written `Money, ` and its type's name as this table gives it (the frame, §7, C3)."** The form is the frame's C3; the names are Money's. Traced. Whose: Money's own application (inferred, **unsure**; listed because the form itself is the frame's).

**1-10. Line 1458, M3, "beside it a client shows the served act's two answers, Money's and Agreements', each marked as its layer's, never one".** A general rule on how two layers' answers are shown side by side. Traced. Whose: the frame's (inferred, **unsure**: it may be Money's client rule for this one line). Same cell, "since such an act is made in no one's own name (the frame, §4)": the frame's rule, cited (a pointer, not listed separately).

**1-11. Line 1581, "The evidence that a rail Module carried a payment is a receipt naming it in `rail`, signed by a party (the frame, §6)."** The frame's rule on what counts as evidence that a Module was used, applied to rail Modules. Traced. Whose: the frame's rule, Money's application (inferred, **unsure**).

### 1.2 Identity's

**1-12. Line 1411, "a null value removes it".** How an entry leaves the declarations slot is the slot's mechanics. Traced. Whose: Identity's (inferred, **likely**).

**1-13. Line 1411, "so only the chain key changes it", and line 1475, "changed only with the chain key, in genesis or a rotation that counts (Identity, rules 7 and 31)".** Which key changes a declaration follows from Identity's slot. Money's choice is to put the vault and the two declarations there; the key that changes them is the slot's. Traced. Whose: Identity's (inferred, **likely**). Repeats: part 2, group X-4.

**1-14. Line 1397, "The vault, the routing declaration and the custody declaration are declarations, entries of an act of Identity, and carry none (Identity, §1)."** Whether a declaration carries `for` is a property of Identity's act. Traced. Whose: Identity's (inferred, **likely**).

**1-15. Line 1473, rule 1, "Where the owner's later rotation keeps one side of a fork, that rotation decides it (Identity, rule 33)."** What a rotation keeps is Identity's (the chapter's own reading list, 1334, says so). Traced. Whose: Identity's rule, Money's application (inferred, **unsure**: may be a pointer working).

### 1.3 Envelopes'

**1-16. Line 1473, rule 1, "a client uses the last pointer before the fork, and shows the fork to the owner".** The chapter says it reads "Envelopes for forks (Envelopes, rule 15)" (1334). How a client handles a fork may be that rule restated for pointers. Traced. Whose: Envelopes' (inferred, **unsure**: without reading Envelopes I cannot tell whether this is a restatement or Money's own handling).

**1-17. Line 1475, "A bake has no pointer of its own: money sent to a bare bake lands where its uploader's payments land (rule 3; Envelopes, rule 23)."** Shared: where a payment lands is Money's own (the brief names it so); the bake, and a rule about money sent to it, are Envelopes'. Traced. Whose: **unsure**; both claims stated; the eighth reader says which.

### 1.4 Development's

**1-18. Line 1342, the codes "a **request rail** (0)", "a **push rail** (1)", and "payee (0), purpose (1) and previous hop (2)".** The values of Development's specification fields 11 and 13. These are words a rail Module's author needs beside the socket. Traced. Whose: Development's format (inferred, **likely**).

**1-19. Line 1342, "A request rail's proof binds payee and purpose: a request rail Module whose field 13 lacks either is no specification."** A condition on whether a Development act (a specification) is one at all. The reason is Money's; the rule binds a Development act. Traced. Whose: **unsure**, Development's or Money's; both claims stated.

**1-20. Line 1513, rule 9, "a Module whose proof shows no amount, or no entry, is no rail Module".** Same kind as 1-19: what makes a Module a rail Module. The rail Module is defined in Money (1342), so Money has a claim; the Module and its specification are Development's. Traced. Whose: **unsure**, both claims stated.

**1-21. Line 1344, "**Unit**: what an amount is counted in, in its smallest indivisible part, named by the act id of its specification, the act of Development that publishes it (Development, §3, "A unit")."** A shared definition: Development publishes units and has its own entry "A unit"; Money is the first user, and the next sentence ("Two amounts are in one unit only where they name the same act id") is Money's own rule. Traced. Whose: **unsure**; the eighth reader says which.

### 1.5 Agreements'

**1-22. Line 1458, M3, "(an assent of theirs, or Terms they published, which are their assent: Agreements)".** That published Terms are their publisher's assent is a definition of Agreements'. Traced. Whose: Agreements' (inferred, **likely**; it names Agreements as its source but states the rule in full).

**1-23. Line 1456, M1, "**The comparison**: ... `a signer the Terms name`, where `payee` names a party those Terms name as a signer; `the agreement's own pointer` ...; or `neither`."** A line on Money's own field, whose content reads Agreements' Terms (who they name as signers). Traced. Whose: Money's line (it is a header line of Money's act), with Agreements' facts read through it (inferred, **unsure**).

**1-24. Line 1487, rule 4, "it has no vault, no routing declaration and no rotation" and "Where money owed to an agreement lands is set by the rules that agreement designs, through the acts made for it. The core specifies no single way."** That an agreement has no rotation, and how an agreement designs where its money lands, are facts about agreements. Traced. Whose: Agreements' (inferred, **unsure**: the first two of the three "no" are Money's, about its own pots; "no rotation" and the last two sentences read as Agreements'). It is not one of his wordings of 14 December.

**1-25. Line 1503, rule 6, "and no field of the Terms an invoice serves".** A negative about the format of Agreements' act. Traced. Whose: **unsure**, Money's (as the limit of its own socket) or Agreements' (as a statement about Terms).

**1-26. Line 1540, rule 13, "through that act the Terms it was made within (Agreements, rule 5.13.2). That is how a payment names the Terms it read."** How an act of Agreements reaches its Terms is Agreements' rule, cited; the last sentence draws a conclusion about payments. Traced. Whose: the chain Agreements' (inferred, **likely**); the last sentence Money's (inferred, **unsure**).

**1-27. Line 1332, "and anything that moves, moves through agreements".** A statement of Agreements' scope inside Money's purpose. Traced. Whose: **unsure**; it may be Money's own boundary.

### 1.6 Outside the MIR

**1-28. Line 1415, "(a descriptor or extended key, the key of a node that issues one, or a fixed address for rails with neither)".** Kinds of vault source, which line 1592 says are "each rail Module's". Rail Modules are built on the core, outside the MIR; within the MIR the nearest owner is Development. These are words a rail Module's author needs beside the socket. Traced. Whose: the rail Modules' (inferred, **likely** not Money's; **unsure** which chapter, if any).

### 1.7 Where the test does not decide (calibration, from Money's side only)

- **The routing declaration and the custody declaration** (and the vault with them). The expectation was "rules here, format in Identity's slot". What the chapter holds (traced): the definitions (1350, 1352, 1353), the value each holds (1413 to 1417, a table of what its value holds), the rules that read them (rules 2, 3, 5, tasks 16 and 17), and the statement that each "is declared in the declarations slot (Identity, rule 31), of the specification `MONEY`" (1411); their kinds and the vault entry's form are "the encoding's" (1588, 1589). So the slot is Identity's, the value's content is written here, the bytes are the encoding's. A declaration carried in Identity's slot and read by Money: the test does not decide it, and it is left. Only the slot's own mechanics (1-12, 1-13, 1-14) are listed above.
- **The anchoring.** Named at 1497 ("an anchoring (task 11)") and 1579 ("an anchoring that orders the payment against the change"). Money does not say what it is, and task 11 is not one of Money's tasks (6, 16, 17: traced, 1573). From Money's side the expectation holds: it is named here and defined nowhere here. Whose: not placed (part 3).

---

## Part 2. What is said twice

A repeat is the same rule, definition or fact stated again. Where two sentences differ in whom they bind, in their answer or in their scope, the item says so and is marked unsure. Nothing is cut.

### 2.1 Inside a paragraph

**2-1. Line 1485, rule 4: "answers **shown**, naming the agreement the act is made for, for the rest" and "settled, closed or invalid in an agreement's name is never Money's alone".** The second says the first again as a conclusion. Better: the first (it gives the answer). Lost by keeping only it: the list of the three answers (settled, closed, invalid) that are never Money's alone. Inferred, **likely**.

**2-2. Line 1560, rule 15: "answers shown, naming the agreement, for whether those acts count in its name" and "settled in an agreement's name is never Money's alone".** Same as 2-1. Better: the first. Lost: nothing but the emphasis. Inferred, **likely**.

**2-3. Line 1456, M1's comparison: "It is a line the client shows, no rule" and "no verifier reads it".** Better: "no verifier reads it" (it says who does not). Lost: "no rule". Inferred, **likely**.

**2-4. Line 1523, rule 11: "two proofs of one payment are one payment, counted once" and "Receipts of one payment are records of one payment, never shares of it."** The first is about proofs, the second about receipts; the fact (one payment counts once) is the same. Better: the second (receipts are what Money counts). Lost: that two proofs, not only two receipts, are one payment. Inferred, **unsure**: they differ in what they speak of.

**2-5. Line 1562, rule 16: "A receipt the payer (rule 11) brings in MAY name a `refund route`" and "A refund route in any other receipt, the payee's among them, is shown, and counts for nothing."** The second is the first's other side. Better: both are needed for the answer "shown". Lost by keeping the first: the answer for any other receipt. Inferred, **unsure**: they differ in answer.

**2-6. Line 1577, task 17's row: "Which receipt counts after a change of the chain key?" (its question) and "which receipt counts after a change of the chain key, for a vault" (what it produces).** Better: the second (it carries the scope "for a vault"). Lost: the question form, which every row has. Inferred, **unsure**: the table's form asks for both; they differ in scope.

**2-7. Line 1481, rule 3: the title "Which pot: the receiver's to say." and "Where a payment lands is the receiver's to say."** Better: the sentence. Lost: nothing; titles in this chapter often echo their first sentence (also rule 8, 1509, "An invoice binds nobody." / "An invoice alone binds nobody"). Inferred, **unsure**: a title may not count.

**2-8. Line 1495, rule 5: "A payer whose rail the payee does not accept cannot pay on it" and the rule's title "The payee accepts its rails" (1489).** Same as 2-7. Inferred, **unsure**.

### 2.2 Inside a section

**Section 1**

**2-9. Lines 1328 and 1332: "An invoice is settled or not settled, nothing between" and "holds no state between settled and not settled".** Better: 1328 (it names the frame as source). Lost: "holds no state", which is about what Money keeps, not what it answers. Inferred, **unsure**: they differ in scope (answer against held state).

**Section 2**

**2-10. Lines 1338 and 1375: "the rail's four words are the frame's (the frame, §5)" and "The rail's four words, valid, invalid, pending and unknown, are a rail Module's words about a proof (rule 9), kept apart from these (the frame, §5)."** Better: 1375 (it names the four and says what they are for). Lost: nothing; 1338 is a list of which words are the frame's. Inferred, **likely**.

**2-11. Lines 1342 and 1343: "Its field 5 names the payment cMIP it implements (Development, §3, field 5)" and "It is the one the rail Module of the rail paid names in its field 5 (rule 6)."** The same fact from each end. Better: 1343 (it is the definition of the payment cMIP). Lost: in 1342, that a rail Module names exactly one payment cMIP. Inferred, **likely**.

**Section 3**

**2-12. Line 1379, "Payee pointers are public; invoices, receipts and invoice ends are private by default", and the table at 1388 to 1393, column "Public or private".** Better: the table (it is where a reader looks per type). Lost: 1379's "visible to whom their signer gives them (Envelopes, §4.2 and §4.3)", the pointer to where privacy is ruled. Counted (the four rows) and traced. **Certain**.

**2-13. Line 1379, "their keys, and the types' numbers, are the encoding's (§6)", and the table at 1388 to 1393, column "Type", "the encoding's" four times.** Better: 1379 (it says keys and numbers together). Lost: the table's cell, which would then be empty. **Likely**.

**2-14. Lines 1397, 1411, 1461 and 1467: the vault, the routing declaration and the custody declaration are declarations, entries of an act of Identity.** Traced: 1397 "are declarations, entries of an act of Identity, and carry none"; 1411 "Each is declared in the declarations slot (Identity, rule 31)"; 1461 "are declarations of Identity's slot, and find no text"; 1467 "the three declarations, fields of an act of Identity". Each draws a different consequence (no `for`; the chain key; no text; no line). Better: 1411 (it is the rule, with its source). Lost by keeping only 1411: the three consequences, which would need to be said once beside it. Counted. **Likely** (the fact repeats; the consequences do not).

**2-15. Lines 1415 and 1419: "a `source`: what the rail Module needs to obtain a fresh receiving address" and "For each payment a fresh receiving address is obtained from a vault entry's source as its rail Module defines."** Better: 1419 (it adds "for each payment"). Lost: the table's own description of `source`, which a table row needs. Inferred, **likely**.

**2-16. Lines 1437 and 1459: the receipt's `amount`, "its unit named by act id, the value the rail Module's answer states (rule 9)", and M4's "Receipt, `amount` (its unit named by act id, its value the one the rail Module's answer states, rule 9)".** Near word for word. Better: 1437 (the field's own row). Lost: nothing M4 needs; M4 could point to the row. Traced. **Certain**.

**2-17. Lines 1441 and 1457: the `refund route` row, "counted only in a receipt the payer brings in (rule 16)", and M2, "Whether it counts (rule 16: only in a receipt the payer brings in) is Money's answer".** Better: 1457 (it adds that the answer is never written in a header). Lost: the row's note, which a reader of the field table would miss. Traced. **Certain**.

**2-18. Lines 1458 and 1467: "The invoice's `to` takes no line" (end of M3) and "**No line**, beyond the frame's list, which already holds an invoice's `to`".** Better: 1467 (it says why: it is on the frame's list). Lost: the reminder in M3, where a reader of `to` looks. Traced. **Certain**.

**2-19. Lines 1456, 1458, 1459 and 1465: "shown: not a line to compare", in M1's comparison, M3 and M4 on a receipt, and again in "Matching": "M3, M1's comparison and a receipt's M4 are shown: not a line to compare, whatever block they are read against".** Better: 1465 adds "whatever block they are read against"; the cells carry the reason for each. Lost by keeping only 1465: each reason (M3: "written before any reader is known"; M4: "a receipt states what came"). Counted. **Certain**.

**2-20. Lines 1457 and 1459: "which a client MAY show beside the line and never writes in a header".** Said of the refund route's counting (M2) and of settled or not (M4). Different subjects. Not a repeat (inferred, **unsure**; listed so it is not counted twice by another reader).

**Section 4.1**

**2-21. Line 1475 (rule 2) and line 1479 (its commentary): the vault and the routing declaration change only with the chain key.** Traced: 1475 "The vault, the routing declaration and the custody declaration are changed only with the chain key"; 1479 "the vault, which only the chain key changes, and the routing declaration that sends payments there, which only that key changes too (rule 3)". Better: 1475 (it is the rule). Lost: the commentary's reason (keeping money out of a compromised signing key's reach) needs the fact beside it. **Likely**.

**2-22. Line 1477 (rule 2's stated cost) and line 1501 (rule 5): a payment to a pointer its owner later disowned.** Traced: 1477 "a payment to a flow pointer its owner later disowned (Identity, rule 34) is a dispute for people to settle, of which Money states the facts (rule 5)"; 1501 "Where the pointer or vault entry it paid is one its owner's rotation left out or disowned (Identity, rule 34), Money states both and answers no more". Better: 1501 (it covers the vault too, and says what Money does not say). Lost: the stated cost's naming of it as a cost, beside the signing-key theft it belongs to. **Likely**; they differ in scope (flow only against pointer or vault entry).

**2-23. Line 1485 (rule 4) and line 1492 (rule 5, second bullet): for an act made for an agreement, Money reads its own facts and answers shown, naming the agreement.** Better: 1485 (the general rule). Lost: the bullet's exact fact for this condition ("Money reads that the pointer names it and is made for it"). **Likely**.

**Section 4.2**

**2-24. Line 1513 (rule 9) and line 1517 (rule 10): the answer names the trusted party.** Traced: 1513 "and the trusted party it rests on where there is one (rule 10)"; 1517 "The answer MUST name that party." Better: 1517 (it carries the MUST). Lost: in 1513, that the party is part of the one answer with the fingerprint. **Unsure**: 1513 cites rule 10, so it may count as a citation; they differ in force (statement against MUST).

**Section 4.3**

**2-25. Line 1528 (rule 11, second bullet) and line 1534 (stated cost).** Traced: 1528 "where the invoice names none in `to`, no receipt decides the purpose: the purpose is **not shown**"; 1534 "where two receipts of such a payment (one on a rail whose field 13 does not hold the purpose) disagree on what it was for, and the invoice names no payer, the core decides nothing between them." Better: 1528 (it gives the answer). Lost: the stated cost's label, which marks it as a cost knowingly paid. **Likely**.

**2-26. Line 1521 (rule 11) and line 1536 (rule 12): who the payer is.** Traced: 1521 "**The payer** is the MOR identity tied to the payment: the identity the invoice a receipt answers names in `to` (rule 8)"; 1536 "The payer is read from the invoice's `to` (rule 11)". Better: 1521 (the definition). Lost: nothing; 1536 cites it. **Unsure**: may be a citation.

**Section 4.4**

**2-27. Lines 1550 (rule 14), 1552 and 1558 (rule 15): an invoice end that names a receipt which does not settle closes the invoice, not settled.** Traced: 1550 "where that receipt does not settle it (rule 15), the invoice is closed, not settled"; 1558 "Otherwise the invoice is **not settled**: ... where the receipt it names fails any of the three" and "A receipt never settles an invoice by itself; where it answers one, the invoice end says so." Better: 1558 (it is the rule for settled). Lost: in 1550, that the invoice is closed all the same. **Likely**.

(Rule 14's fork, 1550, and rule 15's "Where two invoice ends close one invoice (rule 14, a fork)", 1560: a citation, not listed as a repeat; they differ in answer, see part 3.)

**Section 5**

**2-28. Line 1573 and line 1577 (task 6's row): the payment cMIP is named by field 5 of the rail Module a receipt's `rail` names, rule 6.** Better: 1573 (it adds "and by no field of any act"). Lost: the row's own pointer, where a reader of the table looks. **Likely**.

(Item 2-20 is not counted: 27 items in 2.1 and 2.2 together.)

### 2.3 Between sections of this chapter (kept apart)

The brief asks for repeats inside a paragraph and inside a section. These are in this chapter but between its sections; they are listed apart so the lead can say whether they count (question 3). Section 2's list of answers (1362 to 1373) is an index of where each answer is given; every entry there restates a rule, by design. Counted, 22 groups:

- **X-1.** `MONEY`, "this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text": 1379 and 1590, word for word.
- **X-2.** Keys and type numbers are the encoding's: 1379 and 1587.
- **X-3.** The payment cMIP is the one the rail Module names in field 5: 1342, 1343, 1503 (rule 6), 1573, 1577.
- **X-4.** Changed only with the chain key: 1350, 1352, 1353, 1411, 1475, 1479.
- **X-5.** With no routing cMIP declared, the flow: 1481 and 1578.
- **X-6.** The custody cMIP answers which receipt counts after a change of the chain key: 1330, 1353, 1499, 1579.
- **X-7.** An invoice is settled only by an invoice end: 1501 and 1558.
- **X-8.** Money does no sums: 1332 and 1558.
- **X-9.** Settled or not settled, nothing between: 1328, 1332, 1360, 1552 to 1558.
- **X-10.** What an agreement's acts count for is never Money's alone, shown, naming the agreement: 1334, 1485, 1492, 1501, 1507, 1546, 1560.
- **X-11.** The fork: 1371 against 1473 and 1550.
- **X-12.** An invoice alone binds nobody: 1357 and 1509.
- **X-13.** A fresh receiving address from a source, as the rail Module defines: 1350, 1415, 1419, 1581.
- **X-14.** A rail Module's specification states fields 11 and 13, read there: 1342 ("a verifier reads both there") and 1581 ("the payment cMIP reads both there"). They differ in who reads (part 3).
- **X-15.** The amount received is the one the rail Module's answer states: 1437, 1459, 1513, 1530.
- **X-16.** A refund route counts only in the payer's receipt: 1369, 1441, 1457, 1562.
- **X-17.** M3 and rule 8's client conformance (1511): a client shows whether an invoice serves an act its reader signed. M3 is the line's form; 1511 is the duty.
- **X-18.** The unit named by act id: 1344, 1382, 1593.
- **X-19.** Not a Money act: 1373 and 1379.
- **X-20.** Money's tasks are 6, 16 and 17: 1330 and 1573.
- **X-21.** A route that reaches no text is not valid: 1365 and 1461.
- **X-22.** A valid receipt passes rules 5, 9 and 11: 1364 and 1554; and the four rail words with the trusted party: 1513 and 1577; and vault-source formats are the rail Module's: 1342 and 1592; and how a payment on a rail carries what its receipt will say: 1577 and 1591; and the anchoring that orders a payment against a change: 1497 and 1579. (Five small pairs, grouped.)

---

## Part 3. What could not be placed

One line each. The last six are not placements but tensions met while reading; they are noted, not findings of either question.

1. **"previous hop (2)"** (1342): no rule of Money reads it; whose it is cannot be told from Money's side.
2. **The anchoring (task 11)** (1497, 1579): named, not defined here, and not one of Money's tasks; its owner cannot be named from Money's side.
3. **Rule 5's "not shown" and the custody cMIP** (1497, 1499): where a custody cMIP is declared, the chapter does not say whether its answer replaces rule 5's "not shown" for a vault or stands beside it.
4. **The receipt defined twice against its own rule** (1338, 1358): 1338 says no word the frame defines is defined again, and calls the receipt the frame's; 1358 then defines it.
5. **"valid" in two senses in one sentence** (1515): "A client MUST NOT treat a receipt as valid unless its proof's answer is valid": the first is Money's word, the second the rail's, which 1375 says are kept apart.
6. **Whose routing cMIP bounds a refund route** (1457, 1562): M2 says "the routing cMIP's"; rule 16 says "the payer's routing cMIP's".
7. **Who reads fields 11 and 13** (1342, 1581): "a verifier" against "the payment cMIP".
8. **The answer for a fork of invoice ends** (1550, 1560, 1369, 1371): rule 14 says the fork is "shown"; rule 15 answers each end "as shown"; section 2 lists the fork as its own answer and does not list it under "Shown".
9. **"The payer" used before its definition** (1483, 1495, 1509 against 1521): 1338 says a bold word is defined where it first appears; it first appears earlier.
10. **Whose it is that something is owed back** (1562): "Whether anything is owed back is never Money's" names no owner.
11. **"Closed" is defined in section 2 (1360) but not in section 2's list of answers**: it is said to be "no third answer"; whether it is an answer at all is left to the reader.

---

## Questions for the MOR lead

One at a time, the largest first, each with my lean. None is for Nobody, allegedly: a list decides nothing.

1. **The receipt, settled and not settled: the frame's or Money's?** Line 1338 gives them to the frame; 1358 defines the receipt here; the brief gives them to Money. My lean: the words (settled, not settled) are the frame's, as answers; the receipt as an act, its format and its rules, are Money's; the eighth reader says which and 1338 or 1358 follows.

2. **The vault, routing and custody declarations: is it right to leave them where the test does not decide?** My lean: yes; the slot and its mechanics are Identity's (1-12, 1-13, 1-14), the value's content and every rule that reads it are Money's, and the bytes are the encoding's.

3. **Do repeats between sections of one chapter count in this sweep, or only the eighth reader's?** I listed them apart (2.3). My lean: they count, because they are inside one chapter; but section 2's list of answers is an index by design and should not be cut for repeating the rules.

4. **Development's field codes and the two "is no specification / is no rail Module" conditions (1-18, 1-19, 1-20): Development's or Money's?** My lean: the codes Development's; each condition Development's rule with Money's reason, written where the field is defined.

5. **A frame rule cited and then stated in full (1-4, 1-5, 1-6, 1-8): misplacement or pointer?** My lean: where the sentence gives the whole rule, a restatement, listed; where it gives only the citation and Money's consequence, a pointer.

6. **The anchoring: whose?** My lean: the owner of task 11, which is not Money; Money only names it, and that is a pointer once the owner defines it.

7. **"previous hop": who reads it?** My lean: not Money; it is listed in Money's definition only because field 13's values are written out here (1-18).

8. **The tensions in part 3 (items 3 to 11): in scope for the mover, or for a separate read?** My lean: a separate read; this sweep places and counts, and none of them is a misplacement or a repeat.
