# Scribe, pass S4: the listed sentences

> **The wish of this stint, in his words (10 December 2026):** "We’re working towards a final draft."

> **Two warnings that stand over every pass that touches Agreements, in his words:** "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". The warning stands at the head of Agreements' part, in the MIR's own voice; this pass does not touch it.

**How this pass works, in one line (shown to him before it ran):** S4 makes exactly the sentence edits listed below, two of them his own lines, the rest fixes the review window and the earlier passes found that need no ruling; every edit is given old and new, the guard refuses any line not on the list, and anything that will not fit as listed comes back unedited.

## Who you are, and the rules that bind you

You are the scribe, a fresh session, in the repository `nobodyallegedly/MOR`. Read `CLAUDE.md` first. The author is written **Nobody, allegedly** in everything that enters the repository (files, commits, branch names, pull requests); never his personal name or any nickname. The repository is public: no server addresses, no keys, no operational details. You decide nothing about the protocol: where an edit below would not fit the text as you find it, or would change more than it says, you leave the text as it is and report.

Effort: this session runs at max; this pass is short, and the effort goes into applying each edit exactly and checking that nothing else moved.

## What you work on

- The text: `docs/mir/next/MIR.md` as it stands on `origin/main` after passes S1 to S3 (sha256 `5f80cd141888a3783624d57d7d0273b6be6e7288535335024f87da84f49dd00a`, 1,986 lines). You edit it in place on a branch `claude/fixes-pass-4` cut from `origin/main`. Line numbers below are of that text.
- You do not touch `docs/mir/MIR.md`, the companion, the data files, the compares, the strangers' reads, or the check scripts and edit lists of earlier passes; you add nothing to `docs/mir/next/lead-edits.md`.
- His own words: the frame's §1, §2 and the definitions that open §3 are his. This pass changes two of his lines, each on his word recorded in the ledger (`docs/decisions.md`, 28 December: "A building ground, not a protocol: one sentence for §1" and "Anchoring is the record committing to the act, not the act pointing"); nothing else of his.

## The edits, exhaustively

Each is one line of the text becoming one line, or one line added, as marked. Apply the words exactly as given; where the line as you find it differs from the "find" text, stop and report that item.

**His lines**

1. **§1, the building ground** (his §1, the paragraph containing "The core is the frozen part of the protocol."). Find: `The core is the frozen part of the protocol.` Insert after it, in the same paragraph: ` It is less a protocol than a building ground: one head everyone shares, an identity and a text that are the same for all, and as many arms and legs as people build on it, each working with its own set of community rules and sharing common implementations where they wish.`
2. **§3, Anchoring** (his definition, line 85). Find the whole bullet: `**Anchoring**: an act pointing to a record outside MOR, to state that the act existed at that point in time. Time is defined by that record, never by MOR.` Replace with: `**Anchoring**: the entry of an act, by its act id, in a record outside MOR, which shows that the act existed by that point of the record; the proof stands beside the act, in an act that points to the record. Time is defined by that record, never by MOR.`

**The frame**

3. **§3, Numbered lines** (line 161). Find: `Three lines are numbered, each read by its own part:` Replace with: `In the core, three lines are numbered, each read by its own part:`
4. **§4, `prev`** (line 181, the bullet `**`prev`** is read as Sequences says (§3).`). Append to the bullet, as its last sentence: ` The field is an array so that the first act of a sequence carries it empty; it never holds more than one entry (§3, Sequences).`
5. **§6, the task table** (line 247). Find: `| 8, 9, 10 | | not given, and never reused |` Replace with: `| 7, 8, 9, 10 | | not given, and never reused |`
6. **Appendix A** (line 298). Find: `one whose label neither this section nor a specification the reader implements defines` Replace with: `one whose label neither this appendix nor a specification the reader implements defines`

**Identity**

7. **The home receipt's log position** (line 426). Append to the paragraph, as its last sentence: ` The log is the home's, and a home is its operator: an operator running several relays keeps one log across them, and rule 44 counts its receipts across them as one home's.`
8. **"Evidence counts only while its signer's chain keeps it"** (line 600). Find: `is shown and decides nothing, with one exception.` Replace with: `is shown and decides nothing, with two exceptions.` (The sentence after it already gives the two, "save that … and that …".)
9. **Rule 41** (line 620). Find: `the self-hosted home is authoritative and the others are backups;` Replace with: `the self-hosted home is authoritative and the others hold and serve the acts, their receipts deciding nothing under this rule;`

**Text**

10. **§7, the answers table.** Add two rows, written exactly as the lines below (the table writes field names in backticks):

    After the last `invalid` row, the row

        | not valid | whatever Identity's rules 7 and 34 make not valid of a Text act, as of every everyday act | Identity, rules 7 and 34 |

    As the last row of the table, the row

        | shown | `for`, naming the agreement, where a Text act carries it; this part reads nothing in it | the frame, §4; rule 14 |

**Envelopes**

11. **§2, Encryption key** (line 848). Find: `in a numbered chain, each act replacing the one before it` Replace with: `in a numbered line (the frame, §3, Numbered lines), each act replacing the one before it`
12. **Rule 24** (line 967). Find: `each stop lives where its act lives (the frame, §2).` Replace with: `what ends an act of a layer is that layer's part (the frame, §2).`
13. **Rule 25, the tombstone** (line 969). Find the whole line: `Rule 25. Not written: the frame, §7.` Replace with: `Rule 25. Not written: the three verbs are the frame's (the frame, §7).`

**Money**

14. **§2, Payee pointer** (line 1067). Find: `in a numbered chain, each act replacing the one before it` Replace with: `in a numbered line (the frame, §3, Numbered lines), each act replacing the one before it`

**Agreements**

15. **The Terms table, field 20** (lines 1381 and 1396). The CDDL has `? 20 => socket, ; the keepers' socket (task 24), only beside key 8` and the table has no row for it; the `keeper` row describes it in words. Shorten the `keeper` row to the keeper's own words: find, in that row, the text ` Beside them, at field 20, the keepers' socket (task 24): the cMIP that says at how many of them an act must be; empty means every keeper named (rule 5.8.3). Field 20 is written only beside field 8` and remove it, so that the cell ends `not a socket`. Add, directly after the `keeper` row, the row below, exactly:

        | the keepers' socket (field 20) | no | `socket`: the cMIP that says at how many of the keepers an act must be (task 24); empty means every keeper named (rule 5.8.3); written only beside `keeper` (field 8) | 5.8; A7 |

    The CDDL line does not change.

Nothing else. No other line of the text changes in any character.

## The guard: `docs/mir/next/check-fixes.py`

Write and run it; the pass is not done until it passes. It:

1. Reads the base (sha256 `5f80cd14…`, from `origin/main`'s history of the file) and the working text.
2. Holds the fifteen edits above as data: for an edit of a line, the exact `find` string and the exact replacement; for an appended sentence, the line's identifying prefix and the sentence; for an added row, the row and the row it follows.
3. Checks that the working text equals the base with exactly those edits applied, line by line: every line of the base is present unchanged or is one listed edit's line changed only by that edit; the three added lines (two of Text's §7, one of the Terms table) are the only added lines; nothing is removed.
4. Checks that the count of sentences carrying MUST, MUST NOT, SHOULD or MAY is the same before and after (rule 41's sentence changes words, not its count; the new sentences carry none).
5. Checks that every `Rule N.` and `5.x.y.` line is present with the same number; that his sections changed only at edits 1 and 2; that the warning is the first block after `# Agreements`; that "5.12.10." follows "5.12.6."; that no line ends in a space; that the file ends with one line break.
6. Prints the edits applied by number, the lines before and after, the words before and after, and the result's sha256.

## The report: `docs/mir/next/report-pass-4.md`

Short: (1) the sha256 of the result and the guard's counts; (2) the fifteen edits, each "applied" or "not applied" with the reason and the line as found; (3) anything you noticed on the way that looked like a rule problem, a contradiction or a gap, reported and not fixed. Write nothing about effort or tokens.

## When you are done

Commit on `claude/fixes-pass-4` (your commit message in the repository's plain voice; the author line is yours), push, open a pull request against `main` titled "S4: the listed sentences", whose body is the report's parts (1) and (2). Do not merge. Then tell the lead, in the conversation, the pull request number and how many of the fifteen were applied.
