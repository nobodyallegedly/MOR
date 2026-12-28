# The compare: the five passes against the text of 22 December

*A record of work by a fresh session on Opus 5.5, not a decision. It sets `docs/mir/next/MIR.md` as commit c0b6fde0 holds it (A, the text of 22 December, old rule numbers) beside the same file on `origin/main` at a587ded0 (B, new rule numbers), rule by rule through `concordance.md` and the passes' records, and reports what it found; it changes nothing in either text. "His" and "he" below are Nobody, allegedly. Where this file quotes old and new "in full", it quotes the whole sentence from each text; rule numbers in A's quotations are A's, in B's are B's. Where the passes' records and the texts disagree, the texts are taken as the fact and the disagreement is listed (1.5).*

## 1. The texts, the method, the counts

### 1.1 The two texts

| text | where | sha256 | lines | words |
| --- | --- | --- | --- | --- |
| A | `git show c0b6fde0:docs/mir/next/MIR.md` | `2a6d3bd5eb6fad713e033ce94ae1d87496aeee213acc63c32e5ea22e694b0b23` | 1,686 | 62,454 |
| B | `docs/mir/next/MIR.md` at `origin/main` a587ded0 | `1dd926dee1d51c17c5b9e0861ef2b2b2a9bb8e0cfb30db49ba72ff09e5679710` | 1,906 | 64,871 |

Both hashes and line counts are the brief's.

### 1.2 What was read, and how

Read whole: the brief; `CLAUDE.md`; the five pass briefs; `pass-1-edits.md`, `pass-2-edits.md`, `pass-3-edits.md`, `pass-5-edits.md`; the five pass reports; `concordance.md`; `lead-edits.md`; `his-sections-1-to-3.md`; `dedup-comparison.md`; the form of `compare-identity-2.md`. Read in A and B: every rule, tombstone, check block and titled block; every normative sentence; the six answers paragraphs and the two check orders with the tables that replaced them; the seventeen places S3 said once, with the places kept; the frame's §1 to §3 definitions; the preface, the primer, both appendices and every part's §8; every sentence S2 changed. Read for the attribution only: the text after each step, from git history, each matching the hash its record gives (A 2a6d3bd5; S1 81b67b4f; S2 6df58d33; the lead's merge of S2 abb30be2; S3 5f80cd14; S4 81e4ec5c; the lead's merge of S4 1e13fa7b; S5 c2aca56c; the lead's merge of S5 1dd926de, which is B). The merge commits of `main` carry the same files as the pass heads and lead commits named.

Aids written for this compare, kept outside the repository, one line each:

- A step check per pass, each against its own list: S1 (every line of A with S1's 23 listed replacements stands in S1's text; the other lines are the new prose); S2 (S1's text with S2's 169 listed edits applied is S2's text, character for character); S3 (the base's lines, less every entry's Old and plus every entry's New, are S3's lines); S4 and the three lead merges (a line diff, read against the brief's fifteen edits and `lead-edits.md`); S5 (the 90 entries applied, the tombstones and the nine check headings taken out, then line for line against S5's text with numbers masked).
- A mapper of its own from old to new numbers through `concordance.md` (a citation's part is the part named before it in its clause, else the part it stands in), run over the whole of S5's base and set against S5's numbers.
- A trace of every line of A through the eight steps to B, collecting the listed change met at each step.
- A rule-by-rule finder (check 1) and a normative-sentence finder (check 2), each comparing A, numbers mapped, with B.

The step checks found every difference between A and B listed: S1's lines are A's with its 23 replacements (30 occurrences) plus the 30 new lines; S2's text is S1's with its 169 edits exactly; S3's lines are its base's with its 42 entries; S4 changed fourteen lines and added three, each the brief's edit; S5's text is its base with its 90 entries (one of them the removal of Envelopes' line on numbers 33 and higher), the 26 tombstone lines and section 5.11 removed, the nine check headings become rule titles, two ranges written as lists, and 393 lines that differ in their numbers and nothing else; the three lead merges split one paragraph and changed one line and seven, each as `lead-edits.md` gives it. The compare's mapper and S5 agree on every renumbered citation but in six lines, where the mapper read a clause's part, or a bare number in a table column, more weakly than S5 did (Money's §1, Agreements' §1, three rows of Development's format table and Development's rule 4), and in the heading of the frame's §8, which the mapper does not read; read by hand, S5's numbers are right in each.

So the words of B differ from A only by listed changes. What the listed changes do is the subject of parts 3 to 9.

### 1.3 The counts

Rules of A (each number of A a row, tombstones by number; the nine check blocks of Identity and the three titled blocks as rows of their own):

| part | rows | same words | changed, listed | changed, not listed | removed, listed | not found |
| --- | --- | --- | --- | --- | --- | --- |
| Identity | 67 (48 rules, 9 check blocks, 2 titled blocks, 8 tombstone numbers) | 41 | 18 | 0 | 8 | 0 |
| Text | 14 | 8 | 6 | 0 | 0 | 0 |
| Envelopes | 32 (16 rules, 16 tombstone numbers) | 7 | 9 | 0 | 16 | 0 |
| Money | 17 | 14 | 3 | 0 | 0 | 0 |
| Agreements | 56 (49 rules, 1 titled block, 6 tombstone numbers) | 45 | 5 | 0 | 6 | 0 |
| Development | 27 (22 rules, 5 tombstone numbers) | 19 | 3 | 0 | 5 | 0 |
| all | 213 | 134 | 44 | 0 | 35 | 0 |

The 35 tombstone numbers stand on 26 lines; with the heading and line of Agreements' section 5.11 and Envelopes' line "No rule of this part is numbered 33 or higher." (S5 E87), 29 lines went, all listed (S5 B.1, B.2, E87). Of the 134 rules with the same words, two (Identity's rules 10 and 47) carry a citation whose number maps faithfully and no longer reaches what it reached in A (9.1).

Normative sentences (a sentence carrying MUST, MUST NOT, SHOULD or MAY; up to a full stop followed by a space or a line end, a table cell counted as a block):

| | count | lines |
| --- | --- | --- |
| A | 294 | 209 |
| of A, found verbatim in B with the numbers mapped | 260 | |
| of A, changed under a listed entry | 34 | |
| of A, changed outside the lists | 0 | |
| of A, gone | 0 | |
| B | 294 | 209 |
| of B, not from A, listed | 0 | |
| of B, not from A, not listed | 0 | |

The 34 changed sentences are listed in part 3; none changes what a verifier does or answers by its listed change, and the rule 5 sentence among them also carries four citations of 9.1.

### 1.4 The items, part by part

| part | items |
| --- | --- |
| 3, normative sentences changed outside the lists, and gone | 0 |
| 4, tables against their paragraphs | 7 (one uncertain): 2 in Identity's answers table, 5 rows of Identity's check order |
| 5, things said once | 17 places, all held; 2 with differences (the copies of Identity's routes and of Money's payee pointer) |
| 6, word changes | 0 meanings changed; 3 notes |
| 9, meaning drift | 9 items (six citations by position, two numbered-line copies, one open parameter); 13 rule problems seen in B |

### 1.5 Where a record and the texts disagree

1. `report-pass-5.md`, part 6, item 9, says that whether Envelopes' types 2, 3 and 5 are never reused "is written nowhere in the text". B line 832 (A line 735, unchanged) says: "Types 2, 3 and 5 are not defined, and no such number is reused".
2. `report-pass-5.md`, part 1, says his sections stand word for word "save two renumbered citations". Three citation numbers changed, on two lines: "(Identity, rules 1, 5 and 27)" to "(Identity, rules 1, 5 and 8)" and "(§9)" to "(§8)" in **How an act is signed**, and "(Envelopes, rule 6)" to "(Envelopes, rule 3)" in **Hint** (part 7).
3. The brief's table says his sections are "changed by nothing but the two S4 lines and citation numbers". His §2 also carries S1's sentence, approved by him on 26 December as S1's brief records, and his §2 is followed by a paragraph not his, the lead's **Stated cost.** (part 7).
4. `his-sections-1-to-3.md` and A differ in three places that predate the passes (part 7).
5. `lead-edits.md`, merging S5, gives the reason for its rule 5 edit: the pass "named the rule by its position and not by its number". Nine more citations of that kind stand in B, in six places, and four rows of Identity's check-order table repeat four of them (9.1).

## 2. Rule by rule

One row per number of A, in A's order; the check blocks and titled blocks of A where they stood. "same words" means the rule's text in B is A's with its citation numbers mapped through the concordance and nothing else changed; for a check block, A's block with "Rule N. " before it. An entry is named as its record names it: S1 by its line in `pass-1-edits.md`; S2 by class and the line of S2's base that `pass-2-edits.md` gives ("S2 A, l.508"); S3 and S5 by their E numbers; S4 by its number in S4's brief; the lead's by the merge, from `lead-edits.md`. "Nothing for a verifier" closes each changed row whose change leaves what a verifier does and answers as A had it; the rows that do not are in part 9.

### 2.1 Identity

| old | new | title | finding | entry or quotation |
| --- | --- | --- | --- | --- |
| 1 | 1 | Genesis | changed, listed | S2 A, l.508: "field 0", "field 1" for "key 0", "key 1". Nothing for a verifier. |
| 2 | 2 | Several homes: the home rule, and its default | same words |  |
| 3 | 3 | A single home's security is the owner's | same words |  |
| 4 | 4 | Self-hosting is a trust model | same words |  |
| 5 | 5 | The verifier runs the checks | changed, listed | lead's, S5 merge: "(the paragraph after rule 56;" became "(rule 57;"; the range of the homeless procedure written as a list (S5 B.6). Nothing for a verifier from these words; four of its citations: 9.1. |
| titled block | titled block | Every verifier gives the same answer from the same inputs | same words | Moved to §7 by S3 E20, verbatim. |
| 6 | 6 | A signing key never adds to the identity chain | same words |  |
| 7 | 7 | A chain key signs only rotations | changed, listed | S2 A, l.526. Nothing for a verifier. |
| 8 | removed | Rule 8. Not written. | removed, listed | removed |
| 9 | removed | Rule 9. A client implements every layer it acts on. Not written here: the frame states it (§2, Client conformance). | removed, listed | removed; the concordance: the frame, §2, Client conformance |
| 10 | removed | Rules 10 and 11. Not written. | removed, listed | removed |
| 11 | removed | Rules 10 and 11. Not written. | removed, listed | removed |
| 12 | 51 | Anyone can find anyone | same words |  |
| 13 | 52 | A stolen signing key and the inbox | same words |  |
| 14 | 53 | A link needs both sides | changed, listed | S2 B, l.662: "displays". Nothing for a verifier. |
| 15 | 54 | Either side may end a link | same words |  |
| 16 | 55 | A link gives no authority | same words |  |
| 17 | 56 | Private links | same words |  |
| check block | 57 | Which value counts | changed, listed | S3 E2: the routes copy said once in the frame's Numbered lines; "at field 1 (type 3)" added. 9.2. |
| 18 | 19 | A home checks before it stores | same words |  |
| 19 | 20 | A home keeps and serves | same words |  |
| 20 | 21 | A home receipt for every chain act | same words |  |
| 21 | 22 | Rely on home receipts | same words |  |
| check block | 23 | Resolving an operator | same words |  |
| check block | 24 | Evidence counts only while its signer's chain keeps it | changed, listed | S4 edit 8: "two exceptions". Nothing for a verifier. |
| 22 | 25 | What a home serves besides the chain | same words |  |
| 23 | 26 | Consult the homes | changed, listed | S3 E42: "as rule 5 says" became "as §7 says"; the block it named stands in §7. Nothing for a verifier. |
| 24 | 27 | A home's own acceptance conditions | same words |  |
| 25 | 28 | Device-bound policies are never the default | same words |  |
| 26 | 29 | Why an owner rotates is the owner's business | same words |  |
| 27 | 8 | A valid rotation | changed, listed | S2 A, l.536 (seven "key N"). Nothing for a verifier. |
| 28 | 9 | A rotation counts once the homes receipt it | same words |  |
| check block | 10 | Which rotation counts, at a position | same words | Its citation of the homeless procedure: 9.1. |
| check block | 11 | What stops a chain | same words |  |
| 29 | 12 | One chain key, one rotation | changed, listed | S2 A, l.548. Nothing for a verifier. |
| 30 | 13 | First held wins, at each home | same words |  |
| 31 | 14 | Declarations ride on the chain key | changed, listed | S2 A, l.552. Nothing for a verifier. |
| titled block | titled block | The end | same words |  |
| 32 | 15 | Keep the two keys apart, and back both up | same words |  |
| 33 | 16 | Kept acts stay valid | same words |  |
| 34 | 17 | Acts left out or disowned are not valid | changed, listed | S2 A, l.563. Nothing for a verifier. |
| 35 | 18 | Sequences a rotation does not name | same words |  |
| 36 | removed | Rule 36. Not written. | removed, listed | removed |
| 37 | removed | Rules 37 to 39. Not written. | removed, listed | removed |
| 38 | removed | Rules 37 to 39. Not written. | removed, listed | removed |
| 39 | removed | Rules 37 to 39. Not written. | removed, listed | removed |
| 40 | 30 | The home rule decides between competing rotations | same words |  |
| check block | 31 | A fork of the identity chain | changed, listed | S2 B, l.605. Nothing for a verifier. |
| 41 | 32 | With no declared rule, the default | changed, listed | S4 edit 9: "the others are backups" became "the others hold and serve the acts, their receipts deciding nothing under this rule". Nothing for a verifier: rule 3 already lets an authoritative home's receipt alone make a rotation count. |
| 42 | 33 | A rule changed in a fork waits | same words |  |
| 43 | 34 | An outvoted home | same words |  |
| 44 | 35 | Two home receipts from one home: a conflict | same words |  |
| 45 | 36 | Dishonesty, proven at a position | same words |  |
| 46 | 41 | The way out of homes that are gone | changed, listed | S2 A, l.634. Nothing for a verifier. |
| check block | 42 | The homeless procedure | same words |  |
| 47 | 43 | A client first tries the old homes | same words |  |
| 48 | 44 | An old home objects | changed, listed | S2 A, l.642. Nothing for a verifier. |
| 49 | 45 | One objection undoes it | same words |  |
| 50 | 46 | Closure, by the operator's rotation | changed, listed | S2 A, l.646. Nothing for a verifier from the words; its citation for "gone": 9.1. |
| 51 | 47 | A home that closes says so | same words | Its citation "rule 41, the fourth step": 9.1. |
| 52 | 37 | Auditors for a single home | changed, listed | S2 A, l.620. Nothing for a verifier. |
| check block | 38 | Log summaries and audits | same words |  |
| check block | 39 | Inclusion proofs travel | same words |  |
| 53 | 48 | Both keys always get out | same words |  |
| 54 | 49 | The old homes' rotation always wins | same words |  |
| 55 | 50 | Re-homed without audit is never final by the next rotation | same words |  |
| 56 | 40 | Audit is the owner's choice | changed, listed | S2 A, l.630. Nothing for a verifier. |

### 2.2 Text

| old | new | title | finding | entry or quotation |
| --- | --- | --- | --- | --- |
| 1 | 1 | Every text field is canonical | changed, listed | S5 E7 (A.1): "(the frame, §3, Text in an act)". Nothing for a verifier. |
| 2 | 2 | The client normalizes for the user | same words |  |
| 3 | 3 | Plain text, always | changed, listed | S2 B, l.741. Nothing for a verifier. |
| 4 | 4 | A text format the client lacks still shows its text | changed, listed | S2 B, l.743 (the title too). Nothing for a verifier. |
| 5 | 5 | Warnings, not rules | changed, listed | S2 B, l.745. Nothing for a verifier. |
| 6 | 6 | What you sign is what you saw | changed, listed | S2 B, l.747. Nothing for a verifier. |
| 7 | 7 | UTF-8 | same words |  |
| 8 | 8 | One line break | same words |  |
| 9 | 9 | No control characters | same words |  |
| 10 | 10 | No trailing spaces or line break | same words |  |
| 11 | 11 | No noncharacters | same words |  |
| 12 | 12 | NFC | same words |  |
| 13 | 13 | Exactly, with the pinned tables | same words |  |
| 14 | 14 | What a Text act carries | changed, listed | S2 A, l.767; S5 E41 (A.2): "no other field". Nothing for a verifier. |

### 2.3 Envelopes

| old | new | title | finding | entry or quotation |
| --- | --- | --- | --- | --- |
| 1 | removed | Rules 1, 2 and 3. Not written here: the frame states them (§3, Encoding and conventions; §3, The shape of an act, Opening; §9, The nesting depth). | removed, listed | removed; the concordance: the frame, §3, Encoding; §3, The shape of an act, Opening; §8, The nesting depth |
| 2 | removed | Rules 1, 2 and 3. Not written here: the frame states them (§3, Encoding and conventions; §3, The shape of an act, Opening; §9, The nesting depth). | removed, listed | removed; the concordance: the frame, §3, Encoding; §3, The shape of an act, Opening; §8, The nesting depth |
| 3 | removed | Rules 1, 2 and 3. Not written here: the frame states them (§3, Encoding and conventions; §3, The shape of an act, Opening; §9, The nesting depth). | removed, listed | removed; the concordance: the frame, §3, Encoding; §3, The shape of an act, Opening; §8, The nesting depth |
| 4 | 1 | The signature scheme | same words |  |
| 5 | 2 | Canonical text | changed, listed | S2 A, l.879. Nothing for a verifier. |
| 6 | 3 | Hints never decide | changed, listed | S2 A, l.881. Nothing for a verifier. |
| 7 | removed | Rule 7. Not written here: the frame states it (§3, Public and private). | removed, listed | removed; the concordance: the frame, §3, Public and private |
| 8 | 4 | Identity acts are public | changed, listed | S2 A, l.887. Nothing for a verifier. |
| 9 | 5 | A new key for every object | same words |  |
| 10 | removed | Rule 10. Not written here: the frame states it (§3, Public and private; §3, Held, or not held). | removed, listed | removed; the concordance: the frame, §3, Public and private; §3, Held, or not held |
| 11 | 6 | A private act reaches its recipients with its key | changed, listed | S2 A, l.893. Nothing for a verifier. |
| 12 | 7 | A container that fails delivers nothing | same words |  |
| 13 | removed | Rules 13 and 14. Not written here: the frame states them (§3, Sequences; §3, Chains). | removed, listed | removed; the concordance: the frame, §3, Sequences; §3, Chains |
| 14 | removed | Rules 13 and 14. Not written here: the frame states them (§3, Sequences; §3, Chains). | removed, listed | removed; the concordance: the frame, §3, Sequences; §3, Chains |
| 15 | 8 | Forks | changed, listed | S3 E3: the encryption key's copy said once in the frame's Numbered lines, "at field 1" added; S5 E90 (B.6): "(rule 16)" became "(the frame, §3, Chains; the frame, §3, Order)", what the tombstone pointed at. Nothing for a verifier (5, 1.1). |
| 16 | removed | Rule 16. Order. Not written here: the frame states it (§3, Chains; §3, Order). | removed, listed | removed; the concordance: the frame, §3, Chains; §3, Order |
| 17 | removed | Rules 17, 18 and 19. Not written, and never reused. | removed, listed | removed |
| 18 | removed | Rules 17, 18 and 19. Not written, and never reused. | removed, listed | removed |
| 19 | removed | Rules 17, 18 and 19. Not written, and never reused. | removed, listed | removed |
| 20 | removed | Rule 20. Not written here: the frame states it (§4, `refs`). | removed, listed | removed; the concordance: the frame, §4, `refs` |
| 21 | 9 | Check the media against the work hash | changed, listed | S2 A, l.914. Nothing for a verifier. |
| 22 | 10 | A size that does not match is shown | changed, listed | S2 A and B, l.916 (the title too). Nothing for a verifier. |
| 23 | removed | Rule 23. Not written: Money, rule 2. | removed, listed | removed; the concordance: Money, rule 2 |
| 24 | 11 | A bake is never withdrawn | changed, listed | S2 B, l.920; S4 edit 12: the frame's §2 sentence as it now reads. Nothing for a verifier. |
| 25 | removed | Rule 25. Not written: the frame, §7. | removed, listed | removed; the concordance: the frame, §7. S4 edit 13 reworded it ("the three verbs are the frame's (the frame, §7)") before S5 removed it |
| 26 | 12 | Operated by identities | same words |  |
| 27 | 13 | What relays check | same words |  |
| 28 | removed | Rule 28. Not written: a relay's statement of what it holds is no act of the core, and how a relay program states what it does is Development's (the frame, §7; Development, §3). | removed, listed | removed; the concordance: the frame, §7; Development, §3. Its first clause is said otherwise at the frame's §7: note 3 below |
| 29 | 14 | Storage and delivery policy | same words |  |
| 30 | 15 | Nothing under a specification the client lacks | changed, listed | S5 E15 (A.1): "(the frame, §2, Client conformance)". Nothing for a verifier. |
| 31 | 16 | Adopted by opt-in | same words |  |
| 32 | removed | Rule 32. Not written here: Text states it (Text, rules 3 and 4; the frame, §5, unchecked). | removed, listed | removed; the concordance: Text, rules 3 and 4; the frame, §5, unchecked |

### 2.4 Money

| old | new | title | finding | entry or quotation |
| --- | --- | --- | --- | --- |
| 1 | 1 | The pointer that counts | changed, listed | S2 B, l.1083; S3 E4: said once in the frame's Numbered lines. 9.3. |
| 2 | 2 | The two pots change with different keys | same words |  |
| 3 | 3 | Which pot: the receiver's to say | same words |  |
| 4 | 4 | For an agreement | same words |  |
| 5 | 5 | The payee accepts its rails | changed, listed | lead's, S5 merge: the marker "(open: the lead)" removed. Nothing for a verifier. |
| 6 | 6 | The payment cMIP is the rail Module's | same words |  |
| 7 | 7 | Who signs an invoice | same words |  |
| 8 | 8 | An invoice binds nobody | changed, listed | S2 B, l.1101. Nothing for a verifier (6). |
| 9 | 9 | Checked by the rail Module's rule | same words |  |
| 10 | 10 | A trusted party, named | same words |  |
| 11 | 11 | Who brings a receipt in | same words |  |
| 12 | 12 | What a receipt carries of the payer | same words |  |
| 13 | 13 | A payment names what it answers | same words |  |
| 14 | 14 | Who closes an invoice | same words |  |
| 15 | 15 | Settled or not settled | same words |  |
| 16 | 16 | The refund route | same words |  |
| 17 | 17 | Client conformance | same words |  |

### 2.5 Agreements

| old | new | title | finding | entry or quotation |
| --- | --- | --- | --- | --- |
| 5.1.1 | 5.12.1 | An agreement is a party wherever a party can be | same words |  |
| 5.1.2 | 5.12.2 | How an agreement signs | changed, listed | S2 A, l.1486: "fields 1, 2, …". Nothing for a verifier. |
| titled block | titled block | An agreement has no vault, no routing declaration and no rotation | same words |  |
| 5.2.1 | 5.1.1 | Named by fingerprint | same words |  |
| 5.2.2 | 5.1.2 | The words are a Text act | same words |  |
| 5.2.3 | 5.1.3 | What the Terms use, and nothing else | same words |  |
| 5.2.4 | 5.1.4 | Every act finds its text | changed, listed | S2 B, l.1357. Nothing for a verifier. |
| 5.2.5 | 5.1.5 | Words not held | changed, listed | S1, pass-1-edits.md l.22: "(the frame, Appendix B)"; S2 B, l.1359. Nothing for a verifier. |
| 5.2.6 | 5.1.6 | The pair | same words |  |
| 5.3.1 | 5.2.1 | No Terms are nobody's | same words |  |
| 5.4.1 | 5.3.1 | Nothing counts before the completion | same words |  |
| 5.4.2 | removed | 5.4.2. Not written, and never reused. | removed, listed | removed |
| 5.4.3 | 5.3.2 | What an assent counts for | same words |  |
| 5.4.4 | removed | 5.4.4. Not written, and never reused. | removed, listed | removed |
| 5.4.5 | 5.3.3 | What a counter signature cancels | same words |  |
| 5.5.1 | 5.4.1 | Nothing is replaced | same words |  |
| 5.5.2 | 5.4.2 | The ending condition | same words |  |
| 5.5.3 | 5.4.3 | No dissolving with an obligation not met | same words |  |
| 5.5.4 | 5.4.4 | The closing pointer | same words |  |
| 5.5.5 | 5.4.5 | Which dissolution is first | same words |  |
| 5.6.1 | 5.5.1 | Two names, and one answer | same words |  |
| 5.6.2 | removed | 5.6.2. Not written, and never reused. | removed, listed | removed |
| 5.6.3 | 5.5.2 | In whose name, and no later delegation | same words |  |
| 5.6.4 | 5.5.3 | A power, against the agreement's end and its own | same words |  |
| 5.7.1 | 5.6.1 | One line per signer, within one agreement | same words |  |
| 5.7.2 | 5.6.2 | A fork of the line | same words |  |
| 5.8.1 | 5.9.1 | A keeper is a relay | same words |  |
| 5.8.2 | 5.9.2 | An act exists where the Terms say | same words |  |
| 5.8.3 | 5.9.3 | How many keepers | same words |  |
| 5.8.4 | 5.9.4 | What a cMIP needs | same words |  |
| 5.8.5 | 5.9.5 | Anchoring | same words |  |
| 5.8.6 | 5.9.6 | No stated record, no condition on one | same words |  |
| 5.9.1 | 5.10.1 | The settlement is a knot | same words |  |
| 5.9.2 | 5.10.2 | The price is a statement of the Terms | same words |  |
| 5.10.1 | 5.11.1 | A role has a spot | same words |  |
| 5.10.2 | 5.11.2 | A filling | same words |  |
| 5.10.3 | 5.11.3 | Two classes | same words |  |
| 5.10.4 | removed | 5.10.4 and 5.10.5. Not written, and never reused. | removed, listed | removed |
| 5.10.5 | removed | 5.10.4 and 5.10.5. Not written, and never reused. | removed, listed | removed |
| 5.10.6 | 5.11.4 | Nothing that follows reaches a filling | same words |  |
| 5.10.7 | 5.11.5 | What a filling has | same words |  |
| 5.12.1 | 5.7.1 | A fork is a fork | same words |  |
| 5.12.2 | 5.7.2 | Which forks | same words |  |
| 5.12.3 | 5.7.3 | Both tips stop | same words |  |
| 5.12.4 | 5.7.4 | The resolve | same words |  |
| 5.12.5 | 5.7.5 | A power to resolve | same words |  |
| 5.12.6 | 5.7.6 | What others relied on stands | same words |  |
| 5.12.10 | 5.7.7 | A disputed act | same words |  |
| 5.12.7 | 5.7.8 | A resolve that resolves nothing | same words |  |
| 5.12.8 | removed | 5.12.8. Not written, and never reused. | removed, listed | removed |
| 5.12.9 | 5.7.9 | A client's duty | changed, listed | S2 B, l.1429. Nothing for a verifier. |
| 5.13.1 | 5.8.1 | The fields that knot | same words |  |
| 5.13.2 | 5.8.2 | An act names what it relied on | same words |  |
| 5.13.3 | 5.8.3 | Act B after act A | changed, listed | S5 E30 (A.1): "(the frame, §3, Order)". Nothing for a verifier. |
| 5.13.4 | 5.8.4 | Order from naming | same words |  |
| 5.14.1 | 5.13.1 | Standing, and nothing more | same words |  |

### 2.6 Development

| old | new | title | finding | entry or quotation |
| --- | --- | --- | --- | --- |
| 1 | 1 | Named by its act | same words |  |
| 2 | 2 | Types by specification | same words |  |
| 3 | 3 | The creator's signature | same words |  |
| 4 | 4 | Never updated | same words |  |
| 5 | 5 | Data formats outlive Modules | same words |  |
| 6 | 6 | One numbering | same words |  |
| 7 | 7 | What a task asks | same words |  |
| 8 | 8 | Only the tasks it declares | same words |  |
| 9 | 9 | Modules within cMIPs | same words |  |
| 10 | 10 | Unchecked until adopted | same words |  |
| 11 | 11 | Adoption by opt-in | changed, listed | S2 B, l.1699; S5 E32 (A.1): "(the frame, §2)". Nothing for a verifier. |
| 12 | 12 | Moving off a cMIP | same words |  |
| 13 | 13 | Signing what it computes | changed, listed | S2 B, l.1705. Nothing for a verifier. |
| 14 | removed | Rule 14. Not written, and never reused. | removed, listed | removed |
| 15 | 14 | Usage is evidenced by a party, never by the Module | same words |  |
| 16 | removed | Rule 16. Not written, and never reused. | removed, listed | removed |
| 17 | 15 | No core registry | same words |  |
| 18 | 16 | New act types need no task | same words |  |
| 19 | removed | Rule 19. Not written: an agreement names cMIPs in its sockets and, as a power's sort, a kind's cMIP (Agreements, §3), and nowhere else, and what Terms name in `relies_on`, a specification published as an act among them, is relied on and fills no socket (Agreements, 5.2.3); what a client signs under a specification it does not implement is the frame's (the frame, §2, Client conformance) and Envelopes' (rule 30). | removed, listed | removed; the concordance: Agreements, §3; Agreements, 5.1.3; the frame, §2, Client conformance; Envelopes, rule 15. Two of its clauses are written nowhere else in B: note 3 below. |
| 20 | 17 | Add, never subtract | same words |  |
| 21 | removed | Rule 21. Not written, and never reused. | removed, listed | removed |
| 22 | 18 | A rule names its machine | same words |  |
| 23 | 19 | The rule decides; the text explains | same words |  |
| 24 | 20 | A mismatch is a bug | same words |  |
| 25 | removed | Rule 25. Not written, and never reused. | removed, listed | removed |
| 26 | 21 | One root, seven names | changed, listed | S1, pass-1-edits.md l.6: "(the frame, §3, Encoding)"; S2 A, l.1738. Nothing for a verifier. |
| 27 | 22 | A successor changes the prefix | same words |  |

Notes to part 2:

1. The moves are S1's and S3's, all listed: Identity's §4 regrouped by rule 5's order, rules 53 to 55 moved from "The audit" to "The escape, and the way out with both keys" (S1, its report §2); Agreements' sections reordered (S1); the block "Every verifier gives the same answer from the same inputs" moved from Identity's §4 to its §7 (S3 E20). No rule moved between parts.
2. The nine check blocks became rules 10, 11, 23, 24, 31, 38, 39, 42 and 57 of Identity, each title the block's opening phrase and each text the block's (S5 B.1); the three titled blocks stand unnumbered with their texts unchanged, "The end" still directly after the rule that was 31 and is 14, "An agreement has no vault, no routing declaration and no rotation" still directly after the rule that was 5.1.2 and is 5.12.2, so the citations "rule 14, The end" and "5.12.2" still reach them.
3. Three removed tombstones carried words of their own. Identity's rule 9 ("A client implements every layer it acts on") is the frame's §2, as it said. Envelopes' rule 28, "a relay's statement of what it holds is no act of the core", is said otherwise at the frame's §7: "Nothing a relay says is trusted unless it is signed: a relay's word about what it holds, what it has seen or when, counts only as the signed act of the identity that operates it." Development's rule 19 said: "Rule 19. Not written: an agreement names cMIPs in its sockets and, as a power's sort, a kind's cMIP (Agreements, §3), and nowhere else, and what Terms name in `relies_on`, a specification published as an act among them, is relied on and fills no socket (Agreements, 5.2.3); what a client signs under a specification it does not implement is the frame's (the frame, §2, Client conformance) and Envelopes' (rule 30)." The concordance gives "removed; Agreements, §3; Agreements, 5.1.3; the frame, §2, Client conformance; Envelopes, rule 15". Agreements' §3 (B line 1288) gives the sockets and a power's sort, and its 5.1.3 (B line 1416) what `relies_on` names; neither says that an agreement names cMIPs there "and nowhere else", nor that what `relies_on` names "fills no socket", and no other sentence of B says either (Development's rule 16 says "it fills no socket" of a cMIP's own act types). Both follow from the frame's §6, "Every field of an act that names a cMIP as the answer is a socket, and nothing else is", so a verifier loses nothing; the words are gone.

## 3. Normative sentences changed outside the lists, and the sentences gone

None. Every normative sentence of A stands in B, verbatim once its numbers are mapped (260) or changed under a listed entry (34); no normative sentence of B is new. No sentence was dropped as a duplicate and none moved into a table: S3's tables and S3's and S5's dropped words carry no MUST, MUST NOT, SHOULD or MAY, as their reports say and as the count shows.

The 34 sentences changed under listed entries, for the record of check 2. Each changes nothing for a verifier: the change is a client's verb, the name of a map entry, a pointer to the same place, or the words its entry gives. The rule 5 sentence (A line 475) also carries four citations of 9.1, which come from the renumbering and not from the lead's edit named for it.

| A line | B line | where in A | entries | what changed |
| --- | --- | --- | --- | --- |
| 68 | 298 | frame, 3. The act, Written for people | S4 edit 6 | "section" → "appendix" |
| 186 | 219 | frame, 5. The answers | S5 E55 (A.5) | "made," → "made (Money, §2)," |
| 233 | 309 | frame, 7. The header, and the three verbs | S2 B, l.301 | "shown" → "displayed" |
| 235 | 266 | frame, 7. The header, and the three verbs | S2 B, l.258 | "shows" → "displays" |
| 465 | 510 | Identity, 4. The validity rules, The genesis | S2 A, l.508 | "key" → "field"; "key" → "field" |
| 475 | 520 | Identity, 4. The validity rules, The checks on every act | lead's, S5 merge | "(the paragraph after rule 56;" → "(rule 57;" |
| 483 | 539 | Identity, 4. The validity rules, The checks on every act | S2 A, l.526 | "key" → "field"; "key" → "field" |
| 497 | 649 | Identity, 4. The validity rules, Finding, links and routes | S2 B, l.662 | "shows" → "displays" |
| 533 | 543 | Identity, 4. The validity rules, Rotations, what they keep and leave out | S2 A, l.536 | "key" → "field"; "key" → "field"; "key" → "field"; "key" → "field"; "key" → "field"; "key" → "field"; "key" → "field" |
| 568 | 600 | Identity, 4. The validity rules, Competing rotations | S4 edit 9 | "are backups;" → "hold and serve the acts, their receipts deciding nothing under this rule;" |
| 587 | 629 | Identity, 4. The validity rules, The escape | S2 A, l.642 | "key" → "field" |
| 597 | 613 | Identity, 4. The validity rules, The audit, and the way out with both keys | S2 A, l.620 | "key" → "field"; "key" → "field" |
| 609 | 619 | Identity, 4. The validity rules, The audit, and the way out with both keys | S2 A, l.630 | "(key" → "(field" |
| 672 | 749 | Text, 4. The validity rules, What a client shows | S2 B, l.741 | "show" → "display"; "show" → "display" |
| 674 | 751 | Text, 4. The validity rules, What a client shows | S2 B, l.743 | "show" → "display"; "show" → "display" |
| 676 | 753 | Text, 4. The validity rules, What a client shows | S2 B, l.745 | "show" → "display" |
| 676 | 753 | Text, 4. The validity rules, What a client shows | S2 B, l.745 | "show" → "display" |
| 678 | 755 | Text, 4. The validity rules, What a client shows | S2 B, l.747 | "show" → "display"; "show" → "display"; "show" → "display" |
| 678 | 755 | Text, 4. The validity rules, What a client shows | S2 B, l.747 | "show" → "display" |
| 678 | 755 | Text, 4. The validity rules, What a client shows | S2 B, l.747 | "shown" → "displayed"; "showing" → "displaying" |
| 698 | 775 | Text, 4. The validity rules, The Text act | S2 A, l.767; S5 E41 (A.2) | "key" → "field"; "key" → "field"; "key," → "field," |
| 702 | 779 | Text, 5. The task | S2 A, l.771 | "key" → "field" |
| 703 | 780 | Text, 5. The task | S2 B, l.772 | "shown" → "displayed" |
| 705 | 782 | Text, 5. The task | S2 B, l.774 | "shows" → "displays" |
| 766 | 863 | Envelopes, 3. The data each act carries, Type 0, Bake | S2 A, l.841 | "key" → "field" |
| 842 | 917 | Envelopes, 4. The validity rules, Forks and order | S3 E3; S5 E90 (B.6) | "(rule 16)." → "(the frame, §3, Chains; the frame, §3, Order)." |
| 1014 | 1215 | Money, 3. The data each act carries, Header lines of Money | S2 B, l.1167 | "show" → "display" |
| 1038 | 1118 | Money, 4. The validity rules, The payment | S2 B, l.1101 | "show" → "display"; "shown" → "displayed" |
| 1270 | 1645 | Agreements, 3. The data each act carries, Header lines of Agreements | S2 B, l.1539 | "show" → "display" |
| 1301 | 1420 | Agreements, 4. The validity rules, 5.2 The words, and what the Terms use | S1, pass-1-edits.md l.22; S2 B, l.1359 | "show" → "display"; "§7)." → "Appendix B)." |
| 1412 | 1482 | Agreements, 4. The validity rules, 5.12 Forks | S2 B, l.1429 | "show" → "display"; "show" → "display" |
| 1555 | 1752 | Development, 3. The data each act carries, Kinds | S2 B, l.1646 | "shows," → "displays," |
| 1620 | 1805 | Development, 4. The validity rules, Adoption | S2 B, l.1699 | "show" → "display" |
| 1626 | 1811 | Development, 4. The validity rules, The client | S2 B, l.1705 | "show" → "display" |

## 4. The tables against their paragraphs

Each table of B read row by row against the paragraph of A it came from (`pass-3-edits.md` E19, E21 to E24, E26, E27), with A's numbers mapped; then the rows and lines S4 and S5 changed in them (S4 edit 10; S5 E1 to E6, E29, E64 to E78; the lead's row 12). In every table each row carries the paragraph's answer word, the paragraph's words for the case, and the rule the paragraph cited for it; no case of a paragraph is missing from its table; no row adds a case. What differs is below.

**Identity, the answers (§7), 14 rows from A line 477.** Row for row the paragraph's 15 statements, less the one S5 took out of the table, with two items:

1. The framing. A: "A verifier that cannot tell answers unchecked: not valid under rule 34 needs the line of every kept tip of the rotation rebuilt and the act in none of them; a rotation built on a rotation the verifier does not hold, and every act bound to it, is unchecked; where an objection that would make a homeless rotation not valid is itself unchecked, the position is unchecked." The lead-in governed those three statements. B: the row "| unchecked | a verifier that cannot tell | none cited |" removed and, between the table's lead-in and the table, "Where a verifier cannot tell, it answers unchecked (the frame, §5); the rows below say of what." (S5 E64, E65, as S5's brief A.8 gives it). The sentence now stands over all fourteen rows, seven of which give another word than unchecked (invalid once, not valid four times, fork, as shown). Each row still carries its own answer word, so nothing changes for a verifier who reads the rows; read as written, "the rows below say of what" claims more than A's lead-in did. The row it governed in A, "| unchecked | not valid under rule 17 needs the line of every kept tip of the rotation rebuilt and the act in none of them | rule 17 |", now reads as a case of unchecked whose "of what" is a condition of not valid: the paragraph's words, without the lead-in that made them a sentence.
2. The row "| not valid | a receipt its operator's rotation did not keep | rule 22 |". A: "a receipt its operator's rotation did not keep (rule 21)". The statement is that of the block that stood, unnumbered, two blocks under rule 21 in A, "Evidence counts only while its signer's chain keeps it" ("every other receipt outside the operator's later counting rotation's kept ancestry is not valid"), now rule 24; rule 21, now 22, "Rely on home receipts", does not say it. The row cites rule 22. Item 9.1 (c).

The citations S5 added where A cited none (S5 E66 to E72): "rules 30 and 45" for a rotation that passes its checks and does not count (rule 30 says the other "is not valid", rule 45 that the homeless rotation "is not valid, naming the objection"); "rule 16" for an act below a kept tip whose line is not rebuilt (rule 16: "what lies below it is unchecked"); "the frame, §5, unchecked" for an act named and not held, a rotation built on one not held, and the position under an unchecked objection; "the frame, §3, Fork; the frame, §3, Numbered lines" for the fork row; "the frame, §5, as shown" for the as-shown row. Each place cited says what its row says. "evidence whose signer's chain cannot be resolved" stays "none cited", as A cited none (S5 report, part 3, item 9).

**Envelopes, the answers (§7), 18 rows from A line 884.** Row for row the same. The paragraph's sentence after its invalid list, "Where a check of this part shows invalid, that is the answer whatever else the verifier cannot read (rule 30).", is the sixth invalid row, "| invalid | where a check of this part shows invalid, that is the answer whatever else the verifier cannot read | rule 15 |": the same words, a precedence written where a case stands (S3's report, part 5). S5 added "the frame, §3, Public and private" for a private act not opened (that section says such an act is held in part and "answers unchecked for it") and "the frame, §5, as shown" for the as-shown row.

**Money, the answers (§7), 30 rows from A line 1064.** Row for row the same. S5 added "the frame, §3, Public and private", "the frame, §5, unchecked" (for "whatever rests on any of these": §5, "An answer that depends on an unchecked answer is unchecked") and "the frame, §5, as shown"; each holds.

**Agreements, the answers (§7), 58 rows from A line 1428.** Row for row the same, "Invalid: as the list of §3 says, in its order:" as the first row. S5 added "the frame, §3, Public and private" for a private act not opened.

**Development, the answers (§7), 23 rows from A line 1664.** Row for row the same; the eight "not a Development act" rows cite "this part's §3", the format, where A gave no rule; the paragraph's two closing sentences stand after the table verbatim.

**Identity, the check order (rule 5), 12 rows.** Row for row the items of rule 5's sentence, in its order, each with the rules the sentence names, row 12 as the lead's edit made it. Four rows carry the citations of 9.1 (b): row 7, "| 7 | log summaries and audits | rule 37 |"; row 8, "| 8 | the homeless procedure | rules 41, 43, 44, 45 and 48 to 50 |"; row 10, "| 10 | resolving an operator | rule 22 |"; row 11, "| 11 | which rotation counts | rule 9 |". Row 5, "| 5 | the home receipt checks | rules 21, 22 and 37 |", is uncertain in the same way (9.1 (b)).

**Agreements, the check order (under §3, Invalid, of this part), 8 rows.** Row for row the eight items of the bullet's list, in its order, each with its rule; row 8 reads "the frame, §3 and §5" (S5 E29), as the bullet now does.

**Text, the answers (§7), 8 rows, new.** No paragraph stood in A. Read against Text's rules 1, 4, 13 and 14, Text's §3 ("No chain, no tag") and Identity's rules 7 and 17, which the two rows of S4 edit 10 cite: each row says what its rules say.

## 5. The things said once

S3's seventeen places, each copy of A read against the place kept in B and the pointer left; then S1's pointer edits and S2's one pointer.

**1.1 The numbered line: three copies, kept once in the frame's §3, "Numbered lines" (B lines 159 to 162).** The kept place reads: "A verifier follows a numbered line from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked line counts. Two acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts from there; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation (Identity, rules 16 and 17)." Each pointer, "(the frame, §3, Numbered lines)", names that subsection.

- Identity's routes (A line 505, "Which value counts"; B rule 57): held, with one difference: A's copy said "so that none counts", the kept place says "so that none counts from there". 9.2. The residue adds "at field 1 (type 3)", which type 3's format table gives (field 1, `previous`).
- Envelopes' encryption key (A rule 15; B rule 8): held; the kept place is this copy's words with "line" for "chain". The copy's own clause, "the key it carries is the identity's counting encryption key (§2)", stands in the residue as "the key carried by the act that counts is the identity's counting encryption key (§2)"; "at field 1" is added, as Envelopes' §3 "Which chain this part reads" and type 4's table say.
- Money's payee pointer (A rule 1; B rule 1): held, with differences: A's copy said "are a fork:" with no "from that point, from the start for two of version 1, so that none counts", which the kept place now adds; it said "shows the fork to the payee", kept in the residue as "A client displays a fork of the line to the payee, who resolves it by rotating", beside which the kept place adds "warns the owner"; and it said "the payee's later rotation" where the kept place says "the owner's". Its own words "in `previous`", "all signed for one `payee`" and "its `rails` are the flow" stand in the residue. 9.3.

**1.2 The everyday act: five copies (Text, Envelopes, Money, Agreements, Development, each in its §3), kept in Identity's §2, Everyday act, and Identity's rule 7.** Held, all five. The copies said "an everyday act of its signer (Identity, §2), signed with the signing key, carrying `signer`, `binding` and `prev`, and lying in one of the signer's sequences" (Text's lacked the `signer`, `binding`, `prev` clause); the kept definition reads "every act of an identity but its chain acts. It is signed with the signing key, carries `signer`, `binding` and `prev`, and lies in one of the identity's sequences (the frame, §3, Sequences)", "of an identity" and "the identity's" where the copies said "of its signer" and "the signer's", which is the same act. Each pointer, "(Identity, §2)", names it. What each copy carried of its own part stays: Agreements' "each is public or private as its signer chooses (the frame, §3)", Money's sentence on which of its acts are public.

**1.3 Scheme 3: three copies, kept in the frame's §8, The founding signature schemes.** Held. Identity's table paragraph (A line 310) said "Scheme 3 is named and not given, and its number is never reused (the frame, §9)"; B says "Scheme 3 is named and not given (the frame, §8)", the frame saying "and its number is never reused". Identity's form line kept every word and gained the pointer; Envelopes' "after scheme 3, which is named and not given" is "after scheme 3 (the frame, §8)".

**1.4 The fingerprint fixed at the freeze: four copies (Text, Envelopes, Money, Agreements, each in its §6), kept in the frame's §8, The fingerprints of this document.** Held. The copies said "is fixed at the freeze, by the frame's recipe (§9)"; the kept bullet gives each chapter a fingerprint "computed from the chapter's own text by the recipe Development's part gives", named at field 0 of the inside, "fixed at the freeze". Money keeps "`MONEY`" and "a declaration of this part names it as its specification"; Agreements keeps "`AGREEMENTS`". The four residues now read as a bold label and a pointer with no verb, "**The fingerprint of this part** (the frame, §8); an act of Text names it at field 0 of the inside."; nothing of their content is lost.

**1.5 The route to a Text act: the frame's enumeration dropped, and Envelopes' bullet split.** Held. The frame's §4 `text` kept its rule and says, for the enumeration, "The route is each layer's: each part names, in its §3, the field by which its acts reach their Text act." The enumeration of A ("an act of Money by its own `text`, or through the act it serves, answers or closes; Terms by `body`; a Statement through the Terms it names; an act of Envelopes by the field its format gives; an act of Development by its field 9") is said, and more, by Money's §3 "The route to a text", Agreements' §3 "This part's route to a text", Envelopes' §3 "The route to a text" (the sentence S3 split, verbatim, from the kind-line bullet S1 had moved to §8) and Development's §3 "Development's route to a text".

**S1's pointer edits** (`pass-1-edits.md`, lines 4 to 25; 29 occurrences): each new target exists and holds what was pointed at: "Appendix A" (the human forms, four occurrences); "§3, Encoding" (three); "(§8, Header lines of Development)", since S5 E63 "(§8)"; and "(the frame, Appendix B)" (twenty-one) for the template, the common lines, the kind line, the chain line, `for`, the form of a line, counted from 1, No line and the matching, all of which Appendix B holds. Line 3 of that file is his §2 sentence, a change of words, read in part 7.

**S2's pointer**: the preface's *Stated cost* description points to "(§2)"; the frame's §2 holds, after his last paragraph, the paragraph "**Stated cost.** A consequence a rule has that the core accepts and does not mend is marked *stated cost*, written beside the rule so that nobody builds as if it were not there." Held.

No copy carried a condition, an answer or an exception of its own part that the kept place lacks. Where the kept place says more than a copy did (the two clauses Money's copy lacked), part 9 reads what that adds.

## 6. The word changes

**"Key" to "field".** S2 changed 97 lines (135 words, class A) and S5 15 more (E34 to E48, A.2). Every one of S2's is "key N", "keys N", "Key N" or the "key" header cell of a format table, so a map entry: where a line holds a cryptographic key as well ("carries its content key at key 5 of the outside", "the signing key its key 0 declares", "a next chain key at key 3", "the key and the nonce at key 4"), only the numbered word changed. S5's are the leftovers its brief named ("No other key is written." six times, "is a missing key", "and no other key" twice, the frame's "whose key each format gives", Money's "the keys of their fields" twice, Agreements' "missing or unknown field number" and two bullets of its §6). No cryptographic key became a field. Changed in meaning: none.

Two notes. First, a map key that was meant and did not change, and that no record lists: Development's format table, field 14, "| 14, needs | no | `[+ uint]`: the keys that an act naming this cMIP in a socket must carry for it, in every case, by their keys in the format of the layer whose socket it fills, ascending, without repeats, …" (B line 1728; A line 1531 the same). The other "key" left in the map sense are those S2's report and S5's brief name (his line and its twin at the frame's §3, CBOR's word in Encoding, the preface's Field N bullet and Text's "a map's key included", and the CDDL comments). Second, S5 E43 makes the frame's §4 read "and `text`, a field of the payload whose field each format gives" (B line 179): a field whose field; the meaning, the number each format gives the field, is unchanged and the words no longer say it.

**"Show" to "display".** S2 changed 45 lines, 69 verbs (class B). Each is a client's act (or, in Text's task 4 and rule 4, the rendering a format gives a client): a client displays an act, a text, a warning, a fork, an answer beside a header, a position counted from 1. None was the answer word: "shown" as the frame's §5 answer stands everywhere it stood (118 times by S2's count), as does "shown after"; "shown so by the client" and the marking "shown, not compared" were left, as S2's brief said. Changed in meaning: none.

Sentences to reread, none changed in meaning:

- Money rule 8 (B line 1118): "*Client conformance:* beside an invoice addressed to its user, a client MUST display whether it serves an act the user signed, and which (M3); an invoice serving nothing the user signed is displayed so." The same rule says "this part answers shown of `serves`"; "displayed so" is the client's display of "serving nothing", not the answer, so the change is a client's verb.
- Envelopes rule 10 (B line 924) now says "nor does what a client displays under rule 6 of a key that does not open", while rule 6 (B line 909) keeps "a key that does not is ignored, and shown so by the client": one act of the client under two verbs. Both are client conformance with no answer resting on them.
- Text rule 4's title, "A text format the client lacks still displays its text.", has the format as its subject where the client displays (S2's report, part 3).

Counts: key to field, 112 lines (S2 97, S5 15), no meaning changed; show to display, 45 lines, no meaning changed; one map-sense "key" left unlisted; one sentence garbled in its words and not in its meaning.

## 7. His sections

The frame's §1, §2 and the definitions that open §3, B (lines 44 to 88) against A (lines 5 to 47) and against `his-sections-1-to-3.md`.

**B against A.** Word for word, save:

1. §1, S4 edit 1 (his line, the ledger of 28 December as S4's brief cites it): after "**The core** is the frozen part of the protocol." B adds "It is less a protocol than a building ground: one head everyone shares, an identity and a text that are the same for all, and as many arms and legs as people build on it, each working with its own set of community rules and sharing common implementations where they wish."
2. §2, S1 (`pass-1-edits.md` line 3, his approval of 26 December as S1's brief records it): "Each stop lives where its act lives: what ends an act of a layer is that layer's part." became "What ends an act of a layer, where anything does, is that layer's part: no layer above ends an act below it." The brief's table does not name this change among the exceptions (1.5).
3. §2: after his last paragraph, "**Client conformance.** …", stands a paragraph that is not his, "**Stated cost.** A consequence a rule has that the core accepts and does not mend is marked *stated cost*, written beside the rule so that nobody builds as if it were not there." (S2 C.1 wrote it inside his paragraph; the lead moved it out at the S2 merge, `lead-edits.md`). His paragraph itself ends as in A.
4. §3, S4 edit 2 (his line, the same ledger): "**Anchoring**: an act pointing to a record outside MOR, to state that the act existed at that point in time. Time is defined by that record, never by MOR." became "**Anchoring**: the entry of an act, by its act id, in a record outside MOR, which shows that the act existed by that point of the record; the proof stands beside the act, in an act that points to the record. Time is defined by that record, never by MOR." For a verifier: nothing, since only Agreements reads an anchoring (the frame's §3, Order, B line 168) and its rule 5.9.5 reads it through the anchoring task's answer, in A as in B.
5. Citation numbers: "(Identity, rules 1, 5 and 27)" became "(Identity, rules 1, 5 and 8)" and "(§9)" became "(§8)", in **How an act is signed**; "(Envelopes, rule 6)" became "(Envelopes, rule 3)", in **Hint**. Each maps through the concordance to the same rule or section.

No other word differs.

**A against `his-sections-1-to-3.md`.** Three differences, all older than the passes (A has them, B keeps them):

1. **How an act is signed**: the reference says "A verifier that does not implement the scheme MUST NOT treat the act as valid: it answers **unchecked** (§5)."; A and B say "Every verifier implements both founding schemes (§9); no act is unchecked for its scheme." (B: "(§8)"). `report-schemes.md` records the change as the schemes work's; the reference file was not brought up to date.
2. **Public and private**: the reference ends "(rules 7 and 8)"; A and B end "(§3, Public and private)".
3. **The signer's line**: the reference ends "(Identity; rule 4)"; A and B end "(Identity; §3, Sequences)".

The reference also has the §2 sentence and the Anchoring line as they stood before S1 and S4, as its header says it would.

## 8. The frame's new matter against the body

**The preface, "How to read this document" (B lines 5 to 42), sentence by sentence.**

- The readers and their order: as the frame says; "Every client implements Identity, Text and Envelopes (§2)" is §2's.
- The reserved words: "what a Module computes in its own words is kept apart from them (§5)" is §5's; "a cMIP answers in those words, with its ground, and what else it says is its own (§6)" agrees with §6 ("A cMIP checks an act and gives its answer in the words of §5, with its ground"). Identity's task 1 says otherwise: "It produces the cMIP's own answer, in its own words, kept apart from the core's (the frame, §5)" (B line 661, A the same). §6 and task 1 disagreed in A; the preface sides with §6 (S2's report, part 9, item 3). Rule problem 1 in 9.6.
- The three markings: *Stated cost* and *Included commentary* say what §2 and §1 say. *Client conformance* repeats his §2: "a rule that only the signer's own client can honour". The text puts that marking on rules any client honours as a reader, not only the signer's: Text's rule 3 ("every client MUST be able to display the text of every Text act"), Appendix A's reader rules, Appendix B's matching, Money's rule 8 (the client of the invoice's addressee). The preface states his definition faithfully; the practice is wider than the definition.
- **Bold.** "A term in bold is defined where it first appears, and is defined once." Practice: *act* is bold in his §1 and his §3, *fork* twice in his §3 Fork, *shown* in his §2 and in §5, *statement* in Appendix B (a header line) and in Agreements' §2 (the act), each older than the passes (S2's report, part 1, "bold twice or more"); and S2's inventory counts 108 terms used before the place that defines them, of which the primer carries 20 and S5 gave four a pointer. The second sentence, on bold labels, is the practice.
- **Field N.** Agrees with Encoding's Keys ("This document calls such an entry a field, and writes it field N."); the practice holds, with the "key" left in the map sense listed in part 6.
- **Counted from 1.** Agrees with Appendix B ("A position that the bytes count from 0 MUST be displayed counted from 1.").
- **Numbers are stable from the freeze.** Holds of rules, renumbered before the freeze. Of the other numbers it says those retired before the freeze "are already so named", "Not written": each retired number is named where it falls, but in several words: "not written, and never reused" (Identity's types and the format tables' fields), "not given, and never reused" (tasks; Development's kinds), "not defined, and no such number is reused" (Envelopes' types 2, 3 and 5), "no number is reused" (Agreements' and Development's types).
- **A bare §N.** Every bare "§N" of every part was read against that part's own §N: none names the frame's.

**The primer** (twenty lines). Each line agrees with the definition it points to: Act (§1; §3), Verifier (§1), Layer (§2), Part (§1; §2), Specification (§3), Fingerprint (§3), cMIP (§1; §6), Module (§6), Socket (§6), Task (§6), Text act (§4, `text`), Chain act (Identity, §2), Everyday act (Identity, §2), Sequence (§3, Sequences), Chain (§3, Chains), Knot (§3), Anchoring (§3), Home (Identity, §2), Relay (§7), Keeper (Agreements, §2). The Anchoring line, the lead's at the S4 merge, follows the first clause of his new definition and leaves out "the proof stands beside the act, in an act that points to the record"; it says nothing the definition does not.

**Appendix A.** A's "Written for people", verbatim, but "this appendix" for "this section" (S4 edit 6) and the leading "*Client conformance.*" of its first block removed (S5 E58). Its italic line, "*Client conformance. No verifier reads this appendix.*", is true of it: "a verifier reads none of them".

**Appendix B, against each part's §8.** A's §7 bullets, verbatim. Every common line a part's §8 names (`kind`, `text`, `chain`, `for`) is in the template, and every part's own lines (V1 to V5, M1 to M4, A1 to A8, D1, D3, D5) are "the lines each layer's part adds". Three differences, none made by the passes:

1. **No line** names "the hashes"; Envelopes' V2 translates a bake's work hash as a pointer, `mwork` (S5's report, part 4, A.14 (b)).
2. Appendix B writes a chain line's entry "as the field's name, a space and the `mact`"; Development's chain line writes its one entry `implements` (field 5's name in its format table) and "the fingerprint in its human form", where field 5 holds a cMIP's act id or the fingerprint of this document or a chapter of it.
3. Appendix B's matching marks lines "shown, not compared" and "shown: not a line to compare", and Money's §8 echoes it, where every other act of a client is now "display" (S2's report, part 3).

**The lead-ins S1 added.** Each part's §7 "The answers of this part" holds that part's answers table; each §8 "Header lines" its header bullets and table; the renamed headings ("### Encoding"; "## 7. Relays, and the header's one rule"; Identity's "### The audit" and "### The escape, and the way out with both keys") name what stands under them; of the `####` headings, three stand ("The end"; "Every verifier gives the same answer from the same inputs"; "An agreement has no vault, no routing declaration and no rotation", which leaves out the block's "(Identity, Money)") and nine became rule titles.

**The definitions S2 added.** *Stated cost* (now its own paragraph after his §2, by the lead's edit), the field sentence of Encoding's Keys, and the bare-§N bullet: each agrees with the body as read above.

**The other new sentences of the frame.** §3, "Numbered lines" (S3; "In the core," S4 edit 3): part 5, 1.1. §4, `prev`, "The field is an array so that the first act of a sequence carries it empty; it never holds more than one entry (§3, Sequences)." (S4 edit 4): §3, Sequences says both ("is empty on the first"; "whose `prev` has more than one entry, is invalid"). §6's task table, "| 7, 8, 9, 10 | | not given, and never reused |" (S4 edit 5): §6's prose already named 7. §6, on anchored (S5 E79, A.10): A, "An act that names an anchoring is **anchored**; how an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11)."; B, "An act is **anchored** once entered in the record, as the anchoring task answers (Agreements, rule 5.9.5); an act that names an anchoring without that answer merely claims one. How an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11)." It now says what Agreements' rule 5.9.5 (A's 5.8.5) said already, "Anchored to a record, in this part, means that the anchoring task answers that the act is in that record", and the two readings S2's report found (part 9, item 4) are one; nothing changes for a verifier, since only Agreements gives an answer resting on an anchoring.

## 9. Meaning drift

Every rule and every normative sentence whose words changed (parts 2 and 3) was read old against new for what a verifier does or answers; every change not listed below changes nothing for a verifier and is marked so in part 2 or 3. Below: what does or may change, old and new in full. Then, apart, the rule problems seen in B.

### 9.1 Citations that reached a block by its place

In A, nine check blocks of Identity stood under rules with no number and no heading. A citation could reach such a block only through the number of the rule above it, and A's citations did so in the places below. S5 numbered the blocks and mapped every citation through the concordance, number for number (B.6), so each citation now names the rule it named in A; the block it reached by its place has a number of its own, which the citation does not carry. The lead fixed one citation of this kind at the S5 merge, where its words said so ("the paragraph after rule 17", now "rule 57"; `lead-edits.md`); these were not fixed, and S5's report names the kind only for the companion's headings (its part 5).

**(a) Identity, §2, Homeless rotation.**

- Old (A line 291): "**Homeless rotation**: a rotation marked homeless, by which an owner whose homes are **gone**, shown no longer to serve as rule 46 says, moves the identity to new homes under the new homes' receipts."
- New (B line 343): "**Homeless rotation**: a rotation marked homeless, by which an owner whose homes are **gone**, shown no longer to serve as rule 41 says, moves the identity to new homes under the new homes' receipts."
- For a verifier: the definition sends the reader to rule 41, which uses "gone" without saying how it is shown; rule 42, the procedure, says it: "A home is gone when a counting rotation of its operator declares closure (rule 46); or, where the identity requires an audit, when at least the required number of its declared auditors have signed absence statements naming the rotation and that home; or, without an audit, when the verifier itself has tried and failed to reach it (rule 50)."

**(b) Identity, rule 5, and its check-order table.**

- Old (A line 475): "A verifier MUST run this part's checks, in this order: the checks on every act (the frame, §3, Opening; rules 6 and 7); the genesis checks (rule 1); the rotation checks (rule 27); the everyday checks (rules 7 and 33 to 35); the home receipt checks (rules 20, 21 and 52); conflicting home receipts (rules 44 and 45); log summaries and audits (rule 52); the homeless procedure (rules 46 to 49 and 53 to 55); the objection and absence statement checks (rules 48 and 49); resolving an operator (rule 21); which rotation counts (rule 28); which value counts (the paragraph after rule 17; rules 14, 15 and 31)."
- New (B line 520): "A verifier MUST run this part's checks, in this order: the checks on every act (the frame, §3, Opening; rules 6 and 7); the genesis checks (rule 1); the rotation checks (rule 8); the everyday checks (rules 7 and 16 to 18); the home receipt checks (rules 21, 22 and 37); conflicting home receipts (rules 35 and 36); log summaries and audits (rule 37); the homeless procedure (rules 41, 43, 44, 45 and 48 to 50); the objection and absence statement checks (rules 44 and 45); resolving an operator (rule 22); which rotation counts (rule 9); which value counts (rule 57; rules 53, 54 and 14)."
- Four citations: "resolving an operator (rule 21)" is "(rule 22)", rule 22 being "Rely on home receipts" and rule 23 "Resolving an operator", the block that stood under rule 21; "which rotation counts (rule 28)" is "(rule 9)", rule 9 being "A rotation counts once the homes receipt it" and rule 10 "Which rotation counts, at a position", the block that stood under rule 28; "log summaries and audits (rule 52)" is "(rule 37)", rule 37 being "Auditors for a single home" and rule 38 "Log summaries and audits", the block that stood under rule 52 (rule 39, "Inclusion proofs travel", stood with it); "the homeless procedure (rules 46 to 49 and 53 to 55)" is "(rules 41, 43, 44, 45 and 48 to 50)", A's range spanning the block "The homeless procedure", which stood under rule 46, and B's list leaving out rule 42, that block. Rows 7, 8, 10 and 11 of the check-order table say the same (part 4).
- Uncertain, a fifth: "the home receipt checks (rules 20, 21 and 52)" is "(rules 21, 22 and 37)". In A the blocks "Resolving an operator" and "Evidence counts only while its signer's chain keeps it" stood directly under rule 21; nothing says whether "rule 21" was meant to reach them, and rule 5 names resolving an operator apart, later in its order. Row 5 of the table says the same.
- For a verifier: one that runs the order by its citations runs rule 22 where resolving an operator stands, rule 9 alone where which rotation counts stands, rule 37 alone for log summaries and audits, and runs rules 10, 23, 38 and 42 at no step; the order and the words of the sentence are A's.

**(c) Identity, §7, the row of a receipt not kept.**

- Old (A line 477, the answers paragraph): "Not valid: an act left out or disowned (rule 34); an act signed after an end (rule 31, The end); a rotation that passes its checks and does not count, because another counts at its position or an objection stands; a receipt its operator's rotation did not keep (rule 21)."
- New (B line 678): `| not valid | a receipt its operator's rotation did not keep | rule 22 |`
- For a verifier: the answer and the case are A's; the rule cited for them, 22 ("Rely on home receipts"), does not give them; rule 24, "Evidence counts only while its signer's chain keeps it", the block that stood two blocks under rule 21, does ("every other receipt outside the operator's later counting rotation's kept ancestry is not valid").

**(d) Identity, rule 10 (A's block "Which rotation counts, at a position").**

- Old (A line 537): "A verifier MUST proceed so: it reads the home rule in effect before the position, declared or default (rules 2 and 41); it counts the receipts that support each held rotation there, leaving out receipts that are not valid, receipts in a standing conflict (rule 44) and every receipt of a home proven dishonest for this identity at an earlier position (rule 45), a self-hosted home's rotation standing in for its receipt (rule 4); a rotation the receipts meet the rule for counts; a homeless rotation counts only under the homeless procedure (rule 46); where nothing counts at a position, later positions are not evaluated, and the latest counting act is at the position before; no act after the one carrying an end counts (rule 31, The end)."
- New (B line 547): "A verifier MUST proceed so: it reads the home rule in effect before the position, declared or default (rules 2 and 32); it counts the receipts that support each held rotation there, leaving out receipts that are not valid, receipts in a standing conflict (rule 35) and every receipt of a home proven dishonest for this identity at an earlier position (rule 36), a self-hosted home's rotation standing in for its receipt (rule 4); a rotation the receipts meet the rule for counts; a homeless rotation counts only under the homeless procedure (rule 41); where nothing counts at a position, later positions are not evaluated, and the latest counting act is at the position before; no act after the one carrying an end counts (rule 14, The end)."
- For a verifier: little; "the homeless procedure (rule 41)" names rule 41, which says "A verifier MUST count a homeless rotation only under the homeless procedure"; the procedure itself is rule 42.

**(e) Identity, rule 46 (A's rule 50).**

- Old (A line 591): "The flag is valid on any rotation and has effect only for identities whose home list names the signer as operator: from the closure on, a verifier MUST read those homes as gone (rule 46), and the signer's role as an operator ends for good: no later rotation reopens it."
- New (B line 633): "The flag is valid on any rotation and has effect only for identities whose home list names the signer as operator: from the closure on, a verifier MUST read those homes as gone (rule 41), and the signer's role as an operator ends for good: no later rotation reopens it."
- For a verifier: the rule cited for "gone" in this MUST, 41, does not say what a gone home is; rule 42 does, and cites rule 46 back.

**(f) Identity, rule 47 (A's rule 51).**

- Old (A line 593): "An operator that stops its homes SHOULD close them by a closure rotation, so that every identity that names them is provably homeless; one that stops without a closure leaves its identities to be shown gone by absence statements or by the verifier's own attempt (rule 46, the fourth step; rule 55), and a verifier reads nothing from the home's silence but that it did not answer."
- New (B line 635): "An operator that stops its homes SHOULD close them by a closure rotation, so that every identity that names them is provably homeless; one that stops without a closure leaves its identities to be shown gone by absence statements or by the verifier's own attempt (rule 41, the fourth step; rule 50), and a verifier reads nothing from the home's silence but that it did not answer."
- For a verifier: rule 41 has no fourth step; the fourth step is rule 42's: "fourth, enough of the old homes are gone that the old rule cannot be met, the single or authoritative home, or, under a threshold k of n operators, homes of more than n minus k operators"

### 9.2 Identity's routes, said once (S3 E2)

- Old (A line 505): "Routes: a verifier follows the routes chain from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked chain counts." "Two routes acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation."
- New (B line 657): "Routes: the routes acts are a numbered line (the frame, §3, Numbered lines), each naming the one before it at field 1 (type 3)." And the frame, §3, Numbered lines (B line 162): "A verifier follows a numbered line from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked line counts." "Two acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts from there; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation (Identity, rules 16 and 17)."
- For a verifier: if A's "so that none counts" meant that no routes act counts at all once the line forks, B's "none counts from there" leaves the acts before the fork as they were, and a verifier may now answer that the latest act before the fork counts where A had none count; if A meant from the fork on, as Envelopes' copy said, nothing changes. A does not settle which; S3 judged them the same and flagged it (its report, (9), item 1).

### 9.3 Money's payee pointer, said once (S3 E4)

- Old (A line 1020): "A verifier follows a payee's payee pointer chain from version 1, each act naming the one before it in `previous` and carrying its version plus one, all signed for one `payee`; the latest act of an unbroken, unforked chain counts, and its `rails` are the flow." "Two payee pointer acts naming one `previous`, or two of version 1, are a fork: a client uses the last act before the fork and shows the fork to the payee, who resolves it by rotating; a fork behind an act the payee's later rotation kept is resolved by that rotation (Identity, rules 33 and 34)."
- New (B line 1100): "A payee's payee pointer acts are a numbered line (the frame, §3, Numbered lines), each naming the one before it in `previous`, all signed for one `payee`; the `rails` of the act that counts are the flow." "A client displays a fork of the line to the payee, who resolves it by rotating." And, by the pointer, the frame's two sentences quoted in 9.2.
- For a verifier: a fork of the line is answered fork and which pointer counts "as shown", in A and B alike (Money's §7); what the frame adds to Money's line is "from that point, from the start for two of version 1, so that none counts from there", which A's copy did not state, so a verifier now reads from the text that no pointer act counts from the fork on, where A left it to "the latest act of an unbroken, unforked chain counts". For a client: it now also "warns the owner" beside displaying the fork to the payee. Where A said "the payee's later rotation", the frame now says "the owner's later rotation"; neither settles who rotates for a payee that is an agreement (9.6, problem 2).

### 9.4 Agreements, §6, the anchoring cMIP's proof (S5 E80, A.11; the lead's wording, shown to him with S5's brief)

- Old (A line 1450): "**The anchoring cMIP's proof**: how an act is anchored, and how a verifier holds the proof (rules 5.8.5 and 5.6.4): the anchoring cMIP's (task 11; the frame, §9). No act of this part carries it, and none is defined for it (open: the lead)."
- New (B line 1563): "**The anchoring cMIP's proof**: how an act is anchored, and how a verifier holds the proof (rules 5.9.5 and 5.5.3): the anchoring cMIP's (task 11; the frame, §8). The core defines no act for it: the Statement kind that carries it is the anchoring cMIP's to define (task 23), the proof standing beside the act as the frame's §3 says."
- For a verifier: A said no act of this part carries the proof; B says a Statement whose kind the anchoring cMIP defines (task 23) carries it, beside the act, as his new §3 Anchoring says. A verifier may now meet the proof as a Statement of that kind, checked as any kind is; what counts as anchored is still the anchoring task's answer (rule 5.9.5). An open parameter, not a rule.

### 9.5 Read for drift, and changing nothing for a verifier

The changed sentences that are neither rules nor normative sentences were read the same way: S4 edit 2, his Anchoring (part 7); S5 A.10, the frame's "anchored" (part 8); S4 edit 4, `prev` (part 8); S4 edit 7, the home's log, "The log is the home's, and a home is its operator: an operator running several relays keeps one log across them, and rule 35 counts its receipts across them as one home's." (rule 35, A's 44, already counts one operator's receipts "across whatever relays of that operator", and type 9's proofs are already one operator's; the sentence adds the operator's duty to keep one counter); S5 A.8, Identity's §7 framing, and S5 A.9, the citations added to rows (part 4); S3's Numbered lines definition (part 5). None changes what a verifier does or answers.

### 9.6 Rule problems seen in B, whether or not A had them

Reported, not fixed; "A had it" means the words stand in A.

1. Identity's task 1, "It produces the cMIP's own answer, in its own words, kept apart from the core's (the frame, §5)", against the frame's §6, "A cMIP checks an act and gives its answer in the words of §5, with its ground", and the preface. A had it; S2 reported it.
2. The words "who resolves it by rotating", in Money's rule 1 and the frame's Numbered lines, read of a payee pointer line made for an agreement, which "names in `payee` that agreement's root" and is "signed by whoever acts for the agreement" (Money's rule 4), where "An agreement has no vault, no routing declaration and no rotation" (Agreements, the block after 5.12.2). A had it, in Money's own words; S3 reported the owner and payee half.
3. Two acts naming one `prev`: Text's §3 and its answers table say that two Text acts naming one act in `prev` "are a matter of the sequence, which Identity checks", and Text answers "fork of nothing"; Agreements' rule 5.6.2 answers fork for two acts of one signer naming one `previous`; the frame's §3 Fork is general. A had it; S2 reported it for him (its C.2).
4. Identity's §7, "| unchecked | evidence whose signer's chain cannot be resolved | none cited |": rule 11 names the case as a reason a chain stops, and no sentence gives the answer. A had it; S5 reported it.
5. The frame's §6, "Three are asked another way", names tasks 1, 3 and 6; tasks 16 and 17 are asked through the payee's routing and custody declarations, no socket of an act of Money. A had it; S5 reported it.
6. Appendix B's No line, "the hashes", against Envelopes' V2 (part 8). A had it; S5 reported it.
7. Money's and Agreements' §1, "(the frame, §3 to §7)": the header's forms are Appendix B's, outside the range. S1's move made it; S1 and S5 reported it.
8. The citations of 9.1, made by numbering the check blocks.
9. Development's field 14, "the keys … by their keys", a map key left unlisted (part 6).
10. The frame's §4, "a field of the payload whose field each format gives" (part 6).
11. Envelopes' rule 6, "shown so by the client", and rule 10, "what a client displays under rule 6" (part 6).
12. Development's rule 19, removed with two clauses written nowhere else (part 2, note 3).
13. *Client conformance* defined as a rule "only the signer's own client can honour" (his §2, and the preface) and put on rules every reading client honours (part 8).

*Nothing in this file is a decision.*
