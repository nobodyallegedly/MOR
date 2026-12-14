# The MIR: report of the fourth closing pass, session C4

*The scribe's, 14 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from de8175e9 (C3's last commit; C3's report is in this file's history there). Commits: f6522c0 (stage 1, the nineteen), dc09cce (stage 2, part two), 5426594 (stage 3, the dry pass), and the commit that carries this report (stage 4, the check). Only `docs/mir/` was touched: `MIR.md`, `MIR-companion.md` (its §13, added) and this file. The work follows `docs/lead/notes/2026-12-14-answers-his-reading.md` on main, in its three parts and in that order; his words are quoted from the ledger at bbb5b62b only.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

His two warnings, quoted, kept where they stand, at the head of Agreements' part and in the frame's §8; part three did not move them: "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

## In plain words

He read the nineteen sentences the MOR lead had marked as his to read, and said of each: keep, cut, or this wording. Each is now in the MIR as he accepted it, and its mark is gone. His three sentences quoted inside the rules went to the companion. Then the dry pass: every sentence that said why, told history, repeated another rule, or named who wrote it went to the companion, word for word, beside the rule it stood at. No rule moved: the counts of rules and of MUST, MUST NOT, SHOULD and MAY are the same before part three and after it. Part one, placed as written, changed two counts: one MUST fewer (item 13) and one stated cost fewer (item 9); both are said below. The MIR went from 61,336 words to 58,932; the companion from 66,050 to 73,782. Nothing was decided.

## THE NINETEEN

Line numbers are the MIR's at de8175e9 (before) and after this pass. Each mark "to check: Nobody, allegedly's to read" on these lines is gone. What each line held before is in the companion, 13.1, word for word.

| # | Where | Before | After | As placed |
| --- | --- | --- | --- | --- |
| 1 | The frame, §6, what no cMIP may break | 80 | 80 | the guarantee ends "until it is settled within the rules and the agreement of those involved (Agreements, rule 5.12.10)"; the clause on the contest's cMIP gone |
| 2 | The frame, §7, the commentary on the header | 117 | gone | out of the MIR; the companion keeps the reason and his line (§12; 13.1) |
| 3 | Identity, Owner's stated cost | 191 | 189 | stays as written; mark gone |
| 4 | Identity, rule 52's stated cost | 757 | 755 | the note's four sentences |
| 5 | Text, rule 6 | 921 | 915 | second sentence in the note's wording; beside it, "*For implementers:*" names the bidirectional controls (§2) and the words the Terms' route finds (Agreements, 5.2.2); the MUST kept, its reach the same |
| 6 | Envelopes, §5, anchoring | 1285 | 1277 | the first sentence ends at "the anchoring Module" |
| 7 | Money, M1's comparison | 1432 | 1424 | stays; mark gone |
| 8 | Money, M4 | 1435 | 1427 | stays; mark gone |
| 9 | Money, rule 4 | 1463 | 1455 | the stated cost gone; the note's two sentences in its place, ending "The core specifies no single way."; the sentence before it kept |
| 10 | Money, rule 11's stated cost | 1510 | 1502 | the note's sentence; "such a payment" tied to the rule's words by "(one on a rail whose field 13 does not hold the purpose)", the rule's second bullet; the rule unchanged |
| 11 | Money, §5, and every task table | 1549 (and 810, 927, 1280, 1551, 1931) | 1541 (tables at 806, 921, 1272, 1543, 1925) | the column "Whom it makes you trust" gone from all five tables, to the companion (13.2), his sentence at its head; Money's attribution sentence gone with it; the frame's §6 no longer lists whom a task makes you trust; kept in a rule: Identity's task 3, "one cMIP per protocol, and clients opt in to the protocols they support", said nowhere else, now in that task's own cell; Money's task 6 (the trusted party, rule 10) already said by rules 9 and 10 and the task's "Produces" |
| 12 | Agreements, `for`; the frame, §4 | 1777; 45 | 1767; 45 | the note's sentences; the retired-key note and the codemeister's line kept in the format section; the frame's "An act of Identity never carries `for` (Identity)." cut |
| 13 | Agreements, 5.6.4 | 1875 | 1865 | the note's three paragraphs, as paragraphs inside the numbered item (the document's form "- **5.6.4** **…**" kept); outcomes below |
| 14 | Agreements, 5.5.2(e)'s stated cost | 1862 | 1852 | stays; mark gone |
| 15 | Agreements, 5.8.1's stated cost | 1884 | 1878 | ends "naming one single keeper is naming that risk" |
| 16–17 | Agreements, 5.8.5 | 1888 | 1882 | rewritten as what a verifier does, opening with the note's two sentences; the cost once; its last sentence to the companion as DubLaw's point (13.1); outcomes below |
| 18 | Agreements, 5.12.10 | 1912 | 1906 | the last sentence in the note's words, the same words as item 1; the attribution at the rule's head, which waited on his reading, gone to the companion |
| 19 | Development, rule 3's commentary | 2096 | gone (rule 3 at 2088) | out, to the companion whole (13.1); rule 3 unchanged |

**Item 13, outcome by outcome.** Before: (a) an act counting through `for` only through Terms since dissolved counts if made before the dissolution, not after, "the dissolution standing where 5.5.3 says"; (b) "A verifier MUST answer from knots (5.13), **as shown**"; (c) it counts where acts enough to dissolve are shown after it; (d) shown after them: **not valid**, naming 5.6.4; (e) for an ending by the anchoring: its place shown only by its own anchoring (5.8.5), **as anchored**; (f) not anchored: **not shown** as counting, **as anchored**, "with the reason that it is not anchored to the anchoring the Terms name"; (g) only where nothing shows their order, **not shown**, "and nothing more". After: (a) carried, without "the dissolution standing where 5.5.3 says" and without naming `for`; (b) carried as "A verifier answers", **without the MUST**; (c) and (d) carried ("naming this rule"); (e) carried; (f) carried, without the **as anchored** qualifier on that answer and with the reason shortened to "that it is not anchored"; (g) carried, without "and nothing more". **Not carried:** the MUST (MUST 71 → 70); the explicit pointer to where 5.5.3 places a dissolution; the qualifier and the longer reason of (f); the closing "and nothing more".

**Items 16 and 17, outcome by outcome.** Before: Terms MAY name an anchoring; one anchoring for every reader, party or not, qualified as anchored, and for a filling its own Terms' anchoring; a Statement names its Terms' anchoring; an act that would dissolve counts only once anchored (5.5.5); an act's place against the anchoring only by its own anchoring, and one not anchored not shown as placed; a cMIP reads only the Terms' anchoring (5.8.6); provisional until anchored: **not shown** "for them as anchored", reason "not yet anchored", nothing counts, an obligation **not shown**, then read from their anchoring, an act made while provisional counted from the later of the two anchorings; a reader's own keeper or anchoring answers only as that reader's; no answer, or two contradicting, **unchecked**, not as shown; what an act is anchored on is the Module's, how identified the task's; "Three things hold of it, and no more"; the cost, and "An act's anchoring shows that it existed by a point: …never that it was made after one". After: each of these carried, as what a verifier does, but: "Three things hold of it, and no more" (its closing "and no more") is not carried; the provisional answer is **not shown** with the reason, without "for them as anchored"; "a cMIP … reads" is now "a verifier gives a cMIP … the anchoring the Terms name and no other"; the cost once, "the parties choose that wait by naming an anchoring"; the last sentence left for the companion. MAY 1 → 1, no MUST.

**Part one's effect on the counts.** MUST 71 → 70 (item 13, as written); MUST NOT, SHOULD, MAY unchanged; stated costs 14 → 13 (item 9, as written); included commentary 13 → 11 (items 2 and 19); rules, numbered rules, task rows and header lines unchanged.

## Part two

**C3's nine** ("What needs a choice" in C3's report): the session's leans, all, as the MOR lead's note says; the ninth moot, the commentary it bore on having left (item 2). No line changed for them. Recorded in the companion, 13.3.

**His three sentences quoted in the MIR's text**, each "In his words: …", each now in the companion, 13.3, beside its rule, with its ledger entry; each rule says what it said without it:

- The frame, §4, `text` (line 47 at de8175e9): "The link is compulsory, how it is delivered, directly or indirectly may vary" ("Every act links to a text", 27 November).
- Identity, §4.7, the end (line 719): "That’s all that MOR1 sees, plus a pointer to the other protocol." ("The transfer is an end, one way; the pointer while alive is a link", 11 December).
- Money, rule 11, the payer (line 1497): "Agreed. It need a Mor identity tied to it" ("The payer is a MOR identity tied to the payment", 12 December).

## PART THREE: WHAT MOVED

57 passages left the MIR (a sentence, a clause or a chapter's head), about 1,763 words: the frame 7, Identity 8, Text 6, Envelopes 13, Money 7, Agreements 2, Development 14. Every one is in the companion, 13.4, under its chapter and its rule, word for word, with what stands now where a sentence was cut down. By kind: his words quoted outside the warnings, 4 (the frame's §1 twice, its §3, Money's §1; the definition of included commentary and the naming of Envelopes and the envelope kept in the MIR, dry); history ("draft n called this", "given by draft 12", retired numbers' past), 24; a reason, 8; a repeat of another rule, a citation kept where a reader needs one, 14; the six chapters' heads (their sessions, drafts and moves, and attributions), 6; where a rule is written, 1. The six chapters' heads keep their reading conventions only: how § and rule numbers are cited, and that rules keep their drafts' numbers; the sessions, the drafts they were written from and the moves made are in the companion.

**The frame.**

- §1, Purpose: his words quoted. Left whole. Companion, 13.4, The frame.
- §1, "Included commentary": his words quoted; the definition kept, dry. Cut down; what stands is given there. Companion, 13.4, The frame.
- §3, the six layers: his words quoted; the naming kept, dry. Cut down; what stands is given there. Companion, 13.4, The frame.
- §5, the last bullet: history. Cut down; what stands is given there. Companion, 13.4, The frame.
- §6, "The tasks": history. Cut down; what stands is given there. Companion, 13.4, The frame.
- §6, the table, row 8, 9, 10: history. Cut down; what stands is given there. Companion, 13.4, The frame.
- §6, the table, row 12 to 15: history. Cut down; what stands is given there. Companion, 13.4, The frame.

**Identity.**

- the head: history and attribution. Cut down; what stands is given there. Companion, 13.4, Identity.
- §1, Purpose: repeats the frame, §2 and §3. Cut down; what stands is given there. Companion, 13.4, Identity.
- §3, "Types defined by Identity": history. Cut down; what stands is given there. Companion, 13.4, Identity.
- rule 22: a reason, repeating rule 17. Cut down; what stands is given there. Companion, 13.4, Identity.
- rule 51: repeats the homeless procedure, step 4. Left whole. Companion, 13.4, Identity.
- §4.9, after "The objection and absence statement checks": a reason; what it shows is the definition of an objection (§2). Left whole. Companion, 13.4, Identity.
- §4.10, "The escape endorsement": a reason. Cut down; what stands is given there. Companion, 13.4, Identity.
- §5, the paragraph after the table: a reason. Cut down; what stands is given there. Companion, 13.4, Identity.

**Text.**

- the head: history and attribution. Cut down; what stands is given there. Companion, 13.4, Text.
- §1, Purpose: a reason. Cut down; what stands is given there. Companion, 13.4, Text.
- §1, Purpose: repeats the frame, §3, §4 and §7; Text, §3. Left whole. Companion, 13.4, Text.
- §1, Purpose: repeats the frame, §4 and §7, and Text, §3 (no header line). Left whole. Companion, 13.4, Text.
- §2, "Unchecked": history. Left whole. Companion, 13.4, Text.
- §4.1, after rule 13: repeats the frame, §7 (the least form, item 6). Left whole. Companion, 13.4, Text.

**Envelopes.**

- the head: history and attribution. Cut down; what stands is given there. Companion, 13.4, Envelopes.
- §1, Purpose: repeats the frame, §3. Left whole. Companion, 13.4, Envelopes.
- §2, "Invalid": history. Left whole. Companion, 13.4, Envelopes.
- §2, "Not an Envelopes act": history. Left whole. Companion, 13.4, Envelopes.
- §2, "Unchecked": history. Left whole. Companion, 13.4, Envelopes.
- §3, "Types defined by Envelopes": history. Cut down; what stands is given there. Companion, 13.4, Envelopes.
- §4.7: repeats the frame, §2. Cut down; what stands is given there. Companion, 13.4, Envelopes.
- §4.7: repeats Identity, rule 12. Left whole. Companion, 13.4, Envelopes.
- rule 16: repeats rule 6. Left whole. Companion, 13.4, Envelopes.
- rule 23: says where the rule is written, not what it is. Left whole. Companion, 13.4, Envelopes.
- rule 24: repeats §3. Left whole. Companion, 13.4, Envelopes.
- §4.12: a reason. Left whole. Companion, 13.4, Envelopes.
- §4.12: repeats §4.3. Left whole. Companion, 13.4, Envelopes.

**Money.**

- the head: history and attribution. Cut down; what stands is given there. Companion, 13.4, Money.
- §1, Purpose: his words quoted. Left whole. Companion, 13.4, Money.
- rule 2, the stated cost: a reason (the cost kept, in one sentence). Cut down; what stands is given there. Companion, 13.4, Money.
- §5, after the paragraph on rail Modules: repeats rule 13. Left whole. Companion, 13.4, Money.
- §6, the keys: history. Left whole. Companion, 13.4, Money.
- §6, the declarations' kinds: history. Left whole. Companion, 13.4, Money.
- §6, the vault entry: history. Cut down; what stands is given there. Companion, 13.4, Money.

**Agreements.**

- the head: history and attribution. Cut down; what stands is given there. Companion, 13.4, Agreements.
- §3, "Not an Agreements act, invalid, or not read": history. Cut down; what stands is given there. Companion, 13.4, Agreements.

**Development.**

- the head: history and attribution. Cut down; what stands is given there. Companion, 13.4, Development.
- §1, Purpose: repeats the frame, §3. Left whole. Companion, 13.4, Development.
- §2, "Not a Development act": history. Left whole. Companion, 13.4, Development.
- §2, "Unchecked": history. Left whole. Companion, 13.4, Development.
- §2, the paragraph after the answers: history; the rule kept, dry. Cut down; what stands is given there. Companion, 13.4, Development.
- §2, the paragraph after the answers: history. Left whole. Companion, 13.4, Development.
- §3, "Kinds", row 3: history. Cut down; what stands is given there. Companion, 13.4, Development.
- §3, after the table of kinds: repeats the table and "Numbers never reused"; history. Left whole. Companion, 13.4, Development.
- §3, "A media type": history; repeats the table of kinds. Left whole. Companion, 13.4, Development.
- §3, "The MIR's fingerprint": history and a reason. Cut down; what stands is given there. Companion, 13.4, Development.
- §3, the header lines, after the table: history. Cut down; what stands is given there. Companion, 13.4, Development.
- rule 19: history. Left whole. Companion, 13.4, Development.
- rule 26: a reason. Cut down; what stands is given there. Companion, 13.4, Development.
- §5: history; repeats the frame, §6. Cut down; what stands is given there. Companion, 13.4, Development.

**Kept, and listed: where the scribe could not tell a reason from a rule.** These stay in the MIR as they stand:

- The frame, §1: "Its promise is not “nobody can take unfairly” but “nobody can take unseen”" and the quotation after it, unattributed ("The record becomes an evidence and accounting layer: …"): what MOR is, or why.
- The frame, §7, matching: "The check protects the reader of a text another's tool wrote; where one taken client writes the text, its header and the act, they match, and the check sees nothing.": a reason, or a cost not labelled as one.
- Identity, rule 20: "The core decides alike on the same evidence and does not promise the same evidence; completeness and freshness are the market's."
- Identity, rule 24: "A home's acceptance conditions can refuse the owner as well as a thief. Where a condition depends on a device the owner may lose, … can mean losing the identity: …": a cost not labelled as one.
- Identity, §4.12: "How often homes publish summaries, and which homes audit which, is left to the homes and the market. The core defines only the acts, and the yes-or-no checks."
- Text, rule 5: "These are client warnings, not validity rules: text in every script, mixed as people need, stays valid." and why the joiners are never warned about.
- Text, rule 10: "The list is fixed, so it cannot change with Unicode."
- Envelopes, rule 13: "the field's two bad shapes get one answer, which needs nothing but the act."
- Money, rule 10: "as with card and bank rails", an example inside a rule.
- Money, rule 13: "That is how a payment names the Terms it read."
- Agreements, §1: "No rule needs a particular server, platform or software author to remain for an agreement to be left: …"
- Agreements, 5.2.2: "The Text act comes first: Terms can name only an act that already exists, and naming it by its act id is all that this asks of them."
- Every purpose clause inside a rule ("so that …", "since …" where it binds the rule's reach), as a class: Identity rules 17, 51 and 56; Envelopes §3 ("How it fits together"), rules 8 and 20; Text rule 2; the frame's §2 (the tags); and the like.
- The numbering notes that carry a past: "Rules keep draft n's numbers" in each head; "Rule 8 is not written (the companion)" and the other unwritten rules; "D2's and D4's numbers are not used"; the retired keys of Agreements' formats; the vectors' `SPEC_DRAFT_26` (the codemeister's).

## The commentaries kept

Eleven passages are marked *included commentary* after the pass (thirteen before it): part one took out two (the frame's §7, item 2; Development's rule 3, item 19); part three moved none. Each kept one, read against his test word for word ("It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it"), with the solution it warns against and the protocol's other way:

| Where | The solution it warns against | The protocol's other way |
| --- | --- | --- |
| The frame, §1 | (not a commentary: the definition of the mark) | — |
| The frame, §8, the warning | using Agreements bare, as a rule book | a cMIP, always (his warning, kept where it stands) |
| Identity, §2, chain key | keeping the chain key in a client, beside the signing key | a separate key Module (rule 32) |
| Identity, §4.7, the end | an end used to say where else the holder is, or to pass anything to another person | a link (rule 14); an agreement |
| Envelopes, §4.3 | adding a recipient to a sealed container, or moving a capsule | a key delivery, or a new container |
| Envelopes, §4.7 | a merged feed of an identity's content expected from the core | the outbox routes per scope; a relay's service or a cMIP above the core |
| Envelopes, §4.8 | an author's claim or share built into the bake | Agreements, beside the work |
| Money, rule 2 | a protection built beside the flow against a taken signing key | the vault and the routing declaration, changed only by the chain key (rule 3) |
| Agreements, the head, the warning | using Agreements bare | a cMIP, always (his warning, kept where it stands) |
| Development, a client (kind 10) | a mark of the client inside acts, read as proof | the references, above the core; publishing a client gives it a name only |
| Development, rule 26 | trusting a build and a list of fingerprints signed by the same author | a text anyone can read and hash, recomputed by each client |

The lead's ledger line names three of these as read against the test at the closing pass (the two keys, the end, the warning); the others are the scribe's reading, listed for the lead. The chain key's commentary repeats rule 32; it is kept because the lead names it, and set out under "What needs a choice".

## The costs

Thirteen passages are marked *Stated cost* (fourteen before; item 9 replaced one, as written), each once:

- Identity, §2, Owner (line 189): whoever holds both keys is the owner (item 3, as written).
- Identity, rule 13 (574): a thief holding the signing key and the inbox.
- Identity, rule 52 (755): a single home and no auditors (item 4, four sentences, as written).
- Envelopes, §4.3 (1183): a recipient may show what it was given.
- Envelopes, §4.12 (1266): a thief holding the signing key and the encryption key; its second sentence, the reason, now in the companion.
- Money, rule 2 (1445): a thief and the flow; its first sentence, "MOR stops at what it can compute.", now in the companion; one sentence.
- Money, rule 11 (1502): two receipts of such a payment (item 10, as written).
- Money, rule 12 (1506): a push rail's public proof.
- Agreements, §3, an identifier (1631): two relays of one operator.
- Agreements, §3, the pair (1682): until the vectors move.
- Agreements, 5.5.2(e) (1852): the default ending condition (item 14).
- Agreements, 5.8.1 (1878): the keepers and one single keeper (item 15).
- Agreements, 5.8.5 (1882): the parties choose that wait by naming an anchoring (items 16 and 17).

## The guard

| Count | de8175e9 | After part one | After part two | After part three |
| --- | --- | --- | --- | --- |
| Rules (Identity 49, Text 14, Envelopes 27, Money 17, Development 22) | 129 | 129 | 129 | 129 |
| Numbered rules of Agreements | 49 | 49 | 49 | 49 |
| MUST (MUST NOT apart) | 71 | 70 | 70 | 70 |
| MUST NOT | 37 | 37 | 37 | 37 |
| SHOULD | 22 | 22 | 22 | 22 |
| MAY | 62 | 62 | 62 | 62 |
| Table rows (tasks, types, kinds, header lines, fields), by first cell | 161 | 161 | 161 | 161 |
| *Stated cost* | 14 | 13 | 13 | 13 |
| *Included commentary* (the word, the frame's definition included) | 13 | 11 | 11 | 11 |
| *Client conformance* | 22 | 22 | 22 | 22 |

Part three changed no count. Part one's two changes are items 13 and 9 as written (above). The script refused any part-three edit whose old and new text differed in MUST, SHOULD or MAY; every rule number, numbered rule of Agreements and table row present before is present after, in the same order, none added.

## The marks remaining

The codemeister's alone: Identity, §6 (the shorter kept-ancestry proof: "to check: the codemeister's to write, in a session of its own"); Envelopes, §3 and §6 (the bake's field 9, "its number the scribe's", "the codemeister's to confirm"); Development, §3 and §6 (fields 14, 15 and 16, kinds 9 and 10: "the scribe's, the codemeister's to confirm"; C5's word `implements`: "the scribe's word", "the codemeister's to confirm"); Agreements, §3 and §6 (the one move of bytes and the vectors, "handed to the codemeister"). No mark "to check: Nobody, allegedly's to read" remains (18 before). The document's head (line 3) still names the scribe's sessions F1, F2 and C1: listed below, not moved.

## What was removed

Nothing that left the MIR in this pass is lost: every sentence is in the companion, §13, word for word, beside its rule. Listed as such:

| What left the MIR | Where it is |
| --- | --- |
| The nineteen's earlier wordings, each mark, item 2's and item 19's commentaries, the cost item 9 replaced, 5.8.5's last sentence | the companion, 13.1 |
| The column "Whom it makes you trust", sixteen cells, and Money's sentence on it | the companion, 13.2 |
| His three sentences quoted "In his words" | the companion, 13.3 |
| 57 passages of part three | the companion, 13.4 |

Removed from the MIR and not in the companion: none.

## Would not move without asking

1. **The document's head** (line 3): it says "this head stays until the freeze", and names "the scribe's sessions F1 and F2" and "the scribe's session C1". Left as it is; the check's "the scribe's: 0" fails on it alone, besides the codemeister's marks.
2. **Agreements' head, the warning's paragraph** (line 1567): after the warning, a sentence the scribe wrote repeats 5.12.10 and keeps "a contest may follow, whose cMIP says how it is settled (task 23)", the clause item 1 and item 18 took out elsewhere. The warnings stay where they stand and part three does not move them; the sentence is left.
3. **"In the words of Nobody, allegedly"** twice, in the two warnings (the frame, §8; Agreements' head): his warnings, kept.
4. **Development, §6** (the key-exchange specification): "(the ledger, 6 December, “The post-quantum door: not specified yet”)", a pointer to the ledger. Left.

## Flaws found

1. **Item 13, as written, drops a MUST.** "A verifier MUST answer from knots" becomes "A verifier answers from the order the acts show": the rule's obligation on a verifier is no longer marked MUST. MUST 71 → 70. Placed as written, reported.
2. **Item 13 and items 16–17 drop small parts of what the sentence decided**: the qualifier **as anchored** on the not-shown answer (5.6.4) and on the provisional answer (5.8.5); "the dissolution standing where 5.5.3 says" (5.6.4), so that "the acts that dissolve the agreement" no longer points to where 5.5.3 places a dissolution (the later of the acts that meet the condition and the ground for the last obligation met); "and nothing more" (5.6.4) and "and no more" (5.8.5). Placed as written, reported.
3. **Item 4** drops the cost's citation of §4.11 ("Re-homed without audit"), where the rule it states the cost of is written; **item 5** drops "as an escape, in that plain-text view", the visible mark's form. Neither changes a verifier's answer; reported.

## What needs a choice

For the MOR lead, one batch, each with a lean and the principle line it rests on:

1. **5.6.4's MUST.** Item 13's wording drops the MUST the rule had; the note's guard says part one changes no count. Lean: restore it in the second paragraph, "A verifier MUST answer from the order the acts show (5.13), **as shown**", the note's words otherwise. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
2. **The two qualifiers and the pointer** (flaw 2). Lean: restore **as anchored** on the two not-shown answers and "(the dissolution stands where 5.5.3 says)" in 5.6.4's first paragraph; leave "and no more" out, since the rule now lists what a verifier does. Principle: "Agreed. Whatever the verifier can do alone is always best."
3. **The warning's paragraph in Agreements' head** (would not move, 2). Lean: at the next pass, end its last sentence with item 18's words, "It stays disputed until it is settled within the rules and the agreement of those involved; a contest may follow.", the two warnings and their quotation untouched. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
4. **The document's head** (would not move, 1). Lean: leave it until the freeze, as it says. Principle: "Nothing is ever updated, it’s new acts."
5. **The chain key's commentary** (Identity, §2), which repeats rule 32. Lean: keep, as the lead's ledger line names it among those read against the test. Principle: "It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it" (his line on commentary, in the ledger).
6. **Identity's task 3 cell**, "one cMIP per protocol, and clients opt in to the protocols they support", kept in the task's own cell when the trust column left. Lean: keep. Principle: "Are you creating rules for exceptions that are covered by logic?"
7. **Item 10's tie**, "(one on a rail whose field 13 does not hold the purpose)". Lean: keep. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
8. **Text rule 6's note**, marked "*For implementers:*", a label the MIR had not used: it sets the rule's reach, so it is part of the rule, not commentary. Lean: keep. Principle: "Agreed. Whatever the verifier can do alone is always best."
9. **The sentences kept and listed** (could not tell a reason from a rule, part three above). Lean: keep all. Principle: "Are you creating rules for exceptions that are covered by logic?"

**His alone, set apart, no lean:** none.

## The check

By script (in the scribe's scratch, not the repository), on `MIR.md` after the pass against the file at de8175e9:

- The nineteen: each placed, its line before and after in the table above; the eighteen marks "Nobody, allegedly's to read": 18 → 0. Pass.
- "In his words" in `MIR.md`: 3 → 0. Pass.
- "the MOR lead's": 20 → 0. "Nobody, allegedly's to read": 18 → 0. "the scribe's": 17 → 9: the codemeister's marks (6) and the document's head (3: two naming the sessions F1, F2 and C1, one saying whose the codemeister's marks are; not moved: would not move, 1). Pass but the head, explained.
- "Whom it makes you trust": 5 → 0. Pass.
- "Included commentary": 13 → 11, each kept one listed with its justification. Pass.
- Rules, MUST, MUST NOT, SHOULD, MAY: the same before and after part three; part one's effect: MUST −1 (item 13). Pass, part one's effect stated.
- Every passage moved listed with its place in the companion (57; 13.4). Pass.
- The forbidden words: clock, time, MICS, MIP, collective, succession, xtype, void, "disputed by", "judge" (of anything), `envelope` as a field, `envelope_at`: 0 each, before and after. Pass.
- Every answer word in §5: the answers the new sentences use (not shown, as shown, not valid, unchecked, as anchored, disputed) are the frame's. Pass.
- No word defined twice: the bold words defined in more than one list (the answers each part lists; "Length bounds" in the §6s) are the same before and after; 155 bold definitions before and after. Pass.
- Citations across chapters ("Chapter, rule n", "Chapter, §n", "Chapter, task n", "Agreements, 5.n.m"), by script: 579 before, 556 after, all resolving. Bare citations inside a chapter: 359 before, 345 after; the script leaves six unresolved after (nine before), each a list after a chapter's name or "Envelopes' rule 30", each resolving by hand. Pass.
- The seven chapters' cuts canonical by `text::check`, cut as rule 26 says, by a scratch crate on `mor-core`: all seven, and the whole text. Pass.
- Every rule, numbered rule, task row and header line present before is present after; none added. Pass.
- The marks remaining: the codemeister's alone, and the document's head (above). Pass but the head.
- Nothing forbidden: no key, signing word, address, onion address, port, access detail, personal name or nickname; no line ends in a space; no tab. Pass.
- Only `docs/mir/` touched (`MIR.md`, `MIR-companion.md`, this report). Pass.

## The counts

The whole MIR: 339,866 bytes, 2,182 lines, 61,336 words (`wc`) before; 326,000 bytes, 2,174 lines, 58,932 words after. The companion: 376,067 bytes, 1,849 lines, 66,050 words before; 420,218 bytes, 2,029 lines, 73,782 words after (§13 added).

| Chapter | Words before | After part one | After part two | After part three | Bytes before | Bytes after |
| --- | --- | --- | --- | --- | --- | --- |
| The frame | 6,206 | 6,154 | 6,138 | 5,990 | 33,671 | 32,411 |
| Identity | 13,602 | 13,560 | 13,545 | 13,303 | 76,831 | 75,089 |
| Text | 2,512 | 2,479 | 2,479 | 2,313 | 14,223 | 13,104 |
| Envelopes | 7,922 | 7,866 | 7,866 | 7,557 | 43,980 | 41,913 |
| Money | 6,772 | 6,675 | 6,663 | 6,403 | 37,136 | 34,964 |
| Agreements | 17,259 | 17,034 | 17,034 | 16,852 | 94,839 | 92,422 |
| Development | 7,071 | 6,978 | 6,978 | 6,522 | 39,173 | 36,084 |

Words by chapter are counted by splitting on white space: the whole 61,344 before, 60,746 after part one, 60,703 after part two, 58,940 after part three (`wc` gives 61,336 before and 58,932 after). Bytes are the cuts of rule 26.

## The hashes

Computed last, after every other edit of `MIR.md`, by a scratch crate calling `Spec::mir_file_hash`, which gives C3's `f1e9bc5e…cd5a` on the file at de8175e9:

- Tagged, by `Spec::mir_file_hash`: `06b7cc3736d2965691fdfec8028b276993c35a9943a800c4e1e1488091ea32e5` (before: `f1e9bc5ea91ba15489ca3182878912ed0b239ca6da5775630ab23e4180b6cd5a`).
- Plain sha256 of `docs/mir/MIR.md`: `648ea4abd413f138e72f07ee32d1cf1187d8f7986e9a0e5fc7d40a996eb467c1` (before: `c4f563e324b899c3f56d9b7426c8a0055f0afdeb29b7f56feefdbca020b58572`).
