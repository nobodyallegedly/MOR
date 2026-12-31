# The Agreements chapter, read by a stranger, second read

Read: `docs/mir/next/MIR.md` on `origin/main` at commit `b1ea9478` (sha256 `61c8c52a3919ed96abbe40904a8270ab1a00b49ff557a8e7892e4c7e2749ff05`, 1,946 lines), on 31 December 2026. The file is unchanged on `main` at `c26ecce8`, where this branch was cut. This is a reading and no decision: a stranger session's reading, written at the lead's call. It proposes nothing and edits nothing. It was written from that one document and nothing else: the frame; Identity, Text, Envelopes and Money as far as Agreements points back to them; Agreements whole; and Development only where Agreements points to it. Numbers in parentheses are the file's line numbers at that commit. Where the document does not say something, this reading says so and does not fill the gap.

> **The two warnings over every session that touches Agreements, in the words of Nobody, allegedly:** "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

## 1. An agreement, in five sentences

1. Terms are the act of type 0 that begins an agreement, which is named by the Terms' own act id, its root (1272, 1273, 1297). They name the parties, the authors, the words (by the act id of a Text act, carried in `body` beside the socket of the body's cMIP, which alone reads them: 1314–1317, 1459) and the cMIPs of the other sockets; they are never replaced, so that what the parties change, they change by a new agreement (1481).
2. An assent is a Statement (type 1) of kind 0, naming the Terms in `terms`, by which its signer agrees to what the Terms' own bytes hold, the words among them, "and not to what `relies_on` names" (1278, 1531); the act that publishes the Terms is its signer's assent, and that signer "signs no second assent" (1471); an assent counts for its Terms only while they are complete and not dissolved, being, before the completion, one of the assents counted toward it (1477).
3. The known parties are the parties `parties` names as signers (`[0, signer]`) or as agreements (`[2, root]`), the signer of the Terms among them, "and no one else" (1276, 1477), while a party named as a role (`[1, role]`) is filled later by a filling: the act, counting under the role's spot cMIP (task 22), by which a signer or an agreement, its holder, fills the role, on a proof that includes an act of the holder's own; the holder is no known party, and "nothing turns one into the other but a new agreement" (1276, 1564, 1566).
4. A power is an entry of `powers`: a sort (0 for assent, 2 for contest, 3 for `resolves`, the act id of a cMIP that defines a kind, or a pair naming an act type of another layer) and a socket, "by which the Terms say which acts of that sort count in the agreement's name, and who may make them" (1280, 1333–1343), an act counting through it only where it carries `for` naming the agreement (1495); it is given by the known parties and never by a filling (1497), and "no entry, no power" (1517).
5. For a verifier, the two warnings at the chapter's head, "**Agreements is not to be used bare.**" and "What an agreement does is always a cMIP's answer" (1264), mean that it computes no rule of any agreement itself: every answer it gives under this part is a cMIP's answer, taken and plugged in where the part says and given with that cMIP named, or, where a socket is empty, the part's default, given "by default" (1453; 195, 218, 231 in the frame), and where a socket is empty and the part gives no default, nothing answers (234), as with an empty `powers` (1517) or an empty `completion` on Terms that carry `for` (1574).

What these five sentences could not draw from §1 to §3. The document never says what "bare" means. It gives a verifier no check for it and no answer for it: the word stands once in Agreements, at 1264. The bytes already make one cMIP unavoidable. `body` is required (1363, 1383) and always holds a socket of exactly two items (1311, 1317), and a socket whose cMIP is no fingerprint is invalid (1308, 1457). Valid Terms therefore always answer under at least the body's cMIP. The warning is set in bold. The frame keeps bold for a defined term, or for the label of a bullet, an open parameter or a marking (15), and this sentence is none of these. Whether the warning is a rule a verifier applies, or a warning to people and clients, is the first item of the last part.

## 2. The way out, step by step

The document gives the way out in rules 5.4.1 to 5.4.5 (1481–1491). It gives what follows the end in 5.4.4, 5.5.3, 5.11.4, 5.11.5 and 5.13.1. In that order:

**Nothing is replaced, and no act carries the answer.** Terms are never replaced. An agreement "is dissolved or not dissolved: it has no state between, and no act carries either"; the verifier computes it from the acts held, under 5.4.2 to 5.4.5 (1481).

**The ending condition, and its default** (5.4.2, 1483).

- (a) What the condition's cMIP is given, "the attempts". These are: the Statements within the agreement "whose kind's cMIP declares that they would dissolve it", read together; and, for each closing pointer naming this agreement's root, the Terms that carry it "with the assents to those Terms", "each closing pointer one attempt, read alone". Three kinds of act are left out of what is given: an act not at the keepers; an act of a forked line whose fork is not resolved; and an act not anchored where the Terms name a record. The verifier "says which it left out, and why". The rules name no Statement kind that would dissolve an agreement: that is "the kinds' cMIPs' and the condition's".
- The cMIP answers valid or not valid, with its ground. (c) Not valid: "the agreement is not dissolved, as shown, or as anchored where the Terms name a record". (d) Valid: the condition is met, and which acts meet it, and whose signatures they need, is the cMIP's answer; a cMIP "MAY answer valid on what it reads from the record the Terms name, as anchored, with no act of a party". (g) Not implemented: unchecked. And "the ending condition met is not yet dissolved".
- (e) The default, where `condition` is empty. It is met where "every known party has signed, among the acts of one attempt of (a), an act of its own". That act is either a Statement that would dissolve the agreement, or the party's assent to Terms whose `closing_pointer` names it. A party that is an agreement signs by an act counting in its name. The verifier answers valid, "by default"; where one act is lacking, "the condition is not shown met, never not valid".
- One consequence follows from (a), though the text does not state it. A Statement is an attempt only where its kind's cMIP declares that it would dissolve, and the three words (assent, contest, resolve) name no cMIP. So under the default, unless a Statement of some kind cMIP is used, the only way out is a closing pointer.
- The stated cost (1484): under the default, "one known party gone for good, its signing key lost with no rotation to come, means the agreement can never be dissolved".

**What stops a dissolution: an obligation not met** (5.4.3, 1486). A verifier answers dissolved only where the condition is met and no obligation under the Terms, "obligations to and from fillings among them", is not met or disputed, as the body's cMIP answers. With the condition met:

- An obligation not met: not dissolved, "the obligation named as the ground".
- An obligation disputed: "whether the agreement is dissolved is disputed, as shown".
- The body's cMIP gives no part about obligations: "the dissolution is not shown, naming the cMIP".
- An obligation's answer unchecked: the dissolution is unchecked. Its answer not shown: the dissolution is not shown. A verifier that does not implement the body's cMIP answers unchecked for every obligation and for the dissolution (1459).

"A party owed an obligation stops the dissolving until that obligation is met; a filling whose obligations are met is owed nothing, and is no party to the dissolving." The point where a dissolution stands is part 6's fifth sentence. Every answer of absence, not dissolved among them, is given as shown: naming the acts it rests on, and, under keepers and no record, how many keepers and which. Under a record it is given as anchored. The commentary after 5.4.5 adds that a party's end "dissolves nothing and releases no one" (1491).

**Terms that carry a closing pointer, and what they dissolve** (5.4.4, 1488). Such Terms say of the agreement they name two things and no more: "that it is no longer valid, and that it once existed". The pointer counts once the new Terms are complete. The verifier then puts the new Terms, with the assents to them, to the named agreement's own ending condition. Where that condition is met and 5.4.3 allows it, it answers the named agreement dissolved, "wherever the new Terms are kept": the named agreement's keepers "are not asked for the new Terms", and "a keeper that no longer relays does not stop it". The named agreement's Terms are read "from any copy whose act id is the root the pointer names", and "its other acts as rules 5.9.2 and 5.9.5 say". The signers who count for that ending are "the parties the new Terms name as signers or as agreements, never a filling". "Otherwise the pointer is shown, and the named agreement stays not dissolved as shown." The pointer dissolves only the agreement it names. It "carries nothing" forward, and it reaches no filling (1568). Where the named agreement's Terms name a record, the new Terms and their assents count toward its ending only once anchored to that record (1483(a), 1490). An answer that rests on two agreements with different records is given per anchoring (1549).

**Which dissolution is first** (5.4.5, 1490). Under a record, the act anchored first dissolves, and "the other, shown, counts for nothing"; they are no fork. With no record, attempts are ordered by knots. B comes after A where B meets the condition only by counting signatures shown after A's acts; then "A dissolves, and B counts for nothing". Where each is so after the other, or neither is, they are a fork, and the agreement is not dissolved. Where the order rests on an act not held, it is unchecked. A fork of the dissolution is resolved "only through" a power of sort `resolves` (1515).

**After the end.**

- *The parties.* "Once an agreement is dissolved, no act within it counts for anything new, a contest excepted" (1488); an assent then "counts for nothing new" (1477). An act made for the agreement counts in its name only where it is shown before the act at which the dissolution stands. Shown after, it is not valid; with no order shown, it is not shown; under a record, the record orders it, as anchored (5.5.3, 1499). No act withdraws a power, and "a new agreement carries none over" (1499). What acts made before the dissolution did is unchanged (1529). Since the dissolution needs every obligation met, nothing stays owed to or by a party once it stands.
- *The fillings.* "the dissolution takes nothing from it" (1568), and a dissolved agreement's spots take no filling (1488, 1564, 1597). A filling's tie ends "once there has been at least one obligation to or from a filling and every one of them is met" (1570). Since the dissolution needs them all met, a filling that had any obligation has its tie at an end by then. The document says nothing of a filling that never had one (last part).
- *The standing to contest.* A contest "is made within any agreement, whether the agreement is dissolved or not" (1584), and counts from a known party. So the known parties keep their standing after the end. A filling's holder loses it with its tie: "a holder whose tie to the agreement is at an end has no standing" (1584, 1570). A contest that counts "changes no answer of this part, locks nothing, and dissolves nothing" (1584).

### The cases

**Case 1: one keeper, no record, and the keeper stops relaying.** Say Terms T name two signer-parties: A, who signed T, and B. T name one keeper K and no `anchoring`, and leave `completion` and `condition` empty, so their defaults apply.

*1a, nothing owed.* After K stops, the verifier answers unchecked, naming K, for "every act it would have fetched from it": T itself, B's assent, and every Statement and every act made for the agreement. It shows the copies it holds beside that answer, as evidence. A copy from elsewhere "counts for nothing under the Terms, makes no fork, and stops nothing" (1542). The stated costs say this lasts for good (1540, 1545).

The way out the document gives is new Terms N, naming T's root in `closing_pointer`, which every known party assents to (1545). A publishes N, which is A's assent to it (1471), and B assents to N. The verifier reads N and its assents where N's own rules place them (1488; "at their own keepers", 1542), and reads T from any copy whose act id is T's root (1488). Then it puts N, with its assents, to T's condition. Under the default, A and B have each signed an act of their own in that attempt, so the condition is valid, "by default" (1483(e)). The body's cMIP answers "none" for obligations (1459), assuming the verifier holds the words, which no rule places at K (last part). So 5.4.3 allows it, and the verifier answers T dissolved (1488). That is what 1545 says: "where nothing was owed, they are left by new Terms every known party assents to".

Followed rule by rule, the verifier does not get there. Before "dissolved", T must be shown complete: "Until Terms are complete, a verifier MUST answer not shown, … and whether the agreement is dissolved is not shown" (1475). Under the default, T's completion needs B's assent to T (1475). That assent is an act within T, so it counts only where it is at K, "as the verifier fetched it" (1542). 5.4.4 reads only T itself from any copy, leaving "its other acts as rules 5.9.2 and 5.9.5 say" (1488). So B's assent is unchecked, T's completion is unchecked, and, since "An answer that depends on an unchecked answer is unchecked" (200), so is the dissolution. Terms whose only signer-party is their own signer may escape this, since their completion under the default is the publishing act alone, which 5.4.4 reads from any copy.

Two points the text leaves open bear on this case. First, whether the assents to N are among "the new Terms" that T's keepers are not asked for (1488), or are held to 5.4.2(a)'s "an act not at the keepers" (1483). Second, whether the words T's `body` names must be at K. 5.9.2 conditions acts within the agreement and acts made for it, and the words are neither (1542). The verifier answers dissolved by 1488 and 1545, and unchecked by 1475, 1542 and 200. The document means the first, and its rules give the second.

*1b, an obligation outstanding.* Everything in 1a holds, and one more step fails. Whether an obligation is met is the body's cMIP's answer. That cMIP reads Money's answers "on the receipts Statements name in `settlement`" (task 18, 1593). Those Statements are acts within T, at K only, so they are unchecked (1542). That makes the obligation unchecked (200): it "can no longer be shown met" (1545). N meets T's condition as before. But 5.4.3 gives "where an obligation's answer is unchecked, the dissolution is unchecked" (1486), while 5.4.4 says that otherwise "the named agreement stays not dissolved as shown" (1488). The verifier answers unchecked by the first and not dissolved, as shown, by the second. Either way, T "can never be dissolved" (1545), even where the obligation was in fact met before K stopped. That sits against 1268: "No rule of this part needs a particular server, platform or software author to remain for an agreement to be left". Here an agreement cannot be left because one server stopped. The known parties stay bound as far as any verifier can show, since "once Terms are complete, a party leaves them only as their ending condition, or a spot's cMIP for a filling, allows" (1477).

**Case 2: a record and keepers, and a keeper stops relaying.** Where Terms name a record, "the keepers they name condition nothing" (1542), and "the record governs: an anchored act counts from any copy whose act id the record commits to" (1549). Task 24 is not asked (1599). So the keeper's stopping changes no answer by itself. The verifier counts each act once the anchoring task answers it anchored, from whatever copy it holds, and gives answers that rest on the record as anchored (1549; 211 in the frame). The agreement is dissolved by acts anchored to the record, the first anchored dissolving (1490), and not dissolved is given as anchored (1486). Obligations are met or not met as anchored (1570, task 18), so unlike case 1b the way out stays open. What the keeper's loss can still cost is a copy. An act whose only copy was at that keeper is not held, decides nothing (90), and leaves unchecked whatever rests on it (1533).

Two rules read otherwise, and neither excepts Terms that name a record: "Where a keeper the filling's Terms name cannot be reached, the filling is unchecked" (1568), and, of a fork of a signer's line, "an unreachable keeper leaves the question unchecked" (1505). A verifier that follows them answers unchecked where 1542 and 1549 say the keeper conditions nothing. Nor does the document say what the answer not dissolved, as anchored, asserts where the record may commit to acts the verifier does not hold. The frame gives every answer of absence "as far as the acts the verifier holds show" (209, 171), while as anchored "takes the place of as shown" (211).

## 3. The bytes, written out

This part is read from §3 alone (1293–1449). The labels are this reading's, for the example only:

- A, B and C are identities, each named by its identity hash, 32 bytes.
- W and W2 are Text acts.
- β, β2, σ, π, κ and ρ are cMIPs, each named by fingerprint: the act id of its specification act (1306).
- K1 and K2 are keepers, each named by its operator's identity hash (1307).
- R is a receipt.

Every payload is a closed map with unsigned-integer keys (1357, 1402). §3 says of every act of this part:

- it names this part with type 0 or 1 (1297);
- it "MUST NOT carry `objects`" (1299);
- it carries `refs`, `hint`, `for` and `to` "as the frame gives them", `for` at the inside's field 11 (1299).

None of the acts below carries `for`.

What puts a field outside the format, throughout: "a field holding another kind is not an Agreements act" (1304). §3 makes a few faults invalid instead: a cMIP in a socket of Terms, or the words, named by no fingerprint; a role with no spot socket (1308, 1320, 1436). A `relies_on` entry that is no fingerprint is left unread (1449). Every map is closed, so a missing required field, or a field the map does not list, is not an Agreements act (1435). "A list field holds one or more entries: an empty list is not an Agreements act, save `previous`" (1352). The sets (`authors`, `relies_on`, `powers`, `resolves`, `keeper`, `closing_pointer`) hold their entries "in the bytewise lexicographic order of their deterministic encodings, each once" (1352).

**Terms T1, signed by A** (type 0, "Signed with the signing key; adds to the signer's sequence", 1357).

- *Field 2, `parties`*, required: an array of three entries, in the writer's order. First, the array of the unsigned integer 0 and A's identity hash, a signer. Second, the same for B. Third, the array of the unsigned integer 1 and a role: a map holding at key 2 the spot socket, the array of σ and σ's parameters.
  - Outside the format: an empty array; an entry whose first item is not 0, 1 or 2, or that does not have exactly two items; a signer or a root that is not a 32-byte byte string; a role that is not a map, or that holds a key other than 2 (keys 0 and 1 are "not written, and never reused", 1330); a spot socket that is not exactly two items (1311); and "the same party twice in it, by the same bytes" (1352).
  - Not outside the format, but invalid: a role whose map holds no key 2 (1320; 5.11.1), and a spot socket whose cMIP is no fingerprint (1308; 5.1.1).
- *Field 3, `authors`*, required: the array holding the unsigned integer 0, A's position. A is the first author "whether or not `authors` lists its position" (1471), so `[0]` is well formed, and so is `[0, 1]` if B co-wrote.
  - Outside: an empty array; an entry that is no unsigned integer; entries out of order or repeated (1336, 1352).
  - Invalid, not outside: a position that names no party, or a party not named as a signer, such as 2, the role (5.2.1, 1436).
- *Field 4, `body`*, required: the array of W's act id and the body socket, the array of β and β's parameters.
  - Outside: not an array of exactly two items, or a socket that is not exactly two items (1311, 1317).
  - Invalid, not outside: words or a cMIP that are no fingerprint (1317; 5.1.1).
  - Not valid, not outside: W held and no Text act (5.1.2).
- *Field 5, `relies_on`*, optional, "where anything else is used" (1384): left out here.
  - If written: a non-empty set. An entry that is no fingerprint is not outside the format but "not read" (1364, 1384).
  - Outside: an empty array; entries out of order or repeated; and "One root in both `closing_pointer` and `relies_on` of the same Terms" (1352).
  - Whether this field must list σ, π and κ, the cMIPs of the sockets other than the body's, I could not settle. 1384 exempts only "the words and the body's cMIP, which `body` names".
- *Field 6, `completion`*, optional: left out, so the default of 5.3.1 applies: A's publishing act and B's assent. If written: a socket of exactly two items, anything else being outside.
- *Field 7, `powers`*, optional: an array of one power, the array of the unsigned integer 3 (`resolves`) and the power's socket, the array of π and π's parameters (1338).
  - Outside: an empty array; a sort that is an unsigned integer other than 0, 2 and 3 ("sorts 1 and 4 are not written, and never reused", 1341); a byte-string sort that is not 32 bytes; an array sort that is not exactly two items, a 32-byte `spec` and an unsigned `type` (1343); "A pair whose `spec` is this part's own name" (1350); a power that is not exactly two items; powers out of order or repeated.
- *Field 8, `keeper`*, optional: the array of K1 and K2, in bytewise order, each a 32-byte hash, "not a socket" (1388).
  - Outside: "a `keeper` holding no keeper" (1398); an entry that is not 32 bytes; out of order, or twice. Two relays of one operator count as twice, since they share one identifier (1307).
- *Field 9, `anchoring`*: not written, as there is no record. If written: one 32-byte hash.
- *Fields 11 and 12, `bake` and `bake_at`*: not written. "A `bake_at` without `bake`" is outside (1398). For `bake` without `bake_at`, see the last part.
- *Field 13, `condition`*, optional: the array of κ and κ's parameters. Outside: anything but a socket of exactly two items. Left out, the default of 5.4.2(e) applies.
- *Field 19, `previous`*, required: the empty array, T1 being A's first act within the agreement it begins (1395).
  - Outside: missing; not an array; more than one entry; an entry that is not 32 bytes (1347).
  - Invalid, not outside: one entry, since "Terms whose `previous` is not `[]` are invalid" (1398; 5.6.1).
- *Field 20, the keepers' socket*: left out, so "empty means every keeper named" (1389). If written: a socket. Outside where it is written without field 8 (1398).
- *Fields 21 and 22, `closing_pointer` and `amount`*: not written in T1.
- *Fields 0, 1, 10 and 14 to 18*: "not written and never reused", and an act carrying one is outside (1357).

**B's assent to T1** (type 1).

- *Field 1, `terms`*: T1's act id. Outside: not 32 bytes. Not valid, not outside: a held act that is no Terms act (5.1.4).
- *Field 2, `kind`*: the unsigned integer 0. Outside: 1, or any unsigned integer other than 0, 2 and 3; and a socket kind whose cMIP is not a hash in the bytes (1345).
- *Field 6, `previous`*: the empty array, B's first act within the agreement. Invalid, not outside: an entry naming a held act that is not B's, or not within T1 (5.6.1).
- *Fields 3, 10 and 11* (`content`, `resolves`, `continues`) are not written: `content` on an assent, and `resolves` or `continues` on anything but a resolve, are outside (1431).
- *Field 12, `role`*, is not written, since B fills no spot: it belongs "in an assent that fills a spot" (1423).
- *Fields 0, 4, 5 and 7*: never written, and outside if present (1402).

A variant: an assent by C that fills the spot carries field 12, `role`, the unsigned integer 2, the role's position in T1's `parties`. §3 does not say that `role` counts from 0. It says so of `authors` (1333), and only §8's A8, "counted from 1", lets the base be inferred (1692; 17 in the frame). Outside: `role` "with a kind other than 0" (1431). Invalid, not outside: a position that is no party, or that is no role (5.11.2).

**A Statement naming a receipt in `settlement`.** Say B, having paid, makes it.

- *Field 1, `terms`*: T1.
- *Field 2, `kind`*: the document names no kind for such a Statement, and no rule forbids `settlement` on any kind (1431). Here it is written as a socket, the array of ρ (32 bytes) and ρ's parameters, ρ being a kind cMIP that says what such a Statement states (task 23).
- *Field 3, `content`*: "as the kind says for a socket" (1408); its form is ρ's.
- *Field 6, `previous`*: the array holding B's assent's act id, B's previous act within the agreement.
- *Field 9, `settlement`*: R's act id. Outside: not 32 bytes. Not valid, not outside: "A Statement whose `settlement` names a held act that is no receipt" (1556).
- Outside as well: field 10 or 11 on a kind that is not 3, and field 12 on a kind that is not 0 (1431).

**New Terms T2, signed by A, naming T1 in `closing_pointer`.**

- *Field 2*, A and B as signers; *field 3*, `[0]`; *field 4*, W2 and the socket of β2.
- *Field 19*, `[]`: "a line starts afresh in each agreement, whatever that signer made within an agreement its `closing_pointer` names" (1503).
- *Field 21, `closing_pointer`*: the array holding T1's act id, the root. Outside: an empty array; an entry that is not 32 bytes; entries out of order or twice; and T1's root also in T2's `relies_on` (1352).
- The other fields are as the parties choose. No rule makes T2 name T1's keepers or record.

**What I could not fill.**

1. Every socket's parameters, which "only the cMIP named reads" (1449). A cMIP that takes no parameters "is given `null`" (1308).
2. The value naming this part at the inside's field 0. §3 only speaks of "Bytes that name this part" (1297). The name is §6's, `AGREEMENTS` (1603); the frame says its value is "fixed at the freeze" (283). It is computed from the chapter's own text, so a draft's value would change with every edit.
3. The settlement Statement's `content`, which only the kind's cMIP reads (1449). Nor does the document name the kind itself.
4. `amount` (field 22, not used here). §3 says only "Money's `amount` (Money, §3)" (1351); Money gives its form, a unit's act id and an unsigned value (1052).
5. A record's identifier, had T1 named one: its form is 32 bytes, and "how the 32 bytes name them is the anchoring task's" (1307).
6. The base from which `role` counts (1423).
7. Which entries `relies_on` must hold (1384).
8. `refs`, `hint`, `to` and the frame's other inside fields, which §3 leaves to the frame (1299).

## 4. Acting for an agreement

**Who may act.** "Any act but an act of Identity MAY carry" `for` (187), so anyone may make an act for an agreement. Such an act is "made in that agreement's name", and whether it counts there is Agreements' answer (187). It counts where the Terms are complete and not dissolved and a power of the act's sort answers valid, "who may act under a power being that power's cMIP's answer (task 20)" (1495). The one who makes it is a delegate (1280). An act carrying `for` "counts in the agreement's name and never in its signer's own" (1495), and "No one acts in a person's name" (1497).

**What a power is, and who gives it.** A power is an entry of `powers`, a sort and a socket (1280, 1338). "A power carried by Terms is given by their known parties and binds the agreement: what a delegate does under it is the agreement's" (1497). A filling gives none (1497, 1568). A party cannot delegate later within an agreement it is in. One that wants a delegate is, from the start, a mandate: an agreement as a party (1497; 188 in the frame).

**Whether the one who acts must be a party.**

- Under a power, no. The document leaves who may act to the power's cMIP (1495, 1595), and "the delegate who signed it is bound by nothing of this part for it" (1576).
- With no power of the act's sort, in effect yes. An act of this part then counts "only as one of the acts by which the agreement signs by every one of its signers" (1495): one act by each party the Terms name as a signer, each carrying `for` (1576). An act of another layer with no power is not valid (1576).

**What a verifier checks** of an act carrying `for`:

- that the act `for` names, if held, is one that begins an agreement, or the act is not valid (187); if it is not held, the answer is unchecked (1576);
- that those Terms are complete (1475) and not dissolved, and that the act is shown before the act at which the dissolution stands: shown after, it is not valid; with no order shown, it is not shown (1499);
- that the act is at the keepers, under keepers and no record (1542), or anchored, under a record (1549, 1499);
- which powers have a sort matching "the act's kind or type" (1576). A word matches a Statement of that word. A kind cMIP's act id matches "every Statement whose kind names that cMIP, whatever parameters the kind carries" (1387). A pair matches every held act of another layer "whose `spec` and `type` equal the pair's, byte for byte, and that carries `for` naming this agreement" (1467);
- the answer of those powers' cMIPs: "valid, naming the cMIP, where any one of them answers valid; not valid, naming the cMIP or cMIPs, where none does" (1576);
- that the power has not ended, as its cMIP answers (1499);
- one level only: the verifier answers "from the Terms the root names", and reads no Terms of an agreement that is a party of them (1574);
- of an act of another layer, that layer's own answer, left beside this part's, "marked as that layer's" (1495; A2, 1686);
- and that no power is asked of "An act that would dissolve an agreement of which its signer is a known party" (1495(c)).

**What it leaves to the power's cMIP** (task 20, 1595):

- whether the act counts: "was it made by those who may?";
- whether the power has ended, from its parameters and the acts held (1499);
- for `resolves`, "who may sign the resolve, and which tip continues" (1595, 1517);
- which of two acts of another layer, of one type, made for one agreement, counts (1495).

"The power's cMIP never answers about the Terms themselves" (1517).

**The judge.** Say T1 give a power of sort `resolves` whose cMIP names, in its parameters, J, who signed no Terms and is no party. The document answers this of each of J's acts:

- *J's resolve, made for the agreement.* This is a Statement of kind 3, carrying `for` naming T1's root, naming the tips in `resolves` and the act that continues in `continues`, with J's own previous act within the agreement in `previous` (5.6.1, 1503).
  - The verifier counts it "where the power's cMIP answers valid of it" (1515), "answering valid, naming the cMIP and the signer", and reports it "with the power it was made under" (1517). 5.7.4 has the verifier answer "shown for it, naming this rule" (1515), so J's resolve has two words.
  - It may resolve a fork of a signer's line, a fork of the dissolution, and a fork of a line of another layer made for the agreement; the last two are resolved "only through such a power" (1515). "the ending condition is not asked of it" (1517).
  - It "stands in its signer's own line within the agreement, and counts in the name of the signer whose line forked, as rule 5.5.1(b) says" (1517). But 5.5.1(b) counts it in the agreement's name and "never in its signer's own" (1495), 5.5.2 says "No one acts in a person's name" (1497), and a fork of the dissolution has no signer whose line forked.
  - Once it counts, "the act `continues` names takes effect from the resolve on, and the other tips are set aside" (1515).
- *J's resolve without `for`.* It is neither the forked signer's own act nor made through a power, so it is "not shown as a resolve, with the reason it fails" (1515). It counts in J's own name only "as what it is" (1495(a)). Nothing in the document gives a non-party's own Statement any further effect.
- *The limits on J's power.* J's acts count for nothing before the completion (1475), and are not valid where shown after the dissolution (1499). J's power ends only as its cMIP answers (1499). J cannot resolve a fork "of the assent it rests on": where T1 "are themselves in a forked line, only that line's signer can resolve it" (1517).
- *Two resolves by J.* Two resolves by J naming different acts in `continues`, with no order shown, "are themselves a fork of the line they stand in, resolved the same way" (1515).
- *A contest by J.* J has no standing, being neither a known party nor a filling's holder (1584). Its contest is shown, and answered not shown as an act of the agreement, naming 5.13.1. The document does not say whether a contest made for the agreement, under a power of sort `contest`, would have standing (last part).
- *J's rotation.* If J's rotation leaves out or disowns J's resolve, and another party's act rests on it, the resolve is disputed, naming both (1521).
- J is "bound by nothing of this part" (1576).

**The treasurer.** Say Q makes the agreement's payee pointer: a Money act of type 0, public, with `payee` T1's root and `for` T1's root (Money, rules 1 and 4; 1143, 1151).

- *Money's answer.* Q's signing is no fault, since `payee` is "the root `for` names" (1143). A pointer that carries `for` and whose `payee` is not that root is invalid (1151). Money answers from its own facts and answers shown for whether the pointer counts in the agreement's name, naming the agreement (1151, 1237).
- *Agreements' answer.* The pointer counts in the agreement's name only where T1 are complete and not dissolved, and a power whose sort is the pair of Money's specification and type 0 answers valid (1495, 1467). The answer is valid naming the cMIP, or not valid (1576). The T1 of part 3 give only a `resolves` power, so Q's pointer is not valid, "naming the Terms, with the reason "these Terms give no power for an act of this type"" (1576). A2 displays the two answers, "each marked as its layer's, never one" (1686). "Who writes an agreement's first payee pointer, and which of its pointers count in its name, is the power's answer" (1151).
- *Even with such a power*, every pair is unchecked "until the one re-signing" (1608), and the document does not say what that is.
- *Where it must be.* At the keepers, under keepers and no record (1542); anchored, under a record (1549).
- *Q's later pointers* form the agreement's numbered line (1143). Two that count and name the same `previous` are a fork (1511). It is resolved only through a `resolves` power, and with none "the fork stands", and no pointer counts from it (1515, 1151). Here J's power could resolve it.
- *Q's rotation.* If Q's rotation leaves out the pointer, Money says such a pointer "never counts" (1143). Where a receipt named in a Statement's `settlement` was paid to it, and another party's act rests on it, Agreements answers disputed (1521). 1521's last sentence, "An obligation whose payment landed on a pointer its payee disowned is disputed", does not fit, because the payee is the agreement, which has no rotation (1580).
- *Where the agreement's money lands.* This is "what its Terms and their cMIPs say" (1580). But the Terms give no socket for it, and Money's rule 5(c) asks for "the one rule 3 gives", an identity's routing (1153, 1149). The document does not say what stands in its place for an agreement.
- Q is "bound by nothing of this part" (1576).

## 5. The answers table against the rules

§7's rows (1617–1673), read against §4's rules (1451–1584).

**Rows whose rule says another word, or no word.**

1. 1618, invalid, "a cMIP or the words not named by fingerprint". 5.1.1 makes Terms invalid for it, but of a kind's cMIP in a Statement it says "the Statement is not an Agreements act" (1457).
2. 1621, invalid, "a signer or an author that is no signer-party". 5.2.1 makes Terms invalid for their signer only where they carry "no `for`". For Terms carrying `for`, it is "their completion's cMIP's answer, not this rule's" (1471).
3. 1626, not valid, "an act carrying `for` for which the agreement's Terms give no power of its sort". For an act of this part, 5.5.1(b) and 5.12.2 give no not valid: the act "counts only as one of the acts by which the agreement signs by every one of its signers", and the agreement is "not shown to have signed until every one is held" (1495, 1576). Only an act of another layer is not valid.
4. 1636, unchecked, "a `previous`… not held". 5.6.1 says "the act counts, and the verifier shows that signer's line as unchecked before it" (1503).
5. 1637, unchecked, "a keeper that could not be reached". This holds under keepers and no record. Under a record, "the keepers they name condition nothing" (1542, 1549). Neither the row nor 5.11.4, which it cites, says so.
6. 1650, not shown, "one that no one may make". No rule says this; 5.7.4 and 5.7.8 say "not shown as a resolve" (1515, 1523).
7. 1655, shown, "`for`, naming the agreement". For an act of this part, Agreements' answer on `for` is valid or not valid (1495). Shown is the answer of the layer the act belongs to, where that layer is another (187, 1686).
8. 1656, shown, "an act of another layer made for the agreement, beside that layer's answer". 5.5.1(b) has the verifier "answer valid, naming the cMIP, or not valid", and leave that layer's answer beside it (1495).
9. 1658, shown, "a copy held from elsewhere than the keepers, as evidence". 5.9.2's answer for the act is unchecked. The copy is "evidence a reader may show", displayed beside it (1542): the rule gives the copy no answer.
10. 1659, shown, "a filling as shown". 5.11.2 says such a filling "is read as a filling, as shown" (1564): as shown is the qualifier on its counting, not the answer shown.
11. 1660, shown, "an act that would reach a filling and does not". 5.11.4 says such an act "changes nothing of the filling, and is shown so beside it" (1568): displayed, with no answer word.
12. 1661, shown, "the tips of a fork and what is built on them". 5.7.1 says the verifier "MUST answer fork, naming the tips, for each of them and for every act that rests on either" (1509); 5.7.3's "show" is display (1513).
13. 1662, shown, "a resolve that counts". 5.7.4 says shown (1515). 5.7.5, for a resolve made through a power, says valid, "naming the cMIP and the signer" (1517).
14. 1664, shown, "an order from naming, with no qualifier". 5.8.4 says "a verifier MAY give that order as shown, with no keeper and no qualifier" (1535), but as shown is a qualifier (209).
15. 1670, as shown, "every answer of absence, naming the keepers it rests on". 5.4.3 gives such answers "or as anchored where the Terms name a record" (1486).

**Rules whose answer has no row.**

1. Valid. The completion's cMIP answers valid (5.3.1, 1475); so does the condition, also "by default" (5.4.2(d) and (e), 1483); so does an act counting in an agreement's name (5.5.1(b), 5.12.2; 1495, 1576), and a resolve made through a power (5.7.5, 1517). §7 has no row for valid.
2. Not an Agreements act. 5.1.1 gives it of a kind's cMIP that is no hash (1457), and §3 of every fault of form (1435). §7 has no row.
3. The condition's not valid. 5.4.2(c) says "a verifier MUST answer not valid, with the cMIP's ground" (1483); §7's not valid rows all name acts.
4. An obligation not shown. "where it is not shown, the dissolution is not shown, with the same reason" (1486); row 1645 has only the body's cMIP giving no part about obligations.
5. An act made for the agreement, not anchored, under Terms that name a record: "not shown, as anchored" (1499). Row 1647 names only unanchored Terms.
6. Words left out or disowned on which no other party's act rests: "unchecked for this part, Identity's answer standing" (1465).
7. The later of two dissolving acts: "the other, shown, counts for nothing", and "B counts for nothing" (1490). It has no row, and "counts for nothing" is no answer word.
8. An act within a dissolved agreement: "no act within it counts for anything new" (1488; 1477 for an assent). No word, and no row.
9. A filling offered after the dissolution: "its spots take no filling" (1488, 1564, 1597). No word, and no row.
10. A filling whose tie is at an end: "it counts for nothing new" (1570). No word, and no row.
11. An act carrying an amount that its cMIP does not answer equal, which does not count in the agreement's name (1558). No word, and no row.
12. A fork question that rests on an unreachable keeper: "an unreachable keeper leaves the question unchecked" (1505). Row 1637 does not cite 5.6.2.

**Answer words that Agreements uses otherwise than the frame's §5 lists or defines them.**

1. *Fork.* The frame: "fork: two held acts of one chain name the same predecessor" (203). Agreements gives fork to two dissolving acts "between which no order is shown, or each of which is shown after the other" (1511), which name no shared predecessor; to two acts of one signer that "each carry `[]`", "a fork with no shared act" (1511); and to "every act that rests on either" tip (1509).
2. *Relied on, set aside.* The frame: "Agreements' qualifier for an act set aside that another party had relied on" (213). 5.7.6 gives it to the relying act. The act "that rests on an act of that branch, stands" and "is shown with the qualifier relied on, set aside" (1519).
3. *Met.* The frame says met and not met "of an obligation" (205). Agreements says them of the ending condition: "Valid: the condition is met" (1483(d)); "the condition is not shown met" (1483(e)); "the ending condition met is not yet dissolved" (1483).
4. *Valid and not valid.* The frame defines both of an act "held fully" (195, 196). Agreements says them of acts put together to a condition (1483), of a completion (1475), and as "not valid at the keepers" (1544).
5. *Unchecked.* The frame: "the verifier lacks something it would need to answer" (200). 5.1.5 answers unchecked for held words that a rotation disowned (1465), where nothing is lacking.
6. *As shown "with no keeper and no qualifier"* (1535). As shown is a qualifier (209).
7. *The phrase "at the keepers", used as if a qualifier:* "not shown at the keepers", "not valid at the keepers" (1544). The frame's list is closed, "no layer's part adds a word of its own" (193), and its qualifiers are four (207–213).
8. *Shown, said of what is displayed rather than established:* "the contest is shown" (1584); "each changes nothing, and is shown so" (1515); "shown so beside it" (1568); "the other, shown, counts for nothing" (1490); "the pointer is shown" (1488). The frame's shown: "the acts the verifier holds establish it under the rules" (202).
9. *Yes or no.* Tasks 19, 20 and 24 produce "yes or no" (1594, 1595, 1599), while "Each cMIP answers in the frame's words with its ground" (1588), and 5.3.1 reads the completion's answer as valid (1475).
10. *Settled.* The frame reserves settled for Money's answer "of an invoice" (205; 9). Agreements says it of a dispute and of a reliance (1519, 1521, 1584). The frame does the same (204, 233).
11. *Set aside.* It is defined of a tip (1286) and is part of a qualifier (213); Agreements also says it of an answer: "MUST set aside an answer given against another record" (1547), "the answer is set aside" (1552).

**One fault, two words.**

1. A cMIP named by something that is no fingerprint: invalid in a socket of Terms, not an Agreements act in a Statement's kind (1457, 1345). A cMIP's need not supplied likewise makes Terms invalid for a socket of Terms, but leaves "the kind's answer" not shown for a Statement's kind (1547).
2. A field that names a held act of the wrong kind: not valid for `body` (1459), `terms` (1463), `settlement` (1556), `for` (187) and a filling's proof (1570); invalid for `previous` (1503), the pair's `spec` (1467) and `role` (1564); no word at all for `closing_pointer` or `bake_at` (1385, 1392).
3. An act not at enough of the keepers: at none, "not shown at the keepers"; at some, "not valid at the keepers" (1544).
4. A closing pointer whose dissolution 5.4.3 does not allow: "stays not dissolved as shown" (5.4.4, 1488), or unchecked, not shown or disputed, as the obligation's answer is (5.4.3, 1486).
5. An act of this part carrying `for`, with no power of its sort: for a resolve, "not shown as a resolve" (5.7.4, 1515); one act of an every-signer signing, not shown until all are held (5.5.1(b), 5.12.2; 1495, 1576); not valid (row 1626).
6. A resolve that counts: shown (1515) and valid (1517).
7. A keeper that cannot be reached, under Terms that name a record: unchecked for a filling (1568) and for a fork question (1505); no effect at all, since the keepers "condition nothing" (1542, 1549).
8. An act left out or disowned on which no other party's act rests: unchecked, of the words (1465); not valid, of any other act (1521).
9. A line fork whose tip is among the acts that meet the ending condition, and that is not shown after them: "the agreement not dissolved", as shown (5.7.1, 1509); "the agreement is not shown as dissolved" (5.7.3, 1513).

## 6. The five sentences understood least

**1. Line 1513 (5.7.3).**

> "A fork of a signer's line made after the acts that meet the agreement's ending condition does not reach back: it is made after where the tip that competes with that signer's counted act is shown after acts enough for the ending condition; then what those acts decided stands, and the fork is of what came after."

*What I took it to mean.* A signer's act X was counted toward the ending condition. Later the signer makes Y, naming the same `previous` as X, so X and Y are a fork. The fork does not undo the ending if Y, "the tip that competes with that signer's counted act", is shown, by knots, after a set of acts that by itself is enough for the condition. Then the ending stands, and the fork concerns only what follows.

*What else it could mean.* It could require that X itself be shown after such a set; or that the set leave X out, so that the counted act is not needed. "what those acts decided" could be the ending alone, or the completion too. Nor does the sentence say whether Y may be shown after X through a field other than `previous`.

**2. Line 1535 (5.8.4).**

> "After the ending: an act within the agreement is after the ending where the acts it is shown after are, by themselves, enough for the ending condition to answer valid; it is not shown as after where the acts held, less those shown after it, are not enough; otherwise no order is shown between it and the ending (rule 5.8.3)."

*What I took it to mean.* An act Z is after the ending where the acts Z is shown after are, alone, enough for the condition. Z is "not shown as after" where the held acts, less Z's own successors, are not enough. Otherwise there is no order.

*What else it could mean.* In the second case Z is before the ending. The frame's path "proves after, never before" (169), so the text may avoid "before" on purpose, but it does not say what a verifier then answers of Z. "the ending" could be the condition met, or the dissolution, which also needs every obligation met (1486). And the sentence does not say how it relates to 5.5.3's ordering against "the act at which the dissolution stands" (1499), or whether it applies to acts made for the agreement as well as acts within it.

**3. Line 1521 (5.7.7).**

> "An act made within an agreement, or a payee pointer (Money) to which a receipt named in a Statement's `settlement` (rule 5.10.1), or a receipt's `paid`, was paid, that the rotation of its own signer left out or disowned (Identity, rule 17), and on which another party's act rests (rule 5.7.6), is disputed, as shown: a verifier MUST answer disputed for it and for everything that rests on it, naming both, who disowned, with the rotation, and who relied, with the act, and never one of them as the one at fault (the frame, §5)."

*What I took it to mean.* Two things can be disputed. One is an act made within an agreement. The other is a payee pointer to which a payment was made, the payment shown either by a receipt that a Statement names in `settlement` or by a receipt whose `paid` names that pointer. Either is disputed where its own signer's rotation left it out or disowned it, and another party's act rests on it.

*What else it could mean.* "or a receipt's `paid`" could be a third subject: the entry a receipt's `paid` names. For a pointer made for an agreement, "its own signer" is the delegate who signed it, while the rule's last sentence speaks of "a pointer its payee disowned". And "on which another party's act rests" could need a direct naming, since 5.7.6 lists fields (1519), or could allow a chain through the receipt, since the Statement names the receipt and not the pointer.

**4. Line 1490 (5.4.5).**

> "Where the Terms name no record, two such attempts are ordered by knots alone (rule 5.8.3): one, B, is shown after the other, A, where B meets the ending condition only when signatures shown after A's acts are counted, and does not meet it without them; then A dissolves, and B counts for nothing."

*What I took it to mean.* Of two attempts A and B, B is later where B reaches the condition only by counting signatures on acts that are themselves shown, by knots, after A's acts. Then A dissolves, where it meets the condition and 5.4.3 allows it, and B counts for nothing.

*What else it could mean.* "signatures shown after A's acts" could be parties' signatures that come later in any sense. "is shown after" here gives the phrase a second reading, though 5.8.3 says "This part has one reading of "shown after", the frame's" (1533). The rule speaks of "two such acts" under a record and "two such attempts" without one, while (a) reads all dissolving Statements "together" as one attempt (1483). So it is not clear between what a fork of the dissolution can stand.

**5. Line 1486 (5.4.3).**

> "**Where a dissolution stands**: at the later of the acts that meet the ending condition, the latest of them by the order of rule 5.4.5, and the ground the body's cMIP gives for the last obligation met; every act shown after it is after the dissolution (rule 5.5.3), and an act with no order shown against it is read as rule 5.5.3 says."

*What I took it to mean.* The dissolution stands at the later of two points: the latest of the acts that meet the condition, and the ground the body's cMIP gives for the last obligation met. Acts shown after that point are after the dissolution.

*What else it could mean.* "the later of" (of two) and "the latest of them" (of many) may name one point or two. 5.4.5 orders two attempts, not the acts within one, so "the latest of them by the order of rule 5.4.5" has no order to use where one attempt's acts, several parties' assents, show none among themselves. The ground for the last obligation met may be unordered against the ending's acts, or be no act at all. And where a cMIP answers valid from the record "with no act of a party" (1483), no act is left for the dissolution to stand at.

## What I could not answer from the document

Each item is a question the text would have to answer for a verifier to be written from it, with the line or lines where the gap is.

1. (1264) What makes Terms "bare"? Is "not to be used bare" a rule a verifier applies, with an answer, or a warning to people and clients? It is marked neither as included commentary nor as client conformance (11), and valid Terms always name at least the body's cMIP (1311, 1317, 1457).
2. (1268, 1545) Which holds where Terms name one keeper and no record, something was owed, and the keeper stops: "No rule of this part needs a particular server, platform or software author to remain for an agreement to be left" (1268), or "they can never be dissolved" (1545)? And is 1268's "left" the leaving of 5.3.2, through the ending condition (1477)?
3. (1276, 1471, 1477) Is the signer of Terms that carry `for` a known party of them? 1276 and 1477 count "the signer of the Terms among them", while 5.2.1 leaves "whether their signer must be one of their parties" to the completion's cMIP (1471).
4. (1286) In "of a dissolution, the tip and the act that carries it", which act "carries" a tip of a dissolution? What is built on such a tip beyond "the assents to Terms that carry a closing pointer", which 5.7.6 needs in order to say who relied on a branch (1519)?
5. (1333, 1350, 1495) Which are "the four words" of 1350, when 1333 names three? And what is the sort of a power "over Terms" (1350)? None of 0, 2 and 3 names a Terms act, a pair may not name this part (1350), and 5.5.1(b) counts every act carrying `for` only through "a power of those Terms, of the act's sort" (1495).
6. (1576) How is "one signing" read for Terms? It compares "fields 1, 2, 3, 9, 10, 11 and 12", which are Statement fields (`terms`, `kind`, `content`, `settlement`, `resolves`, `continues`, `role`). In Terms the same numbers are two fields never written, then `parties`, `authors`, `anchoring`, `bake` and `bake_at`, and not `body`, so two Terms with different words would be one signing.
7. (1384, 1461) Must `relies_on` name the cMIPs of the sockets other than the body's? And since what Terms "use" outside their fields cannot be seen in the bytes, what does a verifier check of "every other piece the Terms use", and what does it answer where one is missing?
8. (1385, 1392, 1488) What does a verifier answer of a `closing_pointer` that names a held act that is no Terms act, Terms that carry `for`, or the root of an agreement already dissolved? And of a `bake_at` that names a held act that is neither Terms nor the bake?
9. (1392, 1398, 1435) Is `bake` without `bake_at` not an Agreements act? `bake_at` is present "exactly where `bake` is present" (1392), but both lists of faults of form name only "`bake_at` without `bake`".
10. (1423) Does `role` count positions from 0? §3 says so of `authors` (1333), not of `role`; only A8's "counted from 1" (1692) implies it.
11. (1436–1447, 1547, 1837, 144) Where in the "One fault, one rule" order (1436) do two invalids fall that its step table leaves out? One is Terms "whose socket carries parameters the cMIP named does not take" (5.9.4, 1547; row 1623 has it). The other is Development rule 8's invalid for a cMIP named in a socket of a task it does not declare, or a held specification that is no cMIP (1837). And does step 8, the frame's invalid, come last, when the frame's opening checks run before any payload is read (144)?
12. (1453, 1483, 1584) May a Statement within an agreement name a kind cMIP that its Terms do not name, and still be an attempt to dissolve (1483) or a contest (1584)? 1453 says every answer under this part is "given under the cMIPs the agreement's Terms name".
13. (1483, 1598) Where does a kind's cMIP "declare" that a Statement would dissolve the agreement (1483(a))? Task 23 produces it as an answer (1598), and a specification act's fields hold no such declaration (1727–1774).
14. (1465, 1519, 1521) Is "rests on" transitive? 5.7.6 has an act rest on what it names in its own fields, and lists no `body` (1519). An assent names the Terms, not the words, which only the Terms' `body` names. A Statement naming a receipt in `settlement` names the receipt, not the pointer that the receipt's `paid` names. Do the words stand under the assents (for 5.1.5, 1465), and the pointer under the Statement (for 5.7.7, 1521), through the act between?
15. (1475, 1488, 1542, 1545) Where new Terms with a closing pointer name an agreement whose keeper no longer relays, from where does the verifier read the old Terms' assents, to show them complete before it answers "dissolved" (1475)? 5.4.4 reads only the old Terms from any copy, "its other acts as rules 5.9.2 and 5.9.5 say" (1488), which leaves the assents unchecked (1542). Yet 1545 says such Terms "are left by new Terms every known party assents to".
16. (1483, 1488, 1542) Which keepers condition the assents to new Terms that carry a closing pointer? The named agreement's, by 5.4.2(a)'s "an act not at the keepers", or the new Terms' own, read "at their own keepers" (1542)? 1488 says the old keepers "are not asked for the new Terms", and does not name the assents.
17. (1486, 1483, 1515) Where does a dissolution stand where the acts of the attempt that meets the condition show no order among themselves? Where the condition's cMIP answers valid "with no act of a party" (1483)? Where the last obligation's ground is unordered against the ending's acts? And after a fork of the dissolution is resolved, the continued act taking effect "from the resolve on" (1515)?
18. (1486, 1488) Where new Terms meet a named agreement's condition, and an obligation under it is unchecked, is the named agreement unchecked (1486) or "not dissolved as shown" (1488)?
19. (1486, 1549, 171, 209, 211) What does the answer not dissolved, as anchored, assert? The frame gives every answer of absence "as far as the acts the verifier holds show" (209; 171), and as anchored "takes the place of as shown" (211). Is the answer about the anchored acts the verifier holds, or about everything the record commits to, held or not?
20. (1488, 1483) Whose signatures count for the named agreement's ending, when "Their signers, for the named agreement's ending, are the parties the new Terms name as signers or as agreements"? Under the default, can a known party of the old agreement that the new Terms do not name sign the attempt at all?
21. (1488, 1477) What does a verifier answer of an act within a dissolved agreement that "counts for anything new" no more: an assent, a Statement of a kind, a resolve made after the dissolution?
22. (1488, 1564, 1597) What does it answer of a filling offered after the dissolution, whose spot takes "no filling"?
23. (1490, 1533, 1511, 1483) Is 5.4.5's "B, is shown after the other, A, where B meets the ending condition only when signatures shown after A's acts are counted" a second reading of "shown after", when 5.8.3 says "This part has one reading" (1533)? And is a fork of the dissolution between two acts (1511) or two attempts (1490), when the dissolving Statements are "read together" as one attempt (1483)?
24. (1490, 1544) Under keepers and no record, where a keeper whose answer is needed cannot be reached, can a verifier answer dissolved at all? That answer rests on there being no earlier attempt, and no fork among the ending's acts, at that keeper. 5.9.3 needs a keeper's answer "for an answer of absence, where that keeper alone could hold an act that counts" (1544). It says neither whether dissolved rests on such an absence, nor what "alone" means under a socket that asks for a count.
25. (1495) Does an assent to new Terms that carry a closing pointer still count toward those Terms' own completion? 5.5.1(c) says such an act "counts in the signer's name as that party's act toward that agreement's ending, and as nothing else".
26. (1495, 1515, 1576, 1626) What is the answer for an act of this part carrying `for`, with no power of its sort, signed by someone who is not one of the agreement's signers? Is it "not shown as a resolve" (1515), one act of a signing that can never be whole (1495, 1576), or not valid (1626)?
27. (1505, 1511) Under Terms that name a record, "two anchored acts are no fork" (1511). Which of two anchored acts of one signer's line, naming the same `previous`, counts, since 5.4.5 orders only acts that would dissolve? And does 5.6.2's "MUST answer fork for both" (1505) still hold there?
28. (1505, 1568, 1542, 1549) Under Terms that name a record and keepers, does an unreachable keeper make a filling unchecked (1568) and a fork question unchecked (1505), when the keepers there "condition nothing" (1542, 1549)?
29. (1515, 1523, 1511) Is an act of the forked signer whose `previous` names the shared act a resolve (1515), or "A third act after the shared act of a forked line", "a tip of the same fork, not a resolve of it" (1523)? And is a resolve of two `[]` tips that itself carries `[]` (1515) a third act carrying `[]`, and so a third tip (1511)?
30. (1517, 1495, 1497, 187) In whose name does a resolve made through a power count: "the signer whose line forked" (1517), or the agreement, "never in its signer's own" (1495), since "No one acts in a person's name" (1497)? And which signer is meant where the fork is of the dissolution, or of a line of another layer?
31. (1517, 1503) "A power cannot resolve a fork of the assent it rests on: where the Terms that give the power are themselves in a forked line, only that line's signer can resolve it." How are Terms in a forked line, being each "its signer's first act within the agreement it begins" (1503)? And which assent does a power rest on?
32. (1521, 1580) For a payee pointer made for an agreement, whose rotation can make it disputed: "its own signer", the delegate who signed it, or "its payee", the agreement, which has "no rotation" (1580)?
33. (1542, 217, 200) Does an act that a verifier fetched from a keeper before the keeper stopped relaying still count "as the verifier fetched it" (1542)? Is a verifier's own failure to reach a keeper part of "the same acts held" (217)? If not, two verifiers that hold the same acts may answer differently.
34. (1542, 1459, 1465) Must the words, the cMIPs' specification acts and the receipts that Statements name in `settlement` be at the keepers, or may they come from any copy? 5.9.2 conditions only acts within the agreement and acts of another layer made for it, and these are neither.
35. (1549, 1606) Is a Statement that carries an act's anchoring, which "is not an act this rule counts" (1549), an act within the agreement for 5.6.1's line and 5.7.2's forks? Does it need its own anchoring, a power, or a signer with standing?
36. (1558, 1402–1415) How does "an assent to them" carry an amount (1558), when a Statement has no amount field and an assent carries no `content` (1408)?
37. (1570, 1549, 1597) When can a filling's proof name Terms other than those it is made within? 1570 makes such a filling not valid, while 5.9.5 reads a filling "under the anchoring of its own Terms, those its proof names" (1549), and task 22 returns "the Terms that proof names" (1597). And after the holder assents "to Terms of a new agreement" (1570), under which Terms' keepers and record is the filling read?
38. (1570, 1584) What becomes of a filling's tie, and of its holder's standing to contest, where no obligation to or from it ever existed, before the end and after it? The tie ends only "once there has been at least one obligation" (1570).
39. (1580, 1153, 1149) For a receipt paid to an agreement's payee pointer, what answers Money's rule 5(c), "the entry is the one rule 3 gives for that payment" (1153)? An agreement has "no routing declaration" (1580), and its Terms carry no socket for routing.
40. (1584) Does a contest made for the agreement, counting in its name under a power of sort `contest`, have standing? The standing list names known parties (an agreement that is a party, through an act counting in its name) and fillings' holders, not the agreement itself. Yet the same rule gives "a power's of sort `contest`" the contest's effect, whom it reaches and how it is settled.
41. (1307, 1592, 1605) How does a verifier find the Module that reads a record, and so the anchoring cMIP, from field 9's 32 bytes, when "how the 32 bytes name them is the anchoring task's" (1307), the task that cMIP fills?
42. (1608, 1467) What is "the one re-signing" (1608)? Until it happens, is every act of another layer made for an agreement under a pair power unchecked? And how does 5.1.6's "Where the verifier holds the act the `spec` names" (1467) read a pair whose `spec` is a chapter's name, which is no act?
