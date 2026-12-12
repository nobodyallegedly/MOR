# The MIR: report of the closing pass, session C1

*The scribe's, 12 December 2026, for Nobody, allegedly, and the MOR lead. Nothing in it is a decision. Branch `claude/amazing-goldberg-6xxlz5`, pull request 571, from e330f50e (D2's last commit; D2's report is in this file's history there). Commits: 2a85109d (stage 1, the marks), 004f01e3 (stage 2, the items), 6ed582a4 (stage 3, one voice), and the commit that carries this report (stage 4, the check). Only `docs/mir/` was touched: `MIR.md`, `MIR-companion.md` (its new §11) and this file.*

The wish, quoted: "We’re working towards a final draft." (the ledger, "Current wish", 10 December).

His two warnings, quoted, kept where they stand, at the head of Agreements' part and in the frame's §8: "This version of agreements is not to be used bare. Big warning needs to be placed on it." "If agreements it’s always a cMIP"

His rules for this pass, quoted: "Yes, the core documents should only state the bare minimum. Dubsar can then cook documents that explore how the building blocks can be used. Only the sockets matter, and all that goes with it in terms of answers and format, and…"; "It’s not a tutorial on how to use Mor. It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it"; "No such thing as a clock on MOR. There is anchoring."; "Envelopes is the layer, keeps layers to one word. The envelope is the term that describes the actual bytes packet."; "please, use my language, it was precise for a reason, to avoid falling in traps..."; "MOR stops at what it can compute."; "It does, yes".

## In plain words

The document was read once more, whole, to finish it, not to change what it says. Marks answered since they were written are gone; the ones nobody has answered stay, each saying whose they are. Items earlier passes left "for the closing pass" are placed where they belong, or listed below where placing them would decide something. Where one thing had two words, or was said twice, it is now said once, in one word, except where the words decide different things: those are listed for a choice. Costs are labelled as costs, once, beside their rule. Commentary that only explained was cut to the companion; commentary that stops someone building what MOR already has stays. No rule was added or removed, no byte of any format moved: the check below shows the same rules (but the header's D4 line, taken out as listed), the same counts of MUST, SHOULD and MAY, and every chapter canonical. A fresh reader given the document alone answered five questions; its answers are at the end, and nothing was changed on them.

## The marks

By script (every "to check", "waits on" and "the codemeister's to confirm"): 47 occurrences on 42 lines before; 20 on 18 after. Of the 20, five are not marks: the head's description of the two marks (line 3, twice), "to check" as a verb (lines 466 and 1966), and "waits on" as the direction rule's verb (line 39). That leaves 15 marks on 14 lines. The companion's 10.12 counted the same file as 40 marks on 35 lines, leaving the verbs and the head out; the correction is in the companion, 11.4.

**Cleared**, each on an answer given since:

- The key of `for` (the frame, §9; Envelopes, inside key 11; Agreements, §6): inside key 11, pull request 597 at 042c8f85.
- What `spec` names (the frame, §2; Agreements, E14 and E28; Development, §3): its chapter, Development, rule 26 (his "It does, yes").
- The keeper's identifier (Agreements, E6 and §6): its operator's identity hash; E18 written once, as a stated cost, at E6.
- Terms an agreement authors (Agreements, 5.1.2): task 19, A3.
- The frame's head, and the "to check … report.md" sentences at the heads of Text, Envelopes, Money, Agreements and Development: every part is written.
- The frame's §4 (Identity's and Text's acts need no text link): his "Identity does not need it, as it is universal on the protocol. Text does not need a text companion either." (the ledger, "Identity and Text need no text link"); the encryption key's exception from his line of 29 November.
- The frame's §5, Disputed: said once, at 5.12.10, where its mark stays.
- Identity's "End": his word.
- Envelopes, lines 963, 1112, 1253 and task 11's row (rule 22 no longer cited: "which the client hands to the Module's rule as its input").
- Money, line 1455 ("custody"), and the table's marks (one sentence in §5 now says the last column is the lead's, to check).
- Agreements, the head's 5.12.10 mark, line 1755's key mark and "(the report)", 5.1.2, line 1788 (A2, by `for` written as a common line).
- Development, §3's numbers sentence and C5's word (now pointing to §6, where their marks stay); headings 4.5 (retitled "Usage") and 4.9 (removed; "Rule 25 is not written" moved under 4.8; 4.10 renumbered 4.9, "The root and a successor").

**Kept**, with what each waits on and whose:

- Nobody, allegedly's to read (the lead's wording, unanswered): the frame, §6, the guarantee over a dispute (line 80); Text, rule 6's reach (line 919, new: the lead's reading of draft 11's rule); Envelopes, the anchoring Module words (line 1283); Money, M1's comparison (line 1430), M4 (line 1433), the trust column (line 1545); Agreements, `for` is one field (line 1773), 5.6.4 (line 1871), 5.8.5 (line 1884), 5.12.10 (line 1908, his reading of the lead's wording).
- The MOR lead's to say: the commitment sentence (Envelopes, line 1283).
- A choice, listed below: the unit's name (Money, §6, line 1567).
- The codemeister's to confirm (the scribe's numbers): the bake's field 9 (Envelopes, §6, line 1292); fields 14 to 16 and kinds 9 and 10 (Development, §6, line 2169); C5's word `implements` (line 2175).

## The items

**The frame.** Placed: `for` as a common line (A2), Agreements' A2 row updated; his envelope sentence in §3, quoted; §4's exception for the encryption key; "not an act of that layer" for a type a cMIP defines, said with the cMIP named; the head line "Rules only" brought to "The document holds rules, and commentary marked *included commentary* (§1)"; "taken" defined ("controlled by someone other than the person it acts for"); the direction sentence plainer at the same length ("…and waits on no verdict of Development's."); a sentence that task 6 is named by no field. Listed: the anchoring field naming the cMIP (E1's answer 6), choice 2.

**Identity.** Placed: the eighth reason a chain stops, **an end** ("one of eight"); the order sentence (line 672) as two numbered lists, the end first at a position; home receipt check 5 (line 618) reworded; the end's value: the rotation that carries it counts by its own checks, and an end of any other value is **invalid**, naming the section. Listed: whether that rotation counts, choice 7.

**Text.** Placed: rule 1, "before counting it"; rule 2 marked *Client conformance*; rule 6's reach, to Terms and an assent and the words their route finds (Agreements, 5.2.2), marked as the lead's reading.

**Envelopes.** Placed: its report's items and E1's answers (the route of a key delivery naming a Text act; a bake whose field 9 names a held act that is not a Text act reaches no text; adding a recipient, by included commentary, pointing to the key delivery or a new container); task 11's row; "now" out twice. Listed: line 1266, the commitment sentence, choice 3; the bare bake, choice 6.

**Money.** The unit's name: Money's rule (the Text act carrying the unit's words) and Development's (the unit's specification act id) do not read the same act; written in §6 as two different acts, with a mark, and listed (choice 4). Placed: the payment cMIP named by no socket field, confirmed in a sentence in §5 ("and by no field of any act") and in the frame's table; line 1455, "custody", cleared.

**Agreements.** Placed: 5.4.1 against 5.5.2(e) (the ending condition's default counts an agreement, this default does not); 5.12.10 beside 5.14.1 (a contest defined once in §2, both citing it); 5.10.7 for an agreement holder (it signs as 5.1.2 says); 5.6.1 ("Terms carrying `for` aside: 5.1.1"), §2 Author and 5.5.4 pointing to 5.1.1; E28; lines 1844 and 1899 (5.5.5's knots sentence and 5.13.4 made plainer); the head's "hour" made "no reading but the anchoring the Terms name". Confirmed, nothing to change: "Statement" against "statement" (§2 tells them apart); 5.3.1 (already consistent for Terms carrying `for`); `under` at line 1788 (a word written in a header in A1, A3 and A7, not the retired field).

**Development.** Placed: headings 4.5 and 4.9; field 3 against the header's C3 (draft 2 at e60cc942 reads "the name the cMIP's own specification gives it": field 3 stays); the unit lines in §3 and §6.

**The header's lines.** D4 removed from the MIR ("nor D4's, which translated field 7, not written"), listed for the header's own text; M1's refund line, as Money's report lists it, for the header's pass. The header's own text was not edited.

## One voice

Counts are of the whole MIR, before and after.

- **What a bake's field 0 names**: "media type" 19 → 19. Not brought to one (choice 1). The frame's §6 says a field naming a Module is not a task; Envelopes' §2 says the media type is "the Module a bake names"; Development gives it a kind of its own (kind 3). Bringing them to "a Module" makes task 5 no task by the frame's definition; bringing them to "a cMIP" changes which kind a valid bake's field 0 names. Either changes what a rule decides.
- **Specification, cMIP, Module** as the frame's §6 defines them: unchanged in the frame and Development; Agreements' E5 still names "a cMIP by its spec hash" and "another layer's specification by its Text act id" ("spec hash" 5 → 5). Not brought to one, since it changes what bytes count (the vectors' stand-ins are spec hashes): choice 5.
- **"the delegate"**: 0 → 0; "delegat" 2 → 2, both in one sentence of Agreements, the verb and a party "that wants a delegate": one sense.
- **A cMIP "checks"**: one use ("the cMIP that checks that act finds it equal", 5.9.2) brought to the frame's form: "the cMIP that act is checked under answers it equal". "checks" 55 → 55 (the rest are said of a verifier or of a rail Module's rule).
- **"act type"**: 20 → 21, one sense throughout (the frame, §2); the added one is in a sentence placed in stage 2.
- **"anchoring" and "as anchored"**: "as anchored" 10 → 10, always the frame's qualifier (§5); "anchored to" 13 → 13, of an act and the anchoring the Terms name; "anchored on" 5 → 5, of an act and a Module. Two objects, two prepositions, read against the frame's "An **anchoring** names a Module; an act that names an anchoring is **anchored**": consistent, unchanged. "anchoring" 102 → 103.
- **"chapter" against "part"**: "chapter" 34 → 36; every use in rule 26's sense (a cut named by its text) is "chapter"; "part" is a layer's part throughout ("part" 144 → 146). No use was found where "part" means a named cut.
- **(b) The answers' words** are the frame's §5. Each part's §2 opens "A word in bold is defined where it first appears…; no word they define is defined again", and says of each answer what it means in that layer ("Identity answers in the frame's words and no other … Of what each is said here"). Confirmed once as the parts' pattern: the bold answer words in the parts' §2 (fork, shown, not shown, unchecked, invalid, valid, not valid, as shown) apply the frame's words; they define none.
- **(c) Forbidden words**, before → after in `MIR.md`: clock 0 → 0; time 0 → 0; MICS 1 → 0; MIP 1 → 0; collective 0 → 0; succession 1 → 0; xtype 0 → 0; void 0 → 0; "disputed by" 0 → 0; and, of time, "now" 5 → 0, "currently" 1 → 0, "hour" 1 → 0. Sentences that retired a word, listed: Development, §3, kinds 6 and 8 ("draft 12's "the MICS document" and "a MIP"", now "draft 12's"); Development's head ("an end, not a succession", now "an end"). Their words stand in the companion, 11.2. Not changed, listed: "for how long" (4) and "freshness" (1), in sentences leaving a relay's storage policy outside the core; they are a relay's terms, not a reading of time by the core.
- "Statement" 70 → 67 and "statement" 37 → 36: by the stage 2 sentences made plainer (5.5.5, 5.13.4) and the head of Agreements; no rule's reference changed.

## The commentaries

Tested against his line: "It’s not a tutorial on how to use Mor. It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it". The frame's §1 now quotes that line beside his earlier one. Both warnings are not commentary to cut.

| Where | What it says | Verdict |
|---|---|---|
| The frame, §1 | what included commentary is | kept; his narrowed line added, quoted |
| The frame, §8, and Agreements' head | the two warnings | kept, not tested |
| Identity, §2, chain key | why two keys | shortened: "single use, no place in a client" kept; the reason cut to the companion, 11.1 |
| Identity, after the end | an end is neither a link nor a transfer: a link, an agreement | kept |
| Envelopes, after rule 11 | a recipient cannot be added: a key delivery or a new container | kept; its second sentence made a stated cost |
| Envelopes, §4.7 | content is found per identity; gathering it is a relay's or a cMIP's | shortened: the sentence on how many places a reader reaches cut to the companion, 11.1 |
| Envelopes, after rule 23 | money to a bake is its uploader's; what others hold shows through Agreements | kept |
| Envelopes, §4.12 | the thief's window on the encryption key | not commentary: made a stated cost |
| Money, §4.1 | the thief's window on the flow; the vault | split: the window a stated cost; the vault kept as commentary |
| Development, the client's kind | publishing a client proves nothing; a community builds that above the core | kept |
| Development, rule 10 | a client decodes before adopting | cut to the companion, 11.1 |
| Development, rule 26 | a build and a list signed by one author check nothing; the text is the root | kept |

## The costs

Every stated cost, once, where its rule stands, labelled *Stated cost*:

- Identity, rule 13: the inbox route's window under a stolen signing key, naming the encryption key's (Envelopes, §4.12) and the flow's (Money, §4.1).
- Envelopes, after rule 11: a delivered key can be delivered on or made public; nothing in the bytes stops it.
- Envelopes, §4.12: the encryption key's window, "the cost of changing the encryption key with the signing key, as the inbox route's is".
- Money, §4.1: the flow's window; a payment to a disowned flow pointer is a dispute for people.
- Money, rule 12: a push rail's public proof can be brought in by anyone (unchanged).
- Agreements, E6: two relays of one operator cannot be two keepers (E18).
- Agreements, the pair: until the codemeister moves E28's stand-ins, 5.2.6 finds no held act in real use.

Not core costs, unchanged: Identity, rule 25 (a client says what a device-bound policy costs); Agreements, task 18's row (a cMIP that waits for the invoice end states that cost).

## The citations

By script, every citation between chapters of the form "(Chapter, rule N)", "(Chapter, §N)" and "the frame, §N": 611 checked, each resolving to a rule, a numbered rule of Agreements or a section heading of the chapter named. One hit is the script's own (Development's "(the frame, §1; rule 12)", whose "rule 12" is Development's own). The same script gives 610 and the same one hit on the file before the pass.

## What no list named

- Agreements' E5 and 5.2.6 make another layer's specification "a Text act" (Terms invalid otherwise), against Development: a specification is a Development act, and a chapter is no act (choice 5).
- The frame's §6 defines a task as a field of an act; task 6 has no field. Stage 2 wrote that task 6 is named by no field; the definition still says "nothing else is" a task (choice 8).
- Agreements' field and line A5 are named `envelope` for a bake, against his "The envelope is the term that describes the actual bytes packet." (his alone, below).
- Money's "three statements", a third use of "statement" beside Agreements' Statement and statement (choice 10).
- "judge(d)", 39 uses, of a verifier, a layer or a rule; his line on the word was on a cMIP (choice 9).

## What was removed

| What | Where | His line |
|---|---|---|
| The D4 row, which translated field 7 | Development, §3 | "Let’s move this to Dubsar. With specs for specs of relays, clients, modules and cMIPs it gives an adress to map dynamically, we don’t build the mechanics, only the adressing" |
| Heading 4.9 (its rule unwritten; the line moved under 4.8) | Development, §4 | "Yes, the core documents should only state the bare minimum." |
| Rule 10's included commentary | Development | "It’s not a tutorial on how to use Mor. It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it" |
| The chain key's reason; the reader's many places | Identity, §2; Envelopes, §4.7 | the same |
| "the MICS document" and "a MIP", naming kinds 6 and 8 | Development, §3 | "MIP left long ago, as what we are cooking are not proposals" |
| "not a succession" | Development's head | "To me exit from MOR1 into MOR2 is not succession, it’s identity (and more) transfer to a new protocol" |
| "now" (5), "currently", "hour" | Identity, Envelopes, Money's head, Agreements' head | "No such thing as a clock on MOR. There is anchoring." |
| The heads' "to check … report.md" sentences | Text to Development | none: the parts are written |
| The frame's Disputed mark | the frame, §5 | none: kept once, at 5.12.10 |
| Envelopes' §6 bullet on the encryption key's route; Agreements' §6 bullets on `for` and the keeper | Envelopes, Agreements | none of his: answered (§4's exception; pull request 597; E6) |

## What remains

- The marks kept, above ("The marks").
- For the header's own text: D4; M1's refund line, as Money's report lists it.
- For the codemeister: the scribe's numbers; E28's stand-ins.
- For Money's next pass: the unit's name, once chosen; "three statements".
- The items listed below for a choice.

## Flaws found

- Field 0 of a bake is named three ways, and two of them contradict the frame's definition of a task (choice 1).
- The frame's §6 says a field naming a Module is not a task, and also "An anchoring names a Module" (choice 2).
- Agreements names specifications as draft 12 did (spec hash, Text act id), against Development's act id and chapter name (choice 5).
- The task definition against task 6 (choice 8).

## What needs a choice

For the MOR lead, one batch, each with a lean and the principle line it rests on:

1. **What a bake's field 0 names.** Lean: the cMIP of task 5, as the frame's §6 says of every socket; the code that plays it is a Module under it, as the frame's Module line already says; kind 3 then has nothing of its own. Principle: "Are you creating rules for exceptions that are covered by logic?"
2. **The anchoring field naming the cMIP** (E1's answer 6). Agreements' `anchoring` is a 32-byte identifier; the frame calls an anchoring a name for a Module, which its §6 says is no task. Lean: the anchoring cMIP is named in task 11, and the anchoring by its Module and that Module's parameters, as Envelopes, §5 says; Agreements' identifier is that. Principle: "It”s often my reply “use the core differently then."
3. **The commitment sentence** (Envelopes, §5). The lead said it "goes unless anchoring needs it"; taking it out narrows what task 11 accepts. Lean: out. Principle: "Agreed. Whatever the verifier can do alone is always best."
4. **The unit's name.** Money's Text act id against Development's specification act id; changing it moves the bytes of Money's and Agreements' `amount`. Lean: Development's, at Money's next pass. Principle: "Are you creating rules for exceptions that are covered by logic?"
5. **How Agreements names a specification** (E5, 5.2.6). Lean: Development's (an act id; a chapter's name), the codemeister moving the stand-ins. Principle: the same.
6. **The bare bake.** "a payment naming the bake": no field of Money names a bake; rule 23's "payee pointer" against Money's rule 3 routing. Lean: rule 23 reads through Money's routing. Principle: "MOR stops at what it can compute."
7. **An end of another value is invalid: does its rotation count?** Lean: by its own checks, as written. Principle: "Nothing is ever updated, it’s new acts."
8. **The task definition and task 6.** Lean: the definition names task 6 as the one question asked through a Module (the rail's), not a field. Principle: "Are you creating rules for exceptions that are covered by logic?"
9. **"judge(d)"** (39 uses). Lean: leave. Principle: "please, use my language, it was precise for a reason, to avoid falling in traps..."
10. **"three statements"** (Money). Lean: another word, at Money's next pass. Principle: the same.

**His alone, set apart, no lean:**

- The field `envelope` and line A5 naming a bake, against his "Envelopes is the layer, keeps layers to one word. The envelope is the term that describes the actual bytes packet."
- The lead's wordings marked "Nobody, allegedly's to read", listed under "The marks".

## The check

By script (in the scribe's scratch, not the repository), on `MIR.md` after the pass against the file at e330f50e:

- The marks: 47 occurrences on 42 lines before, 20 on 18 after (15 marks on 14 lines), listed by line above.
- The words of One voice, counted above.
- The forbidden words: 0 each in `MIR.md`.
- Citations: 611, all resolve (above).
- Every answer word is in the frame's §5: the parts' bold answer words are the frame's, applied (One voice, b).
- His quotations: 9 found in `MIR.md` after "Nobody, allegedly" or "And:", each word for word in the ledger at 462d2bdc, typos kept.
- No word defined twice: the bulleted definitions repeated across chapters are the answer words (the parts' pattern) and the "Length bounds" lines of the §6 lists, which are parameters, not definitions.
- The seven chapters' cuts are canonical by `text::check`: all seven.
- Rules: every rule, numbered rule, task row and header line present before is present after, but the D4 line (removed, above); none added. MUST 107 → 107, MUST NOT 37 → 37, SHOULD 22 → 22, MAY 63 → 63.
- Nothing forbidden: no key, address, onion address or port; the four dotted numbers are RFC 9162's section numbers.
- Only `docs/mir/` touched.

## The counts

The whole MIR: 332,029 bytes, 2,165 lines, 59,964 words before; 332,820 bytes, 2,178 lines, 60,121 words after.

| Chapter | Bytes before | Bytes after |
|---|---|---|
| The frame | 31,630 | 32,749 |
| Identity | 74,854 | 75,096 |
| Text | 14,125 | 14,222 |
| Envelopes | 43,982 | 43,875 |
| Money | 35,929 | 36,054 |
| Agreements | 92,051 | 91,911 |
| Development | 39,445 | 38,900 |

## The stranger's five answers

*A fresh reader (a subagent given `docs/mir/MIR.md` alone, as it stands after stage 3, and nothing else), its answers as given, unedited but for one invisible character removed from a table cell. Nothing of the document was changed on them. Its stand-in values are test values; "relay.example" is a reserved example name.*

### 1. What MOR is, from the frame alone

1. MOR (Media Over Relays) is a protocol of signed objects, "acts", whose rules every verifier applies alike: it "is the law where bytes can prove it, and keeps the record where they cannot" (§1).
2. Its promise is "not 'nobody can take unfairly' but 'nobody can take unseen'": the record proves who owes what and who lied, "and it moves nothing" (§1).
3. Every act has an outside a relay can read, a locked inside and a signature, and exactly one signer, an identity, which is "the hash of its genesis act" (§2).
4. An act is named only by its act id, a tagged SHA-256 of its outside; the signature signs that id and is not part of it (§2).
5. Acts are written in deterministic CBOR in closed formats, every text field is canonical text, and every act names inside the specification that defines its type (§2).
6. Acts tie to each other by "knots" (one act naming another by fingerprint in a field), which give the only order the core shows; two acts naming one predecessor are a "fork" (§2).
7. The core is six layers (0 Identity, 1 Text, 2 Envelopes, 3 Money, 4 Agreements, 5 Development); a layer judges by its own rules and those below, and of anything resting on a layer above it answers only "shown" (§3).
8. A verifier "answers questions; it does not decide disputes", in a closed list of words (shown, not shown, unchecked, invalid, valid/not valid, fork, not an act of that layer, dissolved, met, settled, disputed, with qualifiers), and an act it does not hold "never becomes a yes, and never a no" (§5).
9. The core "states the bare minimum": every use is outside it, in cMIPs, community specifications that plug into numbered "sockets" (tasks 1 to 24, some numbers retired), with Modules beneath them (§1, §6).
10. Under every cMIP the core keeps guarantees none may break: who signed, what names what, a fork, the answer words, and that a dispute is always shown with both sides named (§6).
11. Acts of the four middle and upper layers must reach a Text act, and a tool writes into that text a "header" translating the act's key fields, so a person can compare bytes and words by eye; no verifier reads it (§4, §7).
12. Relays only take a lodge, relay and let clients fetch, trusted for nothing unsigned; once frozen the core never changes, and "Agreements is not to be used bare" (§7, §1, §8).

### 2. One act through the seven chapters: a Terms act carrying a price

**The frame.** It is an act with one signer, named by its act id (§2). Its root is "the act id of its Terms act", and other acts are made for it by `for` (§4). It must find a text: "Agreements' Terms by `body`" (§4). It carries header lines C1 to C5 (§7). Money and lower layers answer only "shown, naming the agreement" of anything made for it (§3). §8 warns it "is not to be used bare".

**Identity.** It is an "everyday act": "signed with the signing key, carries `signer`, `binding` and `prev`, and sits in a sequence" (§2). Everyday check 2 requires that `binding` name a chain act "that counts, and the key in the signature equals the signing key that act set". If the signer later rotates and leaves it out, it is "not valid" under rule 34. Its signer and any party named "as a signer" is an identity hash. Identity itself never carries `for` and finds no text.

**Text.** The words of the Terms are a Text act (type 0, payload field 0), made first. Every text string in the Terms act, socket parameters included, must be canonical or the act is "invalid" (rule 1). Before signing Terms "a client MUST show every bidirectional control of the words their route finds ... visibly" (rule 6, client conformance).

**Envelopes.** It gives the bytes: `act = [ outside, locked: bstr, signature ]`, the inside locked with XChaCha20-Poly1305, `prev` with position and running summary (rule 13), `for` at inside key 11, public or private (rule 10: private "counts only once opened"). If the Terms name a bake in `envelope`, the bake "carries no price and names nobody it is made for"; a payment "made through an agreement goes as that agreement's Terms and cMIP say" (rule 23). Anchoring, which Terms may name, is Envelopes' task 11.

**Money.** The price is in Money's form, `amount = [ unit: hash, value: uint ]`. Money never reads the Terms' price: an invoice may name the Terms in `serves` ("the act of Agreements that makes this invoice due"), a receipt names the invoice in `answers`, and "That is how a payment names the Terms it read" (rule 13). The invoice is settled only by an invoice end naming a valid receipt of "at least that amount" (rule 15); "settled in an agreement's name is never Money's alone" (rule 4). Line M3 tells a reader whether an invoice "serves Terms you assented to".

**Agreements.** Terms are type 0: `parties`, `authors`, `body`, `previous` required; price at key 22. "Terms MAY carry, in `amount`, the price ... It is held once, in the Terms: any other act that carries it counts in the agreement's name only where the cMIP that act is checked under answers it equal" (5.9.2). The Terms act is its signer's assent; Terms are complete by the completion cMIP or the default (5.4.1), never replaced (5.5.1), dissolved only through the ending condition with no open obligation not met (5.5.3). A Statement may name the receipt in `settlement` (5.9.1). Whether the obligation is met is the body cMIP's answer (task 18). Header lines A1 to A8, the price being A6.

**Development.** Every cMIP the Terms name in a socket is a specification act (type 0, kind 0), named by its act id, counted "only for the tasks its specification declares in field 2" (rule 8), and field 14 lists fields the Terms must carry or be invalid (Agreements 5.8.4). The unit of the price is a specification of kind 2. The Terms' own `spec` is the chapter name `AGREEMENTS` (rule 26). A client that has not adopted a named cMIP answers "unchecked" (rule 10) and must show "what the rule computes on a concrete example" before signing (rule 13).

### 3. Computations

**(b) Chapter names (and the root), over the file as it stands.** Recipe (Development §3): `tagged_hash("MOR/spec", content)`, `content` = deterministic CBOR of `{ 0 => 4, 9 => text }`; cuts per rule 26. The file is 332,820 bytes ending in one LF, which I removed; text = 332,819 bytes. Each `## <Layer>` line occurs exactly once (lines 170, 825, 938, 1296, 1569, 1947). The seven cuts plus six two-LF gaps sum to 332,819.

Bytes built for the Text chapter: `a2 00 04 09 79 37 8e` followed by the 14,222 UTF-8 bytes from `## Text` (`23 23 20 54 65 78 74 ...`) to `... 72 20 6f 77 6e 2e` ("r own."). SHA-256("MOR/spec") = `fe25cf169170f6c7bff8a785256639d9eb21817aa80e0276a6ca770fd04e65a9`, prefixed twice.

| Chapter | Text bytes | CBOR head | Name |
| --- | --- | --- | --- |
| frame | 32,749 | `a2000409797fed` | `a2e1d39452545400867a5018652f2b000ba5a7d9dbd717f9d937f3bfee41a867` |
| Identity | 75,096 | `a20004097a00012558` | `59c1afdd34bec43cb4b1803523e5e458588dc173b5da4d83ea919e987c7f53d0` |
| Text | 14,222 | `a200040979378e` | `96ec0bb49e163b0ea921dbd9572262bbb5dcd01b16f84e3493c88cb81a6c1bbe` |
| Envelopes | 43,875 | `a200040979ab63` | `7b8c33d9d88703ea6e531ebe98dd4e8221b980f6f931e2987df57f2f6ff2471f` |
| Money | 36,054 | `a2000409798cd6` | `87c502f50680a968aef1df9a41f3d11115cbe6f0005a04cc9f12e5e9d9209eeb` |
| Agreements | 91,911 | `a20004097a00016707` | `eb982af3df9d375b5caee7a6fe6a18508f291679ccea4ec547ca05f3a55957ab` |
| Development | 38,900 | `a20004097997f4` (i.e. `79 97f4`) | `f2c8d47dbcf4a0f80ced6dee4ca8db3cbdc170c247ae2b33024ebf7c0643d767` |
| whole document | 332,819 | `a20004097a00051413` | `90db421897a3bd6126f1458ab2cb061911d3c3cba81bd14e3a209937b806958e` |

Limits on (b):
- These are not the protocol's values: "its value waits for the frozen text" (frame §9; every part's §6). The frame's cut includes the italic head that "stays until the freeze", and `XWING` is "written here at the freeze", so every name will change.
- The canonical-text check (rules 7 to 12) passed for the whole text and each cut, but my NFC tables are Unicode 15.1; rule 13 demands "the tables of the pinned Unicode version", 17.0. I could not check with those.

**(a) Act ids.** `tagged_hash("MOR/act", outside)`.

Genesis (Identity type 0), with stand-in values: signing key scheme 1, x-only key `79be66...1798`; chain key scheme 2, key 32×`22`; commitment `tagged_hash("MOR/safety", 02 || key)` = `d033bee17fd622ee77ec876d53f04d61327bc76f82a4718a4f33f49924508ff4`; one self-hosted home `[null, "relay.example"]`; salt 16×`33`; content key 32×`44`; nonce 24×`55`; `spec` = the draft Identity name above.
- Inside: `a400582059c1afdd34bec43cb4b1803523e5e458588dc173b5da4d83ea919e987c7f53d0010004a3008201582079be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f817980182025820d033bee17fd622ee77ec876d53f04d61327bc76f82a4718a4f33f49924508ff4028182f66d72656c61792e6578616d706c650a5033333333333333333333333333333333`
- Outside: `a4025820ff194b9dfd442e61fc7b92cb9a57257953794e5734feb176fc58b413c12db1010358204c9a63fb1325e6f9aa212f3b6f497d0677020ab729a015a4160da71494147b760458185555555555555555555555555555555555555555555555550558204444444444444444444444444444444444444444444444444444444444444444`
- Act id (the identity): `da2caae2dd7264e12dda9a7947730c88e0a3d716d03c7971b3559cf888852074`

Text act "hello" by that identity (first of a sequence: `prev` `[]`, position 1, summary S(0) = 32 zero bytes; salt 16×`66`, key 32×`77`, nonce 24×`88`):
- Inside: `a700582096ec0bb49e163b0ea921dbd9572262bbb5dcd01b16f84e3493c88cb81a6c1bbe0100028004a1006568656c6c6f050106582000000000000000000000000000000000000000000000000000000000000000000a5066666666666666666666666666666666`
- Outside: `a6005820da2caae2...852074 015820da2caae2...852074 0258206825fdb2231591ceba91dce293e4c139fabf8e25245faa4910643a4fd6220f9e 0358207549f6cab0fbeb71d73d8693d97f67672754b835ad40f6525450339bdfa77581 045818 88×24 055820 77×32` (signer and binding both the genesis id)
- Act id: `5241c1f83124af03ec7db14f73579ae1f1162a0a30f837923c9a2daf649aa5ed`

Where I could not, or had to assume:
- **Final values of any act id**: `spec` is a chapter name and "its value waits for the frozen text". Mine use the draft names.
- **The lock**: "locked with the content key using XChaCha20-Poly1305 and the nonce, with no associated data" names no defining document. I assumed HChaCha20 over the first 16 nonce bytes, then IETF ChaCha20-Poly1305 with 4 zero bytes and the last 8 (my HChaCha20 passes the usual published test vector). A different construction changes the locked hash and so the id.
- **No vectors to check against**: the running-summary vectors are "given with this part's conformance vectors (§6)", not in the document; no act-id vector exists in it.
- **A Money act (invoice, receipt) cannot be built at all**: "Fields are named here by name; their keys, and the types' numbers, are the encoding's (§6)", and the type table says "the encoding's". So the payment half of question 2 has no bytes.
- **An anchored Terms act**: "what the 32 bytes of key 9 identify ... the anchoring task's" (Agreements §6) is not given.
- **Sealing**: `XWING` hash is "written here at the freeze".
- **Agreements forms**: faults are answered "under the rule of encoding 3", rules E1 to E28, which the document cites and does not contain.
- I did not sign either act; the id does not need it.

### 4. The ten sentences I understood least

1. Frame §2: "the key that signs is bound to the signer's identity chain: by the act's `binding` for every act but an act of that chain, whose key the chain act before it commits (Identity)." The genesis has no chain act before it, and the sentence does not say so.
2. Frame §6: "Task 6 is named by no field of any act: the payment cMIP is the one the rail Module of the rail paid names in its field 5, a field that is no task". The same section defines a task as "a field of an act where a cMIP plugs in", so a task with no field contradicts its definition. Tasks 1 and 3 also have no field naming a cMIP by fingerprint, though Identity §5 says "Each is a field of an act that names a cMIP by fingerprint".
3. Frame §7, Matching: "with the block of that act, which is the block whose `kind` is the act's, whose `signer` is the act's or written `to come` (then, whose `for` is the act's), and whose act finds this text by its route". I cannot tell what happens when two blocks have the same kind and signer.
4. Identity §3: "Such an entry names an act; two acts of this part naming one act so are a fork of that chain as Envelopes reads it (Envelopes, rule 15), which this part reads as normal". Envelopes says a chain "is named by its root act", yet here `chain` is an identity; I cannot see which object's chain this is.
5. Identity, home receipt check 4: "a rotation alone at its position is judged under the requirement it declares, or, if it declares none, the one in effect before it." "Alone" depends on what the verifier holds, so the audit requirement applied seems to change when a second rotation surfaces.
6. Identity §4.5: "evidence the verifier cannot judge ... would, taken as valid and taken as absent, change which rotation counts there or whether one does; evidence that does not count yet and would so change it makes the reason 'none counts yet' instead". I cannot separate "cannot judge" from "does not count yet" in practice.
7. Envelopes §5: "An anchoring may be of a commitment naming its act: a hash the act determines under the specification that defines it, so that the proof shows that what the commitment binds existed by that point, the act itself being written later". An act that does not yet exist is said to have existed by a point. Beside it, "The anchoring cMIP an act names fills task 11" sits against the frame's "An **anchoring** names a Module" and Terms naming it by a bare 32-byte identifier.
8. Agreements 5.2.6: "The specification a power's sort names in its pair (§3) is a Text act, named by its id." §3 says the pair's `spec` is "a chapter's name ... or the act id of the specification that defines the type", neither of which is a Text act's id; a power for a Money act seems never checkable.
9. Agreements 5.5.5: "one attempt is shown after the other where it meets the ending condition only by counting signatures shown after the other's acts. Two attempts ordered both ways by their signers' own lines are a fork". I cannot work the test on an example.
10. Agreements 5.10.6: "those Terms count in the holder's name, by the assent its proof holds, and count in the known parties' names toward the holder, by their words, as anchored to the anchoring those Terms name (task 18)." "Count ... toward the holder, by their words" is not a relation defined anywhere else.

Close runners-up: frame §6, "a record which decides status or money counts only alongside something the party who benefits cannot produce alone" (no rule is cited that carries it); Money rule 16, "meets rule 5's first two conditions as a payment to a rail of the payer's own naming". Also, Agreements' "### 4. The validity rules" holds rules numbered 5.n.m while its real §5 is the tasks, so "§5" is ambiguous there.

### 5. Where the text invites building what the protocol already does

1. **A home's log beside the operator's sequence.** Identity: a home receipt's "log position is a counter kept by the home", with the "Log summary: a home's signed act summarising its whole log of home receipts as a Merkle tree root" (RFC 9162, plain SHA-256). Already there: a home receipt "is an everyday act of the home's operator", and every everyday act carries "its position in the signer's sequence and the running summary of that sequence" (Envelopes rule 13), a Merkle mountain range over the same act ids. A sequence kept for receipts gives the count and the root; only its inclusion proof is missing ("not in this draft", Identity §6).
2. **`objects` chains.** Envelopes rule 14: "An act that belongs to an object's chain names, in `objects`, that chain and the act it follows in it", "Each part that defines an object defines its chain's rules". No part defines one: Text and Agreements forbid `objects`, Development has none, and every real chain uses its own payload field (routes field 1, encryption key field 1, payee pointer `previous`, Agreements `previous`), plus `prev`. Identity uses `objects` only to name an act and says "nothing of Identity turns on the fork".
3. **A bake's chain and "a transfer".** Agreements `envelope_at`: "the act of that bake's chain these Terms relied on: the bake, or a transfer". Envelopes defines no transfer and says "What binds a work to anyone, and how it is sold, is Agreements'"; and `relies_on` already holds "every act they relied on".
4. **A second line per agreement.** Agreements 5.7.1: "Every act within an agreement MUST name in `previous` its signer's previous act within the same agreement". Already there: `prev`, and "An identity may keep one sequence or several; the split is the owner's choice" (Identity §2).
5. **Two fields for "addressed to".** Money's invoice `to`: "the payer it is addressed to, an identity". Already there: the outside's key 6, "to: recipients' identity hashes (key deliveries, and acts addressed to someone)".
6. **The refund route.** Money rule 16: "A receipt the payer brings in MAY name a `refund route`: where money owed back on that payment is to be paid." Already there: the payer's own payee pointer and routing declaration ("Where a payment lands is the receiver's to say", rule 3), which the refund route bypasses ("the third does not apply to it").
7. **Sharing where an identity lives.** Envelopes §4.7: "an identity is shared with a pointer to its home, in a form that is a cMIP's". Already there: Identity's "where-it-lives form is the short form followed by `?r=` and an address hint".
8. **Two names for a unit.** Development: "A unit is a specification" of kind 2, named by "the act id of its specification"; Money names it "by the act id of the Text act that defines it". The text itself flags this ("two different acts").
9. **Three words for a media type.** Development §3: "What a bake's field 0 names is a Module; by the frame's §6, what a socket names is a cMIP; draft 12 gives it a kind of its own, kept here". Flagged as open in the text.
10. **Replies, posts and reposts.** Text rule 14 gives `to` "where it is addressed or answers someone" and `refs` for what "it responds to"; Envelopes rule 20 speaks of "a bake or a post"; a relay program states "where a reply to an act it holds is delivered". None of reply, post or repost is defined; the existing way is `refs` ("look at this") plus the inbox route.
11. **A mark of the client that made an act.** Development, kind 10: "An act MAY name the client that made it among its references". The included commentary beside it already says this "proves nothing of any act"; the existing way is `refs`, deciding nothing.
12. **A pre-commitment before the act.** Envelopes §5: anchoring "a commitment naming its act ... the act itself being written later". Already there: anchor the act id itself, or publish the act privately and go public later by "a public key delivery ... with no copy and no new fingerprint" (§4.3).
13. **Credentials (task 1).** The frame lists "Identity proofs and credentials" as a task, but no Identity act has a field for it. Already there: links (types 6 to 8), the declarations slot, and a cMIP's own act types (Development rule 18).
14. **Guarding money beside the flow, and announcing another home by an end.** Both are already covered by included commentary ("it is the vault", Money §4.1; "that is a link", Identity §4.7); I list them only as places where the warning is in place and worked on me.

**The scribe's note on the answers, nothing changed on them.** Its seven names and the whole document's tagged hash match the scribe's script byte for byte. Of what needs no choice, listed: its answer 4.2 and 5.13 meet choice 8 (tasks 1 and 3 as well as 6); 4.7 and 5.12 meet choice 3; 4.8 meets choice 5; 5.8 and 5.9 are choices 4 and 1; 5.2 (`objects` chains no part defines), 5.4 (5.7.1's `previous` beside `prev`), 5.5 (the invoice's `to` beside the outside's key 6) and 5.6 (the refund route, already listed for the header's pass) are new findings for the MOR lead, not placed; its "§5" ambiguity in Agreements (rules numbered 5.n.m under §4) is a numbering the pass did not move.

## The hashes

- Tagged, by `Spec::mir_file_hash`: `90db421897a3bd6126f1458ab2cb061911d3c3cba81bd14e3a209937b806958e` (before: `cecd3a96716f50c1296d0b82d81a2af5e3ea2fbb498797af627438e59f5ed34b`).
- Plain sha256 of `docs/mir/MIR.md`: `41fd061cdd5200e607b1c444044528208385f2c20078c356901e1992072e7d0d`.
- The seven names, by rule 26's recipe over the cuts: the frame `a2e1d394…a867`, Identity `59c1afdd…53d0`, Text `96ec0bb4…1bbe`, Envelopes `7b8c33d9…471f`, Money `87c502f5…9eeb`, Agreements `eb982af3…57ab`, Development `f2c8d47d…d767`; their values wait for the frozen text.
