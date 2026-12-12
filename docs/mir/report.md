# The MIR, Agreements' part: report of session A1

*The scribe's, 12 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from 725019cb (M2's last commit). M2's report is in this file's history at 725019cb; M1's at 25f9a3ea, I4's at 0320d26e, E1's at 4c10b7e3, I3's at 0503aab2, T1's and I2's before them.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

His warning, quoted, as the part now carries it at its head: "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

## In plain words

Agreements' part is written into the MIR, after Money's. It is draft 26 trimmed to the bare minimum, on his rule: what an ingredient is, what each socket is given and must answer, the words a verifier may give, and what no cMIP may break; what a cMIP does with an ingredient is gone, with every reason, example and "old case". Nothing in the rules reads what hour it is: the sixteen "time" places left, and 5.8.5 now says three things about the anchoring the Terms name and no more. The tasks carry the frame's numbers, 18 to 24, and no K-letter. One rule is new, 5.12.10, "disputed", written as the MOR lead proposes it and nowhere settled: an act a party disowned after another party built on it is disputed, the core settles nothing of it, and humans settle it through the cMIP and the contest. The bytes are encoding 3's, unmoved, checked by script; the one collision, where the frame and Envelopes' part put `for` at the inside's key 11 while encoding 3 gives a Statement its own `for` at payload key 4 and Terms none, is written down and left for the codemeister and the MOR lead. A fresh reader who had seen none of the sources read the MIR and then the part, and answered the six questions; three of its stumbles needed no choice and are fixed, the rest are listed below.

Four commits: stage 1 (the part, and seventeen waiting lines), stage 2 (the companion's section 9), stage 3 (the check and the stranger), stage 4 (this report). Only `docs/mir/` is touched. No code, vector, byte or key moved.

## What changed, and on which line of his

| # | His line | What changed |
| --- | --- | --- |
| 1 | "But why in Mor documents? It explains cMIPs stuff"; "Yes, the core documents should only state the bare minimum." (the ledger, "Time is the cMIPs' business", 10 December) | "time" leaves in its sixteen places, with the explaining (below, "No time"); §3.4 of draft 26 is gone whole; 5.8.5 is rewritten on the lead's three; task 21's row gives its answer with its ground, an act or what it read from the anchoring |
| 2 | "please, use my language" (the ledger, "The core's words") | "hand their voice" and "agent" (5.6.3) → "delegate", "delegating"; "the cMIP that judges" (5.9.2) → "checks"; "mandate", "verdict", "pair", "act type", "relied on, set aside", `anchoring`, "as anchored", "knot", "pointer", "statement", "root" stay |
| 3 | the frame's one numbering (the frame, §6) | K1 to K9 → tasks 18 to 24, in the frame's table form (§5); the companion keeps the K-letter table (9.3) |
| 4 | "if relied on it makes sense to consider it disputed"; "the dispute is the agreement and all that follows"; "Humans have to settle it, and contest could follow if not settled right." (11 December) | the new rule, 5.12.10, beside 5.12.6, as the lead proposes it (below) |
| 5 | the document as it now stands | draft 26's §2 and every citation follow the MIR: no witness act, no reliance in Identity, no succession; anchoring is Envelopes' task 11; Money's tasks 6, 16, 17 and rule 5 as M2 left them; M2's seven for this part, T1's and E1's lists, each placed or listed |
| 6 | the lead's and the codemeister's answers held for this part | four answers placed: 5.8.3 (an act at none of several keepers: not shown, naming the keepers asked), 5.6.4 (ending by anchoring, act not anchored: not shown, as anchored), 5.1.2 (the fallback with only some signers' acts held: not shown, as shown), 5.8.5 and task 18 (an obligation under provisional Terms: not shown, not yet anchored) |
| 7 | header 2's lines into the parts (the audit's answer 3) | the header's eight Agreements lines, A1 to A8, written into §3 from draft 2 at e60cc942; the ten "must add" rows for Agreements each done |
| 8 | the inheritance agreement, pointed at from Identity's slot | nothing written: nothing in the part stands against it (below, "For the header" and "Open") |

By count: 48 rules of draft 26, 47 written under their numbers, 1 rewritten (5.8.5); 1 rule new (5.12.10); 3 answer phrases of draft 26 given in the frame's words, 0 stopped; 16 "time" places gone; 17 waiting lines confirmed, 0 corrected, 3 left and listed (the collision); 45 CDDL lines equal to encoding 3's; 7 open parameters where draft 26 had 8 (two of its eight are Development's and are named as such; the collision and the keeper's identifier added).

## THE NEW RULE

Set apart for Nobody, allegedly, to read. It is the MOR lead's proposal, written as proposed, to check; nothing is added to it; nothing in it is decided.

> - **5.12.10** **Disputed: an act disowned, and relied on** (the MOR lead's proposal, to check). An act made within an agreement, or a payee pointer a party's receipt paid for it (Money, rules 4 and 5), that Identity answers **not valid** because its signer's rotation left it out or disowned it (Identity, rule 34), and on which another party's act rests (as 5.12.6 reads "rests on": it names it, in `terms`, `for` or `relies_on`, or was made within or for an agreement of that act's branch), is **disputed**. Every answer about it names the disowned act, the rotation, and the act that rests on it, with its signer. What rests on a disputed act is disputed with it. An obligation whose payment landed on a pointer its payee disowned is disputed: neither met nor not met. Where no other party's act rests on it, it is Identity's answer alone: not valid. The core settles nothing of a dispute: a contest (task 23) may follow, and how it is settled is the cMIP's the Terms plugged in.

The one sentence of included commentary under his warning, judged to pass his test ("only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it"): "An act disowned by its maker and relied on by another party is disputed (5.12.10): the core settles nothing of it; humans settle it, through the cMIP the Terms plugged in, and a contest (task 23) may follow." Without it a reader of Identity's rule 34 and the frame's "Disputed" could build a settlement into the core.

**Its three places.**

- **5.12.6, "what others relied on stands"**: written, unchanged. 5.12.6 protects an act built on a tip that a resolve set aside; a disowned act is no tip of a fork, so the two rules never meet on one act; 5.12.10 borrows 5.12.6's reading of "rests on" and nothing else. No decision was needed.
- **5.2.5, words whose Text act is disowned**: written. The Terms stand; whether they are invalid under 5.2.2 is unchecked, with that reason; whether they are disputed is 5.12.10's. No decision was needed: draft 26's 5.2.5 already said the Terms stand.
- **5.5.3, not dissolved while an open obligation is not met**: written, marked to check: "An obligation that is disputed (5.12.10) is neither met nor not met: while one is open, the agreement is **not dissolved**, with the reason 'an open obligation is disputed'". This is the one place the rule's own words did not reach: "neither met nor not met" does not say whether a disputed obligation blocks dissolution. The part writes the least that keeps 5.5.3's own rule ("If open obligations are not met, the agreement cannot be dissolved") from letting a disputed one through, since the other reading (a disputed obligation lets the agreement dissolve) would decide more. Listed as question 1.

**Walked** (the case no scenario of draft 26's companion carried, written for the stranger's third question): Ana and Ben sign Terms T1; Ben makes a Statement S within T1; Ana's later Statement names S in `relies_on`; Ben then rotates, and his rotation leaves S out. Identity: S is not valid (rule 34), every answer naming the rule and the rotation. Agreements: S is disputed (5.12.10), naming S, the rotation, and Ana's Statement with Ana as its signer; Ana's Statement is disputed with it; the core settles nothing; a contest by Ana or Ben (5.14.1) may follow; what settles it is the cMIP T1 plugged in. Had no act of Ana's rested on S, S would be not valid and nothing more.

## What was removed

For the MOR lead's list; each with his line (the companion, 9.4).

| What | His line | Where it stands now |
| --- | --- | --- |
| "time", sixteen places, with their explaining | "Time is the cMIPs' business" | the companion, 9.9; 5.8.5's three |
| §0's introduction beyond his two quotations; §1's five verbs (State, Sign, Deliver, Order, Control); the reasons, examples and pass citations under each rule; §3.4 whole; §3.6's explanations; §4.1's prose; §4.4's reasoning; §7's explanations | "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it"; "It’s not a tutorial on how to use Mor." | the companion, 9.1; draft 26 stays the record |
| "hand their voice", "agent", "judges" | "please, use my language" | "delegate", "delegating", "checks" |
| the K-letters | the frame's one numbering | the companion, 9.3 |
| "witness act", "kept because another relied on them (rule 34)", succession, "Development, task 11" for anchoring (§2) | the document as it stands | the part's §1 |
| `acks`, `objects` on an Agreements act | encoding 3, E3 | §3 |
| "It is not Identity's 'disputed'" (§3.6) | "Disowning stays in Identity; relying moves to Agreements" | the frame's §5; 5.12.10 |
| draft 26's reader rule G8.2 (a time inside an act is its signer's claim) | "Time is the cMIPs' business" | gone altogether: nothing inside an act is read as a time (the companion, 9.3); G8.4's filling half stands in task 22's trust column and 5.10.7, its legs half left with K6 |

## What was taken out, and where

The companion, 9.1 and 9.2: every rule of draft 26 by number, written, moved or listed; what the bare minimum took out and where it went. Nothing of draft 26's rules was taken out: every rule stands under its number, trimmed. What went was explanation; its only home is draft 26 itself and the companion.

## No time

The sixteen places, each by draft 26's line and what it became, are the companion's table 9.9. In short: the heading "Order and time" and §3.6's "what time it was" are gone; "a condition in time" (case 8, 5.8.6, twice) is "a condition that leans on an anchoring the Terms do not state"; "or a time, as anchored" (5.5.2(c), task 21's row) is "or what it read from the anchoring the Terms name, as anchored"; "A time has no other ground" is "It has no other ground"; "place against the time" (5.6.4, 5.8.5 twice, 5.13.3) is "place against the anchoring"; "answers in time" and "every answer that turns on a time" (5.8.5) are "answers that turn on an anchoring"; "not shown as before or after a time" is "not shown as placed against it"; "never by the receipt's own time" (5.9.1) is "through nothing the receipt itself carries"; "places an act in time" (5.13.3) is "places an act against what its Module reads". The lead's three stand as 5.8.5's three heads: one anchoring for every reader; acts count once anchored; no other anchoring. Draft 26's fourth, "provisional until anchored", is kept, since the codemeister's answer 4 and his "So an agreement that states a clock is provisional until anchored" (28 November) rest on it. G8.2 leaves altogether.

## The waiting lines

Seventeen, each confirmed in place with the rule it now points to; none corrected; nothing else of theirs touched (the companion, 9.10). The frame: 4 (§4 `for`'s "to check: the MOR lead's reading" → 5.6.3; §5's three "Agreements' part says when" → 5.5.3, 5.12.10 (to check), 5.8.1 / 5.8.5 / 5.12.6). Text: 1 (rule 6's "to check" → §2, the Statements). Envelopes: 4 (§2 and rule 26, the keeper → 5.8.1; the commentary on the thief's window → 5.12.10, to check; task 11's Terms by `anchoring` → 5.8.5). Money: 8 (M3's "the lead's, to check" → §3; rules 4, 7, 14 → 5.6.1(b); rule 4's second paragraph → 5.6.1(b) and §3, `powers`; rule 5's last sentence → 5.5.3 and 5.12.10; rule 8 → task 18; rule 13 → 5.13.2). Left and listed, 3: the frame's §9 "The keys of `for` and `text`", Envelopes' §3 inside key 11 and §6: the collision.

## Draft 26's answer words

Each given in the frame's closed list, none stopped (the companion, 9.5): "left unread" → "not read… a verifier names each entry it did not read" (a note on an entry, not an answer about an act; to check); "unchecked as to its words" → "unchecked" with its object; "not shown at the where", "not shown after", "not shown as complete" → the frame's not shown with its reason; "shown as cancelled" → "shown with the counter signature that cancels it"; "complete" → defined once in 5.4.1 as a state of Terms; "provisional" → Identity's bold word, used in the same sense; "stopped" → a head, read as "neither tip counts"; encoding 3's "rejected", "pass", "unknown", "cannot open", "not this encoding" → "not an Agreements act", "shown", "unchecked", "held and cannot be opened", "no act of this part". "Disputed" is the one answer word Agreements' part alone gives its when.

## The formats

Encoding 3's tables and CDDL for Terms (type 0) and the Statement (type 1) are brought in as they are: twelve CDDL blocks, 45 lines once comments are stripped, each equal, byte for byte, to a line of encoding 3; every key number is encoding 3's; checked by script (`check.py` in the session's scratch, its result below). Labels changed in comments only: K-letters to task numbers, pass marks dropped, header-line marks added. No byte moved. The retired keys (Terms 0, 1, 10, 14 to 18; Statement 0, 5, 7; role 0, 1; power sort 4; `for`'s form `[0, signer]`) are listed as never given again.

**The collision on `for`**, set out whole in the companion (9.7), not resolved. Encoding 3: a Statement's `for` at payload key 4, `who = [2, root: hash]` (E11); Terms carry no `for`. Against it, every place listed: the frame, §4 (`for` on any act but Identity's, so on Terms too) and §9 (the key, "the encoding's"); Envelopes, §3 (inside CDDL, `? 11 => hash ; for`, "its key is the scribe's number, to check") and §6 ("inside key 11… the scribe's numbers, to check"); Money, §3 ("`for`… at inside key 11 (Envelopes, §3)"). The part is written with encoding 3's bytes and says so in §3 and §6. What a resolution decides: whether a Statement's `for` is the common field written once (and at which key), or a field of its own beside it; and whether Terms may carry the common `for`. For the codemeister and the MOR lead, with the vectors in hand.

## The header's eight lines

A1 `parties`, A2 `for`, A3 `ending`, A4 `anchoring`, A5 `envelope`, A6 `amount`, A7 `keepers`, A8 `role`: written into §3, "The header lines", from header 2 at e60cc942, with the route to a text, line C5's fields (Terms: `relies_on`, `closing_pointer`, `envelope_at`; Statement: `terms`, `relies_on`, `settlement`, `resolves`, `continues`; `previous` never), matching (A8 against the A1 entry at its position, only where a `spot`) and "No line". A2's row carries the verifier's answer beside the line (valid naming the cMIP; not valid naming the Terms with the reason "these Terms give no power for an act of this type"), as the lead asked for the header's next pass. A2 is Agreements', Money's and the frame's common field: written in the part and listed for the frame's common lines, as M2 asked. The ten "must add" rows for Agreements (amount, key 22; the keepers' socket, key 20; `for` alone; the pair; the stated where for another layer's act; not valid naming the Terms; `closing_pointer`, key 21; the receiver leaves Terms; the routes; `role`, key 12): each done.

## Citations to change

The companion, 9.11: header 2 (A1 to A8, its routes and chain fields → the part's §3; A2's "Money's own field until the MICS…" → the frame's §4); the vectors' notes on claude/verifier-3 and encoding 3's own (draft 26's rule numbers stand; K-letters map by 9.3; `SPEC_DRAFT_26` is not reused; the keeper identifier's stand-in → §6; E25's Text table → Text's part; "Development, task 11" → Envelopes, task 11); the Dubs' rows (K-letters; "clock" → the anchoring the Terms name); the freeze test suite's stand-in names (cMIPs', for the Dubsar Suite, by task number).

## Open

Listed in one place, the part's §6: the specification an act of Agreements names (this part's fingerprint or the document's: the frame's §9); `for`, one field or two, and its key; how Terms name their anchoring (what key 9's 32 bytes identify, against Envelopes' "a Module and its parameters"); how an act is anchored; how a cMIP declares what it needs, and how it names a part (Development's); a keeper's identifier (the operator's identity cannot tell two relays of one operator apart); the pair's `spec` as a stand-in until Development names specifications by Text act id. Nothing invented.

## Flaws found

Each with the line it fails on; none resolved here.

1. **`for` twice** (the frame, §4; Envelopes, §3 inside key 11; encoding 3, E11 at payload key 4; Terms with none): one field at two keys, and Terms, which the frame lets carry `for`, have no place for it in encoding 3. The collision, above.
2. **A keeper's identifier** (Envelopes, rule 26: a relay is its operator's identity and has none of its own; encoding 3, E6 and the lead's answer 9: two relays of one operator are two keepers, and E18 rejects a duplicate entry of `keeper`): under rule 26 two relays of one operator are one identifier, so Terms cannot name both. Fails on Envelopes, rule 26, read with E18.
3. **How Terms name their anchoring** (Envelopes, §5: "an anchoring is named by its Module and that Module's parameters"; Terms key 9: 32 bytes): a Module with parameters does not fit 32 bytes unless the 32 bytes are a fingerprint of something that names them. Draft 26's §7 left it open; the part lists it (§6).
4. **"Statement" against "statement"** (the frame, §7, bolds the lowercase header word; the part bolds the act): the same word, two things. T1's item 3, still open; the part says in §2 that they are two words.
5. **The ending condition's default and a party named as an agreement** (5.5.2(e): "A party named as an agreement is among them whether or not it has ever signed"; 5.4.1's default: "a party named as an agreement is not counted"): the two defaults treat the same party oppositely, as draft 26 does. Not a change of this session; listed.
6. **Where `for` is written on an act of another layer** (Money, §3: inside key 11; the part reads such an act "for its `for` only"): until the collision is settled, a verifier of this part does not know at which key to read a Money act's `for`.

## For the codemeister

- The collision on `for` (flaw 1), with the vectors in hand: Statement payload key 4 against inside key 11; whether Terms carry `for`.
- `SPEC_DRAFT_26` in the vectors: the part is written under `AGREEMENTS`, which it does not fix (§6); the vectors' notes cite draft 26's rule numbers, all kept, and K-letters, which the companion's 9.3 maps.
- The byte check (`check.py`) can be re-run against any later encoding: it strips comments from the CDDL and compares lines.
- The keeper's identifier (flaw 2) and the anchoring's 32 bytes (flaw 3) decide two of the Terms fields' meanings; the encoding wrote both as `hash` with a stand-in label.
- Encoding 3's checker steps (its section 9) and E23 to E28 are not formats and are not in the part; the part cites E-rules for forms only.

## For the header

- A2 (`for`) is written in the part as Agreements' line and listed for the frame's common lines: it is Money's and the frame's too (the frame's §7 has C1 to C5 only).
- A3's row says a client MAY label `empty` with the default, marked "by default", and MAY show dissolved, not dissolved, met, not met beside the line as the verifier's answers, never written in a header: the lead's "the header's dissolved shown before paying" (8.45's stated cost) sits there.
- The inheritance agreement pointed at from Identity's declarations slot: nothing in the part stands against it. It would be an agreement whose Terms name an anchoring (the end of an identity being an act of Identity, read through Identity's §4.7), with a kind a cMIP defines (task 23); the slot's kind is Identity's and the cMIP's. No line written (his line 8).

## For Development's part

- How a cMIP declares what it needs (5.8.4) and how it names a part (task 18): cited as Development's, open.
- The specification an act names: the part writes `AGREEMENTS` and leaves whether it is the part's fingerprint or the document's to the frame's §9.
- The pair's `spec` (E28): a spec hash as a stand-in until specifications are Text acts named by id; 5.2.6 then finds no held act and every pair gets the "not held" note.
- Development is cited by its draft 12 in the part's head until its part is written; two citations ("Development, rule 26" for `Spec::mir_file_hash`; "Development's" for naming a part) wait on it.

## For the Dubsar Suite

- Every scenario of draft 26's companion, forty-eight, walked on the part (the companion, 9.8): none needs a rule the part lacks; the stand-in names (`words of sale`, `open obligation check`, `ending by two of three signatures`, `fork resolver`, `two of three keepers`, `ordered keeper record`) are cMIPs', each for the socket 9.3 numbers.
- A "clock" in a Dub's row reads "the anchoring the Terms name"; "per clock", "as anchored".
- DubLaw A1 to A5 and DubPay A1 to A6 cite draft 26's numbers, all kept; their K-letters map by 9.3.
- A cMIP that reads a duration or a date reads it from its anchoring Module and says so: the core states nothing of what a moment is (5.8.5; task 21's row).
- The contest (5.14.1) and the kind a cMIP defines (task 23) are where a dispute (5.12.10) is settled: the rule book for settling is a cMIP's.

## What needs a choice

One batch, numbered, each with a lean and its principle line (`docs/lead/principles.md`); those only he can answer set apart, with no lean.

For the MOR lead:

1. **5.5.3 and a disputed obligation.** The part writes: while a disputed obligation is open, the agreement is not dissolved, with the reason "an open obligation is disputed" (to check). Lean: keep it; principle: the core answers from acts alone, and a dissolution over an unsettled dispute would be the core settling it.
2. **"Rests on" as the test of who relied.** 5.12.10 uses 5.12.6's reading (a naming in `terms`, `for` or `relies_on`, or an act made within or for an agreement of the act's branch) for his "interacted with the act in a “meaningful way". Lean: it is the one computable form of interaction the core has; principle: MOR stops at what it can compute.
3. **Both answers, or one.** Where an act is disputed, does Identity's "not valid" stand beside Agreements' "disputed" (each layer answers its own, the frame's §3), or does disputed replace it? The part writes both, the frame's way. Lean: both; principle: the frame's reader rule, each layer's answer marked as its layer's.
4. **"Left unread"** (5.2.3): written as a note, "a verifier names each entry it did not read", not as an answer word. Lean: keep; principle: the closed list of answers.
5. **5.1.2's fallback answer**, the codemeister's 3: "not shown as having signed, as shown" until every signer's act is held. Lean: keep; principle: an absence is as shown.
6. **Whether "disputed" joins "what no cMIP may break"** (§5's list beneath every cMIP). The part does not add it. Lean: do not, until he has read the rule; principle: decide nothing in his place.
7. **Which cMIP settles a dispute.** 5.12.10 says "the cMIP's the Terms plugged in"; the stranger could not tell which socket. Lean: a kind a cMIP defines (task 23), the contest's own; principle: the lead's proposal is written as proposed, so the part names no socket.
8. **The ending condition's two defaults** (flaw 5): 5.4.1's default does not count a party named as an agreement; 5.5.2(e)'s counts it. Draft 26's, unchanged. Lean: leave for the Dubsar Suite's friction; principle: what draft 26 decides does not change in a trim.
9. **A2 as a common line of the frame's §7.** Lean: yes, at the frame's next pass; principle: the field is the frame's.
10. **The keeper's identifier** (flaw 2) and **the anchoring's 32 bytes** (flaw 3): Envelopes' and Identity's, with the codemeister. Lean: a relay gets an identifier of its own only if his "a relay is named by its operator's identity" allows; no lean on the bytes.

Only he can answer, set apart, no lean:

- **The new rule itself**, 5.12.10, quoted above: whether it is what he meant by "if relied on it makes sense to consider it disputed", "the dispute is the agreement and all that follows", and "Humans have to settle it, and contest could follow if not settled right."
- **Whether an agreement may hold a filling** (a spot filled by a mandate): draft 26's §3.2 says a spot is filled when its cMIP says "that a signer is linked to it"; the lead's line of 2 December ("A holder who wants an agent fills the spot as a mandate, where the spot's cMIP admits an agreement") is not written. The part keeps draft 26's words (a signer).
- **The collision on `for`**: whether a Statement's `for` is the one common field, and whether Terms may be made for an agreement.

## The check

By script (`check.py`, the session's scratch), each line passing or its failure explained in one line:

| Check | Result |
| --- | --- |
| Every rule of draft 26 written or listed, by number (48) | pass |
| "time", "clock", "moment", "MICS", "agent", "judges", "hand their voice" in the part | 0, 0, 0, 0, 0, 0, 0: pass |
| "under" in the part | 35 lines, every one the frame's wording ("checked under", "invalid under 5.n", "obligation under", "counts under", "under a socket", "under the rules of") or encoding 3's comment ("never given again under SPEC_DRAFT_26"); none the retired field; listed |
| No K-letter in the part | pass |
| "disputed" only in Agreements' part and the frame's §5 | one other place, Money's rule 5 (M2's, confirmed with its citation): listed |
| No bold term defined twice within the part | pass, after two rule heads were renamed (5.4.5, 5.9.1) |
| No bold term of the frame or four parts defined again | pass; the frame's lowercase "statement" (a header line) against the part's "Statement" (an act) is T1's item 3, listed (flaw 4) |
| Every bold answer word of the part in the frame's §5 (12 used) | pass |
| Every quotation of him in the part word for word in the ledger (9; reason strings excluded) | pass |
| Every CDDL line of the part, comments stripped, equal to a line of encoding 3 (45 lines); every key number encoding 3's | pass |
| Nothing forbidden (keys, signing words, addresses, ports, access details, personal names; no 32+ hex string; no line ends in a space) | pass |
| Only docs/mir/ touched since 725019cb; MIR.md changed before the part only at the waiting lines (hunks at 45, 60, 902, 958, 1235, 1253, 1259, 1416, 1441, 1443, 1457, 1463, 1465, 1494, 1500, and the append at 1549) | pass |

**Standing check.** Every bold term and answer word against "please, use my language" and "core speaks core": the human words used as core terms are "party", "author", "spot", "filling", "power", "line", "tip", "branch", "keeper", "obligation", "contest", "resolve", "disputed", each his from the ledger or draft 26's; none new in this session but "disputed", which is his. The part's own bold terms, each defined once, are listed in the companion, 9.5.

**The stranger** (a fresh Opus 5.5, given the MIR so far and then the part alone; neither draft 26, nor encoding 3, nor the ledger, nor the prompt), its six answers:

1. *What Agreements is*: two acts, Terms and the Statement; a verifier decides in whose name each act counts, within which Terms, and what is shown, not shown or a fork; seven tasks; decides nothing of what anyone must agree; beneath every cMIP, what no cMIP may break. Never bare: a language for deciding how to agree, every rule in a cMIP. It reported one tension: the warning is commentary, and the defaults let a verifier answer bare Terms, so "never bare" is advice no rule enforces. (True by design; his warning is a warning.)
2. *Terms, an assent, an obligation met by a receipt*: each layer's answer given rightly (Identity the binding and the rotation; Text the canonical text and the words; Envelopes the shape; Money the receipt's validity and settled, met being Agreements'; Agreements valid or invalid, complete, dissolved, counts in a name, met by task 18).
3. *The disowned act relied on*: disputed, naming the three things; what rests on it disputed; the paid pointer neither met nor not met; the core settles nothing, humans through the cMIP and the contest. It could not tell which socket's cMIP (question 7) nor whether Identity's not valid stands beside disputed (question 3).
4. *An ending condition with no clock*: the cMIP's ground is an act or what it read from the named anchoring; a condition leaning on an unnamed anchoring is invalid; with no anchoring, knots alone order; the default is every known party. Right.
5. *A mandate*: the five steps as 5.1.2 and 5.6.1(b) give them; it could not tell which cMIP the frame's "built by its cMIP" means, and whether Terms may carry `for` (the collision).
6. *Five sentences understood least*: 5.6.1(b)'s "counts in a name" against "acts in it"; 5.12.10's "the cMIP's the Terms plugged in"; 5.5.3's "the later of" two acts that do not name each other; 5.5.5's knots-order sentence; 5.1.2's stacked qualifiers.

Fixed, needing no choice: 5.1.2's "an absence" dropped from the stacked qualifiers. Listed: the rest (questions 3 and 7; the frame's "its cMIP"; 5.5.3's "later" and 5.5.5's knots sentence are draft 26's words, unchanged in a trim, carried for the Dubsar Suite's friction).

## The counts

| | Draft 26 (3d887056) | The part |
| --- | --- | --- |
| Lines | 311 | 383 |
| Words | 14,930 | 16,252 |
| Rules | 48 | 49 (48 of draft 26's, trimmed; 5.12.10 new) |
| Tasks | 7 (K1 to K5, K7, K9) | 7 (18 to 24) |
| Bold terms | | 268 bold runs, of which 37 defined terms, the rest answer marks and rule heads |
| Open parameters | 8 | 7 |

The part is longer than the draft in words because encoding 3's tables and CDDL (§3, 4,949 words), the header's eight lines and the four owed answers now stand inside it where draft 26 pointed outward; §4, the rules, is 7,572 words against draft 26's §5 and its reasons. The MIR whole: 1,933 lines, 51,915 words.

## The hashes

The MIR at the end of this session (036a0426, then this report, which does not change `MIR.md`):

- tagged, by `Spec::mir_file_hash` (a scratch crate on `core`, `cargo build --release`, then `mirhash docs/mir/MIR.md`; the recipe verified on 725019cb's file, which gives `19ec5df666dcf534318c394aa9ab96165c537615ac9a1d81e76992a511b0006d` as M2 reported): `1125ec169f323d926c76ae078373cf4f1ed8ef23693a63e0c3b821f1f2ada9f8`
- plain, by `sha256sum docs/mir/MIR.md`: `5180e405758834b8f8e91aca1d101c8f0d5a1f6440a090b2429a370b6f9fd956`
