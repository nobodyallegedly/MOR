# The MIR, Agreements' part: report of session A3

*The scribe's, 12 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from ef28c361 (A2's last commit). A2's report is in this file's history at ef28c361; A1's at bf797643.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

His warning, quoted, as the part carries it at its head: "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

## In plain words

A2 wrote that Terms may carry `for`, so an agreement may author Terms, and stopped on how such Terms become the agreement's. He said that is not for MOR to specify: all the core needs is an agreement as a party; cMIPs do the rest; and an agreement is never used bare. This pass says that once, in 5.1.1: whether Terms carrying `for` are the agreement's is answered by the cMIP in their completion socket (task 19), a socket every Terms act already has. Four rules that would otherwise have answered for the core (5.3.1, 5.4.1, 5.6.3 and "An author's first act") now give way to that cMIP, in one sentence each. No task, field or value is added; no case is written for an agreement without a cMIP. The lead's other five answers are placed: three change nothing, one corrects how "one field, `for`" is cited, one is the list's place, already right.

Two commits before this report: stage 1 (the six placed in the part) and stage 2 (the companion's section 9). Only `docs/mir/` is touched: `MIR.md` in Agreements' part only, and `MIR-companion.md`.

## Question 1, placed

His words, quoted from the ledger at bb389d84, "How an agreement makes Terms is not for MOR to specify: an agreement as a party, then cMIPs do the rest" (12 December, 10:31–10:33), read whole; its "Arrived at (to check)" and "The lead's, to check" lines are the lead's: "Not for MOR to specify. All that is needed is an agreement as a party. Then cMIPs do the rest" "Agreement is not to be used bare." "Yes pls" And his earlier line ("An agreement is a party wherever a party can be", 12 December): "To keep the old collectives via agreements. Yes, it is possible"

Neither lean is written: not A2's (one signer publishes, the others assent), not the lead's (a power naming Terms, a new value). They are named in the companion, 9.13, only as the record of what was not written.

**5.1.1.** Before: "…an agreement may author Terms. How such Terms are that agreement's (5.1.2), and what 5.3.1, 5.4.1 and an author's first act (§3) read for them, waits on the MOR lead (stopped: the report)." After: "…an agreement may author Terms. Whether Terms carrying `for` are that agreement's is answered by the cMIP in their `completion` socket (task 19); 5.1.2's fallback is for Statements and does not reach them."

**The socket: task 19, the completion.** It is in every Terms act, asks whether the assents that complete them are present, and its row already lets it ask whether an assent in a given name counts (5.1.2 among the rules named). Task 20, the power, does not fit as the bytes stand (a power's sort cannot name Terms: E14, E28; to let it is the withdrawn lean). Task 19's row adds one item to what it produces: "for Terms carrying `for`, whether they are that agreement's (5.1.1)". The choice is the session's reading, to check ("What needs a choice", 1).

**The four rules.**

| Rule | Before | After |
| --- | --- | --- |
| 5.3.1 | ends "…made after the Terms act (§3, "An author's first act"; 5.4)." | adds "For Terms carrying `for`, whether their signer must be one of their parties, and whose author the signer is, are their completion's cMIP's answer (5.1.1), not this rule's." |
| 5.4.1 | the default ends "…and never **not valid**: the missing assent may exist." | adds "Terms carrying `for` are complete only as their completion's cMIP answers (5.1.1): this default does not reach them." |
| 5.6.3 | "…never in its signer's own name, and never in the name of a person. Where that agreement signs…" | inserts "Terms carrying `for` count, in the agreement's name or their signer's, only as 5.1.1 says." |
| §3, "An author's first act" | "…and the signer does not assent to them again. The other parties assent later…" | inserts "For Terms carrying `for`, whose assent that act is, is their completion's cMIP's answer (5.1.1)." |

No stop: a socket already there fits. Also changed in the part: its head names this pass ("third pass: the scribe's session A3…").

## The other five

2. "No state lies between": nothing written.
3. The list stays in the frame's §6, outside this pass: nothing written; the companion already cited §6 (9.12); this report cites §6.
4. 5.12.10's clause and 5.14.1: nothing written; for the closing pass.
5. "one field, `for`": cited as the ledger's heading and "Arrived at" line of 1 December, the lead's, his own words beside it, in the companion's 9.7 and 9.12; §3's "`for` is one field" marked "(the lead's reading of the ledger's entry of 1 December, its heading and "Arrived at" line, the lead's; to check)". No other format line changes.
6. 5.10.7 for an agreement holder: nothing written; for the closing pass.

## What was removed

| What | Where it stood | Why |
| --- | --- | --- |
| "How such Terms are that agreement's (5.1.2), and what 5.3.1, 5.4.1 and an author's first act (§3) read for them, waits on the MOR lead (stopped: the report)." | 5.1.1 | his line: not for MOR to specify; a cMIP answers (task 19) |
| "second pass: the scribe's session A2, … on the first" | the part's head | this pass named |
| "His line the lead read the collision by" | the companion, 9.12 | the line is the lead's heading, not his words (answer 5) |

## For the codemeister

Carried from A2, unchanged: the twelve format lines (A2's report at ef28c361, "For the codemeister": eleven in the part, one in the frame); payload key 4 retired, never given again; `for` at the inside's key 11, its key to check. This pass adds no value and moves no byte: the part's CDDL is byte for byte as at ef28c361.

## For the closing pass

- Questions 4 and 6 (above).
- 5.4.1 against 5.5.2(e) (the lead's answer 8): a party named as an agreement not counted in the completion's default, counted in the ending condition's.
- Read beside 5.1.1, for Terms carrying `for`: 5.6.1's "if, and only if" and its (b); 5.3.1's "never one named as an agreement" in `authors`; §2's **Author**; 5.5.4's "the Terms act being its signer's (5.4.1)". None gives way in this pass, which touched the four rules named.
- Carried from A2: 5.5.3's "no state lies between" (answered: no change); the keeper's identifier and the anchoring's 32 bytes (with the codemeister); "Statement" against "statement"; A2 as a common line (the frame's next pass).

## What needs a choice

One batch, for the MOR lead, each with a lean and its principle line (`docs/lead/principles.md`).

1. **The socket for 5.1.1.** Task 19, the completion of the Terms carrying `for`, named by this pass. Lean: keep it; an agreement's word enters through 5.1.2, which the completion's cMIP may already ask, and who signed stays among what no cMIP may break (the part's §5). Principle: "The known parties are protected by their signatures, or the signature scheme they agreed to."
2. **Task 19's row.** One item added to what it produces, so that the row says what 5.1.1 asks of it. Lean: keep it; no field or value moves. Principle: "Are you creating rules for exceptions that are covered by logic?"

Only he can answer, set apart, no lean: none.

## The check

By script (`check.py`, the session's scratch), each line passing or its failure explained:

| Check | Result |
| --- | --- |
| MIR.md outside Agreements' part (the frame and the four parts, lines 1 to 1550) byte for byte as at ef28c361, by sha256 of the slice | pass: equal (`ee63ee4e…` both) |
| "waiting on the MOR lead" in the part | 0: pass |
| No new task number | pass: rows 18 to 24; task 11 cited only as Envelopes' |
| The part's CDDL byte for byte as at ef28c361 | pass: 11 blocks equal |
| "time", "clock", "moment", "MICS", "agent", "judges", "disputed by" in the part | 0 each: pass |
| Every answer word in the frame's §5 | pass: no bold word added but the heading "`for` is one field", which is no answer word |
| Every quotation of his word for word, typos kept | pass: his eight quoted this pass found in the ledger at bb389d84 |
| Nothing forbidden (no key, signing word, address, port, access detail, personal name or nickname; no line ends in a space) | pass; the pattern matches are times of day in ledger citations ("10:31–10:33") |
| Only docs/mir/ touched | pass: MIR.md, MIR-companion.md, report.md |

## The counts

| | A2 (ef28c361) | A3 |
| --- | --- | --- |
| The part's lines | 379 | 379 |
| The part's words | 16,605 | 16,715 |
| The MIR's lines | 1,929 | 1,929 |
| The MIR's words | 52,374 | 52,484 |
| CDDL lines that move | 12 (listed) | 0 |
| The six | | 1 written (question 1), 1 citation corrected (5), 4 nothing written (2, 3, 4, 6) |
| Questions | 6 for the lead, 0 for him | 2 for the lead, 0 for him |

## The hashes

The MIR after every edit of this pass (the report does not change `MIR.md`):

- tagged, by `Spec::mir_file_hash` (a scratch crate on `core`, `cargo build --release`; the recipe verified on ef28c361's file, which gives A2's `466bb15713564d06d9abd0a39fbc13693e21a0dc393b585774e81dafa8f061f0`): `c0e5a1da115bc7b3e214367ac4cf603969325dd77dab0b4bcaa02026084235c9`
- plain, by `sha256sum docs/mir/MIR.md`: `4068b4512d02c3d7f6863ad4f104c417d23e627f737f8512236778769cda555e`
