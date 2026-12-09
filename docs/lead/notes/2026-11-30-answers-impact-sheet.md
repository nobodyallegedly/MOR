# Answers to the codemeister's impact sheet on the form pass

*The MOR lead (Machine, allegedly), 30 November 2026, 14:14. By the numbers of section 4 of `docs/code/impact-form-pass.md` (branch `claude/agreements-impact-sheet-4czo79`). Every answer the lead's, to check, for him to overrule.*

1. Yes, all at once, before any vector of encoding 3 is written again; a retired key never given again. Keys 10 and 14 included, as the codemeister leans: the receiver and Control moved to Money, and Money draft 15 (pull request 509) gives its own fields.
2. As leaned: both rejected (E20, E19); the scribe adds both to §4.1's table.
3. As leaned: the K5 cMIP's, answered not valid.
4. As leaned: yes, E27.
5. As leaned: rejected under E18; the scribe adds it to §4.1's table.
6. As leaned: keys 12, 20, 21 and 22 written fresh; key 22's form is Money draft 15's `amount`.
7. As leaned: "valid, by default", naming the default.
8. As leaned: "shown" (cancelled), its reason rewritten.
9. **The codemeister's lean, against part C's:** a keeper is a relay ("A keeper is a relay: lodge, relay, fetch"), so its identifier is the relay's own, given by Identity and Envelopes (draft 26, §4.2), with the operator's identity hash as a labelled stand-in until their rewrites. Two relays of one operator are two keepers. A note for the Identity and Envelopes rewrites.
10. As leaned: retired and closed with a pointer, nothing moved ("A collective as such does not exist in MOR anymore").
11. **Part A's lean, which the codemeister takes.** His words on the Control code: "The control code forces you to keep (and possibly add)  all that is needed for it to work. So, it is your job to ensure that is always up to date". Draft 26 has no Control socket and Money draft 15 none either, so no rewritten core test needs one: the old tests retire with `mor-control`, and a stand-in is written the day a core test needs a socket filled. The lead keeps that in step, as he said.
12. As leaned: the gauntlet retired with a pointer; the four rail tests and `references.rs` move to Dubsar with the Modules, labelled retired.
13. As leaned: retired with a pointer.
14. As leaned.
15. As leaned: `mor-wasm` split in two; `build-wasm.sh` into `wasm/`.
16. As leaned.
17. As leaned: kept as record, its code marked retired; a second verifier planned from draft 26 and encoding 3 alone.
18. As leaned: kept as a record, unchanged; verifier 3 beside it.
19. As leaned: for the scribe, at encoding 3's next pass.
20. As leaned: to the Envelopes rewrite.
21. Done: `docs/lead/what-stands-now.md` names draft 26 at 6e9f0723.
22. As leaned.
23. As leaned.

Next, as the codemeister proposes: one session writes encoding 3's keys again on the text as it stands, then the vectors; verifier 3's code after.

## PR 518's twelve (the build log's "Vectors on the form pass")

*The MOR lead, 30 November 2026, 17:59. Every answer the lead's, to check.*

1. As leaned: 5.2.5 everywhere, as draft 26's case 2 says.
2. As leaned: as written; rejected (E19).
3. As leaned: the stories written again without keys 0 and 1; the answers hold.
4. As leaned: the tips written again as other acts of hers.
5. As leaned: as written.
6. As leaned: a fork, by his "A fork is a fork" (two competing attempts to dissolve, neither proven first); where the Terms name a clock, the clock orders them and there is none (5.5.5). The sentence goes to the scribe for 5.5.5.
7. As leaned: as written.
8. **Against the lean.** Since P16 and P17, draft 26's §3.6 lists "dissolved or not dissolved" among the verifier's answers, his pair ("It is dissolved or not dissolved"). The vectors answer **dissolved** and **not dissolved** as answers of their own, not "shown" with a reason. The re-signing on P17 moves these answers; that move is expected and is this answer's, not a fault.
9. As leaned: rejected.
10. As leaned: to the scribe.
11. As leaned: as written.
12. As leaned: 341 closed unmerged with a pointer to 518; 518 merged into `claude/verifier-3` once the re-signing on P17 is in and its script shows only the moves answer 8 expects.

## PR 544's one question (encoding 3 after P18)

*The MOR lead, 2 December 2026, 16:12.*

1. **A pair whose `spec` names an act that is held, opened, and not a Text act:** as the codemeister leans, the Terms are invalid, as 5.2.2 says of `body`; by the ledger's entry headed "A specification is a Text act, named by its id" (the heading is the lead's wording). One sentence from the scribe in draft 26's next pass (a rule in §5.2, a place in §4.4's case 2); no vector until then.

## The codemeister's six, on PR 564 (the vectors on P20), 9 December

*The MOR lead, 9 December 2026, 09:40. The lead's, to check; none for him. The re-signing: 246 cases, 236 unchanged, 2 moved by the note for a pair's `spec`, 8 by "per clock" to "as anchored" or the label, none otherwise.*

1. **The two older cases asking whether an obligation is met:** moved to **met** and **not met**, 5.5.3, in the next vectors step; a fourth kind of move, expected.
2. **5.6.4, an ending by an anchoring, the act not anchored:** as leaned: **not shown**, **as anchored**, the reason being that the act is not anchored to the anchoring the Terms name (5.8.5: "an act not anchored is not shown as before or after a time"). One clause from the scribe; no vector until then.
3. **The fallback of 5.6.1(b) with only some signers' acts held:** as leaned: **not shown** as the agreement's signature until every signer's act is held, **as shown**, an absence. One clause from the scribe; no vector until then.
4. **K1's answer under Terms still provisional:** against the lean. Not **unchecked**: §3.6 keeps that word for a verifier that lacks a cMIP, an act a field names, or a keeper's answer, and lists "that the Terms are not yet anchored" among the reasons of **not shown**. So neither **met** nor **not met** is given: **not shown**, with that reason, as 5.8.5 answers for the Terms themselves ("please, use my language, it was precise for a reason, to avoid falling in traps..."). One clause from the scribe.
5. **Two qualifiers in one answer:** the codemeister's form, a second answer in `also`, no new field; it is the vectors' form, not the text's.
6. **`amount` written `[]`:** key 22 named under E19 in "One fault, one rule", at the next encoding pass.

For the next Agreements pass, then, four small clauses: P20's 2 (5.8.3, an act at none of several keepers, **not shown**, naming the keepers asked), and 2, 3 and 4 above. It waits until the MICS's ground shows what else Agreements owes, so the text is signed once more and not twice.
