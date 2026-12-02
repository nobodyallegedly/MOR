# Money, draft 15: the report of the fourth pass

*The scribe's session MO4, 2 December 2026, on branch `claude/money-draft-15-udhm0j` (pull request 509) from 31cdcbf0. For Nobody, allegedly, and the MOR lead. A record of work: nothing in it is a decision. Draft 14 stays LATEST by `spec/README.md`. The ground is the MOR lead's, to check: `docs/lead/notes/2026-12-02-ground-for-p19-and-mo4.md`, its MO4 section (three items), and `docs/lead/notes/2026-11-30-answers-mo1.md`, its section "MO3's seven"; Agreements draft 26 read at bbcdb0a0 only (pull request 292), the header's draft 2 at 833b5755 only (pull request 433). His words are quoted from `docs/decisions.md` on main. The third pass's report is in this file's history, at 31cdcbf0; the second pass's at 50dc49b6; the first pass's at d0f77ae1.*

**The wish** (Nobody, allegedly, 26 November, 16:46): "We need to change the current wish to updating the core after the findings"

**His warning** (28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

## In plain words

The third pass left seven questions for the MOR lead. He answered all seven as the scribe leaned: three change the text, four change nothing. This pass writes the three in. The payee pointer keeps its `for` row, so the four acts that can be made for an agreement all carry the same field. Rule 9 now says that a rail Module's answer states not only how much the payment moved but which entry it reached, so that rule 11, which already read "the entry the rail Module's answer shows paid", reads something rule 9 gives. Rule 7 now says its test the way Money reads it: an invoice is not invalid for its signer where its `for` names the root its `payee` names. Agreements' last pass (P18) and the header's last pass (H5) each handed Money a short list; every item of both is already in the text or belongs beside it, so none of them changed a rule: P18's third, the open invoice after its agreement has ended, is a stated cost, recorded in the companion with a scenario. No new decision of his is in this pass.

## What MO4 changed

One row per item. "MIR" and "companion" give where each change landed; the companion's section 0 has every item with its ground.

| Item | What changed | Where |
| --- | --- | --- |
| MO3's 1 | no change: the payee pointer's `for` row kept as MO3 wrote it, one form for the four acts | the pointer's table |
| MO3's 2 | the rail Module's answer states the amount the payment moved "and the entry it reached"; the old "shows none" written "shows no amount", its meaning unchanged (question 1) | rule 9 |
| MO3's 3 | "An invoice whose `for` names the root its `payee` names (rule 4) is not invalid for its signer" | rule 7 |
| MO3's 4 to 7 | no change, listed: `serves` read as a fingerprint; settled or not settled the one answer about the invoice, shown the answer about the name; rule 1 reads `payee`; rule 16's refund route as written | none |
| P18's (i) | the invoice and the pointer made for a payee agreement, Agreements' to judge and Money's to show: rule 4 and the dependency line already say it; nothing written | none |
| P18's (ii) | two pointers made for one agreement, Money shows and decides nothing between them: rule 4 already says it; nothing written | none |
| P18's (iii) | the open invoice after an ending, a stated cost: recorded, with a scenario; not in the MIR | the companion, section 4 and 3.11 |
| H5's 1 to 5 | each records what 31cdcbf0 already says; no line of Money's text needed anything (the five, below) | none |
| (d) | no section or rule number Money cites moved between d631e713 and bbcdb0a0 (§5.6, 5.9.2, K1, K3; K8 given to no task); the one sentence naming d631e713 brought to what P18 wrote (the pair sort) | the companion, 3.8 and section 5 |
| the check | nothing in the MIR after the stranger's read: each of its findings needs a choice or stands on the lead's wording (questions 1 to 3, 5 to 7); its second case walked in the companion | the companion, 3.10 |

**H5's five, and what each needed:** 1, `for` alone, the pointer's row and shown naming the agreement, A2 translating Money's `for` as Money's own field: all at 31cdcbf0, the open technical parameters already saying "until the MICS gives them"; nothing. 2, the receipt's amount by act id: written at 31cdcbf0; nothing. 3, a receipt's A6 shown, not compared, with rules 15 and 14 beside it: the header's lines, Money's rules already so; nothing. 4, M3's three values read from rule 8's words: the header's; nothing. 5, MO3's seven needed by no line, rule 7's rewording changing none: confirmed by this pass; nothing.

**The two sentences, before and after:**

- **Rule 7, before:** "An invoice whose `payee` is an agreement's root and whose `for` names that agreement (rule 4) is not invalid for its signer:" **After:** "An invoice whose `for` names the root its `payee` names (rule 4) is not invalid for its signer:"
- **Rule 9, before:** "The answer states the amount the payment moved, read from the proof; a Module whose proof shows none is no rail Module." **After:** "The answer states the amount the payment moved, read from the proof, and the entry it reached; a Module whose proof shows no amount is no rail Module."

Counts: the MIR gained 2 lines and lost 2 against 31cdcbf0 (`git diff --numstat`); the companion gained 50 and lost 16. Sizes by `wc -l` and `wc -w`: the MIR goes from 298 lines and 5099 words to 298 and 5101; the companion from 287 and 7681 to 321 and 9378. Rules: 17, unchanged, no number moved. Act types: 4. Declarations: 2. Tasks: 4 (6, 7, 16, 17). Fields: unchanged; `for` on four acts.

## For Agreements

1. **Draft 26's §2 and 5.13.2** still name "Money, draft 14" and the payment as before MO3; P19 brings both to draft 15 at 31cdcbf0 (its ground, item 2). This pass moved no rule number, so a citation by rule number stays right after it; the commit it names will be one pass behind.
2. **The power that reaches a Money act** is written at bbcdb0a0: a power's sort may name another layer's act type, as a pair (§4.2; 5.1.2 and 5.6.1(b) "of that kind, or of that type"; K3 accepts such an act). Money names no power; the companion's 3.8 now reads it. The answer word where the Terms give no power of that type is P19's (its ground, item 3).
3. **Two pointers made for one agreement:** P18 listed it (question 5; scenario 8.44) and Money's rule 4 stands as it was: Money shows them and decides nothing between them. Scenario 8.44 names "Money draft 15 at 50dc49b6, before MO3, rule 1"; the rule is unchanged, the commit behind.
4. **The open invoice after an ending** is recorded in Money's companion as a stated cost, in the words of draft 26's companion 7.4 (the lead's reading, to check); nothing in Money's MIR, since Money's answers do not change when an agreement dissolves.
5. **5.9.2's equality** is the K3 cMIP's check, Money's match (rule 15) its own, as P18 wrote; 5.9.2's "(Money, §2)" still points to no Money rule (MO3's 4).
6. **MO3's 4 and 5 stand:** how K1 reads settled beside Money's shown; closed in the agreement's name, with the condition for a close without a transaction. MO3's 3 (the "together with `under`" readings) is done by P18.

## For the header

1. **H5's five:** none needed a line of Money's text; rule 7's rewording changed no line, as H5 foresaw.
2. **Rule 9's answer now states the entry it reached.** Whether any line shows it is the header's; M1 reads `paid`, and nothing of Money's asks for a line.
3. **The companion's scenarios** still name the header's draft 1 lines at 96bd525e; draft 2 at 833b5755 changed seven of them (C4, M1, M3, A2, A6, A7, D1). A bring-up for a later pass, no rule of Money resting on it.
4. **`dissolved` beside an invoice** whose `serves` reaches Terms of a dissolved agreement (H5, "For the Dubsar Suite", 5) is what the stated cost points at: the one thing that tells a payer before paying.
5. **As MO3's:** A2's one line for `for`; M1's form for an agreement's root; the routes; two answers beside an act made for an agreement, never one.

## For the MICS

1. **`for`, one common field,** on any act, naming an agreement by its root; `under` no field; Money writes `for` as its own until then (the open technical parameters; H5's 1 reads it so).
2. **The direction sentence, once for every layer:** draft 26 now states its side (§2, **The direction**: "Agreements judges an act of a lower layer made for an agreement (its `for`, §4.3); that layer answers **shown** of it and leaves the verdict here.") and Money its own (Dependencies; rule 4); which layers are below which is the MICS's (P18's list).
3. **`text`** as a common field, as MO2 listed.
4. **"Shown"** as the answer word of a layer for what rests above it, beside valid, as shown and fork; and whether "invalid" on a layer's own fact of who signed (rule 7) is the MICS's word beside it (question 3).

## For the Dubsar Suite

1. **Every rail Module's rule states the entry the payment reached** (rule 9), beside the amount; a rail Module whose rule states no entry leaves rule 11's payee disagreement undecidable where field 13 lacks the payee (the stranger's first case; questions 1 and 2).
2. **The open offer:** rule 7's test as Money reads it, `for` naming the root `payee` names; the taker's invoice is shown, made for the agreement; the power's sort is now written in draft 26 (§4.2), the cMIP in its socket DubPay's to build.
3. **The open invoice after an ending:** a payer's client that reads Agreements shows `dissolved` before paying (H5); a Money-only client shows the invoice not settled, made for the agreement, and no more (the companion, 3.11).
4. **The custody cMIP** (task 17) and **the routing cMIP** (task 16): as MO3 listed.
5. **As MO3 listed:** the mandate cMIP; the split cMIP in K1; the conversion cMIP; DubPay's stand-ins and DubLaw's E, H and I against draft 15.

## For Development

1. **What a rail Module's rule states.** Rule 9 now asks the answer to state the amount moved and the entry reached. Development draft 12's profile gives a rule's output as "valid, invalid, pending or unknown", and its fields 11 and 13 say what a proof binds, not what the answer states (MO3's 4): where and how a rule's answer carries an amount and an entry is Development's rewrite's. Nothing in Development changed.
2. **Tasks 16 and 17** as MO2 listed, with the two old candidate claims the next table meets.
3. **The unit's kind,** a Text act by its id against draft 12's kind 2 (MO2's answer 13); draft 14's rule 22 held by Development rule 14.

## What waits on the codemeister

1. The keys of the three statements and of the payee pointer, `for` and `text` included, the pointer's `for` among them (MO3's 8 is settled: the row stays); no key for `under`.
2. A6's key.
3. Confirming tasks 16 and 17.
4. The routing declaration's kind and the custody declaration's kind.
5. Whether the clock's kind 1 is retired and never reused.
6. The vault entry's form without its limit.
7. Claim key 8.
8. The form in which a rail Module's rule's answer carries the amount and the entry it reached (rule 9), where the profile's output is encoded (with Development).

## What needs a choice

**For the MOR lead, one batch, each with the scribe's lean.**

1. **Rule 9's disqualifier.** The clause "and the entry it reached" is written; the sentence after it, "a Module whose proof shows none is no rail Module", is written "shows no amount", its old meaning kept, so that the new clause did not widen it unasked. The lead's answer says "every rail Module's rule then states it". *Lean:* widen it in the lead's words: "a Module whose proof shows no amount, or no entry, is no rail Module". Not written: it makes a rail Module of fewer Modules.
2. **Rule 5 and the answer's entry.** Rule 11's third bullet reads "the entry the rail Module's answer shows paid (rule 5) decides", but rule 5 reads `paid` against the payee's pointer, vault and routing answer and never against the Module's answer; the stranger found the cross-reference leads nowhere. *Lean:* one clause in rule 5's first condition, that the entry the rail Module's answer states (rule 9) is the one `paid` names. Not written: it changes what rule 5 checks.
3. **Rule 7's invalid beside rule 4.** The stranger read rule 7's "is invalid" against rule 4's "invalid in an agreement's name is never Money's alone" and stopped between them, on an invoice whose `for` names a root other than its `payee`. *Lean:* no change: rule 7's invalid rests on who signed, which rule 4 lists among Money's own facts; the companion's 3.10 walks the case. If a word is wanted, "invalid on Money's own fact of who signed".
4. **Rule 1 and two first pointers.** Rule 1's fork is "two pointers naming the same predecessor"; two version-1 pointers for one `payee` name none (draft 26's 5.7.2 says "or that both name none"). For an agreement, rule 4 already says Money decides nothing between its pointers. *Lean:* no change in rule 4's case; for an identity's two first pointers, the wording "(or both naming none)" is the lead's to give or refuse.
5. **Rule 11's "equal footing"** beside its second bullet, where the payer's receipt decides the purpose if field 13 lacks it (the stranger's first contradiction). *Lean:* no change: the bullet is the ground's (the Money ground, "Receipt"), recorded by MO1 and MO2; equal footing is of the evidence, the bullet of the tie.
6. **"Pointer entry" for both pots.** The receipt's definition says "money reached a pointer entry" while `paid` may name a vault entry (the stranger). *Lean:* no change: the text uses "pointer entry" for an entry of either pot (`paid`'s row; rule 4); a word for the lead if he wants one.
7. **"Agreements, read by nothing in this MIR"** beside the citations of §5.6, 5.9.2, K1 and K3 (the stranger, as MO3's stranger). *Lean:* no change: the citations say where the answer lies, not what Money reads (MO3's 4 answered the like for `serves`).

**For Nobody, allegedly: none.** His principles answer each question above. "Agreed. Whatever the verifier can do alone is always best." answers 1 and 2. "Are you creating rules for exceptions that are covered by logic?" answers 3, 4 and 7. "please, use my language, it was precise for a reason, to avoid falling in traps..." answers 5 and 6.

## The check

By script (kept in the scratchpad, outside the repository), on the final files; 60 of 61 lines pass, the one fail the script's own, explained.

1. **Every item written or listed:** **pass**: MO3's 2 and 3 found by their wording in the MIR; MO3's 1 found as written; MO3's 4 to 7 listed; rule 7's old wording gone; rule 11's "the entry the rail Module's answer shows paid" now read against rule 9's clause; P18's (i) and (ii) found in rule 4; P18's (iii) in the companion and not in the MIR; H5's five listed; the companion's section 0 has a row for each.
2. **Every rule cited exists at the version named:** **pass**: draft 15's own 17 rules; Identity 16 (rules 4, 6, 7, 31, 33), Envelopes 12 (9, 11, 14, 15, 23), Text 11 (14), Development 12 (rules 6, 8, 9, 15; fields 5, 11, 13; tasks 6 and 7 in its table); Agreements draft 26 at bbcdb0a0 (§5.6, 5.9.2; K1, K3; K8 given to no task, "K6 and K8" among the numbers no longer given), and the companion's 5.1.2, 5.5.3, 5.6.1, 5.6.4, 5.7.1, 5.8.2, §4, §4.1, §4.2, §6. The MIR names no commit of draft 26; the companion names d631e713 only as history.
3. **His words against the ledger, typos included:** **pass**: the MIR's 4 quotations, 3 his ("This version of agreements is not to be used bare. Big warning needs to be placed on it.", "If agreements it’s always a cMIP", "all we have are invoices and receipts, invoices can then be marked as settled or not", with "pay this"), 1 draft 26's (5.9.2's sentence, at bbcdb0a0); the script's one fail is its reading of the Purpose line's two quotations as one span, checked by hand. The companion's sections 0 to 1: 114 quoted strings; 43 his, in the ledger; 24 the lead's or the ground's; 6 the texts'; 41 not found, none his (file paths in quotation marks, section 0's quotations of the MIR and of this report, MO2's leans quoted from its own report, draft 14's section titles, the 29 November ground's two lines, H3's answer, two elisions with "...").
4. **No "debt", "credit", "gift", "tip", "Owed", "Ended" or "Credit" in the MIR:** **pass**, 0 uses. The companion has 11 lines (76, 79, 80, 82, 83, 118, 124, 139, 153, 156, 214), each a quotation of him, a ledger entry's title, draft 14's wording, or the line saying they are no core terms. This report: this line and the next.
5. **No `under` in the MIR:** **pass**, 0 lines. The companion has 8 lines (41, 43, 64, 86, 114, 194, 268, 282), each the record of what left.
6. **Nothing forbidden:** **pass**. No key, signing word, address, port, access detail, URL, email, personal name or nickname (the capitalised words outside the texts' own set read by hand: section words, months, test identities, and "Mor" and "Yea" in his quoted lines); the long hex strings are this report's hashes; no line ends in a space.
7. **Only `docs/money-redraft/` touched:** **pass**, two files changed against 31cdcbf0 before this report, three with it.

**The standing check**, against his "please, use my language, it was precise for a reason, to avoid falling in traps..." and "core speaks core". Read: every bold term, field name and answer word of the MIR.

- **His words, now core terms:** invoice, receipt, invoice end, settled, not settled, "pay this", agreement only ("made for an agreement"). "Shown" for what rests above is the lead's word in his "direction of the relationship".
- **The core's:** valid, invalid, pending, unknown, shown, as shown, fork, pointer, flow, vault, rail, rail Module, unit, amount, task, cMIP, declaration.
- **Human words left as core terms, listed (16, as MO3 left them; none added by this pass, "reached" in rule 9 being a verb of the sentence and no term):** *payee*, *payer*; *receiver*; *refund route* and "money owed back"; *closes* and *closed*; *custody*; the fields `serves`, `answers`, `paid`, `to`; *made for* and *acts for*; *the agreement's own*; *on its side*.

**The stranger** (a fresh Fable 5.1 subagent given the MIR alone, in a directory of its own, and the two cases):

1. *A rail Module's answer that states an amount but no entry, under rules 9 and 11:* the Module is still a rail Module, rule 9's disqualifier covering the amount only; a receipt whose `paid` passes rule 5 is valid by rules 5, 9 and 11, no rule tying the Module's answer to `paid` but field 13 and rule 11's third bullet; where two receipts of the payment disagree in payee and field 13 lacks it, "the deciding fact the rule points at is absent", the "(rule 5)" cross-reference leads nowhere, and the text is silent, handing nothing to another layer. Questions 1 and 2.
2. *An invoice whose `for` names a root other than its `payee`:* a Money act (both fields hold roots); strictly by rule 7, invalid, the signer being neither its `payee` nor so acting; but it stopped between rule 7's invalid and rule 4's shown, the text neither forbidding the mismatch in the invoice's `for` row (the pointer's row has "the same root `payee` names") nor saying which governs. Walked in the companion's 3.10 as the second variant: invalid, on Money's own fact of who signed. Question 3.

**Its five sentences understood least:** rule 5's "only what the sentence before does not reach" (MO2's 4, the lead's wording; left, as MO3); rule 11's "the entry the rail Module's answer shows paid (rule 5) decides" (question 2); rule 16's refund route standing in for a pointer (MO3's 7, answered "leave it"); rule 7's "is not invalid for its signer", the signer never named (question 3); rule 4's "answers shown for the rest".

**Its contradictions:** rule 11's equal footing against the payer's receipt deciding the purpose (question 5); rule 7's invalid against rule 4's (question 3); "a pointer entry" against `paid` naming a vault entry (question 6); "read by nothing in this MIR" against the citations of Agreements (question 7).

## The counts

- **Items:** 10 of the ground's: MO3's seven (2 written, 1 kept as written, 4 no change); P18's three (2 already written, 1 recorded as a stated cost in the companion); H5's five (none needed by a line); (d) one reference brought to bbcdb0a0, no rule number moved. 0 left unwritten; 0 wordings in the MIR after the stranger's read.
- **Commits:** 3 before this report.
- **Lists:** Agreements 6, the header 5, the MICS 4, the Dubsar Suite 5, Development 3, the codemeister 8.
- **Questions:** 7 for the MOR lead; 0 for him.

## The hashes

Of `docs/money-redraft/MIR-money-draft-15.md`, computed last, after every other edit of it:

- **E2's tagged hash**, by the core library's `Spec::mir_file_hash`, run from a scratch crate on the file as MO1 to MO3 computed it (the same binary gives 31cdcbf0's draft 15 `966bb1feaee728433e265873ef77fd03e73e371f2a370ba96249cb572af6acb7` and draft 14 `ba4b3d32832f73a541bccd8a2fe387d95837ecbf2079155f70b715123faa6a2c`, as they found): `8cadef8b40808e39b9d118c6ca78e298c8b7ef7a0c5cb8fe50ef4cac771b3b79`.
- **The plain sha256**, by `sha256sum MIR-money-draft-15.md`: `e17d360ac7058e8ac416286a9f4663b24df8da9ebbf323b9ba5285970abe8446`.
