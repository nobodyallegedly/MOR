# The header study, DubLaw's reading: A1 to A5 and A7

*DubLaw, wave 4, J, 29 November 2026. Author: Nobody, allegedly. On drafts, not a frozen core: header draft 1 (`96bd525e`), Agreements draft 26 (`6b058a9a`); the round ran draft 25 and encoding 2. His warning: "This version of agreements is not to be used bare. Big warning needs to be placed on it."*

**Ground.** DubWeb's `study.json` (`9e85267d`, PR 481), rerun twice, byte-identical (`rerun.md`). In scope: 200 Terms whose words were found, of 260 public Terms. Acts are cited by eight characters, opened in `_research/feeds/`.

**Marks.** ‡ is COUNTED by `study.mjs`; **used is not checked: the kit checked no rule above the core.** TRACED is quoted. INFERRED is DubLaw's reading, including my hand sort of pattern hits (`rerun.md`). Every choice is a PROPOSAL.

**What stands.** None of the six lines is on what-stands-now.md's no-line list ("no title, no authors, no recipient, no payer, no referral"). All are read as standing.

## A1 `parties`

- **Fields.** In 200 Terms‡: 495 entries‡ (372 signers, 78 roles, 45 agreements). Every Terms' signer is a party (200‡), so 5.3.1's new case hits none.
- **Words.** agree 103, part 21, field only 76, disagree 0‡.
  - Plain words: 91 of 92 agree‡.
  - The shower work's CBOR words posted in hex: 76 of 108 name no party‡. Those words list owners and parts, so A1 would be a person's only list of parties there (INFERRED).
- **Hidden.** A role shows as `spot, under` its cMIP (buyer by assent `d47b4322…`, 60 entries‡). What the spot asks is that cMIP's parameters, which no line shows (on the lean of question 23).
- **Draft 26.** Bytes unchanged (E9, E10). A role's sort is now its spot's parameters. An author named by role or as an agreement is invalid (5.3.1).

## A2 `for`

- **Fields.** 0 of 760 Statements‡.
- **Words.** 0‡. By hand, one Terms names "our agent" (`9f387d1d…`, TRACED), missed by the pattern; its acts would be payments. Never needed.
- **Draft 26.** `for` with `under` (5.6.1, 5.1.2). The line states the claim only.

## A3 `ending`

- **Fields.** In 131 of 200‡, naming four cMIPs: shower work, drafts 5, 10 and 12 (102‡); the straight split (25‡); signed credits (3‡); shares nobody may rewrite (1‡).
- **The cMIPs' own words.** Every one calls the socket the **update condition**, "which says how the Terms may change" (texts `fc6eb5b6…`, `710de023…`, `e963680b…`; `b9e43db4…`: "New versions (this cMIP in `condition`)"). TRACED.
- **Words.** agree 27, field only 104, words only 37, neither 32‡. "Agree" means only that an ending word stands beside the field.
- **The 37 "words only", by hand** (INFERRED):
  - 15: an undertaking that lasts "until the contest … is paid and closed" (`08616485…`).
  - 17: deadlines of obligations or inner rules (`40dcb4cc…`, `6b2736be…`).
  - 5: how the agreement itself ends.
    - 2 by a date: "UNTIL WHEN. The end of the last window of Friday 20 November 2026" (`51c0ec8b…`, `bfac25d4…`).
    - 2 by one party: "Any of the four may end their part at any time by saying so in public" (`5a58f2c7…`, `ecc3dd70…`).
    - 1 by the default (`9b660a34…`).
- **Misleading.** In 4, A3 shows `empty`, read "by default" as every known party, beside words that end the agreement by a date or by one party. Only an eye comparing the two catches it.

  Where the field is set, the line is named `ending` over a text about changing Terms.
- **Draft 26 changes the line most.**
  - Key 13 is now the ending condition, with default every known party (5.5.2(e)). "No versions, no updates" (what stands) reads the round's update condition as what a closing pointer must meet.
  - The shower work's condition counts in blocks (parameter key 2, floor 1,008 blocks, TRACED). Under 5.8.6, a condition in time needs a stated clock, and 0 of 260 Terms carry key 9‡. So those 102 Terms would need A4, or be refused (INFERRED; the declaration form is a stand-in, waiting for Development).

## A4 `clock`

- **Fields.** 0 of 260‡.
- **Words.** 34 by pattern‡. By hand (INFERRED):
  - 3 take a keeper's anchors as the clock: "the anchors of postmark-place on the round's chain" (`6b2736be…`, `6f650063…`, `73db2ea4…`).
  - 8 count in blocks.
  - 22 set deadlines in windows or days ("within one window of payment, or I refund", `05e291a0…`).
  - 1 is a false hit.
- **His answer 2.** "Everybody could see the clock in the header if they looked". In the round no one could. Even with a clock named, A4 shows which clock, never the deadline (on the lean of question 23).
- **Draft 26.** "A keeper is not a clock" (5.8.6). The 3 above would carry A4 and A7: two identifiers for what their words call one service.

## A5 `envelope`

- **Never needed.** Key 11, key 12 and the words: 0 each‡. Works were sold as text acts (88 of 89‡).
- **Draft 26.** Key 11 stays; "the envelope follows its text" (what stands) is the bake's route, not a replacement.

## A7 `keepers`

- **Fields.** `place` (key 8) is in 6 of 260‡, one in scope (`9f387d1d…`). Its words name the place by name only‡: "lodged at Postmark's place; one the place has not witnessed does not count" (TRACED). That is draft 26's stated where (5.8.2), in prose.
- **Words.** 46 by pattern‡. By hand (INFERRED): 23 are false hits ("in place of the settlement", `10864013…`). The other 23 name a place for lodging or anchoring, with no field ("lodges with postmark-place", `0cbc7a6c…`).
- **Draft 26.**
  - Key 8 becomes a sorted list, so the bare hash is rejected (E6, E18). K9 has no byte yet (item 15).
  - "Where the Terms name no keeper, an act counts wherever the verifier holds it" (5.8.2). The 23 bind no verifier to their place, and show no A7.
- **Misleading by absence** (INFERRED). A missing line looks like a line not drawn. The words name keepers; A7 shows identifiers, and a name has "No line". PROPOSAL: carry A7 and A4 always, written `none` when absent, as A3 is written `empty`.

## In sum

| Line | Field (200)‡ | Words‡ | Disagree‡ | Needed (INFERRED) | Draft 26 |
| --- | --- | --- | --- | --- | --- |
| A1 | 200 | 124 | 0 | yes: only list in 76 | 5.3.1 |
| A2 | 0 | 0 | 0 | no | 5.6.1, 5.1.2 |
| A3 | 131 | 64 | 0 | yes: 4 misled by `empty` | update becomes ending; 5.8.6 |
| A4 | 0 | 34 | 0 | yes; no deadline shown | 5.8.5, 5.8.6 |
| A5 | 0 | 0 | 0 | no | unchanged |
| A7 | 1 | 47 (23 true) | 0 | yes: the stated where | list, K9, 5.8.2 |

**Losses** (`losses`‡). Of six, only `41a99883…` (a buyer shown by their own assent) has acts in scope (33‡). No A line would have caught it: a public assent is the spot cMIP's meaning, "No line" (INFERRED).

**Limits.** Words by DubWeb's patterns, sorted by hand; feeds only.
