# Pass S3: say it once, and the tables. The scribe's report

The wish of the stint, in the words of Nobody, allegedly: "We're working towards a final draft." The brief: same content, fewer places, in rows. The scribe is a fresh session; this report records its work. Nothing in it is a decision about the protocol: every difference found is reported under (3), (6) or (9) and the text left as it was.

## (1) The result and the guard's counts

`docs/mir/next/MIR.md`, sha256 `5f80cd141888a3783624d57d7d0273b6be6e7288535335024f87da84f49dd00a`, 1,986 lines, from the base on `origin/main` (sha256 `abb30be2d51c710f979208e2d12df102dd463e1f23cb422cbe6f4b01e914d71c`, 1,787 lines). The guard `docs/mir/next/check-dedup.py` passes, 132 checks, and prints:

| count | before | after |
| --- | --- | --- |
| blocks | 865 | 876 |
| normative sentences (MUST, MUST NOT, SHOULD, MAY) | 294 | 294; none new, none lost |
| words | 63,433 | 64,900 |

Dedups by item: 1.1, three copies; 1.2, five; 1.3, three; 1.4, four; 1.5, two (the frame's sentence and the split): 17 places edited. Copies that differ, left whole: none; three differences inside item 1.1's copies, deduplicated and flagged under (3). Tables written: 22, that is 6 answers tables (15, 18, 30, 58, 23 and 6 rows), 2 check-order tables (12 and 8 rows) and 14 format tables given the column `required`. CDDL against table: 1 mismatch. The edits, old and new block in full, are `docs/mir/next/pass-3-edits.md` (42 entries); the copies side by side are `docs/mir/next/dedup-comparison.md`. The words grow because a table repeats its answer word on every row and because the frame's new subsection is new prose; the places shrink.

## (2) The dedups

- **1.1 The numbered line.** Kept once in the frame, §3, new subsection Numbered lines (result line 159). Dropped from Identity's Which value counts (base line 675), Envelopes' rule 15 (906) and Money's rule 1 (1086); each keeps its specifics and points "(the frame, §3, Numbered lines)". None of the three copies carried MUST, MUST NOT, SHOULD or MAY: the brief's "MUST of the three copies" had none to keep, and no normative sentence moved.
- **1.2 The everyday act.** Kept in Identity's §2 definition (base line 325) and rule 7. Dropped from Text (716), Envelopes (814), Money (1016), Agreements (1207) and Development (1572); each now reads "an everyday act (Identity, §2)", Agreements keeping "; each is public or private as its signer chooses (the frame, §3)". Text's copy said less than the other four (no "carrying `signer`, `binding` and `prev`"), nothing other.
- **1.3 Scheme 3.** Kept in the frame, §9 (277). Identity's table paragraph (357) now ends "Scheme 3 is named and not given (the frame, §9)."; the form line (360) says "3 is named and not given (the frame, §9), and a hash, ..." and lost no word; Envelopes' §6 (955) ends "after scheme 3 (the frame, §9)."
- **1.4 The fingerprint fixed at the freeze.** Kept in the frame, §9 (276). Text (781), Envelopes (954), Money (1138) and Agreements (1516) now open "**The fingerprint of this part** (the frame, §9); an act of ... names it at field 0 of the inside", Money and Agreements naming their value after a colon, Money keeping its declaration clause. Identity's §6 has no such bullet and Development's none in this form (its rule 26 is the recipe), so the brief's "each part's §6 opening bullet" was four bullets.
- **1.5 The route to a Text act.** The frame's §4 `text` (182) keeps its rule and says, for the enumeration, "The route is each layer's: each part names, in its §3, the field by which its acts reach their Text act." Each part's route bullet says at least what the enumeration said of it (dedup-comparison.md, 1.5), so no words moved. The one split: Envelopes' route sentence left the §8 kind-line bullet (970), verbatim, for a bullet of its own, "**The route to a text.**", last of Envelopes' §3 conventions; the kind line stays in §8.
- **1.6 Anything else.** Nothing else was word for word the same with a place that could point; the pairs read are under (7).
- **Pointer edit, one.** Identity's rule 23 said "is read as rule 5 says: as shown, naming the attempt", naming rule 5 for the block that stood under it; the block now stands in §7, and the pointer says "as §7 says".

## (3) Copies that differ

None was left whole: the three copies of item 1.1 are deduplicated, and three differences inside them were judged not to change the rule and are flagged here for the lead (the copies whole, with every word marked: dedup-comparison.md, 1.1).

- Identity (base line 675): "are a fork from that point, from the start for two of version 1, so that none counts;" against Envelopes (906): "..., so that none counts from there;". The frame carries Envelopes' "from there"; both copies went on "a client uses the last act before the fork".
- Money (1086): "Two payee pointer acts naming one `previous`, or two of version 1, are a fork: a client uses the last act before the fork and displays the fork to the payee", with no "from that point, from the start for two of version 1, so that none counts", and "displays the fork to the payee" where Identity and Envelopes say "warns the owner". Money keeps its own words, "A client displays a fork of the line to the payee, who resolves it by rotating."; the frame's "warns the owner" now reaches Money's line too, by the pointer.
- Money (1086): "a fork behind an act the payee's later rotation kept" against "the owner's later rotation kept" in the other two. The frame says "owner"; of Money's line the owner is the payee, which may be an agreement (Money, rule 4).

## (4) The frame's subsection, and the three residues

Written in the frame's §3, after Chains:

> ### Numbered lines
>
> - **Numbered line**: a line of acts of one type by which a value is stated and replaced: each act carries a version and, after the first, names the act before it in the field its format gives. Three lines are numbered, each read by its own part: Identity's routes, Envelopes' encryption key and Money's payee pointer; the part says what the line is of, which field names the act before, and what is read of the act that counts.
> - A verifier follows a numbered line from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked line counts. Two acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts from there; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation (Identity, rules 33 and 34).

The second bullet is the words Identity's and Envelopes' copies share, with Envelopes' "from there" and its pointer; "line" stands where the copies said "chain" (see (9)). The residues:

- Identity, §4: "Which value counts. Routes: the routes acts are a numbered line (the frame, §3, Numbered lines), each naming the one before it at field 1 (type 3). Names: a name counts while its act is valid and no valid withdrawal by the same identity names it. Links: rules 14 and 15. Declarations: rule 31."
- Envelopes, rule 15: "Rule 15. Forks. Encryption keys: an identity's encryption key acts are a numbered line (the frame, §3, Numbered lines), each naming the one before it at field 1; the key carried by the act that counts is the identity's counting encryption key (§2). An encryption key act a rotation left out or disowned is not valid as Identity says (Identity, rule 34), and never counts. Bakes: ..." (the rest of the rule, and the stated cost, unchanged).
- Money, rule 1: "Rule 1. The pointer that counts. A payee's payee pointer acts are a numbered line (the frame, §3, Numbered lines), each naming the one before it in `previous`, all signed for one `payee`; the `rails` of the act that counts are the flow. A client displays a fork of the line to the payee, who resolves it by rotating. A payee pointer act a rotation left out or disowned never counts, its standing being Identity's (Identity, rule 34); a receipt to it is read by rule 5. Which pointer counts is answered as shown."

## (5) The tables

Each §7 paragraph became "The answers of the frame (§5), as this part gives them." above a table `answer | of what | rule`, one row per statement in the paragraph's order, the statement's own words in the second cell, the rule it cited in the third; a statement that cited none has "this part's §N" where its section is plain, else "none cited".

- **Identity**, 15 rows. Nine cite none: a rotation that passes its checks and does not count; an act named and not held; an act below a kept tip whose line is not rebuilt; evidence whose signer's chain cannot be resolved; the fork statement; the as-shown statement; "a verifier that cannot tell", the paragraph's lead-in to its last three statements, kept as a row in its words; a rotation built on a rotation the verifier does not hold; the position where an objection is unchecked. The first row, "an act whose own bytes fail a check of this part, as each check says", cites this part's §4. The block "Every verifier gives the same answer from the same inputs" moved from under rule 5 to §7 after the table, verbatim, heading and all.
- **Envelopes**, 18 rows. Two cite none: a private act not opened; the as-shown statement. The paragraph's sentence "Where a check of this part shows invalid, that is the answer whatever else the verifier cannot read (rule 30)" governs the invalid answers only, so it is an invalid row, not a sentence above the table.
- **Money**, 30 rows. Three cite none: a private act not opened; "whatever rests on any of these", closing the unchecked list; the as-shown statement.
- **Agreements**, 58 rows. One cites none: a private act not opened. The paragraph's "Invalid: as the list of §3 says, in its order:" governs the seven invalid statements only, so it is the first row, citing §3.
- **Development**, 23 rows. The eight "Not a Development act" statements cite none; their rule is the format, so the cell says "this part's §3". The paragraph's two closing sentences, "Of what this part gives no answer: ..." and "An act that is not a Development act, or that is invalid, is no specification: ...", are neither lead-in nor answer: they stand verbatim as a paragraph after the table, where the paragraph had them.
- **Text**, 6 rows, written from Text's rules, which were read whole: rules 1 to 14 and task 4. Rows: valid (rules 14 and 4; task 4); invalid, a text string not canonical (rules 1 and 13; the frame, §3, Text in an act); invalid, a Text act carrying `objects` (rule 14; the frame, §5); not a Text act (rule 14; the frame, §3, Closed formats); unchecked, nothing for a text format not held (rule 4; task 4); fork, of nothing (§3, No chain, no tag, which says "this part answers fork of nothing"). No row of not valid, not shown or shown: Text's rules give none (see (9)). Rules 2, 3, 5 and 6 are client conformance and give no verifier's answer; rules 7 to 12 say which strings a verifier refuses, and the answer for the act is rule 1's and rule 13's.

The check orders. Under Identity's rule 5 (kept whole; its block has four more sentences after the list, so the table stands after the block), a table `step | check | rules` of 12 rows, each with the rules the list names. Under Agreements' §3 bullet "Invalid, of this part" (unchanged), whose sentence "One fault, one rule: a verifier names, with invalid, the first rule above whose check the act fails, in this order, and need look no further" refers to the bullet's list, a table `step | check | rule` of 8 rows; the list names a rule per item, so it rowed without choosing. Its last row repeats the bullet's citation as it stands, "§3 and §5", bare (see (9)).

## (6) The format tables

The column `required` ("yes" or "no") is the fourth column of Identity's ten tables (types 0, 1, 2, 3, 4, 6, 9, 12, 13 and 14), Text's one and Envelopes' three, by the brief's "every format table". Its sources, each quoted in `pass-3-edits.md`: type 0 "0, 1 and 2 required"; type 1 "0 to 4 required"; type 2 "All four keys are required."; type 3 "Fields 0 and 2 are required."; type 4 "Both keys are required"; type 6, type 12 and type 13 "Field 0 is required."; type 9 "Fields 0 and 1 are required."; type 14, no prose, the one row's `? [+ hash]`; Text's type 0 "0 required"; the bake "0 to 4 and 9 required"; the key delivery "0 and 1 required"; the encryption key "0 and 2 required". In every table the `?` of the value column agrees with the prose. A row "not written, and never reused" is "no".

Prose dropped, saying only what the column says: ", 0, 1 and 2 required", ", 0 to 4 required", ", 0 required", ", 0 to 4 and 9 required", ", 0 and 1 required" and ", 0 and 2 required" from the six sentences "The payload is a map with these fields, ... required:"; "All four keys are required."; "Fields 0 and 2 are required."; "Both keys are required;" (keeping "Field 1 is the socket of task 2."); "Field 0 is required." three times; "Fields 0 and 1 are required.". Every other sentence of that prose stays.

Not changed: Money's four tables, Agreements' two and Development's one already carry a column `required`, in second position, with conditional values ("where anything else is used", "on a Module"); the brief's premise that the column was lacking there did not hold, and their shape is kept.

CDDL against table, Agreements and Development, every row checked against its CDDL line for name, kind and optional or required; the guard repeats the check. One mismatch, unchanged in the text:

- Terms: the CDDL line `? 20 => socket, ; the keepers' socket (task 24), only beside key 8` has no row of the table. The `keeper` row describes field 20 in its words ("Beside them, at field 20, the keepers' socket (task 24): ..."), and the prose after the table says "a field 20 without field 8" is not an Agreements act.

Noted, no mismatch: the `for` rows of Terms and Statement have no CDDL line, `for` being the frame's common field at the inside's field 11, as the rows say; the Terms table orders its rows otherwise than the CDDL orders its keys (`closing_pointer` fifth in the table, key 21 in the CDDL; `amount` before `previous`), and the Statement table has `role` fourth where the CDDL has key 12 last. Development's twelve rows match their twelve CDDL keys in name, kind and required.

## (7) Said twice, left

Each pair was read side by side (dedup-comparison.md, 1.6); none is word for word the same with a place that can point.

- The lock: the frame's §9 "The lock is one scheme, XChaCha20-Poly1305, ..." and Envelopes' §6 "The lock for media is the one lock of the core, ...": the second is about media and points to the first.
- "how an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11)": the frame's §6 sentence defining "anchored", the frame's §9 bullet of the open parameters, and Agreements' §6 bullet. §6's sentence is under the lead's pending proposal about "anchored".
- The frame's §4 `for` and Agreements' 5.6.3 carry one MUST NOT sentence with one word's difference; normative sentences are not reworded in this pass.
- The frame's §5 "A verifier MUST NOT report that value moved except on a receipt, as Money says" and Money's rule 9, which adds Money's words.
- The frame's §6 "A cMIP MAY add rules and MUST NOT relax the core's" and Development's rule 20, with Development's continuation.
- "Signed with the signing key; adds to the signer's sequence." opening eleven format descriptions, several going on differently.
- The "no bound" bullet of each part's §6, each with its own list, each pointing "(§3, No length bound)".
- Envelopes' and Money's §2 definitions, "in a numbered chain, each act replacing the one before it", of their own acts; after this pass the construct is the frame's Numbered lines, which they could point to.
- "`refs`, `hint`, `for` and `to` as the frame gives them" in four parts' statements of what they read of the common fields.
- "the socket is required by the format, so it is never empty" of Identity's task 2 and Envelopes' task 5.
- Agreements' rule 5.2.4 restates its §3 route bullet, "Terms reach their Text act by `body`; a Statement reaches it through the Terms its `terms` names (§3, the route)", pointing to it.
- The tombstones "Not written here: the frame states it", kept by the brief; the Text act said for a first reader in the preface, defined in Text's §2 and described at the frame's §4 `text`, by design; the thief with the signing key, a stated cost of Identity's rule 13, Envelopes' rule 15 and Money's rule 2, in different words; the relay identifier and "an encryption key carries no header lines", each said in several places in different words.

## (8) His sentences a dedup would touch

None. No dedup reached §1, §2 or the definitions that open §3 (base lines 44 to 88, unchanged word for word, the guard checks), nor the lead's stated-cost paragraph after his client-conformance paragraph. The subsection Numbered lines stands after Chains, outside them; the preface is unchanged.

## (9) What looks like a rule problem, a contradiction or a gap

Reported, not fixed.

1. **"none counts" against "none counts from there"** (Identity 675, Envelopes 906): one of the two wordings is now the frame's; the lead to confirm that Identity's said the same.
2. **Money's fork sentence** has no "from that point, from the start for two of version 1, so that none counts", and says "displays the fork to the payee" where the others say "warns the owner". Money now says both, its own by its residue and the frame's by the pointer; one verb may be wanted. The frame's "owner", read of Money's line, is the payee, which may be an agreement (Money, rule 4): the frame does not say so.
3. **"chain" or "line".** The copies said "the routes chain", "encryption-key chain", "payee pointer chain"; the frame's subsection says "line", because the frame's §3 defines a chain as named by its root's act id and followed in `objects`, and Envelopes' §3 says of its encryption key "this part defines no chain named in `objects`". Envelopes' and Money's §2 definitions still say "numbered chain" (result lines 848 and 1067). The lead's pending word on "predecessor" (docs/lead/notes/2026-12-28-after-s2.md) touches the same sentences.
4. **Rule 23's pointer** named "rule 5" for the block beneath rule 5; it now says "§7". Whether that block belongs in §7 or beside rule 5 is the lead's (S1 routed it to §7).
5. **Agreements' §3 bullet "Invalid, of this part"** ends "whatever the frame makes invalid of any act (§3 and §5)": bare section numbers that mean the frame's, where Development's §7 writes "(the frame, §3 and §5)". The table repeats them bare.
6. **Terms' field 20** has a CDDL line and no table row of its own (see (6)).
7. **Text's §7 gives no not valid.** Identity's rules 7 and 34 make an everyday act not valid, and Text acts are everyday acts; Envelopes', Money's and Agreements' §7 say "whatever Identity's rules 7 and 34 make not valid"; Text's rules say nothing of it, so Text's table has no such row. Likewise shown of `for`: the frame's §4 gives it for every layer and Text's rule 14 says this part reads nothing in `for`.
8. **Statements of §7 with no rule cited**, 15 in all (listed under (5)): Identity nine, Envelopes two, Money three, Agreements one. "a private act not opened" is uncited in Envelopes, Money and Agreements alike, and cited "(the frame, §3)" in Development.
9. **Citations that name a format, not a rule**: Envelopes' invalid "an encryption key whose version departs from its format's rule (type 4)" and "an X-Wing key of a length other than 1216 bytes (§3)"; Development's shown "`for`, naming the agreement (§1)", its purpose section, where the other parts cite the frame's §4.
10. **Identity's "A verifier that cannot tell answers unchecked"** restates the frame's §5 and leads three statements; it is a row, "unchecked | a verifier that cannot tell | none cited", which reads oddly in a table.
11. **Identity's fork statement** "two routes acts naming one predecessor" is now also the frame's Numbered lines; the row cites none.
12. **The brief's premises that did not hold**: no MUST in the three copies of 1.1; no fingerprint bullet in Identity's §6 and none of the form in Development's; a `required` column already in Money's, Agreements' and Development's tables.
