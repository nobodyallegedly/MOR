# The lead's edits between the passes

*The MOR lead's. Each pass of the structural redraft lists its own edits (`pass-N-edits.md`) and guards them; where the lead changes the text itself, when merging a pass, the change is listed here, so that the final compare of pass S5 against sha256 2a6d3bd5… can account for every difference. Each entry: the date, the pass merged, the old text, the new text, the reason. The pass's own guard holds on the pass's head commit, not on the merged tree after an edit listed here.*

## 28 December, merging S2 (pull request 743, head 1d583dad)

- **Old** (the end of the frame's §2 paragraph "**Client conformance.**", his): "…Such a rule holds only in a client that is not compromised; the bytes cannot tell. A consequence a rule has that the core accepts and does not mend is marked *stated cost*, written beside the rule so that nobody builds as if it were not there."
- **New**: his paragraph ends at "the bytes cannot tell."; the sentence stands as its own paragraph after it: "**Stated cost.** A consequence a rule has that the core accepts and does not mend is marked *stated cost*, written beside the rule so that nobody builds as if it were not there."
- **Reason**: the brief of S2 (the lead's) placed the definition "after the sentence that defines *client conformance*", which is inside his paragraph; the session did as told. His paragraphs are not added to; the definition stands beside his, as *included commentary*'s stands in §1. Result sha256 abb30be2…, 1,787 lines.

## 28 December, merging S4 (pull request 752, head c6198199)

- **Old** (the preface's primer, the line for Anchoring): "- Anchoring: an act pointing to a record outside MOR, to state that the act existed at that point in time (§3)."
- **New**: "- Anchoring: the entry of an act, by its act id, in a record outside MOR, which shows that the act existed by that point of the record (§3)."
- **Reason**: the primer repeats the definition's words; S4 changed the definition on his word (the ledger, 28 December) and the brief had not listed the primer's line, which the session reported. Result sha256 below in the merge's pull request.

## 28 December, merging S5 (pull request 757, head 0bb8b0da)

Seven lines, each a mechanical consequence of the pass's own items that the pass did not carry through, or a marker whose item stands. Rule numbers below are the new ones. The guard `check-mechanics.py` holds on the head commit; on the merged tree its checks 2, 2b, 3 and 6b show these seven lines and nothing else (checked by the lead, 28 December).

- **Old** (Identity, rule 5, and the check-order table's row 12): "which value counts (the paragraph after rule 56; rules 53, 54 and 14)" and "| 12 | which value counts | the paragraph after rule 56; rules 53, 54 and 14 |".
- **New**: "which value counts (rule 57; rules 53, 54 and 14)" and "| 12 | which value counts | rule 57; rules 53, 54 and 14 |".
- **Reason**: the paragraph "Which value counts" became rule 57 under part B.1 of the brief; the pass mapped the number inside the pointer ("rule 17" to "rule 56") and left the pointer's form, so it named the rule by its position and not by its number. A citation ambiguous after mapping was the brief's to report; this one was not reported. The rule's text is otherwise unchanged.

- **Old** (Money, rule 5): "and this part states both facts (open: the lead); a verifier that does not hold" and (Money, §5, task 17): "the socket asks nothing (rule 5, open: the lead)."
- **New**: "and this part states both facts; a verifier that does not hold" and "the socket asks nothing (rule 5)."
- **Reason**: the brief's A.12 removed the marker at Money's §6 sentence on the same question (item 22 of the lead's note of 20 December, "No custody declaration: both facts stated, nothing decided: stands", a default standing by his silence) and did not list these two, which the session reported (report, part 6, item 1). The three markers were one item.

- **Old** (Development, §8, Development's chain line): "(the frame, Appendix A; the word is the scribe's, §6)".
- **New**: "(the frame, Appendix A; the word, §6)".
- **Reason**: A.12 reworded the §6 bullet the pointer names, "The word of the chain line's entry: `implements`, as Appendix B's chain line writes it"; the pointer's reason was stale, which the session reported (report, part 6, item 2). The pointer still names the §6 bullet.

- **Old** (the frame, §7, the Header bullet): "it is written by its layer and type, in the kind line's form."
- **New**: "it is written by its layer and type, in the kind line's form (Appendix B)."
- **Reason**: A.5 puts a pointer at the first use of a term the frame uses before its definition; "kind line" is first used here and defined in Appendix B, which the brief's list (drawn from S2's inventory of terms defined in the parts) did not hold; the session reported it (report, part 6, item 3; S1's report, item 4).

- **Old** (Agreements, §4, the lead-in): "Every guarantee below is numbered 5.x.y, under thirteen subsections; a number not written is named where it falls and is never given again. Every answer a verifier gives"
- **New**: "Every guarantee below is numbered 5.x.y, under thirteen subsections. Every answer a verifier gives"
- **Reason**: the clause described the part's rule-number tombstones, all removed under B.1, as E88 removed Development's sentence on its own; what holds from the freeze is the preface's bullet "Numbers are stable from the freeze" (A.3). The session reported the clause as left without an instance (report, part 6, item 7).

Result sha256 `1dd926dee1d51c17c5b9e0861ef2b2b2a9bb8e0cfb30db49ba72ff09e5679710`, 1,906 lines; the companion unchanged from the head commit, sha256 `253ee1889f1142caf6943991809f7172a6020efebb3dd919d6c0f6514e4c9fd6`.

## 28 December, after the compare (pull request 761, `docs/mir/next/compare-passes.md`)

Twelve lines, on the compare's findings; rule numbers are the new ones. Ten are citations that reached a check block by its place: in the text of 22 December the nine check blocks of Identity had no number, and a citation reached one through the rule it stood under; S5 numbered the blocks and mapped each citation number for number, so the citation named the rule and no longer the block (the compare's 9.1; the lead had fixed one such at the S5 merge, above). Each now names the block, or the rule and the block where the words name both. Two more are words of the map sense that S2 and S5 left or garbled (the compare's part 6).

- **Old** (Identity, §2, Homeless rotation): "shown no longer to serve as rule 41 says". **New**: "as rule 42 says". **Reason**: rule 42, the homeless procedure, says when a home is gone and how that is shown; rule 41 says what the owner then does. The compare's 9.1 (a).
- **Old** (Identity, rule 5, four steps, and rows 7, 8, 10 and 11 of its check-order table): "log summaries and audits (rule 37)"; "the homeless procedure (rules 41, 43, 44, 45 and 48 to 50)"; "resolving an operator (rule 22)"; "which rotation counts (rule 9)". **New**: "(rules 37 to 39)"; "(rules 41 to 45 and 48 to 50)"; "(rule 23)"; "(rules 9 and 10)". **Reason**: the step named "log summaries and audits" reached, through the old rule 52, that rule and the two blocks under it, now 38 and 39; the homeless procedure's old range 46 to 49 spanned the block now numbered 42; "resolving an operator" is the block now rule 23; "which rotation counts" is the old rule 28 and its block, now 9 and 10. The step "the home receipt checks (rules 21, 22 and 37)" is left as it is: whether it meant to reach the blocks under the old rules 21 and 52 the text does not say (the compare's 9.1 (b), the uncertain fifth); it goes to the queue for his word. 9.1 (b).
- **Old** (Identity, §7, the answers table): "| not valid | a receipt its operator's rotation did not keep | rule 22 |". **New**: "rule 24". **Reason**: rule 24, "Evidence counts only while its signer's chain keeps it", says it ("every other receipt outside the operator's later counting rotation's kept ancestry is not valid"); rule 22 does not. 9.1 (c).
- **Old** (Identity, rule 10): "a homeless rotation counts only under the homeless procedure (rule 41)". **New**: "(rules 41 and 42)". **Reason**: rule 41 states the sentence, rule 42 is the procedure. 9.1 (d).
- **Old** (Identity, rule 46): "a verifier MUST read those homes as gone (rule 41)". **New**: "(rule 42)". **Reason**: rule 42 says what a gone home is. 9.1 (e).
- **Old** (Identity, rule 47): "(rule 41, the fourth step; rule 50)". **New**: "(rule 42, the fourth step; rule 50)". **Reason**: the fourth step is rule 42's; rule 41 has no steps. 9.1 (f).
- **Old** (Development, §3, field 14): "the keys that an act naming this cMIP in a socket must carry for it, in every case, by their keys in the format of the layer whose socket it fills". **New**: "the fields that an act naming this cMIP in a socket must carry for it, in every case, by their numbers in the format of the layer whose socket it fills". **Reason**: the map sense, S2's class A, left by S2 and by S5's A.2 (the compare's part 6, first note).
- **Old** (the frame, §4, `text`): "a field of the payload whose field each format gives". **New**: "whose number each format gives". **Reason**: S5's E43 followed the lead's brief, which wrote "field" for the key's number and garbled the sentence; the meaning, the number each format gives the field, is the one the text of 22 December had ("whose key each format gives"). The compare's part 6, second note.

Result sha256 `07628dd8cb53906f83bd7eaf1d8945eaf2d5aed96c5ffe9ee2f95fadd919f8c0`, 1,906 lines.

## 29 December, after the queue (the lead's housekeeping items of `docs/lead/notes/2026-12-28-after-the-passes.md`, part B)

Six lines, structural or mechanical, no word of his needed, told to him.

- **Money, §1.** The checked-by list gains "Agreements'"; the frame's range becomes "(the frame, §3 to §7, and Appendix B)"; added "of Agreements, which of an agreement's pointers count in its name and how a fork of them is resolved (rule 4), and the act an invoice serves and whether anything is owed under it (rule 8; task 18)". **Reason**: Money's text reads Agreements in those places (rule 4 since 28 December takes Agreements' answer; rule 8 and task 18 hand the invoice's standing to Agreements), and the header's forms are Appendix B's. S1's report, item 3; S5's report, A.13; the compare, 9.6, problem 7.
- **Agreements, §1.** The frame's range becomes "(the frame, §3 to §7, and Appendix B)". Same reason.
- **Development, §1.** "and Money for the form of an amount (Money, §2): a reading, and no verdict." becomes "Money for the form of an amount (Money, §2); and Agreements for the words of a power's sort, which a header line writes (§8): a reading, and no verdict." **Reason**: D1 writes a power's sort "as Agreements' part names it" (§8); the sentence "no rule here needs an act of Money or of Agreements" stays true. S5's report, A.13. Identity's and Envelopes' "checked by this part and the frame, and by nothing else" stand: what they cite of other layers are pointers to where those layers read them, not readings.
- **The frame, Appendix B, No line.** "the nonce, the salt, the hashes and the content key" becomes "the nonce, the salt, a bake's locked hash and the content key". **Reason**: the work hash has a line, V2 (`mwork`); "the hashes" read as excluding it. S5's report, A.14 (b); the compare, part 8.
- **Envelopes, §3** "Types 2, 3 and 5 are not defined, and no such number is reused" and **Development, §3** "Kinds 3, 6 and 8 are not given, and never reused" become "not written, and never reused". **Reason**: one wording for a retired number, the one the preface names ("Not written"); the compare, part 8. Scheme 3's "named and not given" is not a retirement and stays.

Result sha256 `1e88782223d10abd959672de3a66c630c82c47b8a02e897257577105aaa6f2dd`, 1,902 lines.

## 30 December, after the stranger's second read of Money (item 28 of `docs/mir/next/stranger-money-2.md`)

One line, mechanical, a consequence of the rename he decided at 12:03 (`decided-edits.md`, items 14 and 16), told to him.

- **Agreements, §5, task 18's row.** "the payer is the identity the invoice names in `to` (Money, §2 and rule 12)" becomes "the payer is the identity, or the agreement by its root, that the invoice names in `payer` (Money, §2 and rule 12)". **Reason**: the invoice's field is named `payer` since 12:03 and may name an agreement's root since 12:00; the row outside Money was missed by the rename, which searched Money's lines.

Result sha256 `bbe0b7d5e0afb12ad5195c98d0087fd4e771a0dcdc60f9a42060c12ef15b4c08`, 1,946 lines.

## 30 December, evening (item C-7 of `docs/mir/next/report-money-rules-1.md`)

One line, the lead's own slip of the morning's item 9, told to him.

- **Money, §3, the `rail` form.** "A list of `rails`, or of a vault's entries, with an entry twice is outside the format: not a Money act." becomes "A list of `rails` with an entry twice is outside the format: not a Money act; of a vault's entries, Outside a declaration's form, above." **Reason**: a declaration is no act, and the vault's case is answered as read as none in the declaration bullet; the `rail` bullet gave it a second word.

Result sha256 `7767f9b8a01409ae55ce37b8baf699ad4bdaa34bdd3b0d62a62765a4cb01574a`, 1,946 lines.

## 31 December (item 6 of the Dubsar lead's relay of 09:26: K3's follow-through)

Four lines, mechanical consequences of K3 (his word of 30 December, 12:10: a cMIP or a Module may define act types), told to him. Development's rule 24's list of what a cMIP declares is left as it is, being a cMIP's list.

- **The frame, §5.** "or with the cMIP's where a cMIP's type was named;" becomes "or with the specification's where a type a specification defines was named (Development, rule 16);".
- **The frame, Appendix B, the common lines.** "a type a cMIP defines is written as that cMIP's `mspec` and the type's name, or `type` and its number where the cMIP gives no name;" becomes "a type a specification defines is written as that specification's `mspec` and the type's name, or `type` and its number where the specification gives no name;".
- **Development, rule 8.** "A cMIP named at the inside's `spec` of an act of its own type declares no task by it (rule 16)." becomes "A specification named at the inside's `spec` of an act of its own type declares no task by it (rule 16)."
- **Development, §8, the D1 line.** "an act whose type a cMIP defines (rule 16) | pointer: the cMIP, by its fingerprint, which is its MOR name | for each cMIP named" becomes "an act whose type a specification defines (rule 16) | pointer: the cMIP, or that specification, by its fingerprint, which is its MOR name | for each cMIP or specification named".

Result sha256 `61c8c52a3919ed96abbe40904a8270ab1a00b49ff557a8e7892e4c7e2749ff05`, 1,946 lines.

## 2 January 2027, Money's §7 rows after B4 and B5 (the lead's, mechanical)

Two rows of Money's §7 said what rules 4 and 5 no longer say after B4 and B5 (`decided-edits.md`, 2 January). The not-shown row of rule 5 now reads "the order of a payment against a rotation, a disowning or a resolve, where the rail's record does not give it"; the shown row reads "a receipt to a pointer that was left out or disowned, to a tip a resolve set aside or no resolve continued, or to a vault entry a change of the chain key replaced where the chain holds no custody declaration", citing rules 4 and 5. Made in the same commit as B7 (sha256 7c14f8c5…).

## 2 January 2027, evening: K4's and I7's other places (the lead's, mechanical)

DubLaw's note of 17:48: K4 (a Statement whose `kind` socket carries parameters the kind's cMIP does not take, invalid) was entered in 5.9.4 alone and belongs in three places; the other two, Agreements' §3 list of invalids and its step 6, and the §7 row of rules 5.9.4 and 5.9.6, now carry it. I7 (Terms carrying `for` carry no `authors`) had reached the step table's row 4 and not the prose list above it; the list now matches. Result sha256 `5be17915e59e4314d73c3c57fdcb306741240b4f7f5af3b85eaea6c95d7efbe9`.

## 2 January 2027, night: K3's row cited a rule that does not exist (the lead's, mechanical)

DubLaw's diff (17:56): the shown row entered with K3 cited "rule 5.3.2" as 5.3.3; the sentence is 5.3.2's. The row now cites 5.3.2; the note's entry of 16:49 in `decided-edits.md` names 5.3.3 and is left as written. Result sha256 `d1ab6e7bffd24c7a4949dc59dc0e2405c473284fc0da794d098bf94b2543f4cf`.
