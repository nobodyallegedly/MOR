# Report, pass S1: the structure of the rewritten MIR

*The scribe's record of the pass, 27 December 2026; it decides nothing. The text is `docs/mir/next/MIR.md` on the branch `claude/structure-pass-1`; the guard is `docs/mir/next/check-structure.py`, which passes; the allowed edits are `docs/mir/next/pass-1-edits.md`. "His" below is Nobody, allegedly.*

## 1. The result, and the counts

sha256 of the result: `81b67b4fb680740c9110da64254daa3c749e2835e7ca53387872761249e0684e`; 1,784 lines (the base, `2a6d3bd5…`, has 1,686).

The guard's counts:

| count | value |
| --- | --- |
| blocks in the base | 807, of which 665 besides headings |
| blocks in the result | 863, of which 695 besides headings |
| blocks moved, their heading changed | 48 |
| new blocks | 30: the preface's 28, and the appendices' italic line twice; 710 words |
| pointers changed | 29 occurrences, by 22 edits; his §2 sentence, 1 occurrence, is the 23rd edit |
| words before, after | 62,457; 63,333: the difference, 876, is the new prose (710), the headings (153) and the edits (13) |

How the guard splits blocks: a heading line, a table, a fenced code block and a top-level bullet (with the indented lines under it) are each one block; any other run of non-empty lines is one block. The brief's recipe said "a maximal run of non-empty lines"; the text's bullet lists carry no blank line between items, so under that recipe each list would be one block and none of the moves the brief prescribes (one bullet out of Encoding and conventions; six bullets out of §7; the header bullets out of each part's conventions) could be made. The pass's own rule, "every paragraph, table, bullet and code block of the text is a block", decided it. Under that definition no block had to be split, and none was. The base holds a few blocks word for word alike in several places ("Key 0 is required."; the template sentence in three parts), so the guard compares, for each block text, how often it stands in the base and in the result.

## 2. The map of moves

Every block moved stands in the result verbatim. Rows group blocks that moved together under one heading.

| part | from | to | blocks |
| --- | --- | --- | --- |
| frame | §3, Encoding and conventions: the bullet **Bold** | How to read this document (the preface), among the conventions | 1 |
| frame | §3, Written for people: its paragraph and its seven bullets | Appendix A. Written for people | 8 |
| frame | §7: the bullets **Template**; statement and pointer; **The common lines**; **No line**; **The least form**; **Matching** | Appendix B. The header | 6 |
| Identity | §3, Identity's conventions: **On a list in a header** | §8 Header lines | 1 |
| Identity | §4, The checks on every act: the block "The answers of the frame (§5), as this part gives them." | §7 The answers of this part | 1 |
| Identity | §4, The audit, and the way out with both keys: rules 53, 54 and 55 | §4, The escape, and the way out with both keys, after rule 51 | 3 |
| Text | §3, Text's conventions: **The header in a text**; the kind-line bullet | §8 Header lines | 2 |
| Envelopes | §3, Envelopes' conventions: **In the kind line of a header** | §8 Header lines | 1 |
| Envelopes | §3, Header lines of Envelopes: its paragraph, table and paragraph, under their heading | §8 Header lines | 3 |
| Envelopes | §4, Specifications: the answers block | §7 The answers of this part | 1 |
| Money | §3, Money's conventions: **The kind line**; **The chain line**; **Matched lines** | §8 Header lines | 3 |
| Money | §3, Header lines of Money: its paragraph, table, **The comparison** and paragraph, under their heading | §8 Header lines | 4 |
| Money | §4, The client: the answers block | §7 The answers of this part | 1 |
| Agreements | §3, Agreements' conventions: **The kind line of this part**; **This part's chain line**; **Matching this part's lines** | §8 Header lines | 3 |
| Agreements | §3, Header lines of Agreements: its paragraph, table and paragraph, under their heading | §8 Header lines | 3 |
| Agreements | §4, 5.14 The contest: the answers block | §7 The answers of this part | 1 |
| Development | §3, Development's conventions: **Development's kind line**; **Development's chain line** | §8 Header lines | 2 |
| Development | §3, Header lines of Development: its paragraph, table and paragraph, under their heading | §8 Header lines | 3 |
| Development | §4, The names of this document: the answers block | §7 The answers of this part | 1 |

Reordered without a change of heading (the guard does not count these as moves):

- Identity §4, to follow rule 5: The genesis (rules 1 to 4); The checks on every act (5 to 11); Rotations, what they keep and leave out (27 to 39); Homes and receipts (18 to 26); Competing rotations (40 to 45); The audit (52, its two heading-less blocks, 56); The escape, and the way out with both keys (46 to 51, then 53 to 55); Finding, links and routes (12 to 17). The rule numbers now run 1–11, 27–39, 18–26, 40–45, 52, 56, 46–51, 53–55, 12–17, for S5. Rules 53 to 55 are the one move between subsections: rule 5 names "the homeless procedure (rules 46 to 49 and 53 to 55)" and "log summaries and audits (rule 52)" apart. With them gone, the audit's heading named content it no longer held, so the two headings were renamed: "The audit, and the way out with both keys" is now "The audit", and "The escape" is "The escape, and the way out with both keys", in the brief's words.
- Agreements §4: 5.2, 5.3, 5.4, 5.5, 5.6, 5.7, 5.12, 5.13, 5.8, 5.9, 5.10, 5.11, 5.1, 5.14. The tombstone 5.11 stays after 5.10, where it stood; the lead may want it before 5.12 instead. 5.12.10 still follows 5.12.6. The section's opening paragraph ("Every guarantee below is numbered 5.x.y, under fourteen subsections…") stays at its head.

Headings renamed in place, besides the two above: "### Encoding and conventions" is "### Encoding"; "## 7. The header, and the three verbs" is "## 7. Relays, and the header's one rule". The heading "### Written for people" is replaced by Appendix A's. Each part's "### Header lines of <part>" heading moved with its blocks and stands inside §8, so the name is written twice there (5.9).

## 3. Heading-less blocks given a heading, for S5 to number

Each is a `####` line carrying the block's opening phrase; the block's text is untouched.

| part, section | heading | stands after |
| --- | --- | --- |
| Identity §4 | Every verifier gives the same answer from the same inputs | rule 5 (it stood right after the answers block, now §7; the two may belong together) |
| Identity §4 | Which rotation counts, at a position | rule 28 |
| Identity §4 | What stops a chain | the block above |
| Identity §4 | The end | rule 31 (cited as "rule 31, The end") |
| Identity §4 | Resolving an operator | rule 21 |
| Identity §4 | Evidence counts only while its signer's chain keeps it | the block above |
| Identity §4 | A fork of the identity chain | rule 40 |
| Identity §4 | Log summaries and audits | rule 52 |
| Identity §4 | Inclusion proofs travel | the block above |
| Identity §4 | The homeless procedure | rule 46 |
| Identity §4 | Which value counts | rule 17 |
| Agreements §4 | An agreement has no vault, no routing declaration and no rotation | 5.1.2; the heading drops the block's "(Identity, Money)" |

Left without a heading, for the lead: Envelopes §4, "No rule of this part is numbered 33 or higher.", a one-line note on numbering kept like a tombstone; the opening paragraph of Agreements §4, the section's preamble; and the heading-less paragraphs of the §3s (Identity's "The proofs a verifier is handed", Money's "The comparison", Development's paragraphs under Kinds and under The statement of a relay program), which open with a bold phrase or follow a table and are not rules.

## 4. Pointers changed

All in `docs/mir/next/pass-1-edits.md`: 22 edits, 29 occurrences. In sum: "§3, Written for people" to "Appendix A" (4 occurrences); "§3, Encoding and conventions" to "§3, Encoding" (3); "(§3, Header lines of Development)" to "(§8, Header lines of Development)" (1); and "(the frame, §7)" to "(the frame, Appendix B)" where the target is the template, a common line (the kind line, the chain line, `for`), the form of a line (counted from 1), **No line** or the matching (21, in Text, Envelopes, Money, Agreements and Development; one of them, Agreements' "as the frame says (§7)", was a bare §7).

Kept, their target in §7 still: the pointers to the Header's definition (frame §4, `text`; Identity §8; Text §8; Development §6), to the three verbs (Envelopes rule 25's tombstone, by the Envelopes compare; Development's relay program and Baker) and to the relay bullets (Identity rules 5 and 21 and its Home; Envelopes rules 11, 26 to 29 and 31; Agreements 5.8.1 and its Keeper), and the ranges "(§3 to §7)" in Money's and Agreements' §1. No rule-number pointer changed.

## 5. Sentences a move left wrong, for the lead

1. Envelopes, rule 24: "each stop lives where its act lives (the frame, §2)" quotes the sentence his approved edit replaced; §2 no longer says it.
2. Text, §8, **The header in a text**: "as the frame gives it (§7)", a bare §7, now stands in a part with a §7 of its own (empty); it means the frame's §7, the Header's definition.
3. Money §1 and Agreements §1: "the sockets and the header (§3 to §7)"; the header's forms are now in Appendix B, outside the range, which still covers the Header's definition and rule.
4. Frame §7, the **Header** bullet: "in the kind line's form"; the kind line is now Appendix B's, and the sentence carries no citation.
5. Identity §8: "(the frame, §7)" kept; the form it names, the kind line's, is Appendix B's.
6. Development §6: "its header (the frame, §7) and its words" kept; the lines are Appendix B's and the parts' §8.
7. Envelopes §8, the kind-line bullet, carries its second sentence, the route by which each act reaches its Text act (a matter of validity, the frame §4), into the header section: one bullet, moved whole, where Money and Agreements have a bullet of their own for the route, which stayed in §3.
8. Appendix A opens with the italic line "Client conformance. No verifier reads this appendix." and then its first block, which itself begins "*Client conformance.*": the marking twice. Its third bullet says "this section", now the appendix.
9. Each part's §8 "Header lines" holds, after the conventions' bullets, the subsection "Header lines of <part>" with its heading: the name twice.
10. Text's §7 "The answers of this part" is empty: Text's §4 has no answers block, its rules answering inline. The heading stands for the skeleton; S3's table has nothing to start from there.
11. Identity's answers block, now §7, no longer stands beside "Every verifier gives the same answer from the same inputs", which followed it and speaks of the same thing (which answers are given as shown).

## 6. Proposals for his sections

None. Of §1, §2 and the definitions that open §3 the pass needed only the approved sentence, applied. One note, not a proposal: §3, **How an act is written**, says "the encoding and its conventions are written once, below"; the Bold convention now stands above, in the preface; the sentence still holds of the encoding's conventions.

## 7. Met while moving, reported and not fixed

1. *Stated cost* is used in some twenty passages and defined nowhere; *client conformance* (§2) and *included commentary* (§1) are defined. The preface describes it from its use, in the scribe's words: "a consequence the core accepts and does not mend, written down beside the rule". That is the one sentence of the preface not drawn from a definition.
2. Text gives no closing block of answers (5.10).
3. Development's answers block opens as the others do, "The answers of the frame (§5), as this part gives them."; the brief expected a different opening.
4. Identity's rule 5 groups rules 53 to 55 with the homeless procedure and rule 52 apart; the subsections as they stood grouped 53 to 55 with the audit. The pass followed rule 5, as the brief allows (2).
5. In the parts a bare "(§N)" has meant the part's own section and "the frame, §N" the frame's; with every part now holding a §7 and a §8, the two bare "(§7)" of the base (Text's, 5.2; Agreements', repointed because its target moved) read differently from the way they were written.
6. Rule 25 of Envelopes reads "Not written: the frame, §7." with no word of what it was; the Envelopes compare says the three verbs, which stayed.

## 8. Section 7, as it now stands

§7 states the header's rule in one place: what a header is and whose it is (the client's; no verifier reads it; which layers' acts carry lines); that the Text act comes first and names no act after it; and the client's duty, to write every line from the fields and to check each against the header, with the included commentary that a client wanting a line checked reads the field. The forms (the template, the lines, the least form, the matching) are Appendix B's, which §7 reaches through "the kind line's form" and "as those fields state it" without a citation (5.4). No block had to stay whole against the brief's list: each of the nine bullets of the old §7 was a block of its own, and the three to keep and the six to move came apart cleanly.
