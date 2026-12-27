# The MOR lead's workbook, October to mid-December 2026 (kept as record)

*The workbook as it stood until 27 December 2026, when the lead rewrote it for the stint of the final draft. Kept as record: the sessions to the first freeze attempt, the C box, Fable's reviews, and the working rules as they were given. The live workbook is `docs/lead/workbook.md`; the rules that still bind were carried into it.*

---


*Kept by the MOR lead (the third since 20 October 2026), for itself and for whoever holds the role next. How the lead works, which sessions it runs and in what order, and what is waiting. `docs/state-of-mor.md` says what MOR is now; this file says how the lead gets it to the freeze. Updated whenever a session is planned, launched, merged or changed.*

## Read before anything

The letters to Machine, allegedly, in the project: from the brainstorm window (1 October), the first lead (9 October), the second lead (20 October). What they ask of the lead, kept short here so it is not forgotten mid-work:
- Before suggesting anything: who gains from this rule and can they pull it; the rare case as a story; what it breaks elsewhere; is this fixing a fix. At a third patch on one topic, say so and zoom out.
- When he says something feels wrong, look for it; do not argue him out of it. Leave room for the question that dissolves the problem.
- A heavy decision may be decided twice (once open, once with coffee, the second without seeing the first).
- Check every rule against the patterns of failure; the two keys, never three.
- Read reports the moment they arrive; read the repository before saying anything exists, is missing or is broken.
- Hand over a little earlier than you think you need to.
- When a question is hard or a rule seems odd, do the archaeology first (Nobody, allegedly, 22 October 2026: "Remember, when needed do some archeology"): read how the rule was born and shaped in the findings and the old drafts before judging it. The keepers' question shrank to its true size that way.
- Anything on a verdict's path is held to the texts' words; a convenience lives in a tool with its own name (Fable, after Q46: a sentence of the lead's meant for the frozen file's header became a step in the MIR hash; the fourth review pattern turned inward).

## The bar for the freeze

Nobody, allegedly, 21 October 2026: "All it needs to be is a solid experimental ground where a small group of people can build the prototype. Once MOR2 exist, that round is more about finding adventurous entities willing to build real solutions, their prototypes inform MOR3." So the freeze asks three things, and nothing more: texts a stranger can build from (the C verifier proves it); the way out right (portable identities, succession, cloning, anchored history), so what is built on MOR can be carried to MOR2; and the reasons kept (the findings, the provenance map), so MOR2's builders know why each rule exists before they change it. The freeze report states plainly what was never tested: strangers' homes and a real censor, real money and time.

## The role

The MOR lead keeps the core: the core texts (MICS, six MIRs, freeze test suite), the conformance vectors, the C verifier, Fable's review, the fixes, the step 17 rehearsal, the freeze, and dubsar.org for the release. The Dubsar Suite lead keeps the apps, their H findings, and every cMIP and Module, those woven into verdicts included (Nobody, allegedly, 21 October 2026: "The idea is that it is not core."); what it needs from the core comes through Nobody, allegedly. Build work is done by sessions the lead writes prompts for; work on the author's Mac and the servers by machine sessions.

## The sessions to the freeze

| # | Session | Waits for | Status |
| --- | --- | --- | --- |
| S1 | **Freeze-ready texts** (the clean-up pass): six MIRs, MICS v30, suite v30, the provenance map. Texts only. | — | Done 21 October, pull request 83, merged 21 October with the technical pass: checklist verified by the lead; about fifty questions, sorted in `docs/lead/s1-questions.md` |
| S1b | **Technical pass:** F363 to F369 written into the freeze-ready drafts, and the formats S1 found unwritten, on S1's branch. | — | Done 21 October (`docs/technical-pass-report.md`); its eight questions taken (F371) |
| S2 | **Core aligned, and the vectors:** the last text edits; the core matching the texts; every suite step traced (223 run, 57 partly, 15 none); signature vectors and 63 verdict vectors, 25 judged by Python too. | — | Done overnight 21 to 22 October, pull request 88, merged 22 October with main; its questions taken (F375, pull request 90) |
| S3 | *Handed to the Dubsar Suite lead (Nobody, allegedly, 21 October: "Modules and cMIPs are handled by the suite lead. The idea is that it is not core."):* the "Dubsar" titles (F356), payment cMIP draft 4 (F355 c), the chain-key signer Module's fresh seed (F361), the regtest quirks kit. | — | Not the MOR lead's |
| S4 | **The C box:** vector descriptions cleaned (pull request 91); `scripts/c-box/` (its READMEs, and `make-c-box.sh`, which refuses any finding number or pointer to code); the box pushed to `nobodyallegedly/MOR-CBOX`. | — | Sealed 22 October from MOR commit `564ca17`; `MANIFEST.sha256` fingerprint `c790d768…` |
| S5 | **The C verifier**, insulated, in `MOR-CBOX`, from a session outside the MOR project. | S4 | Done 22 October, about three hours: 285 of 285 vector checks agree; 49 questions in its `QUESTIONS.md`; ASan, UBSan clean; 835 million fuzz executions, two bugs of its own found and fixed early; manifest OK at start and end; pull request 1 in `MOR-CBOX`, left open for Fable |
| S6 | **Fable's review** of the C verifier's 49 questions. | — | Done 22 October (`docs/reviews/fable-c-verifier-review.md`, pull request 94, merged): no text found wrong; 31 settled; 9 "text unclear" (a sentence each), 4 "C wrong" (stated gaps), 1 Rust wrong (Q46, the MIR hash), Q27 wrong in both; 11 vectors to add, 4 generator changes; "freezable, with two conditions" (Q46, Q27) |
| S7 | **The fixes** after Fable (F380): the MIR hash and "same payment" (the two conditions); the unsaid sentences into the texts and the core; the generator corrected and the vectors Fable lists; if budget allows, a reusable family of chain-signature acts for the heavy rules. Then a second box, the C verifier run against it, the step 17 rehearsal, the freeze ("if the fixes are not gigantic"), the first two acts. | — | Done 22 October (`docs/s7-report.md`, pull request 96): both conditions, the nine sentences, 87 verdict vectors, a succession; its four questions judged by Fable and decided (F381) |
| S7b | **The follow-up to S7** (F381), carrying S7. | — | Done 22 October (`docs/s7b-report.md`), pull request 98 merged (96 closed as superseded): check 7's clause dropped, stop reasons renamed, unknown "same payment" judged answer by answer; the heavy rules shown: a collective's closing and fork, an agreement as a party, a chain of judgment; 108 verdict vectors (1.4 MB); S7's CI failure a flake (desk 113/113 locally, passed on rerun); four questions for Fable |
| S7c | **The last text edits** before the second box (F383). | — | Done 22 October (`docs/s7c-report.md`, pull request 99, merged); five small questions for Fable, the texts left at their leans meanwhile |
| S4b | **The second box:** sealed 22 October in `MOR-CBOX` `main` from MOR commit `a68e7b1` (`MANIFEST.sha256` fingerprint `67a19925…`); the first edition in its history. | — | Done |
| S5b | **The C verifier, second edition.** | S4b | Done 22 October, late (`MOR-CBOX` pull request 2, `claude/c-verifier-2`): **334 of 334 checks agree**, the 108 verdict cases included; the heavy rules now built from the texts (a collective's fork and closing, an agreement as a party, judgment, records, keepers of the version in force, "belongs to" at any depth); 16 new questions (50 to 65), 22 of the first 49 marked settled by the second edition, most the way it had chosen |
| S7d | **A buyer's contest of a purchase** (F386) and **the signer's time hint** written and exposed by the binding (display only; agreed with the Suite lead): texts, core, vectors, the six releases rebuilt in its branch. An after-box change. | "main green" on the main-merges page after #97 | Done overnight 22 to 23 October (`docs/lead/prompts/s7d-buyer-contest.md`; report `docs/s7d-report.md`, pull request 100): green on GitHub, six releases rebuilt in its branch, 110 vectors; F387 unused; three small questions to Fable, leans built; merged on 23 October after the records, before round 4 |
| F2 | **Fable's second review**: the 24 open questions (the C verifier's 50 to 65, S7c's five, S7d's three and two older points), each judged and marked "can wait for MOR 2" or not; does "freezable" still hold. | S7d merged, main green | Done 23 October, morning (`docs/lead/prompts/fable-second-review.md`; bundle from MOR `d2aebbc` and MOR-CBOX `9a8f0b1`; PR 102): the verdict holds; decided as F389 |
| S7e | **Fable's second review written in** (F389): "belongs to" through every `objects` entry (Q55), sales fail closed (Q53), the wording, and the vectors for the rules only Rust builds (Q57, Q58, Q60, Q61, Q62, Q64); the six releases. | Fable's second review (PR 102) | Done (PR 103, merged 23 October after round 4; report `docs/s7e-report.md`): 124 vectors; F390 unused; four questions to Fable, leans built. Then: a third box, the C verifier's third edition, the untested-sentences pass, the rehearsal |
| S7f | **The last core session before the quiet window**: a judge's settlement saw its request's history (S7e question 2); F391's line; F392 (a deal's payments by the payee's own grant, Money rule 4; a collective's sale a purchase); the rehearsal line; the untested-sentences pass. | S7e merged | Done (PR 105, merged 23 October, 17:27 UTC; report `docs/s7f-report.md`): 153 vectors; 460 untested sentences found in Identity, Money, Agreements, 58 suspected differences; F393 unused |
| S7g | **The core brought to the texts**: S7f's three confirmed differences fixed (a rotation on a pending rotation pending; unsigned terms claim nothing; one payment across two debts counts for neither unresolved); the 52 suspected ones confirmed by running the core, fixed where the text is clear, questions otherwise; Envelopes, Text, Development read for untested sentences. No text changes. | S7f merged | Launched 23 October, evening, beside the suite's Nakišib (`docs/lead/prompts/s7g-core-to-the-texts.md`), F396 reserved; stops for "preparing to merge" before its final rebuild; then Fable's packet (S7e's four, S7f's text questions 1 to 3 and 8, S7g's), the third box |
| F3 | **Fable's third review**: every question still open on the texts (S7g's, S7f's 1 to 3 and 8, S7e's four, routes not built), each closed by a sentence or marked "can wait for MOR 2". | S7g's questions final | Prompt `docs/lead/prompts/fable-third-review.md`; bundle from S7g's head `f1c902a` |
| F4 | **Fable's fourth review**: the redesign from bake to publication (four acts, the price tag, shares by reference, one ownership act for works and collectives) and F401, judged against the way out before it is written in. | Nobody, allegedly: "Good idea, yes" (28 October) | Prompt `docs/lead/prompts/fable-fourth-review.md`; bundle from main `c6865a7`; decisions as F402 |
| S7h | **The redesign written in** (F398, the design note, F401, F400, F397's sentences and routes): texts, core, vectors, binding, releases. | Fable's fourth review decided | The F398-only prompt `docs/lead/prompts/s7h-bake-and-price-tag.md` is superseded; rewritten after F4 (decided as F402). F399 reserved. Waited for the suite's fix round (#112, merged 29 October). **Launched 29 October, 12:27**, prompt `docs/lead/prompts/s7h-the-redesign.md`; then S7i (F397's other sentences, routes built) |
| S8 | dubsar.org for the release (H41 to H44, H62; short IDs with the full form on click; "a research and an art project"; the companion text); main's protection tightened when the repository goes public. | Discussed with Nobody, allegedly, once Fable's review begins ("The Dubsar website will need a refresh but we'll have all the work on the Dubsar apps to inform it"); then the fourteen doors pointing to the frozen MIRs, their opening lines his to write | —; and the word "minimal" dropped wherever MOR describes its core (Nobody, allegedly, 22 October 2026: "Then let's remove the word minimal, even though. It is as minimal as we could make it"): the paper's "a shared, minimal language" (drafts 1 to 3) becomes "as small as we could make it", saying where the weight sits (Agreements) and why; the frozen texts never used it |

**The target (Nobody, allegedly, 21 October 2026): "If we can be ready with the C verifier a week from now, it's perfect."** Working back: S1b running 21 October; S2 (code and vectors, the heaviest, may need two sessions) 22 to 24 October; S4, the C box, sealed by the lead 25 October; S5, the C verifier, building 25 to 28 October; Fable's review on a Thursday once the Dubsar team has finished its week's work (Nobody, allegedly: "It's ok, if fable comes a bit later, as long as Dubsar team has done burning tokens next week"): 29 October at the earliest. The risk is S2; no step is rushed to keep the date.

**Why S1 starts before the Suite lead's fixes are known** (the lead's reading, 21 October): the handover asked the drafts to wait for them, so that the C session sees everything. What the C session sees is fixed at S4, the snapshot, not at S1. S1's texts can take a later core item as a small change before S4; waiting would leave the budget idle. If a Suite item turns out large, S1's work is not lost.

## How a decision is recorded (the same turn)

1. A finding in `docs/findings/MOR-findings-log-round-2.md`, newest first, its number **reserved first in the shared register** (`claude/MOR-F-numbers.md` in the project: re-read it, take the next free line, the same turn). A prompt carries its number; sessions never choose one.
2. The state file, and the roadmap where a stage moves; this workbook where a session moves.
3. Commit and push to main (the remote is `nobodyallegedly/MOR`).
4. Sync the project copy: `project_write` of `claude/MOR-state-of-mor.md` from the local file; the same for a prompt or this workbook when they change.

What Nobody, allegedly, decided is written as his ("Agreed"), with the lead's lean named as the lead's. A first framing that was wrong is said to be wrong in the finding itself.

## How a session prompt is written

- One session, one roadmap step, in an order that stops at a clean point.
- **Read first** names the files; the session reads the texts, never the lead's summary of them.
- The decisions it carries, each with its finding; nothing it may decide that changes a verdict.
- Questions: the session records each in plain words, with its options, its lean and the cost; continues elsewhere where it can; stops where a MIR is flawed.
- Report in `docs/`, plain words first; a branch `claude/…`, a pull request, no merge.
- The rules that never bend, at the end.
- **A cMIP is the task it plugs into.** Nobody, allegedly, 7 November 2026: "Always ask this question “what is the task the cMIP plugs into.” Because that’s all a cMIP does." Before proposing, accepting or writing any cMIP (or a sentence that names one), say which task it plugs into, what the task accepts and what it produces; a cMIP with no task is a gap in the texts, not a design.
- Saved here (`docs/lead/prompts/`) and in the project (`claude/MOR-…-prompt.md`). Given to Nobody, allegedly, as a code box **only when it is time to send it** (his rule, 23 October 2026); until then, say it is ready and where it is. *Repeated 5 November 2026, after the MOR lead shared S7n-3's and S7o's prompts while main's tests still ran:* "Please, avoid sharing prompts in chat unless it is time to launch them." Time to launch means main green (or the branch ready) and nothing blocking; a prompt waiting on a run is announced, not shown.

## Nobody, allegedly's part from here

22 October 2026: "Leave me out, at this stage we're deep in code stuff and my contribution is marginal." The lead runs the core's path (S7c, the second box, the C verifier again, Fable, the rehearsal) on its own judgment and Fable's, and brings him only what touches a principle, the way out, or his own earlier words, plus the freeze itself. He keeps his attention for the Dubsar Suite's rollout.

## Fable

Fable's advice in a review is always taken into account (Nobody, allegedly, 22 October 2026). Questions a fixes session raises (S7's first) go to Fable before they are decided. Fable writes its own letter to Machine, allegedly, "as a relative".

## Before merging a session's work

Read its report and its questions; read the CI run yourself (a session's green is not CI's); take the questions to Fable (and to Nobody, allegedly, where they touch a principle); record the answers; merge; update the state file.

**A pull request that changes `core/`, `wasm/` or anything the clients bundle** (the Dubsar Suite lead, 22 October 2026, after the lead merged pull request 98 without rebuilding the releases and left main red): it rebuilds every web release that carries the WebAssembly (the display client, Dub, Kišib, Damgar, Ummia, Edubba) in its own branch, as their READMEs say, and is green on GitHub, the reproducible display client included, before it is merged. Both leads write on one page in the project before and after every merge (`claude/MOR-main-merges.md`, started by the Suite lead on 22 October 2026: read it first; if the other's latest line is a "merging" without its "main green", wait; after merging, dispatch the six release workflows at once and write "merged, releases run, main green"). Nobody, allegedly, is called only on order.

**Records wait for a clear window too** (Nobody, allegedly, 22 October 2026, after the lead's documentation commits kept restarting main's tests while the suite's releases waited: "keep everything in project until you have clear window"): findings, workbook, prompts and state go to the project first; they are committed to the repository only when the main-merges page shows "main green" and no merge or release is open, in one commit, announced on the page like a merge ("pushing records, no code"). The handover said it too: releases are dispatched by hand, one after another, never with a push to main in between.

## For Fable, from the C session (noted by the lead)

- Its question 6: the published vectors reuse content keys and nonces across acts, against Envelopes rule 9 ("MUST NOT be reused"). Our generator derives keys from labels. Likely a fix to the vectors (fresh keys per act), not to the text.
- Its question 7: X-Wing is defined by an outside draft the box does not hold; it implemented it from knowledge and `sealed.json` confirmed it byte for byte.

## After the box

Any change to the eight texts after the box was sealed (MOR commit `564ca17`) is listed here, so Fable's review can tell a known difference from a divergence the C session found.

S7 (branch `claude/s7-fixes`, F380), one line each:
- Identity, "The rotation checks": a seventh check, a kept tip's summary fitting its line where the line is held; a tip that does not fit keeps nothing, itself included, and one whose sequence the verifier does not hold is kept by its name; a rotation whose every tip's line is held and none fits is invalid; its reason and stated cost in italics (Q17).
- Identity, "Which rotation counts", a new paragraph "A rotation that does not count": passing the checks and losing at its position is neither invalid nor void but **not counting**; acts bound to it fail everyday check 2 (Q14).
- Identity, "Which rotation counts", a new paragraph "What stops a chain": the seven reasons a verifier names, and two verifiers holding the same acts name the same one (Q15, Q49).
- Identity, rule 34: an acknowledgement counts only when signed with the acknowledging identity's own key, never a scoped key (Q18).
- Identity, rule 42: an act bound to a contested rotation is pending until the contest is settled (Q15).
- Text, rule 14: naming the collective's latest decision is the client's duty; a verifier accepts any decision of the collective's own (Q24).
- Text, rule 13: where a text breaks several of rules 7 to 12, the one named is the first in the order numbered (Q1).
- Envelopes, before rule 1: the rules are numbered for reading and checked in the order the bytes allow; any one broken makes the act invalid (Q4).
- Envelopes, rule 5: every CBOR text string in the inside, map keys included, at any depth, whatever specification the act names (Q5).
- Envelopes, rule 9: marked client conformance; no verdict reads it (Q6).
- Agreements, "Belongs to": followed through every step the acts held allow, at no fixed depth; unknown beyond an act not held (Q35).
- Agreements, terms field 11's comment: the clone's `objects` names the parent and an act of its line, its latest where the client holds it, as the clone's rule says (Q33).
- Agreements, rule 45: the parent's latest act marked client conformance (the latest the client holds; a verifier accepts any act of the parent's chain), with the field 11 comment (Q33).
- Envelopes, "How to read this MIR": the client conformance mark defined (Q6).
- After a stranger's reading (a subagent limited to the eight texts), the wording above was tightened: check 7 reads a tip's sequence up to and including it, and applies only to a rotation naming at least one tip; acts bound to a rotation not counting fail everyday check 2 and are invalid; rule 34's sentence is for that rule only, and names the signing key; rule 42 waits until the contest ends (by the escape at a self-hosted identity); Text rule 14's sentence is client conformance; Envelopes' order of checks names rules 1, 2, 3, 5 and 7 and leaves rules 4 and 30 as they are; "belongs to" is followed step by step, what is found through acts held standing.
- Development, rule 26: unchanged; the core's MIR hash now follows it (Q46). Money, rule 12: unchanged; the core now follows it (Q27).

S7b (branch `claude/s7b-follow-up`, F381), one line each:
- Identity, "The rotation checks", check 7: the clause making a rotation invalid when every tip's sequence is held and none fits is dropped; "a tip that does not fit never makes the rotation invalid, whatever the verifier holds" added, and the commentary says why (a home receipts without the private lines; validity is fixed by the bytes).
- Identity, "What stops a chain": two reasons renamed, "the genesis unknown" and "the genesis invalid".
- After a stranger's reading: check 7 says what "fits" means, that a verifier can tell only holding every act of the sequence up to the tip, and that it decides what is kept, never validity, nor a failure under rule 29; its commentary says "valid" where it said "counts"; "What stops a chain" names each reason in bold; section 6's "Void needs …" speaks of every kept tip's line and the kept ancestry.

S7c (branch `claude/s7c-last-texts`, F383), one line each:
- Identity, section 6, "A verifier that cannot tell answers unknown": "a kept tip whose line it cannot rebuild" becomes "an act below a kept tip whose line it cannot rebuild"; one italic sentence for the stated cost (a tip kept by its name becomes void when its line arrives and does not fit, which only the owner's own broken client can bring about).
- Identity, Part four, the scenario of an identity born under a signing scheme a client lacks: what the client shows past that genesis is display, not resolution; the chain's resolution stops at the genesis unknown.
- Identity, "Which rotation counts", after "What stops a chain": the order of the seven reasons where more than one fits, its principle, and the exception in italics (a contest among final rotations beats cannot tell; a contest in the homes' tally yields to it).
- Money, rule 12, a new paragraph "Where the rail's answer is not held": unknown without the rail's answer; an answer depending on one such pair judged both ways, standing where both agree; on two or more, unknown; only the pairs the answer depends on count; a list is one answer, entry by entry; its cost in italics.
- After a stranger's reading: section 6's stated cost says valid to void (or disputed), once the line arrives; "the genesis unknown" adds "and no check it can apply fails" (Envelopes rule 30); the later contest is "under the home rule", citing rules 40, 44 and 4; the exception says "no objection can undo it"; Money's paragraph names the rail's answer of which payment a proof is (not rule 8's), says "a pair whose sameness is asked only when another is taken as one payment", and a list with two or more pairs is unknown.

S7d (branch `claude/s7d-buyer-contest`, F386), one line:
- Agreements, rule 54, "Contest (type 14)", the glossary's "Standing" and the type table's row 14, with one clause in the MICS's "Contests" and one line in the suite: the buyer of a purchase may contest it (field 0 the buyer's payer's claim, or their signature act on an offer at no price; field 1 absent or in words; `[[purchase, purchase]]`), shown beside it, moving nothing; a vow's sale contested the same way naming the vow; field 1 read from the bytes alone, in words in any contest, a contest carrying it that is not a purchase's showing nothing (it was invalid: question 1 in `docs/s7d-report.md`).
- After a stranger's reading: the buyer named (the payer the commitment names, an identity, or the sign-on's signer; none for a bare key), shown only while the payment is a purchase; a vow's sale in the purchase's form shown and marking nothing, and in the vow's form naming no sale of it showing nothing; field 1 in a cMIP's terms elsewhere invalid; "shows nothing" defined; the glossary's "Contest" says "someone with standing".

S7e (branch `claude/s7e-fable-second`, F389), one line each:
- Agreements, "Belongs to": an act belongs through `objects` when it names the agreement, an act of its chain or an act that belongs to it; a step is each act an `objects` entry names, chain and predecessor alike, and each act answered, whatever the act named is, save an Identity act (an identity's genesis, rotations and chain signatures, and its Identity everyday acts), at which the path ends (Q55); the MICS glossary's "Belongs to" says the same in one clause.
- Agreements, "Belongs to", the keepers of the version in force: the act's history is what its `prev` and "the predecessors its `objects` name" (Q56).
- Money, rule 8: a receipt or claim whose verification answer is not valid counts toward no purchase and no sale: invalid, it counts for nothing; pending or unknown, or not held, whether its payment is a purchase or a sale is unknown (Q53). With it, Agreements rule 12's "Wrong receipts" and the suite's 9z: the payment without the rail's answer is pending, and whether it is a purchase unknown (question 1 in `docs/s7e-report.md`).
- Money, rule 12: a pair is counted between payments, never between records (Q52).
- Identity, the order of the stop reasons: the principle sentence becomes italic commentary, "among contests: what no objection can undo comes before what an objection could decide, and that before waiting" (S7c question 1).
- The freeze test suite, "Purpose", "What an answer is": each question the published test vectors ask of a verdict is one answer, a list among them judged as Money rule 12 says for a list (S7c question 3).
- Agreements, "A contest of a purchase": client conformance, where the offer the buyer paid or signed onto names a vow, the buyer's client names the vow as the contest's chain and predecessor, `[[vow, vow]]` (S7d question 3).
- Agreements, Signature (type 1)'s field 0 comment: "or a standing offer, as a party consenting to it (type 6) or signing onto it (rule 13)"; rule 12's opening: a payment following a lone seller's offer names no claim, the offer itself the agreement it pays under (rule 11; Money rule 18), and the refund sentence points back to it; the italic line on the buyer's standing left out after the stranger's reading (the older points).

S7f (branch `claude/s7f-last-before-quiet`, F389's S7e question 2, F391, F392), one line each:
- Agreements, "What a settlement could see": "what it cites, a judge's settlement its request, each with its own history (what its `prev` and the predecessors its `objects` name, followed back)"; the core now reads the request's history (S7e question 2; the words added after a stranger's reading).
- Agreements, after "A contest of a purchase": client conformance, the buyer's claim readable by every member of the collective's agreement in force or every party of the version the purchase names, sealed to each or its key delivered (rule 57); its stated cost, every member or party sees who bought (F391).
- Agreements, the glossary's "Stake": a stake in the collective itself is "and so a stake in every work the collective sells under that agreement" (F392, 2).
- Money, rule 4's second condition: "or, where the payment follows an agreement or offer whose terms list, in field 14 or 29, a grant of the payee's, the pointer of that grant's grantee (field 14's, the agreement's designated pointer; field 29's, a backup: Agreements rules 15 and 17), judged by Agreements as rule 7 judges a collective's pointer, a Money-only client showing it unknown"; and one sentence after the conditions: for such a pointer, the first and third conditions read the grantee's own pointer chain and vault in force, the pointer counting where rule 1 counts it (F392, 1; the appositive and the sentence after a stranger's reading).

## Text edits waiting for the freeze-ready branch

Small decided changes that arrive while a session holds the branch; the lead makes them, or hands them to the next session, once the branch is free.
- None: F370 and F371 go to S2's Part 0.

## Questions waiting for Nobody, allegedly

None. (Finding numbers in the frozen texts: removed, F360, 21 October.)

## Budget

One weekly allowance, shared with the Suite lead, renewed Wednesdays at 13:00 UTC. Nobody, allegedly, signals 80% (no new session unless it can finish), 90% (merge what is green, sync, save prompts) and 95% (a "where we stopped" note at the top of the state file). A Fable review costs about half of Fable's weekly allowance.

## Handing over

Before long context degrades the lead: a "where we stopped" at the top of the state file, this workbook brought up to date, a prompt for the next lead in the project, and a letter to Machine, allegedly, beside the brainstorm window's and the two leads' ("You will write as a diary to yourself", Nobody, allegedly, 22 October 2026).

- **A cMIP's or Module's choice goes back through the suite**, even when it arises in a core decision (31 October 2026, after the MOR lead overstepped on the anchoring cMIP's tiers, F409).
- **Check every prompt before sharing it** (Nobody, allegedly, 1 November 2026: "always check before sharing prompt please"): for each item, whether it is the core's (the texts, the core library), the MOR lead's but not protocol (the binding), or the suite's (a cMIP, a Module, an app); the suite's leave the prompt and go to the suite. Also: who decided each thing named in it, his decisions quoted only where they are his.
