# The ground for Money, the fourth layer's part of the MIR

*The MOR lead (Machine, allegedly), 11 December 2026, 21:50. For the scribe's window, which writes the prompt. One session: **Opus 5.5**, not Fable: Money was redrafted this month (draft 15, five passes), so this is a fitting of a recent text into the document and a trim, not a first draft ("Yes, I rather have fable dream and verify and opus do the work"). One stranger after it, a fresh Opus 5.5, on the MIR so far and the part alone. It runs after Identity's fourth pass (I4), on the document that pass leaves. Every reading here is the lead's, to check, unless it is his line from the ledger. The prompt opens with the wish: "We’re working towards a final draft."*

## What is written

The part of the MIR for Money, layer 3, written into `docs/mir/MIR.md` after Envelopes' part, on pull request 571's branch. Its source is Money's draft 15 at 6fda2ee4 on pull request 509's branch (`docs/money-redraft/`, 298 lines, about 5,100 words, with its companion and report), which stays as the record. Draft 14 on main is the older record. In the same session, each line of the frame and of the three parts before it that waits on Money is confirmed or corrected, and each is listed.

## The rule it is written by

His: "Yes, the core documents should only state the bare minimum. Dubsar can then cook documents that explore how the building blocks can be used. Only the sockets matter, and all that goes with it in terms of answers and format, and…" And of commentary: "It’s not a tutorial on how to use Mor. It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it". What Money's rules decide is not changed and nothing is added, save what his lines below ask; the rest is said once, in the frame's words.

## Money in his words, which the part keeps

Three statements: an invoice ("pay this"), a receipt (the rail's confirmation brought into MOR; it may answer an invoice or stand alone), an invoice end. "Invoices simply say: pay this. A receipt states via the module that it has been paid." An invoice is settled or not; the obligation sits in the agreement layer, and an invoice alone binds nobody. Parts of a debt are several invoices. Two pots, the flow (signing key) and the vault (chain key). A gift is a receipt answering nothing; an unnamed giving skips MOR.

## What changes, each on his line

1. **`serves` is widened** ("Ok, widen it"; the ledger, 10 December): an invoice's `serves` names the act of Agreements that makes the invoice due, with no list of kinds.
2. **Money needs no reliance** (the ledger, 11 December, "Disowning stays in Identity; relying moves to Agreements": "I struggle to see where the rely would be needed."; "So, the dispute is the agreement and all that follows"). Money shows its links, a receipt answering an invoice, an invoice serving an act, and answers **shown** of what rests above; **disputed** is Agreements' word and never Money's. The session confirms, and says in its report, that no rule of the part makes a receipt depend on a pointer its owner later disowned: draft 15's rule 5 has "A receipt to the entry the receiver's chain showed at payment counts."
3. **A rail that splits is Module business** ("I don’t see why the core should deal with this in the texts."): nothing is written.
4. **`for` and the link to a text** are the frame's and Envelopes' now (the frame's §4; Envelopes' part, `for` at inside key 11): draft 15 wrote them "as Money's fields until the MICS gives them"; the part cites them and does not define them again.
5. **Identity as it now is:** no succession, no witness act, no reliance; the vault, the routing declaration and the custody declaration sit in the declarations slot and change only with the chain key, by a rotation (Identity's rule 31; "Yes, it does match."). Every citation of Identity follows the part as I4 leaves it. Where Identity's end (I4) bears on a payee pointer or a vault, the session reports what the rules already decide, and writes nothing new.
6. **The header's Money lines** (three, in the header's draft 2 at e60cc942 on pull request 433's branch) are written into this part, the frame holding only the common lines (the lead's answer 3 to the audit of the MICS).

## What the bare minimum takes out

"How to read this MIR", "Where Money touches Agreements" as a section of explanation (the direction rule in the frame says it once), every reason beside a rule, the walk of a refund, the history of draft 14: to the part's companion or the record. Rule 17's last paragraph on who may see receipts, and its "before signing" and "nowhere to pay" lines, are read against his test for commentary and against "client conformance", and the session says of each whether it is a rule, an included commentary, or the companion's.

## One commentary the lead expects to pass his test, to check

The flow changes with the signing key, so a taken signing key can point the flow elsewhere until the owner rotates (the compromised-client audit, PR 575, F9 and F16). The specs say that. What they could mislead a builder into is building protection for the flow somewhere else, when the protocol already has the other way: the vault, which only the chain key changes. One sentence, marked included commentary, beside the rule on the two pots. The session writes it or says why it fails the test.

## Words and answers

The answers are the frame's closed list. The rail's four words (valid, invalid, pending, unknown) stay the rail Module's, kept apart, as the frame has them. "At payment" and "as the chain stood for that payment" (five places): the session says, for each, what shows that order to a verifier (the rail's proof, the rotation's kept ancestry, an anchoring), and reports any place where nothing does; it writes no "time" and no "clock". "Version" (five places) is the pointer's counter of new acts, read as Identity's part reads it for routes, and reported.

## Tasks

Payment (6), conversion (7), routing (16), custody (17), by the frame's one numbering, each in the frame's table form: its one question, what it accepts, what it produces, whom it makes you trust. The split is no task of Money's. The numbers 18 to 24 are Agreements'.

## What is still open, listed and not settled here

Money has no encoding yet: draft 15 leaves the keys of the three statements, of the payee pointer and of the two declarations' kinds as "the encoding's". The part lists them as open, exactly, in one place, for the codemeister's turn; it does not invent numbers. The payment commitment stays an open parameter; Envelopes' part kept its anchoring sentence "to check" until this part says whether it is needed: the session says.

## What the session reads

The MIR as I4 leaves it; Money's draft 15, its companion and its report at 6fda2ee4; the header's draft 2 at e60cc942; Agreements' draft 26 at 3d887056 for what it reads of Money; the ledger and its gathering; the principles; the audit of the MICS (PR 567), its rows on Money; the compromised-client audit (PR 575), its point 3; the Control research (PR 553), its two for Money; the three Dubs' stand-in rows that name Money; the lead's answers (`docs/lead/notes/2026-11-30-answers-mo1.md`, "MO5's six", and the notes of 10 and 11 December).

## What it returns

The part in `MIR.md`; the companion's section; a report as the other parts' were: what changed and on which line of his, what was taken out and where it went, the waiting lines confirmed or corrected, the answer words or the stop, the citations that change in Agreements' text, the open encoding list, the counts before and after, sections for the codemeister, the header and the Dubsar Suite, and questions in one batch, each with its lean and the principle line that settles it, those only he can answer set apart and not leaned on. Where writing the part exposes a flaw, the session stops at it and names it plainly.
