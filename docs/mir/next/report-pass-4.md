# Pass S4: the listed sentences. The scribe's report

The wish of the stint, in the words of Nobody, allegedly: "We’re working towards a final draft." The brief: fifteen sentence edits, listed with old and new, two of them his own lines on his word in the ledger of 28 December, the rest fixes the review window and the earlier passes found that need no ruling; nothing else. The scribe is a fresh session; this report records its work. Nothing in it is a decision about the protocol: what was noticed on the way is under (3), and the text left as it was.

## (1) The result and the guard's counts

`docs/mir/next/MIR.md`, sha256 `81e4ec5c4dfa77db4ea12629191e4b581226e52fefe5b72a1c2acc8427bf1714`, 1,989 lines, from the base on `origin/main` (sha256 `5f80cd141888a3783624d57d7d0273b6be6e7288535335024f87da84f49dd00a`, 1,986 lines). The guard `docs/mir/next/check-fixes.py` passes, 29 checks, and prints:

| count | before | after |
| --- | --- | --- |
| lines | 1,986 | 1,989: the three added rows, nothing removed |
| words | 64,900 | 65,123 |
| normative sentences (MUST, MUST NOT, SHOULD or MAY) | 294 | 294 |
| `Rule N.` and `5.x.y.` lines | 206 | 206, same numbers, same order |

The working text is the base with exactly the listed edits applied, line by line: each of the fourteen edited lines differs from the base by its edit alone, and the three added lines are the two rows of Text's §7 and the row of the Terms table. Two normative sentences changed words and not count: rule 41's, as edit 9 says, and Appendix A's "A reader MUST refuse, and say why, …", in which edit 6 writes "this appendix" for "this section"; the brief's note named rule 41's alone. The new sentences carry none. His sections (the frame's §1, §2 and the definitions that open §3, base lines 44 to 89) changed at lines 48 and 85 only, edits 1 and 2. The warning is the first block after `# Agreements`; 5.12.10. follows 5.12.6.; no line ends in a space; the file ends with one line break. The guard holds the fifteen edits as data, builds the base with them applied and compares the file to that line by line; the edits were applied to the file from that same data, by the guard's function `apply`, and the base is read from `origin/main`'s history by its hash.

## (2) The fifteen edits

All fifteen applied. For each: the line as found, by its base line number and the words the brief's find text names, and what it became.

1. **§1, the building ground: applied.** Base line 48 opens `**The core** is the frozen part of the protocol.`, the term in bold where it is defined; the brief's find text reads the sentence without the bold markers and was matched on its words, the one line of the fifteen that was not found character for character. The sentence "It is less a protocol than a building ground: one head everyone shares, an identity and a text that are the same for all, and as many arms and legs as people build on it, each working with its own set of community rules and sharing common implementations where they wish." now follows it in the same paragraph, the tail as the ledger's line of 01:01 has it.
2. **§3, Anchoring: applied.** Base line 85, the whole bullet as the brief gives it, is now the brief's bullet; "Time is defined by that record, never by MOR." stays its last sentence.
3. **§3, Numbered lines: applied.** Base line 161: "Three lines are numbered, each read by its own part:" became "In the core, three lines are numbered, each read by its own part:".
4. **§4, `prev`: applied.** Base line 181, the bullet `**`prev`** is read as Sequences says (§3).`, now ends with the brief's sentence; Sequences (§3) says the same of the field, empty on the first act and invalid with more than one entry.
5. **§6, the task table: applied.** Base line 247: `| 8, 9, 10 | | not given, and never reused |` became `| 7, 8, 9, 10 | | not given, and never reused |`; the prose of §6 already counted 7 among the numbers not given, and the table had no row for it.
6. **Appendix A: applied.** Base line 298: "this section" became "this appendix" in the sentence "A reader MUST refuse, and say why, …"; a normative sentence changed words, its count unchanged.
7. **The home receipt's log position: applied.** Base line 426, the paragraph opening "The log position is a counter the home keeps,", now ends with the brief's sentence.
8. **Evidence counts only while its signer's chain keeps it: applied.** Base line 600: "is shown and decides nothing, with one exception." became "with two exceptions."; the sentence after it gives the two, "save that … and that …".
9. **Rule 41: applied.** Base line 620: "the self-hosted home is authoritative and the others are backups;" became "the self-hosted home is authoritative and the others hold and serve the acts, their receipts deciding nothing under this rule;", one MUST sentence changing words, its count unchanged.
10. **Text, §7, the answers table: applied.** The `not valid` row stands after the last `invalid` row (base line 824) and the `shown` row last of the table (after base line 827), both character for character as the brief writes them. The table now has eight rows.
11. **Envelopes, §2, Encryption key: applied.** Base line 848: "in a numbered chain, each act replacing the one before it" became "in a numbered line (the frame, §3, Numbered lines), each act replacing the one before it".
12. **Rule 24: applied.** Base line 967: "each stop lives where its act lives (the frame, §2)." became "what ends an act of a layer is that layer's part (the frame, §2).", which is the frame's §2 sentence.
13. **Rule 25, the tombstone: applied.** Base line 969, the whole line "Rule 25. Not written: the frame, §7.", became "Rule 25. Not written: the three verbs are the frame's (the frame, §7)."; the frame's §7 has the paragraph "The three verbs."
14. **Money, §2, Payee pointer: applied.** Base line 1067, the same words as edit 11, the same change.
15. **The Terms table, field 20: applied.** Base line 1396, the `keeper` row: the text from " Beside them, at field 20, the keepers' socket (task 24)" to "Field 20 is written only beside field 8" is gone, and with it the full stop that stood before it, so that the cell ends `not a socket` as the brief says; the brief's find text began at the space after that full stop, so one character more than it names went, the table writing no full stop at a cell's end. The row for field 20 stands directly after the `keeper` row, as the brief writes it. The CDDL line (base line 1381) is unchanged, and its key 20 now has a row, the one mismatch S3's guard counted between the CDDL and the table.

## (3) Noticed on the way, not fixed

- **The glossary line for Anchoring.** In "Words a reader meets before their definition" (line 39), Anchoring still reads "an act pointing to a record outside MOR, to state that the act existed at that point in time (§3)", the wording edit 2 took out of his §3 definition; the forward reference now says the direction the definition no longer says. Not on the list; left as it was.
- **The frame's §6 sentence on anchoring** (line 260): "An act that names an anchoring is **anchored**; how an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11)." Under the reworded definition an act is anchored once entered in the record, not once it names one. The ledger of 28 December records that the lead brings this sentence to him apart with the pending item on "anchored"; left as it was.
- **One log across an operator's relays** (edit 7). The new sentence makes a home's log its operator's across every relay it runs, so the log positions of its receipts (type 2) and the tree of its log summaries (type 9) are one counter and one tree across them. No rule of Identity says that a relay program keeps them so, and a verifier sees a breach only where two receipts collide at one position (rule 44) or a log summary fails its proofs. Whether that is a stated cost, an operator's conformance or nothing is the lead's to judge.
- **The brief's check 4** named rule 41's as the one normative sentence changing words; Appendix A's MUST sentence changes a word too, by edit 6. The count stays 294, and the guard holds both sentences changed as their edits say and nothing else.
