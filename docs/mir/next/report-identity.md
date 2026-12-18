# The rewrite: Identity. The writing session's report

*A record of work, the writing session's. Nothing in it is a decision. The chapter is `docs/mir/next/MIR.md` from the line `# Identity` to the end; its companion section is `docs/mir/next/MIR-companion.md`, §4; the two compares are `docs/mir/next/compare-identity.md` and `docs/mir/next/compare-identity-2.md`; the stranger's answers are `docs/mir/next/stranger-identity.md`.*

## In plain words

Identity was written again from the start, after the new frame, by a session that had not seen the current Identity chapter or draft 16, from four things: the new frame, the ledger's decisions, the byte formats in the code, and the list of rule numbers and titles kept as data. Then a fresh session that had read the current chapter set the two side by side and described, without quoting, every rule and sentence the current chapter holds that the new one lacked or changed. Where no decision had dropped it, it went back in, written fresh from that description; where a decision had dropped it, it stayed out. A second fresh session compared again; a stranger read the frame and the chapter alone and answered five questions; a script checked the text. No one decided anything: what the ledger left silent is marked for the lead, and what would change a rule without a decision was stopped at and is named below.

## What the chapter holds

- **§1 Purpose.** What Identity gives: the signer of every act; what the part states; that an Identity act is checked by this part and the frame alone; that no Identity format lists `for`, `text` or a route to a text.
- **§2 Definitions.** The two keys, with the included commentary on why there are two; the owner and his cost; the identity chain, position and chain act; genesis, rotation, everyday act; kept tip and kept ancestry; disowned; home, operator, address hint, self-hosted; home receipt; home rule, authoritative, threshold; counts; log summary, auditor, cosignature, absence statement, audit; route, scope, outbox and inbox; name and withdrawal; link and its three acts; declaration and the declarations slot; the end and the transfer; homeless rotation and gone; objection; closure; escape endorsement and the escape with both keys; final and provisional; succession and recovery, which Identity has not.
- **§3 The data.** The chain key commitment under `MOR/safety`; the three founding schemes and their lengths, tied to no key; where plain SHA-256 is used; the forms in CDDL, the `other-side` of a MOR identity and the `route` among them; the outside and inside of each kind of Identity act; what each type names in `objects`; which key signs which type; the header line; types 11, 15 and 16 not written; then the fourteen types, key by key: genesis, rotation (key 9 not written; the end as a declaration at key 8), home receipt (the log position), routes (version, previous, routes), name, name withdrawal, link claim, link confirmation, link termination, log summary (the RFC 9162 root, the inclusion and consistency proofs), cosignature, objection, absence statement, escape endorsement.
- **§4 The validity rules.** Rules 1 to 7 and 9 (the genesis, the home rule and its counting, the single home, self-hosting, the verifier's checks and the answers as Identity gives them, the signing key never on the chain, the chain key only on rotations and the everyday check), 12 to 17 (finding anyone, the stolen key's cost, links, private links, which value counts), 18 to 26 (homes: checking, keeping, receipts, relying on receipts, resolving an operator, evidence, what a home serves, consulting the homes, acceptance conditions, device policies, why one rotates), 27 to 35 (the rotation checks, counting under the home rule, which rotation counts, what stops a chain, one chain key one rotation, first held wins, declarations and the end, the two keys apart, kept, left out, sequences), 40 to 45 (competing rotations, the default, a rule changed in a fork, the outvoted home, conflicts, dishonesty), 46 to 51 (the homeless procedure, old homes, objections, closure), 52 to 56 (the audit, log summaries, proofs, both keys out, the old homes' rotation, finality, the owner's choice). The numbers not written are named where they fall.
- **§5 The tasks.** Tasks 1, 2 and 3, each with its question, what it accepts and what it produces; key Modules need no task; a new signing scheme installed by rotation.
- **§6 Open technical parameters.** One: a shorter proof of kept ancestry.

## Rules by number

Written, 49: 1 to 7, 9, 12 to 35, 40 to 56.

Not written, 7, each named where it falls:

- **Rule 8**: not written in the current chapter either; no decision found among the entries read; its reason is in the current companion, which this session did not open.
- **Rules 10 and 11**: the witness act leaves Identity (""Disputed" joins the answers; succession retires from Identity; leaving for another protocol is a transfer", 11 December; the lead's line, to check).
- **Rule 36**: the collapsing of old disputes goes with the witness act (the same entry).
- **Rules 37 to 39**: succession retires from Identity (the same entry).

## The leftovers removed

- **The collective's genesis and rotation** (a genesis with no signing key, a founding agreement among its declarations; the code's optional key 0 and key 2): "Six layers; the collective is gone from Identity" (10 December). Key 0 of the genesis and key 2 of the rotation are required.
- **The grant key**: no trace in the sources read; nothing to remove.
- **The keeper's record**, and "unless relied on" in rule 34: "The keeper's ordered record is a service, not the core" (28 November); "Disowning stays in Identity; relying moves to Agreements" (11 December).
- **Succession, the successor field at key 9 of the rotation**: ""Disputed" joins the answers; succession retires from Identity" (11 December). Key 9 is not written and never reused; the end is a declaration of kind 0 at key 8, with the pointer as its value ("The transfer is an end, one way; the pointer while alive is a link", 11 December). The code still decodes key 9 as a successor: a stop, below.
- **The witness act (type 15) and the chain signature (type 16)**: the entry above, and "The chain signature leaves Identity; the vault stands" (11 December). Not written, never reused; the code still defines both.
- **A post-quantum scheme named as such**: "The post-quantum door: not specified yet" (6 December). The schemes table ties no scheme to one key.
- **"Delegation's two homes; don't mess with identity"** (1 December) as a standing rule: his line of 17 December, 21:32.

## Where the ledger is silent

Every mark "(open: the lead)" of the first draft was answered by the current chapter through the compare, and the restore wrote what the current chapter decides; the chapter now carries none. What the ledger is silent on and the chapter carries only because the current chapter does is listed under the questions, with the lean.

## Stops

Places where the bare minimum would have changed what a rule decides and no decision in the ledger does; the chapter does not change them, and names them here.

1. **Key 9 of the rotation.** The code decodes key 9 as an optional successor, `[ tstr, bstr ] / null`; the current chapter writes key 9 as not written and never reused, the end being a declaration. The chapter follows the current chapter and the ledger's word "declaration"; the code's field is a leftover of succession. No byte moved: the code is as it was, and the mismatch between it and both chapters stands for the lead.
2. **Types 15 and 16 in the code.** Removed by decision; the code still defines them. Not the chapter's to change.
3. **The answer word for a failed own-bytes check.** The current chapter answers "invalid"; the first draft answered "not valid"; the frame's §5 allows "invalid" where a layer's part says so of one of its checks. The restore uses "invalid" as the current chapter does, since no decision changed it.
4. **Rule 28's word for a rotation that waits for its receipts.** The first draft answered "not shown"; the current chapter answers "unchecked", with the acts bound to the new key; the frame's §5 lists "a relay a rule names that it could not reach" under unchecked. The restore uses "unchecked".

## The two compares

Both compares are fresh sessions that read the current chapter, the new one, the code (`identity.rs`, `sig.rs`, `hash.rs`, and `chain.rs`, `merkle.rs`, `envelopes.rs` where the files hand off) and the ledger, and described without quoting. The writing session read their descriptions and never the current chapter.

**The first compare** (`compare-identity.md`, on the chapter at f78e8cc). Rules: 49 written in the current chapter; found whole 9, in part 16, with a difference 23, in the frame 1, missing as a number 0; the 7 unwritten numbers named by neither. Other units, 95: whole 24, in part 23, with a difference 12, in the frame 13, missing 23. Formats: 38 items, 30 differences. Citations from the other chapters and the current frame: 70, landing 29. The new frame's own: 11, landing 9. Its main findings, all acted on in the restore: the end is a declaration, not a rotation field; a self-hosted home signs no receipts; the first draft tied schemes to keys with no source; the genesis-key-9 note was a misplacement; his costs at Owner and rule 52 were changed or replaced; the current chapter's procedures and client-conformance rules were missing; its five open marks were all answered by the current chapter and the code.

**The second compare** (`compare-identity-2.md`, on the chapter at 8a663b3, the restore). Rules 1 to 56: found whole 42, in part 4 (17, 18, 29, 50), with a difference 3 (7, 19, 45), in the frame 1 (9), dropped with a decision 6, missing 0. Definitions, 42: whole 35, with a difference 4, in the frame 3. Other units, 73: whole 58, in part 2, with a difference 2, in the frame 11. Formats: 17 differences, of which 11 are the code against both chapters. Citations from the other chapters: 73, landing 59; the current frame's: 18, landing 15; the new frame's own: 14, landing 14. Of the first compare's 148 findings: 130 resolved, 9 still open, 9 resolved differently. Its list of what needs no choice (16 items) was applied in full where it touched the chapter (commit ca3eedc); items 14 to 16 touch the other chapters, the new frame and a code comment, which are not this stint's to change. Of its list of what needs a choice (9 items), 7 were settled by the chapter following the current chapter where the code agrees with it and no decision stands against (rules 45, 7, 19, 14, the self-hosted identity, the `objects` count, rule 18's sentence), and the schemes' column was restored as a description with no check on it; the two that remain are the questions on the code against the ledger and on the chain key's scheme, below.

**What remains missing after the second compare.** Nothing of the current chapter is missing as a rule, definition or unit. What remains different: the code against the ledger (the stops above); the chain key defined as post-quantum (a question); the other chapters' citations of numbered subsections (below).

## Citations from other chapters

The other chapters cite Identity 73 times (each cited rule or section counted once; the lines are those of the current `docs/mir/MIR.md`, whose other chapters are not yet rewritten). 59 land; 14 do not, every one a numbered subsection the chapter no longer has, to be rewritten when each chapter is:

- §4.2 (the checks on every act, the everyday checks, binding): Text 970 and 971, Agreements 1679. Lands now at "The checks on every act" and rule 7.
- §4.3 (routes): Envelopes 1065 and 1102. Lands at rule 12, type 3 and "Which value counts" after rule 17; Envelopes 1102 as written names Envelopes' own §4.3.
- §4.4 (a relay named by its operator; the first hop): Envelopes 1092, 1274, 1298. Lands at §2 Home, rule 12 and the frame's §7 and §9.
- §4.6 (kept lines): Text 973, Envelopes 1065, Development 2037. Lands at rules 33 to 35.
- §4.7 (the end): Agreements 1915, Development 2211 and 2219. Lands at rule 31, "The end".

The 59 that land: Text 973 and 989 (§2); Envelopes 1065, 1099, 1145, 1149, 1159, 1216 (×2), 1226, 1234 (×2), 1272 (×3), 1276, 1316; Money 1352 (×6), 1371, 1416, 1430, 1492, 1494 (×2), 1496 (×2), 1522, 1590; Agreements 1628 (×3), 1649, 1889, 1965; Development 2012 (×3), 2016, 2033, 2034, 2037, 2055, 2074, 2079, 2111 (×2), 2113 (×2), 2121, 2147, 2161, 2165, 2219 (×2). The current frame's 18: 15 land; its 193 (§4.6, ×2) and 213 ("Genesis (type 0)" for a genesis's signer, now said under "The outside and the inside" and rule 1) do not. The new frame's own 14 all land; two leftovers of the current frame's numbered rules stand in the new frame's own lines, "(rules 7 and 8)" at line 41 and "rule 4" at line 42, which this stint does not touch.

## The stranger's five answers

A fresh session given the new frame and the Identity chapter alone (`stranger-identity.md`, on the chapter at ca3eedc; the text has since gained one gloss, on "sealed form").

1. **What an identity is, and its two keys.** An identity is the act id of its genesis and never changes; its chain of rotations records the keys in force, the homes and what is kept; the signing key signs everyday acts and never adds to the chain; the chain key signs one rotation only, committed in advance and revealed when used. Right, and cited to rules 6, 7 and 29.
2. **A rotation that leaves an act out.** It found the case at rule 13 (a thief's routes act outside the kept tip after the owner rotates) and at rule 35 (a sequence the rotation does not name); the verifier answers not valid, naming the rotation (rule 34); unchecked until every kept line is rebuilt (rule 5); valid as shown before any rotation has judged it. Right.
3. **A successor and a recovery.** It found that there is no succession and that the only recovery is the escape with both keys (§2, rule 53); only whoever holds both keys acts; links, the end's pointer and `for` give no authority. It noted that the text does not say what happens when only the chain key is lost, and marked its own reading of that case as inference. Right that the text does not say it: the signing key signs on and no rotation can follow; a question below.
4. **Two competing rotations.** The home rule in effect before the position decides (rules 40 to 42); one meets it and counts, the other is not valid; neither meets it and the answer is fork, acts bound to either unchecked; one home receipting both (rules 44, 45); a self-hosted identity's fork, which nothing resolves but the escape (rule 4); the old homes' rotation beating a homeless one (rule 54); the endorsed escape abandoning both (rules 29, 53). Right.
5. **The five sentences understood least.** The fork "Identity reads as normal" in the `objects` conventions: does a verifier still answer fork; the receipt "that counted" in the evidence paragraph after rule 21, against rule 44; whose kept ancestry judges acts bound to an abandoned rotation (rule 53 with rules 7 and 34); how an answer is both as shown and unchecked for "reading and following" (rule 5); "binding" as an adjective, and the undefined "sealed form" (rule 17). The last was glossed; the other four are the current chapter's own sentences, restored, and are listed under the questions.

## The check

By script (`check.py`, run on the frame and the chapter apart): no line ends in a space; no forbidden word (the only "time" in the file is the frame's own, in its definition of anchoring); no key, address, port, onion address or bech32-like string (the four hits are RFC 9162 section numbers, 2.1.3.1 to 2.1.4.2); no personal name or nickname; every bold term of the chapter defined once, and none that the frame defines (the frame itself bolds act, shown, unchecked and fork twice, which is the frame's); only `docs/mir/next/` touched (`git diff 9260d5e1 --stat`: `MIR.md`, `MIR-companion.md`, `compare-identity.md`, `compare-identity-2.md`, `stranger-identity.md`, this report); the frame's lines unchanged against main at 9260d5e1 (the diff shows one added empty line, the separator before `# Identity`, and no changed line). No tool result showed this session any of the files it was told not to open.

## Questions for the MOR lead

One batch. Each with the writing session's lean and the principle line that settles it; those only Nobody, allegedly, can answer are set apart at the end, with no lean.

1. **Key 9 of the rotation.** The code decodes it as a successor; both chapters write it as not written and never reused, the end being a declaration at key 8. Lean: the chapter stands and the code's field is a leftover for the code's next step; "No byte moves" is this stint's rule, not the code's forever. Principle: the MIR is the protocol, the code proves it.
2. **The code against the ledger, in all.** Genesis key 0 and rotation key 2 optional; key 9; types 15 and 16; a disputed status for Identity acts; no end declaration read. Lean: one code step after the chapter is accepted, each under its decision. Principle: writing code is also a review, and the review goes back to the code.
3. **"Invalid" for an own-bytes failure.** The chapter answers invalid where a check of this part fails on the act's own bytes, as the current chapter does, and not valid where an act held fully fails a check against other acts. Lean: keep, since the frame's §5 allows it where a layer's part says so. Principle: the frame's words are the only answers.
4. **The chain key's scheme.** The current chapter defines the chain key as a key of a post-quantum scheme and marks schemes 2 and 3 for it; the chapter keeps the column and drops the word, since the ledger says no post-quantum scheme is specified in this version and the frame's §9 says it of signing schemes. Lean: the column as a description, no check, no word. Principle: no rule the bytes do not check.
5. **Either side may start a link.** The current chapter says an account on another protocol can sign first and the MOR identity publishes the claim carrying that signature as its proof; task 3 asks whether the account signed the claim's act id, which cannot exist before the claim that carries the proof. Lean: task 3's question names what the proof signs as the cMIP defines it, not the claim's act id; a question of wording for the comparison with the other chapters, not a byte. Principle: never guess at a rule.
6. **Rule 14's answer.** A lone claim is not a link, with no answer word, as the current chapter has it; the first draft answered not shown. Lean: as written. Principle: the frame's words are the only answers.
7. **The punctuation of his two costs.** The Owner's cost and rule 52's cost were written from the compares' descriptions, which say they stand as he read them; his exact words were not available to this session. Lean: he reads the two sentences once more. Principle: only he decides what he decided.
8. **The dangling citations.** The other chapters cite §4.2, §4.3, §4.4, §4.6 and §4.7 of Identity, which no longer exist, and the new frame's own lines 41 and 42 carry "(rules 7 and 8)" and "rule 4" from the old frame. Lean: each chapter's rewrite fixes its own citations; the frame's two lines are the lead's. Principle: each stint touches its own text.
9. **Rule 8.** Not written in either chapter; no decision among the entries read; the reason is in the current companion, unopened. Lean: the companion's reason is carried over by the lead into the new companion. Principle: the companion holds the reasons.

10. **The stranger's four sentences.** The fork of an `objects` chain "read as normal"; a receipt "that counted" against rule 44; whose kept ancestry judges an act bound to an abandoned rotation; an answer as shown and unchecked at once. Each is the current chapter's rule, restored from the compares' descriptions. Lean: none changes a rule; each wants one clause of plain wording at the comparison with the other chapters. Principle: the text may not mislead a builder.
11. **The chain key lost, the signing key kept.** The text does not say it; the stranger noticed. Lean: nothing to add: the signing key signs on, no rotation can follow, and rule 32's cost covers the pair. Principle: no rule where the bytes already answer.

Only he can answer:

12. Whether the end's pointer and the transfer are what he meant by "If agreements it's always a cMIP" where an identity leaves for another protocol while agreements stand: the chapter says an end gives no authority and moves nothing, and that passing anything out of an agreement is Agreements'.
13. Whether a self-hosted identity with no outside home, which no objection and no closure ever reaches, is as he wants it: its fork is resolved only by the escape with both keys (rule 4).

## The counts

| what | count |
| --- | --- |
| lines of the chapter | 360 |
| words of the chapter | 11,284 |
| lines of the file, frame and chapter | 622 |
| rules written | 49 |
| rule numbers named as not written | 7 (8, 10, 11, 36, 37, 38, 39) |
| MUST | 41 |
| MUST NOT | 15 |
| SHOULD | 14 |
| MAY | 9 |
| stated costs | 5 (Owner, rules 13, 24, 32, 52) |
| included commentary | 3 (the chain key, the end, the outvoted home) |
| bold terms defined in the chapter | 69 |
| marks "(open: the lead)" | 0 |

## The hash

`sha256sum docs/mir/next/MIR.md`, taken last, after the chapter's final line:

```
f2422460646a1c14cdb0f08ef170786374c5f528b1c819c800d325de01cdcab1
```
