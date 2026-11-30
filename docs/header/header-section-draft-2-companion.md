# The header, draft 2: the companion

*The scribe's session H3, 30 November 2026, for Nobody, allegedly, and the MOR lead; its second pass, the scribe's session H4, the same day. Beside `docs/header/header-section-draft-2.md`, which holds the rules; this file holds why each line is there, what changed from draft 1, the seven scenarios, what each layer's rewrite must add, the parked items, and what the section writes as the least of a choice (marked "(listed)" there). A record of work and a proposal: nothing in it is decided, and no MIR, draft, suite, code, vector, byte or key is changed by it. Marks, as draft 1's: **TRACED** (to a ledger entry, a reading of the MOR lead, or a field of a text), **COUNTED** (by the check script of stage 3, kept outside the repository), **INFERRED** (the scribe's reading).*

**The wish** (Nobody, allegedly, 26 November, 16:46, at the top of `docs/decisions.md`): "We need to change the current wish to updating the core after the findings"

**His warning** (the ledger, ""Not to be used bare", bigger in the prompts", 28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

**His test** (the ledger, "The header's test: what is needed to decide", 29 November, 09:48): "what is needed in order to decide must have the human translation of the bytes"

**How his words are quoted.** Every quotation of his is copied from `docs/decisions.md` on main, typos kept; every "Arrived at (to check)" line is the MOR lead's reading, not his words, and is cited as the lead's. The ground is the MOR lead's note `docs/lead/notes/2026-11-30-ground-for-the-header-draft-2.md` (pull request 511), every line not quoted from him the lead's, to check. The texts read: Agreements draft 26 at 6e9f0723 (`docs/agreements-from-scratch/draft-26.md`, sha256 `62bf3960a34a6faf3ef9678bce8108b679301cbc3444938469b972e21bc9311a`) and its report's "For the header's next session"; Money draft 15 at d0f77ae1 (`docs/money-redraft/MIR-money-draft-15.md`, sha256 `1994a93f66961900f325705f6364aa5c5e2b25b1207d7a6e85b6948e811c4452`) and its report's "For the header"; the lead's answers to MO1's fourteen (`docs/lead/notes/2026-11-30-answers-mo1.md`); the inbound reports of 29 November (`docs/lead/notes/inbound/2026-11-29/`) and DubLaw's study J (pull request 484); Envelopes draft 12 and Development draft 12, by `spec/README.md`, only for the fields a line names.

**H4's ground.** The MOR lead's answers to H3's twenty-one (`docs/lead/notes/2026-11-30-answers-h3.md` on main, pull request 515), by the numbers of the report's "What needs a choice" at 565b793d, every answer the lead's, to check; the lead's principles (`docs/lead/principles.md`) and "What stands now" (`docs/lead/what-stands-now.md`); Money draft 15 at 50dc49b6 (`docs/money-redraft/MIR-money-draft-15.md`, sha256 `4f324c59efac43cc9d77650bce91d04b3233578c21df1af58e7ba6e5e80b88f8`) and its report's "For the header"; Agreements draft 26 at 927ac990 (`docs/agreements-from-scratch/draft-26.md`, sha256 `f116472df7d9aa6d6e961ae95dccd3ccb74a06ff47785e785ef36fc1223fbe75`), its report's "What P17 changed", and encoding 3 at the same commit, only where a key the scenarios named as missing is now written. MO2's eleven (`docs/lead/notes/2026-11-30-answers-mo1.md`, "MO2's eleven", pull request 517) and P17's three with "the keepers' socket" (`docs/lead/notes/2026-11-30-answers-p15.md`, pull request 519) are not yet in those texts: where a line would need one, the line is written on the text as it stands and listed (section 6, H4's list). H4's changes are in section 2.1; the rows below and the scenarios are brought to them. The letter [w] ("a spot's `what`", P17's row a) is in draft 1's companion only, which is left as it is; no file of draft 2 holds it.

## In plain words

Every act of Envelopes, Money, Agreements and Development finds a text, its human form. The text comes first; the acts come after and point to it. At the top of the text, a tool writes a few lines from the acts' bytes, and a person, or a good client, puts each act's own lines beside them and sees whether they match. The verifier never reads them.

Draft 2 writes the same header on the two texts that changed since draft 1. Agreements now says an agreement is dissolved or not dissolved, and its obligations met or not met: the verifier answers those, so the header never writes them, and a client may show them beside the ending line in those words. A new line shows which spot an assent fills (`role`). Money now has three statements, the invoice, the receipt and the invoice end: the receiver, the amount and the chain are read from their fields, and an invoice shown to a person says whether it serves something that person signed ("you agreed to this") or not ("nothing you signed"). A cMIP's parameters get a line of their own, in the cMIP's own translation. The clock and the keepers are always written, `none` where the Terms name none.

The template is 25 lines (COUNTED): 5 common to every act, 5 for Envelopes, 3 for Money, 8 for Agreements, and a group of 4 for every cMIP an act uses. Walking the seven scenarios (section 3) shows the lines working, and shows where they stop: chiefly, Terms no longer carry a receiver, so an invoice made after the text has its receiver compared with nothing (section 6, L5).

H4, the second pass, writes in the MOR lead's answers to those stops and brings every line to Money and Agreements as they now stand. The main change: where an invoice serves Terms, the client adds to its receiver line whether the one paid is a signer the parties line names, the agreement's own pointer, or neither, so that a person deciding whether to pay sees "neither" before paying (section 3.8). It is shown, never compared, and no verifier reads it. Money's four acts now all find their text; the closing pointer's line is in his words; where a cMIP gives no translation of its parameters, the line says so. The template is still 25 lines.

## 1. Why each line is there

*Each row: the line, the ledger entry it rests on (TRACED), his words quoted from it, and the lead's reading where the line follows it. Rows unchanged in substance from draft 1 keep draft 1's grounds (draft 1's companion, section 1); they are given again here so that this file stands alone.*

| Line | The entry | His words | The lead's reading it follows |
| --- | --- | --- | --- |
| The header is the client's | "The header is the client's: "cannot lie on these. Verify yourself"" (29 November, 01:33–01:51) | "I never meant it for the verifier. I meant if for the client. It's the human check of the verifier. One end is byte, the other humans."; "What the header does is pick a few fields an say 'cannot lie on these. Verify yourself'" | "the header is the client's, never the verifier's"; "A line with no byte behind it has no place in the template." |
| The test for a line | "The header's test: what is needed to decide" (09:48) | "Yes, it is the purpose I think."; "what is needed in order to decide must have the human translation of the bytes" | "what no byte holds (a title, "the latest", "ended", "valid", what the words mean) is never a line" |
| Which acts | "Every act links to a text" (27 November, 23:18–23:19); "Identity and Text need no text link" (29 November, 09:53) | "The link is compulsory, how it is delivered, directly or indirectly may vary"; "Identity does not need it, as it is universal on the protocol. Text does not need a text companion either." | "Every act of Envelopes, Money, Agreements and Development has at least one way to find its text, directly or through what it names"; H4: Money's four acts each have a route at 50dc49b6 (`text` on the payee pointer, and on an invoice with no `serves` and a receipt with no `answers`), the receipt's by the lead's answer 14, "Money adds the same text field to a receipt with no `answers`" |
| One template | "The header's form is the MICS's" (27 November, 23:40) | "Going back to the header… so the header is formatted for all MIRs in the MICS, the reason being some thanking an indirect route." | "the header has one form, written in the MICS for every MIR" |
| Positions, from 0 in the bytes, from 1 for people | the ground's lean (pull request 511, section 2); DubWeb's 5 and DubLaw's first batch 23 | none of his on positions; his test | "as the bytes count, shown to people from 1; one sentence" (the lead's, to check) |
| C1 `act`, C4 `text` | "The header: text first, the act says "find my human form here"" (09:31–09:47) | "So yes, text has to come first, and the other act(s) point to it. What matters is that code act states “find my human form here”" | "each says "find my human form here"" |
| C2 `signer` | "The envelope follows its text, and what its header holds" (09:54–09:58) | "It can be used to check the claim of what is being offered, true." | "Its header lines are its signer, the media, …" |
| C3 `kind`, Money's three statements | "The header's lines, one by one", what kind of act it is; "Invoices and receipts" (30 November, 06:28–06:31) | "Yes, it shows, but limited to what the core can know"; "It still has three statements, invoice, invoice end, receipt." | "the act's layer, type and, for a Statement, kind, in the core's own names only"; Money draft 15's act names |
| C5 `chain` | "The header's lines, one by one": the closing pointer; a Statement's settlement; what a payment fulfils | "The hash chain already provides this though"; "It needs to apply I suspect, because it’s how that act finds a text" | "that line tells "no longer valid" (a closing pointer) apart from "relied on" (`relies_on`)" |
| C5, the closing pointer as its claim | "The closing pointer: no longer valid, and it once existed" (28 November, 09:05–09:09) | "this act is not valid anymore,"; "we want the users of this next act to know that it once existed" | the ground's lean: "the line states what the new agreement claims ("closes agreement X"), not that it is closed; the check is the verifier's"; written in draft 26's words (section 6, L1); H4: the lead's answer 1, "As leaned: draft 26's words, his ("no longer valid, and it once existed"); the lead's "closes agreement X" withdrawn": the value now `, claims no longer valid, and it once existed`, as the note quotes his words; whether it dissolves, and where that stands, beside (draft 26, 5.5.4; 5.5.3) |
| C5, `contested` | "The contest" (13 November); "Who may contest" (29 November, 12:24–12:26) | "the signers of the agreement are contested at first, not the services they pick"; "Initially, it was agreed that only a buyer could make one. So, that means that an unknown party that has signed and fulfilled its end can, a partner can, but a nobody cannot." | the ground's lean: ""contested", his word, where a contest stands"; DubLaw's second batch, 10, and DubWeb's 2 |
| C5, Money's fields | "Invoices and receipts" (30 November, 06:28–06:31) | "Receipt is not always matching an invoice, so the case where it does we need the Ended act to close the invoice." | the ground: "the receipt's `answers`, the invoice's `serves`, the invoice end's `closes` and `settled by`; the price tag's row goes"; H4: two invoice ends closing one invoice are a fork, shown (Money draft 15 at 50dc49b6, rule 14), the verifier's answer beside, never a line |
| V1 to V5 | "The envelope follows its text, and what its header holds" (09:54–09:58) | "App prepares both acts, text goes first, envelope follows."; "It can be used to check the claim of what is being offered, true." | "the media, the work hash, the size once unlocked, and whether it is locked or public"; "a key delivery's line says what it opens" |
| M1 `receiver` | "The header's lines, one by one", the receiver line | "Absolutely. So, impersonators have a tougher game to play" | "a receiver line, translated from the field that names the payee, in whichever layer it ends up"; the ground: the payee pointer's `payee`, the invoice's `payee`, the receipt's `paid`; H4: the receipt's form as written (the lead's answer 4); **the comparison**, the lead's answer 5: "Against the scribe's lean: compare, as a line, not a rule." "where an invoice serves Terms, its M1 line says whether the payee is a signer A1 names, the agreement's own pointer, or neither. The verifier is untouched; a person deciding whether to pay sees "neither" before paying." |
| M2 `refund route` | "The header's lines, one by one", the refund route | "Yes, even if it is only to check it actually exists." | "that it exists, and through which rail; never that a refund will be made"; the ground: the receipt's only, the "pipeline's side" request dropped; H4: rule 16 at 50dc49b6, "the third does not apply to it, and any bound on it is the routing cMIP's (task 16)", so no entry rule 3 gives bounds it, and no line says so |
| M3 `your signature` | "Invoices and receipts" (30 November, 06:03–06:27) | "I mean someone could adresss me an invoice for 1M USD, I have no reason to pay it if it sits alone"; "True, it can track what I agreed to and what I did not agree to. Nice" | "a client can show what the payer agreed to and what not, by whether the invoice names an agreement the payer signed"; the ground's added line, "you agreed to this" or "nothing you signed" (the lead's, to check) |
| A1 `parties` | "The header's lines, one by one", whom an act is addressed to | "An agreement can be addressed to someone without addressing the Mor act to the person, si only listing the parties." | "Where a person is chosen, the parties line shows it" |
| A2 `for` | "The header's lines, one by one", on whose behalf | "Well spotted, we were looking at the grant in the wrong direction. It”s more… does the person signing this really acts for the entity it claims… as the useful question."; "Agreed. Whatever the verifier can do alone is always best." | "one line states the claim"; shown, not compared, on an act with no block (DubLaw's first batch 23, as it leans); H4: the lead's answer 7, "As leaned": A2 also from Money's `for` and `under` (Money rule 4), once the MICS gives them as fields common to every layer |
| A3 `ending`, and the words beside it | "The header's lines, one by one", the ending condition; "Obligations end, agreements dissolve" (29 November, 14:47–15:41) | "Absolutely. Very important one, but the core cannot say “these are the conditions” but only “condition exist under cMIPx”"; "where di i say it could? obligations are either met or not met, if openobligations are not met, agreement cannot be disolved."; "please, use my language, it was precise for a reason, to avoid falling in traps..." | "or that the socket is empty, the client labelling the default"; "the words are his: dissolved, not dissolved; met, not met"; H4: where a dissolution stands, in draft 26's words (5.5.3, "Where a dissolution stands", at 927ac990); met or not met also beside the body's D1 line (the lead's answer 19, "As leaned") |
| A4 `clock`, always | "The header's lines, one by one", the clock; "DubLaw's six, wave four" (14:22–15:31) | "And clock is a must when clock is used in a condition."; "Everybody could see the clock in the header if they looked"; "i think yes it should. agreement runs on an anchored basis, its dissolution should be anchored too" | "a clock line wherever a clock is used in a condition"; the ground's lean on DubLaw's J: "an absent line is not the same as an empty one" |
| A5 `envelope` | "The header's lines, one by one", the envelope | "Absolutely. It’s the what of the offer." | "an envelope line wherever Terms name one" |
| A6 `amount` | "Terms carry the price, in Money's terms" (09:59–10:01) | "Two people sitting down and writing an agreement about a sale will wrote down the price. It’s one of those basic elements, no?"; "Of course the agreement act that needs money, will point to money sockets and use money terms" | "The header's price line translates the Terms' own byte"; the ground: "A6 `amount` from the invoice's and the receipt's"; one amount per Terms (DubLaw's J, 1) |
| A7 `keepers`, always | "Keepers: cross verification by default, a socket to lift it" (27 November, 23:52, to 28 November, 00:00); "The header is the client's" | "Agreed, and there is a socket to lift it. (Which needs to be in the header)"; "Not all headers will point to a specific relay, but one used for keepers in agreements will." | "That socket is among what the header carries"; `none` where absent, as A4; H4: the socket named "the keepers' socket", as draft 26 at 927ac990 names it in §4.1 and §4.4, case 2 |
| A8 `role` | "DubLaw's six, wave four", DubLaw (E) | "Whatever the unknown party spot sets up as conditions are accepted when signing for it" | the ground: "The assent's new field `role`, naming the role's position"; DubLaw's first batch 23, "which spot an assent fills" |
| D1, D3 | "The header's lines, one by one", a cMIP in the header; "No authors line", then (11:51–11:52) | "Fingerprint was the first one, its MOR name, then the tasks it uses. The author and its text are not relevant here, and can be found if curious."; "A cMIP that claims to be only about envelopes cannot slide in money code without it showing in the header."; "My fault in my unstructured dumping of thoughts. Should have been, it’s fingerprint aka its MOR name" | "a cMIP's lines are its fingerprint, which is its MOR name, and every task it uses"; the power's sort on D1 (the ground's lean; section 6, L13); the routing task, `Money 16` |
| D4 `fee` | "The header's lines, one by one", a specification's fee | "22 yes to the fee, so there is no lies about it." | "a fee line wherever a cMIP an act uses takes a fee" |
| D5 `parameters` | "The header's test: what is needed to decide" (09:48) | "what is needed in order to decide must have the human translation of the bytes" | the ground's lean on DubWeb's "who but not how many": "one line form for a socket's parameters, translated by the socket's cMIP; the header shows the cMIP's translation, never its own"; H4: the lead's answer 12, "As leaned": `no translation given` where a cMIP gives none, until Development gives the form; no fingerprint of the parameters |
| No title | "No title in the header" (09:49–09:52) | "I lean no title. It’s not something the human needs to rely on. It’s just a replacement for the hash" | "the header carries no title" |
| No authors line | "No authors line" (11:50) | "Parties is what matters I’d say. Do I need to know the name of the lawyer that drafted the contract? Sometimes, but I can find it easily." | "no authors line in the header; the parties line is what matters" |
| No Identity lines; no vault or routing line | "The header's lines, one by one", Identity's lines; a vault's limits | "I could have yes, identity needs no text that I can think of. It”s all for the verifier to manage."; "Yes, let’s keep the pots, with their two keys. What goes where is decided by the user. So, that part needs to become grammar for the cMIP that will rule it." | "no Identity lines"; Money draft 15 puts the vault and the routing declaration in Identity's declarations slot |
| No recipient, payer, referral, purchase version | "The header's lines, one by one" | "The referral is definitely something Dubsar will need to investigate."; the recipient, the payer and the purchase version: his "Yes.", "Agreed" and "Ok" to the lead's withdrawals and leans | "no recipient line"; "no payer line"; "no referral line"; "no purchase version line"; MO1's report, "For the header", 6: the invoice's `to` is whom an act is addressed to |
| No grantee | the same, on whose behalf | "So, I lean that the grant does not need to show. I just fail to see why it is needed." | "The grantee and its own agreement … are no decision line" |
| No verifier's answer as a line | "The header is the client's"; "Obligations end, agreements dissolve"; "Invoices and receipts" | "The verifier talks MOR."; "all we have are invoices and receipts, invoices can then be marked as settled or not" | "what no byte holds … is never a line"; settled or not settled is Money's answer (Money draft 15, rule 15) |
| The words' header is lines inside the text; text first | "The header: text first …" (09:31–09:47) | "A third act defeats the “both files have the same header”" | "no companion act for the header" |
| Matching is the client's | "A mismatch is the client's call" (10:02–10:03) | "A good client will refuse them, label it as “not matching” and make it non actionable. But, it”s a client job and decision." | "what a client does on a mismatch is the client's job and decision, not a rule of the core"; H4: the lead's answers 10, 11, 17 and 18, "As leaned": the nearest act on the route with a block; a D group by its cMIP; a later assent's A8 against A1's entry at that position, which must be a spot; a later K7 act's D group shown, not compared, as A2 |
| The header first | "The header first" (01:12) | "I think this header needs to be defined first. So all work on layers can benefit from it when running scenarios" | "the header is defined before the layers' rewrites go on" |

**The fields each line translates** are TRACED to the texts read only for them: Envelopes draft 12, Part three (Bake, type 0; Key delivery, type 1); Money draft 15, "The data each act carries" (Payee pointer, Invoice, Receipt, Invoice end; the vault and the routing declaration); Development draft 12, Part three (the specification's fields 2, 7 and 8; its task table, 1 to 15); Agreements draft 26 at 6e9f0723, §4.2 and §4.3, whose marks "(header: …)" name C3, C4, C5, A1 to A7 and D1. Draft 26 marks `role` with no header line; A8 is draft 2's (section 2).

## 2. What changed

### 2.1 What changed from draft 2 as H3 left it (H4)

*By answer first: the MOR lead's twenty-one, by the numbers of H3's report's "What needs a choice" at 565b793d, each the lead's, to check. Then one row per line, and the paragraphs. Each with its ground (TRACED).*

| # | H3's question | The lead's answer | In draft 2 now |
| --- | --- | --- | --- |
| 1 | L1, the closing pointer's words | as leaned, "draft 26's words, his"; "closes agreement X" withdrawn | written: C5, `, claims no longer valid, and it once existed`, "(listed)" gone |
| 2 | L2, a contest's `relies_on` | as leaned | written as H3 left it: `relied on` |
| 3 | L3, a payee pointer's `previous` | as leaned | written: the chain's paragraph, "listed" gone |
| 4 | L4, a receipt's M1 | as leaned | written: M1, "(listed)" gone |
| 5 | L5, who is paid on a later invoice | **against the lean**: compare, as a line, not a rule | written: M1, **the comparison**; the matching paragraph shows it, not compared; its reach marked "(listed)" (section 6, H4's list, N1 to N4) |
| 6 | L6, M3 reads the signer of what `serves` names | as leaned | written as H3 left it |
| 7 | L7, A2 from Money's `for` and `under` | as leaned | written: A2's "Translates", once the MICS gives them as common fields |
| 8 | L8, an amount received above the invoice's | as leaned | written as H3 left it: compared by value; settled, Money's answer, beside |
| 9 | L9, a unit by its Text act's `mact` | as leaned | written as H3 left it (a receipt's unit listed, N5) |
| 10 | L10, the nearest act on the route with a block | as leaned | written: the blocks paragraph, "(listed)" gone |
| 11 | L11, a later act's D group by its cMIP | as leaned | written: the blocks paragraph, as the matching paragraph had it |
| 12 | L12, D5 where a cMIP gives no translation | as leaned | written: D5, `no translation given`; no fingerprint of the parameters; "(listed)" gone |
| 13 | L13, the power's sort on D1 | as leaned | written as H3 left it |
| 14 | L14, a receipt with no `answers` | as leaned, Money's | written: the routes table, by `text` (Money draft 15 at 50dc49b6, MO2's) |
| 15 | L15, "anchored" as a line | as leaned: no line | written as H3 left it (the "No line" list names "anchored") |
| 16 | L16, `resolves` as a line of its own | as leaned: no | written as H3 left it: an entry of C5 |
| 17 | L17, a later assent's `role` | as leaned | written: the blocks and matching paragraphs, A8 against A1's entry at that position, matching only where it is a `spot` |
| 18 | L18, a later K7 act's D group | as leaned | written: the blocks and matching paragraphs, shown, not compared |
| 19 | L19, met or not met beside A3 | as leaned | written: A3, also beside the body's D1 line |
| 20 | L20, `terms` in C4 and C5; A7's inner `: ` | as leaned | written as H3 left it |
| 21 | H2's 3, D2's number unused | as leaned | written: the D paragraph, renumbered when the MICS takes the section in |

*Counted* (COUNTED): 21 answers, all written: 13 by a change in the section (1, 3, 4, 5, 7, 10, 11, 12, 14, 17, 18, 19, 21), 8 standing as H3 wrote them (2, 6, 8, 9, 13, 15, 16, 20); none left out.

**By line.**

| # | Line | Added, changed or dropped | What | Ground |
| --- | --- | --- | --- | --- |
| 0 | C3 `kind` | changed | the separator `, ` between the layer's and the type's names, as every scenario writes it (the stranger, section 8) | mechanical |
| 1 | C5 `chain` | changed | the closing pointer's value in his words, "(listed)" gone; whether it dissolves, and where that stands, beside; two invoice ends closing one invoice a fork, Money's answer, beside the `closes` entries | the lead's answer 1; draft 26 at 927ac990, 5.5.4 and 5.5.3; Money draft 15 at 50dc49b6, rule 14 |
| 2 | M1 `receiver` | changed | the receipt's form, "(listed)" gone; **the comparison**, on an invoice whose `serves` names Terms: `a signer A1 names`, `the agreement's own pointer` or `neither`, shown by the client, never in a text's header, never compared | the lead's answers 4 and 5; Money draft 15 at 50dc49b6, the invoice's `payee`, rule 4 |
| 3 | M2 `refund route` | changed | no entry of rule 3 bounds it; any bound the routing cMIP's, never a line | Money draft 15 at 50dc49b6, rule 16 |
| 4 | A2 `for` | changed | also Money's `for` and `under`, once the MICS makes them common; Money's acts answered by Agreements | the lead's answer 7; Money rule 4 |
| 5 | A3 `ending` | changed | where a dissolution stands, in draft 26's words, beside; met or not met also beside the body's D1 line | draft 26 at 927ac990, 5.5.3; the lead's answer 19 |
| 6 | A6 `amount` | changed | a receipt's unit marked "(listed)": Money draft 15 gives it "in the rail's unit" | Money draft 15 at 50dc49b6, the receipt's `amount`; MO2's answer 8, not yet in Money's text (N5) |
| 7 | A7 `keepers` | changed | "the keepers' socket", draft 26's name; the identifier's form marked "(listed)" | draft 26 at 927ac990, §4.1, §4.4 case 2; encoding 3 at 927ac990, E6 (N6) |
| 8 | D3 `tasks` | changed | `Money 17`, the custody task, beside `Money 16` | Money draft 15 at 50dc49b6, task 17 |
| 9 | D5 `parameters` | changed | `no translation given` where the cMIP gives none; no fingerprint of the parameters; "(listed)" gone | the lead's answer 12 |

No line is added or dropped. Unchanged: C1, C2, C4, V1 to V5, M3, A1, A4, A5, A8, D1 (25 lines, 10 changed, 15 unchanged; COUNTED). **Paragraphs and tables**: the head names H4, the lead's note and the two texts' commits; the chain's paragraph loses "listed"; the D paragraph names the keepers' socket and the renumbering (answer 21); the blocks paragraph drops "(listed)" and gains A8 against A1 and a D group no group there names (answers 10, 11, 17, 18); the routes table's Money rows give every Money act a route at 50dc49b6, no row reading "none today" or "once Money writes it" (answer 14; Money's `text`); the routes paragraph names Money's own routes and that a Money act lacking a required `text` is not a Money act; the declarations sentence names the custody declaration; the matching paragraph gains A8 against A1, the D group shown, the comparison shown and not compared, and where a dissolution stands among the answers beside. The "No line" list is unchanged: the custody declaration, an Identity declaration, is already under "any act of Identity, or any of its fields". **Mechanical**, after the stranger's read (section 8): C3's separator; C5's separators; A6's space before the unit; A7's `none` alone where `keeper` is absent.

### 2.2 What changed from draft 1 (H3)

*One row per line added, changed or dropped, then the tables' rows and paragraphs. Each with its ground (TRACED).*

| # | Line | Added, changed or dropped | What | Ground |
| --- | --- | --- | --- | --- |
| 1 | C3 `kind` | changed | Money's act names from draft 15 (Payee pointer, Invoice, Receipt, Invoice end) | Money draft 15; "Invoices and receipts" |
| 2 | C5 `chain` | changed | Money's fields `serves`, `answers`, `closes`, `settled by`; the closing pointer written as its claim; a contest's `terms` written `contested` | the ground, section 1 and 2; DubWeb's 1 and 2; DubLaw's second batch 10 |
| 3 | M1 `receiver` | changed | from the payee pointer's `payee`, the invoice's `payee` and the receipt's `paid`; the obligation, settlement receipt, payment claim, price tag and Terms' fields gone | the ground; MO1's report, "For the header", 1 |
| 4 | M2 `refund route` | changed | the receipt's `refund route` only; the "pipeline's side" request dropped; whether it counts is Money's answer, beside | the ground; MO1's report, 2; Money rule 16 |
| 5 | M3 `your signature` | added | an invoice's line, for its reader: "you agreed to this" or "nothing you signed" | the ground, the lead's added line, by his "it can track what I agreed to and what I did not agree to" |
| 6 | A1 `parties` | changed | positions shown from 1; the spot's parameters through its D5 line | the ground's lean; DubLaw's first batch 23 |
| 7 | A2 `for` | changed | shown, not compared, on an act with no block | DubLaw's first batch 23 (F H2), as it leans |
| 8 | A3 `ending` | changed | `empty` only where the socket holds no cMIP; a cMIP's own default never labelled "by default"; dissolved or not dissolved, met or not met, the verifier's, beside | draft 26, §3.6, 5.5.3; DubLaw's first batch 23; DubWeb's 14 |
| 9 | A4 `clock` | changed | always on Terms, `none` where absent; the anchored dissolution an answer beside | DubLaw's J, 2; the ground's lean; draft 26, 5.5.5 |
| 10 | A6 `amount` | changed | one per Terms; from the invoice's and the receipt's `amount`; the unit by its Text act's `mact` | the ground; MO1's report, 3; DubLaw's J, 1; Money draft 15, "Unit" |
| 11 | A7 `keepers` | changed | always on Terms, `none` where absent; the count shown by the K9 cMIP's D5 | DubLaw's J, 2; the ground's lean on "who but not how many" |
| 12 | A8 `role` | added | which spot an assent fills, by its position | draft 26, §4.3, 5.10.2; DubLaw's first batch 23 |
| 13 | D1 `cmip` | changed | a list entry's position; an entry of `powers` carries its sort | DubWeb's 4 and 5; the ground's lean |
| 14 | D3 `tasks` | changed | the routing task written `Money 16` | the ground; Money draft 15, "Tasks handed to cMIPs" |
| 15 | D5 `parameters` | added | a socket's parameters, in the cMIP's own translation | the ground's lean on DubWeb's "who but not how many"; DubLaw's first batch 23 |

No line is dropped. **Rows and paragraphs**: the chain's table loses Money's five draft 14 rows (obligation, settlement receipt, payment claim, creditor's release, price tag) and gains three (invoice, receipt, invoice end); the routes table loses the same five and gains four (payee pointer, invoice, receipt, invoice end), the Agreements rows citing 5.2.4; the "Positions" paragraph is added; the "No line" paragraph names an invoice's `to`, a vault and a routing declaration, and every verifier's answer in draft 26's and Money draft 15's words ("ended" gone for "dissolved or not dissolved"), and drops "A vault's limits take no line in this draft" (the vault is now an Identity declaration); the blocks and the matching paragraphs say the nearest act on the route that has a block, A2 and M3 not compared, a D group matched by its cMIP, and the verifier's answers shown beside in their MIR's words. The "(proposal)" marks of draft 1 are kept in draft 1's companion, section 5, and not repeated: draft 2 marks only what it writes as the least of a choice, "(listed)". **Mechanical**: the scenarios' blocks write `signer` before `kind`, as the least form's rule 4 orders them (draft 1's scenarios wrote `kind` first). After the stranger's read (section 8), five forms said where draft 1 left them to the reader: C3's Agreements names, C4's order and its several steps, the closing pointer's place in C5, A1's separators, and how `this text` and `act` and a number match.

## 3. The seven scenarios

*Each walked as a client walks it, both sides written out: the text's header as its lines, then each act's lines as the template gives them from its fields, compared line by line. Ids are letters in brackets; no hash, key or address. A line marked "no byte today" rests on a field a layer must add (section 4). H4 walked again the scenarios whose lines changed (3.1, 3.5, 3.6, 3.7; 3.2 to 3.4 read the same) and added 3.8. All INFERRED, from the section and the fields TRACED in section 1.*

**The letters.** Identities: [S] a seller who uploads a file; [P] a payment specialist; [Y] the reader, a buyer; [X] a stranger; [V] a cMIP's creator; [a1], [a2], [a3] a band's members; [N] a venue. Keepers [q1], [q2], [q3]; a clock [c]. Specifications: [M] a media module; [L] a request rail Module (field 11 holds 0), [L2] a push rail Module (field 11 holds 1); [k1] a body's cMIP, [k2] a completion cMIP, [k3] a power's cMIP, [k4] an ending condition's cMIP, [k5] a spot's cMIP, [k9] a keepers' cMIP. Text acts: [U] and [U2] units; [W…] words. Other: [PP] [P]'s payee pointer; [W] a work hash.

### 3.1 His locked-file purchase (walked again by H4)

His order (the ledger, 09:41–09:47): the envelope's text, then the envelope; the agreement's text, then the Terms and the partner's assent; later, the buyer's acts and the services carrying out what was defined. Draft 2 adds Money draft 15's statements: an invoice by [P], serving the Terms, prepared with the text, so that it has a block (INFERRED; whether an open invoice is how a deal offered to unknown parties asks for money is under investigation by Dubsar, "Invoices and receipts", 06:38–07:02).

**The acts, in the order published:**

1. [WB], [B]: as draft 1 (the bake's text field, no byte today). [B]'s header is unchanged from draft 1 but for the order of `signer` and `kind`, and is not repeated.
2. [WT], a Text act by [S]: the agreement's words, with its header.
3. [T], Terms by [S]: parties 1 [S], 2 [P] (signers), 3 a spot, its cMIP [k5] with parameters; `body` [WT] with [k1]; `completion` [k2]; `condition` [k4]; `keeper` [q1], [q2], the K9 socket empty; `clock` [c]; `envelope` and `envelope_at` [B]; `amount` 1000 [U]. No receiver: draft 26 has no such field.
4. [AP], a Statement by [P]: kind assent, `terms` [T], `previous` none.
5. [I], an invoice by [P]: `payee` [P], `amount` 1000 [U], `serves` [T], no `to`.
6. Later: [AY], [Y]'s assent, `terms` [T], `role` the bytes' position 2 (party 3); [R], a receipt [Y] brings in from a push rail: `rail` [L2], `amount` 1000 [U], `paid` [PP] and its rail at the bytes' position 0, `answers` [I], `refund route` a rail of [L2]; [E], an invoice end by [P]: `closes` [I], `settled by` [R]; [D], [S]'s key delivery to [Y], field 0 [B], field 2 present.

```
MOR header
act 1
signer: [S]
kind: Agreements, Terms
text: this text, directly, by body
chain: envelope_at [B]
parties: party 1, signer [S]; party 2, signer [P]; party 3, spot, under [k5]
ending: conditions exist under [k4]
clock: [c]
envelope: [B]
amount: 1000 [U]
keepers: [q1]; [q2]; at how many: empty
cmip: [k1], in body
tasks: Agreements K1
cmip: [k2], in completion
tasks: Agreements K2
cmip: [k4], in condition
tasks: Agreements K4
cmip: [k5], in parties, party 3
tasks: Agreements K5
parameters: as [k5] reads them: one filling for each signer who pays the amount
act 2
signer: [P]
kind: Agreements, Statement, assent
text: through act 1, by terms
chain: terms act 1
act 3
signer: [P]
kind: Money, Invoice
text: through act 1, by serves
chain: serves act 1
receiver: [P]
amount: 1000 [U]
MOR header end
```

| Line | [WT], block 1 | [T], from its fields | Compared |
| --- | --- | --- | --- |
| C1 to C4 | act 1; [S]; Agreements, Terms; this text, directly, by body | [T]; [S]; Agreements, Terms; [WT], by `body` | the block is [T]'s; match |
| C5 `chain` | envelope_at [B] | `envelope_at` [B] | match |
| A1 `parties` | as written, from 1 | `parties`, positions 0 to 2 | match, entry by entry, the positions shown from 1 |
| A3 `ending` | conditions exist under [k4] | `condition` [k4] | match. **Beside it**, the verifier's answer: not dissolved, or dissolved; while [Y]'s filling is owed something, "not dissolved", with the reason "an open obligation is not met" (draft 26, 5.5.3, 5.10.6); never a line |
| A4 `clock` | [c] | `clock` [c] | match |
| A5 `envelope` | [B] | `envelope` [B] | match |
| A6 `amount` | 1000 [U] | `amount` 1000 [U] | match; the field's key is now written (encoding 3 at 927ac990, Terms key 22, its item 26 taken) |
| A7 `keepers` | [q1]; [q2]; at how many: empty | `keeper`; the keepers' socket absent (Terms key 20, encoding 3 at 927ac990) | match; the identifiers' form is a stand-in (encoding 3, E6; section 6, N6) |
| D groups | four, as written | the sockets of `body`, `completion`, `condition` and party 3; each cMIP's field 2 | match; D5 for [k5] only, its parameters in its translation (**no form today**: Development must add one, section 4) |

| Line | [WT], block 3 | [I], from its fields | Compared |
| --- | --- | --- | --- |
| C1 to C5 | act 3; [P]; Money, Invoice; through act 1, by serves; serves act 1 | [I]; [P]; Money, Invoice; through [T], by `serves`; `serves` [T] | the block is [I]'s; match |
| M1 `receiver` | [P] | `payee` [P] | match |
| M1, the comparison | never in a text | [I] serves [T]; `payee` [P] is party 2 of [T], a signer: `[P]; a signer A1 names` | shown, not compared |
| A6 `amount` | 1000 [U] | `amount` 1000 [U] | match |
| M3 `your signature` | never in a text | for [Y]: `serves` names [T], signed by [S]: `nothing you signed` | shown, not compared; it stays `nothing you signed` after [Y]'s assent, since [I] serves [T], not [AY] (section 6, L6) |

Block 2 against [AP] matches as in draft 1.

**The later acts** (no block; each compared with the block of the nearest act on its route that has one):

| Act | Its lines but C1 to C5, A2 and M3 | Against | Said |
| --- | --- | --- | --- |
| [AY], [Y]'s assent | A8 `role`: party 3 (Statement key 12, encoding 3 at 927ac990) | block 1, through [T]: A1's entry at party 3 | match: that entry is `spot` (the lead's answer 17) |
| [R], [Y]'s receipt | M1 `receiver` [P], through [PP], rail 1; M2 `refund route` exists, through [L2]; A6 1000 [U] | block 3, through [I] | M1: match, by the fingerprint [P]. A6: match. M2: **not in the header**; it counts, [Y] being the payer who brings it in, which is Money's answer beside (rule 16) |
| [E], [P]'s invoice end | none: C5 `closes` [I]; `settled by` [R] | block 3, through [I] | nothing compared. **Beside it**, Money's answer: settled, [R] being valid, answering [I] and meeting its amount (rule 15); never a line |
| [D], [S]'s key delivery | V5 `opens`: the media of [B] | not [WT]: [D] reaches [WB] through [B] | as draft 1: **silent** on whether [D] follows [R] |

**Where a lie would show**: words saying *pay [S] directly* over block 3's `receiver: [P]` (M1); words naming another file over `envelope` [B] (A5); words saying *one filling for anyone* over [k5]'s translation (D5); words saying *two keepers suffice* over `at how many: empty` (A7); an invoice by [X] serving [T], paid to [X], over its comparison, `neither` (M1; 3.8). **Where the template is silent**: authors; the spot's proof; what the words mean; whether [Y] owes anything (the obligation is the agreement layer's, read by [k1], answered beside A3).

### 3.2 A cMIP and its specification

As draft 1's 2.2: a Text act [X] by [V]; a Development act [SP] naming it (no byte today: the act type and its text field). Draft 2 changes the order of `signer` and `kind` only; a specification's own group holds no D5, since its act holds no socket's parameters.

```
MOR header
act 1
signer: [V]
kind: Development, specification
text: this text, directly, by the specification's text field
chain: predecessor [S0]
cmip: this act
tasks: Agreements K4
fee: 20000 millionths, paid to the creator
MOR header end
```

| Line | [X], block 1 | [SP], from its fields | Compared |
| --- | --- | --- | --- |
| C2, C3 | [V]; Development, specification | [V]; the act type to add | match; **no byte today** for C3's type |
| C4 `text` | this text, directly | [X], by the text field to add | match; **no byte today** |
| C5 `chain` | predecessor [S0] | field 8 | match |
| D1, D3, D4 | this act; Agreements K4; 20000 millionths, the creator | this act; field 2; field 7 | match |

Terms [T2] naming [SP] in `condition` carry `cmip: [SP], in condition`, its tasks, its fee, and its D5 where `condition` holds parameters. **A lie would show** where [X]'s words say *an ending condition only* and field 2 declares also `Money 16` (D3). **Silent**: the creator and the words, which take no line.

### 3.3 An agreement acting as a party in another

[A], a band's Terms: parties [a1], [a2], [a3] (signers); `powers`: one entry, sort `assent`, under [k3], with parameters; `condition` [k4a]; words [WA]. [V], a venue's Terms by [N]: parties 1 [N] (signer), 2 the agreement [A], by its root; `condition` [k4v]; words [WV]. The band assents to [V] by [SA], signed by [a1]: kind assent, `terms` [V], `for` [A], `under` [A].

[WA]'s header, its D group for the power (the rest as draft 1):

```
cmip: [k3], in powers, entry 1, sort assent
tasks: Agreements K3
parameters: as [k3] reads them: two of the three signers
```

[WV]'s header:

```
MOR header
act 1
signer: [N]
kind: Agreements, Terms
text: this text, directly, by body
parties: party 1, signer [N]; party 2, agreement [A]
ending: conditions exist under [k4v]
clock: none
keepers: none
cmip: [k1], in body
tasks: Agreements K1
cmip: [k4v], in condition
tasks: Agreements K4
act 2
signer: to come
kind: Agreements, Statement, assent
text: through act 1, by terms
chain: terms act 1
for: [A], under [A]
MOR header end
```

| Line | [WV], block 2 | [SA], from its fields | Compared |
| --- | --- | --- | --- |
| C2 `signer` | to come | [a1] | **not in the header**: who signs for [A] is decided by [A]'s power |
| C3, C4, C5 | Agreements, Statement, assent; through act 1; terms act 1 | `kind` assent; through [V]; `terms` [V] | match; the block is [SA]'s by kind, `to come`, route and `for` |
| A2 `for` | [A], under [A] | `for` [A], `under` [A] | match (a prepared act has a block, so A2 is compared). **Beside it**, the verifier's answer: valid or not valid under [k3] |

**A lie would show** where [WA]'s words say *any one of us may sign for the band* over [k3]'s `two of the three signers` (D5, in [WA]'s header); or where [WV]'s words name *[a1], [a2] and [a3]* as parties while [V]'s bytes name the root [A] (A1). [WV]'s `clock: none` and `keepers: none` are new: a person sees that [V] names neither. **Silent**: whether [k4a] keeps the band from dissolving while a party to [V], which [WA] shows only by fingerprint, tasks and [k4a]'s translation of its parameters.

### 3.4 An act that names a clock

[T4], Terms by [S]: `clock` [c]; `condition` [k4c], whose specification declares it needs a clock; words [W4] saying *for one month*.

```
MOR header
act 1
signer: [S]
kind: Agreements, Terms
text: this text, directly, by body
parties: party 1, signer [S]; party 2, signer [P]
ending: conditions exist under [k4c]
clock: [c]
keepers: none
cmip: [k1], in body
tasks: Agreements K1
cmip: [k4c], in condition
tasks: Agreements K4
parameters: as [k4c] reads them: dissolved one month after the last assent, per clock
MOR header end
```

| Line | [W4], block 1 | [T4], from its fields | Compared |
| --- | --- | --- | --- |
| A3 `ending` | conditions exist under [k4c] | `condition` [k4c] | match. **Beside it**: provisional until anchored (draft 26, 5.8.5), then dissolved or not dissolved, an act that would dissolve it counting only once anchored to [c] (5.5.5) |
| A4 `clock` | [c] | `clock` [c] | match; its form waits on draft 26 §7 |
| D5 for [k4c] | as written | `condition`'s parameters, in [k4c]'s translation | match; **no form today** for the translation |

**A lie would show** more than in draft 1: where [T4'] names no clock and its words still say *one month*, the header now reads `clock: none` beside them, a line the eye catches (DubLaw's J: "Four Terms end by a date or by one party in words alone."); and where the words say *one month* over a translation saying *one year* (D5). The refusal of a condition in time with no stated clock stays the verifier's (5.8.6). **Silent**: the anchoring itself, never a line (section 6, L15).

### 3.5 An agreement with three keepers and a K9 socket (walked again by H4)

[T5], Terms by [S]: `keeper` [q1], [q2], [q3]; beside them, the K9 socket [k9] with parameters (*two of three*); words [W5] saying *kept at three relays; two suffice*.

```
MOR header
act 1
signer: [S]
kind: Agreements, Terms
text: this text, directly, by body
parties: party 1, signer [S]; party 2, signer [P]
ending: empty
clock: none
keepers: [q1]; [q2]; [q3]; at how many: under [k9]
cmip: [k1], in body
tasks: Agreements K1
cmip: [k9], in keeper
tasks: Agreements K9
parameters: as [k9] reads them: two of the keepers named
MOR header end
```

| Line | [W5], block 1 | [T5], from its fields | Compared |
| --- | --- | --- | --- |
| A3 `ending` | empty | `condition` absent | match; a client may write *every known party, by default* beside it |
| A7 `keepers` | [q1]; [q2]; [q3]; at how many: under [k9] | `keeper`; the keepers' socket, Terms key 20 (encoding 3 at 927ac990) | match |
| D1, D3, D5 for [k9] | [k9], in keeper; Agreements K9; two of the keepers named | the keepers' socket, key 20; [k9]'s field 2; its parameters in [k9]'s translation | match, once the form exists (**no form today**: Development's) |

**A lie would show** where the words say *two suffice* over a translation saying *three of the keepers named* (D5): draft 1's "who but not how many" closed, where [k9] gives a translation. **Silent**: what a keeper's identifier is beyond encoding 3's stand-in, the identity hash of the relay's operator (E6; N6); whether the keepers hold the acts, which is the verifier's.

### 3.6 A pull-rail invoice serving an assent the reader signed, settled by a receipt and an invoice end (walked again by H4)

[WT] and [T] as in 3.1, but [T]'s text prepared with the Terms and [P]'s assent only (blocks 1 and 2, no invoice block). [Y] signed [AY], an assent to [T], `role` party 3. Then [P] signs [I2]: `payee` [P], `amount` 1000 [U], `to` [Y], `serves` [AY]. [Y] pays on [L], a request rail; [P] brings in [R2]: `rail` [L], `amount` 1000 [U], `paid` [PP], rail 1, `answers` [I2]. [P] signs [E2]: `closes` [I2], `settled by` [R2].

[WT]'s header: blocks 1 and 2 of 3.1, nothing else. The acts' sides, each compared with block 1 (the nearest act on each route with a block is [T]: [I2] through [AY], then [T]):

| Act | Its lines | Against block 1 | Said |
| --- | --- | --- | --- |
| [I2] | C2 [P]; C3 Money, Invoice; C4 through [AY], by serves, then through [T], by terms; C5 serves [AY]; M1 `receiver` [P]; A6 1000 [U] | M1: **not in the header** (block 1 holds no receiver: [T] has no such field). A6: match | C1 to C5 shown. M3, for [Y]: `you agreed to this`: [AY], which `serves` names, is signed by [Y]. M1's comparison: **none**: `serves` names an assent, not Terms (section 6, N1). The invoice's `to` [Y]: no line |
| [R2] | C2 [P]; C3 Money, Receipt; C5 answers [I2]; M1 `receiver` [P], through [PP], rail 1; A6 1000 [U] | M1: **not in the header**. A6: match | no M2: the payee brought it in and named none |
| [E2] | C2 [P]; C3 Money, Invoice end; C5 closes [I2]; settled by [R2] | nothing compared | **Beside it**, Money's answer: settled (rule 15); never a line |

**Where a lie would show**: an [I2] asking 2000 [U] (A6 not matching block 1's 1000 [U]); an invoice serving an act [Y] never signed (M3, `nothing you signed`). **Where it stops**: an [X] signing an invoice `payee` [X], `serves` [AY], 1000 [U] reads exactly as [P]'s does: M3 `you agreed to this`, A6 match, M1 not in the header for both, so the person cannot tell [X]'s invoice from [P]'s by the header; only by C2 and M1 against block 1's A1 (party 2, [P]), which the matching rule does not compare (section 6, L5). After H4 it still stops here: the comparison the lead's answer 5 adds reaches an invoice whose `serves` names Terms, and [I2] and [X]'s invoice name [AY] (section 6, N1). **Silent**: whether [Y] owes the invoice, which sits in the agreement layer ("Exactly, the obligation sits in the agreement layer.").

### 3.7 An invoice for 1M, addressed to someone who signed nothing (walked again by H4)

[X] signs [IX]: `payee` [X], `amount` 1000000 [U2], `to` [Y], no `serves`, and so, by Money draft 15 at 50dc49b6, `text` [WX], a text [X] wrote first, whose header holds a block for [IX]: `signer: [X]`, `kind: Money, Invoice`, `text: this text, directly, by text`, `receiver: [X]`, `amount: 1000000 [U2]`. [Y] signed nothing [X] made, and nothing [IX] names.

His words ("Invoices and receipts", 06:03–06:27): "I mean someone could adresss me an invoice for 1M USD, I have no reason to pay it if it sits alone"

| Line | [IX], from its fields | Against | Said |
| --- | --- | --- | --- |
| C2 `signer` | [X] | block 1: [X] | match |
| C3 `kind` | Money, Invoice | block 1: Money, Invoice | match |
| C4 `text` | [WX], directly, by `text` | [WX]'s block 1: this text, directly, by text | match |
| M1 `receiver` | [X]; no comparison: no `serves` | block 1: [X] | match |
| A6 `amount` | 1000000 [U2] | block 1: 1000000 [U2] | match |
| M3 `your signature` | for [Y]: no `serves`: `nothing you signed` | not compared | the line that answers him: the invoice sits alone |
| the invoice's `to` | [Y] | | no line: whom an act is addressed to |

**Now that Money writes the text field** (H3 walked this scenario with none): every line matches [WX], by construction, since [X] wrote both; M3 still reads `nothing you signed`, and M1 carries no comparison, [IX] serving nothing. What protects [Y] is M3 and Money rule 8 ("An invoice alone binds nobody"), never a match. **Silent**: why [X] asks, which, in his words, "sits elsewhere in a human mind or in an agreement" ("Invoices and receipts", 06:03–06:27).

### 3.8 An invoice serving Terms, paid to neither (H4)

The lead's answer 5 rests on his words on the receiver line ("The header's lines, one by one"): "Absolutely. So, impersonators have a tougher game to play". [WT] and [T] as in 3.1, the text prepared with the Terms and [P]'s assent only (blocks 1 and 2 of 3.1, nothing else). [Y] signed [AY], an assent to [T]. Then [X], whom [T] names nowhere, signs [IX2]: `payee` [X], `amount` 1000 [U], `to` [Y], `serves` [T]. It is signed by its `payee`, as Money rule 7 asks, and binds nobody (rule 8). Beside it, for the comparison's other two values: [I3], [P]'s invoice as [I] in 3.1 but made after the text, with no block; and [IA], an invoice made for the agreement (Money rule 4): `payee` [T]'s root, `for` [T], `under` [T], 1000 [U], `serves` [T].

[IX2]'s side, against block 1 (the nearest act on its route with a block is [T]):

| Line | [WT], block 1 | [IX2], from its fields | Compared |
| --- | --- | --- | --- |
| C1 to C5 | act 1, [T]'s block | [IX2]; [X]; Money, Invoice; through [T], by `serves`; `serves` [T] | shown, not compared |
| M1 `receiver` | no such line: [T] carries no receiver | `payee` [X] | **not in the header** |
| M1, the comparison | never in a text | [X] is not among [T]'s signers ([S], party 1; [P], party 2) and is not [T]'s root: `[X]; neither` | shown, not compared: the person sees `neither` before paying |
| A6 `amount` | 1000 [U] | `amount` 1000 [U] | match |
| M3 `your signature` | never in a text | for [Y]: `serves` names [T], signed by [S]: `nothing you signed` | shown, not compared |
| the invoice's `to` | | [Y] | no line |

The three invoices side by side, as a client shows them to [Y]:

| Invoice | `payee` | M1, with the comparison | A6 against block 1 | M3, for [Y] |
| --- | --- | --- | --- | --- |
| [IX2], by [X] | [X] | `[X]; neither` | match | `nothing you signed` |
| [I3], by [P] | [P] | `[P]; a signer A1 names` | match | `nothing you signed` |
| [IA], for the agreement | [T]'s root | `agreement [T]; the agreement's own pointer` | match | `nothing you signed` |

[IA] also carries A2, `for: [T], under [T]`, shown, not compared, once the MICS gives Money's `for` and `under` as common fields (the lead's answer 7); whether it counts in [T]'s name is Agreements' answer beside (Money rule 4), and [T] in 3.1 gives no power, so beside it a client shows that answer, never a line.

**Where a lie would show**: [X]'s invoice, which in 3.6 read exactly as the true one, now reads `neither` where [P]'s reads `a signer A1 names`: impersonators have a tougher game to play. **Where it stops**: the comparison says whether the one paid is among the signers, not which signer the words say to pay: an invoice by [S], `payee` [S], reads `a signer A1 names` as [P]'s does, and only the words tell them apart, Terms carrying no receiver (section 6, N4). `neither` refuses nothing: what a client does with it is its own call. A holder of a filling of party 3 who invoices reads `neither`, a filling being no signer the Terms name (N3). **Silent**: whether [Y] owes any of the three, which sits in the agreement layer.

### 3.9 What the eight show (COUNTED by the check script over sections 3.1 to 3.8)

*Counted in the scenarios' tables: the word "match" (not "not matching"); "not in the header"; "not compared", with cells reading "shown" alone. Counted in the whole scenario: "no byte today", "no form today", "no key today" and "none today".*

| | 3.1 | 3.2 | 3.3 | 3.4 | 3.5 | 3.6 | 3.7 | 3.8 | All |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| "match" | 15 | 4 | 2 | 3 | 3 | 2 | 5 | 4 | 38 |
| A line with no byte, form or key today | 2 | 3 | 0 | 1 | 1 | 0 | 0 | 0 | 7 |
| "not in the header" | 1 | 0 | 1 | 0 | 0 | 2 | 0 | 1 | 5 |
| Shown, not compared | 2 | 0 | 0 | 0 | 0 | 0 | 1 | 3 | 6 |

H3's seven counted 28, 11, 5 and 6. The keys encoding 3 now writes (Terms keys 20 and 22, Statement key 12) and Money's `text` turn four "no byte today" into matches; the lead's answer 17 turns [AY]'s A8 from "not in the header" to a match; 3.7 is now matched against [WX], by construction; 3.8 adds the comparison, shown.

## 4. What each layer's rewrite must add

*One row per field or rule; nothing written in any MIR. Draft 1's rows brought by H3 to draft 26 at 6e9f0723 and Money draft 15 at d0f77ae1, and by H4 to draft 26 at 927ac990 (with encoding 3 at the same commit, for keys) and Money draft 15 at 50dc49b6; a row marked **written** is in the text named. Each with the entry or reading it rests on (TRACED).*

| Layer | What | For | Rests on |
| --- | --- | --- | --- |
| Envelopes | A field of the bake naming its text, by act id | C4 of a bake; the route | "The envelope follows its text …" (09:54–09:58) |
| Envelopes | The encryption key read as Identity's: no text, no route | the route | the lead's answer 5 (29 November, 11:55) |
| Envelopes | The vow leaves the layer: no route to add | the route | "The header's lines, one by one", 10:36–10:38 |
| Envelopes | Its acts' routes, and how a verifier answers an act whose fields reach no text, or whose route runs through an act not held | every route | the lead's answer 10 (11:55) |
| Money | The text field, naming its text by act id, with the MICS's common fields, on the payee pointer. **Written**: `text`, required (Money draft 15 at 50dc49b6) | the route | MO1's question 12, the lead's answer (30 November, 13:40) |
| Money | The same field on an invoice with no `serves` (draft 1's row for an obligation whose field 4 is absent). **Written**: `text`, where `serves` is absent (50dc49b6) | the route | the same |
| Money | A route for a receipt with no `answers`. **Written**: `text`, where `answers` is absent (50dc49b6) | the route | "Every act links to a text"; the lead's answer 14 |
| Money | A payment names the Terms it read. **Written**: rule 13, the receipt naming the invoice, the invoice naming the Terms or the assent | C4, C5 | Money draft 15, rule 13 |
| Money | Who receives for an agreement. **Written**: rule 4, a payee pointer made for an agreement, its `payee` the agreement's root; Terms carry no receiver | M1 | Money draft 15, rule 4; draft 26, §4.2 |
| Money | ~~A refund route on the pipeline's side~~: **dropped**, the receipt's `refund route` alone | M2 | the ground, section 1; the lead's earlier answer giving it to the payment cMIP |
| Money | ~~The price tag's route~~: **gone** with the tag | the route | Money draft 15 |
| Money | The vault's grammar. **Written**: the routing task (16) and its declaration, in Identity's slot; the custody task (17) and its declaration beside it (50dc49b6) | none: no line; D3 where a cMIP declares either task | Money draft 15, rules 3 and 5, tasks 16 and 17 |
| Money | Its acts' routes, and how a verifier answers an act that reaches none (MO1's "For the MICS", 2). **Written**: every Money act has a route (the line closing "The data each act carries"); an act lacking a required `text` is not a Money act, so none is left to answer (Money's report, "no longer reached") | every route | the lead's answer 10 |
| Agreements | An optional amount field in Terms. **Written**: draft 26, `amount` (§4.2, 5.9.2); its key, Terms key 22, in Money draft 15's form (encoding 3 at 927ac990, item 26 taken) | A6 | "Terms carry the price, in Money's terms" (09:59–10:01) |
| Agreements | A key for the keepers' socket beside `keeper`. **Written**: Terms key 20 (encoding 3 at 927ac990, item 15 taken); the name "the keepers' socket" in §4.1 and §4.4, its naming in §4.2 the lead's P17 answer, not yet in the text | A7, D5 | the lead's answer 9 (11:55) |
| Agreements | A key for `closing_pointer`. **Written**: Terms key 21 (encoding 3 at 927ac990, item 14 taken) | C5 | draft 26, §7 |
| Agreements | The receiver leaves Terms. **Written**: draft 26's §4.2 has no receiver; Terms key 10 retired, never given again (encoding 3 at 927ac990, section 2; P17's row b) | M1 | "`receiver` and Control move to Money" (01:03–01:04) |
| Agreements | Its acts' routes. **Written**: draft 26, 5.2.4 (a Terms act directly by `body`, a Statement through `terms`; no text reached, invalid; a route through an act not held, unchecked) | every route | the lead's answer 10 |
| Agreements | A key for the assent's `role`. **Written**: Statement key 12, counted from 0 (encoding 3 at 927ac990, item 25 taken) | A8 | draft 26, §7 |
| Development | A Development act type naming its specification's Text act, by act id; a socket names that act, whose route reaches the text | the route; C3; C4; D1 | "A specification is a Text act, named by its id"; the lead's answer 2 (11:55) |
| Development | Task references for draft 26's tasks K1 to K5, K7 and K9 in field 2's numbering | D3 | Development draft 12's table lists tasks 1 to 15 of the older texts |
| Development | Tasks 16, the routing task, and 17, the custody task, in the table (the next free numbers; the MOR lead's note on MO2's eleven, "Tasks 16 and 17") | D3 | Money draft 15, "Tasks handed to cMIPs"; MO1's "What waits on the codemeister" |
| Development | The form in which a cMIP's specification gives the translation of its parameters, which D5 writes; until then, `no translation given` (the lead's answer 12) | D5 | the ground's lean on "who but not how many" |
| Development | A verifier counts a cMIP only for the tasks it declares | D3's limit held by the verifier | the lead's reading in "The header's lines, one by one", a cMIP in the header, to check |
| Development | Its acts' routes, and how a verifier answers an act that reaches no text | every route | the lead's answer 10 |
| The MICS | This section, as one section for every MIR | the whole | "The header's form is the MICS's" (23:40) |
| The MICS | The matching paragraph under "Client conformance", and one component in the freeze test suite | the matching | "A mismatch is the client's call" (10:02–10:03) |
| The MICS | The template whole in the MICS; each layer's rewrite states its acts' routes | the routes | the lead's answer 10 |
| The MICS | The forms of a keeper's identifier and a clock's identifier: for a keeper, the relay's own identifier, which Identity and Envelopes are to give, encoding 3 writing 32 bytes, the identity hash of the relay's operator, as a labelled stand-in (E6); for a clock, still open (draft 26, §7) | A4, A7 | draft 26, §7; encoding 3 at 927ac990, E6 |
| The MICS | A route for the report block's act, once the block is written | the route | draft 26's report, "For the other texts" |
| The MICS | `for` and `under` as fields common to every layer, and the text field with them (Money draft 15, "Open technical parameters"; MO1's question 12) | A2 on Money's acts (the lead's answer 7: once the MICS makes them common); the routes. Money draft 15 at 50dc49b6 writes `for`, `under` and `text` as its own until then | MO1's report, "For the MICS", 1; MO2's report, "For the MICS", 1 |

**Counted** (COUNTED): 31 rows: Envelopes 4, Money 9, Agreements 6, Development 6, the MICS 6; of them 13 marked written (H3: 6), 2 dropped or gone. Written since H3: Money's three `text` rows, its routes and the custody task (Money draft 15 at 50dc49b6); Agreements' four keys and the retired key 10 (encoding 3 at 927ac990). Money's report's eight rows for Money are all here: added 2 (the payee pointer's `text`; the invoice's), written 2 (rule 13; rule 4), not added 1 (the pipeline's refund route), gone 1 (the price tag's route), given to the routing cMIP 1 (the vault's grammar), no longer reached 1 (a verifier's answer for an act with no route); this table adds the receipt's `text` (the lead's answer 14). The act types of the routes table: 11 (Envelopes 4, Money 4, Agreements 2, Development 1); 4 with no route today (the bake, the encryption key, the vow, the specification), of which the encryption key's and the vow's are not added; none with no route in one case (H3: 2, now each by `text`).

## 5. The parked items

*Each as the ground leans unless it runs against his test, then left and listed (TRACED to the ground, section 2, and the inbound files).*

| Item | Written or listed | Where, or why |
| --- | --- | --- |
| A socket's parameters, by the cMIP's translation, never the header's own | written | D5; its form, Development's (section 4); what is written where a cMIP gives none, listed (L12) |
| The power's sort as a line | written on D1 | D1's form, `, sort` and the sort; a line of its own not added (L13) |
| Positions from 0 in the bytes, shown from 1 | written | "Positions" paragraph; A1, A8, D1, M1 |
| The closing pointer's line as its claim | written, in draft 26's words | C5's form; the lead's example "closes agreement X" not used (L1) |
| "contested" where a contest stands | written | C5's form, a contest's `terms` entry (L2) |
| A6's key first; one amount per Terms | written: one per Terms | A6; the key is the codemeister's (encoding 3, item 26) |
| A7 and A4 always, `none` where absent | written | A4, A7, "always on Terms" |
| DubLaw's first batch 23: a line for a socket's parameters | written | D5 |
| 23: "anchored" as a line | **listed** | runs against his test: no byte of the act holds an anchoring; the verifier's answer, beside A4 (L15) |
| 23: which spot an assent fills | written | A8, from draft 26's `role` |
| 23: a named cMIP never labelled `empty` | written | A3's form |
| 23: positions from 0 | written, shown from 1 | as the ground leans, against DubLaw's and DubWeb's "from 0" |
| 23: A2 shown, not compared, on an act with no block | written | the blocks and matching paragraphs |
| 23: `resolves` apart from the chain in C5 | **listed** | C5 already writes each entry after its field's name; a line of its own is a choice (L16) |
| DubLaw's second batch, I 6's first half: an `authors` line | written: no line | "No line", as "No authors line" (11:50) |
| DubWeb 1, the closing pointer | written | as above |
| DubWeb 2, a contest's C5 | written | as above |
| DubWeb 3, the parameters' line | written, as the ground leans | D5 in the cMIP's translation; DubWeb's fingerprint of the parameters not written (L12) |
| DubWeb 4, the power's sort | written | D1 |
| DubWeb 5, D1's form for list entries and a party's position | written, positions shown from 1 | D1, "Positions" |
| DubWeb 6, a later act's `cmip` line | written | matched against the block's group whose D1 names the same cMIP (L11) |
| DubWeb 12, `for` on a resolve of two endings | written: nothing to change | A2's form shows `for` the agreement's root `under` its own Terms, as draft 26, 5.12.4, writes the resolve |
| DubWeb 14, the notice's empty line | written | A3: "by default" for an empty socket only, never for a cMIP's own default (draft 26, §3.6) |
| Development: fingerprint, tasks, fee, each checked present | written | D1, D3, D4, all three in draft 1; task 16 added to D3 |

## 6. What the section writes as the least of a choice

*Each mark "(listed)" in the section, and each stop the scenarios found; for the MOR lead in the report's "What needs a choice", with the scribe's lean there. Nothing chosen here.*

- **L1.** The closing pointer's C5 entry is written in draft 26's words, `claims no longer valid, and that it once existed`, not the lead's example "closes agreement X": `closes` is the invoice end's field in the same line, and his words are "no longer valid" and "it once existed".
- **L2.** A contest's `terms` entry is written `contested`; its `relies_on` entries stay `relied on`, as draft 26, 5.13.2, says what a naming there means.
- **L3.** A payee pointer's `previous` is read as the payee's own line and is no C5 entry, as `prev` and `previous`.
- **L4.** A receipt's `paid` names an act, not an identity: M1 shows the identity whose pointer or vault it names, then `through` that act, so that it can match an invoice's `payee`.
- **L5.** Terms carry no receiver (draft 26), so an invoice made after the text has its M1 compared with a block that holds none: not in the header, for the true payee and for an impersonator alike (3.6).
- **L6.** M3 is written for a reader, so never in a text; it reads the signer of the act `serves` names (C2): an assent made for the reader under a power, and Terms the reader assented to but did not sign, read `nothing you signed` (3.1). Its name, `your signature`, is the scribe's.
- **L7.** Money's acts carry `for` and `under` (Money draft 15, rule 4); A2 is not written from them.
- **L8.** A receipt settles an invoice where it moved at least its amount (Money rule 15); the header compares amounts by value, so a receipt for more shows not matching.
- **L9.** A6's unit is shown by its Text act's `mact` (Money draft 15, "Unit"); draft 1 wrote `mspec`, and Development draft 12 names a unit by spec hash (MO1's question 13, Development's rewrite).
- **L10.** An act with no block is compared with the block of the nearest act on its route that has one, read from the lead's answer 8 for a route of two steps (an invoice through an assent to Terms).
- **L11.** A later act's D group is compared with the block's group whose D1 names the same cMIP.
- **L12.** D5 writes the cMIP's own translation; the form in which a specification gives it is Development's to add, and what D5 writes where a cMIP gives none is not chosen; DubWeb's fingerprint of the parameters is not written.
- **L13.** The power's sort is written on its D1 line, not as a line of its own.
- **L14.** A receipt with no `answers` (a payment answering no invoice, Money rule 13) has no route to a text.
- **L15.** "Anchored" as a line (DubLaw's first batch 23) is not written: no byte of the act holds it.
- **L16.** `resolves` apart from the chain (DubLaw's first batch 23) is not written as a line of its own.
- **L17.** A later assent's A8 is compared with a block that holds A1, not A8: always "not in the header" (3.1).
- **L18.** A later act's D group for a cMIP no block names (a K7 kind of a Statement that would dissolve the agreement) is always "not in the header" (the stranger, 3c).
- **L19.** Met or not met is the body's cMIP's answer (K1), shown beside A3, which translates `condition`; where `condition` is empty, it stands beside a line that does not name the cMIP that gives it (the stranger, 3f).
- **L20.** As in draft 1: C4 and C5 both name a Statement's `terms`; A7's value holds `: ` and `; ` inside a `name: value` line (draft 1's proposal P7) (the stranger, 3d and 3e).

**Answered.** L1 to L20 and H2's question 3 are answered by the MOR lead's note on H3's twenty-one (pull request 515), the lead's, to check: L5 against H3's lean, the others as leaned; written as section 2.1 says. They stay above as H3 listed them.

**H4's list.** *What H4 writes as the least of a choice, marked "(listed)" in the section, or a stop the scenarios found; for the MOR lead in the report's "What needs a choice", with the scribe's lean there. Nothing chosen here.*

- **N1.** The comparison reaches an invoice whose `serves` names Terms, as the lead's answer 5 words it. An invoice serving an assent (3.6) gets none, so [X]'s invoice serving [Y]'s assent still reads as [P]'s does, and an invoice serving nothing (3.7) has no Terms to compare with.
- **N2.** The comparison's values are the note's words: `a signer A1 names`, `the agreement's own pointer`, `neither`. "A1" is a line's number, which people read as `parties`, and the MICS may renumber the lines (H2's question 3).
- **N3.** A `payee` that names an agreement the Terms name as a party (not the Terms' own root), or the holder of a filling of a spot, reads `neither`: the note names signers and the agreement's own pointer only. Whether the agreement's own pointer counts (Money rule 1) is Money's answer, not the comparison's.
- **N4.** The comparison says whether the one paid is a signer, not which signer the words say to pay (3.8: [S]'s invoice and [P]'s read the same). It is never written in a text's header, which is written from the invoice's bytes and holds M1 without it, and never compared, as M3.
- **N5.** A6 shows a unit by its Text act's `mact`; Money draft 15 at 50dc49b6 gives a receipt's `amount` "in the rail's unit". MO2's answer 8 (the rail Module's answer states the amount in a unit named by act id, worded so in the receipt's row) is not yet in Money's text.
- **N6.** A7 shows each keeper "in the form the encoding fixes": encoding 3 at 927ac990 now fixes 32 bytes, the identity hash of the relay's operator, labelled a stand-in until Identity and Envelopes give a relay its own identifier (E6). Whether A7 shows it as that operator's `mid`, and how the label shows, is not written.
- **N7.** An invoice that carries both `serves` and `text`, or a receipt both `answers` and `text` (allowed, MO2's answer 6, not yet in Money's text): the routes table reads `text` only where the other is absent, so C4 shows the route by `serves` or `answers`, and `text` takes no line.
- **S1.** The stranger's: the matching rule is stated twice, in "Blocks" (for an act with no block) and in the matching paragraph, which may drift apart; H4 brought both to the same words. Whether one should point to the other is not written.

## 7. The check (stage 3, H4)

*By the check script, run outside the repository from the scribe's scratchpad, on the three files as committed after the stranger's fixes; results COUNTED. H3's check is in this file's history at 565b793d.*

| Check | Result |
| --- | --- |
| Each of the twenty-one written, or listed with its reason | pass: 21 of 21 found by their wording in the section; none listed instead; no "(listed)" left on an answered item |
| Every line traces to a field of draft 26 at 927ac990, Money draft 15 at 50dc49b6 or a text named at its version, or to a "must add" row | pass for 23 of 25; **2 explained**: C3's `type` is the act's inside, field 1, which Envelopes draft 12 names "type" without a field name (its "Inside": "Everything else: type, pointers, payload."); D5 names no field, resting on draft 26's "One cMIP per socket, with its parameters" (§3.1) and Development's "must add" row for the form |
| No line the "no line" list names | pass: no line is named for any item of the list, and the list is word for word as H3 left it |
| No line with no byte behind it | pass but D5, explained as above |
| Every quotation word for word, typos included | pass: every quoted span of 20 characters or more (section 6, companion 191, report 8; cut at " … ") found in `docs/decisions.md` on main or in the text it is cited from (the lead's notes, draft 26 and its report, encoding 3, Money draft 15 and its report, Envelopes and Development, draft 1, draft 2 as H3 left it) |
| Nothing forbidden | pass: no web or onion address, number address, port, email, signing word or bech32 string; no personal name of the repository's commit authors (checked, not printed); no line ending in a space, no tab. Hexadecimal hashes cited: in this companion 4 (the two texts' sha256, as H3's and H4's ground cites them), in the report 3 |
| Nothing else touched | pass: only `docs/header/header-section-draft-2*` differ from 565b793d; draft 1's files untouched |
| The standing check: no human word used as a core term in the section's lines | listed, not failed: in the template and the least form, *payee*, *paid* (Money's fields), *receiver*, *refund route* (line names, from his words), *price* (draft 26's word for `amount`), *payer* (rule 16), *you*, *your*, *agreed*, *signed* (M3), *closes* (Money's field), *contested* (his word), *claims* (the closing pointer's claim), *none*, *empty* (absence and an empty socket), and, new in H4, *neither* and *the agreement's own pointer* (the comparison, the lead's note's words), *no translation given* (D5, the lead's answer 12) and *custody* (Money's task 17, on D3). None names what acts amount to; each is for the lead to see |

## 8. The stranger's read (stage 3, H4)

*A fresh agent, given the section alone (no ledger, no companion, no prompt) and two scenarios as bare acts and fields: an invoice serving Terms, paid to [X], whom the Terms name nowhere; a new agreement whose first act carries a closing pointer to an old one. Summarised here, the scribe's wording (INFERRED from its report). H3's stranger is in this file's history at 565b793d.*

**It wrote both sides of both scenarios** from the section's words. For the invoice: the text's two blocks as 3.8 has them, and [X]'s invoice shown to [Y] as `receiver: [X]; neither`, not in the header, the amount matching, `nothing you signed`; [P]'s invoice as `receiver: [P]; a signer A1 names`. It found the two invoices alike on every compared line and told apart only by lines shown, not compared, which is what the lead's answer 5 asks. For the closing pointer: `chain: closing_pointer [T0], claims no longer valid, and it once existed`, every line of both blocks matching, and beside the entry whether it dissolves [T0] and where that stands, as the verifier's.

**Fixed in the section, needing no choice** (each as the scenarios already wrote it):

| Where it stopped | Fix |
| --- | --- |
| A6: no separator between the value and the unit | a space, then the unit's `mact` |
| C5: no separator after a field's name, nor between entries | after the field's name and a space, entries separated by `; ` |
| C3: no separator between the layer's and the type's names | separated by `, ` |
| A7 with no keeper: whether the socket's part is still written | `none` alone; the keepers' socket is then absent too (draft 26, §4.1) |

**Stops needing a choice, listed** (section 6 and the report): an invoice serving Terms its reader assented to reads `nothing you signed` (L6, answered as leaned); a filling's holder paid reads `neither`, as a stranger (N3); signer and payee are never compared on an invoice with no block, the comparison being shown only (L5, the lead's answer 5; N4); the matching rule is stated twice, in "Blocks" and in the matching paragraph, which may drift apart (S1). **Not a fault**: the reference of "(listed)" to the companion, which the stranger did not have; the D lines' values, which need each cMIP's specification; the forms of "Written for people", which are the MICS's; whether a named signer's assent carries `role` (draft 26: only in an assent that fills a spot); C1 shown and not compared, as the section says of the line opening a block; the specification's route, a "must add" row; the words beside the closing pointer, which the matching paragraph gives as "in the words of the MIR that gives it".

*End of the companion. The scribe's sessions H3 and H4; a proposal; nothing here is decided.*
