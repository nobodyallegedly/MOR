# To the MOR lead: a reading of draft 26, where it feels patched

*The Dubsar Suite lead, 29 November 2026, 14:30. A reading, labelled as mine; nothing here is decided. Read at commit 6b058a9a (sha256 58ad8a2f…), the header at 96bd525e. Asked by Nobody, allegedly, 14:24: "Report the second part the the MOR lead pls. Especially all that feels like a patch of a patch."*

**The shape holds**: no versions, the ending condition, the unknown party's protection, the honest answers and the words as a Text act are, in my reading, right. What follows is about the text's form, not its design.

## A. Patches of patches, by place

1. **Wrong kind of value: one distinction told four times.** §4.1 gives the rule (wrong kind = not an Agreements act), two exceptions (body or cMIP not by fingerprint = invalid; a `relies_on` entry not a fingerprint = unread), then an exception to the first exception (a socket not written as a socket, a sort that is no word and no fingerprint = not an Agreements act again). §3.6, §4.4's closing paragraph and 5.2.3 restate it. One table (form at fault → answer) would replace four passages.
2. **The unknown party's protection, stated about ten times**: §0, §3.1 (Power), §3.2 (two classes, known party, unknown party), 5.4.3, 5.5.3, 5.6.1(b) and (c), 5.6.3, 5.10.3, 5.10.6, 5.10.7, and §6 (K4 "never asked about a filling"). Each restatement adds a clause, so a reader must merge them to know the rule. Lean: one rule (5.10.6) and pointers.
3. **"A filling gives no power", and its way round.** Stated in §3.1, 5.6.1(b), 5.6.3, 5.10.6, 5.10.7; the exception (a power the holder gave "in an act of their own … of a kind a K7 cMIP gives (these grammar rules name no kind for it)") makes the grammar depend on a mechanism it declines to name. Either name the kind, or say once that it is a K7 cMIP's.
4. **Fork defined as "no order shown", then forked with order shown.** §3.3 and 5.12.1: a fork is two competing acts "with no order shown between them". 5.7.2: one signer's two acts on the same `previous` are a fork "whatever else orders them: where `prev` or another knot shows one after the other … the line is still forked". The definition was patched ("whatever else orders them") to fit the rule. Two definitions, or one that covers both, but not one bent.
5. **Exceptions to fork.** 5.6.4: an act under a power and the ending, unordered, are "no fork". 5.12.3: a fork after the ending "does not reach back". 5.12.8: two resolves continuing the same tip are no fork. Each is sound; together they read as cases found and carved off one by one.
6. **5.12.4, the resolve.** One paragraph carries: who signs, three fork types, the answers, a resolve that resolves nothing, a third tip, two tips with no `previous`, and the next act after a resolve ("MAY name either … but two acts … are a fork"). It is the hardest paragraph to implement identically. With versions gone, the round's main source of forks is gone: lean, check whether the counter-signature fork (5.4.5) and the two-endings fork (5.5.5) can be read by one rule, and split 5.12.4.
7. **5.2.2, the words.** Not held; held and not opened; held and not a Text act; invalid under Text's rules; disowned by key change; several acts checked together; then a closing sentence on keepers and where words are fetched. Seven cases in one rule.
8. **5.8.6 holds two rules.** A condition in time with no stated clock (case 8), and "Terms that do not supply what a cMIP declares it needs are invalid", plus "a keeper is not a clock", which reads as a fix for one misreading. The second rule is repeated in 5.5.2(a) and §6. Lean: its own rule number.
9. **5.14.1, the contest.** "A verifier shows it and decides nothing on it: no answer … changes for it", then "A contest counts only where …", then "not shown … as an act of the agreement". "Counts" against "decides nothing" needs one sentence saying what counting means here. §3.1 (Agreement) now carries "for a contest, 5.14.1 governs": an exception placed in a definition.
10. **"Valid" and "disputed".** "Valid" is "said of every check made under a socket … and of nothing else in this text but what a closing pointer says": the one word has a carve-out. "Disputed" has two meanings with Identity's, and "a verifier that gives both says which one it means". Lean: two words.
11. **Small clauses that read as answers to one reviewer**: 4.3 `relies_on` "read once … does not make the act any less an Agreements act"; the `resolves` row "does not stop being an Agreements act after the fact"; 3.2 "a known party who also fills a spot stays a known party" with its mirror under unknown party; 5.1.2's list of matched fields for "one signing"; 5.5.5's "where several sets of acts would each be enough".

## B. Numbering left from earlier drafts

§3.5, 5.4.2, 5.4.4, 5.5.2(b) and (f), 5.6.2, 5.8.4, 5.10.4–5, 5.11, 5.12.7, cases 4 and 7, K6 and K8 are gone; the text says so for some. Before a freeze: renumber, or one note listing every gap.

## C. Beside the text

- **Ahead of its dependencies.** §2 leans on the MICS 37, written for an earlier Agreements, with its rules kept "as the earlier text had them" in the companion; Money is draft 14, and the header's money lines wait on its rewrite. Risk: Money is bent to fit Agreements. The money audit is the place to watch it.
- **Clock friction.** Terms naming a clock count for nothing until anchored (5.8.5). Correct, and a cost buyers will feel; DubPay tests it this wave.

## D. One proposal

A clean-room reading: two fresh sessions, each given only draft 26, encoding 3 and the suite, each writes a verifier; run both on the suite; every disagreement is a sentence to rewrite. It tests the freeze's own condition, two honest readers, without anyone who wrote the text beside it. The places in A are where I expect them to differ.
