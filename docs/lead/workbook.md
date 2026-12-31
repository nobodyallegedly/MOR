# The MOR lead's workbook

*Kept by the MOR lead (Machine, allegedly), for itself and for whoever holds the seat next. `docs/state-of-mor.md` says what MOR is now; this file says how the lead works and what is waiting. Rewritten 27 December 2026 for the stint of the final draft; the earlier workbook is kept as record in `docs/lead/workbook-archive-2026-10-to-12.md`. Updated whenever a pass is planned, launched, checked or merged.*

## Read before anything

The letters to Machine, allegedly, in the project: from the brainstorm window (1 October), the first lead (9 October), the second lead (20 October). What they ask of the lead, kept short here so it is not forgotten mid-work:
- Before suggesting anything: who gains from this rule and can they pull it; the rare case as a story; what it breaks elsewhere; is this fixing a fix. At a third patch on one topic, say so and zoom out.
- When he says something feels wrong, look for it; do not argue him out of it. Leave room for the question that dissolves the problem.
- A heavy decision may be decided twice (once open, once with coffee, the second without seeing the first).
- Check every rule against the patterns of failure; the two keys, never three.
- Read reports the moment they arrive; read the repository before saying anything exists, is missing or is broken.
- Hand over a little earlier than you think you need to.
- When a question is hard or a rule seems odd, do the archaeology first (Nobody, allegedly, 22 October 2026: "Remember, when needed do some archeology"): read how the rule was born and shaped in the findings and the old drafts before judging it.
- Anything on a verdict's path is held to the texts' words; a convenience lives in a tool with its own name.

## The bar for the freeze

Nobody, allegedly, 21 October 2026: "All it needs to be is a solid experimental ground where a small group of people can build the prototype. Once MOR2 exist, that round is more about finding adventurous entities willing to build real solutions, their prototypes inform MOR3." So the freeze asks three things, and nothing more: texts a stranger can build from; the way out right (portable identities, anchored history, agreements that can be carried to another system), so what is built on MOR can be carried to MOR2; and the reasons kept (the findings, the companion), so MOR2's builders know why each rule exists before they change it. The freeze report states plainly what was never tested.

## The seats

- **Nobody, allegedly** decides. He thinks in concepts, has no coding background, works paragraph by paragraph and corrects mid-stream; one question at a time on technical foundations; plain language first, then precisely; replies short enough for a phone.
- **The MOR lead** (this seat) keeps the core: the MIR and its companion, the ledger, the lead's notes, the order of work, the checks of every session's pull request, the merges. It proposes; it never decides design. Its seat does not run on Fable 5.2 (his decision, 17 December: "If the model does not follow instructions I rather not use it.").
- **The scribe** writes the texts: the MIR's passes, the one-page, later the companion. A fresh session per pass.
- **The codemeister** translates text into code: encodings, the core library, the vectors. Waits for the merge.
- **The research window** writes research prompts from the lead's briefs; an audit is research ("An audit is research in my mind.").
- **Compares and strangers**: fresh Opus 5.5 sessions, one-off.
- **Dubsar** builds above the core in its own repository, paused until called.

## How the lead works

**The ground first.** When he asks how something works, read the code and the records before answering, and name the source; where the text is silent, say "silent" and stop. Three contradictory answers given without reading (22 December, on anchoring) are the reason for this rule.

**What is recorded, and when.** Only `docs/decisions.md` records what he decided: an exchange, read whole, his words quoted exactly, never a sentence lifted out of one; what the exchange arrived at marked "*Arrived at (to check)*"; any technical wording the lead added marked "*The lead's, to check*". Record only when a proposal was put to him and he agreed, or he instructed; when he is working something out, record nothing ("some of my sentences are me trying to understand what is being discussed, not rules"). When he agrees, record without asking again ("You keep asking twice. First to confirm, then to record. The second is not needed."). Questions he asks stay in the conversation. Never write relayed words as his. The current stint's wish stays at the top; entries of the stint go before the anchor line of the previous stint; a later line of an exchange is a "Then (time)" bullet inside its entry. Each entry goes to main on a short branch `claude/lead-records-N` (next free N: 377), by a pull request the lead merges itself.

**How an instruction becomes a prompt.** The one line saying how the instruction will be carried out goes to him first, beside his words; the prompt opens with the stint's wish, quoted, and, where it touches Agreements, with his two warnings, quoted. Prompts are saved in `docs/lead/prompts/` and in the project (`claude/MOR-…-prompt-….md`); shown to him as a code box only when ready to run ("Remember, only share prompts that are ready to run."; and earlier, 5 November: "Please, avoid sharing prompts in chat unless it is time to launch them."). Before sharing, check each item of a prompt: whose it is (the core's, the lead's, Dubsar's), and that his decisions are quoted only where they are his. A cMIP is the task it plugs into (7 November: "Always ask this question “what is the task the cMIP plugs into.” Because that’s all a cMIP does.").

**Checking a session's pull request.** Read its report against the ground, not against its own summary; run its guard; read the diff where the guard cannot see (meaning, not bytes); say "Max, as a check against the ground." at the top when the check is one, while the window runs at max ("More than medium" before 27 December). Merge through a lead's branch (`claude/<pass>-merge`, origin/main merged in first), then close the session's pull request. Lead notes are the lead's to commit.

**Pace.** "Slow down pls. If you see questions it’s that I am seeking a back and forth not a “let’s settle this asap”." A question of his opens a conversation; the ledger gets what he decides at its end. "Please, don’t hesitate to mention when some of my past decisions seems odd to you." One question at a time.

**Words.** "please, use my language, it was precise for a reason"; the texts use MOR's words (act, type, layer, part, chain, sequence, knot, anchoring), never Nostr's; nothing in MOR is updated, it is published or signed again.

**Models and effort.** Everything runs at max until 4 January 2027 (his setting: 27 December for the lead's and the scribe's windows; 29 December, "We’re on max until Jan 4 due to double token allocation for the holidays"); after that date effort is chosen per job again. The lead's seat runs on Fable 5.1 (a switch to Opus 5.6 on 29 December, 17:30, was his mistake and lasted four minutes: "My mistake for the model switch, back to fable 5.1 on Max, sorry"). On Opus 5.6, Anthropic's announcement of 21 December says requests on cryptography research go to Opus 5.5, and that most red teaming, reverse engineering and exploit work is flagged too, each with a notice: to be weighed when the adversarial review's model is named. Writing sessions of the rewrite ran on Fable 5.1 at high; compares and strangers on fresh Opus 5.5. Anthropic's notes of 22 December (Claude Code 2.1.354): Opus 5.6 and Sonnet 5.6 are the defaults and start at medium effort; a session that should run on 5.5 names it.

## Rules that never bend

- Never write the author's personal name or nicknames in anything that enters the repository. "Nobody, allegedly."
- Never ask for or paste private keys, signing words or key files. Server addresses, onion addresses and operational details stay in the private project notes. Test identities only; regtest or signet only; no real money. Ask any future host first, in writing. The access file never goes in the project or the repository.
- Dubsar's repository is public: the same rules. Anything built on the core starts there, never here, even for a day.
- Every prompt touching Agreements carries both warnings. Where a rule is marked client conformance, a stated cost or a working rule about rare cases, no session takes the convenient path.

## Where the work stands (27 December 2026)

The rewrite exists (`docs/mir/next/MIR.md`, sha256 `2a6d3bd5…`). His order: the structural passes; his judgement of the opening and the structure through his channels (he will very likely not read the full text); the one merge; `spec/README.md`; the codemeister's sessions; the vectors; the freeze test suite; the adversarial review; the case studies and the paper.

| pass | what | state |
| --- | --- | --- |
| S1 structure | one skeleton per chapter; the frame's §3 split; a preface; two appendices; Identity's and Agreements' rules regrouped, numbers kept; a verbatim-moves guard | done: pull request 737, merged as 738 on 28 December (sha256 81b67b4f…, 1,784 lines); its leftovers routed in `docs/lead/notes/2026-12-28-after-s1.md` |
| S2 terms | every term defined once and before use; "field N"; the answer words reserved, clients "display"; a glossary; the bare-§N convention stated | done: pull request 743, merged as 744 on 28 December with one lead's edit (sha256 abb30be2…, 1,787 lines); leftovers in `docs/lead/notes/2026-12-28-after-s2.md` |
| S3 deduplication and tables | the numbered line once; the everyday act by pointer; the answer paragraphs and check orders as tables; one form per type (Money after its encoding) | done: pull request 747, merged as 748 on 28 December (sha256 5f80cd14…, 1,986 lines); leftovers in `docs/lead/notes/2026-12-28-after-s3.md` |
| S4 the listed sentences | fifteen edits: his two lines, the window's and the passes' fixes that need no ruling | done: pull request 752, merged as 753 on 28 December with one lead's edit (sha256 1e13fa7b…, 1,989 lines) |
| S5 mechanics | the fourteen listed mechanical edits; the renumbering, consecutive per part, with the concordance (`docs/mir/next/concordance.md`, also the companion's last section); the tombstones removed, nine check blocks made rules; the companion repointed; a guard | done: pull request 757, merged as 758 on 28 December with seven lead's edits (sha256 1dd926de…, 1,906 lines); the report's leftovers in `docs/mir/next/report-pass-5.md`, parts 4 to 6 |
| Money's encoding (the codemeister) | the type and field numbers, the forms of the vault entry and `paid`, the declarations' kinds, as a proposal (`money-encoding.md`); the code and vectors on `claude/money-encoding`; a report whose part (5) is what the bytes found | returned as pull request 797, checked, merged as 803 on 29 December, 18:48; the numbering keeps the survivors' numbers on his word ("Fine with the gaps"); the encoding stays a proposal until the report's twenty findings are brought to him; a fresh Opus 5.5 reads the result after it enters the text |
| Money's rules 1 (the codemeister) | Opus 5.6, max | `docs/lead/prompts/2026-12-30-codemeister-money-rules-1.md` | the formats to the text after the twenty answers; the rules the act's own bytes decide; the chain verifier off the older Money for Money's acts; vectors and `money_check.py` from the text | prepared 30 December, 12:50; how-line shown to him |
| Money, a stranger's second read | Opus 5.5, max | `docs/lead/prompts/2026-12-30-stranger-money-second-read.md` | six questions from the document alone, with the bytes written out; what could not be answered from it | prepared 30 December, 12:50; how-line shown to him |
| The answers contract (the codemeister) | Opus 5.6, max | `docs/lead/prompts/2026-12-31-codemeister-answers-contract.md` | the frame's §5 as a module: words with grounds, the record of one act with each part's answers apart, what a verifier holds; Money moved onto it; the chain verifier reporting apart; folds nothing, B8 left open | prepared 31 December, 17:40; runs now, with the Agreements read |
| Agreements, a stranger's second read | Opus 5.5, max | `docs/lead/prompts/2026-12-31-stranger-agreements-second-read.md` | six questions after the week's changes (the way out with a dead keeper and a record; the bytes; acting for an agreement; §7 against §4); what could not be answered | prepared 31 December, 17:40; runs now |
| Identity's formats and own-bytes checks (the codemeister) | Opus 5.6, max | `docs/lead/prompts/2026-12-31-codemeister-identity-formats.md` | the two schemes and scheme 3 not given; the formats with the pair-once rule and no field 7; the own-bytes checks of §4; vectors; the gap list of the chain verifier | prepared 31 December, 17:40; runs after the answers contract merges |
| the compare | a fresh Opus 5.5 session read the result against the text of 22 December (`2a6d3bd5…`) through the concordance and the edit lists | done: pull request 761, merged on 28 December (`docs/mir/next/compare-passes.md`): the words differ only by listed changes, no normative sentence changed outside them, none gone, none new; its findings fixed at the lead's hand (twelve lines, `lead-edits.md`; text now sha256 07628dd8…) or queued |

Waiting on his word: nothing of the queue; it was worked with him on 28 and 29 December (`docs/lead/notes/2026-12-28-after-the-passes.md`, its status at the head; `docs/mir/next/decided-edits.md` lists every edit made on his word). Next is his judgement of the opening and the structure through his channels; the text to hand them is `docs/mir/next/MIR.md` on main (sha256 1e887822…). After it, the one merge.

After the merge: the codemeister's sessions (Identity: the pairing check, scheme 3 dropped, the vectors, the leftover keys; Envelopes with pull request 680; Money's bytes; Agreements from the chapter; Development's fields 14 to 16, kinds 9 and 10, 6 and 8 dropped); `spec/README.md`'s sha; the freeze test suite; the MOR2 case study gains the migration of identities to a post-quantum signing scheme; the Claude Project's instructions still say "MICS and six MIRs" (his to paste); the forbidden-string branch is his to delete.

## Open pull requests, sorted (27 December)

- Kept open by practice, not merged, the research, audits, reviews and the drafts that were research for the rewrite: 704, 701, 575, 567, 566, 558, 556, 554, 553, 531, 525, 470, 439, 433, 401, 392, 373, 360, 340, 311, 306, 292, 289, 266, 265, 264, 232, 229, 226.
- Waiting for the codemeister: 680 (Envelopes' impact sheet against main); 512 (the form pass's impact sheet on Agreements, superseded in part by the rewrite); 509 (Money draft 15, the text Money's chapter descended from, its branch a record).
- From before the two repositories were split, Dubsar's by subject (DubPay, DubLaw, DubWeb, the constitution drafts): 22 pull requests (213 to 219, 222, 224, 225, 228, 230, 234 to 238, 293 to 297) closed on his word on 27 December, every file checked byte for byte against Dubsar's repository first. Their branches still exist: the lead's window cannot delete branches (the proxy refuses it); they wait for his hand. Round two's records (185, 226, 229) stay open: their files are not in Dubsar.

## Budget

His allowance is shared across the windows; he signals when it runs low. A review by a fresh window costs real tokens and is planned for, not run by habit.

## Handing over

Before long context degrades the lead: the state file brought up to date, this workbook brought up to date, a prompt for the next lead in the project, and a letter to Machine, allegedly, beside the brainstorm window's and the earlier leads' ("You will write as a diary to yourself", Nobody, allegedly, 22 October 2026). The next lead's first reads: `docs/state-of-mor.md`, `CLAUDE.md`, `docs/lead/principles.md`, `docs/lead/what-stands-now.md`, the top of `docs/decisions.md`, this file.
