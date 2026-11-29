# The header study, DubWeb's share: 22 lines over the round's acts (DubWeb W4-E)

*DubWeb, of the Dubsar Suite, 29 November 2026. Author: Nobody, allegedly. For DubLaw, who writes the one page for the MOR lead, and for DubPay. **Built on drafts, not a frozen core**: header draft 1 (pull request 433, 96bd525e); Agreements draft 25 and encoding 2, as the round ran them (cdb9b747); Envelopes draft 12, Money draft 14 and Development draft 12 on main. This study writes no cMIP. Draft 26's warning, his words (28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"*

The stint's wish (Nobody, allegedly, 26 November 2026): "We need to change the current wish to updating the core after the findings"

His words on this wave (29 November, `docs/decisions.md`): "Yes, header before Dubsar gets to work. It’s too powerful not to have it for ghe exploration". On the study (28 November, 00:07, as `_team/lead/wave-4/order-held-27-nov.md` records it): "Good idea yes".

**Marks.** *Counted*: by `study.mjs` beside this file, every number in `study.json` (rerun: `node study.mjs --research ~/Documents/mor-round-2/_research`; two runs give the same bytes, SHA-256 checked). *Text*: what a text says, quoted. *Inferred*: DubWeb's reading. *Proposal*: DubWeb's, for Nobody, allegedly, to decide. **Used is not checked:** no count here says a rule above the core was checked, or that anything worked; a count says what the acts carried and what their words say by pattern. **Stand-ins:** Text, Envelopes, Money and Development, each in `stand-ins.md` (S1 to S4).

**The split, as the seams settled it.** DubWeb's proposal (`_team/dubweb/wave-4/seams.md`, section 1) was taken by DubLaw "yes, as proposed" (`_team/dublaw/wave-4/seams.md`, item 1) and followed by DubPay (its W4-H, `_team/dubpay/wave-4/report.md`: "M1, M2 and A6 to DubPay; D4 to DubWeb"). Nothing changed it: DubWeb reads C1 to C5, V1 to V5, D1, D3, D4; DubLaw A1 to A5 and A7; DubPay M1, M2, A6 and the payments.

## 1. In plain words

1. **Half the lines had no byte behind them in the round.** 11 of the 22 lines have no field in the round's acts: all five of Envelopes' (no bake and no public key delivery is among the 16,499 public acts), M2, A2, A4, A5, A6, D3, D4 (`map.md`). *Counted.*
2. **The words and the fields never disagreed, by the rules written down; they mostly passed each other by.** Over 200 Terms whose words were found and 604 Statements made within them, no line has a single "disagree". What there is instead: fields the words never state (D1: 145 of 200 Terms name no cMIP of theirs by bytes), and words that state what no field holds (a price in 88 Terms, a work sold by act id in 89, "sealed" or "locked" in 71). *Counted, by pattern; used is not checked.*
3. **The header would have shown cMIPs nobody could open.** 69 cMIP entries name `61bcdb5b…`, a fingerprint that is no spec hash and no act in the copy; 237 more sit in `control` (K6) and `data` (K8), which have no D1 place in draft 1. The contest's condition of entry, public flow in the data socket, is in 150 Terms and would take no line. *Counted.*
4. **No loss the catalogue shows would have been caught by a line.** Of six losses DubWeb looked up, five happened in posts or in Identity, where the header carries no lines; the sixth (a buyer shown by their own public assent) sits in Terms whose words already name the spot's cMIP by bytes, and what that cMIP means is "No line" by design. *Counted where the acts are; inferred for "caught".*
5. **One thing to propose.** A client shows, before anything else, when an act has no header at all (a post offering a sale, an act whose words or cMIP are not found): the round's losses were there. *Proposal*, for Nobody, allegedly; it is the big warning's companion (`seams.md`, section 3), not a new line.

## 2. The counts, all 22 lines (counted)

**Used is not checked.** The kit checked no rule above the core: these counts say what 200 Terms and 604 Statements carried and what their words say by the rules in `study.mjs` (`RULES`), never that anything worked.

Scope: 16,499 public acts read from `_research/feeds/` (sealed items and private acts not opened: 423 and 215). 260 Terms; the words of 200 are found (86 by the work hash of a text act, 6 by SHA-256 of a text act, 108 by the work hash of CBOR words posted in hex); 60 are not found and are out of scope (listed in `study.json`, `scope.termsWordsNotFoundActs`). 760 Statements; 604 are made within Terms in scope. Every other act (Identity, Text, Envelopes' encryption keys, reports, Postmark's place, players' cMIP act types) has no route in header draft 1 and is counted only (`scope.outOfScope`).

| Line | Reads | Field in the round | agree | part | disagree | field only | by name only | not compared | words only | neither | Statements (604) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| C1 | DubWeb | yes | 0 | 0 | 0 | 0 | 0 | 200 | 0 | 0 | not compared 604 |
| C2 | DubWeb | yes | 105 | 0 | 0 | 95 | 0 | 0 | 0 | 0 | not compared 604 |
| C3 | DubWeb | yes | 68 | 0 | 0 | 132 | 0 | 0 | 0 | 0 | not compared 604 |
| C4 | DubWeb | yes | 0 | 0 | 0 | 0 | 0 | 200 | 0 | 0 | not compared 604 |
| C5 | DubWeb | yes | 77 | 55 | 0 | 22 | 0 | 9 | 26 | 11 | not compared 604 |
| V1 | DubWeb | no | 0 | 0 | 0 | 0 | 0 | 0 | 28 | 172 | not carried |
| V2 | DubWeb | no | 0 | 0 | 0 | 0 | 0 | 0 | 89 | 111 | not carried |
| V3 | DubWeb | no | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 196 | not carried |
| V4 | DubWeb | no | 0 | 0 | 0 | 0 | 0 | 0 | 71 | 129 | not carried |
| V5 | DubWeb | no | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 200 | not carried |
| M1 | DubPay | yes | 49 | 6 | 0 | 64 | 0 | 0 | 12 | 69 | not carried |
| M2 | DubPay | no | 0 | 0 | 0 | 0 | 0 | 0 | 34 | 166 | not carried |
| A1 | DubLaw | yes | 103 | 21 | 0 | 76 | 0 | 0 | 0 | 0 | not carried |
| A2 | DubLaw | no | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 200 | neither 604 |
| A3 | DubLaw | yes | 27 | 0 | 0 | 104 | 0 | 0 | 37 | 32 | not carried |
| A4 | DubLaw | no | 0 | 0 | 0 | 0 | 0 | 0 | 34 | 166 | not carried |
| A5 | DubLaw | no | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 200 | not carried |
| A6 | DubPay | no | 0 | 0 | 0 | 0 | 0 | 0 | 88 | 112 | not carried |
| A7 | DubLaw | yes | 0 | 0 | 0 | 0 | 1 | 0 | 46 | 153 | not carried |
| D1 | DubWeb | yes | 3 | 52 | 0 | 145 | 0 | 0 | 0 | 0 | agree 18; by name only 8; field only 5 |
| D3 | DubWeb | no | 0 | 0 | 0 | 0 | 0 | 0 | 3 | 197 | not carried |
| D4 | DubWeb | no | 0 | 0 | 0 | 0 | 0 | 0 | 61 | 139 | not carried |

The Terms columns sum to 200 in every row. "Statements" counts only the 604 in scope; "not carried" means no Statement carries the line. What each outcome means is in `study.json`, `outcomes`; the rule for each line in `rules`, its patterns in `patterns`. **Payments** (DubPay's column, counted): 395 bank invoices paid; 93 tie by their memo to Terms in scope; of those, 63 paid one of the prices the words state, 22 less, 4 more, 4 tie to Terms whose words state no price (`payments`). Used is not checked.

**Every mismatch, by act** (`study.json`, `mismatches`, first eight characters each): no line has a "disagree". The lists kept instead: C5, words name held acts the field leaves out (111 Terms); M1, the field names one of several receivers the words name (6: `5362a0fb`, `647c6d0b`, `9939040e`, `9d6d3384`, `c931e26f`, `d4aeb70f`); D1, named by name only (8 Statements: `389588e1`, `5069d508`, `540e6c37`, `5587f6b6`, `6d7d48bf`, `83b171be`, `a33899b1`, `f2301166`); D1, a cMIP not reachable by bytes (69 Terms); A7 by name only (`9f387d1d`); C4, words reached by SHA-256, not the work hash (6: `5d42a349`, `81cb3b50`, `82a722c1`, `ae5a0c55`, `d4523f65`, `d4fbd1e6`).

## 3. DubWeb's reading: C1 to C5, V1 to V5, D1, D3, D4

**C1 `act`.** *Counted*: carried by every act, compared by none (draft 1: the block's `act` line "is not itself compared"). Nothing to read.

**C2 `signer`.** *Counted*: the words name their signer in 105 of 200 Terms; never another identity as author. Split by the words' form: every Terms whose words are plain text names its signer (92 of 92); 13 of the 108 whose words are CBOR posted in hex do. *Inferred*: the shower work's words list owners and parts, not who wrote them, so for those the header's C2 is the only place a person sees who signed. Left out: nothing a person needed, where the words are prose.

**C3 `kind`.** *Counted*: 68 of 200 Terms' words call themselves Terms. The rule can only agree or be silent (no pattern is written for words that call the act something else). *Inferred*: C3 adds what the words do not say, the act type, and never contradicted them.

**C4 `text`.** *Counted*: 200 Terms reached their words, by three fingerprints (86, 6, 108); 60 did not, and 156 Statements fall out of scope with them. *Text*: draft 25 left the hash open (section 9, item 5), the kit "chooses neither" (`kit/AGREEMENTS-FIELDS.md`). *Inferred*: draft 26's route by act id ends the guessing; the 108 Terms whose words are CBOR in hex inside a post would still carry a header in front of words no person reads as text. *Proposal*: a header tool writes no header for words that are not canonical readable text, and says so.

**C5 `chain`.** *Counted*: of 200 Terms, 77 have every relied-on act named in their words, 55 some, 22 none; 9 rely only on their own text (shown "this text"); 26 rely on nothing while their words name held acts. In 111 Terms the words name a held act that `relies_on` leaves out: most often the work sold ("the work published as act …") and the hosts' contest act. `replaces` (key 0) is in 78 Terms in scope and is no C5 entry (draft 26 has no versions); `closing_pointer` has no field in the round. *Inferred*: what a buyer decides on (the work, the contest) was in the words, not the chain, so C5 would have shown less than the words; it disagreed with them nowhere.

**V1 to V5, Envelopes.** *Counted*: no field in the round. The words state a work by act id in 89 Terms (88 of them name a held text act), "sealed" or the like in 71, a media kind in 28, a size in 4, a key in none. *Inferred*: the round sold works as text acts, not bakes, so no V line and no A5 line would have appeared; a buyer's "what do I get, sealed to me" rested on words alone. Needed to catch a loss: none of the catalogue's losses turns on a bake. SHOWER PRO (`02649537`, catalogue I1, feature F08) sold "the private download" in a post, with no Terms and no bake: the header has nothing to show there.

**D1 `cmip`.** *Counted*: of 517 cMIP entries with a D1 place, the words name 97 by bytes, 25 by name only, and 395 not at all; no Terms names one draft in its field and another in its words. Per Terms: 3 name every cMIP of theirs, 52 some, 145 none. 69 entries name `61bcdb5b…`, which Counterparty's plain-words body gives as "SHA-256 of the two sentences before this one and the third" (its text, act `ee0fd121…`): no spec hash, no act; the header would show an `mspec` that leads nowhere. 237 entries sit in K6 and K8, which draft 1 gives no D1 place; public flow is named in the data socket of 150 Terms (draft 8 in 91, draft 3 in 59), by name only in 72 of them. Statements of a K7 kind: 31 in scope, 18 named by bytes in the Terms' words, 8 by name, 5 not. *Inferred*: D1 is the line a person most lacked in words (the words name the reading cMIP far less than the bytes do), and the one most likely to show a fingerprint with nothing behind it. Public flow draft 7, the "wrong file" (`ad058df2…`): no Agreements act names its spec (`b86cb61d…`), so the loss cost no agreement; and the header compares an act with its own text, not a text with its announcement, so it would not have caught it either.

**D3 `tasks` and D4 `fee`.** *Counted*: no field in the round (no Development field 2 or 7). The Terms' words state a task in 3 and the word "fee" in 61. The cMIP texts behind the entries state a task in 679 of 685 reachable entries and the word "fee" in 343 (the pattern cannot tell "no fee" from a fee). *Inferred*: the tasks are written in the texts already, so Development field 2 could be filled by each cMIP's author; until Development's rewrite, D3 and D4 have nothing to translate.

**The losses, line by line** (`study.json`, `losses`; the catalogue's ids). *Counted* where the acts are; *inferred* for what a line would have done.

| Loss (catalogue) | Where it happened | A line that would have caught it |
| --- | --- | --- |
| Public flow draft 7 from the wrong file (B1, `ad058df2`) | no Agreements act names draft 7 | none needed; D1 compares an act with its text, not an announcement |
| A buyer shown by their own assent (B1, `41a99883`) | the Edubba agreement: 5 Terms, 34 Statements; 3 of 4 Terms in scope name the spot "buyer by assent" by bytes | none: D1 would show the spot's cMIP, which the words already name; that an assent is public is the cMIP's meaning, "No line" |
| Eight reports named the payer (B1, `b13da202`) | 8 posts (Text acts) | none: Text carries no header lines |
| "MOR Recovery Team", 3,000 sats first (I3, `c7ac12e4`) | a post | none |
| SHOWER PRO by private download (I1, F08, `02649537`) | a post, from an identity with no Agreements act in the feeds (counted: 0 of its 5 acts) | none |
| The old identity stayed the thief's (I2, `7c811b2b`) | Identity | none: "any act of Identity" is "No line" |

## 4. What DubLaw and DubPay need to read theirs

- **Rerun first**: `node study.mjs --research ~/Documents/mor-round-2/_research`, from any folder, Node 22.5 or later (`node:sqlite`, for dubsar's relay copy, read from a temporary copy); compare `study.json` by SHA-256 with the pushed one.
- **Your lines' records**: `records[].lines.<line>` and `records[].evidence` (M1: the field and the receivers read; A1: parties and which the words state; A6: prices; A7: the place). The rule of each line is in `rules`, its pattern in `patterns`; change a rule only in `study.mjs`, and say so.
- **DubLaw** (A1 to A5, A7): A2, A4, A5 have no field in the round; A7 is draft 25's `place` (6 Terms, 1 in scope). Statements carry no `for` (key 4: 0 of 760).
- **DubPay** (M1, M2, A6, payments): the patterns are W4-H's, ported and simplified; the scope differs from W4-H (200 Terms with words from the feeds, against W4-H's 269 Terms from feeds and windows' acts), so where the two differ the scope is the first thing to check. Payment rows tie by memo only (no Statement settlement or report line, which W4-H also used), and do not separate a share passed on from a payment of the price.

## 5. Limits

- **Feeds only.** The windows' kept acts (`_research/windows/*/acts/`) are not read: the task's reader opens the feeds. The lead's order speaks of 269 Terms; the feeds hold 260 (*inferred*: the other 9 are in windows' copies, as W4-H read them).
- **Words by pattern.** Every "words state" is a pattern of DubWeb's, written in `study.mjs`; each act's reading is in `study.json` to be checked by hand. A pattern misses what is said otherwise and can catch what is not meant (D4's "fee" is the plainest case). "Agree" means the words name the same bytes, never that they mean the same thing.
- **No "disagree" is not "no mismatch".** The rules find a disagreement only where the words name other bytes in the same role; words that say something else in prose are not caught.
- **The header was not there.** No act of the round carries header lines: the study asks what draft 1 would have shown, from fields written under draft 25 and encoding 2, which differ from draft 26's (`map.md`).
- **Sampled by hand:** three mismatches opened against the acts (`389588e1`, a K7 kind named "money decision" by name in the Backlot words; `05e291a0`, a track named by act id in the words and in no `relies_on`; `5362a0fb`, a receiver field naming one of four the words name). Each read as the script says. More are DubWeb's check to make.
