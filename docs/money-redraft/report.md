# Money, draft 15: the report of the fifth pass

*The scribe's session MO5, 8 December 2026, on branch `claude/money-draft-15-udhm0j` (pull request 509) from dd767d96. For Nobody, allegedly, and the MOR lead. A record of work: nothing in it is a decision. Draft 14 stays LATEST by `spec/README.md`. The ground is the MOR lead's, to check: `docs/lead/notes/2026-12-08-ground-for-the-three-passes.md`, its MO5 section (five items) and "Not in these passes"; `docs/lead/notes/2026-11-30-answers-mo1.md`, its section "MO4's seven"; `docs/lead/notes/2026-12-08-answers-evening-of-2-december.md`, DubPay's five, 3 and 5; the Control research (pull request 553, open), its 8.1, items 6 and 7, and the MOR2 research (pull request 558, open), its question 4, read only, findings. Agreements draft 26 was read at d6bc1337 only (pull request 292). His words are quoted from `docs/decisions.md` on main. The fourth pass's report is in this file's history, at dd767d96; the third pass's at 31cdcbf0; the second pass's at 50dc49b6; the first pass's at d0f77ae1.*

**The wish** (Nobody, allegedly, 26 November, 16:46): "We need to change the current wish to updating the core after the findings"

**His warning** (28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

## In plain words

The fourth pass left seven questions. The MOR lead answered them, and two of the answers change the words of a rule. Rule 5 now checks that the entry a receipt says it paid is the entry the rail's proof shows money reached. Rule 1 now says that two first pointers of one identity, neither naming a predecessor, are a fork. Rule 9 now says that a Module whose proof shows no entry is no rail Module, just as it already said of a proof that shows no amount. The word "clock" leaves the MIR's one line that carried it: draft 14's kind 1 is now named "the anchoring declaration". The companion walks a refund as an ordinary invoice and receipt. It adds one line each on four points: settled is Money's answer and met is Agreements'; the knot between a receipt and its invoice is all that Money keeps of the old accounting; an agreement's first pointer is the power's cMIP's to accept; and a stolen key is a stated cost. No item was stopped. For the two rule changes, the reading on which each was written, and the other reading, are given below for the lead to hold. No new decision of his is in this pass, and none was asked.

## What MO5 changed

One row per item, by the ground's numbers. The companion's section 0 has every item with its ground.

| Item | What changed | Where | State |
| --- | --- | --- | --- |
| 1, MO4's 1 | "a Module whose proof shows no amount, or no entry, is no rail Module" | rule 9 | written |
| 1, MO4's 2 | "and the entry the rail Module's answer states (rule 9) is the one `paid` names" | rule 5, first condition | written (the readings, below) |
| 1, MO4's 3 | no change to rule 7; "invalid on Money's own fact of who signed" in scenario 3.10, both variants | the companion | written; the second variant's wording already MO4's |
| 1, MO4's 4 | "(or both naming none)"; rule 4 stands for an agreement's pointers | rule 1 | written (the readings, below) |
| 1, MO4's 5 to 7 | no change, listed: rule 11's equal footing; "pointer entry" for either pot; "read by nothing in this MIR" | none | no change |
| 1, MO4's own | rule 9's "and the entry it reached" | rule 9 | already written (MO4) |
| 2 | the refund paid against an invoice, `serves` naming the act that makes it due, which names the receipt refunded; the bare receipt to a refund route answering nothing; settled Money's and needing the invoice end, met Agreements' | the companion, 3.12 and section 1 | written; no field, no rule |
| 3 | "Draft 14's kinds were 0, the vault, and 1, the anchoring declaration." | open technical parameters | written |
| 4 | an agreement's first pointer the power's cMIP's, rule 1 giving the line; the knot the whole of what Money keeps of the old accounting | the companion, section 1 | written; no rule |
| 5 | the stolen key, a stated cost | the companion, section 4 | written; no field, no rule |

**The sentences, before and after:**

- **Rule 1, before:** "Two pointers naming the same predecessor are a **fork**:" **After:** "Two pointers naming the same predecessor (or both naming none) are a **fork**:"
- **Rule 5, before:** "the rail Module its `rail` names is the one named by the rail or vault entry its `paid` names;" **After:** "the rail Module its `rail` names is the one named by the rail or vault entry its `paid` names, and the entry the rail Module's answer states (rule 9) is the one `paid` names;"
- **Rule 9, before:** "a Module whose proof shows no amount is no rail Module." **After:** "a Module whose proof shows no amount, or no entry, is no rail Module."
- **The kinds, before:** "Draft 14's kinds were 0, the vault, and 1, the clock." **After:** "Draft 14's kinds were 0, the vault, and 1, the anchoring declaration."

**The stop rule, item by item (the scribe's).** For each of MO4's 2 and 4, the scribe weighed whether the item changes what the rule decides, and not only its words. Neither was stopped. Both readings are given here for the lead to hold.

- **MO4's 2.** *Reading written:* a receipt is "a rail Module's proof that money reached a pointer entry", and `paid` is "the pointer entry paid". A receipt whose `paid` names an entry the proof does not show reached was never proof of that entry. Rule 11's "the entry the rail Module's answer shows paid (rule 5)" already presumed rule 5 read it. *The other reading:* taken literally, the old rule 5 let such a receipt count wherever `paid` passed its three conditions. MO4 called the clause one that "changes what rule 5 checks". The lead answered "As leaned", reading it as what the rule already meant.
- **MO4's 4.** *Reading written:* rule 1's chain runs "from version 1". Two version-1 pointers for one `payee` stand at its one start, neither replacing the other, and that is what a fork is. *The other reading:* the old words gave two such pointers no answer, since "the latest" chooses between neither. The words now give them one: a fork, shown to the owner. The stranger found that rule 1's "a client uses the last pointer before the fork" then has no pointer to use (question 1).

Sizes by `wc -l` and `wc -w`: the MIR goes from 298 lines and 5101 words to 298 and 5124; the companion from 321 and 9378 to 354 and 11029. Against dd767d96 (`git diff --numstat`), the MIR gained 4 lines and lost 4, and the companion gained 42 and lost 9. Rules: 17, unchanged, no number moved. Act types: 4. Declarations: 2. Tasks: 4 (6, 7, 16, 17). Fields: unchanged.

## For Agreements

1. **What Money cites at d6bc1337:** §5.6, 5.9.2 (its quoted sentence found word for word), K1, K3, and K8 among the numbers no longer given. Each stands as cited. Whether P20 moves any of them is for the next Money pass to check at the commit P20 leaves.
2. **The refund** is walked as a payment against an invoice whose `serves` names the Statement that makes it due (the decision or the contest), which names the receipt refunded (scenario 3.12). Whether that obligation is met is K1's answer, and K1 may read the refund's receipt itself.
3. **Settled and met:** Money's settled needs the invoice end; Agreements' met may be answered from a valid receipt (P20's ground, 3).
4. **An agreement's first pointer:** the cMIP of the power that reaches Money's payee pointer says which pointer it accepts, and Money's rule 1 gives the line from it. Rule 4 is unchanged.
5. **Order:** Money names no anchoring. A payment's place in order is the anchored Statement's, in Agreements (P20's ground, 2).
6. **Money's companion, section 4,** still says "a clock, or an ending condition that waits, pays it", taking the lead's reading in draft 26's companion, 7.4. It is to be brought to P20's wording once P20 rewrites 7.4.

## For the header

1. No line of Money's text that the header translates changed. Rule 9's widened disqualifier and rule 5's clause ask for no line.
2. **The refund:** no new line. M3 shows `serves` naming a Statement, the same as any served act.
3. "The anchoring declaration" names draft 14's kind only as history. It is no field and needs no line.
4. **As MO4 listed:** the companion's scenarios still name the header's draft 1 lines at 96bd525e.

## For the MICS

1. `for` and `text` as common fields; the direction sentence for every layer; "shown" as the answer word for what rests above. All as MO4 listed.
2. **"Counts" beside "valid":** rule 5's "counts for nothing" is not one of the core's words, though rule 15 folds rule 5 into valid (the stranger; question 5).
3. **The MICS's own lines** on a clock and on good faith. The MOR2 research reads the MICS's good-faith line as already putting the loss on the owner where nothing is anchored; that is the MICS pass's to word without "clock".

## For Development

1. **Task 11** still reads "a proof it existed at a point on a named clock". This is listed in the ground's "Not in these passes" for Development's rewrite.
2. **What a rail Module's rule states:** an amount and an entry, each now a condition of being a rail Module (rule 9). Development draft 12's profile and its fields 11 and 13 say neither (MO4's list, 1).
3. **Tasks 16 and 17, and the unit's kind:** as MO4 listed.

## What waits on the codemeister

1. The keys of the three statements and of the payee pointer, `for` and `text` included; no key for `under`.
2. A6's key.
3. Confirming tasks 16 and 17.
4. The routing declaration's kind and the custody declaration's kind.
5. Whether draft 14's kind 1, the anchoring declaration, is retired and never reused.
6. The vault entry's form without its limit.
7. Claim key 8.
8. The form in which a rail Module's rule's answer carries the amount and the entry it reached (rule 9), where the profile's output is encoded (with Development).

## What needs a choice

**For the MOR lead, one batch, each with the scribe's lean.**

1. **Rule 1's fallback when both pointers name none.** Rule 1 says "a client uses the last pointer before the fork". When the fork is at version 1 there is no such pointer, so no pointer counts until the owner's rotation decides it (Identity rule 33), and rule 17's "nowhere to pay" applies (the stranger). *Lean:* no change; the case is covered by logic. Principle: "Are you creating rules for exceptions that are covered by logic?"
2. **The definitions' fork.** The definitions still say "two acts naming the same predecessor", while rule 1 now adds "(or both naming none)". *Lean:* no change; rule 1 says it where it applies, and draft 26's 5.7.2 has the same parenthesis in its own place. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
3. **Rule 11's third bullet beside rule 5's new clause.** Rule 5 now voids a receipt whose `paid` differs from the answer's entry, so the bullet "the entry the rail Module's answer shows paid (rule 5) decides" can no longer decide between two receipts that both count (the stranger). *Lean:* no change; the bullet says whose payment it is, and rule 5 now gives it its ground. Principle: "Are you creating rules for exceptions that are covered by logic?"
4. **The invoice's `serves` row and the refund.** The row reads "Terms, or an assent (Agreements)", but the refund's `serves` names a Statement (a decision or a contest). *Lean:* no change; Money reads the act id as a fingerprint and the kind is said for the reader (MO3's 4), so nothing Money decides turns on it. If the row's words were widened, that would be a choice of words his principles do not make: **marked for the lead to hold.**
5. **"Counts" and "valid."** Rule 5's "counts for nothing" is not one of the core's answer words, while rule 15 lists rule 5 among the rules that make a receipt valid (the stranger). *Lean:* no change in this pass; it is the MICS's, beside "shown" (For the MICS, 2). Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
6. **"Clock" in the companion.** Section 4's line follows draft 26's companion, 7.4; the history tables keep draft 14's names. *Lean:* the history tables stay as they are, and section 4's line follows P20's wording in the next pass. Principle: his "No such thing as a clock on MOR. There is anchoring."

**For Nobody, allegedly: none in this pass.** Only question 4's widening, if the lead leans to it, is one his principles do not answer.

## The check

By script (kept in the scratchpad, outside the repository), run on the final files: 28 of 29 lines pass. The one failure is a false hit of the script's own (the companion's times of day, such as "06:03", matched its port pattern), checked by hand.

1. **Every item written, already written or stopped:** **pass**. MO4's 1, 2 and 4 are found in the MIR by their wording. MO4's 3 is found twice in the companion, and rule 7 is unchanged. MO4's 5 to 7 are listed. Rule 9's "and the entry it reached" was already written. The kinds line is found. Scenario 3.12, the three lines of section 1, the stolen key in section 4, and the rule map's sentence (2.4) are all found. Stopped: 0.
2. **"Clock" absent from the MIR:** **pass**, 0 matches, case ignored.
3. **Every rule cited exists at the version named:** **pass**. Draft 15's own 17 rules. Identity 16, rules 4, 6, 7, 31 and 33. Envelopes 12, rules 9, 11, 14, 15 and 23. Text 11, rule 14. Development 12, rules 6, 8, 9 and 15, and task 11, Anchoring, which the companion now names. Agreements draft 26 at d6bc1337 (sha256 976f7ffd… verified): §5.6, 5.9.2 with its quoted sentence, K1, K3, and K8 among "K6 and K8"; the companion's 5.1.2, 5.5.3, 5.6.1, 5.6.4 and §4.2.
4. **His words against the ledger, typos included:** **pass**. The MIR's three lines of his and "pay this"; the companion's new quotations of his ("No such thing as a clock on MOR. There is anchoring.", "I’d remove all mention of clock, where needed refer to anchored via the module or something similar", "Protect the unknown parties", "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it"); and this report's wish and warning. Each is found word for word in `docs/decisions.md` on main. The lead's answers ("Widen, as leaned", and the rest) are found in his notes.
5. **No "debt", "credit", "gift", "tip", "Owed", "Ended" or "Credit" as a core term:** **pass**. The MIR has 0 uses. The companion's uses are at lines 95, 98, 99, 101, 102, 140, 146, 161, 175, 178 and 236; each is a quotation of him, a ledger entry's title, draft 14's wording, or the line saying they are no core terms. The new text adds none: the refund scenario says "answers nothing", not the ledger note's word for it.
6. **No `under` in the MIR:** **pass**, 0 uses as a field. The word "under" appears as prose in lines 30, 92, 186, 270, 279 and 284 ("under a cMIP", "under the source").
7. **Nothing forbidden:** **pass**. No key, signing word, address, port, access detail, URL, email, personal name or nickname. The only long hex strings are this report's hashes. No line ends in a space.
8. **Only `docs/money-redraft/` touched:** **pass**. Two files changed against dd767d96 before this report, three with it.

**The standing check**, against his "please, use my language, it was precise for a reason, to avoid falling in traps..." and "core speaks core". Read: every bold term, field name and answer word of the MIR.

- **His words, now core terms:** invoice, receipt, invoice end, settled, not settled, "pay this", agreement only ("made for an agreement").
- **The core's:** valid, invalid, pending, unknown, shown, as shown, fork, pointer, flow, vault, rail, rail Module, unit, amount, task, cMIP, declaration.
- **Human words left as core terms, listed (16, as MO4 left them; none added by this pass):** *payee*, *payer*; *receiver*; *refund route* and "money owed back"; *closes* and *closed*; *custody*; the fields `serves`, `answers`, `paid`, `to`; *made for* and *acts for*; *the agreement's own*; *on its side*. "The anchoring declaration" is the lead's name for draft 14's kind, history only, and no term of draft 15. "Counts" is listed beside them as a word no definition gives (question 5).

**The stranger** (a fresh Opus 5.5 subagent given the MIR alone, in a directory of its own, and the two cases):

1. *A receipt whose `paid` names an entry other than the one the rail Module's answer states:* it counts for nothing (rule 5's first condition, now; "whatever its rail's proof shows"). It cannot settle the invoice it answers (rule 15 needs rule 5). An invoice end that names it closes the invoice, not settled (rule 14). The text stops at two points. It does not say whether the receipt is invalid or only counts for nothing, since no core word names the second. It also does not say how a corrected receipt of the same payment sits beside it under "one payment, one count".
2. *An identity's two first pointers, neither naming a predecessor:* a fork (rule 1, now). The client shows the fork to the owner but cannot use "the last pointer before the fork", because none exists. Neither pointer counts, so a receipt to either fails rule 5, and the owner's later rotation decides (Identity rule 33). The text stops there. It does not say that rule 17's "nowhere to pay" then applies, or how a rotation bears on a payment made before it. Questions 1 and 2.

**Its five sentences understood least:** rule 5's "only what the sentence before does not reach" (MO2's 4, as before); rule 1's rotation that "keeps one side" (Identity's); rule 16's refund route standing in for a pointer (MO3's 7, answered "leave it"); rule 11's third bullet, now redundant beside rule 5 (question 3); rule 14's invoice as a "predecessor" in `closes`.

**Its contradictions:** counts against valid (question 5); the refund route against `paid`'s two forms (MO3's 7); rule 5's good-faith sentence read as sufficient against its three conditions (MO2's 3 and 4); "read by nothing in this MIR" against `serves` (MO4's 7); rule 3's bytes the payer sees against a verifier that may not hold them; rule 1's fallback with no pointer before the fork (question 1). None needed no choice, so nothing in the MIR changed after the stranger's read.

## The counts

- **Items:** 12 rows of the ground's five. Written: 8 (MO4's 1, 2, 3 and 4; items 2, 3, 4 and 5). Already written: 1 (rule 9's "and the entry it reached"; MO4's 3's second variant also already MO4's). No change, listed: 3 (MO4's 5 to 7). Stopped: 0.
- **Commits:** 2 before this report (c15866c0, the MIR; 596a04b1, the companion). Stage 3 changed no file; its results are in this report.
- **Lists:** Agreements 6, the header 4, the MICS 3, Development 3, the codemeister 8.
- **Questions:** 6 for the MOR lead, one of them (4) marked for him to hold; 0 for Nobody, allegedly.

## The hashes

Of `docs/money-redraft/MIR-money-draft-15.md`, computed last, after every other edit of it:

- **E2's tagged hash**, by the core library's `Spec::mir_file_hash`, run from a scratch crate on the file as MO1 to MO4 computed it. The same binary gives dd767d96's draft 15 `8cadef8b40808e39b9d118c6ca78e298c8b7ef7a0c5cb8fe50ef4cac771b3b79` and draft 14 `ba4b3d32832f73a541bccd8a2fe387d95837ecbf2079155f70b715123faa6a2c`, as MO4 found. This file's: `f24ee892a8e15fcb87317358d0921981a930a7746cb428efb8717bb807d47a0c`.
- **The plain sha256**, by `sha256sum MIR-money-draft-15.md`: `e144c8d89089738fb96fa5f83c6a2b0afc44c5ec1375d22feb561b8337cabd70`.
