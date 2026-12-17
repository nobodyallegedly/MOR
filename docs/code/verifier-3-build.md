# Verifier 3: the build log

*Started 27 November 2026 by a session under the codemeister of MOR (Machine, allegedly, narrow hat). A record of work, not a decision: every choice below is the codemeister's proposal or a reading, to check.*

## The wish, quoted

From `docs/decisions.md`, "Current wish": "We need to change the current wish to updating the core after the findings" (Nobody, allegedly, 26 November 2026, 16:46). On the order (20 November, 22:58): "Yes, all the work carries. But first the findings and the problems then the changes, the review and the verifications." And (27 November, 14:53): "We finish this rewrite of agreements, then we turn our attention to money, and after that we’ll tackle development."

## Stage one, session 1: the builder and the checker's vectors

**In plain words.** Verifier 3 will implement Agreements draft 26 in the bytes of encoding 3, beside verifier 2. Its vectors come first, written from the texts. This session built the tool that writes acts in encoding 3's bytes, and with it the checker's vectors: one act's bytes (or a few acts held together), and whether it passes, is rejected, is invalid, or is not this encoding. No verifier code was written; nothing was decided.

**What was built** (new files only):

- `core/examples/support/agreements_26.rs`: the builder. It writes Terms acts, Statements, Text acts and a payment, each an everyday act in its signer's real sequence, sealed and signed by the core's own functions, with test keys from fixed seeds. Payloads are deterministic CBOR maps of encoding 3's keys; the builder writes any payload, so a vector can hold a fault on purpose. `SPEC_DRAFT_26` is one constant.
- `core/examples/gen_vectors_26.rs`: one command writes every file under `core/vectors/agreements-26/`: `cargo run -q -p mor-core --example gen_vectors_26 --locked`. It first checks `SPEC_DRAFT_26` against draft-26.md, and stops, saying what to do, if the file has changed.
- `core/tests/agreements_26_vectors.rs`: four tests: `SPEC_DRAFT_26` is `Spec::mir_file_hash` of draft-26.md; the Text drafts hash apart; the set recipe holds; the files on disk are what the builder writes.
- `core/vectors/agreements-26/`: `valid.json`, `invalid.json`, `sets.json`, `reference-payloads.json`, `retired/retired.json`, `README.md`.
- `docs/agreements-from-scratch/draft-26.md`: copied unchanged from branch `claude/draft-26-outline-vbtvu7`, commit 1f81c2a, so that the test can hash it. Its spec hash is encoding 3's, `04bae25c…29904`.

**Checked by this session.** `cargo test -p mor-core --locked`: 35 runs, 574 passed (verifier 2's 570 and these 4), 0 failed, 1 ignored. Regenerating verifier 2's vectors (`gen_vectors`, then `git diff --exit-code core/vectors/agreements-new`): nothing moved. `gen_vectors_26` run twice: the same bytes.

## The byte choices taken

Each is the codemeister's proposal (`docs/code/impact-draft-26.md`, section 5), written in the builder beside the choice and in every vector resting on it as "taken by the codemeister, to check: encoding 3, section 11, item N". Encoding 3 is not edited: the takings go into its "Open" after the scribe's closing pass, by another session.

1. The set's label: `MOR/act-set`.
2. Its members: the sorted ids concatenated, 32 bytes after 32 bytes; the empty set is the label over no bytes.
3. Its rule: its own E-rule, E26.
4. No field of Terms or a Statement holds a set's value (the lead's note, row C36: "No grammar field holds a set's value for now").
5. Key 8: always a list, `[+ hash]` (the lead's note, row C8, C35, C34).
6. The keeper list: sorted, each keeper once (the same row).
7. A keeper's identifier: its identity hash (stand-ins here).
8. Key 9: kept, 32 bytes (the same row).
9. A words act not held, or held and not opened: a note, only when several acts are checked (the lead's note, row C16).
10. Every Text draft's spec hash is `TEXT`, listed (the lead's note, row C33). The list: Text drafts 6 to 11, from `spec/MIR-text-draft-6.md` to `-11.md`, each hashed as a MIR.
11. A cMIP's declared needs: the grammar verifier's to read (the lead's note, row C21, C22). So the checker gives no case 8, and no vector of it is written.
12. `SPEC_DRAFT_26`: computed from the file, with a test.

## The checker's vectors: the count

Against the sheet's section 4 (its lines for the checker):

| | Count | Which |
|---|---|---|
| Written, new | **28** | lines 80, 81, 82 (4, in `sets.json`), 83, 85 (7), 86 (2), 87, 88, 89, 90, 91, 92, 93, 94 (2), 95, 96, 97 |
| Rewritten in encoding 3 | **1** | I 8: type 1 under the report block's spec hash, now **not this encoding**, E2 |
| Retired, copied | **13** | V 34, 35, 36; I 103 to 111 (the reports, by E2); V 7 as a passing case (by 5.3.1, its retirement waiting, below) |
| Waiting | **5** | below |

In `valid.json` 8 cases, in `invalid.json` 17. Eight reference payloads are written (X1, X2, X3, X5, X6 twice, X7, X8); X4 is left out.

## Waiting: not written now

These touch rules the scribe's closing pass (pull request 292) changes. Each waits for draft 26 final.

1. **V 1** (every optional field; an author at position 2 naming a role): **invalid**, 5.3.1, on the sheet's reading. 5.3.1.
2. **V 7** (an author named by role): **invalid**, 5.3.1; its passing copy is in `retired/`. 5.3.1.
3. **V 12** (a second version by a signer `authors` leaves out): **invalid** or **pass**, 5.3.1 (question 1 below).
4. **V 43** (its third act, the same): 5.3.1.
5. **Line 84** (an author naming a role, `in_force` present): **invalid**, 5.3.1.

No vector of the checker's list rests on 5.5.1, 5.5.4, 5.6.1, 5.8.3, 5.10.7 or §3.2 alone; questions 4 and 5 below name the two that lean on 5.5.1 and 5.8.3.

## Questions

Each reading is a question, never a rule.

**Those that change an answer (5):**

1. **The signer among the authors (5.3.1).** The ledger's arrived-at line of 16:50 ("a Terms act whose `authors` leaves its signer out is invalid") and draft 26's 5.3.1 say invalid; the lead's note, row C1, reads "The signer is the first author whether or not listed; `authors` names the others; no Terms are invalid for leaving the signer out". V 12 and V 43 turn on it: waiting.
2. **An empty keeper list: E18 or E6.** Written **rejected, E18**, from "One fault, one rule": "E18 for a list's emptiness, order and repeats"; the sheet's line 85 gives "E18 (or E6)", since the same sentence names "E6 for a keeper and a clock (key 8's form …)". The rule named changes.
3. **The rule a words note names.** Lines 91 and 95 pass with a note named **5.2.2** (the rule whose test the words act would need, as E23's note is named 5.7.1). The note itself rests on the lead's note, row C16, and item 9; its rule's name is a choice no text makes (listed again below).
4. **An update's `in_force` (line 87).** Written **pass**, note 5.2.3, as encoding 3's list of notes gives it. Draft 26's 5.4.2 also points to 5.5.1, which the closing pass changes; if 5.5.1 comes to read an update's `in_force`, the note changes.
5. **The keeper list's order (line 85, 4 and 5 of 7).** Choice 6 rests on draft 26 giving keepers no order (5.8.3 reads where they agree). 5.8.3 is among the rules the closing pass changes (the ledger's "A dead keeper"); if it gives keepers an order, **rejected, E18** for two keepers out of order changes.

**Those that change no answer of a vector written:**

6. **Which files make the `TEXT` list.** Taken: Text drafts 6 to 11, the MIR files in `spec/`. Not in it: drafts before 6, and the files `MIP-text-draft-6.md` and `MIP-text-draft-7.md`. An act under one of those would change answer (pass or invalid, 5.2.2); no vector holds one.
7. **The sets before encoding 3 carries them.** The lead's note, row C36: "The label, the joining and the empty set are encoding 3's, fixed by the codemeister's proposal and written in encoding 3 before any vector". `sets.json` is written now, as the prompt asks, before encoding 3 is.
8. **X1's one socket.** Written as the body's socket (`[words, [cmip, null]]`): E8 asks every body for a socket, and X1 gives one. Read as `in_force` (key 6), as the cMIP's name `test:cmip-in-force` suggests, X1 cannot be written. The stranger read it the same way, and said so.
9. **X5 and X6: what the examples do not give.** X5's `agreement` is taken as `test:terms-v1` (X1 being the root) and its `previous` as `[test:terms-v1]`; X6's signer is not given, so it is written twice (the author's assent, `previous` naming the Terms; a party's first act, `previous []`).
10. **X2's order.** `test:keeper-2` sorts before `test:keeper-1`, so the writer's order is the sorted order: X2 cannot tell a sorted list from the writer's order. Lines 85 (3 and 4 of 7) do.
11. **An invalid Text act in `body`** (Fable 5.1's fifth attack, 1.10: "one carrying `acks`"): whether it is a Text act for 5.2.2. Encoding 3's E25 reads type and payload only; the lead's note, row F11, reads "a Text act invalid under its own layer is no Text act for 5.2.2". No vector written.

## Vectors needing a choice no text, ledger entry or lead's row makes

- Lines 91 and 95: the **rule named on the note** (5.2.2). The verdict and the note's presence are made (the lead's row C16, item 9); the rule's name is the codemeister's. Written; the name is the one part to strike if it is not taken.

No other vector was written on a choice of this session's own.

## A stranger's reading

One subagent, limited to `encoding-3.md` alone, was given X1, X2 and X7 in words and asked to write their bytes and say where it could not tell.

- **X1**: its bytes under key 8 reading (i) are this builder's, byte for byte (`a502…1380`); under reading (ii) the same less one byte (`81`). It could not choose between them (item 5).
- **X2**: its bytes are this builder's, byte for byte; it saw that the example cannot tell the sorting question, the keepers happening to be in order (item 6; question 10).
- **X7**: it could not compute either value: "No text gives its string" (item 1); it gave both joinings (item 2).
- It guessed the one socket of X1 to be the body's, as this builder does (question 8), and wrote `null` for no parameters and `previous []`, as here.

No byte of its differs from this builder's where encoding 3 chooses; it differs only where encoding 3 leaves the choice open, and says so.

## Next (session 1's)

The grammar vectors, in a later session, with this builder. When the closing pass lands: set `SPEC_DRAFT_26`, write the vectors again, and write the waiting five. *(Done in session 2, below.)*

## Stage one, session 2: draft 26 final, the waiting five, the grammar vectors

*27 to 28 November 2026, by a session under the codemeister (Machine, allegedly, narrow hat), overnight, unattended. A record of work, not a decision. The wish, quoted from `docs/decisions.md`, "Current wish": "We need to change the current wish to updating the core after the findings" (Nobody, allegedly, 26 November 2026, 16:46). Every reading below is a ledger entry or a lead's row, named; every byte choice is the codemeister's taking, to check.*

**In plain words.** Draft 26 is now the scribe's final text (P7, commit b58e417). This session copied it in, wrote every checker vector again under its hash, wrote the five that waited, and wrote the grammar vectors: about two hundred small stories of acts, each with the question a verifier is asked about them and the answer draft 26 gives. No verifier code was written. Where no text, ledger entry or lead's note settles an answer, no vector was written: it is a question below.

Marks: [traced] read from a file or a command's output; [counted] counted by script; [inferred] a reading.

### What was done, part by part

1. **The refresh** [traced]. `draft-26.md` copied from b58e417: plain sha256 `afadb7d5…4307`, spec hash `eb8bfb87…6fcc`, both as encoding 3's E2 gives them. `gen_vectors_26` run again: only bytes, act ids and the spec hash moved; every checker answer is the same (compared by script).
2. **The checker's vectors** [counted]: 14 new (4 passing, 10 not): V 1, V 7, V 12, V 43, line 84; the signer named by no party; F11's Text act carrying `acks`; key 20 (five: its pass, E19 twice, 5.2.1, E7); a first act naming an earlier agreement's tip (its pass, and E19 for `agreement` on a first act); one reference payload with the writer's order unsorted. V 7's retirement confirmed. Encoding 3's quotations brought to its text at b58e417 (texts only; no answer moved).
3. **The grammar format** (`grammar.json`, `retired/grammar-retired.json`; README). The builder gains `agreements_26_grammar.rs`: a scenario whose signers' sequences start in the case (no `prev` names an act not held); every Terms act names a Text act held; keepers as signed-record tables (state live or dead, records held or none); stubs K1 to K9 with their parameter tables (K5's names signers, not acts, so a version can name its fillings' signers before they assent); answers with word, rule, qualifier, keepers counted and not showing, who, disputed; `also` for second answers. `gen_vectors_26` takes an optional output directory.
4. **The grammar vectors**, written by four parts of the builder (three by forks of this session, each in its own worktree, merged file by file) [counted]:

| Part | Written | Of which rewritten (answer kept) | Changed | New | Retired | Waiting |
|---|---|---|---|---|---|---|
| (a) verifier 2's 120 cases (sheet 4.1 to 4.3) | 89 | 63 | 26 | 0 | 13 | 3 (and the 15 of (g)) |
| (b) sheet 4.4, lines 1 to 45 | 49 | | | 49 | | 3 lines |
| (b) sheet 4.4, lines 46 to 79 | 34 | | | 34 | | 3 (lines 58 to 60, 61's second half, 64) |
| (c) the evening vectors | 6 | | | 6 | | |
| (d) the lead's five, and his P7 pair | 11 | | | 11 | | |
| (e) K9 lifting the default | 2 | | | 2 | | |
| (f) the Terms act as its signer's assent | 2 | | | 2 | | |
| (g) the 15 G14 cases | 0 | | | | | 15 |
| **Total** | **193** | 63 | 26 | 104 | 13 | 24 entries |

Retired (13): the eleven leg cases 78, 80 to 86, 92 to 94 (§4.3: the report is the MICS's; the lead's row F21, C40); 64 (5.5.3; the lead's row C9); 58 (5.6.6(a); the sheet's 4.3). Changed (26): verifier 2's cases 1, 2, 5, 10, 12, 14, 22, 26, 29, 35, 36, 37, 43, 44, 46, 49, 50, 52, 53, 55, 56, 63, 65, 67, 68, 91. Waiting: G 99 to 113 (G14, the sheet's question 11), G 89, 90, 98 (data asked of a report, which has no bytes until the MICS's block), lines 9, 32, 36 (no Identity table for a key change or a witness act, no `pieces`), lines 58 to 60, 61's second half, 64 (questions below).

5. **The checks** [traced]. `cargo test -p mor-core --locked`: 35 runs, 574 passed (verifier 2's 570 and verifier 3's 4), 0 failed, 1 ignored. `gen_vectors_26` run twice: the same bytes. `gen_vectors`, then `git diff --exit-code core/vectors/agreements-new`: clean. Every quotation in `decides` (and the retired files' `says`), by script: 621 parts, of which 537 of draft 26 at b58e417, 82 of encoding 3 at b58e417, 2 of Text draft 11, all found word for word. A scan of every file written for `/Users/`, onion and web addresses, hosts, ports and private keys: nothing; the only people named are the texts' own story names (Ana, Gil) and test identities; every key and identifier is a labelled stand-in.

### Changed against the sheet's prediction

- V 12, V 43 (sheet 4.2: invalid if the signer must be in `authors`): **pass**, 5.3.1 "No Terms are invalid for leaving their signer out of `authors`".
- Line 12 (sheet: invalid): **in force**; and a second case, the signer who is no party, **invalid**, 5.3.1.
- Line 17 (sheet: two readings): **not shown**, per keeper, the silent keeper named (5.8.3's default).
- Line 31 (sheet: late): **fork**: a knot to v2's words shows v3 after the words, never after v2 (5.13.3).
- Line 65 (sheet: two readings): **changed**, 5.10.7 "whether or not it is counted for the later version".
- Line 71: an assent cannot carry `resolves` (§4.3): written as C's resolve, **not shown**, nothing to resolve.
- G 22 (4.2): shown → **valid**, also in force (the lead's row C7).
- G 37 (renamed only, not shown): **fork**, 5.4.5.
- G 43, G 44 (renamed only, shown): **fork** and **not shown**: the Terms giving the power to resolve are not pinned (5.6.1(b) asks Terms in force when the act was made).
- G 63 (renamed only, unchecked): **not shown**: a keeper whose two records contradict "counts as one not showing the act" (5.8.3; the lead's P6 line 4).
- G 9, G 70: word kept, the reason now the missing pin.

### Vectors resting on each taking [counted]

- Item 4 (no field holds a set's value): checker line 83.
- Items 5, 6, 7 (key 8 a sorted list; a keeper's identifier its identity hash): 52, 49, 48 vectors: checker lines 85, 86 (1 of 2), V 1, item 14's two, item 15 (1 of 5); every grammar case naming a keeper (G 60, 61, 62, 63, 65; lines 5, 16, 17, 37, 43, 49, 50, 52 to 57, 66 to 68, 70, 78; the evening, the lead's five, K9).
- Item 8 (key 9): checker 86 (2 of 2), V 1; grammar lines 66, 67, 68.
- Item 9 (the words note): checker 91, 95.
- Item 10 (`TEXT`): checker 97.
- Item 13 (Text's own rules applied): checker F11.
- Item 14 (`relies_on`, the tip): checker item 14's two; grammar, the lead's five 2a, 2b.
- Item 15 (key 20): checker item 15's five; grammar K9's two and the cases resting on an empty K9 socket (lines 17, 43, 50, 54, 55; the three keepers one silent; the P7 pair).
- Items 1, 2, 3 (the set's bytes): `sets.json`, X7. Items 11, 12: no vector (11 gives no case 8; 12 is the test).

### Where the texts differ from the prompt's summary

- Item 9 as the prompt states it ("gives a note naming 5.2.2 and the act lacking") drops session 1's "only when several acts are checked". The vectors keep session 1's reading (encoding 3, section 7: "A checker handed several acts reads them as the acts a verifier holds"): one act handed alone gets no E23 or E25 note. Question 2.
- Encoding 3's E17 says a resolving update's `previous` names the shared act; draft 26's 5.7.1 asks for the signer's own previous act within the agreement. Question 1.
- His words "(Which needs to be in the header)" place K9's socket in the header (Development's, the MICS's form); item 15 puts it in the Terms payload, key 20. Question 14.

### Questions, one batch, those that change an answer first

1. **A resolving update's `previous`** (E17 against 5.7.1). Draft 26: the signer's last act in the agreement; E17: the shared act, which forks the signer's own line once she has acted after it. Grammar cases G 22, 27 and line 75 follow 5.7.1; the checker's V 43 follows E17 (pass either way). *Lean:* draft 26; E17 to be corrected, V 43's bytes then written again.
2. **One act handed alone: the E23 and E25 notes.** Kept as session 1 had it (none); item 9's wording here would add a 5.2.2 note to every single-act Terms vector (about fifteen answers). *Lean:* keep, several acts only.
3. **An update not shown at the keeper: is the condition asked?** Evening 2 answers **not shown**, 5.5.1(a), and does not ask K4; 5.5.7(c) asks the cMIP "on the assents the keepers show". *Lean:* not asked: "an update not shown so is no update of that version".
4. **A resolving update's pin** (line 75): the tips it resolves read as no rivals of it under 5.5.1(b). *Lean:* as written; a sentence in 5.12.4.
5. **Line 61, second half**: v2 names no role at that position; no K5 to ask. *Lean:* not shown.
6. **Line 64**: a power for a filling's holder from her own K7 grant, K3 reading it, `under` while v1 is replaced. *Lean:* shown, G acting under v1 before v2 passes its gate.
7. **Lines 58 to 60**: a cMIP's declared needs, "in the form Development fixes". *Lean:* wait for Development, or a stand-in "declared needs" table.
8. **G 89, 90, 98**: data asked of a report: wait for the MICS (as now) or retire with the leg cases. *Lean:* wait.
9. **Lines 9, 32, 36**: Identity tables (a key change, a witness act) and `pieces` for the format. *Lean:* add them with Identity's stand-ins in a later session.
10. **The word for Terms that pass when asked `act`** (lines 7, 8): "shown". *Lean:* keep.
11. **The rule named on a keeper's "not shown"**: 5.8.3, and 5.5.1(a) for an update. *Lean:* keep.
12. **G 4's substitute acts** (A's note for A's second assent): *lean* yes. **G 58** retired rather than changed: *lean* retire.
13. **Line 55's rule** (disagreement and contradiction both): 5.8.3, both reasons given. **Line 53**: no word for the reader's relay. **Lines 78, 79**: the reader's answers beside the Terms'. *Lean:* as written.
14. **K9's socket "in the header"** (his 00:00) against key 20 in the payload (item 15). *Lean:* key 20 now; it moves when the header's form is the MICS's.
15. **The format: a position for questions about a spot** (`fillings` carries it in `limits`). *Lean:* a slot of its own in `question`.
16. **`TEXT`'s files** (carried from session 1, question 6). *Lean:* unchanged.

## Vectors on the form pass

*30 November 2026, by a session under the codemeister of MOR (Machine, allegedly, narrow hat). A record of work, not a decision: every answer is read from the texts and quoted beside it; every reading is the codemeister's session's, to check.*

**The wish**, quoted from `docs/decisions.md` on main, "Current wish": "We need to change the current wish to updating the core after the findings" (Nobody, allegedly, 26 November 2026, 16:46). **His warning**, from the ledger ("“Not to be used bare”, bigger in the prompts", pull request 380): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". **His words** (`docs/lead/principles.md`): "Nothing is ever updated, it’s new acts."

**In plain words.** Every vector of draft 26 is brought to the text as it stands at df056f6d (draft 26 after the form pass and the lead's answers to P15; encoding 3 with the codemeister's bytes, pull request 516). What the impact sheet on the form pass (`docs/code/impact-form-pass.md`, branch `claude/agreements-impact-sheet-4czo79`) marked kept was written again under the present spec hash; what it marked rewritten was written again as its row says; what it marked retired, or waiting for Money draft 15, was moved to `retired/` and `waiting/`, copied whole with its rule quoted. Then the new vectors: the checker's for encoding 3's new keys, nine reference examples (Y1 to Y9), and grammar vectors for the rules that had none. No verifier code was written. Verifier 2's vectors did not move.

**The ground** (traced). Draft 26 at df056f6d: plain sha256 `62bf3960…311a`, as the prompt gives; copied unchanged to `docs/agreements-from-scratch/draft-26.md`. `SPEC_DRAFT_26` set to E2's value `ef76c34a…928e` in the builder (the grammar builder takes it from there); `spec_draft_26_is_the_file` passes, so E2's value is the file's.

**The base** (traced). This work stands on `claude/draft-26-vectors-encoding-3-mlnijn` at 2cff1a12 (pull request 341, open against `claude/verifier-3`), whose files the sheet's part B, section 7, marks. The prompt's `core/tests/agreements_26_grammar.rs` does not exist on any branch read: the grammar file is checked by `core/tests/agreements_26_vectors.rs`.

### The counts, by part (counted, from the files)

| | kept | rewritten | retired | waiting | new |
|---|---|---|---|---|---|
| Checker cases (stage one and the encoding-3 branch: 39) | 22 | 9 | 8 | 0 | |
| Checker cases, part 3 (encoding 3's new bytes) | | | | | 49 |
| Reference payloads (X: 10 entries) | 6 | 0 | 4 | 0 | |
| Reference payloads, Y1 to Y9 | | | | | 9 |
| `sets.json` (5 cases) | 0 | 0 | 5 | 0 | |
| Verifier 2's records (`retired.json` 13, `grammar-retired.json` 13), quoted again | 1 | 25 | | | |
| Grammar cases of 2cff1a12 (193), as written | 19 | 74 | 89 | 12 | |
| Grammar cases, part 5 (rules with no vector) | | | | | 47 |

The 74 grammar cases rewritten: 43 answers rewritten (story kept), 28 story and answer rewritten, 2 stories rewritten (answer kept), and case 10, whose answer is retired and whose story is written again. Two more stories whose answers are retired (cases 80 and 182) are written again among part 5's cases, so `grammar.json` holds 142 cases: 93 carried, 49 new. Of the 89 retired, 86 are retired whole and 3 are answers only. The grammar file's old `waiting` list (24 entries) is retired with them. `valid.json` holds 19 cases, `invalid.json` 61 (41 rejected, 17 invalid, 3 not this encoding).

**The marks applied** (traced): "valid, by default", naming the default (the lead's answer 7), in every completion by default; two counter signatures in one name, "shown" (cancelled), its reason rewritten (answer 8, case 114); the note on unheld words names 5.2.5 (the codemeister's answer to B's question 12); updates retired, not retold; the author's second assent retired as a story (X6, the author's).

### Where an answer differs from the sheet's prediction (one line each)

- Checker, key 20 beside key 8: **pass** (the sheet: rejected, E4; encoding 3 now writes key 20).
- Checker, key 20 without key 8: **rejected, E19** (the sheet: E4).
- Checker, key 20's cMIP not a fingerprint: **invalid, 5.2.1** (the sheet: E4).
- Checker, key 20 not a socket: **rejected, E7** (the sheet: E4).
- Checker, a first act naming an earlier root under key 1: **rejected, E4** (the sheet gives E19 while key 1 stands, E4 once retired; it is retired).
- Grammar 39: **valid, by default** (the sheet names 5.7.2 and leaves the word; the completion needs only A's Terms act, no tip).
- Grammar 44: **valid, by default** (the sheet ties the completion to the resolve; Y's one party's assent is the Terms act).
- Grammar 56: **shown, 5.6.1(a)** (the sheet: Y not complete; D is complete with G's assent, so G's assent for A counts).
- Grammar 181: **valid, by default**, the old keeper's unreachable where evidence beside it (the sheet: unchecked; 5.13.2 makes it evidence).

Inferred rows of the sheet that the text confirms as predicted: 1, 2, 5, 6, 35, 36, 37, 42, 43, 46, 49, 50, 52, 53, 58, 160, 172 (traced against the quoted sentences).

### Y1 to Y9: the checker's answer, the act handed alone (traced)

| | Answer | Rule | Payload sha256 (first 16) |
|---|---|---|---|
| Y1 | pass | | `b72b8ad37125ca3f` |
| Y2 | rejected | E19 (key 20 without key 8) | `32ca39d0ef1a7ee0` |
| Y3 | pass | | `8cef155305ff0b63` |
| Y4 | pass | | `5e4e5d59464b116f` |
| Y5 | pass (no note alone; with other acts not holding `test:terms-1`, a note naming 5.2.4) | | `7e615fbde2852e15` |
| Y6 | rejected | E20 (`role` on a counter signature) | `9f4cb01c3d349a62` |
| Y7 | rejected | E18 (`test:root-a` closed and relied on) | `a478eaa5c6b17b68` |
| Y8 | rejected | E18 (the stand-in twice) | `83218aede545e50c` |
| Y9 | rejected | E4 (key 10, retired) | `1f8b6f5e8b0d4152` |

### Stand-ins, each labelled in its case

A keeper's fetch answer (`answers` and what it `holds`, or `cannot be reached`, a held copy shown as `evidence`); an anchoring to a clock (`anchorings`); the stubs K1 (met or not met; no part; a payment-side cMIP in its parameters, §3.1), K2, K3, K4 (the ending condition), K5 (a filling by an assent naming its role), K7 (a note; a kind that would dissolve), K9; a cMIP's declared needs (5.8.4); an identity's key change (5.2.5); a keeper's identifier, the operator's identity hash (E6).

### No vector, because no text settles it

- `amount` written `[]`: E19 (`amount`'s form) or E18 (an empty list).
- 5.10.7, a power a filling's holder gives "in an act of her own": which `under` the act made for her names, and how her act names "the power's sort", have no bytes.
- Two attempts to dissolve signed by the same signers in opposite orders of their own sequences (each `prev` a knot): 5.5.5's test then reads each as shown after the other. The vectors use attempts signed by different people.

### The checks (counted unless marked)

- `cargo test -p mor-core --locked`: 35 runs, 573 passed, 0 failed, 1 ignored (`verifier2_export`); 574 before, less `sets_follow_the_recipe`, retired. Verifier 2's own tests (`core/src/agreements_new`) untouched.
- `gen_vectors_26` run twice: every file the same bytes (sha256 of each, compared).
- `gen_vectors`, then `git diff --exit-code core/vectors/agreements-new`: clean.
- Every `decides` and `says` sentence, 713 of them, found word for word by script in draft 26 or encoding 3 at df056f6d (or what-stands-now on main, for a retirement); 2 more quote Text draft 11, as before. The builder also refuses to write a grammar case whose draft 26 quotation is not in the file.
- A scan of the changed files: no personal name, no "/Users/", no server or onion address, no port, no key but labelled test stand-ins (the hexadecimal strings are spec hashes, act ids and test content keys).

### Questions, one batch, those that change an answer first

1. **Encoding 3 names two rules for the words note.** E25 says "a note naming 5.2.5"; its section 9, step 8, and "One fault, one rule" still say 5.2.2. Written 5.2.5, as draft 26's case 2 and the codemeister's answer say. *Lean:* the scribe brings step 8 and "One fault, one rule" to 5.2.5.
2. **Y2: "Y1 without the keepers".** Read as written, Y1 less key 8 and still carrying key 20: rejected, E19. If the keepers' socket goes with them: pass. *Lean:* as written; it is the trap a stranger should see.
3. **Stories kept by the marks that still hold an update.** Case 58 (D2, an update of D), 163 (v2a, v2b) and 168 (v2) carry Terms keys 0 and 1, so those acts are rejected (E4). The answers given hold (58: shown, 5.6.1(b); 163: not shown, 5.12.7; 168: shown, 5.13.4). *Lean:* retire 58 as a story ("updates are retired, not retold": its point was an update ending a power); write 163 and 168 again without versions.
4. **Cases 38 to 44: A's line forks by two later assents to her own Terms**, the author's second assent the codemeister retired as a story. The marks keep them. *Lean:* write the tips again as notes (K7), the answers unchanged.
5. **Cases 156 and 157: Terms that state a clock.** Draft 26 makes them provisional until anchored, nothing counting under them; an anchoring of v1 was added to the clock's stand-in so the K1 answer (valid, not valid, per clock) stands. Without it the answer is not shown, "not yet anchored". *Lean:* as written.
6. **Two attempts ordered both ways by their signers' own sequences** (above): fork, or each later? *Lean:* fork; a sentence in 5.5.5 for the scribe.
7. **5.6.1(c): two answers.** An act that dissolves X counts in C's name "as that" (shown), and as Terms only in its own signers' names (not shown, in `also`). *Lean:* as written.
8. **The word for a dissolved agreement.** §3.6 lists "not dissolved"; "dissolved" is written `shown`, the reason "dissolved". *Lean:* as written.
9. **`amount` written `[]`** (no vector). *Lean:* E19, the rule of `amount`'s form.
10. **5.10.7's own act** (no vector). *Lean:* to the scribe: the bytes of a power given by a filling's holder.
11. **Stage one's invalid 8 and 9**: A's act after her Terms act is written as a contest, not an assent (the author's second assent). Marked kept, the answer unchanged. *Lean:* as written.
12. **This pull request carries pull request 341's commits** (the encoding-3 branch), on which it stands. *Lean:* merge 341 first, or this in its place.

## Re-signed on P17

*30 November 2026, by a session under the codemeister of MOR (Machine, allegedly, narrow hat). A record of work, not a decision: every reading is the codemeister's session's, to check.*

**The wish**, quoted from `docs/decisions.md` on main, "Current wish": "We need to change the current wish to updating the core after the findings" (Nobody, allegedly, 26 November 2026, 16:46). **His warning**, from the ledger ("“Not to be used bare”, bigger in the prompts", pull request 380): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP".

**In plain words.** The scribe's session P17 changed draft 26's wording, and with it the spec hash every act carries. So every act of draft 26 was signed again under the new spec hash, and a script checked that every answer stayed where it was. One change was asked on purpose: since P16 and P17, §3.6 lists "dissolved" as an answer of its own, so the two cases that wrote it as `shown` now write it `dissolved` (the codemeister's addition, on the MOR lead's answer 8 of 30 November, `docs/lead/notes/2026-11-30-answers-impact-sheet.md`, pull request 520; the lead's, to check). Nothing else moved.

**The ground** (traced). Draft 26 at 927ac990 (branch `claude/draft-26-outline-vbtvu7`): plain sha256 `f116472d…be75`, as the prompt gives; copied unchanged to `docs/agreements-from-scratch/draft-26.md`. `SPEC_DRAFT_26` set to encoding 3's E2 value at 927ac990, `ff4f4700…5d39`, in `core/examples/support/agreements_26.rs` (the grammar builder takes it from there: one constant serves both builders); `spec_draft_26_is_the_file` passes. The spec block in the files and the files' `about` lines now name 927ac990; the README's "Which texts" says so, and that the vectors were first written at df056f6d.

### The counts (counted, by script)

- Cases compared: **237** (`valid.json` 19, `invalid.json` 61, `grammar.json` 142, `reference-payloads.json` 15). Every act id mapped by its label, one to one in every case: 770 acts, 605 re-signed (new id), 165 unchanged, every one a Text act (signed under Text's spec hash, not draft 26's).
- Answers unchanged: **235**.
- Moved by answer 8: **2**. Moved otherwise: **0**.
- Every field but bytes and ids unchanged: 232 cases (the 3 below re-quoted, the 2 moved).

### Moved by answer 8 (the word only; rule, qualifier and reason as before)

Quoted for it, added to both cases' `decides`: draft 26, §3.6, **Answers**: "a verifier's answer is one of: **shown**, **not shown**, **unchecked**, **invalid**, **valid** or **not valid** (below); **fork** (of competing acts) (§3.3); and, of an agreement, dissolved or not dissolved (§3.3), where 5.5.3 gives it."

- Grammar 98, "5.5.3: the ending condition valid by default, and the K1 stub answers every obligation met: X dissolved": old **shown**, 5.5.3, as shown; new **dissolved**, 5.5.3, as shown.
- Grammar 103, "five 2b (form pass): the old agreement, closed by a pointer …; X dissolved": old **shown**, 5.5.3, as shown; new **dissolved**, 5.5.3, as shown (its `also`, valid, 5.5.4, unchanged).

No case wrote "not dissolved" as anything but its own word (grammar 99, 102 and 125 already answer **not dissolved**). Cases answering `not shown` or `unchecked` about a dissolution (100, 101, 128) are those words, not "not dissolved", and did not move. The `asks` entry for `dissolved` and the file's `words` line now name `dissolved`.

### Re-quoted (P17's wording; the rule decides each case the same way)

- Grammar 112 and 113, draft 26, 5.6.4, now: "Where an act counts in a name through `for` only through Terms whose agreement is dissolved (5.5.3), it counts if it was made before the agreement was dissolved, and not if it was made after, the dissolution standing where 5.5.3 says (**Where a dissolution stands**)." The clause P17 added points to 5.5.3's **Where a dissolution stands**, which stood word for word at df056f6d; in both cases the dissolving acts and the K1 stub give no later ground, so 112 (made after) stays **not shown** and 113 (made before) stays **shown**.
- Invalid 10, draft 26, §4.4, case 2, now: "under §5.2: the body's words, then the cMIP of the body's socket, of `completion`, of `condition`, and of each power's socket, in the order of `powers`, and of the keepers' socket, not named by fingerprint; then the act `body` names, held and not a Text act." The act carries no key 20 (decoded: keys 2, 3, 4, 6, 19), so the added step finds nothing; **invalid, 5.2.2** stands.

Every `decides` sentence of the files the builder writes, 545 of them, is found word for word in draft 26 or encoding 3 at 927ac990 (2 more quote Text draft 11, as before).

### §4.1's rejections (E18 to E20)

Every case resting on them gives the same rule as before: 23 checker cases (E18 8, E19 8, E20 7) and 4 reference payloads (Y2 E19, Y6 E20, Y7 E18, Y8 E18).

### Not changed

- The records written once (`retired/`, `waiting/`) are records ("Nothing is ever updated, it’s new acts."): their acts were signed under earlier spec hashes and are not signed again. Three of their quotations no longer stand word for word at 927ac990 (draft 26's Numbering list, now with 5.5.6; 5.6.4, twice); each already says "(draft 26 at df056f6d)".
- P17's "Listed, not changed" (encoding 3's section 4 opening, "cases 2 to 5 and 8; cases 6 and 7"; section 9, step 7, no line for case 8): no vector quotes either. The two grammar cases on a cMIP's declared needs name 5.8.4, as P17's item 5 now does.
- `reference-payloads.json`: no byte moved (payloads are before signing); its `about` still says "a checker of encoding 3 (at df056f6d)", true at 927ac990 too, P17 changing no byte, key or E-rule.

### The checks (counted)

- `cargo test -p mor-core --locked`: 35 runs, 573 passed, 0 failed, 1 ignored (`verifier2_export`), as before.
- `gen_vectors_26` run twice: every file it writes the same bytes (compared with `cmp`).
- `git diff --exit-code core/vectors/agreements-new core/src` against `claude/verifier-3`: clean.
- A scan of the changed lines: no personal name, no "/Users/", no server or onion address, no port, no key but labelled test stand-ins (the new 64-hex strings are the spec hash, the plain sha256, act ids and test signatures).
- Files changed beyond the spec hash, the draft-26.md copy, `core/vectors/agreements-26/` and this log: the builders' quotations (`agreements_26_checker.rs`, `agreements_26_grammar_new.rs`), the answer-8 word and its quotation (`agreements_26_grammar_new.rs`), and the commit named in the spec block and `about` lines (`agreements_26_checker.rs`, `agreements_26_grammar.rs`).

### Questions, one batch

1. **Question 8 above** (the word for a dissolved agreement) is settled by answer 8 as written here. *Lean:* mark it so.
2. **The "not dissolved" cases (99, 102, 125)** did not move, so they were not given §3.6's sentence. *Lean:* leave them; add it only if the codemeister wants every dissolution answer to quote §3.6.
3. **The commit named in `about` lines and the spec block** was brought to 927ac990, beyond the constant itself, since the old lines would misname the text the acts are signed under. *Lean:* keep; it is the spec hash's label.
4. **The three stale quotations in the records** (`retired/`, already marked "at df056f6d"). *Lean:* leave them; records are not written again.

## Vectors on P19

*2 December 2026, by a session under the codemeister of MOR (Machine, allegedly, narrow hat: bytes, code and vectors). A record of work, not a decision: every reading is the codemeister's session's, to check. Marks: **traced** (read in the text or the files and quoted), **counted** (by script, from the files), **inferred** (a reading).*

**The wish**, quoted from `docs/decisions.md` on main, "Current wish": "We need to change the current wish to updating the core after the findings" (Nobody, allegedly, 26 November 2026, 16:46). **His warning**, from the ledger ("“Not to be used bare”, bigger in the prompts", pull request 380): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". **The ledger's "No one acts in a person's name"** (1 and 2 December), its arrived-at line, the lead's reading, to check: "Only agreements are acted for, through `for` alone; `under` goes".

**In plain words.** The scribe's sessions P18 and P19 changed draft 26: `under` is gone, an act is made only for an agreement, never for a person, and a power may name an act type of another layer. The codemeister's bytes after P18 changed encoding 3 to match. So the vectors were brought along in two stages kept apart. Stage 1 signed every act again under the new spec hash and checked, by script, that no answer moved. Stage 2 then made the changes P18 and P19 ask for, each listed with its reason. No verifier code was written.

**The ground** (traced). Draft 26 at d6bc1337 (branch `claude/draft-26-outline-vbtvu7`): plain sha256 `976f7ffd8a153711ffc785ddb26ea64727c00d927434f9b55b88eb4cacf97778`, as the prompt gives; copied unchanged to `docs/agreements-from-scratch/draft-26.md` (312 lines, 79,113 bytes). `SPEC_DRAFT_26` set to encoding 3's E2 value at d6bc1337, `07d1fb0455d1fbe307d153f9c8d612cbd7caf584fcd959a72183faa1348f1456`; `spec_draft_26_is_the_file` passes, so E2's value is the file's. Read whole: `git diff 927ac990 d6bc1337` of draft 26 and encoding 3; the report's two lists "For the codemeister" (P19's items 1 to 5, P18's items 5 and 6); on main, `docs/lead/principles.md`, `docs/lead/what-stands-now.md` and "P18's nine" in `docs/lead/notes/2026-11-30-answers-p15.md`.

### Stage 1: the re-signing (counted, by script)

The script (outside the repository) reads the files before and after, maps every old act id to the new one by its label within its case, replaces ids by labels in every field, and compares each case's answer: for the checker, verdict, rule, cases of invalid and notes; for the grammar, the answer, `also` and the question; for the reference payloads, the answer handed alone. Its output:

```
cases compared: 237  only before: 0  only after: 0
acts mapped by label: 770  re-signed (new id): 605  unchanged id: 165
answers unchanged: 237  moved: 0
cases with another field changed (beyond bytes and ids): 65
  55 of them: a payload naming an act id held in no case (a Text act or a Terms act written for the case and not handed over), the payload's shape the same
  13 of them: `decides` only (below); 3 of these also name an act id held in no case
```

The 165 acts whose id did not move are Text acts signed under Text draft 11's spec hash before any act of draft 26 in their signer's sequence (inferred from the labels; none is signed under `SPEC_DRAFT_26`). No answer moved, so none is listed as not accepted.

**Brought to the wording at d6bc1337, the rule deciding each case the same way** (13 cases, 9 sentences; traced):

- Grammar "5.10.6, 5.10.2: the same acts: U's filling stands …" and "5.6.1(c): the same: N does not count in the name of U …": 5.10.6 now "No new agreement, no closing pointer, no act that would dissolve the agreement, and no fork of a known party's line reaches a filling in any way (5.12.3)". No fork is in either story; the filling stands, N counts in no name of U's.
- Grammar "5.14.1: a contest by B within X after A and B dissolve it", "5.14.1: a contest by U, X's spot cMIP not held", "5.14.1: a contest by U, whose filling … valid" and "v2 95 (form pass): a contest by a known party": 5.14.1 now "its signer or the agreement its `for` names (5.6.1(b))". Each contest is made in its signer's own name, with no `for`.
- Grammar "5.9.2: Terms carrying a price …": 5.9.2 now "It is held once, in the Terms". The answer is the price the Terms carry, held once; the new clause on other acts carrying it does not bear on it.
- Grammar "v2 57: an act with no `for` is made in its signer's own name only": 5.6.3 now "An act with no `for` is made in its signer's own name only." The sheet's quotation of the old sentence stays in `form_pass.sheet`, as the sheet's record, and no longer in `decides` (the builder now puts the sheet's quotation in `decides` only where draft 26 still holds it). The answer's reason still read "with no `for` and no `under`" at this stage; stage 2 rewrites it.
- Invalid "held: Terms whose body names a Statement held, with a role …": §4.4, case 2 now reads "then the act `body` names (5.2.2), and the act each power's pair names as a specification (5.2.6), in the order of `powers`, held and not a Text act." The Terms carry no power; 5.2.2 stands alone.
- Invalid "terms: a power of sort 4, `replaces` (retired)": E14 now quotes §4.1 as "a power's sort that is neither one of its words, nor a fingerprint among them, nor the pair that names another layer's act type". Sort 4 is still rejected, E14.
- Valid "held: Terms, with another Text act held …" and "held: Terms whose body names a private Text act …": §4.4, case 2 now "Where such an act is not held, or cannot be opened, there is no case: for `body`, the note of what is lacking names 5.2.5."; E25 now "The checker passes the act with a note naming 5.2.5 (draft 26, §4.4, case 2: "the note of what is lacking names 5.2.5") and the act lacking, …". The note names 5.2.5, as before.
- Valid "terms: two keepers (key 8) and, beside them, the keepers' socket …": §4.2, `keeper`, now "Beside them, a socket, the keepers' socket (task K9): …".

**Left for stage 2** (traced): the 25 grammar cases whose acts carry Statement key 5, `under`. Every act of theirs carrying key 5 is now **rejected** under E4 (encoding 3, section 2: "a Statement's key 5, `under` …, rejected under E4"), so no rule decides them as before. Their 16 sentences of draft 26 as P17 left it that P18 and P19 removed (`STALE_P17` in `agreements_26_grammar_form_pass.rs`, allowed only in a case whose acts carry key 5), and E24's key list naming key 5, stand unchanged in their `decides` at this stage; the builder's check of quotations makes that exception and no other.

**Other lines** (traced): the `spec` block and the files' `about` lines name d6bc1337 and P19; the README's "Which texts" says so. `quoted_before` of every case: unchanged.

**Stage 1's checks** (counted): `cargo test -p mor-core --locked`, 35 runs, 573 passed, 0 failed, 1 ignored (`verifier2_export`), as before. `gen_vectors_26` run twice: the six files it writes, the same bytes (`cmp`). `git diff --exit-code core/vectors/agreements-new core/src` against `claude/verifier-3`: clean. Quotations: 547 `decides` sentences, 519 found word for word at d6bc1337 (2 of them Text draft 11's, in its file); the 28 not found are the 25 cases' (17 distinct: the 16 of `STALE_P17` and E24's list).

### Stage 2: what P18 and P19 change (traced; counts counted)

Each move: the case, the old answer, the new answer, the rule, the sentence quoted. The word, the rule and the qualifier of an answer are named; "reason rewritten" means only the words of its reason changed.

**Written again without `under`** (P18's item 6: `for` named the agreement and `under` its Terms; each act's key 5 taken out, nothing else; ground: draft 26, 5.1.2, "An act is signed by an agreement x when its `for` names x, by its root; x's Terms, which that root names, are complete (5.4.1) and not dissolved (5.5.3), and give a power for acts of that kind, or of that type (§4.2); and the cMIP in that power's socket (K3), applied to the acts held, answers valid" and "The power is read from x's own Terms, and from no other Terms."):

- v2 49 (J's assent to Y for X, `signature_of`): shown, 5.1.2, as shown → shown, 5.1.2, as shown; reason rewritten ("its `for` names X by its root; X's Terms, which that root names, are complete … the power is read from X's own Terms"); the sheet's quotation of 5.1.2 as P17 left it stays in `form_pass.sheet` only.
- v2 50 (Y's completion, K2 asking A's and X's names): valid, 5.4.1, as shown, K2 named → the same; reason rewritten ("J's assent for X", no "under X").
- v2 51 (X2 with no power, J's act alone): not shown, 5.1.2, as shown → the same; 5.1.2 now "one act by each of them, its `for` naming x, x's Terms complete (5.4.1) and not dissolved (5.5.3)."
- v2 52 (J's and K's acts for X2): shown, 5.1.2, as shown → the same; the same sentence.
- "5.12.4, 5.12.5: two attempts to dissolve X resolved by a resolve made under X's power to resolve …": shown, 5.12.4 (also valid, 5.12.5, K3) → the same; reason rewritten; 5.12.4 now "its `for` naming the agreement by its root (5.1.2); with no such power, the fork stands."
- "5.12.6: C, who signed no act of N2's branch …": shown, 5.12.6, relied on, set aside → the same (the resolve in its story loses key 5); 5.12.6 now "(it names it, in `terms`, `for` or `relies_on`, or was made within or for an agreement of that branch), stands".
- "5.1.2: J's act for X, shown after the act that dissolves X …" (its name loses "under X"): not shown, 5.1.2, as shown → the same; reason rewritten ("its `for` names X by its root, and X's Terms, which that root names, are dissolved").
- "5.1.2 (E24): … the same `role`: one signing": shown, 5.1.2 → the same; E24 now "the keys 1 (`terms`), 2 (`kind`), 3 (`content`), 4 (`for`), 9 (`settlement`), 10 (`resolves`), 11 (`continues`) and 12 (`role`)".
- "5.1.2 (E24): … different roles (2 and 3)": not shown, 5.1.2 → the same; the same sentence.

Labels of the acts changed lose "under X". By script against stage 1's files (old ids mapped by label, ", under X" read as nothing): 221 cases compared, 217 answers unchanged, 4 moved, each the reason only (v2 49, v2 50, the 5.12.4 resolve, the dissolved 5.1.2 case).

**One reason more** (P18): v2 57, not shown, 5.6.3, none → the same; reason "Y is B's act, with no `for`: it counts in B's own name only, never in A's" (it read "with no `for` and no `under`"); 5.6.3: "An act with no `for` is made in its signer's own name only."

**Retired** to `retired/grammar-26-retired-p19.json` (16 cases, each copied whole from `grammar.json` at bf5b7c65, its answer as it stood; `write_records_p19.py` writes it once and checks each sentence word for word at d6bc1337):

- Where `for` named a person (15): v2 43 and v2 44 (a resolve made for A's line under D), v2 55, v2 56, v2 59 (G's assent to Y for A, under D), v2 118 and v2 119 (G's assent for B under Terms not held), line 22 and line 23 (G's assent and counter signature for A, under D), line 48 twice (G's assent for A, under D), evening 1 (M's assent to N for U, under the offer), and the three 5.6.4 cases (G's assent to Y for A, under D, made after, before, and with no order against D's dissolution). Ground: draft 26, §4.3, `for`: "the root of the agreement the act is made for: the agreement in whose name it counts, where §5.6 says so; never a signer."; 5.6.3: "An act with `for` is made for the agreement its `for` names, acting through the powers its Terms give (5.1.2), and counts only as 5.6.1(b) says: in that agreement's name, as its Terms say, and so in the names of the parties whose assents those Terms carry; never in its signer's own name, and never in the name of a person."; 5.6.1(b): "`for` names an agreement, never a person: no Terms give a power to act in a known party's own name."
- Resting on 5.10.7's holder-given power (P19's item 4): evening 1, of the fifteen above. 5.10.7 now reads: "Nothing changes what a filling has except an assent its holder signs in their own name (5.6.1(a)), to Terms of a new agreement." and "A verifier MUST name, with each filling, the Terms its proof names, and each later act that changes what it has, with the holder's own assent it rests on." No other live vector rested on it (counted: the one case naming 5.10.7 in `tests`).
- v2 54 (J's assent for X3 `under` Y3, Terms of another agreement): `for` named the agreement, but `under` named other Terms, so neither branch of the prompt fits; retired, its point having no bytes now. Ground: draft 26, §1: "One field is no longer given: `under`, which a Statement carried beside `for`; an act made for an agreement carries `for` alone, and the power is read from that agreement's own Terms (§4.3, 5.1.2)."; 5.1.2: "The power is read from x's own Terms, and from no other Terms." (question 5).

The old builders still build these stories (the 193 cases of 2cff1a12); the form pass no longer writes them, and the grammar writer now refuses any case whose Statement carries key 5 or a `for` not naming an agreement. The stage-1 exception for their quotations (`STALE_P17`) is gone.

**New checker cases** (14; each answer quoted in `decides`; encoding 3 at d6bc1337 unless draft 26 is named):

| Case | Answer |
|---|---|
| B's assent carrying key 5, `under`, alone | rejected, E4 |
| B's assent for X, `[2, root]`, with key 5 naming X's Terms (as before P18) | rejected, E4 (one fault: key 5) |
| B's assent for X, `for` `[2, root]` | pass |
| B's assent whose `for` is `[0, A]` | rejected, E11 |
| Terms, one power, its sort the pair `[spec, 7]`, handed alone | pass |
| … a pair of three items | rejected, E14 |
| … a pair whose first item is 31 bytes | rejected, E14 |
| … a pair whose second item is text | rejected, E14 |
| … a pair whose `spec` is `SPEC_DRAFT_26` | rejected, E28 |
| held: the pair's `spec` not held, the words held | pass, a note naming §4.2 (E28) |
| held: the pair's `spec` a private Text act held without its key | pass, a note naming §4.2 (E28) |
| held: the pair's `spec` a Text act held | pass |
| held: the pair's `spec` a Statement held, opened, not a Text act | invalid, 5.2.6 (draft 26, 5.2.6 and §4.4, case 2) |
| held: `body` and the pair's `spec` both a Statement held | invalid, 5.2.2 then 5.2.6, named 5.2.2 (§4.4, case 2's order) |

5.2.6 is quoted from draft 26, not encoding 3 (E28 still reads "This text writes nothing for it"; another session writes encoding 3's lines on it). The pair-held "not opened" case is beyond the prompt's list; E28 gives it in the same sentence as "not held".

**New grammar cases** (4; the other layer's act is a stand-in table entry, `layers.stand_ins`, "an act of another layer": its `spec`, `type` 7, `for` `[2, X]`, signer G, never bytes of that layer; X: Terms by A naming A and B, B's assent held, no keeper):

- X's power, its sort the pair naming that `spec` and type 7, K3 stub listing G; `counts_in_name` [B, the act]: **shown**, 5.6.1(b), as shown, naming B; also **valid**, 5.6.1(b), the K3 stub named (draft 26, §4's opening; §4.2, `powers`; 5.6.1(b); 5.6.3; §3.6, *A task's output*).
- The same; `signature_of` [the act]: **shown**, 5.1.2, as shown, naming X; also valid (5.1.2: "an act of another layer is x's only under a power").
- X with no power; `counts_in_name`: **not valid**, 5.6.1(b), naming X's Terms, reason "these Terms give no power for an act of this type" (5.6.1(b); §3.6).
- X whose one power's pair names type 8; the act of type 7: the same answer.

Qualifier "none" on the two **not valid** answers is this session's reading (question 1). Not written, the text not settling it: the answer where such a power exists and its K3 cMIP answers no (question 4); `signature_of` where X gives no power of the type (question 4).

**The reference examples Z1 to Z7** (payloads before signing; the answer of a checker handed the act alone, signed as `signed_by` says):

| | Payload | Answer | Payload sha256 (first 16) |
|---|---|---|---|
| Z1 | Y1 and one power: `[[H(test:spec-other), 7], [H(test:cmip-k3), null]]` | pass | `1760e58ae39cf803` |
| Z2 | Z1, the pair's `spec` `SPEC_DRAFT_26` | rejected, E28 | `2380aa23abce4a92` |
| Z3 | Z1, the pair `[spec, 7, 0]` | rejected, E14 | `b943eafdbfaafa71` |
| Z4 | Y1 and one power: `[H(test:cmip-k7), [H(test:cmip-k3), null]]` | pass | `c04a87fe51268384` |
| Z5 | Y5 and `for` `[2, H(test:root-a)]` | pass | `25963a37390c6352` |
| Z6 | Z5, `for` `[0, H(test:ben)]` | rejected, E11 | `96e795af3209456a` |
| Z7 | Z5 and key 5, `H(test:terms-1)` | rejected, E4 | `0c45b15f342bdcd1` |

Z5 to Z7 are written on Y5, an assent, as the codemeister corrected them (his first examples, on Y6, a counter signature carrying `role`, are not written: E20 rejects Y6 before `for` or `under` is reached). The text lets an assent carry `for`: §4.3 gives `for` with no kind named, and §4.1's table lists the fields a Statement of one kind does not carry ("`resolves` or `continues` on a Statement of another kind than `resolve`; `role` on a Statement of another kind than `assent`"), not `for`; 5.1.2 has an agreement with no power sign by "one act by each of them, its `for` naming x". So the kind is the assent (inferred from those sentences). Z6 and Z7 each carry one fault (decoded by script: Z6's only change from Z5 is key 4's first item, 0; Z7's only change is key 5).

### The counts (counted, from the files)

| | before stage 2 | rewritten | retired | new | after |
|---|---|---|---|---|---|
| `valid.json` | 19 | 0 | 0 | 5 | 24 |
| `invalid.json` | 61 | 0 | 0 | 9 | 70 |
| `grammar.json` | 142 | 10 (9 stories, 1 reason) | 16 | 4 | 130 |
| `reference-payloads.json` | 15 | 0 | 0 | 7 | 22 |

In all: 10 rewritten, 16 retired, 25 new.

### The checks (counted unless marked)

- `cargo test -p mor-core --locked`: 35 runs, 573 passed, 0 failed, 1 ignored (`verifier2_export`), after each stage; verifier 2's own tests unchanged.
- `gen_vectors_26` run twice after stage 2: the six files it writes, the same bytes (`cmp`).
- `git diff --exit-code core/vectors/agreements-new core/src` against `claude/verifier-3`: clean.
- Every `decides` sentence in the live files, 567 of them, found word for word by script in draft 26 or encoding 3 at d6bc1337 (2 quote Text draft 11, in its file). The builder also refuses a draft-26 quotation it does not find; the record script checks its own.
- A scan of the changed lines and files: no personal name, no "/Users/", no server or onion address, no port, no key but labelled test stand-ins (the 64-hex strings are the spec hash, the plain sha256, act ids, test signatures and SHA-256 of test labels).
- Files changed: the builders (`agreements_26.rs`, `agreements_26_checker.rs`, `agreements_26_grammar.rs`, `_form_pass.rs`, `_new.rs`, `_v2.rs`), `core/vectors/agreements-26/` (the four written files, the README, the new record and its script), the draft-26.md copy, this log. Nothing else.

### Questions, one batch, those that change an answer first

1. **The qualifier of "not valid" for an act of another layer when the Terms give no power of its type** (two new grammar cases). Written **none**: the answer rests on the Terms' own `powers`, not on other acts held. §3.6 says a check resting on acts held is "as shown". *Lean:* none; "as shown" if the codemeister reads the Terms act as an act held.
2. **The note when a pair's `spec` is not held or not opened** names §4.2 now (E28 at d6bc1337). The MOR lead's answer 3 to P19's nine puts a clause in 5.2.6 ("unchecked as to it, with a note of what is lacking, as 5.2.5 says of the words"), not yet in draft 26. *Lean:* §4.2 until draft 26 carries the clause; then 5.2.6, re-signed with it.
3. **5.2.6 in the checker**: two cases give **invalid, 5.2.6** from draft 26 while encoding 3 has no step for it. *Lean:* as written; encoding 3's step 7.1 to put it after E25, in the order of `powers`.
4. **Not written, the text not settling it**: (a) an act of another layer under a power of its type whose K3 cMIP answers no: "not valid", naming the cMIP (§3.6), or "not shown" as a Statement's would be? (b) `signature_of` for such an act where the Terms give no power of its type: 5.1.2 says "it is not x's", with no word. *Lean:* (a) not valid, naming the K3 cMIP; (b) not valid, naming the Terms, as 5.6.1(b) says for its name. For the scribe.
5. **v2 54 retired, not written again**: its `under` named Terms of another agreement than `for`'s; without `under` the act cannot name other Terms. *Lean:* as done.
6. **Rules now with no live vector**: 5.6.4 (its three cases retired), 5.12.5's resolve for a forked line, 5.6.1(b)'s fallback acts counting "in its signer's name as their signature of the agreement's act". Each can be written with `for` naming a delegation agreement D by its root (5.12.5 now says so). *Lean:* write them in the next vectors pass, not as rewrites of the retired stories.
7. **Z5 to Z7 on an assent**: the reading that an assent may carry `for` (§4.3, §4.1's table, 5.1.2) is this session's. *Lean:* as written; if the codemeister wants a kind that is never itself an agreement's signing, a K7 note would do.
8. **Stub parameters in the form `[0, signer]`**: the K2 stub's parameters (v2 50, the offers) still list names as `[0, signer]` and `[2, root]`. They are a cMIP's parameters (E7), not `for`, and the new guard ignores them. *Lean:* leave them; a stub's own form.

## Vectors on P20

*8 December 2026, by a session under the codemeister of MOR (Machine, allegedly, narrow hat: bytes, code and vectors). A record of work, not a decision: every reading is the codemeister's session's, to check. Marks: **traced** (read in the text or the files and quoted), **counted** (by script, from the files), **inferred** (a reading).*

**The wish**, quoted from `docs/decisions.md` on main, "Current wish": "We need to change the current wish to updating the core after the findings" (Nobody, allegedly, 26 November 2026, 16:46). **His warning**, from the ledger ("“Not to be used bare”, bigger in the prompts", pull request 380): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". **The ledger's "No clock on MOR: there is anchoring"** (2 December), his line: "No such thing as a clock on MOR. There is anchoring."

**In plain words.** The scribe's session P20 rewrote draft 26 without the word "clock" (an act is anchored, through the anchoring task and the Module the Terms name), moved the note for a power's pair whose specification is not held to rule 5.2.6, and wrote in answers the MOR lead had already given. Every act carries the draft's spec hash, so every act was signed again. Stage 1 did only that, and a script compared every answer before and after: three kinds of move were expected and nothing else moved. Stage 2 then wrote the vectors still owed. No verifier code was written.

**The ground** (traced). Draft 26 at 6c4d9125 (branch `claude/draft-26-outline-vbtvu7`, the file as at P20's 3d887056): plain sha256 `44af221f50a943ed26e0f3a9c5ba4778bb21ae1521779d9ff58389cfb4745b56`, as the prompt gives; copied unchanged to `docs/agreements-from-scratch/draft-26.md` (311 lines, 82,327 bytes). `SPEC_DRAFT_26` set to encoding 3's E2 value at 6c4d9125, `7ddb3b1111b6beb6fc3ecc0c54a0ac291d7b7aa836670f67eb318d4cb5eb879a`; `spec_draft_26_is_the_file` passes, so E2's value is the file's. Read whole: `git diff d6bc1337 6c4d9125` of draft 26 and encoding 3; the report's "For the codemeister" after P20 (items 1 to 6); on main, `docs/lead/principles.md`, `docs/lead/what-stands-now.md`, and the lead's notes `2026-11-30-answers-impact-sheet.md`, `2026-11-30-answers-p15.md`, `2026-12-08-answers-evening-of-2-december.md` and `2026-12-08-ground-for-the-three-passes.md`. Every line of those notes cited below is the lead's reading, to check. The base: `claude/verifier-3` at 6f9e8565.

### Stage 1: the re-signing (counted, by script)

Before anything changed, every case's answer was saved (name, word, rule, qualifier, reason, notes, who it names, `also`, the question; for the checker verdict, rule, cases and notes; for the reference payloads the answer alone), with no bytes, ids, hashes or signatures: every 64-hex string replaced by its label within its case. Then draft 26 was copied, the constant set, the builders brought to the text's words, and `gen_vectors_26` run. The script (outside the repository) maps old ids to new by label and sorts every difference. Its output:

```
cases compared: 246  only before: 0  only after: 0
  (valid.json 24, invalid.json 70, grammar.json 130, reference-payloads.json 22)
case names changed (the word clock only, and "§4.2" to "5.2.6" in two): 9
answers unchanged: 236
moved by a (the note for a pair's spec: §4.2 -> 5.2.6): 2
moved by b (per clock -> as anchored; clock -> anchoring): 8
moved by c (5.6.4): 0
moved otherwise: 0
acts mapped by label: 690  re-signed (new id): 556  unchanged id: 134
```

The 134 acts whose id did not move are Text acts, signed under Text draft 11's spec hash (inferred from the labels, as on P19). Two reference payloads moved bytes, neither its answer: X3, whose stand-in identifier under key 9 is the SHA-256 of its label, now `test:anchoring-1` (was `test:clock-1`); and Z2, whose pair's `spec` is `SPEC_DRAFT_26` itself.

**a. The note for a pair's `spec` not held, or not opened: §4.2 to 5.2.6** (2 cases; traced). Encoding 3's E28 now: "the act passes, with a note, **unchecked**, naming 5.2.6 and the 32 bytes of `spec`"; draft 26, 5.2.6: "Where it is not held, or cannot be opened, the Terms are **unchecked** as to it, with a note of what is lacking, as 5.2.5 says of the words."
- Valid, "held: Terms whose power's pair names in `spec` an act not held, its words held beside them": pass, note §4.2 → pass, note 5.2.6.
- Valid, "held: Terms whose power's pair names in `spec` a private Text act held without its key": pass, note §4.2 → pass, note 5.2.6.

**b. "per clock" to "as anchored", the clock to the anchoring: the word only** (8 cases; traced). Draft 26, §3.6: "or **per anchoring**, with the anchoring named (§5.8), written **as anchored** where it is the anchoring the Terms name." The qualifier moved in five; in three only the reason's or a label's word.
- "5.5.5: X names anchoring T; N1 anchored before N2: the anchoring orders them, no fork; N2 dissolves nothing": not shown, 5.5.5, per clock → not shown, 5.5.5, as anchored.
- "5.8.5: Terms that state anchoring T, no anchoring of them held": not shown, 5.8.5, per clock, "not yet anchored" → not shown, 5.8.5, as anchored, the same reason.
- "5.8.5: Terms that state anchoring T, anchored to it": shown, 5.8.5, per clock → shown, 5.8.5, as anchored.
- Line 66 (the K1 stub answers the obligation toward C met): valid, 5.5.3, per clock → valid, 5.5.3, as anchored; and see "Found otherwise" below.
- Line 67 (the same, not met): not valid, 5.5.3, per clock → not valid, 5.5.3, as anchored; and see below.
- Line 68 (the body's cMIP not held): unchecked, 5.5.3, none, unchanged; only the label of the act asked about ("v1, an anchoring, …").
- "5.8.4: … that it needs an anchoring; X names none": invalid, 5.8.4, its reason "… declares it needs: an anchoring".
- "5.8.4: … X names one: no case": shown, 5.8.4, its reason "… an anchoring (key 9)".

The stand-in table is `layers.anchorings` (was `layers.clocks`), each entry's identifier under `anchoring` (was `clock`), its stand-in "anchoring T (test)"; the stubs' and the questions' descriptions say "as anchored to the anchoring the Terms name"; the file's `words` line lists **as anchored**; the code's `tk::CLOCK` is `tk::ANCHORING` (key 9, unchanged).

**c. 5.6.4** (0 cases; traced). Its three cases were retired on P19 (`retired/grammar-26-retired-p19.json`), so no live case rests on it: nothing could move. Its new answers are written in stage 2.

**Found otherwise, and not made** (2 cases; traced; marked). Draft 26, §3.6, *A task's output*, now: "A verifier answers it **met** or **not met** where it asks whether an obligation is met, as it answers **dissolved** or **not dissolved** of the agreement, and **valid** or **not valid** for every other check under a socket". Lines 66 and 67 ask `obligation_met`, so the text now gives them **met** and **not met**. That move is none of a, b or c, so it is not made: their word stays **valid** and **not valid**, §3.6's sentence as P19 left it stays in their `decides` (the one sentence not found at 6c4d9125, below), and each carries `for_the_codemeister`, naming the word the text now gives (old valid, 5.5.3 → would be met, 5.5.3, as anchored; old not valid → would be not met). Question 1.

**4. Brought to the wording at 6c4d9125, the rule deciding each case the same way** (19 sentences in 52 places; traced):
- Draft 26, §4.4, case 2: "Where such an act is not held, or cannot be opened, there is no case: the note of what is lacking names 5.2.5 for `body`, 5.2.6 for a pair's specification." Two valid cases (the words not held; a private words act): the note still names 5.2.5.
- Encoding 3, E6: "of a keeper or of an anchoring is `hash`. Anything else is rejected, under E6." Two cases (a keeper's stand-in identifier; one of 31 bytes): pass, and rejected, E6, as before.
- Encoding 3, E28: "… naming 5.2.6 and the 32 bytes of `spec`, … as E25 and E27 give theirs (5.2.6: … ; §4.4, case 2: …)." The two cases of a.
- Draft 26, 5.2.6, now ending "(§4.4, case 2)" before the new clause on an invalid Text act: three cases (a Text act held: nothing found; a Statement held: invalid, 5.2.6; both `body` and the pair a Statement: invalid, 5.2.2 then 5.2.6). The Text act held is valid under Text's own rules, so the new clause finds nothing in the first.
- Encoding 3, "One fault, one rule": "E6 for a keeper and an anchoring (key 8's form: a list of identifiers, section 4)". Two invalid cases, E6 as before.
- Draft 26, §3.6, *A task's output*: "A verifier answers it ... **valid** or **not valid** for every other check under a socket, naming that cMIP, or, where the socket is empty, the default these grammar rules give it, with the words "by default", and the ground the check gives". Ten grammar cases (completion by K2 or by default: v2 1, 9, 10, 14, 35, lines 13 to 15; a spot still taking identities, K5: v2 72; a power's K3 cMIP: the 5.6.1(b) case), none asking whether an obligation is met. In v2 72 the sheet's own quotation of the old sentence is no longer in `decides` (the builder puts it there only where draft 26 holds it); it stays in `form_pass.sheet`.
- Draft 26, §3.6: "… written **as anchored** where it is the anchoring the Terms name." Lines 29 and 78 (a reader's own anchoring, **per anchoring**, named as the reader's): unchanged.
- Draft 26, §6, K1: "… with its ground, as anchored to the anchoring its Terms name (5.5.3, 5.10.6)"; 5.8.5: "The anchoring the Terms name is the one every reader uses … qualified **as anchored**"; 5.8.5: "**Provisional until anchored.** Terms that state an anchoring are provisional until their anchoring to it is shown". Lines 66 and 67 (the third also in the two 5.8.5 cases).
- Draft 26, §3.6, **Answers**, now ending "… where 5.5.3 gives it, and of an obligation, met or not met (5.5.3)." Two cases answering **dissolved**: unchanged.
- Draft 26, 5.5.5: "Where the Terms name an anchoring, an act that would dissolve the agreement counts only once anchored to it, and the anchoring orders two such acts: they are no fork (5.8.5)."; 5.8.5: "An act's place against a time is shown only by its own anchoring to it; …". The 5.5.5 case of b.
- Draft 26, 5.8.4: "… declares it needs (an anchoring, a keeper) are **invalid** (§4.4, case 7)." The two 5.8.4 cases.
- Draft 26, 5.8.5: "**An act that names an anchoring is anchored to it.**" The anchored 5.8.5 case.
- Draft 26, 5.14.1: "… its signer or the agreement its `for` names (5.1.2, 5.6.1(b)), is a known party …". Four contest cases: each made in its signer's own name; unchanged.
- Draft 26, 5.1.2: "That is for Statements: an act of another layer is x's only under a power, and where x's Terms give none for its type it is not x's" (the sentence now goes on ": **not valid**, naming x's Terms, with no qualifier"). Two cases.
- Draft 26, §3.6, *A task's output*: "… with the reason "these Terms give no power for an act of this type", and no qualifier: it rests on the Terms' own `powers` (5.6.1(b))." Two cases, already **not valid**, qualifier none: the text now says what P19's vectors read (P19's question 1).

Other lines (traced): the `spec` block, the files' `about` lines and the README's "Which texts" name 6c4d9125 and P20; the reading on 5.2.6 in the checker now quotes E28's second bullet (encoding 3 gave no step at d6bc1337). Quotations in `quoted_before`, `form_pass.sheet` and the ledger's lines in `reading` are records and keep the word clock.

**Stage 1's checks** (counted): `cargo test -p mor-core --locked`, 35 runs, 573 passed, 0 failed, 1 ignored (`verifier2_export`), as before; verifier 2's own tests unchanged. `gen_vectors_26` run twice: the six files it writes, the same bytes (`cmp`). `gen_vectors`, then `git diff --exit-code core/vectors/agreements-new core/src` against `claude/verifier-3`: clean. Quotations: 566 `decides` sentences (draft 26 384, encoding 3 180, Text draft 11 2), every one found word for word at 6c4d9125 but the one kept on purpose in lines 66 and 67 (§3.6's sentence as P19 left it). A scan of the added lines: no personal name, no "/Users/", no server or onion address, no port, no key but labelled test stand-ins.


### Stage 2: the vectors owed (traced; counts counted)

**In plain words.** Stage 2 wrote what was owed. Seven old stories that leaned on things the text no longer allows were told again with the same answers: an author assenting again to her own Terms (the five cases of a forked line), and Terms carrying the retired version keys (lines 72 and 76). Fifteen grammar cases and one checker case were written fresh, each from a sentence of draft 26 at 6c4d9125, quoted. They cover the answers the lead gave on 2 December: an act made for a dissolved agreement before or after its end, a resolve signed under a power for someone's forked line, the fallback where every signer signs, an act of another layer whose power says no. They also cover what P20 newly answers: **met** and **not met**, and Terms that wait to be anchored. Where the text does not settle an answer, nothing was written; those are listed below.

**PR 518's answers 3 and 4: stories written again, the answers held** (7 cases; counted: compared by script with stage 1, case by case number; every word, rule and qualifier unchanged). Each carries `form_pass.story` "rewritten", and a `reading` quoting the lead's answer.
- 4, cases 38 to 42 (v2 38 to 42; build-log cases 43 and 44 were retired on P19): A's later assents to her own Terms leave the story (draft 26, §4.3: "the signer does not assent to them again"). The tips are two notes of hers (the K7 stub's kind), each naming her Terms act in `previous`, and her resolve continues the first. v2 38: **fork**, 5.7.2. v2 39: **valid**, 5.4.1 (complete, by default). v2 40: **not shown**, 5.12.3. v2 41: **shown**, 5.12.4. v2 42: **valid**, 5.4.1. Reasons say "notes" for "assents". v2 40 asks `counts_in_name` [A, the note] (was `assent`: a note is no assent). v2 39 no longer quotes 5.7.2's "Where the two acts are assents …", which does not fit notes: it quotes 5.7.2's fork sentence and 5.12.3's "While a fork stands, neither tip counts …", and the sheet's quotation stays in `form_pass.sheet` only. Four names lose "pins", "in force" or "assent" (v2 39 to 42).
- 3, lines 72 and 76 (cases 163 and 168): no act carries Terms keys 0 and 1. Line 72's v2a and v2b are Terms acts of their own, by A and by B, and A's resolve names them: **not shown**, 5.12.7, "nothing to resolve". Line 76's v2 is Y, a Terms act by A whose `body` names its words T, and B assents to Y: **shown**, 5.13.4, none; its name reads "Y" for "v2". Case 58, the third story the question named, was retired on P19 and is not written again.

**PR 518's answer 9** (1 checker case; traced): "terms: `amount` written as an empty list, `[]`": **rejected**, E19. Encoding 3, section 4, "Key 22, `amount`": "Anything other than an array of exactly two items, a 32-byte `unit` and an unsigned `value`, is **rejected** under E19, the rule of the Terms' fields." It is made last in the checker's builder, so no other act's bytes move: each signer's acts are one sequence, and the other 70 invalid, 24 valid and 22 reference cases are byte for byte as in stage 1.

**The lead's answers of 2 December (his six on PR 551): written fresh, `for` naming an agreement** (12 grammar cases; traced). Each `reading` quotes the answer it rests on, from `docs/lead/notes/2026-12-08-answers-evening-of-2-december.md`.
- 1, an act of another layer under a power of its type whose K3 cMIP answers no. 5.6.1(b): "Where they give a power for its type and no cMIP of such a power answers valid for it, the answer is **not valid**, naming the cMIP (§3.6)".
- "5.6.1(b): an act of another layer, of type 7, made for X by G; X's one power of that type, its K3 stub listing only A, answers no: not valid, naming the cMIP" (`counts_in_name`): **not valid**, 5.6.1(b), as shown.
- 2, `signature_of` where the Terms give no power of the act's type. 5.1.2 holds the word: "… it is not x's: **not valid**, naming x's Terms, with no qualifier (5.6.1(b))".
- "5.1.2: an act of another layer, of type 7, made for X, whose Terms give no power: not X's; not valid, naming X's Terms, with no qualifier" (`signature_of`): **not valid**, 5.1.2, none.
- 6, 5.6.4's answers. D, by A (A and B), gives a power of sort assent whose K3 stub lists G; G assents to Y (C's Terms, naming D as a party), `for` naming D; A and B dissolve D (default; the K1 stub answers met). By knots (5.6.4: "A verifier MUST answer from knots (§5.13), **as shown**: …"; the lead's answer 2 of 17:36: "**not valid**, naming 5.6.4. **Not shown** only where nothing shows the order."):
- "5.6.4: G's assent to Y, for D, under D's power of sort assent; D dissolved by A and B (default, K1 met); shown after the acts that dissolve D: not valid, naming 5.6.4" (`counts_in_name`): **not valid**, 5.6.4, as shown.
- "5.6.4: G's assent to Y, for D, under D's power of sort assent; D dissolved by A and B (default, K1 met); the acts that dissolve D shown after it: it counts" (`counts_in_name`): **shown**, 5.6.4, as shown.
- "5.6.4: G's assent to Y, for D, under D's power of sort assent; D dissolved by A and B (default, K1 met); nothing shows the order: not shown" (`counts_in_name`): **not shown**, 5.6.4, as shown.
- 6, 5.6.4 for an ending by an anchoring. D names anchoring T, and its K4 stub is valid from point 100 as anchored ("for an ending by an anchoring, the act's place against the time is shown only by its own anchoring to the anchoring the Terms name (5.8.5), **as anchored**"):
- "5.6.4: D ended by an anchoring (its K4 stub valid from point 100 of anchoring T); G's assent to Y, for D, anchored at 150: not valid, naming 5.6.4, as anchored" (`counts_in_name`): **not valid**, 5.6.4, as anchored.
- "5.6.4: D ended by an anchoring (its K4 stub valid from point 100 of anchoring T); G's assent to Y, for D, anchored at 50: it counts, as anchored" (`counts_in_name`): **shown**, 5.6.4, as anchored.
- 6, 5.12.5's resolve for a forked line. B's line in X forks; M is B's own Terms (B alone), giving a power of sort `resolves` whose K3 stub lists G. G's resolve is made within X, its `for` naming M, its `previous` G's own (none).
- "5.12.5: B's line in X forks (two notes naming his assent); G resolves it under M's power to resolve, M being B's Terms, its `for` naming M: shown, and valid for the power's check, naming its K3 cMIP and G" (`resolution`): **shown**, 5.12.4, as shown; also **valid**, 5.12.5, as shown.
- "5.12.5, 5.6.1(b): the same resolve counts in the name of B, whose line forked" (`counts_in_name`): **shown**, 5.6.1(b), as shown.
- 6, the fallback acts of 5.6.1(b): "Where the agreement's Terms give no power and it signs by every one of its signers (5.1.2), each of those acts counts in its signer's name as their signature of the agreement's act." The story is the 5.1.2 case "one signing, the same role".
- "5.6.1(b): the fallback: X2 gives no power and signs by every one of its signers; J's assent, one of that signing, counts in J's name as J's signature of X2's act" (`counts_in_name`): **shown**, 5.6.1(b), as shown.

**What P20 newly answers, where the text settles it** (5 grammar cases; traced).
- **Met** and **not met** (§3.6, *A task's output*: "A verifier answers it **met** or **not met** where it asks whether an obligation is met …"; 5.5.3: "Obligations under it are met or not met, as the body's cMIP answers (task K1)."). X names no anchoring, so the answer rests on the acts held, **as shown**:
- "§3.6, 5.5.3: whether the obligations under X are met: the K1 stub answers met: met" (`obligation_met`): **met**, 5.5.3, as shown.
- "§3.6, 5.5.3: whether the obligations under X are met: the K1 stub answers not met: not met" (`obligation_met`): **not met**, 5.5.3, as shown.
- Terms provisional until anchored, nothing counting under them; an act made while they were provisional counted from the later anchoring (5.8.5: "… and nothing counts under them; once anchored, they are read from their anchoring, and an act made while they were provisional is counted from the later of its own anchoring and theirs."). An anchoring named from which no answer is held (5.8.5: "Where the reader accepts an anchoring from which the verifier holds no answer, … every answer that rests on it is **unchecked** (§3.6), and not **as shown**."):
- "5.8.5: Terms that state anchoring T, no anchoring of them held: provisional, nothing counts under them: B's assent not shown as counting" (`assent`): **not shown**, 5.8.5, as anchored.
- "5.8.5: X states anchoring T, anchored at 20; B's assent, made while X was provisional, anchored at 10: counted from point 20, the later" (`counted_from`): **shown**, 5.8.5, as anchored.
- "5.8.5: X states anchoring T, from which the verifier holds no answer: whether X is anchored is unchecked, not as shown" (`anchored`): **unchecked**, 5.8.5, none.
- An anchoring named and held, anchored: the 5.8.5 case "anchored to it: shown, as anchored", and **as anchored** beside **as shown**, are already live (stage 1, b), and the 5.6.4 cases above give one of each.

New in the file's `asks`: `counted_from` (args: [act]; from which point an act made while its Terms were provisional is counted, 5.8.5). `obligation_met` now describes **met** or **not met**, with lines 66 and 67 kept and marked; `anchored` adds **unchecked**; the `words` line lists met and not met. A stand-in entry in `layers.anchorings` may carry `"answers_held": false` (no answer from that anchoring), labelled so.

**Not written, and why** (traced).
1. An act at none of several keepers: **not shown**, naming the keepers asked (the lead's answer 2 to P20's eight). It is not in the text at 6c4d9125: 5.8.3 reads "**not valid** is for an act at some of several keepers and not at as many as the socket asks", and the one word rides in the next Agreements pass.
2. An anchoring from which the verifier holds two answers that contradict each other. 5.8.5 settles the word (**unchecked**), but what two contradicting answers of an anchoring are is the anchoring task's (Development, task 11); the stand-in has no form for it.
3. One answer carrying both **as anchored** and **as shown** (the lead's answer 7 to P20's eight: "Both qualifiers, each for what it qualifies"). The vectors' answer has one `qualifier`, and writing two is a form for the codemeister (question 3). Each case written carries the one its rule names.
4. 5.6.4 for an ending by an anchoring, the act not anchored. **Not shown** (5.8.5: "an act not anchored is not shown as before or after a time"), but the text does not say whether it is qualified **as shown** or **as anchored** (question 2).
5. The fallback where only some of the signers have signed. Whether such an act counts in its signer's name before the agreement has signed is not said: 5.6.1(b) speaks of "each of those acts" of a signing that is whole (question 4).
6. Whether the K1 cMIP's answer counts under Terms still provisional. 5.8.5's "nothing counts under them" is said of acts; the text does not say it of an obligation's answer.

**The rules of §5 with no live vector** (counted, by script: a rule is live where a case names it as the rule it tests or answers under, in `tests`, `answer` or `also`, or among a checker answer's rules and notes):
```
rules of §5 (numbered 5.x.y): 48
with a live vector naming it: 36
quoted in decides only, named by none: 3 5.5.1 5.8.1 5.13.2
neither named nor quoted: 9 5.1.1 5.8.6 5.9.1 5.10.1 5.10.3 5.10.7 5.12.1 5.12.2 5.12.9
```
Stage 1 gave 35 of 48, and 10 neither named nor quoted: 5.6.4 is the one gained. Of the nine left, 5.12.9 is client conformance (a duty of clients, not a grammar rule a verifier applies); 5.1.1 permits (a party named as an agreement), and 5.12.1 and 5.12.2 say what a fork is, which the fork cases use under 5.7.2, 5.5.5 and 5.12.3 to 5.12.7; 5.8.6 (case 8, a condition in time naming no stated anchoring), 5.9.1 (`settlement`), 5.10.1 (a role names its spot socket), 5.10.3 (a filler is a party from then on) and 5.10.7 (what a filling has) have no case that names them, though the spot cases rest on 5.10.1 (inferred).

**The counts** (counted, from the files; stage 1 → stage 2): grammar 130 → 145 cases (557 → 632 acts); invalid 70 → 71 (88 → 89 acts); valid 24 and reference payloads 22, unchanged. In `grammar.json`, 123 cases are byte for byte as in stage 1, 7 are the stories written again (2 keeping their names), and 15 are new. Answers compared with stage 1 by script: 240 of 241 unchanged by name; the one other, v2 38, moves only "assents" to "notes" in its reason, and the five renamed keep word, rule and qualifier. No case is retired, so no record is written.

**Stage 2's checks** (counted): `cargo test -p mor-core --locked`: 35 runs, 573 passed, 0 failed, 1 ignored, as before; verifier 2's own tests unchanged. `gen_vectors_26` run twice: the same bytes (`diff -r`). `git diff --exit-code core/vectors/agreements-new core/src` against `claude/verifier-3`: clean. Quotations: 607 `decides` sentences (draft 26 424, encoding 3 181, Text draft 11 2), every one found word for word at 6c4d9125 but the one kept on purpose in lines 66 and 67. The builder asserts every draft-26 quotation it writes. A scan of the added lines: no personal name, no "/Users/" but this log's own words about the scan, no server or onion address, no port, no key but labelled test stand-ins.

### Questions, one batch, those that change an answer first

1. **Lines 66 and 67** ask whether an obligation is met, and the text now answers **met** or **not met** (§3.6). Their word was kept (valid, not valid) under stage 1's rule and marked in `for_the_codemeister`. The two new `obligation_met` cases answer **met** and **not met**, so the file now holds both forms. *Lean:* move them, at the next pass, to **met** and **not met**, 5.5.3, as anchored, the K1 stub named.
2. **5.6.4, an ending by an anchoring, the act not anchored** (not written): **not shown**, 5.6.4. *Lean:* qualified **as anchored**, since its place against the time is the anchoring's to show (5.6.4, 5.8.5).
3. **Two qualifiers in one answer** (the lead's answer 7 to P20's eight). *Lean:* a second answer in `also` for the second qualifier, as 5.12.5's two answers are written, rather than a new field; for the codemeister.
4. **The fallback, some signers only** (not written). *Lean:* **not shown** in the signer's name as the agreement's signature until every signer's act is held, the missing act possibly existing.
5. **`amount` written `[]`**: written E19, as answered. Encoding 3's "One fault, one rule" reads "E18 for a list's emptiness, order and repeats", and a stranger may read `[]` as a list. *Lean:* E19 stands (`amount` is a pair, not a list); the scribe may name key 22 there at the next encoding pass.
6. **The stand-ins added**: `counted_from` as an ask, and `"answers_held": false` in `layers.anchorings`. *Lean:* keep, labelled stand-ins, until Development's task 11 gives an anchoring's form.
7. **Stage 1's rename** of `layers.clocks` to `layers.anchorings`, and the X3 reference payload's stand-in label `test:anchoring-1` (its bytes moved, its answer not). *Lean:* keep; a test label, not a rule.
8. **v2 72's sheet quotation** of §3.6's old sentence is no longer in `decides` (draft 26 does not hold it), kept in `form_pass.sheet`. *Lean:* as written; the sheet is a record.

## Vectors on the MIR's Agreements part

*12 December 2026, by a session under the codemeister of MOR (Machine, allegedly, narrow hat: bytes, code and vectors). A record of work, not a decision: every reading is the codemeister's session's, to check. Marks: **traced** (read in the text or the files and quoted), **counted** (by script, from the files), **inferred** (a reading).*

**The wish**, quoted from `docs/decisions.md` on main, "Current wish": "We need to change the current wish to updating the core after the findings" (Nobody, allegedly, 26 November 2026, 16:46). **His warning**, from the ledger ("“Not to be used bare”, bigger in the prompts", pull request 380): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP".

**In plain words.** The MIR's Agreements part is now the home of the formats, and it moves one field. An act made for an agreement used to say so inside its payload (a Statement's key 4, `[2, root]`); now it says so in the act's inside, at key 11, the place every layer's acts use, and Terms may say it too. So every act that carries `for` was signed again, and so was each act that names or follows one of them. Nothing else moved: an act without `for` kept its bytes and its id, and every answer held but one, which the part changes on purpose (a payload key 4 is now a retired key, rejected under E4, where it was rejected under E11). No verifier code was written.

**The ground** (traced). `docs/mir/MIR.md` at 4b21bc72 (pull request 571, branch `claude/amazing-goldberg-6xxlz5`): plain sha256 `4068b4512d02c3d7f6863ad4f104c417d23e627f737f8512236778769cda555e`, as the prompt gives; 1,929 lines. Read whole: the frame (§1 to §9), Envelopes' §3 (the inside), and the Agreements part; `report.md` at ef28c361 ("For the codemeister": the twelve format lines and "In bytes") and at 4b21bc72 ("For the codemeister"); on main, `docs/lead/notes/2026-12-12-answers-agreements.md` ("A3's two questions, and the codemeister's four", "The keeper's identifier"; every line the lead's reading, to check), `docs/lead/principles.md`, `docs/lead/what-stands-now.md`. The base: pull request 597's head, 517df403 (`claude/elegant-goldberg-c5alok`, into `claude/verifier-3` at d06f5162), whose `Inside::for_` writes key 11. `SPEC_DRAFT_26` (`7ddb3b11…879a`) and `docs/agreements-from-scratch/draft-26.md` are unchanged (the lead's answer 2: "SPEC_DRAFT_26 stays, labelled a stand-in, until Development gives `AGREEMENTS` a value"); `spec_draft_26_is_the_file` passes. Each file's `spec` block now says so (`draft_26_is`) and names the part (`agreements_part`).

### Part 1: before anything changed (counted)

Every case's answer and every act's id were saved by label, outside the repository (the session's scratchpad), with the four files whole: 262 cases (valid 24, invalid 71, grammar 145, reference payloads 22), 766 acts across them (606 labels). Nothing in the repository changed in this part, so it has no commit of its own.

### Part 2 and 3: the builders, and the comparison (counted, by script)

**The builders** (traced). `P::for_(root)` marks a payload's act as made for the agreement `root`; the builder writes that root at the inside's key 11 (`Inside::for_`) and never into the payload (`agreements_26.rs`: `INSIDE_FOR`, `P::inside_for`, `make_full`; `agreements_26_grammar.rs`: `Sc::make`). The older grammar builders still write `for` as payload key 4, `[2, root]`; `strip_retired`, which already takes out the retired keys before signing, moves that form to the inside, as it took out key 0. The newer builders call `for_` directly. Payload key 4 is written now only on purpose: the checker's `[0, A]` case and Z6, and the new cases of part 4. `agreements_26_grammar::write` now asserts that no grammar Statement carries payload key 4 at all (it asserted, before, that key 4 named an agreement).

**The script** (outside the repository) maps each case before to its case after (six renamed, by a table), each act by its label within its case, opens every act that moved (the content key on its outside, or the one given), and checks that its inside after is its inside before with every moved id put in its place, and, where it carries `for`, with payload key 4 `[2, root]` moved to key 11; a running summary may differ only after an earlier act of the same signer moved. Its output:

```
cases compared: 262  only before: 0  only after: 0
  (valid.json 24, invalid.json 71, grammar.json 145, reference-payloads.json 22)
unchanged: 235
moved by a (acts carrying `for`, and what names or follows them; answers held): 17
moved by b (encoding 3's E11: now a retired payload key 4, E4): 1
moved by c (the one signing, E24: the inside's key 11 for payload key 4): 2
moved by d (Z5, Z6, Z7 written again in the part's form): 3
moved by e (the keeper's identifier: "stand-in" removed, words only): 4
moved otherwise: 0
acts mapped by label: 766  same id: 740  carry `for` (new bytes): 23
  name or follow one of those (new id only): 3  moved otherwise: 0
```

No act without `for` moved but the three that name or follow one; no answer moved outside b. Nothing is listed under "moved otherwise".

**a. Acts carrying `for`, and acts that name or follow them: the answers held** (17 cases; traced, counted). Each act below now carries `for` at the inside's key 11 and no payload key 4; its bytes and id moved, its answer did not. The case's `decides` are unchanged, but in the one checker case that quoted encoding 3's E11, now the part's (marked).
- grammar, v2 49 (J's assent to Y for X): **shown**, 5.1.2, as shown.
- grammar, v2 50 (the same act): **valid**, 5.4.1, as shown.
- grammar, v2 51 (J's assent to Y2 for X2): **not shown**, 5.1.2, as shown.
- grammar, v2 52 (J's and K's assents to Y2 for X2): **shown**, 5.1.2, as shown.
- grammar, "5.1.2: J's act for X, shown after the act that dissolves X …": **not shown**, 5.1.2, as shown.
- grammar, "5.12.4, 5.12.5: two attempts to dissolve X resolved by a resolve …" (A's resolve, for X): **shown**, 5.12.4, as shown.
- grammar, "5.12.6: C, who signed no act of N2's branch …" (the same resolve): **shown**, 5.12.6, relied on, set aside.
- grammar, "5.12.5: B's line in X forks …" (G's resolve, for M): **shown**, 5.12.4, as shown.
- grammar, "5.12.5, 5.6.1(b): the same resolve counts in the name of B …": **shown**, 5.6.1(b), as shown.
- grammar, "5.6.1(b): the fallback …" (J's and K's assents to Y, for X2): **shown**, 5.6.1(b), as shown.
- grammar, 5.6.4 by knots, "shown after the acts that dissolve D" (G's assent, for D): **not valid**, 5.6.4, as shown.
- grammar, 5.6.4 by knots, "the acts that dissolve D shown after it" (G's assent, for D; A's and B's acts that would dissolve D, which name it: new ids only): **shown**, 5.6.4, as shown.
- grammar, 5.6.4 by knots, "nothing shows the order" (G's assent, for D): **not shown**, 5.6.4, as shown.
- grammar, 5.6.4 by an anchoring, "anchored at 150" (G's assent, for D): **not valid**, 5.6.4, as anchored.
- grammar, 5.6.4 by an anchoring, "anchored at 50" (G's assent, for D): **shown**, 5.6.4, as anchored.
- invalid, "statement: B's assent made for X, `for` at the inside's key 11, with key 5, `under` …" (renamed from "`for` `[2, X's root]`"): **rejected**, E4, as before; one fault only, key 5. Its reading adds where `for` now is.
- valid, "statement: B's assent made for the agreement X, `for` at the inside's key 11 (X's root), no key 5" (renamed): **pass**, as before. Its `decides` were encoding 3's E11 (the CDDL line and "One form"), which no longer describe its bytes; they are now the part's: §3, "`for` is one field" (its first sentence), the Statement table's `for` row, and Envelopes' §3 CDDL line for key 11 (marked: the one a-case whose sentences moved).

**b. Encoding 3's E11: a retired payload key 4, E4** (1 case; traced). The old rule, encoding 3, E11: "One form: the agreement, by its root, with E9's first item for an agreement. Anything else is rejected, under E11: `[0, signer: hash]` among it, and a role, which is never written here." The new rule, the part, §3, "Presence, in a Statement" (E20): "Any of these otherwise, and a retired key (0, 4, 5 or 7), is not an Agreements act (E4, E20)."; and the Statement's CDDL: "; retired, never given again under SPEC_DRAFT_26 (section 2): 0, 5, 7; and 4, `for`, moved to the inside's key 11 (below)".
- invalid, "statement: B's assent carrying payload key 4, `for` written `[0, A]`, naming a signer (retired: `for` is the inside's key 11)" (renamed from "B's assent whose `for` is `[0, A]` …"): **rejected, E11** → **rejected, E4**. Its payload is unchanged, byte for byte; its id moved only because B's act before it in his sequence moved (`prev`, the running summary).
No other case of E11 was live: the grammar cases with `for` naming a person were retired on P19.

**c. The one signing (E24): the inside's key 11 for payload key 4** (2 cases; traced). The sentence quoted moves from encoding 3's E24 ("Statements whose payloads have the same bytes under the keys 1 (`terms`), … 4 (`for`), …") to the part's, §3, "One signing of an agreement" (E24; 5.1.2): "An agreement that signs by all its signers signs by one act of each: Statements whose payloads have the same bytes under keys 1, 2, 3, 9, 10, 11 and 12, a key absent in one being absent in the other, and which carry the same `for`, at the inside's key 11; their `previous` and `relies_on` may differ." The answers hold:
- grammar, "5.1.2 (E24): J's and K's assents to Y for X2 carry the same `role`: one signing; X2 has signed": **shown**, 5.1.2, as shown.
- grammar, "5.1.2 (E24): J's and K's assents to Y for X2 name different roles (2 and 3) …": **not shown**, 5.1.2, as shown.

**d. Z5, Z6 and Z7, written again in the part's form** (3 reference payloads; traced). Each now quotes the part.
- Z5: Y5's payload, `for` at the inside's key 11 (test:root-a); the payload is Y5's, byte for byte (its bytes moved: payload key 4 left it). **pass**, as before; `decides` the part's §3, "`for` is one field", "Presence, in a Statement" ("an assent MAY carry `for` …") and case 1's row on a field a Statement of one kind does not carry.
- Z6: Y5 with payload key 4 `[0, test:ben]`, no `for` in the inside; payload unchanged. **rejected, E11** → **rejected, E4** (the same move as b).
- Z7: Z5 with key 5 (`under`); the payload is Y5's with key 5 (its bytes moved). **rejected, E4**, as before; `decides` the part's retired keys (the CDDL line and "Presence, in a Statement").

**e. The keeper's identifier: "stand-in" removed, words only** (4 cases; traced). The lead's reading of 12 December ("The keeper's identifier", to check): "a relay has no identity of its own, and the identifier is its operator's identity hash. The vectors' label "stand-in" goes at the regeneration." Names, readings and notes now say "its identifier, the operator's identity hash", the operators being test identities; no byte moved (the acts' labels, from which their bytes derive, are kept, one of them still holding the word "stand-in"); each case's `decides` are left as they were, among them encoding 3's E6 sentence "labelled a stand-in" (question 4).
- valid, "terms: one keeper, named by its identifier, the identity hash of the relay's operator": **pass**.
- valid, "terms: two keepers, relays of two operators, each named by its identifier, its operator's identity hash": **pass**.
- invalid, "terms: two keepers that are two relays of one operator, each written by its identifier, the operator's identity hash: the same 32 bytes twice": **rejected**, E18; its reading now cites the lead's "stated cost" line.
- reference Y8: **rejected**, E18.
Also the README's "Test data only" line and two builder comments.

**Quotations** (counted, by script): 608 `decides` places, 243 distinct sentences. The 16 added or changed are each found word for word in `docs/mir/MIR.md` at 4b21bc72. The 592 left: 417 found in draft 26 and 171 in encoding 3 at 6c4d9125, 2 in Text draft 11, where they were before; the 2 not found are the one sentence kept on purpose in lines 66 and 67 (§3.6's as P19 left it; "Vectors on P20", question 1).

### Part 4: the new checker cases (traced)

Each from a sentence of the part at 4b21bc72, quoted in its `decides`; each made last in the checker's builder, so no other act's bytes move (the comparison above was run again after them: the same output, the three new cases listed as "only after").
- valid, "terms: Terms by A carrying `for` at the inside's key 11, the root of X (an agreement authoring them): passing in form": **pass**. The part, the Terms table's `for` row: "the frame's common field, at the inside's key 11 (Envelopes, §3), not in the payload: the root of the agreement in whose name these Terms are made, an agreement authoring them (5.1.1)"; 5.1.1: "Terms MAY carry `for`, naming an agreement by its root (the frame, §4; §3): an agreement may author Terms. Whether Terms carrying `for` are that agreement's is answered by the cMIP in their `completion` socket (task 19); 5.1.2's fallback is for Statements and does not reach them." No grammar case: the lead's answer 4 ("So one checker case, passing in form, and no grammar case of the core's: there is nothing of the core's to compute there").
- invalid, "statement: B's assent carrying payload key 4 in its old form, `[2, X's root]`, and no `for` in the inside": **rejected**, E4. The part, §3, "`for` is one field": "A Statement's own `for`, encoding 3's payload key 4 in the form `[2, root]` (E11), is retired, never given again."; the Statement's CDDL, its retired line; "Presence, in a Statement": "Any of these otherwise, and a retired key (0, 4, 5 or 7), is not an Agreements act (E4, E20)." Encoding 3 at 6c4d9125 passed these bytes.
- invalid, "statement: B's assent carrying both payload key 4, `[2, X's root]`, and `for` at the inside's key 11, X's root": **rejected**, E4, one fault only (the retired key), on the same sentences and "`for` is one field"'s first.

**Not written: an act whose inside's key 11 is not 32 bytes** (traced). What answers first is the core's act format: `Inside::from_value` refuses it with the shape error "inside 11: for" (pull request 597), before any checker of Agreements is reached; and the builder cannot write it, its acts being sealed from an `Inside` whose `for_` is 32 bytes (a hand-written inside would be needed, which the lead's answer 1 keeps out of the builder: "The builder does not write insides by hand"). The frame gives the answer: §2, "Every map a format defines is closed: a key the format does not list, a required key missing, or a value of another kind than the one written puts the act outside its format, and it is answered **not an act of that layer** (§5)"; the inside's format is Envelopes' (§3, `? 11 => hash`), and Envelopes, rule 1: "An act MUST decode as deterministic CBOR in the shape §3 gives ("The act")"; its §2: "**Not an Envelopes act**: bytes that do not decode as deterministic CBOR in the shape of §3 (an unlisted key, outside or inside, among them)". So, read so: **not an Envelopes act**. No vector is written, for two reasons: the checker's answers have no word for it (`pass`, `rejected`, `invalid`, `not this encoding`: `rejected` is "not an Agreements act"), and Agreements' own table names "Bytes that cannot be read as an act" in its first row, answered **not an Agreements act** (case 1), so the two parts can be read to give two words for one fault (question 1).

### Part 5: the inside beside the payload (traced; checked by script)

The reference payloads are payloads only, and `for` is no longer in a payload. So Z5, Z6 and Z7 (the only reference examples made for an agreement, or written beside one; X6 is an assent made in its signer's own name) now carry `inside` beside `payload`: a reference inside around that payload, from the core's own `Inside::encode`, its fields labelled (0 `SPEC_DRAFT_26`; 1 the type; 2 `[]`; 4 the payload; 5 position 1; 6 the running summary of an empty sequence; 10 the first 16 bytes of the SHA-256 of `test:salt-1`, a label added to `labels`; 11 `for`, where present), with its bytes, their plain SHA-256 and its commitment (`MOR/inside`). The README says how a stranger compares both. Checked outside the repository by a second encoder (Python's `cbor2`, canonical form, and a BIP-340-style tagged hash written apart): for each of the three, the inside decodes, re-encodes to the same bytes, its key 4 is the payload given, its key 11 is the SHA-256 of `test:root-a` in Z5 and Z7 and absent in Z6, its salt is as labelled, and the SHA-256 and the commitment match.

### The counts and the checks (counted)

**The counts**, from the files (before → after): valid 24 → 25 cases (45 → 47 acts); invalid 71 → 73 (89 → 91 acts); grammar 145 cases and 632 acts, unchanged in number; reference payloads 22, three of them now with `inside`, and 19 → 20 labels (`test:salt-1`). Acts whose id moved: 26 places in the files (23 carrying `for`, 3 naming or following one); new acts: 4 (the three new cases' last acts and the words of the new Terms).

**The checks.**
- `cargo test -p mor-core --locked`: 35 runs, 579 passed, 0 failed, 1 ignored (`verifier2_export`), the same as on pull request 597's head before this work; no file under `core/tests` or `core/src` changed, so verifier 2's own tests are unchanged.
- `gen_vectors_26` run twice into two directories: the same bytes (`diff -r`), and the files written are those committed. `gen_vectors` then writes `core/vectors/agreements-new` and every other layer's files unchanged (`git status`: clean).
- Quotations: every `decides` sentence added or changed (26 places: the 16 of part 3 and 10 in the new cases; 11 distinct sentences) is found word for word in `docs/mir/MIR.md` at 4b21bc72; every one left (592 places) is found where it was before, but the one kept on purpose in lines 66 and 67.
- A scan of the lines this work adds: no personal name, no "/Users/", no server or onion address, no port (the one hit, "16:46", is the wish's hour), no key but labelled test stand-ins from fixed labels. `core/vectors/check.py` was not run: it needs a `unicodedata2` of another Unicode version than the one installable here, and it reads no file of `agreements-26`.

### What the part answers and has no vector yet (inferred: read from the part against the live cases, not counted by script)

A list only; none written in this session.
- 5.12.10, **disputed**: an act made within an agreement that Identity answers not valid because its signer's rotation left it out or disowned it, and on which another party's act rests: disputed, both sides named (who disowned, with the act and the rotation; who relied, with the act), Identity's not valid beside it; what rests on it disputed with it; where nothing rests on it, Identity's answer alone.
- 5.12.10 with Money: a payee pointer a party's receipt paid for, disowned: the obligation disputed, neither met nor not met.
- 5.5.3, **disputed** for the dissolution: the ending condition met (and by which signatures) and an open obligation disputed; **not dissolved** stays for one not met.
- 5.2.5: the words act left out or disowned by its signer's rotation: the Terms stand, whether they are invalid is unchecked with that reason, and disputed as 5.12.10 says.
- 5.10.2 and §2: a spot filled by an agreement, by its root, its act signed as 5.1.2 has an agreement sign; whether a spot admits one is task 22's.
- 5.1.1, 5.3.1, 5.4.1, 5.6.3 and "An author's first act", for Terms carrying `for`: each gives way to the completion cMIP's answer (task 19). By the lead's answer 4, no grammar case of the core's; only the checker's form case is written.
- 5.8.3: an act at none of the keepers named, one or several: **not shown** at the where, naming the keepers asked (listed on P20 as not in draft 26; now in the part).
- 5.14.1 and task 23: a contest of a kind whose cMIP declares it a contest, read by 5.14.1's standing.
- §5 and the frame's §6: no cMIP may answer over a dispute without naming it.
- 5.9.1: a payment's place in order through the anchored Statement naming its receipt in `settlement`; a payment out placed the same way.
- Task 18: met answered from a valid receipt that meets the amount, with no invoice end.
- 5.8.5: two answers of the anchoring that contradict each other (P20's "not written" 2, still).

### Questions, one batch, those that change an answer first

1. **An inside whose key 11 is not 32 bytes** (not written). The core's act format refuses it before the checker. The frame's §2 and Envelopes' rule 1 and §2 read as **not an Envelopes act**; Agreements' table, first row ("Bytes that cannot be read as an act"), reads as **not an Agreements act** (case 1); and the checker's answers have no word for the first. *Lean:* **not an Envelopes act**, the inside's format being Envelopes'; the checker's file gains that verdict for bytes the act format refuses, and one vector is written, its inside sealed by hand (`seal_encoded`) and labelled so, as a test of the act format, if the lead allows that one exception to "the builder does not write insides by hand". Agreements' first row read as "never reaches §4".
2. **The rule a payload key 4 is rejected under.** Written **E4**, as keys 0, 5 and 7 (the part: "a retired key (0, 4, 5 or 7), is not an Agreements act (E4, E20)"). *Lean:* E4 stands; E20 is named beside it only for the other faults of that sentence.
3. **A Terms act's own `for` and its other answers.** Only the form case is written. Whether, for instance, 5.7.1's line or 5.6.3's "Terms carrying `for` count … only as 5.1.1 says" need a grammar case of the core's is answered no by the lead's answer 4. *Lean:* none, until a completion cMIP's stub is wanted for something else.
4. **The e cases' `decides`.** They still quote encoding 3's E6, "labelled a stand-in", the label they no longer carry; by the lead's answer 3, only the cases that move quote the part. *Lean:* the part's E6 sentence ("A keeper's identifier is the relay's: its operator's identity (Envelopes, rule 26; the frame, §9), the 32 bytes being the operator's identity hash.") replaces it at the one re-signing, when `AGREEMENTS` gets a value; the act labels that still hold the word "stand-in" (their bytes derive from them) change then too.
5. **The a cases' `decides`.** The grammar's a cases keep draft 26's sentences (5.1.2's "its `for` names x", 5.6.4, 5.12.4 …), which still decide them; only the one checker case whose sentences were encoding 3's E11 was moved to the part's. *Lean:* as done.
6. **How the older builders write `for`.** They still write payload key 4 `[2, root]`, and `strip_retired` moves it to the inside before signing, as it takes out key 0; the newer builders call `for_`. *Lean:* keep; the bytes are the same either way, and the builder's own check now refuses any payload key 4 in a grammar Statement.
7. **The reference inside's stand-in values** (position 1, the empty sequence's summary, the salt from `test:salt-1`). *Lean:* keep, labelled; they make the inside reproducible, and no answer rests on them.
8. **Lines 66 and 67** (P20's question 1) are as P20 left them; nothing here touches them.

## Vectors for what the part answers

*12 December 2026, by a session under the codemeister of MOR (Machine, allegedly, narrow hat: bytes, code and vectors). A record of work, not a decision: every reading is the codemeister's session's, to check, and every line of the lead's cited is the lead's reading, to check. Marks: **traced** (read in the text or the files and quoted), **counted** (by script, from the files), **inferred** (a reading).*

**The wish**, quoted from `docs/decisions.md` on main, "Current wish": "We need to change the current wish to updating the core after the findings" (Nobody, allegedly, 26 November 2026, 16:46). **His warning**, from the ledger ("“Not to be used bare”, bigger in the prompts", 28 November): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP".

**In plain words.** The MIR's Agreements part answers some questions no vector asked yet: what happens when someone disowns an act (by rotating their keys) that another party had relied on (the answer is **disputed**, and both people are always named); what happens to an agreement whose ending is reached while such a dispute is open; whether an agreement can fill a spot; what an act missing from every keeper means; where a payment sits in time. This session wrote 26 new cases for those answers, each from the part's own sentences, quoted word for word. It also moved the two old cases (lines 66 and 67) to the words **met** and **not met**, as the lead had said to. A script compared everything before and after: no act already written changed a byte, and no other answer changed. Where the text does not settle an answer, nothing was written; those places are listed below, with the sentences that pull apart. No verifier code was written.

**The ground** (traced). `docs/mir/MIR.md` at e330f50e (branch `claude/amazing-goldberg-6xxlz5`, pull request 571's head): plain sha256 `657a564762e55be2cf2db22d10857fbc3ebbdba725d07899f93312fb6e4b7bf9`, as the prompt gives; 2,165 lines. Read whole: the frame (§1 to §9), Envelopes' §3, the Agreements part; Identity's rules 33 and 34, Money's §3 (payee pointer, receipt) and rules 1 to 6, Envelopes' task 11, as Agreements' rules cite them. The companion's Agreements scenarios were read for stories only. On main: `docs/lead/principles.md`, `docs/lead/what-stands-now.md`, `docs/lead/notes/2026-12-12-answers-agreements.md`, and the lead's six on pull request 564 (`docs/lead/notes/2026-11-30-answers-impact-sheet.md`, 9 December); every line of those cited is the lead's reading, to check. The base: pull request 600's head, e83e8e99 (`claude/zealous-gauss-ytsihh`), so this branch shows pull request 600's commits until that one is merged. The acts name `SPEC_DRAFT_26`, still labelled a stand-in (the lead's answer 2 of 12 December); `for` is at the inside's key 11, never in a payload; no file under `core/src` or `core/tests` changed.

**The builder** (traced). `core/examples/support/agreements_26_grammar_part.rs` (new) writes the 26 cases, each made last, in sequences of its own, so that no earlier act moves; it refuses any `decides` sentence that does not name the MIR at e330f50e. `agreements_26_grammar.rs` gains `Sc::root_raw` (a first Terms act whose payload is given whole), two asks (`disputed`, `payment_place`), the new stubs in the file's `stubs`, and the words of `obligation_met`, `dissolved` and the file's `about` and `words`. `agreements_26_grammar_form_pass.rs` makes lines 66 and 67's move (below). New answer fields, in the new cases only: `sides` (of **disputed**: `disowned`, who, the act and the rotation; `relied`, who and the act), `layer` (Identity's **not valid** beside Agreements' **disputed**, each marked as its layer's), `named_cmip` and `signatures`.

### The new cases, one line each (traced; 26, counted)

Each carries its rule (`tests`), the part's sentences at e330f50e that decide it (`decides`, each naming that commit), and the lead's answer it rests on where one gives it (`reading`).

- 5.12.10, `disputed`: "5.12.10: A's note within X, which A's rotation disowns, and on which B's note rests (it names it in `relies_on`): disputed, both sides named; Identity's not valid beside it": **disputed**, 5.12.10, none; disowned: A, with A's note within X and the rotation; relied: B, with B's note, relying on A's note; also **not valid**, Identity, rule 34, none (Identity's).
- 5.12.10, `disputed`: "5.12.10: B's note, which rests on A's note that A's rotation disowns: disputed with it, both sides named": **disputed**, 5.12.10, none; disowned: A, with A's note within X and the rotation; relied: B, with B's note, relying on A's note.
- 5.12.10, `disputed`: "5.12.10: A's note within X, which A's rotation leaves out, and on which B's note rests (it names it in `relies_on`): disputed, both sides named; Identity's not valid beside it": **disputed**, 5.12.10, none; disowned: A, with A's note within X and the rotation; relied: B, with B's note, relying on A's note; also **not valid**, Identity, rule 34, none (Identity's).
- 5.12.10, `disputed`: "5.12.10: A's note within X, which A's rotation disowns, and on which no act rests: Identity's answer alone, not valid": **not valid**, Identity, rule 34, none.
- 5.12.10, `disputed`: "5.12.10: A's note within X, which A's rotation disowns, relied on only by A's own later note: no other party's act rests on it: Identity's answer alone, not valid": **not valid**, Identity, rule 34, none.
- 5.12.10, `obligation_met`: "5.12.10: B's payment toward X's obligation landed on A's payee pointer P, which A's rotation disowns: the obligation is disputed, neither met nor not met, both sides named": **disputed**, 5.12.10, none; disowned: A, with A's payee pointer P (an act of Money, stand-in) and the rotation; relied: B, with B's receipt R, paying P (an act of Money, stand-in).
- 5.12.10, `disputed`: "5.12.10: A's payee pointer P, which A's rotation disowns, on which B's note within X rests (it names P in `relies_on`, and R in `settlement`): disputed, both sides named; Identity's not valid beside it": **disputed**, 5.12.10, none; disowned: A, with A's payee pointer P (an act of Money, stand-in) and the rotation; relied: B, with B's note naming R in settlement, relying on P; also **not valid**, Identity, rule 34, none (Identity's).
- 5.5.3, `dissolved`: "5.5.3: X's ending condition met by default (A's and B's acts that would dissolve it); B's obligation disputed (its payment, R, landed on A's pointer P, which A's rotation disowns): whether X is dissolved is disputed": **disputed**, 5.5.3, none; disowned: A, with A's payee pointer P (an act of Money, stand-in) and the rotation; relied: B, with B's receipt R, paying P (an act of Money, stand-in); also **valid**, 5.5.2(d), as shown; also **disputed**, 5.12.10, none (Agreements's).
- 5.5.3, `dissolved`: "5.5.3: beside the disputed case: X's ending condition met by default, and the K1 stub answers an open obligation not met, none disputed: not dissolved": **not dissolved**, 5.5.3, as shown.
- 5.2.5, `words`: "5.2.5: X's words, a Text act, which A's rotation disowns: the Terms stand; whether they are invalid under 5.2.2 is unchecked, with that reason": **unchecked**, 5.2.5, none.
- 5.2.5, `words`: "5.2.5: X's words, a Text act, which A's rotation leaves out: the Terms stand; whether they are invalid under 5.2.2 is unchecked, with that reason": **unchecked**, 5.2.5, none.
- 5.10.2, `fillings`: "5.10.2: X's spot, its cMIP the task 22 stub, admitting an agreement; Z signs an assent naming its position, by every one of its signers: a filling by Z, valid, naming the cMIP": **valid**, 5.10.2, as shown.
- 5.10.2, `fillings`: "5.10.2: X's spot, its cMIP the task 22 stub, admitting none; Z signs an assent naming its position, by every one of its signers: not valid, naming the cMIP": **not valid**, 5.10.2, as shown.
- 5.8.3, `at_the_where`: "5.8.3: B's assent at none of X's three keepers (each answers, none holds it): not shown at the where, naming the keepers asked": **not shown**, 5.8.3, as shown.
- 5.8.3, `at_the_where`: "5.8.3: B's assent at K1 alone of X's three keepers, its keepers' cMIP asking 2: not valid, naming the cMIP and the keepers that do not hold it": **not valid**, 5.8.3, as shown.
- 5.8.3, `at_the_where`: "5.8.3: B's assent at K1 and K2 of X's three keepers, its keepers' cMIP asking 2: valid, naming the cMIP": **valid**, 5.8.3, as shown.
- 5.14.1, `contest`: "5.14.1, task 23: B's Statement of a kind whose cMIP (the task 23 stub) declares it a contest: read by 5.14.1's standing: B is a known party: it counts": **shown**, 5.14.1, as shown.
- 5.14.1, `contest`: "5.14.1, task 23: E's Statement of a kind whose cMIP declares it a contest, E no party and no filling: not shown as an act of the agreement, naming 5.14.1": **not shown**, 5.14.1, as shown.
- 5.14.1, `contest`: "5.14.1, task 23: B's Statement of a kind whose cMIP is not held: whether it is a contest, and so whether 5.14.1's standing reads it, is unchecked": **unchecked**, 5.14.1, none.
- 5.9.1, `payment_place`: "5.9.1: B's payment R takes its place in order through B's note naming it in `settlement`, anchored to T at 40: shown, as anchored, at 40; nothing R carries places it": **shown**, 5.9.1, as anchored.
- 5.9.1, `payment_place`: "5.9.1: B's payment R, named in `settlement` by B's note, which is not anchored to T: not shown as placed against it; nothing R carries places it": **not shown**, 5.9.1, as anchored.
- 5.9.1, `payment_place`: "5.9.1: a payment out, RO, placed as a payment in: A's note made for X (under X's power of the note's kind, the K3 stub listing A) names RO in `settlement`, anchored to T at 50: shown, as anchored, at 50": **shown**, 5.9.1, as anchored.
- 5.5.3, `obligation_met`: "task 18, 5.5.3: B's obligation to pay A 100 under X: the body's cMIP (the task 18 stub) answers met from R, a valid receipt meeting the amount, with no invoice end: met": **met**, 5.5.3, as shown.
- 5.6.4, `counts_in_name`: "5.6.4: D ended by an anchoring (its K4 stub valid from point 100 of anchoring T); G's assent to Y, for D, not anchored to T: not shown as counting through D's Terms, as anchored": **not shown**, 5.6.4, as anchored.
- 5.1.2, `signature_of`: "5.1.2, 5.6.1(b): the fallback: X2 gives no power, and only J's assent to Y for X2 is held, none of K's: X2 not shown as having signed, as shown": **not shown**, 5.1.2, as shown.
- 5.8.5, `obligation_met`: "5.8.5, task 18: X states anchoring T, no anchoring of X held: whether the obligations under X are met is neither met nor not met: not shown, the Terms are not yet anchored": **not shown**, 5.8.5, as anchored.

**Stand-ins** (traced), each labelled in its case and given one line in the README: a rotation and what it leaves out or disowns (`layers.stand_ins`, `identity: rotation`; 10 cases); Money's payee pointer and receipt (`layers.money`, 14 entries in 8 cases, never Money's bytes); a keeper's fetch answer; an anchoring's points; and three new stubs, named by the part's task numbers: task 18 by receipt, task 22 for agreements, task 23 a contest. The README now maps K1 to K9 to tasks 18 to 24 by the tasks' names (draft 26, §6; the part, §5): K1 18, K2 19, K3 20, K4 21, K5 22, K7 23, K9 24; K6 and K8 none.

### Lines 66 and 67: the expected move (traced; counted)

The lead's answer 1 on pull request 564: "**The two older cases asking whether an obligation is met:** moved to **met** and **not met**, 5.5.3, in the next vectors step; a fourth kind of move, expected."
- Line 66: **valid**, 5.5.3, as anchored, the K1 stub named → **met**, 5.5.3, as anchored, the K1 stub named.
- Line 67: **not valid**, 5.5.3, as anchored, the K1 stub named → **not met**, 5.5.3, as anchored, the K1 stub named.

Their `decides` lose §3.6's sentence as P19 left it (not found at 6c4d9125) and gain the part's §2 sentence on a task's output, at e330f50e: "It is answered met or not met where it asks whether an obligation is met, dissolved or not dissolved of the agreement, and valid or not valid otherwise, …". `for_the_codemeister` gives way to `moved` (old, new, by, and what else changed). **One thing more moved in these two cases, and it is listed, not hidden:** their stand-in anchoring table held only C's assent (point 1000), though each case's reading has always said "an anchoring of v1 to anchoring T is added to it, so v1 is not provisional (5.8.5)", and line 66's reason "from the anchorings of v1 and of her assent". v1's row (point 900) is added. Without it, the part's 5.8.5 would answer the obligation **not shown** ("an obligation under them is neither met nor not met but **not shown**, with that reason"), not **met**. No act byte moved for it (question 2).

### The proof that nothing else moved (counted, by script)

Before anything changed, the four files were saved outside the repository; after, a script compared every case by name: each act's label, id and bytes; each answer and `also`; every other field.

```
valid.json identical bytes
invalid.json identical bytes
reference-payloads.json identical bytes
grammar cases before 145, after 171; only before 0, only after 26
acts of existing cases: 632, byte for byte the same: 632
existing answers (answer and also) the same: 143 of 145
moved, expected (lines 66 and 67):
   line 66: valid -> met, 5.5.3, as anchored -> as anchored
   line 67: not valid -> not met, 5.5.3, as anchored -> as anchored
moved otherwise: 0
other fields that differ in existing cases:
   decides: line 66, line 67
   for_the_codemeister: line 66, line 67
   layers: line 66, line 67
   moved: line 66, line 67
file-level field differs: about
file-level field differs: asks
file-level field differs: stubs
file-level field differs: words
new cases: 26
```

The four file-level fields are the new asks, the new stubs, and the words of `about` and `words`. Nothing is listed under "moved otherwise".

### Where the text does not settle an answer (traced; nothing written for these)

1. **An act at none of the keepers, where the Terms name one.** The part, 5.8.3: "**One keeper or several.** An act that is at none of the keepers named, one or several, is an absence, never a no: it is **not shown** at the where, naming the keepers asked". A live case answers that very story otherwise: "5.8.2: an act not at the where: keeper K, the one keeper named, does not hold B's note: not valid, by default", from draft 26's 5.8.2 and 5.8.3 as they stood. Writing the one-keeper case would put two answers to one story in the file, and moving the live case is a move beyond the one expected. So the three cases of several keepers are written, and the one-keeper case is not (question 1).
2. **Two answers of one anchoring that contradict each other.** The part settles the word, 5.8.5: "Where the verifier holds no answer from the anchoring the Terms name, or holds two that contradict each other, every answer that rests on it is **unchecked**, and not as shown." But it gives no form for an anchoring's answer: 5.8.5, "What an act is anchored on is the Module's, and how an anchoring is identified is the anchoring task's (Envelopes, task 11)"; §6, "**How an act is anchored** (5.8.5, 5.6.4): what the Module named gives, through the anchoring task (Envelopes, task 11), as an act's anchoring, and how a verifier holds it"; Envelopes, task 11: "The cMIP says what an anchoring is, how two anchorings on one Module compare". What makes two of its answers contradict is the anchoring cMIP's, and the stand-in table has no form to write it in (question 7).
3. **Two qualifiers in one answer** (the lead's answer 5 on pull request 564: "the codemeister's form, a second answer in `also`, no new field; it is the vectors' form, not the text's"). The part at e330f50e carries no clause giving one answer two qualifiers: its §2 gives "the qualifiers as shown, as anchored and per anchoring, and relied on, set aside, where 5.5.3, 5.8.5 and 5.12.6 say", and each rule written gives one. Waiting for the text (question 4).
4. **Whether Terms whose words were disowned are disputed.** 5.2.5: "whether they are disputed is 5.12.10's, an answer of **disputed** naming both sides as 5.12.10 says". 5.12.10 reaches "An act made within an agreement, or a payee pointer a party's receipt paid for it", resting on it "as 5.12.6 reads "rests on": it names it, in `terms`, `for` or `relies_on`, or was made within or for an agreement of that act's branch". The words are a Text act made before the Terms (5.2.2: "The Text act comes first"), named by the Terms' `body`; an assent names the Terms in `terms`, not the words. Whether the words are "made within an agreement", and whether an assent rests on them, are not said. The **unchecked** answer, which 5.2.5 settles, is written; **disputed** is not (question 5).
5. **Whether a receipt rests on the pointer it paid.** 5.12.10 names "a payee pointer a party's receipt paid for it", then asks that another party's act rest on it "as 5.12.6 reads "rests on"" (`terms`, `for`, `relies_on`, or made within or for an agreement of its branch). A receipt names the pointer in `paid` (Money, §3, "Receipt": "`paid` | yes | the pointer entry paid"), none of those. The obligation's answer is settled apart ("An obligation whose payment landed on a pointer its payee disowned is disputed: neither met nor not met") and is written; the pointer's own **disputed** is written only where B's Statement names P in `relies_on` (question 6).
6. **A payout through a Statement that does not count in the agreement's name.** 5.9.1: "A payment out is placed as a payment in: by a Statement made for the agreement, naming the payout's receipt in `settlement`, anchored." 5.6.3: "An act with `for` … counts only as 5.6.1(b) says". Whether a Statement made for the agreement places a payout even where it counts in no name is not said; the case written gives X a power for it, so it counts either way (question 9).
7. **The qualifier of disputed** (written, but on a reading). §2: "the qualifiers … where 5.5.3, 5.8.5 and 5.12.6 say"; 5.12.10 names none, and 5.5.3's **as shown** is for "Answers of absence". The frame's §5: "**As shown**: as far as the acts this verifier holds show, naming what the answer rests on". Written `none` (question 3).

### The rules of the part's §4 with no live vector (counted, by script)

A rule is live where a case names it as the rule it tests or answers under (`tests`, `answer.rule`, `also[].rule`), or among a checker answer's rule, `invalid` entries and notes; the rules are those numbered 5.x.y in the Agreements part at e330f50e.

```
before this work:
rules of the part's §4 (5.x.y) at e330f50e: 49
with a live vector naming it: 36
quoted in decides only, named by none: 4 5.1.1 5.5.1 5.8.1 5.13.2
neither named nor quoted: 9 5.8.6 5.9.1 5.10.1 5.10.3 5.10.7 5.12.1 5.12.2 5.12.9 5.12.10
after:
rules of the part's §4 (5.x.y) at e330f50e: 49
with a live vector naming it: 38
quoted in decides only, named by none: 4 5.1.1 5.5.1 5.8.1 5.13.2
neither named nor quoted: 7 5.8.6 5.10.1 5.10.3 5.10.7 5.12.1 5.12.2 5.12.9
```

5.9.1 and 5.12.10 are gained (49 rules, where P20 counted 48 in draft 26: the part adds 5.12.10). Of the eleven left (inferred): 5.12.9 is client conformance; 5.1.1 (Terms carrying `for`) has its checker case only, by the lead's answer 4 of 12 December ("no grammar case of the core's"); 5.12.1 and 5.12.2 say what a fork is, which the fork cases use under 5.7.2, 5.5.5 and 5.12.3 to 5.12.7; 5.5.1, 5.8.1 and 5.13.2 are quoted by cases that answer under other rules; 5.8.6, 5.10.1, 5.10.3 and 5.10.7 have no case that names them.

### The checks (counted unless marked)

- Every existing case's acts byte for byte the same (632 of 632), every existing answer the same (143 of 145) but lines 66 and 67; "moved otherwise": 0 (above). `valid.json`, `invalid.json` and `reference-payloads.json` are byte for byte as before.
- `cargo test -p mor-core --locked`: 35 runs, 579 passed, 0 failed, 1 ignored (`verifier2_export`), as on pull request 600; verifier 2's own tests unchanged (no file under `core/tests` changed).
- `gen_vectors_26` run twice, into the repository and into a scratch directory: the same bytes (`diff -r`), and the files written are those committed. `gen_vectors` then leaves every other layer's files unchanged (`git status`: only this work's files).
- Quotations: 85 `decides` places name the MIR at e330f50e (83 in the new cases, 2 in lines 66 and 67), 40 distinct sentences, every one found word for word in `docs/mir/MIR.md` at e330f50e by script (`git show e330f50e:docs/mir/MIR.md`); no new case quotes another text. Every other `decides` is as it was.
- Counts, from the files: grammar 145 → 171 cases, 632 → 742 acts (110 new); stubs 8 → 11; asks 23 → 25; the checker's files and the reference payloads unchanged.
- A scan of the lines this work adds: no personal name, no "/Users/", no server or onion address, no port, no key; the only 64-hex strings outside the files' ids are the MIR's plain sha256, and every id is a test stand-in from a fixed label.

### Questions, one batch, those that change an answer first

1. **The live one-keeper case** ("5.8.2: an act not at the where: keeper K, the one keeper named, does not hold B's note: not valid, by default"). The part's 5.8.3 now answers it **not shown** at the where, naming K: "An act that is at none of the keepers named, one or several, is an absence, never a no". *Lean:* move it, as an expected move at the next vectors step, to **not shown**, 5.8.3, as shown, naming K, and quote the part; until then it stays, marked here.
2. **Lines 66 and 67's anchoring table.** v1's anchoring (point 900) is added, as their reading always said. Without it the part answers **not shown**, "not yet anchored". *Lean:* keep the row; it makes the table say what the case says.
3. **The qualifier of disputed.** Written `none` (the part's §2 gives qualifiers only where 5.5.3, 5.8.5 and 5.12.6 say). *Lean:* none; **as shown** would read a dispute as an absence.
4. **Two qualifiers in one answer.** No clause in the part. *Lean:* one clause from the scribe at the closing pass; then the second answer in `also`, as the lead's answer 5 gives the form.
5. **Terms whose words were disowned: disputed?** *Lean:* one clause from the scribe saying whether the words are an act 5.12.10 reaches, and whether an assent to the Terms rests on them; until then, **unchecked** only.
6. **A receipt resting on the pointer it paid.** *Lean:* 5.12.10's own words, "a payee pointer a party's receipt paid for it", read the payment as the reliance; one clause naming `paid` beside 5.12.6's fields at the closing pass; until then, the pointer's **disputed** only where a Statement names it in `relies_on`.
7. **Two contradicting answers of an anchoring.** *Lean:* wait for the anchoring cMIP's form (Envelopes, task 11); no stand-in invented for it.
8. **The vectors' new forms:** the asks `disputed` and `payment_place`; the answer fields `sides`, `layer`, `named_cmip`, `signatures`; the new stubs named by task number (18, 22, 23) while the old keep their K-names. *Lean:* keep, labelled; the codemeister's form, not the text's.
9. **The payout.** Written with a power, so the Statement made for X counts in X's name. *Lean:* as written; the case where it counts in no name waits for a clause.
10. **The fallback with one signer's act** repeats v2 51's answer (**not shown**, 5.1.2, as shown), now from the part's words. *Lean:* keep both; v2 51 moves to the part's words at the one re-signing, when `AGREEMENTS` gets a value.

## Vectors for what the text gained

*17 December 2026, by a session under the codemeister of MOR (Machine, allegedly, narrow hat: bytes, code and vectors). A record of work, not a decision: every reading is the codemeister's session's, to check, and every line of the lead's cited is the lead's reading, to check. Marks: **traced** (read in the text or the files and quoted), **counted** (by script, from the files), **inferred** (a reading).*

**The wish**, quoted from `docs/decisions.md`: "We’re working towards a final draft." (Nobody, allegedly, 10 December 2026, 16:59). **His warning** ("“Not to be used bare”, bigger in the prompts"): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP". **The task**, the MOR lead's note of 14 December (`docs/lead/notes/2026-12-14-for-the-codemeister-after-the-merge.md`, piece 3), to check: "Held by you since 12 December, each answer from the MIR as merged, nothing where the text does not settle it".

**In plain words.** The MIR as merged says more than the part did when the last vectors were written. An act missing from the one keeper the Terms name is now an absence ("not shown"), not a refusal ("not valid"). A "disputed" answer now carries "as shown". Words that their signer disowned, and that another party's assent rests on, are disputed. A receipt rests on the pointer it paid. Where one answer would carry two qualifiers, it is given twice, each with its own. A body's cMIP may answer "none" about obligations. The payer of a receipt is the one the invoice names in `to`. This session wrote six new cases for these, and moved seven live cases whose answer the text now gives differently; each moved case keeps its old answer, its old quotations and its old reading inside `moved`. A script compared every case before and after: no act changed a byte, and nothing moved but what is listed. Where the text can be read two ways, nothing was written; those places are the questions below. No verifier code was written.

**The ground** (traced). `docs/mir/MIR.md` on main, last changed at b1c8382: plain sha256 `b58543924ad8c4eac84c258cbcb2c63a4d24ee3b77c60e603dd23b8e48411b99`, checked before starting. Read: the Agreements part whole; the frame's "The answers" and "Sockets"; Money's §2, §3 and rules 1 to 16; Identity's rule 34. Every answer is from those sentences, never from code or an older draft. Agreements' rules are cited by number; the frame, Identity and Money by part and title (the frame, "The answers"; Identity, rule 34, "Acts left out or disowned are not valid"; Money, rule 11, "Who brings a receipt in"). The acts still name `SPEC_DRAFT_26`, a stand-in. No file under `core/src`, `core/tests`, `docs/mir`, `spec/`, `wasm/` or `.github/`, and not the ledger, changed.

**The builder** (traced). `core/examples/support/agreements_26_grammar_text.rs` (new): the six cases, each made last, in sequences of its own; the seven moves, applied by name after every other case is built (`apply_moves`), touching answers, `decides` and `reading` only, never an act; and a check that every quotation is found word for word in `docs/mir/MIR.md` while that file is still the MIR at b1c8382 (by its plain sha256). `agreements_26_grammar_part.rs`: its helpers made visible to the new module (`pub(super)`), no output changed. `agreements_26_grammar.rs`: the new module called, its two stubs added to the file's `stubs`, one clause added to `about`. The README gains a paragraph, the invoice stand-in and the two stubs.

### A. The moves of live cases (traced; counted)

Each moved case carries `moved`: `on`, `old`, `new`, `by` (the lead's note, quoted), `why` (the MIR at b1c8382, quoted), and what it carried before (`decides_before`, `reading_before`, `reason_before`). Its `decides` now quotes the MIR at b1c8382 only.

1. **The one-keeper case**, "5.8.2: an act not at the where: keeper K, the one keeper named, does not hold B's note: not valid, by default; it is no act of the agreement": **not valid**, 5.8.3, as shown → **not shown**, 5.8.3, as shown, naming K, the keeper asked. Decides: 5.8.3, "**One keeper or several.** An act that is at none of the keepers named, one or several, is an absence, never a no: it is **not shown** at the where, naming the keepers asked; **not valid** is for an act at some of several keepers and not at as many as the socket asks." The name keeps its old words: it is the case's key, and `moved` says what changed.
2. **Disputed, as shown.** 5.12.10: "An act made within an agreement, or a payee pointer a party's receipt paid for it (Money, rules 4 and 5), … is **disputed**, **as shown**: the answer rests on the acts held, the rotation and the act relied on." Moved, `none` → **as shown**, each **disputed**, 5.12.10:
   - "5.12.10: A's note within X, which A's rotation disowns, and on which B's note rests …";
   - "5.12.10: B's note, which rests on A's note that A's rotation disowns: disputed with it, both sides named";
   - "5.12.10: A's note within X, which A's rotation leaves out, and on which B's note rests …";
   - "5.12.10: B's payment toward X's obligation landed on A's payee pointer P, which A's rotation disowns: the obligation is disputed …";
   - "5.12.10: A's payee pointer P, which A's rotation disowns, on which B's note within X rests …".
   **The one under 5.5.3** ("5.5.3: X's ending condition met by default …: whether X is dissolved is disputed"): its own answer, **disputed**, 5.5.3, keeps `none`: neither 5.5.3 nor 5.12.10 gives the dissolution's disputed a qualifier in so many words (question 1). Its second `also`, the obligation's **disputed**, 5.12.10, is the same answer as the fourth case above, and moves with it, `none` → **as shown**, listed in its `moved`.
3. **Found by reading** (B's sentences reaching live cases):
   - "5.12.10: A's payee pointer P, which A's rotation disowns, on which B's note within X rests (it names P in `relies_on`, and R in `settlement`) …": B's receipt R, held in the case, names P in `paid`, and on the MIR at b1c8382 a receipt rests on what it names in `paid` (5.12.10: "or, a receipt, in `paid` (Money, §3)"); "who relied, the signer of the act that rests on it, with that act". So `sides.relied` gains B, with R, beside B's note, and the reason says so. Word and rule unchanged; listed in `moved.also_moved`.
   - The live 5.2.5 cases ("X's words, a Text act, disowned by A's key change …"; "… which A's rotation disowns …"; "… which A's rotation leaves out …") hold no other party's assent: their **unchecked** stands. No live case answers whether disowned words are disputed. Nothing else found.

### B. The new cases, one line each (traced; 6, counted)

Each carries its rule (`tests`), the sentences that decide it, naming the MIR at b1c8382 (`decides`), and its story in its name.

1. 5.2.5 with 5.12.10, `disputed`: "X's words, a Text act, which A's rotation disowns, and on which B's assent rests (it names X in `terms`, and X names the words in `body`): the words disputed, as shown, both sides named; Identity's not valid beside it; the Terms unchecked as to 5.2.2": **disputed**, 5.12.10, as shown; disowned: A, with the words and the rotation; relied: B, with B's assent; also **not valid**, Identity, rule 34 (Identity's), and **unchecked**, 5.2.5, of X. Decides: 5.2.5, "… words whose signer's rotation left them out or disowned them, on which another party's assent rests (it names the Terms in `terms`, and the Terms name the words in `body`), are **disputed**, both sides named, by 5.12.10's own terms." **Beside it, the case with no other party's assent, is live**: "5.2.5: X's words, a Text act, which A's rotation disowns: the Terms stand; whether they are invalid under 5.2.2 is unchecked, with that reason" (and its twin, "left out"): nothing added.
2. 5.12.10, `disputed`: "A's payee pointer P, which A's rotation disowns, paid by B's receipt R toward B's obligation under X (R names P in `paid`), no Statement naming P: disputed through the receipt alone, as shown, both sides named; Identity's not valid beside it": **disputed**, 5.12.10, as shown; disowned: A, with P and the rotation; relied: B, with R; also **not valid**, Identity, rule 34.
3. Two qualifiers, `act_stands`: "5.12.6, 5.8.5, two qualifiers: X names anchoring T; A's line forks, B's note M rests on A's second note, which A's resolve sets aside; every act anchored: M stands, relied on, set aside, and, a second answer beside it, as anchored": **shown**, 5.12.6, relied on, set aside; also **shown**, 5.12.6, as anchored. The place: §2, "Where one answer would carry two qualifiers, a second answer is given beside the first, each with its own."; 5.12.6, "A verifier MUST show that act, and every answer resting on it, as **relied on, set aside**."; 5.8.5, "Where Terms name an anchoring, a verifier counts an act under them only once that act is anchored to it." and "Every verifier uses the anchoring the Terms name for that agreement's answers that turn on an anchoring, … and qualifies them **as anchored**". A line's fork, not two attempts to dissolve: under an anchoring those are ordered and no fork (5.5.5). Form: the second answer in `also`, no new field.
4. Task 18, `dissolved`: "X's ending condition met by default …; the body's cMIP (the task 18 stub, none) answers its part about obligations "none": X dissolved": **dissolved**, 5.5.3, as shown, the stub named. **The other story is live**: "5.5.3: the ending condition valid by default; the K1 stub's parameters give no part about obligations: not shown" (**not shown**, 5.5.3, "the body gives no part about obligations"), the answer 5.5.3 still gives: nothing added.
5. Money's rule 11, `obligation_met`: "B's obligation to pay A 100 under X; A's invoice I names B in `to`; B's receipt R answers I and meets 100: the payer is B: met": **met**, 5.5.3, as shown, the task 18 stub by invoice named.
6. Money's rule 11, `obligation_met`: "… A's invoice I names none in `to`; two receipts of one payment, R1 answering I and R2 answering I2, on a rail whose proof binds no purpose: Money answers the purpose not shown: met not shown from that receipt": **not shown**, 5.5.3, as shown. Money's answer is a stand-in ("the purpose is not shown, naming Money, rule 11"); Money's own vectors for rule 11 are not these.

**Left out** (traced): none of B's asks was left out for want of a field or a form. Not written as cases of their own, for the reasons in questions 3 and 4: B's assent that rests on the disowned words, and whether the Terms themselves are disputed.

**Stand-ins** (traced), each labelled in its case: a rotation (2 cases); Money's payee pointer, invoice and receipt (`layers.money`, never Money's bytes; an invoice is a new stand-in type, its fields as Money's §3 names them, and a receipt's stand-in may give `answers`, the rail Module's field 13 and that two receipts are of one payment); an anchoring's points (1 case); two new stubs of task 18, "none" and "by invoice". **For tests only.**

### C. 5.6.4 and 5.8.5, as reworded: every live case under either (traced; nothing written)

| Case | Answer | The sentence that decides it now (the MIR at b1c8382) |
| --- | --- | --- |
| line 29: no keeper named; the reader holds an anchoring of its own … | valid, 5.8.5, per anchoring (beside valid, 5.4.1, as shown) | 5.8.5: "it gives the answer of a keeper or an anchoring of a reader's own choosing, or of one named only by a rule the parties never signed, only as that reader's, named so, and never as the Terms' own." |
| line 78: Terms naming keeper K …; the reader's anchoring X shows neither … | not shown, 5.8.5, per anchoring (beside valid, 5.4.1, as shown) | the same sentence |
| 5.8.5: Terms that state anchoring T, no anchoring of them held: not shown, not yet anchored … | not shown, 5.8.5, as anchored | 5.8.5: "Until the Terms themselves are anchored, it counts nothing under them and answers **not shown**, **as anchored**, with the reason "not yet anchored"." |
| 5.8.5: Terms that state anchoring T, anchored to it: shown, as anchored | shown, 5.8.5, as anchored | 5.8.5: "Once they are anchored, a verifier reads them from their anchoring, …"; "… and qualifies them **as anchored**" |
| 5.6.4: G's assent …; shown after the acts that dissolve D: not valid, naming 5.6.4 | not valid, 5.6.4, as shown | 5.6.4: "A verifier MUST answer from the order the acts show (5.13), **as shown**." "Where it is shown after them, the answer is **not valid**, naming this rule." |
| 5.6.4: G's assent …; the acts that dissolve D shown after it: it counts | shown, 5.6.4, as shown | 5.6.4: "Where the acts that dissolve the agreement are shown after it, the act counts." |
| 5.6.4: G's assent …; nothing shows the order: not shown | not shown, 5.6.4, as shown | 5.6.4: "Where nothing shows their order, it is **not shown** as counting through those Terms." |
| 5.6.4: D ended by an anchoring …; G's assent … anchored at 150: not valid | not valid, 5.6.4, as anchored | 5.6.4: "Where the Terms name an anchoring, the order is read only from the act's own anchoring to it (5.8.5), **as anchored**."; "Where it is shown after them, the answer is **not valid**, naming this rule." |
| 5.6.4: D ended by an anchoring …; G's assent … anchored at 50: it counts | shown, 5.6.4, as anchored | the anchoring sentence; "Where the acts that dissolve the agreement are shown after it, the act counts." |
| 5.6.4: D ended by an anchoring …; G's assent …, not anchored to T | not shown, 5.6.4, as anchored | 5.6.4: "An act not anchored to it is **not shown** as counting through those Terms, **as anchored**, with the reason that it is not anchored." |
| 5.8.5: Terms that state anchoring T, no anchoring of them held: provisional …: B's assent not shown as counting | not shown, 5.8.5, as anchored | 5.8.5: "Until the Terms themselves are anchored, it counts nothing under them and answers **not shown**, **as anchored**, with the reason "not yet anchored"." |
| 5.8.5: X states anchoring T, anchored at 20; B's assent … anchored at 10: counted from point 20 | shown, 5.8.5, as anchored | 5.8.5: "Once they are anchored, a verifier reads them from their anchoring, and counts an act made while they were provisional from the later of its own anchoring and theirs." |
| 5.8.5: X states anchoring T, from which the verifier holds no answer … | unchecked, 5.8.5, none | 5.8.5: "Where a verifier holds no answer from the anchoring the Terms name, or holds two that contradict each other, it answers **unchecked** for every answer that rests on it, and not as shown." |
| 5.8.5, task 18: X states anchoring T, no anchoring of X held: … not shown | not shown, 5.8.5, as anchored | 5.8.5: "until their own anchoring to it is shown, they are provisional, and a verifier answers an obligation under them neither met nor not met but **not shown**, with that reason (task 18)." |

**Verdict:** no answer of a live case under 5.6.4 or 5.8.5 moves by the rewording; every sentence above was found word for word at b1c8382 by script. One reading touches some of them (question 2): it would add a second answer, not change one.

### The proof (counted, by script)

Before anything changed, the four files were saved outside the repository; after, a script compared every case by name: each act's label, id and bytes; each answer and `also`; every other field.

```
valid.json identical bytes
invalid.json identical bytes
reference-payloads.json identical bytes
grammar cases before 171, after 177; only before 0, only after 6
acts of existing cases: 742, byte for byte the same: 742
existing answers (answer and also) the same: 164 of 171
moved, expected (listed in `moved`):
   5.8.2: an act not at the where: keeper K, the one keeper named, does not hold B's note: no...
      not valid, 5.8.3, as shown -> not shown, 5.8.3, as shown
      answer 0: fields that differ: reason, word
   5.12.10: A's note within X, which A's rotation disowns, and on which B's note rests (it na...
      disputed, 5.12.10, none -> disputed, 5.12.10, as shown
      answer 0: fields that differ: qualifier
   5.12.10: B's note, which rests on A's note that A's rotation disowns: disputed with it, bo...
      disputed, 5.12.10, none -> disputed, 5.12.10, as shown
      answer 0: fields that differ: qualifier
   5.12.10: A's note within X, which A's rotation leaves out, and on which B's note rests (it...
      disputed, 5.12.10, none -> disputed, 5.12.10, as shown
      answer 0: fields that differ: qualifier
   5.12.10: B's payment toward X's obligation landed on A's payee pointer P, which A's rotati...
      disputed, 5.12.10, none -> disputed, 5.12.10, as shown
      answer 0: fields that differ: qualifier
   5.12.10: A's payee pointer P, which A's rotation disowns, on which B's note within X rests...
      disputed, 5.12.10, none -> disputed, 5.12.10, as shown  (and: the side who relied: B's receipt R, held, names P in `paid`, and rests on P; it is named beside B's note)
      answer 0: fields that differ: qualifier, reason, sides
   5.5.3: X's ending condition met by default (A's and B's acts that would dissolve it); B's ...
      also, the obligation: disputed, 5.12.10, none -> also, the obligation: disputed, 5.12.10, as shown
      answer 2: fields that differ: qualifier
moved otherwise: 0
other fields that differ in existing cases:
   decides: 7 case(s)
   moved: 7 case(s)
   reading: 6 case(s)
file-level field differs: about
file-level field differs: stubs
new cases: 6
counts: grammar 171 -> 177 cases, 742 -> 766 acts (24 new); stubs 11 -> 13; asks 25 -> 25
MIR at b1c8382, plain sha256 b58543924ad8c4eac84c258cbcb2c63a4d24ee3b77c60e603dd23b8e48411b99
quotations: 70 `decides` places in new and moved cases name the MIR at b1c8382, 35 distinct sentences; not found word for word: 0
```

The six cases whose `reading` differs lost the line "the qualifier: … written `none`, the codemeister's session's reading", kept in `moved.reading_before`; the 5.5.3 case gains one line saying why its own answer keeps `none`. The file-level fields are the two new stubs and one clause of `about`.

Rules of Agreements' §4 with a live vector (a case names it in `tests`, `answer.rule` or `also[].rule`, or a checker answer's rule, `invalid` entries or notes), the rules numbered 5.x.y at b1c8382:

```
before:
rules of Agreements' §4 (5.x.y) at b1c8382: 49
with a live vector naming it: 38
quoted in decides only, named by none: 4 5.1.1 5.5.1 5.8.1 5.13.2
neither named nor quoted: 7 5.8.6 5.10.1 5.10.3 5.10.7 5.12.1 5.12.2 5.12.9
after:
rules of Agreements' §4 (5.x.y) at b1c8382: 49
with a live vector naming it: 38
quoted in decides only, named by none: 4 5.1.1 5.5.1 5.8.1 5.13.2
neither named nor quoted: 7 5.8.6 5.10.1 5.10.3 5.10.7 5.12.1 5.12.2 5.12.9
```

No rule is gained: every new case answers under a rule already live.

The checks:
- `cargo test --workspace --locked`: 39 runs, 580 passed, 0 failed, 1 ignored.
- `gen_vectors_26` run into the repository and again into a scratch directory: every file it writes the same bytes (`cmp`), and the files are those committed. `gen_vectors` then leaves every other vector file unchanged (`git diff --exit-code` on `core/vectors` but `agreements-26/grammar.json`).
- `python3 core/vectors/check.py`: "all 569 vectors agree (391 verdict vectors judged here)" (its `.pyc` files restored and removed after).
- `cargo build -p mor-wasm --target wasm32-unknown-unknown --locked`: passes.
- A scan of the lines this work adds (1,910): no personal name, no "/Users/", no server or onion address, no port (the one match is a time, 16:59), no key; the only 64-hex strings that are not ids in the files are four plain sha256 of texts (the MIR at b1c8382, at e330f50e and at 4b21bc72, and draft 26), on lines the builder rewrites; every id is a test stand-in from a fixed label.

### Questions, one batch, those that change an answer first

1. **The dissolution's disputed (5.5.3): `none` or as shown?** 5.5.3: "and answers **disputed** for whether the agreement is dissolved"; 5.12.10: "is **disputed**, **as shown**" (of the act) and "Every answer of disputed, of that act and of all that rests on it, names both sides"; §2 gives qualifiers "where 5.5.3, 5.8.5, 5.12.6 and 5.12.10 say". Readings: (a) as shown, the dissolution's answer resting on the acts held, the rotation and the act relied on; (b) none, no sentence giving it one. *Lean:* (a), by one clause in 5.5.3. A verifier's answer changes (its qualifier) in one live case.
2. **As shown and as anchored together.** §2, *A task's output*: "where it rests on the acts held, as shown"; task 18: "met or not met, with its ground, as anchored to the anchoring its Terms name"; 5.8.5: "qualifies them **as anchored**"; and now "Where one answer would carry two qualifiers, a second answer is given beside the first". Readings: (a) as anchored takes the place of as shown where the anchoring the Terms name decides; (b) both, so lines 66 and 67 (**met**, **not met**, as anchored) and the anchored answers of 5.6.4, 5.8.5 and 5.9.1 each gain a second answer, as shown. *Lean:* (a), one clause; nothing written on either reading. If (b), about a dozen live cases gain an `also`.
3. **Who else is disputed with the words** (5.2.5). B's assent rests on the words (5.2.5's own parenthesis), and "What rests on a disputed act is disputed with it" (5.12.10): the assent would be **disputed** with them. And 5.2.5's "whether they are disputed" has "the Terms" for its subject before the colon, the words after it. *Lean:* the assent disputed with them, a case at the next step; the Terms read as standing (5.2.5: "the Terms stand"), the words alone disputed. A verifier's answer for the assent changes from none written to **disputed**.
4. **The place of the two qualifiers.** Written where 5.12.6 ("every answer resting on it, as **relied on, set aside**") and 5.8.5 ("answers that turn on an anchoring … **as anchored**") both reach one answer: an act that stands under 5.12.6, under Terms naming an anchoring. *Lean:* right; if 5.8.5 is read as not reaching it, the case's `also` goes.
5. **The disputed of what rests, and of the obligation, as shown.** Moved with the act's own answer: "What rests on a disputed act is disputed with it." and "An obligation whose payment landed on a pointer its payee disowned is disputed" carry no qualifier themselves; read as within 5.12.10's answer, "**as shown**". *Lean:* as moved.
6. **"paid for it"** (5.12.10). The receipt is tied to X here through X's body's cMIP, which names it for B's obligation; a receipt carries `for` only where an agreement is payer or payee (Money, rules 4 and 11). *Lean:* "paid for it" is paid toward an obligation under the agreement, as written.
7. **Rule 11's not shown: its qualifier and rule.** Written **not shown**, 5.5.3, as shown (§2: "where it rests on the acts held, as shown"), the rule named 5.5.3 as every obligation case names it, though the sentence is task 18's. *Lean:* keep.
8. **The vectors' new forms**: the invoice stand-in; the two stubs of task 18; `moved.also_moved`, `decides_before`, `reading_before`, `reason_before`. *Lean:* keep, labelled; the codemeister's form, not the text's.

Still waiting, not this session: two contradicting answers from one anchoring (Envelopes, task 11); Terms carrying `for` in a grammar case; the one re-signing.
