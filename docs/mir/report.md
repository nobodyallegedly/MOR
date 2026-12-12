# The MIR: report of the second closing pass, session C2

*The scribe's, 12 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from 3d195b40 (C1's last commit; C1's report is in this file's history there). Commits: d3e12ef6 (stage 1, his two), f67fe05e (stage 2, the six), 7ecfc591 (stage 3, C1's ten), 47f9525a (stage 4, the wording), 435aca93 and b60c509e (stage 5, the three clauses), and the commit that carries this report (stage 6, the check). Only `docs/mir/` was touched, and in it only `MIR.md` and this file.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

His two warnings, quoted, kept where they stand, at the head of Agreements' part and in the frame's §8: "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

His words for this pass, quoted from the ledger at 91224ca9: "Bake is good yes"; "4. I don’t like judge, let’s keep that for humans." and "4. Checks is fine"; "Not for MOR to specify. All that is needed is an agreement as a party. Then cMIPs do the rest"; "Agreement is not to be used bare."; "Envelopes is the layer, keeps layers to one word. The envelope is the term that describes the actual bytes packet."; "Trying to make MOR1 perfect will slow MOR down."; "MOR stops at what it can compute."; "It’s not a tutorial on how to use Mor. It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it". The answers placed are the MOR lead's (`docs/lead/notes/2026-12-12-answers-closing-pass.md` and the last section of `docs/lead/notes/2026-12-12-ground-for-the-closing-pass.md`, on main), each the lead's, to check.

## In plain words

The document was read once more and the answers given since C1 were put where they belong. The field that holds a bake is now called `bake`, as he said. "Judge" is no longer said of software, a layer or a rule: they check, read, answer or apply. The six small things the codemeister's stranger found, the ten choices C1 left (answered by the lead), the wording items from the stranger's fourteen and the three clauses the vectors asked for are placed. No byte of any format moved, no rule was added beyond the three clauses, and no rule was removed; one sentence that the lead said goes (the commitment sentence) is gone. Two places where an answer met another rule are stopped and named below (a media type's kind; the header's D group), and five findings that would move bytes are kept untouched as a list for the adversarial review.

## His two, placed

**The field that names a bake is `bake`** ("Bake is good yes"). `envelope` as a field name and `envelope_at`: 13 occurrences on 9 lines → 0; `bake` 0 → 7, `bake_at` 0 → 6. Every place (line numbers of the file before): Agreements, §3, the Terms table's two rows (1705, 1706); the CDDL comments of keys 11 and 12 (1722, 1723, where "the envelope's chain" also became "the bake's chain"); Presence (1739); the table of forms at fault (1785); the header's line A5 (1810); Line C5 (1817); 5.13.1 (1914). The keys (11, 12) are unchanged: no byte moves. Kept, as the layer's name and as the packet, his own sense: "the envelope" at lines 33 (his quotation), 264 ("an act's payload in the envelope"), 312 (Identity's heading "The envelope") and 856 (Text: "the envelope are written once"); "Envelopes" as the layer everywhere.

**"Judge" is for humans** ("I don’t like judge, let’s keep that for humans."; "4. Checks is fine"). 39 uses on 33 lines, every one of a verifier, a layer, a rule or a rotation, none of a person: all changed, none kept. In `MIR.md` now: 0. Each, by line of the file before:

- 35, 176: an act of Identity "is checked in Identity alone".
- 37: a layer "checks an act by its own rules".
- 565: "is answered as rule 34 answers an act outside a rotation's kept ancestry".
- 566: "A rotation applies only to acts signed with the key it replaces."
- 587: "the rotation is read first".
- 621 (twice), 763, 794: home receipts and rotations "checked under" an audit requirement.
- 622: "the operator's later rotations apply to it as rule 34 applies them to any act of the operator's".
- 672: "are checked against the chain the rotation that counts leaves"; "which everyday check 2 answers as rule 34 does".
- 674, 687: the reason a chain stops, "evidence that cannot be checked" ("evidence the verifier cannot check"). The reason's name changes with the word; no rule reads the name, and no code or vector in the repository carries it (searched).
- 693: "Each rotation applies only to the acts signed with the key it replaces, except an escape endorsement naming that rotation, to which it never applies."
- 715: "What that rotation keeps is read as every rotation's is".
- 727, 780 (first): "it is then checked as everyday check 2 says"; "are checked as everyday check 2 says".
- 780 (second): "The rotation it endorses never applies to an escape endorsement (rules 33 to 35): the endorsement cannot lie…", the subject turned so that the verb fits, "it" written "the endorsement".
- 788: "the position is checked anew".
- 798: "the rest are checked as before".
- 833, 946, 1308, 1581, 1955, 2132: an act or a specification "is checked by this part's rules" (or "by its own rules").
- 852, 1980: "which Identity checks".
- 981: "the line a position or a running summary is checked against".
- 1202: "is read as one whose position or summary does not fit".
- 1210: "Every "before" in the core is read inside one named chain".
- 1236: "It cannot be checked without the media's key".
- 2064: "no verifier checks an act, or a declaration, against field 3 or field 15".

No sentence's sense was changed by the verb; where the verb took another construction ("applies to", 566, 693, 780) the sentence still says only what rules 33 to 35 do.

## The six that missed C1

1. **"No parameters"**: Agreements, §3, the socket's bullet: "a cMIP that takes no parameters is given `null` (E7)". No byte moves; the vectors already write it.
2. **Terms carrying `for` with no `completion`**: 5.4.1 stands as A3 wrote it. §3's row ("empty means, for Terms that carry no `for`, the default of 5.4.1"), its CDDL comment and task 19's row ("Empty: for Terms that carry no `for`, the default of 5.4.1") corrected. No case written beyond that.
3. **`relies_on`**: the Terms row: "the words and the body's cMIP, which `body` names, are not other pieces".
4. **E24's two "11"**: "the payload's keys 1, 2, 3, 9, 10, 11 (`continues`) and 12 … the same `for`, at the inside's key 11, not the payload's".
5. **Section numbers inside Agreements**: "§4.1's table below" now names the table where it is ("the table of this section, "Not an Agreements act, invalid, or not read", below"); the head says that 5.n.m and 5.n stand under §4 with draft 26's numbers and that "§5 is the tasks, never a rule"; §4's opening says "Rules keep draft 26's numbers, 5.n.m, under this §4"; each of the part's own three "§5" reads `§5, "The tasks handed to cMIPs"`; the head's list of numbers not given writes "5.11" for draft 26's group, not "§5.11". Rule numbers unchanged.
6. **Key 11's three marks**: confirmed gone; C1 cleared them (pull request 597 at 042c8f85), and no mark on key 11 remains.

## C1's ten, placed

1. **A bake's field 0**: Envelopes' §2 ("Media type: the cMIP a bake names in its field 0, which answers task 5…; the code that plays them is a Module under it"), the bake's CDDL comment, Development's kind 3 ("A media type is the cMIP a bake names in its field 0 …; the code that plays its bytes is a Module under it"), and Development's D-line sentence, which no longer calls a media type a Module. **Stopped at one sentence**: kind 3 carries no field 2, and by rule 8 a cMIP counts only for the tasks its field 2 declares; saying that a kind-3 media type fills task 5 would decide what rule 8 answers of every bake. Not written; Development's §6 bullet now names it, marked "to check: the MOR lead's to say" (a flaw, below).
2. **The anchoring**: the frame's §6, "An **anchoring** is named by its Module and that Module's parameters; the anchoring cMIP, which answers task 11, is the one that Module works under (Development, rule 9)"; with the task definition (item 8), "a field that names … a Module … is not a socket" and the anchoring sentence now agree. Envelopes' §5 and task 11's row say how the task is asked; Agreements' E6 ("it names the anchoring, by its Module and that Module's parameters") and §6.
3. **The commitment sentence** (Envelopes, §5) is gone, with its mark and with the commitment in task 11's row (Accepts, Produces). The other way is not written as a rule.
4. **The unit**: named by its specification's act id, in Money's §2, its CDDL, its reading line, M4 and §6 (mark cleared), Agreements' E5, its CDDL and A6, and Development's "A unit"; Development's §6 bullet on it removed (answered). As text only: the bytes of `amount` are listed for the codemeister and for Money's encoding.
5. **How Agreements names a specification**: E5 (an act id, or a chapter's name, the stand-ins the codemeister's), E14's sort (a cMIP's act id), 5.2.6 ("A specification, named as Development names it": invalid where the act it names is held, opens and is no specification, Development, §2), case 2 ("held and no specification"); the pair's sentence says the stand-ins move "at the one re-signing".
6. **The bare bake**: Envelopes, rule 23, "it lands where Money's routing gives the uploader's payments to land (Money, rule 3), unsplit"; Money, rule 2 said the same way.
7. **An end naming another value**: confirmed, as written in Identity, §4.7 ("An end of any other value is **invalid**"; the rotation "counts by its own checks"). Nothing changed.
8. **The task definition**: the frame's §6 now reads "**Task**: a question the core hands to a cMIP. Most are asked through a **socket**: a field of an act that names the cMIP that answers it. … Where a task is asked another way (tasks 1, 3, 6 and 11), its row says how." The cMIP line ("fills a task"), the paragraph after the table, Identity's §5 and its three rows, Envelopes' §5 and its two rows, Money's task 6 row, and Development's §5 ("so neither is a socket") follow. Task 11 is in the list beside the lead's 1, 3 and 6, by item 2: an anchoring is named by its Module, not by a field naming the cMIP (a question, below).
9. As "His two", above.
10. **Money's "three statements"**: "three payment acts" (three places; 3 → 0).

## From the fourteen

Placed:

- "a transfer" in the row of the field now `bake_at`: gone (Agreements: 1 → 0).
- Envelopes, rule 20: "An act that names a bake, or any other act, in `refs` is never a bake of its own: it pays nobody by itself." (was "A repost is a reference to a bake or a post"). Development, a relay program: "where an act that names, in `refs`, an act it holds is delivered" (was "a reply"). No "reply", "post" or "repost" remains used as if defined.
- Envelopes, §4.7: "an identity is shared with a pointer to its home, in Identity's where-it-lives form, whose hints decide nothing (Identity, §3, "Where an identity lives")" (was "in a form that is a cMIP's"): one cites the other (a question, below).
- Task 1's row says how it is asked (stage 3, item 8).
- The frame's §2: "the genesis, which has no chain act before it, is signed by the signing key it declares (Identity, rule 1)".
- The "§5" in Agreements: stage 2, item 5.

**Listed and not touched**, for the adversarial review, each of which would move bytes or remove a field ("Trying to make MOR1 perfect will slow MOR down."): a home's log beside the operator's sequence; `objects` chains no part defines; 5.7.1's `previous` beside `prev`; the invoice's `to` beside the outside's key 6; the refund route beside the payer's own pointer.

## The three clauses

The lead's reading of the vectors' questions (pull request 604), to check. As written:

- **"Disputed" carries "as shown"** (5.12.10): "…is **disputed**, **as shown**: the answer rests on the acts held, the rotation and the act relied on." Agreements' §2 now lists 5.12.10 among the rules that give qualifiers. The codemeister's lean in pull request 604 was the opposite (none); the lead's is placed.
- **Disowned words** (5.2.5): "words whose signer's rotation left them out or disowned them, on which another party's assent rests (it names the Terms in `terms`, and the Terms name the words in `body`), are **disputed**, both sides named, by 5.12.10's own terms." Until this pass they answered unchecked only (the vectors wrote that).
- **A receipt rests on the pointer it paid** (5.12.10): "…in `terms`, `for` or `relies_on`, or, a receipt, in `paid` (Money, §3), …". Named where 5.12.10 reads 5.12.6's fields; 5.12.6's own sentence, which decides "relied on, set aside", is not widened (stopped there: widening it would change what that rule decides; a question, below).
- **Two qualifiers in one answer** (Agreements, §2): "Where one answer would carry two qualifiers, a second answer is given beside the first, each with its own."

**Listed, not written**: two contradicting answers from one anchoring, which wait for Envelopes' task 11.

## What was removed

| What | Where | His line |
|---|---|---|
| The commitment sentence, its mark, and the commitment in task 11's row | Envelopes, §5 | "It’s not a tutorial on how to use Mor. It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it" |
| "a transfer" | Agreements, `bake_at` | "please, use my language, it was precise for a reason, to avoid falling in traps..." |
| "A repost is a reference to a bake or a post"; "a reply" | Envelopes, rule 20; Development, a relay program | the same |
| "in a form that is a cMIP's" | Envelopes, §4.7 | the same |
| The §6 bullet "Which name an amount gives its unit" | Development, §6 | none of his: answered (the lead's item 4) |
| The unit's mark and the "two different acts" sentences | Money, §6; Development, "A unit" | the same |
| The §6 bullet on the three words for a bake's field 0, replaced by the kind-3 question | Development, §6 | the same (item 1) |
| "judge(d/s)", 39 uses | every chapter | "I don’t like judge, let’s keep that for humans." |
| "three statements" | Money | none of his: the lead's item 10 |

## For the codemeister

- The one re-signing: `amount`'s unit is now the unit's specification's act id (Money and Agreements); the vectors' unit stand-ins are Text act ids. E5's and 5.2.6's stand-ins (spec hashes of draft 12's form) move to act ids or chapter names.
- `null`: written now as E7 had it; the vectors already write it, nothing moves.
- `bake`, `bake_at`: names only; keys 11 and 12 unchanged.

## For Money's encoding

- The unit is named by its specification's act id: `amount`'s bytes follow at the encoding.
- "Three payment acts": the encoding's keys and types for them are still the encoding's (Money, §6).

## For the header's pass

- A5's name is now `bake`; the header's own text was not edited.
- D4 (C1: removed from the MIR, for the header's own text) and M1's refund line, as C1 listed them.
- The media type is now a cMIP: Development's D1 still lists "Envelopes, tasks 5 and 11" among sockets, and the sentence after D5 still shows a media type by V1 alone, with no D group. Task 11 is no socket now. Not touched: which lines a bake carries is the header's.

## For the adversarial review

The five listed and not touched, above, with his line: "Trying to make MOR1 perfect will slow MOR down."

## The marks remaining

By script: 18 hits on 17 lines; 4 are not marks (the head's description of the marks, line 3, twice; "waits on" as a verb, line 39; "to check" as a verb, lines 466 and 1966). The marks, 14 on 14 lines:

- Nobody, allegedly's to read (the lead's wording): the frame, §6 (80); Text, rule 6 (919); Envelopes, the anchoring Module (1283); Money, M1's comparison (1430), M4 (1433), the trust column (1545); Agreements, `for` is one field (1773), 5.6.4 (1871), 5.8.5 (1884), 5.12.10 (1908, his reading of the lead's wording).
- The codemeister's to confirm (the scribe's numbers): the bake's field 9 (1292); fields 14 to 16 and kinds 9 and 10 (2169); C5's word `implements` (2174).
- New, the MOR lead's to say: which tasks a media type of kind 3 declares (2173).

Cleared: the commitment sentence's (Envelopes) and the unit's (Money, §6).

## Flaws found

- **A media type's kind against rule 8.** A media type is now the cMIP of task 5, and Development's kind 3 carries no field 2, by which a cMIP declares its tasks; by rule 8 a cMIP counts only for the tasks it declares, so a bake naming a kind-3 media type would be invalid. Stopped; marked in Development's §6.
- **The header's D1 against the definition.** D1 lists task 11 as a socket, and the bake's field 0 now names a cMIP that D1 would give a D group beside V1. For the header's pass.

## What needs a choice

For the MOR lead, one batch, each with a lean and the principle line it rests on:

1. **A media type of kind 3 and rule 8.** Lean: a media type is a cMIP, kind 0, its field 2 holding 5; kind 3 is then not given again, at the encoding's pass. Principle: "Are you creating rules for exceptions that are covered by logic?"
2. **Task 11 beside tasks 1, 3 and 6.** Your item 8 lists 1, 3 and 6 as asked another way; item 2 names an anchoring by its Module, so task 11 is asked through the Module's field 5, as task 6 is. Placed with 11 in the list. Lean: keep. Principle: "It”s often my reply “use the core differently then."
3. **`paid` and 5.12.6.** Placed where 5.12.10 reads 5.12.6's fields; 5.12.6's own sentence ("relied on, set aside") not widened. Lean: leave 5.12.6 as it is. Principle: "Are you creating rules for exceptions that are covered by logic?"
4. **The where-it-lives form** (Envelopes, §4.7) now replaces "a form that is a cMIP's". Lean: keep. Principle: "It”s often my reply “use the core differently then."
5. **A chapter's name in a pair** (5.2.6): its clauses speak of an act named; a chapter's name names none, and nothing more is written. Lean: nothing more. Principle: "Agreed. Whatever the verifier can do alone is always best."
6. **The header's D1 and the bake** (for the header's pass). Lean: V1 alone for a bake's media type; D1's list loses task 11. Principle: "It’s “I need to know this to decide” so “what is needed in order to decide must have the human translation of the bytes”"

**His alone, set apart, no lean:** none new. The lead's wordings marked "Nobody, allegedly's to read" remain, as listed under "The marks remaining".

## The check

By script (in the scribe's scratch, not the repository), on `MIR.md` after the pass against the file at 3d195b40:

- `envelope` as a field name or in `envelope_at`: 13 → 0. "envelope" as a word: 13 → 4, each the layer's sense or the packet, listed above. Pass.
- "judge", "judged", "judges": 39 → 0; no use of a person existed. Pass.
- "three statements": 3 → 0. Pass. "a transfer" in Agreements: 1 → 0. Pass.
- `null` at the socket's format: 1 (the socket's bullet). Pass. (`null` in the whole file: 3 → 4; the other three are Identity's encoding.)
- References inside Agreements' part: every bare § names one of its sections 1 to 6; every 5.n.m and 5.n names a rule or group of §4, but the numbers the head lists as draft 26's, not given here (5.5.6, 5.6.2, 5.10.4, 5.10.5, 5.11, 5.12.8). Pass.
- Every "§5" inside Agreements: the part's own three read `§5, "The tasks handed to cMIPs"`, and the head's "§5 is the tasks, never a rule"; the rest are other chapters' ("the frame, §5", "Money, §5", "Envelopes, §5", "Development, §3 and §5"). Pass.
- Citations across chapters ("Chapter, rule n", "Chapter, §n", "Chapter, task n", "Agreements, 5.n.m"), by this session's script: 595 before, 611 after, all resolving to a rule, a rule named as not written, a numbered rule of Agreements, a section heading or a task row of the chapter named. Pass. (C1's script counted differently: 611 on the file before.)
- The forbidden words of C1: clock, time, MICS, MIP, collective, succession, xtype, void, "disputed by": 0 each. Pass.
- Every answer word is in the frame's §5: the words added ("disputed", "as shown") are the frame's. Pass.
- His quotations: 9 in `MIR.md`, each word for word in the ledger at 91224ca9, typos kept; none added. Pass.
- No word defined twice: "Task" and "socket" are defined once, in the frame's §6, as they were; "Media type" once, in Envelopes, §2. Pass.
- The seven chapters' cuts are canonical by `text::check`: all seven, and the whole text. Pass.
- Rules: every rule (Identity 49, Text 14, Envelopes 27, Money 17, Development 22), numbered rule of Agreements (49), numbered table row (tasks, types and kinds: 56 in all) and header line (25) present before is present after; none added. Pass.
- MUST 70 → 70, MUST NOT 37 → 37 (107 → 107, C1's count), SHOULD 22 → 22, MAY 63 → 63. The three clauses add none. Pass.
- Nothing forbidden: no key, signing word, address, onion address, port, access detail, personal name or nickname; the four dotted numbers are RFC 9162's section numbers; no line ends in a space. Pass.
- Only `docs/mir/` touched (`MIR.md` and this report). Pass.

## The counts

The whole MIR: 332,820 bytes, 2,178 lines, 60,113 words (`wc`) before; 334,576 bytes, 2,177 lines, 60,402 words after.

| Chapter | Bytes before | Bytes after |
|---|---|---|
| The frame | 32,749 | 33,421 |
| Identity | 75,096 | 75,408 |
| Text | 14,222 | 14,223 |
| Envelopes | 43,875 | 43,886 |
| Money | 36,054 | 35,954 |
| Agreements | 91,911 | 93,265 |
| Development | 38,900 | 38,406 |

## The hashes

Computed last, after every other edit of `MIR.md`, by a scratch crate calling `Spec::mir_file_hash`, which gives C1's `90db4218…958e` on the file at 3d195b40:

- Tagged, by `Spec::mir_file_hash`: `9ac530333c01ee76641c4928fe8e63d1c62833400ce0bc57462961e42062fd0e` (before: `90db421897a3bd6126f1458ab2cb061911d3c3cba81bd14e3a209937b806958e`).
- Plain sha256 of `docs/mir/MIR.md`: `bb1140be383e3c56ca54bc0e487c1318ff80049338c4ac7afd84df176e0d38f9` (before: `41fd061cdd5200e607b1c444044528208385f2c20078c356901e1992072e7d0d`).
