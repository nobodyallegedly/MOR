# Edits made on his word after the passes

*The lead's record. After the structural passes S1 to S5 and the compare (28 December), the text `docs/mir/next/MIR.md` changes only on his word, one proposal at a time, each recorded in `docs/decisions.md`. This file lists each such edit, old and new, with the ledger entry that decided it, so that the record of changes to the text stays complete beside `pass-1-edits.md` to `pass-5-edits.md` and `lead-edits.md`. Nothing here is a decision; the ledger is.*

## 28 December, socket is the channel of a task (the ledger: "Socket is the channel of a task, whatever answers: the frame's definition is reworded, and the queue is worked now")

Seven places. His words: "To me a task is an action, a socket is a “channel”. Whether cMIP or not."; "Each socket expects a set of potential answers to a task. So, at one point (in my head) socket and task were two sides of the same coin."; on the frame's definition, "I wonder if all that part about rails and anchoring is needed at that point in the text"; to the stripped proposal, "Yes pls".

1. **The frame, §6, the definition.** Old: "Most tasks are asked through a socket; the table says which are asked another way. **Socket**: a field of an act's format that names the cMIP answering a task. Every field of an act that names a cMIP as the answer is a socket, and nothing else is: a field that names a relay, a Module or an act is not. The same question asked in two fields is two tasks." New: "**Socket**: the channel through which a task is asked: the place in an act, named by its layer's part, that says who answers and through which the answers the task allows come back (§5). Task and socket are two sides of one coin: each socket asks one task, and the same question asked in two fields is two tasks. What stands at the other end, a cMIP with its parameters, a Module reached for its cMIP, a record, each part says of its own sockets."
2. **The frame, §6, after the task table.** Removed: "Most tasks are asked through a socket of an act of their layer; each layer's part names the field. Three are asked another way: task 1 is asked of a claim, by the cMIP the reader adopts; task 3 is asked of the proof a link claim (Identity, §2) carries, by the cMIP the reader adopts for the protocol the claim names; task 6 is asked through the rail Module a receipt names, whose field 5 names the payment cMIP (Money)." The paragraph now opens with "Task 11 is asked through the one socket named `anchoring` …"; the sentences on **anchored** stand.
3. **The preface, the primer.** Old: "Socket: a field of an act's format that names the cMIP answering a task (§6)." New: "Socket: the channel through which a task is asked, the place in an act that says who answers (§6)."
4. **Money, rule 6.** Old: "Task 6 is asked through no socket of an act of this part: a verifier MUST ask it through the rail Module a receipt's `rail` names, under the payment cMIP that rail Module's specification names in its field 5 (the frame, §6; Development). Nothing else names it: no field of an act of this part, and no field of the Terms an invoice serves." New: "Task 6's socket is a receipt's `rail`: a verifier MUST ask it through the rail Module that field names, under the payment cMIP that rail Module's specification names in its field 5 (the frame, §6; Development). Nothing else names it: no other field of an act of this part, and no field of the Terms an invoice serves."
5. **Money, §5, task 6.** Old: "Asked through the rail Module a receipt's `rail` names, whose field 5 names the payment cMIP it works under (rule 6), and through no socket of an act of this part." New: "Asked through a receipt's `rail`, its socket, which names the rail Module whose field 5 names the payment cMIP it works under (rule 6)."
6. **Development, rule 9.** Old: "a socket names no Module (the frame, §6)." New: "a socket names a Module only to reach the cMIP it works under, as a receipt's `rail` does (Money, rule 6)."
7. **Agreements, §3, Kinds of value.** Old: "**A socket** is a cMIP and its parameters;". New: "In the bytes of this part, **a socket** is a cMIP and its parameters;".

Left as they are, by the lead's reading, told to him: Identity's §5, tasks 1 and 3, "through no socket" (asked of a claim, the cMIP the reader adopts answering; no field of an act carries their channel); Development's rule 8, "A socket names at most one cMIP"; Development's §6 open parameter "A socket naming a specification that is no cMIP" (still open, queue item A.10). Working documents that still carry the old definition: `glossary.md`, `terms-inventory.md` (records of S2, not revised).

Result sha256 `70e01ec8b4fb38b0a0ea1093eceba1b53f432b7efe645ee33b55998987dabe10`, 1,906 lines, 64,822 words.

## 28 December, the answer behind Identity's row "evidence whose signer's chain cannot be resolved" (the ledger: the Then line of 12:54 in "Socket is the channel of a task …")

Two places. His word: "Yes, fine".

1. **Identity, rule 11.** Added after "evidence that does not count yet makes it none counts yet instead.": "Stopped by evidence that cannot be checked, the chain is unchecked from that position (the frame, §5)."
2. **Identity, §7, the answers table.** Old: "| unchecked | evidence whose signer's chain cannot be resolved | none cited |". New: "| unchecked | evidence whose signer's chain cannot be resolved | rule 11; the frame, §5, unchecked |".

Result sha256 `357c8172bef2de2b0384a84f17333765975eff8decbf62377c3a5c47ffebb672`, 1,906 lines.

## 28 December, one pointer in his §3, How an act is signed (the ledger: the Then line of 12:56 in "Socket is the channel of a task …")

His word: "Agreed". Of the five first uses S5 flagged in his sections, the lead read three as plain English (rests on, kinds, recipients) and one as already pointed (text field, "(Text)"); one is the term.

1. **The frame, §3, How an act is signed.** Old: "by an act that counts." New: "by an act that counts (Identity, §2)."

Result sha256 `74dc8b7bb5f30c05f2588bd2570966688bf4690258906a96dd3f34b590402823`, 1,906 lines.

## 28 December, rule 5's step "the home receipt checks" reaches rule 24 (the ledger: the Then line of 13:02 in "Socket is the channel of a task …")

His word: "Understood and agreed". The step's old citation, "rule 21", covered by position the paragraph now numbered 24 ("Evidence counts only while its signer's chain keeps it"); after S5 no step of rule 5 reached it.

1. **Identity, rule 5, and row 5 of its check-order table.** Old: "the home receipt checks (rules 21, 22 and 37)" and "| 5 | the home receipt checks | rules 21, 22 and 37 |". New: "(rules 21, 22, 24 and 37)" in both.

Result sha256 `2c8a39f8aec2bf1cb5ab9553974661fc4d7e5bc986fad5a463f21ec1591063b5`, 1,906 lines.

## 28 December, "line" and "predecessor" defined once, before Fork; the forks pointed line by line (the ledger: the Then lines of 13:46–13:55 in "Socket is the channel of a task …")

His words: "Yes i is cleaner"; "I’d define the line first, then get in the complexity of the five. Then I’d define fork as a separate entry"; "If the definition already exists why repeat it for fork. Why are they so much farther apart?"; "Or… we could define fork, refer to each section to see how they are solved line by line."; "Shouldn’t lines be defined before forks"; "Yes". Three places; the first two are in his §3 definitions, on his word.

1. **The frame, §3, his definitions, a new entry before Fork.** Added: "- **Line**: acts that follow one another, each naming the act before it, its **predecessor**, in the field its line gives; the first names none. The core has five kinds of line: a signer's sequence, by `prev` (§3, Sequences); the identity chain, by field 0, the chain act a rotation follows (Identity); a numbered line, by its own field (§3, Numbered lines); a chain in `objects`, by its entry (§3, Chains); a signer's line within an agreement, by `previous` (Agreements, 5.6)."
2. **The frame, §3, his Fork definition, the last sentence.** Old: "What a fork means for the acts of a layer, and what resolves it, is that layer's part." New: "What a fork means for the acts of a layer, and what resolves it, is that layer's part: for a sequence, Identity (rule 17); for the identity chain, Identity (rules 12 and 30); for a numbered line, §3, Numbered lines; for a chain in `objects`, §3, Chains; within an agreement, Agreements (5.7)."
3. **The frame, §3, Chains.** Old: "the chain and its **predecessor**: the act of that chain it follows." New: "the chain and its predecessor: the act of that chain it follows." (the word now defined once, above).

Result sha256 `3e4d887b5f1938c464bf7ca593b9319aea1c349f1d5b8b62df7e4f33ea217c3c`, 1,907 lines.

## 28 December, Money's rule 1 redrafted: the pointer that counts (the ledger: the Then lines of 14:01–14:10 in "Socket is the channel of a task …")

His words on the old rule: "The double payee is not needed / It reads unnecessarily complex. / I assume pointer is defined earlier in the text. / We begin by stating that they are chained and this is confusing. What is the rule trying to achieve? Define the pointer that counts. / I think there are false assumptions too… rotating is not needed to change the flow, only the vault. / Let’s slow down and redefine together"; to the redraft, "Much better yes".

1. **Money, rule 1.** Old: "A payee's payee pointer acts are a numbered line (the frame, §3, Numbered lines), each naming the one before it in `previous`, all signed for one `payee`; the `rails` of the act that counts are the flow. A client displays a fork of the line to the payee, who resolves it by rotating. A payee pointer act a rotation left out or disowned never counts, its standing being Identity's (Identity, rule 17); a receipt to it is read by rule 5. Which pointer counts is answered as shown." New: "A payee's pointers form one numbered line, each naming the one before it in `previous` (the frame, §3, Numbered lines). The pointer that counts is the latest act of that line while it is unbroken and unforked; its `rails` are the flow. A pointer a rotation left out or disowned never counts (Identity, rule 17); a receipt to it is read by rule 5. A client displays a fork of the line to the payee; the payee's rotation resolves it, as the frame says. Which pointer counts is answered as shown." The rule's title and its normative content are unchanged: the rotation is the fork's remedy, never the flow's, as the lead told him.

Result sha256 `dc2bf4ab05fc26f135581a74365add431e644974910e997382647524710fea97`, 1,907 lines.

## 28 December, a fork of an agreement's payee pointers is resolved by the agreement's resolve (the ledger: the Then lines of 14:13–14:17 in "Socket is the channel of a task …")

His words: "So there is no way to solve it a such?"; to the choice between a stated cost and the resolve, "Yes, b. Agreements has a way to solve this. I understand that the pointer pints to money, but, it points from agreements"; to the three sentences, "Yes! Yay". Agreements' part changes under his two warnings ("This version of agreements is not to be used bare. Big warning needs to be placed on it."; "If agreements it’s always a cMIP").

1. **Agreements, 5.7.2.** "This part knows two kinds of fork." becomes "three"; added after the dissolution's sentence: "The third is of a line of acts of another layer made for the agreement, a payee pointer line among them (Money, rule 4): two such acts that count in the agreement's name (rule 5.5.1) and name the same `previous` are a fork of that line; one that does not count is no tip."
2. **Agreements, 5.7.4.** Added after the dissolution's sentence: "A fork of a line of another layer made for the agreement is resolved only through such a power; with none, the fork stands, and what that means for the line is its layer's (Money, rule 4)."
3. **Money, rule 4, the last sentence.** Old: "Who writes an agreement's first payee pointer, and what resolves a fork of its pointers where no rotation applies, are Agreements'; this part shows such pointers and decides nothing." New: "Who writes an agreement's first payee pointer, and which of its pointers count in its name, is the power's answer (Agreements, 5.5.1); a fork among pointers that so count is the agreement's to resolve, by a resolve made for it (Agreements, 5.7.2 and 5.7.4): the pointer the resolve continues counts from the resolve on, the other tips are set aside, and with no resolve no pointer counts from the fork (rule 1). This part shows such pointers and takes Agreements' answer."

Result sha256 `2365e50b58c192e0954085e48e66c3fea0849c16e936138e609511819da52831`, 1,907 lines.

## 28 December, the three tasks that change no answer of the core (the ledger: the Then lines of 14:19–14:21 in "Socket is the channel of a task …")

His words: "Not sure I understand the wording of the second half"; to the plainer clause, "Yes, better. Thanks".

1. **The frame, §6.** After "A cMIP checks an act and gives its answer in the words of §5, with its ground." added: "Three tasks change no answer of the core: Identity's task 1, Text's task 4 and Envelopes' task 5; there the cMIP answers in its own words, which are never the core's." The three tasks' own sentences stand as they were.

Result sha256 `27510462878a6821a71a33de6bdb04d40264d1838245bd164b3e3f0371a83626`, 1,907 lines.

## 28 December, Appendix B's "statement" line becomes the "value line" (the ledger: the Then line of 15:05 in "Socket is the channel of a task …")

His word: "Agreed". Of the three senses of "statement" (Agreements' Statement, the act; Appendix B's header line; the relay program's statement, Development), the header line is renamed; the act's word is decided and stays; the relay program's, lowercase and defined where it stands, stays.

1. **The frame, Appendix B.** Old: "A line is a **statement**, whose value is read from a field and written in the core's own names, or a **pointer**, …". New: "A line is a **value line**, whose value …, or a **pointer**, …".
2. **The §8 tables of Envelopes (V3, V4), Money (M3, M4), Agreements (A8) and Development (D3, D5)**, the "kind" column: seven cells "statement" become "value".

Result sha256 `960d5b56dfa6f2d10eadadc3157b7896ca260b50b9f29dbecd8b0c592cb1ff0f`, 1,907 lines.

## 28 December, "counts" defined once, in his §3 (the ledger: the Then line of 15:54 in "Socket is the channel of a task …")

His word: "Yes, better above than lost in the text".

1. **The frame, §3, his definitions, a new entry before How an act is signed.** Added: "- **Counts**: an act, a value or a key counts where every verifier, from the bytes it holds, reckons it as holding: as the one in effect at its place, as valid toward what a rule reads it for, or as made in the name it claims. The **counting** act or value is the one that counts."
2. **The frame, §3, How an act is signed.** The pointer placed at 12:56 comes out: "by an act that counts (Identity, §2)." is again "by an act that counts.", the definition now standing above.
3. **Identity, §2.** Old: "**Counts**: of a chain act, …". New: "Counts, in this part (the frame, §3): of a chain act, …" (the part's own case of the general word, no longer the definition).

Result sha256 `fb913d1da295e954d6f542d1187365470ec4f6d14120ecb238c132216bd0529c`, 1,908 lines.

## 28 December, the client's verb in the two leftovers (the ledger: the Then line of 16:03 in "Socket is the channel of a task …")

His word: "Agreed". S2's rule: the verifier shows (its answer word), a client displays.

1. **The marking "shown, not compared"** (Appendix B, Matching; Money's §8, M3 and M4 and the `your signature` paragraph; Agreements' §8, A-line on the amount): five places become "displayed, not compared"; the Matching sentence "its common lines are shown and not compared" becomes "are displayed and not compared".
2. **Envelopes, rule 6.** Old: "a key that does not is ignored, and shown so by the client". New: "and displayed so by the client" (rule 10 already said "what a client displays under rule 6").

Result sha256 `94f778cc75cbc497de26ef4256e029ccc0c7eaa1f92d8f0a8db804fea29affc6`, 1,908 lines.

## 28 December, *client conformance* widened to the reader's client (the ledger: the Then line of 16:05 in "Socket is the channel of a task …")

His word: "Yes to widen". The marking stood on 37 rules, many of them the reader's client's; the definition named the signer's client only.

1. **The frame, §2, his Client conformance paragraph.** Old: "A rule that only the signer's (§3) own client can honour is marked *client conformance*: no verifier can check it, and the text says so." New: "A rule that only a client can honour, the signer's (§3) or a reader's, is marked *client conformance*: no verifier can check it, and the text says so."
2. **The preface, the markings.** Old: "*Client conformance* marks a rule that only the signer's own client can honour: no verifier can check it, and the text says so (§2)." New: "*Client conformance* marks a rule that only a client can honour, the signer's or a reader's: no verifier can check it, and the text says so (§2)."

Result sha256 `9626e96285b604e6a9e5041601a71e4e968c11871d9c7b3f2da482a677bd42d1`, 1,908 lines.

## 28 December, a key delivery for an act that needs no text needs none (the ledger: the Then line of 16:07 in "Socket is the channel of a task …")

His word: "Excuse it". Item 14 of `docs/lead/notes/2026-12-20-for-his-whole-read.md` and 2.12 of the review windows' note; the first of the four markers.

1. **The frame, §4, `text`.** Old: "…nor does an encryption key (Envelopes, type 4), an act of Identity's kind (Envelopes, rule 4)." New: "…nor does an encryption key (Envelopes, type 4), an act of Identity's kind (Envelopes, rule 4), nor a key delivery for an act that needs none (Envelopes, §3)."
2. **Envelopes, §3, The route to a text.** Added after "that is the text reached;": "where the act it names needs none, an act of Identity, the delivery needs none;".
3. **Envelopes, §6.** The bullet "A key delivery for an act that reaches no Text act … (open: the lead)" removed.

Result sha256 `ac9a608d3c1ec1f7d47395ee75050baf5a72b5d2024f4fc704fb57a77922541b`, 1,907 lines.

## 28 December, a socket naming a held specification that is no cMIP (the ledger: the Then line of 16:09 in "Socket is the channel of a task …")

His words: "Could you give me a practical example pls?"; "Understood and agreed". The second of the four markers.

1. **Development, rule 8.** Added after "where it does not hold the cMIP, unchecked.": "A held specification that is no cMIP, named in a socket that expects one, fills it with nothing likewise: the act is invalid, naming the specification and the task; one not held is unchecked (rule 10)."
2. **Development, §6.** The bullet "A socket naming a specification that is no cMIP (rules 8 and 9): what a verifier answers is not said (open: the lead)." removed.

Result sha256 `ca6d217b3ef8c57b8a4615134d84fac49fcbcc6d719a64d7803fa055f6725715`, 1,906 lines.

## 28 December, a number the frame does not give, in Development's field 2 or 16 (the ledger: the Then line of 17:26 in "Socket is the channel of a task …")

His word: "Yes". The last two markers; none remains in the text.

1. **Development, rule 6.** Old: "What a verifier does with an entry that names a number the table does not give is not said (§6)." New: "An entry naming a number the table does not give is a value outside the format: the bytes are not a Development act (§3)."
2. **Development, §7, the answers table.** Added after the field 11/13 row: "| not a Development act | field 2 or field 16 with a number the frame does not give | this part's §3; rule 6 |".
3. **Development, §6.** The two bullets "A number in field 2 that the frame's table does not give" and "A number in field 16 that the frame does not count" removed.

Result sha256 `1ccea741188b9b79d3c976359cefc316abf0f446ec3b27e56c0c4a851f491fb2`, 1,905 lines.

## 28 December, Identity's rule 56: the "encrypted separately" sentence replaced (the ledger: the Then line of 17:56 in "Socket is the channel of a task …")

His word: "Sounds good to me". Item 2.6 of the review windows' note; a MUST that could not be honoured (one act has no copies to encrypt separately) replaced by the statement of the protection the shape gives.

1. **Identity, rule 56.** Old: "Its key is delivered only to whoever should see it, as Envelopes says, and each copy of a private link MUST be encrypted separately, so that stored copies cannot be matched." New: "Its key is delivered only to whoever should see it, as Envelopes says. A claim and its confirmation are two acts, each sealed under its own key (Envelopes, rule 4), the confirmation naming the claim inside its lock: nothing in their outsides pairs them but timing and address."

Result sha256 `cfe5af43ce9bcd6d6940802a8e86db47f5a1980a57e2e413c9f68a15790dae4a`, 1,905 lines.

## 28 December, bare hexadecimal narrowed to the machine side (the ledger: the Then lines of 18:02–18:04 in "Socket is the channel of a task …")

His words: "What can be made to help the client differentiate"; "It could come from a note the client reads and not the user no?"; "Narrow it I think it’s best, don’t you think?". Supersedes the decision of 18 October (F349, "Bare hex stays accepted") in its scope, not in its acceptance: bare hex stays accepted, from programs and the client's own files.

1. **The frame, Appendix A.** Old: "A bare string of 64 hexadecimal characters, `0` to `9` and `a` to `f`, is accepted wherever a 32-byte hash is read, and is read as the kind asked for." New: "A bare string of 64 hexadecimal characters, `0` to `9` and `a` to `f`, is read as a hash only where it comes from a program the client calls or is called by, or from a file the client wrote itself, and is read as the kind asked for. From a person, or from any text a person may have written, a client accepts the human form only."

The lead's, mechanical, with this edit: Appendix B's kind line, "with the kind the layer's part adds, a statement, always" becomes "a value line, always", a leftover of the rename of 15:05.

Result sha256 `aa4617ee94745e361dec5e4efa30324192c7a958712c5f8ead34c998c4348fc8`, 1,905 lines.

## 28 December, the forward-secrecy cost stated (the ledger: the Then line of 18:10 in "Socket is the channel of a task …")

His words: "Correct. It’s a matter of contacting relays to have the data deleted sadly". Item 3.8 of the review windows' note; the paper's draft said it, the MIR did not.

1. **Envelopes, rule 8, after the encryption-key passage.** Added: "*Stated cost*: replacing an encryption key protects nothing sealed before it; whoever holds a replaced key opens everything that was sealed to it, for as long as those bytes exist, and whether a relay deletes them is its policy (rule 14)." The last clause is his remark, pointed at the rule that holds it.

Result sha256 `8369907eee08dfaee015e0b3a0e84ecf5e19085bce38cd2b499bcf0e46d1fbb5`, 1,905 lines.

## 28 December, the counter signature goes: an assent is never taken back (the ledger: "The counter signature goes: an assent is never taken back by its signer")

His words: "Drop it. Signing a contract cannot be back tracked only the contract clauses can free the signer from any pending obligations". Agreements' part changes under his two warnings. Twenty-one places; rule 5.3.3 removed whole, 5.3 ending at 5.3.2 (no renumbering); kind 1 and the power's sort 1 not written, and never reused. The principle his words state is written into 5.3.2: "An assent is never taken back by its signer: whether it still counts toward a completion not yet reached is the completion cMIP's (task 19); once Terms are complete, a party leaves them only as their ending condition, or a spot's cMIP for a filling, allows." (the lead's wording of his decision, with 5.3.3's last sentence kept inside it).

OLD: - **Statement**: the act (type 1) made within Terms: an assent, a counter signature, a contest, a resolve, or a Statement of a kind a cMIP defines.
NEW: - **Statement**: the act (type 1) made within Terms: an assent, a contest, a resolve, or a Statement of a kind a cMIP defines.

OLD:  **Counter signature**: a Statement of kind `counter_signature`, by which a signer cancels an assent of its own, or one made in the same party's name, before the Terms are complete (rule 5.3.3).
NEW: (removed)

OLD: **The four words** are `assent`, `counter_signature`, `contest` and `resolve`, numbered 0 to 3; as a power's sort, 3 reads `resolves`.
NEW: **The three words** are `assent`, `contest` and `resolve`, numbered 0, 2 and 3; 1 is not written, and never reused; as a power's sort, 3 reads `resolves`.

OLD: an unsigned integer is one of the four words;
NEW: an unsigned integer is one of the three words;

OLD: **A kind** is one of the four words or a socket whose cMIP is a hash in the bytes.
NEW: **A kind** is one of the three words or a socket whose cMIP is a hash in the bytes.

OLD: power = [ sort: 0 / 1 / 2 / 3 / hash / layer-type, rule: socket ]
NEW: power = [ sort: 0 / 2 / 3 / hash / layer-type, rule: socket ]

OLD: ; 0 assent, 1 counter_signature, 2 contest, 3 resolves;
NEW: ; 0 assent, 2 contest, 3 resolves;

OLD: ; sort 4 is not written, and never reused
NEW: ; sorts 1 and 4 are not written, and never reused

OLD: kind = 0 / 1 / 2 / 3 / [ cmip: hash, params: any ]   ; assent, counter_signature, contest, resolve, or a socket (task 23) whose cMIP the bytes require as a hash
NEW: kind = 0 / 2 / 3 / [ cmip: hash, params: any ]   ; assent, contest, resolve, or a socket (task 23) whose cMIP the bytes require as a hash; kind 1 is not written, and never reused

OLD: | `kind` | yes | `kind`: `assent`, `counter_signature`, `contest`, `resolve`, or a socket (task 23) |
NEW: | `kind` | yes | `kind`: `assent`, `contest`, `resolve`, or a socket (task 23) |

OLD: left out for an assent, a counter signature and a resolve, and optional, any value, for a contest
NEW: left out for an assent and a resolve, and optional, any value, for a contest

OLD: `content` on an assent, a counter signature or a resolve;
NEW: `content` on an assent or a resolve;

OLD: for every question under them but the completion itself and a counter signature (rule 5.3.3): no obligation is met
NEW: for every question under them but the completion itself: no obligation is met

OLD: an identity that signed as a party is a known party, bound as the known parties are, whatever the words call it.

NEW: an identity that signed as a party is a known party, bound as the known parties are, whatever the words call it. An assent is never taken back by its signer: whether it still counts toward a completion not yet reached is the completion cMIP's (task 19); once Terms are complete, a party leaves them only as their ending condition, or a spot's cMIP for a filling, allows.


OLD: 5.3.3. What a counter signature cancels. A Statement of kind `counter_signature` cancels one assent, and no one else's: the latest assent to the Terms its `terms` names that lies before it in its signer's own line within the agreement (rule 5.6.1), or, where it carries `for`, the latest assent made in that same agreement's name (rule 5.5.1). It cancels only where it is not shown after the assents that complete the Terms (rule 5.8.3); where no order is shown between it and them, it cancels, and the Terms are not shown as complete. A counter signature shown after the completion cancels nothing and is shown so: once Terms are complete, a party leaves them only as their ending condition, or a spot's cMIP for a filling, allows.
NEW: (removed)

OLD: , a counter signature's standing among them, is unchecked.
NEW:  is unchecked.

OLD: A counter signature against a completing assent is no fork: it cancels or it does not (rule 5.3.3); two fillings of one spot
NEW: Two fillings of one spot

OLD: whether a counter signature is shown after the assents that complete the Terms (rule 5.3.3); whether an act made for the agreement
NEW: whether an act made for the agreement

OLD: | not shown | Terms not complete, naming the assents lacking, and a counter signature with no order shown against the completing assents | rules 5.3.1 and 5.3.3 |
NEW: | not shown | Terms not complete, naming the assents lacking | rule 5.3.1 |

OLD: | shown | a counter signature after the completion | rule 5.3.3 |

NEW: (removed)

OLD: `assent`, `counter_signature`, `contest`, `resolve`, or the `mspec` of the kind's cMIP
NEW: `assent`, `contest`, `resolve`, or the `mspec` of the kind's cMIP

Result sha256 `4baf8aaae9afe18ce9bfe1144a98a27ed1b1f0526d688acaaa34245c14ce74a3`, 1,902 lines. The companion (`MIR-companion.md`), `glossary.md` and `terms-inventory.md` still describe the counter signature; the companion's revision follows the one merge.

## 29 December, the vault source's cost stated (the ledger: the Then line of 16:19 in "The counter signature goes …")

His words: "Yes, I mean, these are for telling the world “pay me here”, being public is fine". Item 3.13 of the review windows' note.

1. **Money, §3, the vault entry.** Added after "the source's form is the rail Module's, the entry's the encoding's (§6).": "*Stated cost*: a source published in a chain act is readable by all, and what it reveals of the payee's receipts on that rail is the rail Module's to state."

Result sha256 `cb8b9a20ccef04f392a89b877ffa46c431466b9e5fb1457d3e1e1a425a33275a`, 1,902 lines.

## 29 December, the operators' cost stated at Identity's rule 2 (the ledger: the Then line of 16:23 in "The counter signature goes …")

His word: "Fine". Item 3.16 of the review windows' note.

1. **Identity, rule 2, at the end.** Added: "*Stated cost*: distinct operators are distinct identities, and the core cannot tell whether one party stands behind several; the choice of homes is part of the owner's own security, as rule 3 says of a single home."

Result sha256 `2b684fa2c22ca6b522ab56bcef9467b4420b7a332fd9c4ae010c45d7939eeda4`, 1,902 lines.

## 29 December, "the bake's chain" named for what it is: earlier Terms about the bake (the ledger: the Then line of 17:12 in "The counter signature goes …")

His words: "I’m confused about the second one."; after the lead's example of a lease of a lease traced back to the baker, "Ah, so it’s someone leasing a lease because their agreement allows it."; "Yes pls". Item 19 of the whole-read note; Agreements under his two warnings.

1. **Agreements, §3, field 20 `bake_at`.** Old: "a hash: the act of that bake's chain these Terms relied on (rule 5.8.4)". New: "a hash: the earlier Terms about that bake these Terms relied on (rule 5.8.4)".
2. **Agreements, 5.8.4.** Old: "Terms that name a bake name in `bake_at` the act of that bake's chain they relied on (Envelopes): a knot to the bake's chain. A verifier MUST answer whether the Terms hold from the baker, as shown: shown where the bake's signer is a known party of the Terms, or where `bake_at` names an act of the bake's chain that earlier Terms, holding from the baker, name in turn, followed back act by act to the bake; otherwise not shown, naming where the trace stops." New: "Terms that name a bake name in `bake_at` the earlier Terms about that bake they relied on: a knot. A verifier MUST answer whether the Terms hold from the baker, as shown: shown where the bake's signer is a known party of the Terms, or where `bake_at` names earlier Terms that hold from the baker, followed back Terms by Terms to ones the baker is a party to; otherwise not shown, naming where the trace stops."

Result sha256 `66b6a072275e47c319f54e8375ee66e736028ef4a9a46adc1aa95625d65db1b7`, 1,902 lines.

## 29 December, the default ending condition counts a party's assent to the closing Terms (the ledger: "Dubsar's reads of the rewrite …", the Then line of 17:57)

His words: "I think it works. New terms point to the old one, so the chain is there. What matters is that the new terms answer the conditions of the old one regarding signatures". DubLaw's finding L1 (`docs/lead/notes/2026-12-29-dubsar-reads-of-the-rewrite.md`); Agreements under his two warnings; the wording DubLaw's lean in the rule's words.

1. **Agreements, 5.4.2(e).** Old: "the condition is met where every known party has signed, among the acts of (a), an act of its own that names this agreement, each party by its own key …". New: "the condition is met where every known party has signed, among the acts of (a), an act of its own: a Statement that would dissolve this agreement, or its assent to Terms whose `closing_pointer` names it (rule 5.4.4); each party by its own key …". Who must sign, and how many, is unchanged.

Result sha256 `d839f2ff172f6d603133b654344e823fff828279cc4fd31842cf69ea68d31b62`, 1,902 lines.

## 29 December, a holder's standing to contest: barred only by an obligation answered not met (the ledger: "Dubsar's reads of the rewrite …", the Then lines of 18:01–18:07)

His words: "Wait… again, no rotation is needed to change the pointer. Unless Ana was paying from her vault. Maybe we found lack of elegance here. The pointer should not matter anymore, the receipt should."; "But the pointer has a chain, and following the chain one should find the matching pointer from the receipt, valid at some point in the past. / If Ana truly did not want the right to contest she would have asked a refund. So, because it’s a si ole technicality we can find a simple solution"; on the sentence, "It needs to be in a language that makes sense and that leaves no room to multiple interpretations, it is bound to sound a bit legalese. / I don’t have the Mor definition of filling in mind, so I don’t understand the sentence."; after the definitions were set beside it, "Yes, thanking for digging out the context". DubLaw's finding L2; Agreements under his two warnings.

1. **Agreements, 5.13.1.** Old: "or a filling's holder whose filling counts and whose own obligations under it the body's cMIP answers met (task 18);". New: "or a filling's holder whose filling counts and none of whose own obligations under it the body's cMIP answers not met (task 18);". A disputed obligation (rule 5.7.7) and one not yet answered no longer bar the holder; one answered not met does.

Result sha256 `1ce6d3e53af612279e6d348d4b8a21a15c4aa843c7f7d0b1357ac79788c48bb8`, 1,902 lines.

## 29 December, a filling's tie ends only once there has been an obligation and all are met (the ledger: "Dubsar's reads of the rewrite …", the Then lines of 18:08–18:13)

His words: "A filling that owes nothing yet…. Example please"; to the workshop example, "Right… she holds an option… and she has an obligation to act or not act on that option by the payment deadline. So, it isn’t quite true that she has no obligation. In this scenario, her silence can settle it."; "Right, there is a deadline. Therefore there is an anchoring. Her true assent is payment before deadline. / Agreed on the change". DubLaw's question LQ; Agreements under his two warnings.

1. **Agreements, 5.11.5.** Old: "once every obligation to and from a filling is met, the filling's tie to the agreement is at an end". New: "once there has been at least one obligation to or from a filling and every one of them is met, the filling's tie to the agreement is at an end". The empty case (a filling that owes nothing and is owed nothing at all) no longer severs the filling at birth; an obligation not yet due is an obligation, pending the body's cMIP's answer, as his reading says.

Result sha256 `5c7f17fdd343e65de0159841d28871e5d849fa81d44ab55b2547612107d6a398`, 1,902 lines.

## 29 December, the Statement that carries an anchoring is read by the task, not counted by 5.9.5 (the ledger: "Dubsar's reads of the rewrite …", the Then line of 18:15)

His words: "Agreed. Exclusion is enough". DubPay's finding P1; Agreements under his two warnings. The lead had proposed a second half ("it is at the keepers as rule 5.9.2 says, or it is nothing"); on his word the exclusion alone enters, 5.9.2 applying to the carrier as to any act within the agreement without being restated.

1. **Agreements, 5.9.5.** Added before its last sentence: "A Statement that carries an act's anchoring is read by the anchoring task (task 11) and is not an act this rule counts."

Result sha256 `dc5bcf7f395ba86e4fba86b342b034e1d4852dd5f6c89b4af6d0f90cad497315`, 1,902 lines.

## 29 December, four wordings from Dubsar's reads (the ledger: "Dubsar's reads of the rewrite …", the Then line of 18:18)

His word: "All approved". P2 (DubPay), W1 and W2 (DubWeb), D1 (the Dubsar lead); none changes a rule.

1. **Money, §5, task 17 (P2).** Old: "and the rail's proof, where it orders the payment against the change." New: "and the rail's proof, where it orders the payment against the change, or nothing where it does not."
2. **Development, §3, field 16, the table cell (W1).** Old: "the layers whose acts it implements, numbered as the frame counts them (the frame, §2), ascending, without repeats". New: "for a client, the layers whose acts it implements; for a relay program, the layers whose rules it checks beyond an act's outside, Envelopes' being every relay's; numbered as the frame counts them (the frame, §2), ascending, without repeats".
3. **Development, §3, the CDDL comment on field 16 (W1).** Old: "layers: for a relay program or a client, the layers whose acts it implements,". New: "layers: for a client, the layers whose acts it implements; for a relay program, the layers whose rules it checks beyond an act's outside,".
4. **Identity, rule 15 (W2).** Old: "a client MUST hold the signing key and MUST NOT hold the chain key;". New: "a client that signs holds the signing key, and no client holds the chain key;". The rule keeps its MUST on the backup means; the first clause, a client-conformance statement no verifier checks, drops the MUST verbs with the behaviour unchanged.
5. **Agreements, §3, the CDDL comment and the not-an-act paragraph (D1).** "kind 0, 1 or 3" becomes "kind 0 or 3" in both: leftovers of the counter signature's removal of 28 December.

Result sha256 `b863dcd44e0caad240139f3459d5739c9e9fd5dcc69c0e406f1e174a38371a82`, 1,902 lines.

## 30 December, the closing pointer reads the named agreement's Terms from any copy (the ledger: "DubLaw's answers to the strangers' reads: the closing pointer against a dead keeper", 07:21–07:34)

His words: "Let’s take the order that makes most sense whatever that is"; "So what does the dead keeper stop?"; "Ok, change makes sense. Let’s see how it trickles down". DubLaw's finding C1 (`docs/lead/notes/2026-12-29-dubsar-reads-of-the-rewrite.md`), checked against his decision of 27 November ("A dead keeper forces a new version of the agreement, no?") and his acceptance of the stated cost on 12 December ("It is fine."). Agreements, under his two warnings. The lead's first draft of the cost's last sentence said that a record also rescued the dissolution; corrected before his word, since 5.9.5 counts an act under Terms that name both keepers and a record only where both hold. The wording is the lead's; the placement of the exception at the end of 5.9.2 rather than in its first sentence is the lead's.

1. **Agreements, 5.4.4.** After "and a keeper that no longer relays does not stop it", added: ": the named agreement's Terms are read from any copy whose act id is the root the pointer names, the bytes being the proof (the frame, §3, Act id), and its other acts at its keepers (rule 5.9.2)".
2. **Agreements, 5.9.2, last sentence.** Old: "The Terms of another agreement that carry a closing pointer are read by rule 5.4.4, at their own keepers." New: "The Terms of another agreement that carry a closing pointer are read by rule 5.4.4, at their own keepers, and the Terms of the agreement that pointer names are read, for that rule's purpose, from any copy whose act id is their root (rule 5.4.4)."
3. **Agreements, the stated cost under 5.9.1.** Old: "nothing of this part reads an act of it from anywhere else." New: "nothing of this part reads an act of it from anywhere else, its Terms for a closing pointer excepted (rule 5.4.4)."
4. **Agreements, the stated cost under 5.9.3.** Old: "Terms that name one single keeper become unreadable for good the day that keeper stops relaying; where fillings stand under them, their obligations can no longer be shown met, and they can never be dissolved." New: "Terms that name one single keeper become, the day that keeper stops relaying, an agreement none of whose acts can be shown, for good; where anything was owed under them, fillings' obligations among it, it can no longer be shown met, and they can never be dissolved; where nothing was owed, they are left by new Terms every known party assents to (rule 5.4.4)."

Result sha256 `7bc85105cc9499f7d4363bcf997710e5e58c7a2e9655f2f152168ade7b5c96de`, 1,902 lines.

## 30 December, where Terms name a record, the record governs and the keepers condition nothing (the ledger: "DubLaw's answers to the strangers' reads: the closing pointer against a dead keeper", the Then lines of 07:40–07:44)

His words: "Keeper as a shelf serves little purpose, no?"; "There is no obligation of a keeper, it is something that can be used. So the first makes more sense. / I a, just questioning the role of the keeper this morning". The question followed C1 as its trickle: the lead asked whether, where Terms name a record, an anchored act should count from any copy whose act id the record commits to, the keepers being where it is looked for rather than a condition; and put two shapes, Terms may name both with the record governing counting, or keepers and a record never together; he took the first. Agreements, under his two warnings. The wording is the lead's; the scope is carried by the definition of "at the keepers" in §2 so that every "not at the keepers" sentence inherits it.

1. **Agreements, §2, the definition of at the keepers.** Appended: "; the condition is read only under Terms that name keepers and no record, since where Terms name a record the record governs and the keepers condition nothing (rule 5.9.5)".
2. **Agreements, 5.9.2, first sentence.** "Where Terms name keepers, an act within the agreement" becomes "Where Terms name keepers and no record, an act within the agreement". Added after the unchecked sentence: "Where Terms name a record, the keepers they name condition nothing: an act counts as rule 5.9.5 says, and the keepers are where the agreement's acts are lodged and looked for, as any relay is (the frame, §7)."
3. **Agreements, 5.9.5.** Old: "Where Terms name both keepers and a record, an act counts where both rules hold: at the keepers as rule 5.9.2 says, and anchored as this rule says." New: "Where Terms name both keepers and a record, the record governs: an anchored act counts from any copy whose act id the record commits to, the bytes being the proof (the frame, §3, Act id), and the keepers condition nothing (rule 5.9.2)."
4. **Agreements, 5.9.3.** "Every answer under Terms that name keepers names how many keepers it rests on" becomes "Every answer under Terms that name keepers and no record names how many keepers it rests on".
5. **Agreements, the stated cost under 5.9.1.** "an agreement whose keepers can no longer be reached is one whose answers are unchecked for good" becomes "an agreement that names keepers and no record, whose keepers can no longer be reached, is one whose answers are unchecked for good".
6. **Agreements, the stated cost under 5.9.3.** "Terms that name one single keeper become" becomes "Terms that name one single keeper and no record become".
7. **Agreements, 5.4.4.** "and its other acts at its keepers (rule 5.9.2)" (this morning's C1 wording) becomes "and its other acts as rules 5.9.2 and 5.9.5 say".
8. **Agreements, 5.4.3.** "where the Terms name keepers, how many and which (rule 5.9.3)" becomes "where the Terms name keepers and no record, how many and which (rule 5.9.3)".
9. **Agreements, §5, task 24's row, the socket cell.** Appended: "; asked only under Terms that name keepers and no record (rule 5.9.2)".

Result sha256 `b73d29ca3fc27ba3b5fe6deaaf7bb47ebf595f11dfb649cdb28efa5260202dfd`, 1,902 lines.

## 30 December, an invoice or a receipt that reaches no Text act is not valid, not "not a Money act" (the ledger: "Money's encoding: the twenty findings, one at a time", 09:53–10:46)

His words: "I am going to need a lil bit more context pls"; then "So not valid it is". Item 1 of the codemeister's report (`docs/mir/next/report-money-encoding.md`, part 5), laid out in `docs/lead/notes/2026-12-30-money-findings-for-the-morning.md`. The format checks shape, the rules check conditions, as Identity's routes, Envelopes' encryption key and Agreements' Statements already do; Money's §7 row "not valid | an act whose route reaches no Text act | the frame, §4" already said it. The wording is the lead's.

1. **Money, §3, the invoice's table, `text`.** Old: "where `serves` is absent; allowed beside it | a hash: the Text act this invoice links to (the frame, §4)". New: "no | a hash: the Text act this invoice links to (the frame, §4); an invoice reaches a Text act by `serves` or by `text` (§3, The route to a text)".
2. **Money, §3, under the invoice's table.** Old: "An invoice that carries neither `serves` nor `text` reaches no Text act (the frame, §4)." New: "An invoice that carries neither `serves` nor `text` reaches no Text act and is not valid (the frame, §4)."
3. **Money, §3, the receipt's table, `text`.** Old: "where `answers` is absent; allowed beside it | a hash: the Text act this receipt links to (the frame, §4)". New: "no | a hash: the Text act this receipt links to (the frame, §4); a receipt reaches a Text act by `answers` or by `text` (§3, The route to a text)".
4. **Money, §3, under the receipt's table.** Added after "No other field is written.": "A receipt that carries neither `answers` nor `text` reaches no Text act and is not valid (the frame, §4)."

For the code and the vectors (the codemeister's, after the answers): the two cases leave `Payload::decode` and become a rule's check; two vectors change their expected answer from "not a Money act" to "within the format". The proposal's two cells (part B, the invoice's field 4 and the receipt's field 12) read as the text now reads when the encoding enters.

Result sha256 `f01a99a285cd18b6ea3b46b491a99a76213ca014ee24b2af0c8b71e7ad3840c3`, 1,902 lines.

## 30 December, a declaration of Money whose value is outside its form is read as none (the ledger: "Money's encoding: the twenty findings, one at a time", the Then lines of 10:54–10:57)

His words: "I lean money’s own sentence, what is the argument to go the other way?"; the lead gave it (reach: every specification's declaration kinds meet the same fault; against it, that Identity's rule 14 is built on Identity not reading values, so a sentence there would be a rule its verifier cannot check); then "Let’s use money’s own sentence pls". Item 2 of the codemeister's report. The wording is the lead's.

1. **Money, §3, Three declarations.** Added after "A declaration carries no `for` (Identity, §3).": "A declaration of this part whose value is outside its form is read as none: from that chain act on, the payee has no vault, no routing declaration or no custody declaration, as the kind says, until a later chain act declares one; the chain act that carries it is Identity's to judge, and this part faults nothing in it. *Client conformance:* a client displays such a declaration to the owner."

For the code: `read_declaration` already answers "outside the form"; its reading as none is the rules' session's. No vector changes. A note for Development, the lead's, not today's: whether a specification that defines declaration kinds states what it does with a value outside their form.

Result sha256 `fc306eb246e19d24fdbb021ffaca1dbed03bcc1bc3870017814d1ff2590e837b`, 1,902 lines.

## 30 December, a chain act that carries one pair of specification and kind twice is not an Identity act (the ledger: "Money's encoding: the twenty findings, one at a time", the Then lines of 11:01–11:02)

His words: "I did not consider it finished, I considered it fragile. Hence my not mess with it. Fragile because everything stands on it. If the same shape is refused elsewhere"; then "Yes pls". Item 3 of the codemeister's report: two vaults in one chain act, which Identity's `declarations` list allowed and Agreements' sets and Development's lists refuse. Identity's format refuses it, as the lead leaned; the lenient tie-break in rule 14 and a Money-only answer were put beside it. The wording is the lead's.

1. **Identity, §3, The forms, the `declaration` line.** Added: "Within one chain act, each pair of specification and kind appears once; a chain act whose list carries a pair twice is outside the format, not an Identity act."
2. **Identity, §7, the answers table.** Added the row: "not an Identity act | a chain act whose declarations carry one pair of specification and kind twice | §3, The forms".

For the code and the vectors: Identity's, in Identity's own session after the merge (the chain verifier's reading of `declarations`), with its other lags; Money's code, nothing. The table has its first "not an Identity act" row; the frame's Closed formats gave the word already.

Result sha256 `ebb0e531ece634b8b75d3dd664e09219314a712c4eae55b936c1b1a8b105f0a8`, 1,903 lines.

## 30 December, a payee pointer's broken version is invalid, as the other two numbered lines say (the ledger: "Money's encoding: the twenty findings, one at a time", the Then line of 11:05)

His words: "Agreed, layers should, where possible, be “governed” in similar ways." Item 4 of the codemeister's report. Identity's routes (§3, type 3) and Envelopes' encryption key (§3, type 4) say it in one sentence each; Money now says the same of the payee pointer, its `previous` being field 2 rather than field 1. The wording is the lead's.

1. **Money, §3, under the payee pointer's table.** Old: "No other field is written. Which payee pointer counts is rule 1." New: "No other field is written. Version 0, version 1 with `previous` written, or a later version without it, is invalid. Which payee pointer counts is rule 1."
2. **Money, §7, the answers table.** Added after rule 7's invalid row: "invalid | a payee pointer whose version departs from its format's rule | §3, Payee pointer", Envelopes' row for its encryption key being the model.

For the code and the vectors: the three cases leave `Payload::decode` (the format admits them) and become a rule's check answering invalid; the three vectors "version 0", "version 1 with previous" and "version 2 without previous" change their expected answer from "not a Money act" to "within the format". The proposal's part B (the payee pointer's fields 1 and 2) reads as the text now reads when the encoding enters.

Result sha256 `9a8be92a806be0c6a1aec5b75265fc5aec2604451654669e5209ed5fede4afd0`, 1,904 lines.

## 30 December, a private payee pointer is invalid, as Envelopes says of its encryption key (the ledger: "Money's encoding: the twenty findings, one at a time", the Then line of 11:06)

His word: "Agreed". Item 5 of the codemeister's report. Envelopes' rule 4 is the model ("An encryption key (type 4) is a public act, and a private one is invalid"); the fault is in the act's own bytes, the content key missing from the outside. The wording is the lead's.

1. **Money, §3, Payee pointer, the opening line.** Old: "Signed with the signing key; adds to the signer's sequence. A public act." New: "Signed with the signing key; adds to the signer's sequence. A public act, and a private one is invalid (the frame, §3, Public and private)."
2. **Money, §7, the answers table.** Added the row: "invalid | a private payee pointer | §3, Payee pointer".

For the code and the vectors: one check read from the outside (field 5, the content key, present), in the rules' session; one vector.

Result sha256 `947c0f0e42bd865006d05c87ca2fe491c8a50b881288e4d841cb55743f9028be`, 1,905 lines.

## 30 December, a payee pointer is signed by its payee, as an invoice is (the ledger: "Money's encoding: the twenty findings, one at a time", the Then line of 11:08)

His words: "Agreed with your lean". Item 6 of the codemeister's report: a stranger's payee pointer naming the victim in `payee` passed rule 5(b)'s words and forked the victim's line at its start. Rule 7's sentence for the invoice is the model. The wording is the lead's.

1. **Money, rule 1.** Added at its head, before "A payee's pointers form one numbered line": "A payee pointer is signed by its payee: a verifier MUST check that `payee` is its signer, or, where the pointer carries `for`, the root `for` names (rule 4); a payee pointer whose signer is neither is invalid, and is no act of the payee's line."
2. **Money, §7, the answers table.** Old: "invalid | an invoice whose signer is neither the payee nor acting for a payee agreement | rule 7". New: "invalid | a payee pointer or an invoice whose signer is neither the payee nor acting for a payee agreement | rules 1 and 7".

For the code and the vectors: one check in the rules' session (the signer against `payee`, or against the root `for` names); one vector.

Result sha256 `d6a7198d8cf05c3f1a4984001a381cdd0e0fe568aa62cf379aba8b700cbc2661`, 1,905 lines.

## 30 December, an act made for an agreement whose `payee` is not that agreement's root is invalid (the ledger: "Money's encoding: the twenty findings, one at a time", the Then line of 11:10)

His word: "Agreed". Item 7 of the codemeister's report: `for` naming agreement A and `payee` naming the signer or agreement B, which rule 7's letter let pass where `payee` was the signer. The contradiction is in the act's own bytes. The wording is the lead's.

1. **Money, rule 4.** Old: "a payee pointer or an invoice so made names in `payee` that agreement's root." New: "a payee pointer or an invoice so made names in `payee` that agreement's root, and one that carries `for` and whose `payee` is not the root `for` names is invalid."
2. **Money, §7, the answers table.** Added the row: "invalid | a payee pointer or an invoice that carries `for` and whose `payee` is not the root `for` names | rule 4".

For the code and the vectors: one check in the rules' session (`for` present, `payee` equal to it); vectors for the pointer and the invoice.

Result sha256 `d41547fa5d12b9c2bd8da177eb36fb7fd10e9dd63cfccb10a30cb67cfe8859c2`, 1,906 lines.

## 30 December, a receipt whose `paid` names a held act that cannot be what it says is not valid (the ledger: "Money's encoding: the twenty findings, one at a time", the Then line of 11:12)

His word: "Agreed." Item 8 of the codemeister's report: a position past the end of the list, a held chain act with no vault, a held act of none of the three kinds. Rules 13 and 14 are the model; not valid, since the named act must be held to tell. The wording is the lead's.

1. **Money, rule 5.** Added after "Where `paid` names an act the verifier does not hold, the receipt is unchecked.": "A receipt whose `paid` names a held act that is not of the kind its case says, a chain act that carries no vault declaration, or a position its list does not have, is not valid."
2. **Money, §7, the answers table.** The row of rules 13 and 14 now reads: "not valid | a receipt or an invoice end naming as an invoice a held act that is none; a receipt whose `paid` names a held act not of its case's kind, a chain act with no vault, or a position its list does not have | rules 5, 13 and 14".

For the code and the vectors: the rules' session; vectors of acts (the checker holding the named act), not of formats.

Result sha256 `bd3d49c7f00e1fe1fb94a7e20968ae92373544cdccf50b511c933a94e5e2bb07`, 1,906 lines.

## 30 December, a refund receipt names the receipt refunded in `paid` (the ledger: "Money's encoding: the twenty findings, one at a time", the Then line of 11:16)

His words: "No need for more bytes if less can do. Agreed with your lean". Item 13 of the codemeister's report: a refund route is an entry of no pointer and no vault, so the MAY was a must in the bytes, and nothing answered a refund to a receipt with no route that counts. The fourth shape of `paid` carrying the route itself was put beside it and not taken. The wording is the lead's; "the third case of `paid` (§3)" cites the encoding's case as it will stand once the encoding enters.

1. **Money, rule 16.** Old: "Such a receipt MAY name the receipt refunded in `paid`, and MAY answer an invoice whose `serves` names the act of Agreements that makes the refund due." New: "Such a receipt names the receipt refunded in `paid`, the third case of `paid` (§3): where the receipt named is held and carries no refund route that counts, the refund receipt is not valid; where it is not held, unchecked (rule 5). It MAY answer an invoice whose `serves` names the act of Agreements that makes the refund due."
2. **Money, §7, the answers table.** Added the row: "not valid | a refund receipt whose `paid` names a held receipt that carries no refund route that counts | rule 16".

For the code and the vectors: the format already has the case; the check is the rules' session's; one vector of acts.

Result sha256 `92403f4090dbd2cc403d86714ca07beaa70fd331ab4835c686c0331f0a9b618d`, 1,907 lines.

## 30 December, an entry twice in `rails` or in a vault is not a Money act (the ledger: "Money's encoding: the twenty findings, one at a time", the Then line of 11:18)

His words: "Agreed with refusal. Shape it right or it won’t work". Item 9 of the codemeister's report. Development's refusal of a list with an entry twice is the model. The wording is the lead's.

1. **Money, §3, The forms, the `rail` line.** Added: "A list of `rails`, or of a vault's entries, with an entry twice is outside the format: not a Money act."

For the code and the vectors: a check in the formats module (`Payload::decode` for `rails`; `read_declaration` for the vault's entries); two vectors.

Result sha256 `c7237c9551278238eb00d0663719db3cf317ef77cd0bc8ecc2c2845e4f00e6d7`, 1,907 lines.

## 30 December, rule 5's three conditions all answer not valid (the ledger: "Money's encoding: the twenty findings, one at a time", the Then line of 11:23)

His word: "Agreed". Item 12 of the codemeister's report: condition (a) is read from the pointer act and the Module's answer, not from the receipt's own bytes, so the frame's invalid (§5, "never invalid where an act the verifier does not hold could change the answer") did not fit it, and a receipt whose `rail` names no rail Module was invalid by rule 5 and not valid by rule 9. The wording is the lead's.

1. **Money, rule 5.** Old: "A verifier MUST answer invalid of a receipt that fails (a), and not valid of one that fails (b) or (c); either counts for nothing." New: "A verifier MUST answer not valid of a receipt that fails any of the three, since each is read from acts beyond the receipt's own bytes (the frame, §5); it counts for nothing."
2. **Money, §7, the answers table.** The row "invalid | a receipt whose `rail` is not the rail Module of the entry its `paid` names, or whose entry is not the one the Module's answer states | rule 5" is removed, and its words open the not valid row of rule 5: "not valid | a receipt whose `rail` is not the rail Module of the entry its `paid` names, or whose entry is not the one the Module's answer states; a receipt to an entry that is not the payee's own, or did not count as the chain stood for that payment, or is not the one rule 3 gives | rule 5".

Money's invalid now stands for what the act's own bytes show: the broken version, the private pointer, the wrong signer, the two payees (items 4 to 7), and canonical text as the frame has it. No bytes change; the rules' session answers not valid where the older code answered invalid.

Result sha256 `9b7030dec94260060cfcd632710e37423a69536693f2c6978197763bcc5e0efc`, 1,906 lines.

## 30 December, a receipt whose amount is not the proof's is not valid (the ledger: "Money's encoding: the twenty findings, one at a time", the Then line of 11:43)

His words: "Agreed. Not valid. This is key. There is an act there is proof, matching them is key". Item 11 of the codemeister's report: rule 9 corrected a wrong amount silently by the Module's answer where §7 already said not valid. The wording is the lead's.

1. **Money, rule 9.** Old: "The Module's answer states the amount moved and the entry reached, and the receipt's `amount` is that amount, the Module's answer deciding where they differ (rule 11); a Module whose proof shows no amount or no entry is no rail Module." New: "The Module's answer states the amount moved and the entry reached; a receipt whose `amount` is not the amount the Module's answer states, in value or in unit, is not valid, since a receipt is a record of what the proof shows; a Module whose proof shows no amount or no entry is no rail Module."
2. **Money, rule 11.** Old: "on the amount, the Module's answer decides." New: "on the amount, the receipt whose `amount` is the Module's stands, and one that states another is not valid (rule 9)."
3. **Money, §7, the answers table.** Old: "not valid | a receipt that states what the proof, or the payer's receipt, denies | rule 11". New: "not valid | a receipt that states what the proof, or the payer's receipt, denies, an amount the Module's answer does not state among it | rules 9 and 11".

For the code: the rules' session; no bytes. Rule 15 reads the amount from receipts valid under rule 9, so an invoice is settled only by receipts whose amounts the proofs state.

Result sha256 `6fd5b24c9dfcf7f4dedf2c8e72c81eab374cb5b920f18b84a9cf0d6786fad6bc`, 1,906 lines.

## 30 December, who may act for an agreement under a power is the power's cMIP's, not a known party's privilege (the ledger: "DubLaw's answers to the strangers' reads …", the Then line of 11:45)

His word: "Yes pls". DubLaw's finding C8 (`docs/lead/notes/2026-12-29-dubsar-reads-of-the-rewrite.md`): 5.5.1(b) barred an act carrying `for` whose signer was no known party, against §2's delegate, task 20, 5.5.2 and 5.12.2 and the record of 1 and 2 December; a slip of the rewrite, protecting nothing (a stranger with no power already fails the power check) and making every delegate a known party with a veto on the ending. Agreements, under his two warnings. The wording is the lead's.

1. **Agreements, 5.5.1(b).** Old: "counts in the agreement's name where that agreement's Terms carry the signer's own assent, counted in the signer's name as a known party of them (rule 5.3.2), those Terms are complete and not dissolved (rule 5.4), and a power of those Terms, of the act's sort, answers valid (rule 5.12.2):". New: "counts in the agreement's name where that agreement's Terms are complete and not dissolved (rule 5.4), and a power of those Terms, of the act's sort, answers valid (rule 5.12.2), who may act under a power being that power's cMIP's answer (task 20):".
2. **Agreements, 5.5.1(b).** The sentence "Where the signer is no known party of the agreement, the act is not valid." is removed.
3. **Agreements, §7, the answers table.** Old: "an act carrying `for` whose signer is no known party of the agreement, for which the agreement's Terms give no power of its sort, or whose power's cMIP answers not valid". New: "an act carrying `for` for which the agreement's Terms give no power of its sort, or whose power's cMIP answers not valid".

Unchanged: where the Terms give no power of the sort, an agreement signs an act of this part by every one of its signers (5.12.2), who are the parties its Terms name as signers.

Result sha256 `5c10d9f615ab7778195eed8cc930392c5fb9e5477396931e6c42e45c836d6d67`, 1,906 lines.

## 30 December, a receipt to a vault entry is in the entry's unit (the ledger: "Money's encoding: the twenty findings, one at a time", the Then line of 11:52)

His words: "Yes. Sorry, forgot I’d skipped that". Item 10 of the codemeister's report: rule 5(a) compared the Module and the entry, never the unit. The wording is the lead's.

1. **Money, rule 5, condition (a).** Old: "(a) its `rail` is the rail Module of the entry its `paid` names, and the entry the rail Module's answer states as paid (rule 9) is that entry;". New: "(a) its `rail` is the rail Module of the entry its `paid` names, the entry the rail Module's answer states as paid (rule 9) is that entry, and, where `paid` names a vault entry, the receipt's unit is the entry's;".
2. **Money, §7, the not valid row of rule 5.** "or whose entry is not the one the Module's answer states" gains ", or whose unit is not the vault entry's".

For the code: the rules' session; one vector of acts.

Result sha256 `3bff853fcc63b100f73108b3da577a56d4263e753b8cf9ea9f30ae328f367a7a`, 1,906 lines.

## 30 December, an agreement can be the payer (the ledger: "Money's encoding: the twenty findings, one at a time", the Then line of 12:00)

His words, whole: "Agreement as a party means “agreement as an identity not governed by the identity layer directly”. I see it this way: the agreement has a hash, in the case of a collective, the public facing hash becomes the identity hash of collective (there might be other agreements with other hashes used by the collective to govern itself, they do not matter here.) The payment route is specified in that public identity hash. Who can sign for it depends on how the collective setup itself." Item 14 of the codemeister's report: rule 11 spoke of a payer that is an agreement, which `to` could not name. The wording is the lead's; no bytes change, a root being a hash as an identity is.

1. **Money, §3, the invoice's table, `to`.** Old: "a hash: the payer it is addressed to, an identity". New: "a hash: the payer it is addressed to, an identity, or an agreement by its root (rule 4)".
2. **Money, §2, Payer.** Old: "the identity the invoice it answers names in `to`." New: "the identity, or the agreement by its root, that the invoice it answers names in `to`."
3. **Money, rule 11.** Old: "it is the payer's where its signer is the identity that invoice names in `to`." New: "it is the payer's where its signer is the identity that invoice names in `to`, or, where `to` names an agreement, where it is made for that agreement (rule 4), Agreements deciding whether it counts in its name."
4. **Money, rule 12.** Old: "which receipt is the payer's is told by its signer (rule 11)." New: "which receipt is the payer's is told by its signer, or by its `for` where the payer is an agreement (rule 11)."

Result sha256 `5a200ea77f967a257246f473aae2c4e99f728d7b5641f91663dc5c3a38283366`, 1,906 lines.

## 30 December, four wordings of Money and Development: the route to a text, `payer`, `rail module`, `needs` for a declaration socket (the ledger: "Money's encoding: the twenty findings, one at a time", the Then line of 12:03)

His words: "Agreed on all". Items 15 to 18 of the codemeister's report, put together. No bytes change: field numbers stay (the invoice's field 2, the receipt's field 0); names are the text's. The wording is the lead's.

1. **Money, §3, The route to a text (item 15).** Old: "An invoice reaches it through the act its `serves` names, by that act's own route (Agreements), and otherwise by `text`. A receipt reaches it through the invoice its `answers` names, and otherwise by `text`." New: "An invoice reaches it by `text` where it carries one, and otherwise through the act its `serves` names, by that act's own route (Agreements). A receipt reaches it by `text` where it carries one, and otherwise through the invoice its `answers` names."
2. **Money, the invoice's `to` becomes `payer` (item 16),** in ten places: the invoice's table; §2, Payer; §4's "name one in `payer`"; rule 8's sentence on the field; rule 11 (three); rule 12 (two); §8's "an invoice's `payer` takes none". The outside's `to` (the frame's field 6) is untouched.
3. **Money, the receipt's `rail` becomes `rail module` (item 17),** in the receipt's table, rule 5(a), rule 6 (two), rule 9 (two), task 6's paragraph, two §7 rows, §8's "no line translates a receipt's `rail module` or `proof`", and Development's two mentions ("as a receipt's `rail module` does", "a receipt's `rail module` (Money)"). The form `rail = [ module, address ]`, the refund route "a `rail`", the concept in §2, and M1's "`rail` or `entry`" keep the word.
4. **Development, §3, field 14's cell (item 18).** Added: "A cMIP whose socket is a declaration (Money, tasks 16 and 17) does not carry field 14: a declaration has no numbered fields, and what such a cMIP needs is in its parameters, in its own form".

For the code: the proposal's field names follow (`payer` for the invoice's field 2, `rail module` for the receipt's field 0) when the encoding enters; the Rust names and `money_check.py`'s labels in the codemeister's session. Items 19 and 20 enter with the encoding.

Result sha256 `0b908486c5ae14b8b5154e361a505cb502cd93387ea0a20d6b3eb18aa713999b`, 1,906 lines.

## 30 December, "a record outside MOR" said, and a Module may define act types (the ledger: "DubLaw's answers to the strangers' reads …", the Then line of 12:10)

His words: "K2 yes, the module is the link, gotta trust the module. / K3 agreed." DubPay's K2 and K3 from the clock Modules' session (`docs/lead/notes/2026-12-29-dubsar-reads-of-the-rewrite.md`). The wording is the lead's.

1. **The frame, §3, Anchoring (K2).** Old: "in a record outside MOR, which shows that the act existed by that point of the record". New: "in a record outside MOR, one the core neither defines nor reads, a chain, a log or a service read through its Module (§6), which shows that the act existed by that point of the record".
2. **Development, rule 16 (K3).** Old: "A cMIP MAY define act types of its own, listed in field 3 for discovery: an act of such a type names the cMIP at the inside's `spec` and the type at `type` (the frame, §3); … A verifier that has adopted the cMIP reads such an act by the cMIP's formats and rules … what else is checked of it is the cMIP's." New: "A cMIP or a Module MAY define act types of its own, listed in field 3 for discovery: an act of such a type names that specification at the inside's `spec` and the type at `type` (the frame, §3); … A verifier that has adopted the specification reads such an act by its formats and rules … what else is checked of it is that specification's." The Kinds table already let a Module carry field 3.

Result sha256 `672818a3f5d4e90bf2723ae7f142cadf60e188319c82835d1f8e17920c04e864`, 1,906 lines.

## 30 December, anchored, then not (the ledger: "DubLaw's answers to the strangers' reads …", the Then line of 12:18)

His words: "K4 can you walk me through it slower pls?"; after the walk, "Understood. Thanks. And agreed". DubPay's K4 from the clock Modules' session: 5.9.5 said what anchored late is, not what anchored-then-not is, a chain rewrite deeper than a clock Module's depth. Agreements, under his two warnings. The wording is the lead's.

1. **Agreements, 5.9.5.** Added after "Where the anchoring task gives no answer, or two that contradict each other, the question is unchecked.": "An act is anchored as the task answers from the record as the verifier now holds it: where that record no longer carries the act, the act is unanchored from then, and every answer that rested on its anchoring is read again; at what depth of its record a Module answers anchored is the Module's, and its stated cost."

Result sha256 `c8d255fd9848782c765c13bb2a15450d3828250774c212117e927869637d4fc2`, 1,906 lines.

## 30 December, five clauses from Dubsar's reads: B1, B2, C2, C4, C5 (the ledger: "DubLaw's answers to the strangers' reads …", the Then line of 12:23)

His words: "All agreed “human proofing is hard” ha". DubLaw's wave-1 session B (B1, B2) and its answers pass (C2, C4, C5), gathered in `docs/lead/notes/2026-12-29-dubsar-reads-of-the-rewrite.md`. Agreements, under his two warnings. None changes a rule; the wording is the lead's; C2's place in 5.9.4 rather than 5.2 is the lead's, 5.2 being Authors.

1. **Agreements, 5.4.2(c) (B1).** Old: "the agreement is not dissolved, as shown." New: "the agreement is not dissolved, as shown, or as anchored where the Terms name a record (rule 5.4.3)."
2. **Agreements, 5.3.2 (B2).** Old: "an assent that fills a spot makes its signer no known party, whatever the words say, and is read as rule 5.11 says; an identity that signed as a party is a known party, bound as the known parties are, whatever the words call it." New: "an assent that fills a spot does not, by itself, make its signer a known party, whatever the words say, and is read as rule 5.11 says; an identity that signed as a party is a known party, bound as the known parties are, whatever the words call it, and is counted once as such where it also fills a spot."
3. **Agreements, 5.9.4 (C2).** Added after "Where the verifier does not hold the cMIP's declaration, the question is unchecked.": "Terms whose socket carries parameters the cMIP named does not take are invalid, as that cMIP answers from the Terms' bytes and its own specification (the frame, §6); where the verifier does not implement it, unchecked." The §7 row of rules 5.9.4 and 5.9.6 gains "or whose socket carries parameters its cMIP does not take".
4. **Agreements, 5.4.2(a) (C4).** Old: "the verifier says which it left out, and why." New: "the verifier says which it left out, and why; an attempt none of whose acts remain is not put."
5. **Agreements, 5.4.2(e) (C5).** Old: "among the acts of (a)". New: "among the acts of one attempt of (a)".

Result sha256 `593759157da139df89ba387a69b23c292ac619c354861f07d0d02ec961912362`, 1,906 lines.

## 30 December, Money's encoding enters the text (the ledger: "Money's encoding: the twenty findings, one at a time"; his word of 29 December, 18:43, on the numbering, and the twenty answers of this morning)

The codemeister's proposal (`docs/mir/next/money-encoding.md`, parts A to E, pull request 797, merged as 803) enters `docs/mir/next/MIR.md` as the twenty answers left it. The numbering as he took it ("Fine with the gaps"): types 0, 2, 6 and 7; the receipt's fields 0, 1, 4 and 10 to 13; kinds 0, 2 and 3. The lead's merging of the proposal with the morning's decisions, listed:

1. **Money, §3, Money's conventions.** The four bullets of part A replace the text's: Four types with the numbers; Three declarations with the kinds table and the CDDL of `entries`, `routing` and `custody`, keeping item 2's sentence (read as none) and its client-conformance line; a new bullet, Outside a declaration's form, from part C, with item 9's "a list with an entry twice" added for the vault and the last sentence rewritten to the text's own answer ("Each is read as none, under its kind, and never faults the chain act that carries it") in place of the proposal's remark about the code; the vault entry's form `vault-entry = [ unit: hash, module: hash, source: bstr ]`; `paid` in its three cases with the CDDL; the `rail` bullet keeps item 9's sentence; No tag, The chain this part reads and The route to a text unchanged.
2. **Money, §3, the four types.** Headed "Type 0, Payee pointer", "Type 2, Receipt", "Type 6, Invoice", "Type 7, Invoice end", in that order, each with the proposal's numbered table and its "outside the format" sentence, merged with the morning: the payee pointer's opening line (item 5), its version sentence (item 4) and its format sentence without the version cases and with item 9's entry twice; the receipt's field 0 named `rail module` (item 17), field 12 `text` "no" with the route named (item 1), and its format sentence without "neither field 11 nor field 12"; the invoice's field 2 named `payer` and naming an identity or an agreement's root (items 14 and 16), field 4 `text` "no" (item 1), the sentence "reaches no Text act and is not valid", and its format sentence without "neither field 3 nor field 4"; the proposal's italic note on item 1 dropped, the item being answered.
3. **Money, §6.** The two bullets of part D replaced by the one line Development's §6 has for its late fields: "**The numbers of the types, of their fields and of the declarations' kinds, and the forms of the vault entry and of `paid`**: as §3 gives them." The lead's choice between the two forms part D offered, the one that keeps the parts alike.
4. **Money, §7.** The two rows that cited "§3, Payee pointer" cite "type 0", as Envelopes' rows cite "type 4".
5. **The frame, §8 (part E).** "The field of `text` in each layer's formats is that layer's part's; Money's is the encoding's." ends at "that layer's part's."

Nothing of Money's rules changes by this entry; items 19 and 20 of the report are closed by it.

Result sha256 `f2360d9632eebc0d248657861a5296f1a95ee023f18f2a11169678932efec74d`, 1,946 lines.

## 2 January 2027, lines are kept apart by `for`; an act that carries `for` is the agreement's, never its signer's own (the ledger: "The pow wow on the list", 11:26–11:46)

His words: "To refresh my memory, why the change two days ago"; "Walk me through your lean in more details please"; "Is it truly a problem that any layer has to read identity, the ground is stands on?"; then "Your lean is probably the best aproach. To be honest I get a bit lost in the technicality, I do see the problem and the desired outcome…". Items A1 (the codemeister's C-1: a stranger's pointer naming its victim in `payee` and in `for`) and B9 (C-18, S-21: rules 11 and 14 read the signer alone) of `docs/lead/notes/2026-12-31-money-second-coffee.md`, taken together. The lead withdrew, at his question, the argument that Money should not read Identity (every layer does); what remains is that the `for` sentence rests on two facts in the act itself and says once what B9 needs. The wording is the lead's.

1. **Money, §3, The chain this part reads.** Added after "A payee pointer made for an agreement carries in `for` the root its `payee` names (rule 4).": "An act of this part that carries `for` is read as the agreement's and never as its signer's own (the frame, §4): a rule of this part that asks who signed is met by the signer only where the act carries no `for`, and by `for` where it names the agreement the rule means."
2. **Money, rule 1.** Added after "and is no act of the payee's line.": "A payee's line is the pointers it signed that carry no `for`; a pointer that carries `for` is of the agreement's line alone (rule 4), whatever its `payee`, and is no act of any identity's line."

Rules 11 and 14 inherit the principle; no byte changes. For the code: the rules' reading of a line (`money/rules.rs`, its test for the case, which held it open) and the next Money session.

Result sha256 `d9a88a83bf4600c982786552f69e5e1e274fac8bde4dc75184389bd51e22cb6a`, 1,946 lines.

## 2 January 2027, the line is read from pointers that count (the ledger: "The pow wow on the list", the Then line of 11:52)

His word: "Agreed". Item A2 (the codemeister's C-2). The wording is the lead's.

1. **Money, rule 1.** Added before "The pointer that counts": "The line is read from pointers that count: an invalid or not valid pointer is no act of it, and where a pointer is unchecked the line is unchecked from it (the frame, §5)."

Result sha256 `5da49ddf1a53610cd2d568ed69c557c3939a035cb2fe84718ae770efeecacdf5`, 1,946 lines.

## 2 January 2027, an invoice that is invalid or not valid is settled by nothing and closed by nothing (the ledger: "The pow wow on the list", the Then line of 11:56)

His word: "Agreed". Item A3 (the codemeister's C-3). The wording is the lead's.

1. **Money, rule 15, first sentence.** "A verifier MUST answer settled of an invoice, as shown, where …" becomes "A verifier MUST answer settled of an invoice that counts, as shown, where …", and the sentence ends "; an invoice that is invalid or not valid is settled by nothing and closed by nothing." Rule 14's "closes nothing" follows.

Result sha256 `db3491e22ec29aa2eb9a3be4dfdd23a0b0741be89f803d1ecb3ff41b4edefbf7`, 1,946 lines.

## 2 January 2027, a pointer whose `previous` or version does not fit the line is not valid (the ledger: "The pow wow on the list", the Then line of 11:59)

His words: "Agreed. MOR is law where the bytes… is becoming truer and truer". Item A4 (the codemeister's C-4; the stranger's S-4 on `previous`). The wording is the lead's.

1. **Money, rule 1.** Added after the line-reading sentence: "A pointer whose `previous` names a held act that is no payee pointer, or another payee's, or whose version is not the one before plus one, is not valid and is no act of the line; where that act is not held, the line is unchecked from it."
2. **Money, §7.** Added the row: "not valid | a payee pointer whose `previous` names a held act that is no payee pointer, or another payee's, or whose version is not the one before plus one | rule 1".

The three own-bytes cases stay invalid (type 0). For the code: the rules' line-reading, the next Money session; vectors of acts.

Result sha256 `a1e845b073f3eaaec2a6bda6e5a0bd19a3843c5ddf14d5ef2d490b37da2d1714`, 1,947 lines.

## 2 January 2027, three on the pointer's line: A5, A6, A7 (the ledger: "The pow wow on the list", the Then line of 12:01)

His words: "All three". Items A5 (the codemeister's C-5), A6 (the stranger's S-6) and A7 (C-6). A7 is Agreements', under his two warnings. The wording is the lead's.

1. **Money, rule 1 (A5).** "a payee pointer whose signer is neither is invalid" becomes "a payee pointer whose signer is neither its payee nor acting for a payee agreement is invalid", rule 7's words.
2. **Money, rule 1 (A6).** Added after "The pointer that counts is the latest act of that line while it is unbroken and unforked; its `rails` are the flow.": "Where the line forks, the last act before the fork is the pointer that counts until the fork is resolved (the frame, §3, Numbered lines)."
3. **Agreements, 5.7.2 (A7).** "two such acts that count in the agreement's name (rule 5.5.1) and name the same `previous` are a fork of that line" becomes "… and name the same `previous`, or are two first acts of a numbered line (the frame, §3), are a fork of that line".

Result sha256 `6e9c29ce1fe293906995bdb7ddd189788d0ef26a22e58dba8c3ac9f00f345ea9`, 1,947 lines.

## 2 January 2027, after a resolve: pointer to pointer, the resolve as proof (the ledger: "The pow wow on the list", the Then lines of 12:05–12:06)

His words: "The resolve mentions both?" (the lead: yes, 5.7.4, every tip in `resolves` and the one that continues in `continues`); then "So pointer to pointer and the resolve as proof". Item A8 (the stranger's S-10). The wording is the lead's.

1. **Money, rule 4.** Added after "with no resolve no pointer counts from the fork (rule 1).": "The line stays a line of pointers: the next pointer names in `previous` the last pointer of the continued branch, never the resolve, which is the proof of which branch continued. A payment made to a tip while the fork stood went to a pointer that did not count at the time, and its receipt is read as one to a pointer the owner disowned (rule 5): two facts stated, shown, the agreement's to settle."
2. **Money, rule 5.** "against a later payee pointer, or a rotation that changed the vault or left the pointer out" becomes "against a later payee pointer, a rotation that changed the vault or left the pointer out, or a resolve of the line (rule 4)".

Result sha256 `8f20fcbe2bfa25e84f550634f4ea8682dfdaeca6ba5211fb581953ad1df26724`, 1,947 lines.

## 2 January 2027, anchored pointers are a fork for Money until a resolve; two anchored acts the record orders are no fork (the ledger: "The pow wow on the list", the Then lines of 12:10–12:11)

His words: "I think two anchored acts can still create a fork, it depends on scenario. Or am I wrong?" (the lead: right; the record removes a fork only where it orders the two, and two at one point the Module cannot order stay a fork, as task 11's row and 5.4.5 provide); then "Agreed". Item A9 (the stranger's S-11). Agreements, under his two warnings. The wording is the lead's.

1. **Money, rule 4.** Added after A8's sentence: "An anchoring orders nothing for this part (rule 5): two pointers that name one `previous` are a fork here though both are anchored, until a resolve, which may rest on the record the Terms name where that record orders them (Agreements, 5.9.5)."
2. **Agreements, 5.7.2.** "two anchored acts are no fork (rule 5.9.5)" becomes "two anchored acts the record orders are no fork (rule 5.9.5)".

Result sha256 `84c452a2915872b3341a5fa3ea8aaa6f658120ab3b606577f5bcd9254bd49c6d`, 1,947 lines.

## 2 January 2027, the payee of a payment, and an invoice settled only by a payment to its payee (the ledger: "The pow wow on the list", the Then line of 12:15)

His word: "Agreed". Item B1 (the stranger's S-12; the conversion session's live case). With it A10's one word, the lead's, since it changes no rule ("takes Agreements' answer" read as "waits" to the stranger). The wording is the lead's.

1. **Money, §2, Payee.** Added: "Of an invoice, its `payee`; of a payment, the identity, or the agreement by its root, whose pointer or vault `paid` names."
2. **Money, rule 15.** "answers that invoice (rule 13), and moved" becomes "answers that invoice (rule 13), paid the invoice's payee (§2), and moved".
3. **Money, rule 4 (A10).** "This part shows such pointers and takes Agreements' answer." becomes "This part shows such pointers and leaves to Agreements' answer which counts."

Result sha256 `6efa67811a22485e3c8c224221974ea342e005907f33959e9e5752ce8968db11`, 1,947 lines.

## 2 January 2027, the flow is any entry of the counting pointer; an agreement's default (the ledger: "The pow wow on the list", the Then lines of 12:18–12:19)

His words: "How is the order set by the payee? To refresh my memory pls" (the lead: by the order of the `rails` list itself, changed by signing a new pointer); then "And agreed sorry". Items B2 (the stranger's S-8, the codemeister's C-17) and H2 (routing's second). The wording is the lead's.

1. **Money, rule 3.** "the answer is the flow, by default: the counting payee pointer's `rails`, in their order of preference." becomes "the answer is the flow, by default: any entry of the counting payee pointer's `rails`, their order being the payee's preference for the payer's client and no condition on the receipt."
2. **Money, rule 4.** "this part specifies no single way." becomes "this part specifies no single way; where the Terms name no way, the flow, as rule 3 gives it for an identity, from the agreement's counting pointer."

Result sha256 `93c4bc6dbe18c2294e7013ade59ce367d290bacdd4ecbc4333a93db68b856fdc`, 1,947 lines.

## 2 January 2027, what the rail Module's answer holds, and what the proof can order (the ledger: "The pow wow on the list", the Then lines of 12:21–12:23)

His words: "What does the module provide as “transfer of proof”? Or should I say what does the core asks of it?" (the lead: a judgement, not evidence; the proof is opaque bytes, the core hands the Module the proof, the entry resolved and the claimed amount, and reads four things from its answer); then "Agreed. The module needs to take care of the trust towards users its own way". Item B3 (the stranger's S-13, S-14, S-27; the codemeister's part 6), with P2 (the entry resolved to its bytes), J1 (task 17's input), R1 (the rail's fresh request) and H1 (the refund's bound) folded in. The wording is the lead's.

1. **Money, §5, task 6's paragraph, accepts.** "It accepts the invoice answered, if any; an amount; and the entry paid, as `paid` names it." becomes "It accepts the invoice answered, if any; the receipt's `amount`, the claim the Module answers to; and the entry paid, as `paid` names it, resolved to its bytes before the Module is asked (a rail's address, a vault entry's source, or, for a refund, the route the receipt refunded carries, rule 16); and, for a refund, whether anything bounds the route (rule 16) is task 16's."
2. **Money, §5, task 6's paragraph, produces.** Added after "read into the frame's answers by rule 9.": "The Module's answer states four things the core reads: whether the proof paid the entry it was handed, yes or no, the verifier comparing nothing else; the amount moved and its unit; one identifier of the payment on the rail, so that two receipts of one payment are told apart (rule 11); and the trusted party, where there is one (rule 10)."
3. **Money, §5, task 6's paragraph (R1).** "how a fresh receiving address is obtained from a vault entry's source" becomes "how a fresh receiving address, or the rail's fresh request, is obtained from a vault entry's source".
4. **Money, rule 9.** "The Module's answer states the amount moved and the entry reached;" becomes "The Module's answer states whether the proof paid the entry it was handed, the amount moved and its unit, one identifier of the payment on the rail, and the trusted party (task 6);".
5. **Money, rule 5.** "the rail's proof is what would show it: the rail Module's answer under task 6 (rule 9), and no anchoring (the frame, §3, Order)." becomes "the rail's proof shows it only where the rail's own record places the payment and the pointer, rotation or resolve can be placed on that same record, through the rail Module's answer under task 6 (rule 9), and no anchoring (the frame, §3, Order); otherwise the order is not shown."

His principle, stated: the Module takes care of the trust towards its users its own way; the core records its word and the trusted party.

Result sha256 `8475b1594471e14bcab0173314bc0ac5c847747c0c9a74736a248a23354ae7de`, 1,947 lines.

## 2 January 2027, Money orders no payment against an act of the chain; the rail's proof of sequence (the ledger: "The pow wow on the list", the Then lines of 12:28–12:43)

His words, in order. On B4's purpose: "The change was to avoid a buyer having a problem if the change of payee happened during he was paying, correct?" Then: "Zoom out pls. A fix of a fix of a fix… I have seen this shape before. What was the first fix?" (the lead, from the record: the theft rule of October, which had Money order payments in time against a lock change and so needed a clock; "as the chain stood for that payment" entered on 7 October, F181 item 5, and was extended to forks on 10 October; its roots were cut on 11 December, Money stopping at what it can compute, and on 30 December, the clock leaving the core, and the sentence stayed, re-propped on the rail's proof). Then: "Money has a clock we never thought about… the rails". Then: "It’s not anchoring as such, but, it gives within the same module a way to order receipts, payment have a timestamp on their rails. It becomes a question of forcing the module to deliver it. It won’t solve everything, but it’s cheap order in places where money is involved which is rather nice." Then his word: "Absolutely. This is no clock, this is proof of sequence for payments within a lane". Items B4, H3 and J2 of the list. The wording is the lead's; "proof of sequence" is his.

1. **Money, rule 5 (b).** "and counted by rules 1 and 2 as the chain stood for that payment;" becomes "and counted by rules 1 and 2 at a point of the chain the verifier holds;".
2. **Money, rule 5 (c) (H3).** "(c) the entry is the one rule 3 gives for that payment." becomes "(c) the entry is one rule 3 gave while the pointer or vault `paid` names counted, under the routing declaration then in effect."
3. **Money, rule 5, the order sentence.** "Where the acts held do not order the payment against a later payee pointer, a rotation that changed the vault or left the pointer out, or a resolve of the line (rule 4), (b) is not shown, the order named as the reason; the rail's proof shows it only where the rail's own record places the payment and the pointer, rotation or resolve can be placed on that same record, through the rail Module's answer under task 6 (rule 9), and no anchoring (the frame, §3, Order); otherwise the order is not shown." becomes "This part orders no payment against an act of the chain: a later payee pointer, a rotation or a resolve of the line (rule 4) carries no time, an anchoring orders nothing for this part (the frame, §3, Order), and the rail Module's answer places the payment on the rail's record alone (rule 9). A pointer that a later version replaced and no act disowned or left out meets (b). Where the order of the payment against a rotation, a disowning or a resolve would decide, it is shown only where that act can itself be placed on the same rail's record, and is otherwise not shown, the order named as the reason; the receipt then states two facts, as below."
4. **Money, rule 5, the two facts.** "…that a rotation left out or disowned (Identity, rule 17), the receipt states two facts, the payment the rail Module proves and the standing of the pointer or the entry as Identity gives it," becomes "…that a rotation left out or disowned (Identity, rule 17), or a tip a resolve set aside (rule 4), the receipt states two facts, the payment the rail Module proves, with its place on the rail's record where the rail gives one (rule 9), and the standing of the pointer or the entry as Identity, or rule 4, gives it,".
5. **Money, rule 4, the tip.** "A payment made to a tip while the fork stood went to a pointer that did not count at the time," becomes "A payment made to a tip that no resolve has continued, or that a resolve set aside, went to a pointer that does not count," (the same presumption of time, removed with the rest).
6. **Money, rule 9.** After "one identifier of the payment on the rail," added "the payment's place on the rail's record, in the rail's own terms, or that the rail gives none,"; and a new sentence: "Receipts whose proofs one rail Module places on one record are in the sequence of those places: a proof of sequence among payments on that rail, and of nothing else; this part gives no other order among receipts and none across rails, and what a cMIP or an agreement makes of the sequence is theirs."
7. **Money, §5, task 6.** "four things" becomes "five things", the fourth added: "the payment's place on the rail's record, in the rail's own terms, a height or a time, or that the rail gives none, and a Module MUST state the place where its rail gives one, since it is the proof of sequence among payments on that rail (rule 9)".
8. **Money, §5, task 17 (J2).** "and the rail's proof, where it orders the payment against the change, or nothing where it does not." becomes "and the payment's place on the rail's record, as the rail Module states it (rule 9), which a cMIP of this task MAY read as its ground, the acts of the chain ordering nothing for it (rule 5)."
9. **Money, §7, rule 5's row.** "or did not count as the chain stood for that payment, or is not the one rule 3 gives" becomes "or counted at no point of the chain the verifier holds, or is not one rule 3 gave while it counted".

"As the chain stood" no longer occurs in the text. Result sha256 `e9180bc65ff172fc5730290d687f652fa278567fc35bff0b98d850da1e8d41ea`, 1,947 lines.

## 2 January 2027, the replaced vault entry without a custody declaration is the two-facts case (the ledger: "The pow wow on the list", the Then line of 12:51)

His word: "Yes", to B5 as the lead put it (with J3 and J4 folded): one clause in rule 5's task 17 sentence, naming the replaced entry as the two-facts case, and of which receipts task 17 is asked. The wording is the lead's.

1. **Money, rule 5, the task 17 sentence.** "…is task 17's answer, through the custody declaration (§5); where the chain holds none, the socket asks nothing, and this part states both facts;" becomes "…is task 17's answer, through the custody declaration (§5), asked of a receipt to a vault entry that change replaced and of nothing else; where the chain holds none, the socket asks nothing, and the receipt is read as the two-facts case below, shown, the replaced entry standing as the disowned pointer does;".

Result sha256 `0a6626a30ba8266e2245973ef5db9e3ca5d152d298b42f368dc3b0b098622dfc`, 1,947 lines.

## 2 January 2027, a receipt neither side signed is a record (the ledger: "The pow wow on the list", the Then line of 14:05)

His word: "Yes. It’s really legalese…", to B6 as the lead put it, with I2 (DubPay) and B9's principle folded. The wording is the lead's.

1. **Money, rule 11.** Added at the end: "A receipt signed by neither the payee nor the payer is shown, a record anyone may publish: it settles no invoice (rule 15) and carries no refund route (rule 16); what it counts for under an agreement is Agreements'."
2. **Money, §7, the shown row of rule 11.** "the payee's contrary receipt beside the payer's" becomes "the payee's contrary receipt beside the payer's; a receipt signed by neither side, which settles no invoice and carries no refund route".

Result sha256 `a405cc67f5b38d777854073ca8db36fae8f3c0a38c9af06dd3dae8f2664069f8`, 1,947 lines.

## 2 January 2027, settled is unchecked where the receipt named is not held (the ledger: "The pow wow on the list", the Then line of 14:07)

His word: "Agreed", to B7 as the lead put it: the frame's word, not a definite no. The wording is the lead's.

1. **Money, rule 15.** "the receipt fails a condition and the invoice is not settled, that named as lacking." becomes "settled is unchecked, the receipt or its proof named as lacking (the frame, §5); not settled is answered only where the verifier holds the acts and a condition fails."
2. **Money, §7.** A row added: "unchecked | settled, where the invoice end names a receipt not held or one whose proof is unchecked | rule 15"; the settled row reads "of an invoice, as rule 15 says; not settled only where the acts are held and a condition fails".

Result sha256 `7c14f8c5c188a0000cc218293b061aabca590cded92d4abace9610099f76905e`, 1,948 lines.

## 2 January 2027, a check that fails decides; Money's checks in order (the ledger: "The pow wow on the list", the Then lines of 14:10–14:12)

His words: to the choice between the frame and Money alone, "Explain how it would look in the frame please"; then "Ok, agreed". Item B8 of the list, I9 confirming. The wording is the lead's.

1. **The frame, §5, Rules on every answer.** A bullet added after "An act a verifier does not hold decides nothing…": "A check that fails decides. Where one check of an act fails and another cannot be made, the answer is the failing check's word, not valid or invalid as its rule says, and the unchecked check is named beside it; an act is unchecked only where no check of it fails and one cannot be made. Each part runs its checks in the order it states, so that where two fail every verifier names the same reason first."
2. **Money, §4, head.** Added: "A verifier MUST run this part's checks in this order: the format (§2 and §3); the signer and `for` (rules 4, 7, 11 and 14); the route to a text (§3); the acts `paid`, `answers` and `closes` name (rules 5, 13 and 14); the rail Module and its answer (rules 6, 9 and 10); rule 5's three conditions; the sides (rules 11 and 12); the close (rules 14, 15 and 16). A check that fails decides, whatever a later check leaves unchecked (the frame, §5)."

Identity's rule 5, Text's rule 15 and Agreements' "one fault, one rule" stand as cases of the frame's bullet. Result sha256 `6047a767a752a52c4c03bd824617f6f3170ee1370de8d604a4492ddbe3416b6e`, 1,951 lines.

## 2 January 2027, five clauses of part B (the ledger: "The pow wow on the list", the Then line of 14:14)

His word: "All agreed", to B10, B11 (with H1), B12, B13 and B14 as the lead put them in one message. The wording is the lead's.

1. **B10, Money, rule 15.** "…settled or not settled is computed from this part's facts, and whether it counts in the agreement's name is shown, naming the agreement (rule 4)." becomes "…settled or not settled is computed from this part's facts, a receipt whose condition (b) is shown (rule 5) being taken as meeting (b) for this computation, and whether it counts in the agreement's name is shown, naming the agreement, beside the result (rule 4)."
2. **B11, Money, rule 16.** "conditions (a) and (b) are met by the route, and (c) does not apply, the routing answer of rule 3 not bounding it; whether anything bounds it is the payer's routing cMIP's (task 16)." becomes "condition (a) is checked with the route's Module as the refund receipt's `rail module` and the route's address as the entry the Module is handed; (b) is met by the route standing in the payer's receipt; and (c) does not apply, the routing answer of rule 3 not bounding it; whether anything bounds a refund is the payer's routing cMIP's (task 16) or, where the payer is an agreement, its Terms'."
3. **H1, Money, §5, task 16.** Accepts "…nothing a payer cannot see; and, for a refund, the route and the receipt refunded, to say whether anything bounds the route (rule 16)"; produces "one entry of the payee's pointer or vault, or, for a refund, whether anything bounds the route".
4. **B12, Money, rules 14 and 15, §7.** Rule 14: "an invoice end by anyone else closes nothing." becomes "an invoice end by anyone else is not valid, since the invoice it reads is another act, and closes nothing."; rule 15: "a verifier gives this rule's answer for each, beside the fork, and no invoice end wins." becomes "the invoice's answer is shown, the fork named, and a verifier gives this rule's answer for each end beside it; no invoice end wins."; §7, a row added: "not valid | an invoice end by anyone but the invoice's signer, or one acting for its agreement | rule 14".
5. **B13, Money, rules 2 and 5.** Rule 2: "A payment made through an agreement goes as that agreement's Terms and the cMIPs they name say (rule 4)." becomes "A payment made to an agreement goes as that agreement's Terms and the cMIPs they name say (rule 4); a payment to an identity whose invoice serves an agreement is routed by that identity's own declaration, task 16 reading the invoice and what it serves."; rule 5 (c) gains "and, where the payee is an agreement, (c) is shown as (b) is".
6. **B14, Money, rule 11.** Added after "where two receipts of the payer's name different purposes, the same;": "each receipt is read against the invoice it names, and where two receipts of one payment name different invoices, the purpose is not shown and neither refund route counts;".

Result sha256 `a002354cb65157f2705a371c2973cc738106d008af7c7bb8fb2fc459c843d89d`, 1,952 lines. Part B of the list is answered.

## 2 January 2027, Part C, the single clauses, and C10 (the ledger: "The pow wow on the list", the Then lines of 14:17–14:19)

His words: to the ten clauses put in one message, "If none change a rule, all agreed"; on C10, after "How can an act miss it signer?" (the lead: only by being bytes, not an act; a buggy client, a truncating relay, bytes built on purpose; the text must have one word for it), "Agreed. Not an act". None changes a rule. The wording is the lead's.

1. **C10, the frame, §3, after the outside table.** Added: "Bytes whose outside lacks a required field are outside the shape: not an act (§5). An act that carries no `signer` is read as one that begins an identity; where it is not one, it is outside the shape, not an act, said with no layer's name. An act that carries no `binding` where Identity requires one is invalid, whatever its layer: its own bytes show that no key can be found for its signature (Identity, rule 7)." And in Identity, rule 7's list: "where it carries no `binding`, the act is invalid (the frame, §3);" as its first case. The lead's unpacking named the table's three required fields wrongly (they are the inside commitment, the locked hash and the nonce, the signature being the act's third item); the word decided is the same.
2. **C1, Money, §3.** A bullet added after The route to a text: "**Fields that name an act.** A field of this part that names a held act of another kind than its cell says (`previous`, `serves`, `answers`, `closes`, `settled by`, `paid`, a `unit`) makes the act not valid; where the act named is not held, what rests on it is unchecked. The rules below say it of each field where more is checked." The rules' own sentences stay, rule 5's carrying more than the kind.
3. **C2, Money, §3, The route to a text.** Added: "A `text` that names a held act that is no Text act makes the act not valid, whatever `serves` or `answers` would reach; the route asks only that the act named be a Text act in Text's format, its own standing being Text's and Identity's answers, displayed beside; a Text act the route reaches that is not held is unchecked." §7: the not-valid row of the route and the unchecked row of §3 extended.
4. **C3, Money, rule 4.** "settled, closed or invalid in an agreement's name" becomes "settled or closed in an agreement's name".
5. **C4, Money, rule 5.** "A verifier MUST answer not valid of a receipt that fails any of the three, since each is read from acts beyond the receipt's own bytes (the frame, §5);" becomes "A verifier MUST answer not valid of a receipt that fails any of the three (the frame, §5);" (the reason to the companion).
6. **C5, Money, §7, above the table.** Added: "A declaration of this part is no act and is given no word of the list; one outside its form is read as none (§3)."
7. **C6, Money, the vault cell.** "several of one unit allowed on different rails" becomes "several of one unit allowed".
8. **C8, Money, rule 9 and its §7 row.** "A receipt whose `rail module` names no rail Module is not valid." becomes "A receipt whose `rail module` names a held specification that is no rail Module is not valid; one that names a held act that is no specification is answered as Development says (Development, §7)."
9. **C9, Money, §2, Rail Module.** "which of the payee, the purpose and the previous hop its proof binds (field 13)" becomes "what its proof binds (field 13)".
10. **C11, Money, §5, task 16.** "the amount and its unit, the rail, the invoice and what it serves" becomes "the amount and unit the payer intends, the rail, and, where there is one, the invoice and what it serves".
11. **C13 (DubPay's P4), Development, field 14's cell.** Added at its end: "; absent where the cMIP needs nothing".

Result sha256 `c7c0b229f419881b52f2a82325b1aed7d4c34ece583b4b82d9ede3258ba6d69f`, 1,955 lines. Part C of the list is answered (C7 and C12 earlier, as the lead's).

## 2 January 2027, five clauses of parts H, I, J and R (the ledger: "The pow wow on the list", the Then line of 14:25)

His word: "Trusting you with these ones.", to I4, I5, R2, H5 with I10, and J5 as the lead put them in one message, none changing a rule. The wording is the lead's.

1. **I4 and I5, Agreements, §5, task 18's row.** "Money's answers on the receipts Statements name in `settlement`, … read through the receipt (rule 5.10.1)" becomes "Money's answers on the receipts Statements made within these Terms name in `settlement`, … read through the receipt (rule 5.10.1); the record the Terms name, through task 11, and the point of it the verifier has read".
2. **R2, Money, rule 11.** Added after the payer's sentence: "A payee's receipt alone shows that money reached the payee's entry by the rail's proof, and not who paid; on a rail whose proof the payee can produce alone, the rail Module states it as a cost, and what such a receipt counts for under an agreement is Agreements'."
3. **H5, Money, §3.** Added after "this part faults nothing in it.": "A routing or custody declaration naming a held specification that is no cMIP of its task is read as none; where the specification is not held, the entry, or the receipt, is unchecked."
4. **I10, Money, §7.** A row added: "shown | the entry a payment lands in, by the routing declaration or the flow by default | rules 3 and 17; task 16" (H4's "or that there is none" waits on H4).
5. **J5, Agreements, 5.4.2(a).** "(rule 5.6.2)" becomes "(rules 5.6.2 and 5.7.1)".

Result sha256 `1a2d37c470fcd3c246824d9586abd1c48f3e05175b256e61a1e045e5f2ee3e5c`, 1,956 lines.

## 2 January 2027, a specification's tags (the ledger: "The pow wow on the list", the Then line of 14:30)

His words: "Agreed. So, a person developing sets and versions of cMIPs can reuse a tag where appropriate, but always a custom non MIR one". Part G of the list (DubPay's finding 3, raised again by the rail Modules' session; the Dubsar lead's reading that it is the frame's). The wording is the lead's.

1. **The frame, §3, Hashes in an act.** After "Each layer's part gives the tags of the hashes it defines." added: "A specification's hashes (§6) are under tags of its own: fixed strings given in its words, beginning `MOR/`, never a tag a part of this document names; whether two specifications share a tag is theirs."

Development's rule 22 is unchanged and now covers every tag of MOR, specifications' included. Result sha256 `98d99e7af726f00658c7c27db221e91c637b1ec2216c929b59cbe5005f65725c`, 1,956 lines.

## 2 January 2027, a payment counts toward an obligation once a Statement names its receipt (the ledger: "The pow wow on the list", the Then line of 14:33)

His word: "Reads right", to I1 as the lead put it (DubPay's lean, which the lead shared: task 18's row stands, the knots keep their role as the tie, and the Statement is the one way a payment counts toward an obligation, the onward payment of a conversion being the case the knots cannot reach). The wording is the lead's.

1. **Agreements, 5.8.2.** "…and that act names its Terms (Money, rule 13)." becomes "…and that act names its Terms (Money, rule 13); so tied, a payment counts toward an obligation once a Statement made within the Terms names its receipt in `settlement` (task 18)."

Result sha256 `cb5ccbfe6100c845d47bf6060fddc4038f84e477dd0fb1a5f448a4a1c389283c`, 1,956 lines.

## 2 January 2027, a body's cMIP may answer not valid of the Terms that name it (the ledger: "The pow wow on the list", the Then lines of 14:36)

His words: "But the one that speaks can say “no”, is that it?" (the lead: yes; its no counts as the core's not valid, with its reason and its fingerprint; it cannot say yes in any stronger sense than silence; it can refuse only the act that names it); then "Agreed". Item I6 of the list. The wording is the lead's.

1. **Agreements, §5, task 18's row, produces.** After "one payment answering several invoices is this task's (Money, rule 13)" added: "; and, as a socket's cMIP may of any act that names it (the frame, §5, valid), not valid of the Terms that name it, with its ground".

Result sha256 `5aa90483c58f33f5d10005c81b1664ee68146a4dbafd7c01f4bfac85f55d32e2`, 1,956 lines.

## 2 January 2027, Terms that carry `for` carry no `authors` (the ledger: "The pow wow on the list", the Then lines of 14:39–14:40)

His words: "Wait… what did DubLaw do and what was the outcome?" (the lead: DubPay, in the conversion draft, named the delegate as a signer party so that `authors` had a position to name; the bytes pass, and the delegate becomes a party to every order in their own name, a known party whose assent the default ending condition would require; a format flaw, not their mistake); then "Agreed with your lean". Item I7 of the list. **A format change**: field 3 of Terms becomes optional under `for`. The wording is the lead's.

1. **Agreements, §3, the Terms map.** "3 => authors," becomes "? 3 => authors, ; authors: present where the Terms carry no `for`, absent where they do (rule 5.2.1)".
2. **Agreements, §3, the field table.** `authors`' required column: "yes" becomes "where the Terms carry no `for`; not written where they do".
3. **Agreements, 5.2.1.** "Where Terms carry `for`, their author is the agreement they are made for (rule 5.12.1), and whether their signer…" becomes "Where Terms carry `for`, their author is the agreement they are made for (rule 5.12.1), they carry no `authors`, and Terms that carry both are invalid; whether their signer…".
4. **Agreements, §7, row 4.** Now reads: "Terms carrying no `for` whose signer is not among the parties they name as signers, or that carry no `authors`; a position in `authors` that names no party, or one not named as a signer; Terms carrying `for` and `authors`".

The Agreements code (`core/src/agreements/`, the old draft) and its vectors follow in the Agreements session. Result sha256 `28a429ac08003a833b9476c8d0daa29940737376522bb88090f893cf6839b589`, 1,956 lines.

## 2 January 2027, nowhere to pay (the ledger: "The pow wow on the list", the Then line of 14:43)

His word: "I don’t see a cost. Agreed", to H4 as the lead put it. The wording is the lead's.

1. **Money, rule 3.** "one entry of the payee's pointer or vault, from the bytes the payer sees;" becomes "one entry of the payee's pointer or vault, or that there is none, from the bytes the payer sees; where there is none, a receipt to any entry fails (c) (rule 5);". The client line gains ", and a client that is given no entry pays nowhere, and says so".
2. **Money, §5, task 16.** Produces "one entry of the payee's pointer or vault, or that there is none, or, for a refund, whether anything bounds the route".
3. **Money, §7, the shown row of task 16.** Gains ", or that there is none".

Result sha256 `3f8bc52e7586c06d80e373f4e4bee1724eddb0e110e5aae8ec1cec5d3c04cc57`, 1,956 lines.

## 2 January 2027, the route to a Text act for an act of a type a specification defines (the ledger: "The pow wow on the list", the Then line of 14:46)

His words: "Agreed, same pipe different provenience.", to H7 as the lead put it. The wording is the lead's.

1. **Development, rule 16.** "The frame's checks on every act apply to it; what else is checked of it is that specification's." becomes "The frame's checks on every act apply to it; it reaches its Text act (the frame, §4) through the specification its `spec` names, which is a Text act (§3), unless that specification's format gives the type a `text` of its own; what else is checked of it is that specification's."
2. **The frame, §4, `text`.** "The route is each layer's: each part names, in its §3, the field by which its acts reach their Text act." gains "; an act of a type a specification defines reaches it through its specification (Development, rule 16)".

Result sha256 `8e48247392914a7cd8532cf4a03abea44e2e01683a02137d61a4d8b331c4623c`, 1,956 lines. With this, every item of the list of 31 December that needed his word has it, Parts K and L (relayed today) and the three reports excepted.

## 2 January 2027, a format displays this text's bytes and no other act's (the ledger: "The pow wow on the list", the Then lines of 16:39–16:48)

His words, in order: "K1… I am trying to understand exactly how it touches the core? Is it tripping a guardrail?"; "I think the guardrail was something that came from your end. Can you do some archeology of why we placed it there pls?" (the lead, from the record: the Text MIP review report of September 2026, the lead's, stamped by him, F22, "what you sign is what you saw", formats "never add text that is not in the bytes"; hardened through MICS v21, Text draft 11, F82 and the rewrite of 20 December); "What do you mean by “whether Terms may be written out of other people's sections”?"; "Wait… why can’t Dubsar do all of this inside a custom envelope format?"; "Text layer is meant for simple text, rich text travels in envelopes no?"; "The clause being?"; then "Ok agreed". Item K1 of the list (DubWeb's composition cMIP, draft 1, part 13, item 1): refused; a composition is media under a media type of Envelopes' task 5, and the guardrail stays literal. The wording is the lead's.

1. **Text, §5, task 4, What a format may hide.** After "It MUST NOT add a character, a word or a line that the text's bytes do not hold." added: "A format displays this text's bytes and no other act's, whatever a line of the text names; a document made of other acts is media, read under a media type (Envelopes, task 5)."

Result sha256 `a4cd73314b828932bd027a153333cf324c83f8817d23039ea4682720eb82618a`, 1,956 lines.

## 2 January 2027, eight clauses of Parts K and L (the ledger: "The pow wow on the list", the Then line of 16:49)

His word: "All agreed", to K2, K3, K4, L1, L2, L3, L5 and L6 as the lead put them (16:39), none changing a rule; L4 asked nothing. The wording is the lead's.

1. **K2, the frame, Appendix A.** "`mspec`, the fingerprint of a specification;" becomes "`mspec`, the fingerprint of a specification, a chapter's name and the root's among them (Development, rule 21);".
2. **K3, Agreements, 5.3.3 and §7.** "after the dissolution it counts for nothing new (rule 5.4.4)." becomes "…(rule 5.4.4), as does any act in its signer's own name within the agreement, which is shown, with that reason."; a §7 row: "shown | an act in its signer's own name within a dissolved agreement, which counts for nothing new | rule 5.3.3".
3. **K4, Agreements, 5.9.4.** After "…and its own specification (the frame, §6)" added ", and so is a Statement whose `kind` socket carries parameters the kind's cMIP does not take".
4. **L1, Development, §3, field 14.** "by their numbers in the format of the layer whose socket it fills, ascending, without repeats, so that Terms that lack one are invalid as Agreements says (Agreements, 5.9.4)." becomes "by their numbers in the format of the act that carries the socket, and, for a socket of Agreements, of the Terms, whose bytes supply what every cMIP of an agreement needs, a kind's included (Agreements, 5.9.4), ascending, without repeats, so that Terms that lack one are invalid as Agreements says."
5. **L2, the frame, §4, `refs`.** "A reference of the first two forms is a knot for order (§3) and nothing else." becomes "…and nothing else to the core; a cMIP MAY read a reference under its own rules, for its own answer, and the core reads nothing more into it for that."
6. **L3, Money, §8, M4.** "on a receipt, displayed, not compared" becomes "on a receipt, or on an invoice that has no block of its own, displayed, not compared".
7. **L5, Agreements, §5, task 18's row, accepts.** After "task 22's answers" added ", and the answers of this part's other tasks on the acts its parts rest on, as the verifier holds them".
8. **L6, Agreements, §5, task 18's row, produces.** "a reading for people," becomes "a reading for people, which MAY be the words themselves where the cMIP reads its parameters alone,".

Result sha256 `32d9de37cb99859263391753787b0a4f095511347e4d20fdf53ddbaa0de8c0ab`, 1,957 lines. With this, every item of the list, Parts A to L, has his word or needed none; the three reports of 31 December remain to fold.

## 2 January 2027, evening: where the line between invalid and not valid runs (the ledger: "The pow wow on the list", the Then lines of 20:54–21:01)

The first question of the three reports' fold (`2027-01-02-three-reports.md`, A4), put in the two-step shape he asked for at 17:55. His words: to the card of four outcomes, "What are all the other options valid, invalid, not valid…. ?" (the lead listed the frame's words); "Why money speaks differently? Is there a reason, or a slip?" (the lead: a reason, Money's checks are not final, a verifier holding more of the chain can answer otherwise, and a slip in the reason Money gave, removed as C4); "If they are of another kind should either money or the rest pick a different term?" (the lead: the two kinds are the two words already; what is missing is the sentence saying the line runs there); then "Agreed". The wording is the lead's.

1. **The frame, §5, invalid.** "An act is never invalid where an act the verifier does not hold could change the answer." becomes "Invalid is given only where nothing that could still arrive would change the answer: from the act's own bytes and the specifications it names, or from them with a held act they name, where no act the verifier does not hold could make it otherwise. Where a later act could change the answer, the word is not valid. Each part says which of its checks gives which."

No part's word moves. Result sha256 `c5f3f01da84c95605aa0881c270efa7f531b0e56d8735500a52ae54737ac0b35`, 1,957 lines.

## 2 January 2027, evening: a rotation that commits the key that signs it is invalid (the ledger: the Then line of 21:03)

B10 of the fold, put as a card of four outcomes (invalid; not valid; allowed, the next one dies; leave it). His word: "Agreed. Glad we looked at the terms just before…", to invalid. The wording is the lead's.

1. **Identity, rule 8.** "…commits a next chain key at field 3, whose commitment names scheme 2;" becomes "…commits a next chain key at field 3, whose commitment names scheme 2 and is not the commitment of the key that signs it, since a chain key signs once (§2, rule 12): a rotation that commits the key that signs it is invalid, from its own bytes;".

The chain verifier (`core/src/chain.rs`) follows in Identity's next session. Result sha256 `e56922d12021597b932807fd0b8c59e3a26bfd90ee9b75d80862773367ad4346`, 1,957 lines.

## 2 January 2027, evening: a declared signing key that is no point of its curve (the ledger: the Then line of 21:06)

B11 of the fold, put as a card of four outcomes (invalid; not valid; counts, signs nothing; client's business), no lean marked. His words: "Invalid… I was not aware of that detail about signatures. That’s a lot of unusable ones". The wording is the lead's.

1. **Identity, §3, the schemes table's note.** "A key or a signature of a founding scheme whose length is not the table's makes the act invalid." gains "; so does a key of scheme 1 that is no point of its curve, which is no key: a verifier checks it where a rotation declares one (rule 8), a genesis or a signature showing it by itself."
2. **Identity, rule 8.** "whose scheme is 1," becomes "whose scheme is 1 and which is a point of its curve (§3),".

The chain verifier follows. Result sha256 `dc3cc72a74a30fcc7d44f3decc36704bcaf6a29d1dbf5d0b99d564d39c65958a`, 1,957 lines.

## 2 January 2027, evening: two unread fields dropped (the ledger: the Then lines of 21:08–21:17)

B13 of the fold. His words: to the four outcomes, "Can you do some archeology of why we ended up here? Is it a leftover from some early version?" (the lead, from the record: both fields are leftovers of the first design of audits, September 2026, F15 and F16, written as information for auditors and readers and read by no rule since the consistency proof took over); "Is there value in having the home summary be a chain?" (the lead: some, less than it looks; the operator's sequence already orders the summaries, and the lie that matters is caught by proofs alone); "I’d drop them unless you see a value for them"; then "Agreed". **A format change**: Identity's types 9 and 13 each lose a field, the numbers kept as gaps. The wording is the lead's.

1. **Identity, §3, type 9, Log summary.** Row 2, "prev | `? hash`: the log summary before this one", becomes "not written, and never reused"; under the table: "A home's summaries are ordered by the operator's sequence (the frame, §3, Sequences); whether one extends another is shown by a consistency proof alone."
2. **Identity, §3, type 13, Absence statement.** Row 1, "last summary | `? hash`: the last log summary of that home the auditor has seen", becomes "not written, and never reused"; under the table: "What an auditor saw of the home is shown by its cosignatures alone."

Identity's code (`core/src/identity.rs`, `last_summary`; the log summary's field 2) and its vectors follow in Identity's next session. Result sha256 `681a9009cf6dc8690a3e20cf036ec212628fb4ef7628ae9b1bae5f854caee05f`, 1,961 lines.

## 2 January 2027, evening: a rotation judges only the key it replaces; the rotation's reason (the ledger: the Then lines of 21:19–21:36)

B31 of the fold, and a rule of his own that grew out of it. His words, in order: "So, under all this is cleaning up after a thief gained access to the signing key. The idea is to give the option at rotation to disow acts, correct? The problem was then that this could be gamed… is this how we got here?" (the lead, from the record: F5, F47, F57; the whitelist was written for the key being replaced, and rule 18 kept a wider wording); "I think what is missing is an act that states the reason for disowning. It’s an area of Mor I felt uneasy about… and still do to some extent"; "Yes, it becomes nothing more than proof of statement from the owner. “The owner disowned these acts due to…” someone that does it often leaves a trail"; "The disowning is optional, so this triggers only if the entire chain is not kept. To be able to perform it, reason string (or similar) has to be answered. So, it is at the rotation. Owners asks to prune, client asks a reason, text act is written and pushed, then the rotation can point to it. No?" (the lead: the Text act fails where the key was lost, since only the old signing key could sign it before the rotation); "Fair point in your reasoning on what key is used… then let’s find another way. Then reason needs to be in the rotation act. What reasons could exist besides security breach?" (the lead listed seven); "I was thinking closed kind plus very short text option, something light."; then, to the sentences, "I think it work. To me what matters is leaving a trail that people can snoop into. It’s the whole idea of Mor, legibility." **A format change**: the rotation gains a required field. The wording is the lead's; the kinds are the lead's list, his to amend.

1. **Identity, rule 18 (B31).** "A sequence whose acts' `binding` names a chain act before a rotation, and for which the rotation names no kept tip, is left out whole: every act of it is not valid (rule 17)." becomes "A sequence whose acts' `binding` names the chain act the rotation replaces, and for which the rotation names no kept tip, is left out whole: every act of it is not valid (rule 17); a sequence an earlier rotation kept stays kept, and is not named again (rule 16)."
2. **Identity, §3, type 1, Rotation.** A row added: "13 | reason | `[ kind: uint, ? note: tstr ]`: the owner's statement of why the rotation keeps what it keeps; kind 0 nothing pruned, 1 key stolen, 2 key lost and used, 3 device lost or seized, 4 client at fault, 5 duress, 6 error, 7 withdrawn; the note at most 140 bytes; a kind not listed, a note longer, or kind 0 with a disowned act at field 5, puts the rotation outside its format | yes".
3. **Identity, rule 17.** "A verifier MUST answer not valid for an act left out or disowned, naming the rotation." gains ", and displays the rotation's `reason` (§3, field 13) beside it; where a rotation declares kind 0 and the verifier holds an act under the key it replaces that lies outside its kept ancestry, it displays that too: the statement and the act that contradicts it."

The field is always present, so that leaving a sequence out under "nothing pruned" is a statement the left-out acts prove false: the trail. Identity's code and vectors follow; every existing rotation vector gains the field. Result sha256 `76662219386ca95a73a68c3dbdba547f738f76937f36a7d13a9da2e58a7f661c`, 1,962 lines.

## 2 January 2027, evening: the promise leaves §1; the keepers' gate stands, with a warning (the ledger: the Then lines of 21:38–21:56)

C2 of the fold (the stranger's question 2). His words, in order: "The text says, in Agreements' opening, that no particular server, platform or software author needs to remain for an agreement to be left? Context around it pls"; "But why is it in the rules? I do ‘t think that sentence is needed. (That does not solve the point…)"; "I have a sense of Déjà vu…" (the lead: the fork of 30 December, settled then, "There is no obligation of a keeper, it is something that can be used"); "Let’s explore the costs one last time…"; "Not done yet. Give me a scenario where a keeper is useful please" (the lead: three freelancers' studio, rules that lean on silence); "Ok, so what is gained is “right to audit” by forcing the acts to live in specific places where one can look. It’s a spotlight for all acts surrounding the agreement. To have such spotlight the risk is that the spotlight runs out of battery and nobody can see anything anymore. So, the record is the spare battery of sorts?" (the lead: the spare battery is a second keeper; the record holds stamps, not acts); "I think the gain, the risk and the safety net match each other"; then "Agree". The third outcome the lead put, unanimous closing where something was owed, was not adopted. The wording is the lead's.

1. **Agreements, §1.** Struck: "No rule of this part needs a particular server, platform or software author to remain for an agreement to be left." It goes to the companion, as the good-ancestor reasoning, with the condition the 30 December decision attached to it.
2. **Agreements, 5.9.2, the stated cost.** Added: "*Client conformance:* a client MUST warn, before Terms are signed that name keepers and no record, that the keepers are the gate for every act that counts, that a keeper that stops cannot be replaced, and that a second keeper costs nothing."

Result sha256 `c0356b88cee8ab4c5b3eb6dfa19fafd96b2e0a28f9b8fd0538856ba8a1c5fc39`, 1,962 lines.

## 2 January 2027, evening: where a dissolution stands (the ledger: the Then lines of 22:10–22:18)

C17 of the fold (the stranger's question 17 and its fifth sentence). Four outcomes as bullets; he: "What’s your lean? I’m a bit blank on this one" (the lead: the first, corrected: after means after each act of the attempt, not after any one); then "I got to the point where I envy how quickly you can browse the docs. Agreed with your lean". The wording is the lead's.

1. **Agreements, 5.4.3, Where a dissolution stands.** "at the later of the acts that meet the ending condition, the latest of them by the order of rule 5.4.5, and the ground the body's cMIP gives for the last obligation met; every act shown after it is after the dissolution (rule 5.5.3), and an act with no order shown against it is read as rule 5.5.3 says." becomes "at the acts of the attempt that meets the ending condition, all of them, and the ground the body's cMIP gives for the last obligation met where that ground is an act; an act is after the dissolution where it is shown after each of them (rule 5.5.3), and otherwise not shown as after, read as rule 5.5.3 says. Where the condition is met from the record alone, with no act of a party, the dissolution stands at the point of the record the condition's cMIP names; where a fork of the dissolution is resolved, at the resolve, from the resolve on (rule 5.7.4)."

Result sha256 `ad5edd624d8b8456ac942827b51375aa303a1aa5944a7f7c809e833b845c5533`, 1,962 lines.

## 2 January 2027, evening: an absence answered by the count (the ledger: the Then lines of 22:19–22:24)

C24 of the fold (the stranger's question 24). Three outcomes as bullets. His words: "Is stranded an option? Ha" (the lead: the core's word is unchecked, naming the keeper; stranded is the human reading, for the companion); "No, but depends on the count?"; then, to the sentence, "I mean that is the idea of the multiple keepers with a count, is to provide the solution if one goes down." The wording is the lead's.

1. **Agreements, 5.9.3.** "for an answer of absence, where that keeper alone could hold an act that counts." becomes "for an answer of absence, dissolved among them, where the keepers reached are fewer than the count the socket gives, so that a keeper not reached could alone hold an act that counts: then the answer is unchecked, naming that keeper. Where the keepers reached meet the count, the absence is answered as shown, naming the keepers reached and the ones not."

Result sha256 `8fea1dc920db9c643eb90483a39c202ae2c105275f62c1398d27dd7a6064e04f`, 1,962 lines.
