# The MIR: report of the pass S1, the sweep's first mover

*The scribe's session S1, 17 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/happy-ptolemy-aav9x9`, from main at 344d0e8, whose `docs/mir/MIR.md` is byte for byte the file at f7ab4273 (sha256 b5854392…1b99; M7's report is in this file's history). Commits: 0fd39fa (stage 1, his two), da5143c, b703860, caf37c5, a603a0a, 09d1ff1, a412e24, 4ba5da9, 84b36eb (stage 2, moves 1 to 8, one commit each), 9682452 and e5b6a0e (stage 3), 37d6340 (stage 4), e0c1a3c (the companion's record), 5676136 (the frame's "agreement" made plain, by the check), and the commit that carries this report (stage 5). Only `docs/mir/MIR.md`, `docs/mir/MIR-companion.md` and this file were touched; the sweep's files are byte for byte as on main. The work follows the MOR lead's note `docs/lead/notes/2026-12-17-the-sweep-reconciled.md`, section "S1", and the eighth reading (`docs/mir/sweep/the-eighth-reading.md`), §2.1; where they differ the note decides. His words are quoted from the ledger only.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December, 16:59).

His warnings, quoted (the ledger, ""Not to be used bare", bigger in the prompts", 28 November, 14:06): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP". Agreements' head paragraph carrying the warning is untouched.

## In plain words

Seven listers each read their own chapter for what was not its own; an eighth reader sorted the lists into moves; the lead reconciled them and brought two things to him. This pass did the first share. His two: Envelopes' rule 16 now says that a chain orders when acts were added to it, never when what they name was made; inside a chain "before" is read against a named act, across chains from knots. And the frame now defines the anchoring, right after the knot: an act pointing to a record outside MOR, to state that the act existed at that point in time, time being defined by that record. Then the eight agreed moves: notes of work went to the companion; what an identity's end does not do went beside Agreements' 5.5; the agreement is now defined in Agreements and the rail and the receipt in Money, the frame keeping one clause and a pointer each; an act that names a bake went to Envelopes; the two "No line" lists were sorted; four sentences went from the frame to Identity and one from Envelopes; two principles came into the frame. Then the contested items the lead settled: Envelopes' rule 23 is not written, its words now in Money's rule 2; the rail's codes are Development's, and the payment cMIP reads them on behalf of a verifier; Agreements' `bake` fields are read by a client and Agreements' rules. One flaw mended in Text, two wordings mended. Nothing renumbered, no answer changed, no MUST, MUST NOT, SHOULD or MAY gained or lost; one written rule fewer (Envelopes' 23), as the note says.

## HIS TWO

**Envelopes, rule 16.** Before (1242): "**Rule 16. Order.** A chain's order records when acts were added to it, never when the things they refer to were created. Every "before" in the core is read inside one named chain, by reference to a specific act (the frame, §3)." After (1245): "**Rule 16. Order.** A chain's order records when acts were added to it, never when the things they refer to were created. Inside a chain, "before" is read by reference to a specific act. Across chains, order is read from knots (the frame, §3)." Word for word as the ledger gives the lead's rewording he took ("Feels right"). Heading kept; no obligation word before or after. What the old rule said beyond it ("Every "before" in the core is read inside one named chain"): the companion, 15.1.

**The anchoring.** The frame, §3, line 44, directly after Knot (43, byte for byte as on main): "- **Anchoring**: an act pointing to a record outside MOR, to state that the act existed at that point in time. Time is defined by that record, never by MOR." Lines that gave way to it:

| Line before | Line after | Before | After |
| --- | --- | --- | --- |
| 224 | 225 | `\| 11 \| Envelopes \| Anchoring \|` | `\| 11 \| Envelopes \| Anchoring (its one socket: Agreements' Terms, `anchoring`) \|` |
| 238 | 239 | "**Anchoring** is task 11, Envelopes'. An **anchoring** is named …; what an anchoring is, and what a Module under it accepts and produces, is Envelopes' part." | "**Anchoring** (§3) is task 11, Envelopes'; its one socket is Agreements' Terms, `anchoring` (Agreements, rule 5.8.5). An anchoring is named …; what a Module under it accepts and produces is Envelopes' part." |
| 1307 | 1310 | task 11's row in Envelopes' §5 | byte for byte |
| 1309 | 1312 | "The cMIP says what an anchoring is, how two anchorings …" | "What an anchoring is, the frame says (the frame, §3). The cMIP says how two anchorings …" |
| 1497 | 1503 | "an anchoring (task 11)" | "an anchoring (the frame, §3; task 11)" (Money, rule 5) |
| 1579 | 1585 | "an anchoring that orders the payment" | "an anchoring (the frame, §3) that orders the payment" (Money, task 17) |
| 2106 | 2117 | "the Module an anchoring names" | "the Module an anchoring (the frame, §3) names" (Development, §3) |

Development's §2 (1989, now 2000) already said "an anchoring … are the frame's (the frame, §2, §3, …)": unchanged. The socket (Agreements, §3, `anchoring`, key 9) and 5.8.5 stay Agreements'. "Time" stands in MIR.md on line 44 alone (twice, "time" and "Time"); before this pass it stood nowhere.

## THE MOVES

In the reading's order. "Before" is MIR.md at f7ab4273; "after", MIR.md at the end of this pass. Every moved sentence is word for word save the citations named.

| Item (the reading's) | Line before | Line after | Citations touched |
| --- | --- | --- | --- |
| **1. A11** Identity 1.40 | 924 | 927 | ", in a session of its own" to the companion, 15.2; the mark "(to check: the codemeister's to write)" kept |
| A11 Agreements 30 | 1654 | 1661 | "`Spec::mir_file_hash`" and draft 26's value to the companion, 15.2; "(§6)" went with them |
| A11 Agreements 30 | 1971 | 1982 | the vectors' sentence to the companion, 15.2 |
| A11 Agreements 30 | 1975 | 1986 | "the vectors' stand-ins … until the codemeister moves them" to the companion, 15.2 |
| A11 Money 1-28 | 1415 | 1419 | none: an example, stays (listed) |
| **2. A7** Identity 1.36 | 824 | 827 (kept: "Nor is it a way … (Agreements, 5.5).") and Agreements 1899 (new, included commentary, italic, after 5.5.5) | Agreements' commentary opens "Of an identity's end (Identity, §4.7):" |
| **3. A1** frame 12 | 169 | 170 (clause: "An agreement is what Agreements' part defines (Agreements, §2); its root is the act id of its Terms act.") and Agreements 1621 (new bullet "**Agreement**") | "(the frame, §4)" on the new bullet, for the root |
| A1 Agreements 1 | 1611 | 1617 | "an agreement, its root, Terms" became "an agreement's root" among the frame's words |
| A1 Agreements 2 | 1639 | 1646 | "are the frame's words (the frame, §5)" → "are this part's, answers in the frame's list (the frame, §5)" |
| A1 Money 1-24 | 1487 | 1493 (pointer "(Agreements, 5.1)") and Agreements 1865 (new paragraph after 5.1.2) | "(Money, rule 4)" on the paragraph |
| **4. A2** frame 22 | 194 | 195 (clause: "A rail Module's rule answers a rail's proof in four words of its own, valid, invalid, pending or unknown (Money, §2 and rule 9).") and Money 1345 (new bullet "**Rail**"), 1379 (the four words, with "(rules 9 and 10)") | "(Money, §2 and rule 9)" → "(rule 9)"; "(Money, rules 9 and 10)" → "(rules 9 and 10)" |
| A2 frame 23 | 201 | 202 ("a receipt (Money, §2)", the MUST NOT kept) and Money 1362 ("**Receipt**: the act that brings into MOR a payment that happened on a rail; …") | "(the frame, §5)" on Money's receipt gone |
| A2 Money question 1 | 1338 | 1341 | the sentence "A rail, a receipt, settled and not settled, and the rail's four words are the frame's (the frame, §5)." cut, each now Money's |
| A2 Identity 1.8 | 333 | 334 | "(The frame's "receipt" is Money's; …)" → "(Money's receipt is the receipt; …)" |
| A2 Development 8 | 2012 | 2023 | "(the frame, §5; Money, rule 9)" → "(Money, §2 and rule 9)" |
| A2 (with A1) Agreements 1611 | 1611 | 1617 | "(the frame, §5; Money, §2)" → "(Money, §2)" |
| **5. A5** frame 18 | 173 | 174 (rule 6 keeps all but the sentence) and Envelopes 1253 (new, after rule 20's line) | "it pays nobody by itself" → "where a payment lands is Money's (Money, rule 2)" |
| **6. A4** Envelopes P25 | 1188 | 1191 | five fields to the frame's "No line" (286), "(§3)" |
| A4 frame 29 | 285 | 286 | "the payer, or a gift" to Money's "No line" (1471), replacing "none"; "a referral" stays, marked "(to check: no chapter's field found: the MOR lead's)" |
| **7. A6** frame 8 | 140 | 141 (pointer "(Identity, §3, "Rotation (type 1)")") and Identity 523 (new paragraph after Rotation's prose) | "(Identity, §3, …)" → "(the frame, §3, "The running summary")" |
| A6 frame 10 | 156 | 157 (pointer "(Identity, §2)") and Identity 323 | none |
| A6 frame 19 | 175 | 176 (pointer "(Identity, §3, "Genesis (type 0)")") and Identity 498 | none |
| A6 frame 5 | 67 | 68 | "(a route's kind 0)" → Identity 552, "A route's kind 0 is a value written as absent (the frame, §3, "Encoding and conventions")." |
| A6 Envelopes P39 | 1254 | 1259 (pointer "The first hop from an identity to its home: Identity, §4.4.") and Identity 736 | "Identity's where-it-lives form" → "the where-it-lives form"; "(Identity, §3, …)" → "(§3, …)" |
| **8. A3** Envelopes P44 | 1274 | 1277 (rule 24 keeps "Each stop lives where its act lives (the frame, §2)") and frame 23 (end of "The direction") | "of another layer" → "of a layer", generalised |
| A3 Money 1-10 | 1458 | 1462 (M3 keeps "Money's and Agreements' (the frame, §5)") and frame 196 (end of the list's last bullet) | generalised: "Where two layers answer of one act, a client shows each answer marked as its layer's, never one." |
| Six pointers at empty places | 68; 934; 1639; 140; 156; 1611 and 1338 | 69, 937 ("(Text, §4.1)"); 1646 (A1); 141, 157 (A6); 1617 (A1, A2), 1341 (A2) | as the note says |

Counts moved by the eight: 0 rules, 0 tasks, 0 fields, 0 kinds, 0 MUST, 0 MUST NOT, 0 SHOULD, 0 MAY.

## The contested items

- **C2.** Rules 15 and 16 stay Envelopes'; nothing but his rule 16.
- **C5.** Envelopes' rule 23 (1266) became "Rule 23 is not written: Money, rule 2." (1271). Its two sentences stand in Money's rule 2 (1479), after its own clause on the bare bake, citations turned ("Money, rule 5" → "rule 5"; "Money, rule 3" → "rule 3"; "Money, §3" → "§3"), and rule 2's "(rule 3; Envelopes, rule 23)" became "(rule 3)". Its included commentary moved beside Money's rule 2 (1485), italic, word for word. Citations of rule 23 that followed: Envelopes' "bare bake" (1074, "(rule 23)" → "(Money, rule 2)"); Money's purpose line (1337, "and for money sent to a bare bake (Envelopes, rule 23)" → "and for the bake (Envelopes, §2)"). Rule 23 carried no obligation word.
- **C7.** Money's "Rail Module" (1342 → 1346) keeps what a request rail and a push rail are, loses the codes and points: "the codes of both are Development's (Development, §3, fields 11 and 13)"; who reads, one sentence: "The payment cMIP reads both there, on behalf of a verifier, never from the Module's code." The other two places say the same: Money's §5 (1581 → 1587, "on behalf of a verifier (§2)") and Development's fields 11 and 13 (2078 → 2089, "on behalf of a verifier"). Development's CDDL (2042 to 2044) is byte for byte.
- **C8.** Agreements' `bake` (1731 → 1738) and `bake_at` (1732 → 1739), "Read by": "Envelopes (§4.8)" → "a client; 5.13 (a knot to the bake: Envelopes, §4.8)"; "Envelopes (§4.5)" → "a client; 5.13 (a knot to the bake's chain: Envelopes, §4.5)". Envelopes' rule 21 (1262 → 1267) keeps its MUST: "… and before counting a delivery of it as made, on which an agreement may rest (Agreements)."
- **C9.** Nothing: Identity's rule 13 stays where its rule is.
- **C10.** Nothing: Development's rule 27 already points at Identity, §4.7 and Agreements, 5.5.
- **C11.** Nothing changed: Identity's rule 12 already points at Envelopes, §4.7. What it leaves: rule 12 still says the sentence again, and Envelopes' 1252 (now 1257) still cites "(Identity, rule 12)" back: a pair, listed for S3.
- **R1.** Nothing: the frame's §7 (287 → 288) already says once "homes and keepers are relays in particular roles".
- **R2.** Money's declarations line (1411 → 1415): "…, so only the chain key changes it; a null value removes it." cut to "Each is declared in the declarations slot (Identity, rule 31), of the specification `MONEY`." What it leaves, unchanged and listed: Money's rule 2 (1479, "changed only with the chain key, in genesis or a rotation that counts (Identity, rules 7 and 31)"), the definitions of the vault, the routing and the custody declaration (1354, 1356, 1357, "Changed only with the chain key"), the purpose (1333, "each changed by its own key") and the commentary at 1483; Identity says it twice (346, 757). Development (2192 → 2203) does not say which key: nothing. The three declarations' formats are read from Money's table: already so.

## The flaws and the wordings

- **Text's 950** (now 953): "a Text act carrying `acks` or `objects` (rule 14)" → "a Text act carrying `objects` (rule 14)", as rule 14 has it.
- **The frame's tags gain `MOR/act`**: not done: it goes with A9, S2's.
- **"The lodge and the fetch"** (Development, 2086 → 2097): "for which of the three verbs it answers, lodge, relay and fetch (the frame, §7)".
- **Identity's 662** (now 665): "1. Decode the act; bytes that are not deterministic CBOR in the frame's shape are **not an act** (the frame, rule 1)."
- **Who reads fields 11 and 13**: as C7.

## Never given again

Envelopes, rule 23: "Rule 23 is not written: Money, rule 2." Its number is never given again. Its words stand in Money, rule 2; its commentary beside it.

## Left for S2

- **The anchoring's other sentences** (each says what an anchoring is, or what anchored is; none cut here): the frame 194 (the qualifiers "As anchored", "per anchoring"); 210 ("the Module an anchoring names"); 237 ("task 11 through the anchoring an act names, whose Module names the anchoring cMIP"); 239 (its second and third sentences: "An anchoring is named by its Module …"; "An act that names an anchoring is **anchored**: placed against what that Module reads …"); Envelopes 1305 (§5's head), 1310 (the row), 1312 (the rest of "Anchoring": "an anchoring is named by its Module …", "What a point is … the Module's"); Agreements 1653, 1670 (E6), 1737 (`anchoring`'s row, "(E6; Envelopes, task 11)"), 1842 (A4), 1957 (5.13.3, "An anchoring places an act against what its Module reads, not after another act"), 1983 and 1984 (§6); Development 2000 (§2's list).
- **`MOR/act`** in the frame's list of its tags (74 → 75): with A9.
- **Met and untouched:** A8's sentence in every §2 (312, 940, 1051, 1338, 1611, 1989, now 313, 943, 1054, 1341, 1617, 2000); A9's Identity 374, 376, 387, 438 and the frame's 135 "(`tagged_hash` as Identity, §3, defines it)"; A10's Identity 393 to 415 and its four pointers (959, 1092, 1379, 2016, now 962, 1095, 1383, 2027); C1's Envelopes rules 7, 9, 10 and the content key (41, 125, 1056); C3's Envelopes rule 25; C4's 27, 658 (Identity, rule 9), 1290 (Envelopes, rule 30), 1292; C6's 169 and 1896 (the MUST NOT on `for`, now 170 and 1907); the codemeister's clause in 5.5.3 ("as shown").

## Left for S3

Repeats noticed, by line after, none cut:

- Money 1335 ("A rail is used through a rail Module, whose rule checks the rail's proof") against Money's new "**Rail**" bullet (1345).
- Money's rule 2 (1479): its own clause "money sent to a bare bake lands where its uploader's payments land (rule 3)" and the carried "where Money's routing gives the uploader's payments to land (rule 3)".
- Money's "**Receipt**" (1362): "the act that brings into MOR a payment that happened on a rail" and "the confirmation of a transaction, translated from the rail back into MOR", two glosses of one thing.
- The frame 196 (new: each answer marked as its layer's, never one) against Agreements' A2 (1840, "two answers, each marked as its layer's, never one").
- Identity's rule 12 (680) against Envelopes 1257 (C11's pair, each citing the other).
- Identity 346 and 757 (only the chain key changes the declarations slot), and Money 1333, 1354, 1356, 1357, 1479, 1483 (R2's rest).
- The frame 195 and Money 1379: the four words, the frame's clause and Money's sentence (by design: one clause and the pointer).
- Agreements 1669 and 1721: "until the codemeister moves them", notes of work the reading did not name in A11 (listed, not moved).

## The guard

Rules are numbered rules (Agreements' its 5.n.m), counted by "**Rule n." and "- **5.n.m**"; MUST apart from MUST NOT; by the method of M7's report, which gives 178 at f7ab4273.

| Chapter | Rules | MUST | MUST NOT | SHOULD | MAY | "Not written" lines | Stated costs | Included commentary |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| The frame | 6 → 6 | 13 → 13 | 9 → 9 | 0 → 0 | 5 → 5 | 1 → 1 | 0 → 0 | 1 → 1 |
| Identity | 49 → 49 | 20 → 20 | 10 → 10 | 14 → 14 | 14 → 14 | 6 → 6 | 3 → 3 | 2 → 2 |
| Text | 14 → 14 | 7 → 7 | 0 → 0 | 3 → 3 | 2 → 2 | 0 → 0 | 0 → 0 | 0 → 0 |
| Envelopes | 21 → 20 | 8 → 8 | 5 → 5 | 3 → 3 | 2 → 2 | 9 → 10 | 2 → 2 | 3 → 2 |
| Money | 17 → 17 | 1 → 1 | 1 → 1 | 2 → 2 | 7 → 7 | 0 → 0 | 3 → 3 | 1 → 2 |
| Agreements | 49 → 49 | 17 → 17 | 11 → 11 | 0 → 0 | 21 → 21 | 0 → 0 | 5 → 5 | 1 → 2 |
| Development | 22 → 22 | 5 → 5 | 1 → 1 | 0 → 0 | 11 → 11 | 10 → 10 | 0 → 0 | 2 → 2 |
| **In all** | **178 → 177** | **71 → 71** | **37 → 37** | **22 → 22** | **62 → 62** | **26 → 27** | **13 → 13** | **10 → 11** |

The one rule fewer is C5's (Envelopes, 23). No obligation word changed in any chapter: rule 23 carried none, and no move carried one. Included commentary: Envelopes' rule 23's went to Money (C5); Identity's at 824 split, its second half going to Agreements (A7), so one more in all. The prompt's "177 → 176" is not what this count gives; see "What needs a choice", 1.

## The marks remaining

Two, in MIR.md: the shorter proof (Identity, §6, 927, "(to check: the codemeister's to write)"), and A4's referral (the frame, §7, 286, "(to check: no chapter's field found: the MOR lead's)"). The head's own sentence on marks (3) is untouched.

## For the codemeister

No vector, test or rejection code cites a line this pass moved by its MIR place, and none was touched. Two lines read the old wording, for the codemeister to weigh:

- `core/tests/review_live_work.rs:228`: "(Envelopes rule 23: what the payment names decides)", a draft-era comment; the words now stand in Money, rule 2.
- `core/vectors/agreements-26/invalid.json:521`: "words/a Text act carrying acks", a draft 26 vector; under the MIR, bytes carrying `acks` (inside key 7, not written) are not an act, as Text's 950 now leaves to the frame's rule 1.

`SPEC_DRAFT_26` and `Spec::mir_file_hash`, which left Agreements' text for the companion (A11), are untouched in the code.

## Flaws found

None in what a rule decides. Loose ends, none stopping a move:

1. **Rule 23's sentences in Money's rule 2.** "Money's rule 2 keeps the words" was read as: the words of rule 23 that rule 2 did not hold move into it, so that nothing rule 23 said is lost; rule 2 now says the bare bake's case twice in other words (S3's).
2. **R2 and Money's rule 2.** Rule 2's subject is which key changes each pot; cutting "the chain key" from it would leave the rule saying nothing. It stays; named here, not cut.
3. **C11's pair.** The note settled the owner without a line to change; the two places still cite each other.
4. **The count.** 178 → 177 by M7's method; the prompt says 177 → 176.

## What needs a choice

For the MOR lead, one batch, each with a lean and its principle line (`docs/lead/principles.md` applied first):

1. **Which count the guard means** (177 → 176 in the prompt; 178 → 177 here, by M7's method, the reading's 178 too). Lean: the numbered rules, as here; the prompt's figure a slip. Principle: "Are you creating rules for exceptions that are covered by logic?"
2. **Rule 23's sentences carried into Money's rule 2** (flaw 1). Lean: keep; S3 trims the overlap. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
3. **Money's rule 2 and the definitions keep "the chain key"** (flaw 2, R2's rest). Lean: rule 2 stays as it is; the definitions and the commentary go to S3 as repeats of Identity, rule 31. Principle: "Are you creating rules for exceptions that are covered by logic?"
4. **The shorter proof's mark** (A11): only ", in a session of its own" left; "(to check: the codemeister's to write)" kept, the head's convention saying whose it is. Lean: keep. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
5. **Money 1-28** (1419, the vault's example sources): stays as an example. Lean: keep. Principle: "Yes, it is the purpose I think. It’s “I need to know this to decide” so “what is needed in order to decide must have the human translation of the bytes”"
6. **The mandate stays bold in the frame** (169's sentences on `for`, which the reading says the mover leaves whole), so Agreements' 1611 still calls the mandate the frame's. Lean: keep until C6 (S2). Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
7. **"An agreement has no vault…" placed in 5.1 as a paragraph with no number** (A1). Lean: keep: it states a fact and no rule, so it takes no number. Principle: "Are you creating rules for exceptions that are covered by logic?"
8. **The frame's "agreement" made plain** (the check: no word defined twice); the reading's §1.2 had kept it bold. Lean: keep plain. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
9. **"Pending" and "unknown" no longer bold anywhere** (A2: the frame's bold went; Money's sentence names them plain). Lean: keep; S2 or S3 may bold them in Money. No principle line decides it.
10. **The mover's wordings**: A5's "where a payment lands is Money's (Money, rule 2)"; A6's pointer forms (the frame 141, 157, 176; Envelopes 1259 "The first hop from an identity to its home: Identity, §4.4."); Identity 552 on the route's kind 0; A3's two generalised sentences in the frame (23, 196); Agreements 1646 "are this part's, answers in the frame's list"; C8's "Read by" wording; rule 21's "on which an agreement may rest". Lean: keep, each from the sentence it replaces. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
11. **934 reads "(Text, §4.1)" inside Text**, as the note says, where Text's head cites its own sections by a bare §. Lean: "(§4.1)". Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
12. **Envelopes, rule 16's old sentence recorded in the companion** (15.1), though he called it the wrong claim. Lean: keep, as a record. Principle: "Nothing is ever updated, it’s new acts."
13. **Agreements 1669 and 1721**, notes of work like A11's, not named by the reading. Lean: S3 or a later A11, to the companion. Principle: "Are you creating rules for exceptions that are covered by logic?"
14. **Identity's first check now bolds "not an act"**, as the answers are bolded elsewhere. Lean: keep. No principle line decides it.

The listers' 63 questions: those on A11, A7, A1, A2, A5, A4, A6, A3, C2, C5, C7 to C11, R1 and R2 are answered by the note as placed above; none bearing on S1 is left open but those listed here.

**His alone, set apart, no lean:** none.

## The check

By script (in the scribe's scratch, not the repository), on MIR.md against the file at f7ab4273, after every edit of it; each line pass or fail:

```
pass | his rule 16, word for word, in Envelopes, once
pass | rule 16's old "Every before" sentence gone from the MIR
pass | Knot's bullet byte for byte as on main
pass | his anchoring bullet, word for word, directly after Knot (line 44)
pass | "time" in MIR.md only in his bullet: lines [44]
pass | task 11 keeps its number and row; the row says where its one socket is
pass | Envelopes' §5 task 11 row (1307) byte for byte
pass | Envelopes' §5 (1309) loses "The cMIP says what an anchoring is", points at the frame
pass | the frame's 238 gives way: pointer to §3 and to the socket
pass | the socket (key 9) and 5.8.5 stay Agreements'
pass | Money's and Development's uses point at the frame
pass | A11 Identity 1.40 (924): at its destination (Identity), absent from Identity
pass | A11 Agreements 30 (1654): at its destination (Agreements), absent from Agreements
pass | A11 Agreements 30 (1654): at its destination (MIR-companion), absent from Agreements
pass | A11 Agreements 30 (1971): at its destination (MIR-companion), absent from Agreements
pass | A11 Agreements 30 (1975): at its destination (MIR-companion), absent from Agreements
pass | A7 Identity 1.36 (824): at its destination (Agreements), absent from Identity
pass | A7 pointer from Identity §4.7: at its destination (Identity), pointer left
pass | A1 frame 12 (169): at its destination (Agreements), absent from frame
pass | A1 frame 169 clause: at its destination (frame), pointer left
pass | A1 Agreements 1 (1611): at its destination (Agreements), absent from Agreements
pass | A1 Agreements 2 (1639): at its destination (Agreements), absent from Agreements
pass | A1 Money 1-24 (1487): at its destination (Agreements), absent from Money
pass | A1 Money 1487 pointer: at its destination (Money), pointer left
pass | A2 frame 22 (194) rail: at its destination (Money), absent from frame
pass | A2 frame 22 (194) four words: at its destination (Money), absent from frame
pass | A2 frame 194 clause: at its destination (frame), pointer left
pass | A2 frame 23 (201): at its destination (Money), absent from frame
pass | A2 frame 201 MUST NOT kept: at its destination (frame), pointer left
pass | A2 Money question 1 (1338): at its destination (Money), absent from Money
pass | A2 Money 1358: at its destination (Money), absent from Money
pass | A2 Identity 1.8 (333): at its destination (Identity), absent from Identity
pass | A2 Development 8 (2012): at its destination (Development), absent from Development
pass | A2 Agreements 1611: at its destination (Agreements), absent from Agreements
pass | A5 frame 18 (173): at its destination (Envelopes), absent from frame
pass | A4 Envelopes P25 (1188): at its destination (frame), absent from Envelopes
pass | A4 frame 29 (285) payer, gift: at its destination (Money), absent from frame
pass | A4 frame 29 (285) referral, marked: at its destination (frame), absent from frame
pass | A6 frame 8 (140): at its destination (Identity), absent from frame
pass | A6 frame 140 pointer: at its destination (frame), pointer left
pass | A6 frame 10 (156): at its destination (Identity), absent from frame
pass | A6 frame 19 (175): at its destination (Identity), absent from frame
pass | A6 frame 5 (67): at its destination (Identity), absent from frame
pass | A6 Envelopes P39 (1254): at its destination (Identity), absent from Envelopes
pass | A6 Envelopes 1254 pointer: at its destination (Envelopes), pointer left
pass | A3 Envelopes P44 (1274): at its destination (frame), absent from Envelopes
pass | A3 Envelopes rule 24 pointer: at its destination (Envelopes), pointer left
pass | A3 Money 1-10 (1458): at its destination (frame), absent from Money
pass | A3 Money M3 pointer: at its destination (Money), pointer left
pass | A3 pointer 68: at its destination (frame), absent from frame
pass | A3 pointer 934: at its destination (Text), absent from Text
pass | C2: rules 15 and 16 stay Envelopes'; rule 16 his alone
pass | C5: Envelopes' rule 23 not written, its pointer
pass | C5: rule 23 carried no MUST, MUST NOT, SHOULD or MAY (so none is lost)
pass | C5: Money's rule 2 carries rule 23's words, its citation to rule 23 gone
pass | C5: rule 23's included commentary beside Money's rule 2, italic
pass | C5: no citation of Envelopes' rule 23 left
pass | C7: Money's 1342 keeps the kinds, points at Development for the codes; who reads, one sentence
pass | C7: the three places say the payment cMIP, on behalf of a verifier
pass | C7: Development's fields 11 and 13 keep the codes, byte for byte
pass | C8: the marks "Read by: Envelopes" reworded
pass | C8: rule 21 keeps its MUST, names Agreements only as what may rest on the delivery
pass | C9: Identity's rule 13 unchanged
pass | C10: Development's rule 27 unchanged, already points at Identity §4.7 and Agreements 5.5
pass | C11: Identity's rule 12 unchanged, already points at Envelopes §4.7 (1252)
pass | R1: the frame already says once that a home is a relay in a role (287)
pass | R2: Money's declarations line points at Identity and no longer says which key
pass | flaw: Text's 950
pass | flaw 2 (frame's tags gain `MOR/act`): not done here, S2's with A9
pass | wording: 2086 names the three verbs
pass | wording: Identity's 662 takes the answer's words
pass | every citation across chapters resolves by content: "X, rule n", "X, §n", "Agreements, 5.n.m", "X, §n, "name"" and a part's own "(§n, "name")": unresolved before 0, after 0
pass | MIR.md differs from f7ab4273 in 69 lines (after), each tied to an item (below); the lines removed are rule 23's commentary and the empty line after it (C5)
pass | the sweep's eight files byte for byte (sha256, before and after)
pass | the seven chapters' cuts, cut as Development, rule 26 says, each canonical by text::check after the edits; the whole text too
pass | rules 178 → 177, Envelopes 21 → 20 alone (C5); MUST 71, MUST NOT 37, SHOULD 22, MAY 62, each chapter unchanged
pass | forbidden words 0 before and after: clock, MICS, MIP, collective, succession, xtype, void, "disputed by", "judge", `envelope`; "time" 0 before, 2 after, both on line 44 (his bullet)
pass | no word bolded in two places that was not before ("not an act" is an answer, bolded at its uses, as before); none newly bolded; "pending" and "unknown" no longer bolded
pass | marks "(to check: …)": two, the shorter proof (927) and the referral (286)
pass | no line ends in a space; no key, signing word, address, port, access detail, personal name or nickname added (pattern counts equal before and after)
pass | only docs/mir/ touched: MIR.md, MIR-companion.md, report.md
```

The diff, line by line (MIR.md after), each tied to its item:

```
23 | move 8 A3: frame 23
44 | his two (b): anchoring bullet
68 | move 7 A6: frame 67
69 | move 8: pointer 68
141 | move 7 A6: frame 140
157 | move 7 A6: frame 156
170 | move 3 A1: frame 169
174 | move 5 A5: frame 173
176 | move 7 A6: frame 175
195 | move 4 A2: frame 194
196 | move 8 A3: frame 195
202 | move 4 A2: frame 201
225 | his two (b): task 11's row
239 | his two (b): the frame's 238
286 | move 6 A4: frame 285
323 | move 7 A6: Identity 322
334 | move 4 A2: Identity 333
498 | move 7 A6: Identity 497
522 | (empty line added beside the next)
523 | move 7 A6: Identity Rotation
552 | move 7 A6: Identity Routes
665 | wording: Identity 662
736 | move 7 A6: Identity 733
827 | move 2 A7: Identity 824
927 | move 1 A11: Identity 924
937 | move 8: pointer 934
953 | flaw: Text 950
1074 | C5: bare bake's citation
1191 | move 6 A4: Envelopes 1188
1245 | his two (a): rule 16
1253 | move 5 A5: Envelopes §4.6
1254 | (empty line added beside the next)
1259 | move 7 A6: Envelopes 1254
1267 | C8: Envelopes rule 21
1271 | C5: Envelopes rule 23
1277 | move 8 A3: Envelopes 1274
1312 | his two (b): Envelopes §5 (1309)
1337 | C5: Money's purpose line
1341 | move 4 A2: Money 1338
1345 | move 4 A2: Money §2 rail
1346 | C7: Money 1342
1362 | move 4 A2: Money 1358
1379 | move 4 A2: Money 1375
1415 | R2: Money 1411
1462 | move 8 A3: Money 1458
1471 | move 6 A4: Money 1467
1479 | C5: Money rule 2
1484 | (empty line added beside the next)
1485 | C5: commentary beside Money rule 2
1493 | move 3 A1: Money 1487
1503 | his two (b): Money's/Development's uses
1585 | his two (b): Money's/Development's uses
1587 | C7: Money 1581
1617 | moves 3 and 4 (A1, A2): Agreements 1611
1621 | move 3 A1: Agreements §2 bullet
1646 | move 3 A1: Agreements 1639
1661 | move 1 A11: Agreements 1654
1738 | C8: `bake` mark
1739 | C8: `bake_at` mark
1865 | move 3 A1: Agreements 5.1
1866 | (empty line added beside the next)
1898 | (empty line added beside the next)
1899 | move 2 A7: Agreements beside 5.5
1982 | move 1 A11: Agreements 1971
1986 | move 1 A11: Agreements 1975
2023 | move 4 A2: Development 2012
2089 | C7: Development 2078
2097 | wording: 2086
2117 | his two (b): Money's/Development's uses
```

## The counts

The whole MIR: 325,153 bytes, 2,206 lines, 58,833 words before; 325,926 bytes, 2,217 lines, 58,974 words after (`wc`). The companion: 441,337 bytes, 2,094 lines, 77,464 words before; 454,189 bytes, 2,166 lines, 79,751 words after (its section 15 added).

| Chapter | Words before | Words after | Bytes before | Bytes after |
| --- | --- | --- | --- | --- |
| The frame | 7,995 | 7,995 | 43,556 | 43,608 |
| Identity | 12,802 | 12,871 | 72,318 | 72,717 |
| Text | 2,327 | 2,324 | 13,155 | 13,142 |
| Envelopes | 5,944 | 5,839 | 32,749 | 32,059 |
| Money | 6,416 | 6,515 | 35,018 | 35,642 |
| Agreements | 16,845 | 16,920 | 92,364 | 92,732 |
| Development | 6,512 | 6,518 | 35,980 | 36,013 |

Words by chapter are counted by splitting on white space; bytes are the cuts of rule 26.

## The hashes

Computed last, after every other edit of `MIR.md`, by a scratch crate calling `Spec::mir_file_hash`, which gives M7's `17906107…d783` on the file at f7ab4273:

- Tagged, by `Spec::mir_file_hash`: `16f925a13680fb7689660d1f83ddd6a09ddcf6ed82c6a4a9fe1b2a0056832f5b` (before: `179061079820d813ec99a6a4a18a5b965611dc44c6ed9a7e0587ef5b1203d783`).
- Plain sha256 of `docs/mir/MIR.md`: `39e1d9f95dc55e0d82b28257477c78b70b5319a97b1a308dc655769cd1c681e6` (before: `b58543924ad8c4eac84c258cbcb2c63a4d24ee3b77c60e603dd23b8e48411b99`).
