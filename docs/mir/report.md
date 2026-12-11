# The MIR, Identity's part: report of session I4

*The scribe's, 11 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from 4c10b7e3 (E1's last commit). E1's report is in this file's history at 4c10b7e3, I3's at 0503aab2, T1's at 2cf23c33, I2's at e92c7ab7, I1's at 1895b654. One small pass on Opus 5.5, Identity's fourth, writing his decision "The transfer is an end, one way; the pointer while alive is a link" (the ledger, 11 December, 19:37 to 19:42) and the MOR lead's reading of it (`docs/lead/notes/2026-12-11-answers-identity-and-client-audit.md`, "I3's four … and what Identity's fourth pass (I4) places", every line the lead's, to check, but where it quotes him). The frame, Text's and Envelopes' parts are not touched.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

His warning, quoted, as the frame carries it (this pass does not touch Agreements): "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

## In plain words

I3 wrote a **transfer**: a declaration that the identity continues on another protocol, which "ends nothing". He read it otherwise: "It”s really an end to the identity on MOR1. That’s all that MOR1 sees, plus a pointer to the other protocol." This pass writes that. An **end** (the lead's name, to check) is a declaration by the chain key, carried by a rotation, that the identity ends on MOR. It may name where the holder continues: a protocol other than MOR, and an identifier there; one naming MOR is **not valid**. It is one way: once its rotation counts, nothing the identity signs after it counts, and no later rotation revives it. "After" is read from what names what: a later rotation, and every act whose binding names the end's rotation or a later one. What the end's rotation keeps is judged as every rotation's is, by rules 33 and 34. An end gives no authority and moves nothing. The part says nothing of what could be passed, followed or inherited. Beside it, one *included commentary*: the pointer while the identity lives is a link, and passing anything between people is an agreement's business. The word "transfer" leaves the part, and so does "ends nothing". The last `acks` in the part goes. One place was stopped at: which of the seven reasons a chain stopped by an end states. The part is 642 lines and 13,212 words, against 635 and 12,941.

## What I4 changed

Sizes by `wc -l` and `wc -w`: `MIR.md` 1,272 lines, 28,859 words → 1,279, 29,130; Identity's part (from `## Identity` to `## Text`) 635, 12,941 → 642, 13,212; §4.7 14, 362 → 20, 544; the frame, Text's and Envelopes' parts unchanged; the companion 861, 32,792 → 885, 34,083.

| Item | Written, listed or stopped | Where |
| --- | --- | --- |
| I4 a, the end | written | §4.7, retitled "The end": "**The end.**", "**One way.**", "An end gives no authority, and moves nothing."; §2's **Transfer** → **End** (to check: the MOR lead's name); §2's "Not valid": "an act its signer signed after an end (§4.7)"; everyday check 2: one sentence; "Which rotation counts": step 6; §1: "and how it ends" |
| I4 a, "after" | written, with one place stopped | how "after" is shown, below; "What stops a chain" **stopped** (below) |
| I4 b, not inviting another use | written | the part says what an end is, its value, when it counts and what follows; nothing of what is passed, followed, confirmed or inherited; I3's confirmation by task 3 not carried |
| I4 c, the commentary | written, two clauses of four | §4.7, after the rule; below, "The commentary against his test" |
| I4 d, `acks` | written | §3, "The envelope": "nor are its `acks`, `refs`, …" → "nor are its `refs`, …". One `acks` was left in the part, not two: E1 had already dropped the other (E1's report, "What was kept", first bullet) |
| I4 e, homes, names, links, the pointer and the vault | listed | below, "What an end does …" |
| the head | written (mechanical) | "fourth draft", "I1 to I4", "(the companion, 5.11 and 5.12)" |

Written 6, listed 1, stopped 1.

**The end, as written** (§4.7):

> **The end.** An end is a declaration (rule 31) under this part, `IDENTITY`, of kind 0, carried by a rotation, so made by the chain key: this identity ends on MOR. Its value is `true`, or a `protocol-id` (§3) naming where the holder continues: a protocol other than MOR, and an identifier there. An end whose `protocol-id` names MOR (its protocol `mor`) is **not valid**, naming this section: the identity does not end by it. A genesis carrying an end is invalid.
>
> **One way.** An end counts once the rotation that carries it counts (rules 28 and 31). From then on, nothing the identity signs after it counts: a rotation at a later position of its chain, and every act whose binding names the rotation that carries the end or a later rotation, is **not valid**, every answer naming this section and the rotation that carries the end ("Which rotation counts", 6; everyday check 2). No later rotation revives it. What that rotation keeps is judged as every rotation's is: an act signed with the key it replaces is valid within its kept ancestry (rule 33), and not valid outside it or disowned (rule 34).
>
> An end gives no authority, and moves nothing.

**Stopped: "What stops a chain"** (§4.5). It lists seven reasons, a closed list, and two verifiers holding the same acts must state the same one. A chain stopped by an end fits none by name; as written it would state "**the end of what is held**" ("nothing that can count is held for the next position"), which is literally true and misleading, and shares the word "end". Adding an eighth reason changes what that rule decides beyond the note. Not written; question 1.

## What was removed

| What | His line | Count in the part, at 4c10b7e3 / now |
| --- | --- | --- |
| The transfer: §4.7's "**The transfer.**" ("this identity continues on that protocol, as that identifier there … a null value ends it … confirmed as that protocol's link cMIP says (task 3). It ends nothing …"), §2's **Transfer** | "It”s really an end to the identity on MOR1. That’s all that MOR1 sees, plus a pointer to the other protocol. That makes it two things. Could the second one (the pointer) be useful even while the MOR1 identity is stil “alive”?" and "So, adding the end turns it one way only" (the ledger, "The transfer is an end, one way; the pointer while alive is a link", 11 December) | "transfer" 4 / 0; "ends nothing" 1 / 0 |
| A transfer naming another MOR identity (allowed by its shape at I3) | "I don’t see a use for it and we should word the one we keep in a way that does not encourage trying to use it for something else." (the same entry) | now **not valid** |
| `acks` in "The envelope" | "Agreed. It”s the only layer that needs it." (the ledger, "Disowning stays in Identity; relying moves to Agreements", 11 December) | 1 / 0 |

For the lead's list of what left the core: the transfer's confirmation through task 3 leaves with it; the end asks no confirmation (the answers to I3, 2).

## The commentary against his test

His test: "no need to repeat what yeh specs say. It’s not a tutorial on how to use Mor. It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it" (the ledger, "Envelopes' three: …", 11 December, 21:25). The lead's four clauses (the answers to I3, 3), each read against it:

| Clause | Written? | Why |
| --- | --- | --- |
| The pointer while the identity is alive is a link | written: "An end is not the way to say where else the holder is while the identity lives: that is a link (rule 14)." | the end's value could mislead a builder into using an end, or a declaration like it, to say "I am also there"; the protocol already does it another way, the link |
| Passing anything between people on MOR is an agreement's business | written: "Nor is it a way to pass anything to another person, or out of an agreement: passing anything between people on MOR is an agreement's business" | a pointer "where the holder continues" could mislead a builder into building inheritance or a handover on it; the protocol has agreements (the inheritance cMIP) |
| An ended identity can sign nothing | not written | it repeats the rule ("nothing the identity signs after it counts") |
| So what it owes in agreements stays standing | written: "and what the identity owes in agreements stays standing after its end" | read as the other half of the second clause: an end could mislead a builder into using it as a way out of an agreement; the protocol's way is the agreement's own end |
| A person ends their identity last | not written | advice on how to use MOR: a tutorial line, by his test |

The stranger found the second clause close to "moves nothing" (its answer 3); it is kept because it names where passing belongs, which the rule does not.

## How "after" is shown, and what it does not reach

MOR has no clock: "after" is what names what (the frame, §2: an act that names another came after it). Two ways reach it:

1. **The key the end's rotation replaces.** The rotation names its kept tips; by rules 33 and 34 an act signed with the old key is valid within the kept ancestry and not valid outside it or disowned. Nothing made after the rotation can lie within its kept ancestry, every tip being named by hash.
2. **The chain after it.** A later rotation names the end's rotation, or one after it, as predecessor; an everyday act's `binding` names the end's rotation or a later one. Each is after the end, and is not valid, naming §4.7 ("Which rotation counts", 6; everyday check 2).

What it does not reach:

- **An old-key act outside the kept ancestry** names nothing that orders it against the end: whether it was made before or after cannot be told. It is not valid by rule 34, naming rule 34, not §4.7 (the stranger's first point). This is also why a signing key broken later forges nothing.
- **A line the verifier cannot rebuild** below a kept tip: unchecked, as §4.6 says.
- **A verifier that does not hold the end's rotation**: acts bound to it are unchecked; old-key acts in the kept ancestry are valid as shown (the frame, §5, rule 1).
- **An escape endorsement naming a homeless rotation that carries the end.** It names that rotation, so it is after the end by knot; it is bound to the act before, so the written rule does not catch it, and it must count for the end to count (§4.10). His "nothing signed by the identity after it counts" is written through the binding; question 3.
- **An end whose rotation stops counting.** "One way" holds from when the end counts. An end on a homeless rotation is undone with it by an objection (rule 49; "Re-homed without audit"), and an old-homes rotation at the same position beats it (rule 54): then no end ever counted, and nothing is revived (the stranger's third point). Reported, nothing written.
- **Acts of other identities** (home receipts, cosignatures, link confirmations, objections naming the ended identity): not signed by it; the end says nothing of them.
- **An end in a genesis.** The genesis is signed by the first signing key, not a chain key: written invalid, the least reading of "by the chain key"; question 4.

## What an end does to homes, names, links, the pointer and the vault

Reported, not written; each as the part's rules already decide it, or as a question.

- **Homes serving the ended chain.** Rule 19: a home MUST serve the full identity chain it holds; nothing ends that. A rotation after the end is not valid, not invalid, so rule 18 does not bar a home from storing it. Its home receipts for it are judged as any are; the rotation counts for nothing (step 6).
- **An ended identity that operates a home.** Its home receipts, log summaries and objections bound after the end are not valid: its homes no longer support any rotation of the identities they serve, and can no longer object. Its earlier receipts stay as home receipt check 5 says. The end is not a closure (rule 50): the home is not "gone" (homeless procedure, step 4) by the end alone, unless the same rotation declares closure (rule 51), or the auditors or the verifier's attempt show it gone. Question 5.
- **Names.** A name counts while its act is valid and no valid withdrawal names it ("Which value counts", 3); a withdrawal after the end is not valid. So an ended identity's last names keep counting, and resolve as the naming cMIP says (task 2). Question 6.
- **Routes.** The last valid routes act counts; none after the end does. The routes keep pointing where they pointed.
- **Links.** A link stands until a valid termination by either side (rule 15; "Which value counts", 4). The ended side's termination after the end is not valid; the other side may still end it. Question 6.
- **Money's pointer and vault** (Money draft 14, LATEST, rules 1 to 3). The flow pointer changes with the signing key, so a new one after the end is not valid: the last one stands. The vault changes only by rotation, and no rotation after the end counts: it stands as last declared. What a payment to an ended identity's pointer is, is Money's question (below).

## For him to read

The end's wording, as §4.7 now holds it (above, "The end, as written"), and its name: **end**, the lead's name for the declaration, to check, from his "It”s really an end to the identity on MOR1." His "MOR1" is written "MOR", the MIR naming no version of itself; a `protocol-id` naming MOR is one whose protocol is `mor`, as §3 writes it, so that MOR 2, or any other protocol, can be named. "Where the holder continues" is the lead's.

## Flaws found

None stopped the session but the one above; each listed, nothing else written.

1. **"What stops a chain"** has no reason for an end (stopped; question 1). The stranger found the same.
2. **"Not valid" of a declaration.** The frame's answers are said of acts; an end is an entry of a rotation. And an end naming MOR fails on its bytes alone, which §2's definitions would call invalid. Written as the lead wrote it, "**not valid**", the rotation itself judged by its checks; question 2.
3. **Values outside `true` and `protocol-id`** (`false`, any other) are not given an answer; the declaration's value is `any` in the format. A null removes the kind (rule 31). Question 7.
4. **The end's rotation still installs a signing key and commits a next chain key** (rotation check 4), both of no use after the end (the stranger's). Nothing written; the format is unchanged.
5. **The word "end"** is also in "the end of what is held" (§4.5); see flaw 1.
6. **The prompt's "two `acks` words"**: one remained in Identity's part; removed.

## For the codemeister

No byte changed: no code, vector or key was touched; the hashes below are of a document.

1. **The end's kind**: a declaration `[ IDENTITY, 0, true / protocol-id ]`, kind 0 under Identity's own specification (I3's number for the transfer, kept), carried by a rotation only; a genesis carrying it is invalid. A `protocol-id` whose protocol is `mor` makes the end not valid. `protocol-id` is unchanged in bytes (the link claim's field 0 and the end).
2. **One way**: a rotation at a later position is not valid ("Which rotation counts", 6); an everyday act whose binding names the end's rotation or a later one is not valid (everyday check 2), naming §4.7 and the end's rotation.
3. **`acks`**: Identity's part no longer names it (inside key 7, not written, never reused, as Envelopes' part says).

## For the header

Nothing changes: acts of Identity carry no header line (the frame, §7). An end, and every answer about it, is never a line.

## For Money's part

The flow pointer and the vault of an ended identity stand as last validly declared, and cannot change. Whether a payment made to that pointer after the end counts, and how a payer's client is to see the end, is Money's, beside its rule 5 ("A receipt to the entry the receiver's chain showed at payment counts.", as the ledger quotes it).

## For the Dubsar Suite

1. **The MOR2 case study**: leaving MOR 1 for MOR 2 is an end, one way, by the chain key, naming MOR 2 and an identifier there; the pointer while the identity lives is a link, task 3 being the other protocol's link cMIP. His: "It”s really an end to the identity on MOR1. That’s all that MOR1 sees, plus a pointer to the other protocol." What MOR 2 does with the pointer is the study's.
2. **The inheritance cMIP**: unchanged by I4; inheritance among people is an agreement under it, and nothing of Identity passes. An ended identity signs nothing, so what it owes in agreements stays standing; the lead's "a person ends their identity last" is for the Suite's documents, not the MIR.

## What needs a choice

For the MOR lead, one batch, each with the scribe's lean and the principle line it rests on.

1. **"What stops a chain" after an end** (stopped). Lean: an eighth reason, "an end", stated first at the position after the end. Principle: "Yes, it is the purpose I think. It’s “I need to know this to decide” so “what is needed in order to decide must have the human translation of the bytes”"
2. **An end naming MOR: "not valid" of an entry.** Lean: keep "not valid", the rotation counting as its checks say and ending nothing; the frame's wording looked at in the closing pass. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
3. **The escape endorsement after a homeless end** (after by knot, bound before). Lean: keep "after" read through the binding, so the endorsement counts. Principle: "Are you creating rules for exceptions that are covered by logic?"
4. **An end in a genesis: invalid.** Lean: keep; the genesis is not signed by a chain key. Principle: "Whatever the verifier can do alone is always best."
5. **An ended operator's homes.** Lean: no new rule; an operator that ends declares closure in the same rotation (rule 51), and a client says so. Principle: "Are you creating rules for exceptions that are covered by logic?"
6. **An ended identity's names and links keep counting** as last left. Lean: leave them; a reader sees the end, and the naming cMIP decides resolution. Principle: "Are you creating rules for exceptions that are covered by logic?"
7. **The end's value**: `true` or a `protocol-id`; other values unanswered. Lean: any other value puts the end outside its kind, invalid, at the closing pass. Principle: "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it"
8. **A number for the end.** Lean: none; it stands unnumbered, as "Which value counts" does, rules 37 to 39 not reused. Principle: "Nothing is ever updated, it’s new acts."
9. **The pointer's check** (the answers to I3, 2: a reader checks it through a link claim to the same identifier). Lean: not written; the commentary's link covers it. Principle: "Whatever the verifier can do alone is always best."
10. **"MOR1" written "MOR"**, the protocol `mor`. Lean: keep. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."

**Only Nobody, allegedly, can answer**, set apart, no lean:

- Does the end, as written above, say what you meant, and is "end" the name you want for it?
- "A person ends their identity last": the lead's commentary, not written by your test of 21:25. Should it be in the MIR?

## The check

Script: `check.py` in the session's scratchpad, run on `docs/mir/` as pushed, as I3 ran it: 91 tests, all pass.

- every item written found in Identity's part once (a ×12, c ×2, d, the head), the companion's 5.12 present; I4 e listed here; the stopped place named here;
- in Identity's part, whole words, case ignored: "transfer" 0, "ends nothing" 0, `acks` 0; and still 0: "succession", "successor", "witness", "reliance", "relied", "disputed";
- I1's forbidden words 0 in the part: "collective", "grant key", "scoped key", "keeper's record", "keeper", "stake", "clock", "time", "MICS", "grant", "scoped", "void", "contested"; as I1 left them: "version" 12, "pending" 1, "unknown" 2;
- every answer word of the part's §2, and every bold answer word in the part, in the frame's §5 list, save "not an Identity act", the frame's one wording;
- every quotation of him in the companion's 5.12 and this report, word for word in the ledger on main, typos kept ("It”s", "stil", "yeh", "Mor", "ingrdients");
- nothing forbidden in `MIR.md`, the companion or this report: no onion, IP address, URL, at-sign, bech32 string or secret; no hash literal in `MIR.md` or the companion; no line ends in a space; no tab; no personal name or nickname;
- only `docs/mir/` touched since 4c10b7e3; the frame, Text's and Envelopes' parts identical; Identity's part changed.

**The standing check**, as I3 ran it: bold terms in the part 189 → 194. Removed: **Transfer**, **The transfer.** Added: **End**, **The end.**, **One way.**, and the bold answers of the new lines. Human words new: "end" (his, "an end to the identity on MOR1"; as the declaration's name the lead's), "the holder" (the lead's). `true` as a value, a format's.

**The stranger**, a fresh Opus 5.5 given `MIR.md` alone, that had seen neither the ledger nor the prompt:

1. The end, in five sentences: a declaration of kind 0 under `IDENTITY`, carried by a rotation, so by the chain key, its value `true` or a `protocol-id` naming another protocol; it counts once its rotation counts, a genesis carrying one invalid; after it, later rotations and acts bound to its rotation or later are not valid, nothing reviving it; old-key acts judged by rules 33 and 34; it gives no authority and moves nothing, and one naming MOR is not valid.
2. An act after the end: not valid, naming §4.7 and the end's rotation; "after" read from knots, never a time. It found: old-key acts after the end caught by rule 34 instead; acts bound to an unheld end rotation unchecked; an end on a homeless rotation undone by an objection or beaten by rule 54; no stop reason in "What stops a chain"; the useless keys; an ended operator's homes not "gone"; other values and the rotation of an end naming MOR unsaid. Each is above.
3. The commentary adds: the link, not an end, while alive; no passing to another person or out of an agreement; what is owed stands. It found the second close to "moves nothing", the third stated by no rule.
4. Understood least: home receipt check 5's parenthesis; everyday check 2's "save" clause; §4.6's escape endorsement exception; home receipt check 4's audit requirement; "Re-homed without audit"'s "judged anew". None is in a line this pass wrote; nothing fixed.

## Counts

| | Lines | Words |
| --- | --- | --- |
| `MIR.md` at 4c10b7e3 | 1,272 | 28,859 |
| `MIR.md` now | 1,279 | 29,130 |
| Identity's part at 4c10b7e3 | 635 | 12,941 |
| Identity's part now | 642 | 13,212 |
| §4.7, then / now | 14 / 20 | 362 / 544 |
| The companion, then / now | 861 / 885 | 32,792 / 34,083 |

Items: written 6, listed 1, stopped 1. Commentary clauses: written 3 of 5 sub-clauses (two lines), not written 2. Removed: 3 rows. Flaws: 6. Codemeister 3, header 1, Money 1, Dubsar Suite 2. Questions: 10, and 2 set apart.

## The hashes

`docs/mir/MIR.md` as this session leaves it, computed last, after every edit of the text, by I3's method (a throwaway crate in the scratchpad depending on `core/` by path, which gives E1's `136b64c9…` for E1's text at 4c10b7e3):

- tagged, by `Spec::mir_file_hash` (`core/src/development.rs`): `f17677191aff9ab1487c4cd9b5f3dcca3e07500a6f88087c6463d6ff2d4b8bf3`
- plain `sha256sum`: `29982a0ac3c5ba9d2eda764f49f488d72ba0bc6328a9b52c6ec4c1162a45a22d`
