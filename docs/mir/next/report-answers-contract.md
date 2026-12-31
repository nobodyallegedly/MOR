*The codemeister's report on the answers contract, 31 December 2026: a record of work and no decision.*

# The answers contract: each part's answers on one act, apart

## 1. What was read, and where the work is

- **The text**: `docs/mir/next/MIR.md` at commit `b1ea9478` (sha256 `61c8c52a…`, 1,946 lines). It is the same file on `main` where the branch was cut, at `c26ecce8`, and on `main` today, at `a99af35d`.
- **The branch**: `claude/answers-contract`. The code and its tests are commit `04f7e9be`; this report is the commit after it, the branch's head.
- **What passes**: `cargo build`; `cargo test -p mor-core`, 618 pass, 0 fail, 1 ignored (590 before); `check.py`, 767 vectors agree; `money_check.py`, 198 agree. The tests pass on the toolchain CI pins too, 1.97.0. The WebAssembly crate builds for its target. Every vector file regenerates byte for byte. No warning was added.
- **`cargo fmt`** was run on the new files and on those already formatted. `chain.rs`, `act.rs`, `lib.rs` and `tests/vectors.rs` were not, and formatting them would bury this change.

## 2. The module

An act is asked many questions: the frame's, Identity's, its own layer's. `core/src/answers.rs` is the shape of the answers. It checks no act and decides nothing.

| type | what it holds | the frame's sentence |
| --- | --- | --- |
| `Word` | the sixteen words of the list, in its order, each with the ground it takes; none can be made without it | §5: "one word of this list, given with its ground: the rule it is given under, and the acts it rests on. The list is closed" |
| `Ground`, `Rule` | the rule as the text numbers it ("Money, rule 5(b)"), the acts the check named, the reason | §5: "Every refusal states its reason." |
| `Lacking` | what *unchecked* lacked: an act, a key, a specification, a relay; the last act followed, where the verifier stopped; and two forms the frame has not, an act nobody has named (item 20) and an answer that decides nothing (item 9) | §5: "an act it does not hold or holds in part, a cMIP or a Module it does not implement, a key it was not given, a relay a rule names that it could not reach" |
| `Part`, `Specification` | whose answer it is, and whose rule | §5: "a client displays each answer marked as its layer's" |
| `Answer`, `Reach` | one word, whose it is, and how far it reaches | §5: "An answer carries one of the two qualifiers, or neither; never both." |
| `Anchoring`, `By`, `Under` | what Agreements' answers carry: the record, the party relied on, the cMIP or the default. Data for a later session; nothing computes them | §5, as anchored, per anchoring and "relied on, set aside"; "the verifier MUST name that cMIP by fingerprint" |
| `SpecificationWord` | a cMIP's or a Module's own word, with its fingerprint and the trusted party | §5: "is the Module's and is kept apart from these words"; Money, rules 9 and 10 |
| `Record` | every answer on one act: the frame's, Identity's, its own layer's, what that layer shows of the layers above, and the specifications' words | §5: "Where two layers answer of one act, each answers in its own right" |
| `Holds`, `HoldsSpecification`, `Holdings` | an act not held, held in part, or held fully; a specification not held, held, or implemented. Every part asks this one way and gives *unchecked* one ground | §3: "An act counts for a verifier only once the verifier holds it fully."; §5: "not held, not implemented and not adopted are read alike here" |
| `Names` | the parts' fingerprints, as the caller gives them | §6: "The values are fixed at the freeze" |

**Two functions on the record**, each named after its rule, and no other:

- `judged_by_its_own_rules_and_those_below`. The frame, §2: "a layer checks an act by its own rules, by those of the stacked layers below it, and by Identity's, on which everything rests; by nothing above. Of what rests on a layer above, it answers **shown**". It is the one way into the record. Each answer goes to its own part's list, and one that has no place is handed back.
- `unchecked_if_it_depends_on_unchecked`. The frame, §5: "An answer that depends on an unchecked answer is unchecked."

**What it refuses to do: fold.** No function gives one word of the act, or of one part. *Valid* is every check of every layer, "one check, not two" (§5), so an empty list is never *valid*: it says that the checks that were run find nothing. And the text does not say which word stands where one check of a part fails and another is unchecked (B8). Both answers stand, side by side. A test reads the source, and fails if `Record` gains another function.

Where the text gives no rule, the code says so under the words "Left open", listed at the module's head.

## 3. Money on the contract

**What changed in shape.** `money::rules` had its own `Word`, `Answer`, `Parts` and `Holds`. They are gone.

- `rules::check` takes the parts' names and whatever the verifier holds, and returns a list of answers.
- "not a Money act" is the one answer of that list. It was an error beside the answers.
- *Shown* now says what is shown, and that it rests on Agreements. *Unchecked* says what was lacking: the act not held, the key of one held in part, or every act past the last one followed.
- A rule is the part and its number. Written among Money's answers it reads as before: "rule 4", "the frame, §4".

**Nothing changed in answer.** `money.json` is the same bytes. `money_check.py` was not touched and agrees with all 198. Money's tests ask the same questions, and expect the same words, rules and acts.

## 4. The chain verifier

`Verifier::record(act)` is new, in `core/src/chain/record.rs`: a record for every act the verifier holds. It decides nothing. `status`, `binding_status` and `rests_on_own_attempt` answer what they answered: the three were compared, before and after, over every act of every verdict vector, 6,441 in all, and none differs. A test holds each of those records against the act's status, and `core/tests/chain_record.rs` has a scene for each row below.

| `Status` | word | the text's rule |
| --- | --- | --- |
| `Valid` | valid | Identity, rules 1 and 9, of a chain act that counts; rule 16, of an act the rotation after it kept; rule 17, *as shown*, of an act no rotation has judged yet |
| `Disputed` | not valid | rule 17, naming the rotation. **Identity's text has no such answer**: "Nothing another identity does keeps a left-out or disowned act valid", and *disputed* is "an answer of Agreements only" (the frame, §5). The ground names the variant |
| `Void` | not valid | rule 17, naming the rotation; rule 45, naming the objection |
| `Pending` | unchecked | rule 9, of a rotation that lacks receipts; rule 7, of an act bound to one; each naming the rotation. Said also of a left-out act, while what relied on it does not count yet: **the text has no such answer**, rule 17 says not valid, and the ground names the variant |
| `Invalid` | invalid, or "not an Identity act" | rules 1, 7, 8 and 56, and §3, by the check that failed. Where that check is the frame's or another layer's, the answer stands in that place: a signature that does not verify (rule 5 gives the word), no `prev` (the frame, §3), "not a Text act". Said also of an act bound to a rotation that can no longer count, where rule 7 says not valid: the ground says so |
| `NotValid` | none of Identity's | the verifier says it of a Money act alone, whose answers stand in Money's place |
| `Unknown` | unchecked | rules 7, 11, 17 and 56, each naming what is lacking. Said also of a left-out act, where it cannot be told whether anybody relied on it: **no such answer**, as under `Pending` |
| `NotCounting` | not valid | rule 30, naming the rotation that counts |
| `Scoped` | unchecked | rule 7. **The text has no such answer**: a binding names a chain act of the signer's, and this one names an act of another specification. The ground names the variant |

**What the record says and `status` does not.**

- `status` stops at the first check that fails. The record asks the frame, Identity and the act's own layer each apart. One exception: Identity is not asked of an act whose signature is not valid, since that act is nobody's.
- An act of a specification the verifier does not read is *unchecked* in its own layer (Development, rule 10), where `status` says `Valid`.
- An answer that rests on the verifier's own attempts is given *as shown*, naming the homes (Identity, §7).

**The smallest mechanical changes**, none of which decides anything:

- `Verifier::money` returns the list of answers, and the field behind it holds the parts' names.
- The last part of `standing` is a function of its own, `place`, whose every way out is the old `Status` with the text's rule beside it.
- Five checks return the act they found where they returned yes: `lost_at`, `objection_voids`, `built_on_voided`, `beyond`, `on_waiting`. Two one-line helpers go with them.
- `ActError::answer`, in `act.rs`, gives its word to an act the frame refuses before it is held. Such an act has no record.

**The browser bindings** were not touched. `status` and `bindingStatus` still return the older draft's words. No record, and no answer of Money's, reaches a page.

**Where the older code answers otherwise than the text**, seen while mapping and not changed:

- Two rotations waiting at one position are each `Pending`; rule 30 answers fork, and rule 33 names the fork for the acts bound to them.
- A rotation signed under scheme 3 counts, and an act signed under a hash as its scheme is `Unknown`; both are invalid (the frame, §3).
- Accepted: a genesis with no signing key (Identity, §3, type 0); a pair declared twice, which is "not an Identity act" (Identity, §3); types 15 and 16, "not written, and never reused"; inside field 7, the older `acks`; a Text act with one entry in `objects` that names a collective's decision (Text, rule 14: invalid).
- A version off its rule, of routes or of an encryption key, puts the act outside its format; the text says invalid (Identity and Envelopes, §3).
- Not computed: which receipts are lacking; which one attempt an answer rests on, so every home not reached is named; whether two acts of one sequence name one `prev`.

## 5. What writing the contract found

Thirty-six items, reported and not fixed. Which of them each next session needs answered stands in part 6.

### A. Words the parts use otherwise than the frame's §5 defines them

1. **Valid, of one part's checks.** The frame: *valid* "passes every check the core makes from bytes", "one check, not two". Identity says it of what it checks alone: "stays valid, however old" (rule 16), "is valid as shown" (rule 17). So does Text: "A Text act that passes is valid" (rule 14). Money asks for a receipt "valid under rules 5, 9 and 11" (rule 15). So Identity's valid can stand beside Money's not valid. For an act a part finds nothing against, the §7 of Envelopes, Money and Agreements gives no word.
2. **Valid, of what is no act.** The frame's *valid* is of an act "held fully". Agreements says it of a completion ("answers valid", 5.3.1), a power (5.5.1) and an ending condition ("answers valid or not valid of the acts put to it", 5.4.2). The same cMIPs produce "yes or no" by tasks 19 and 20, as does task 24, though a cMIP "gives its answer in the words of §5" (the frame, §6).
3. **At the keepers.** Agreements, 5.9.3: "An act that is at none of the keepers named is not shown at the keepers; an act that is at some of several but not at enough is not valid at the keepers". That is no qualifier of the frame's, and one check gives two words, by how many copies there are.
4. **Invalid, read from another act.** The frame: "the act's own bytes show that it cannot count as what it claims to be"; and, at the end, "An act is never invalid where an act the verifier does not hold could change the answer." Agreements says it after reading a second act: of a `previous` that "names a held act that is not its signer's" (5.6.1), of a pair whose `spec` is held and "is no specification" (5.1.6), of a `role` the Terms do not have (5.11.2), of Terms that do not supply what a cMIP they name declares it needs (5.9.4). So do Development, of a socket and of a Module, "since no act the verifier does not hold could make" it otherwise (rule 8; §3, Kinds), and Identity, of a key its binding did not set (rule 7). Money draws the line the other way: not valid, "since each is read from acts beyond the receipt's own bytes (the frame, §5)" (rule 5). Each reason cites the frame's §5, one its first sentence and one its last.
5. **Fork, of more than it defines.** The frame: "two held acts of one chain name the same predecessor". Two of version 1 name none (the frame's own §3, Numbered lines; Money, rule 1; Envelopes, rule 8), nor do two acts "that each carry `[]`" (Agreements, 5.7.2). Two invoice ends close one invoice (Money, rule 14). Two "that would each dissolve the agreement" name no one act before both (5.7.2). And 5.7.1 answers fork "for each of them and for every act that rests on either".
6. **Shown, for displayed.** The frame: "the acts the verifier holds establish it under the rules". The parts also say it of what counts for nothing: "is shown and decides nothing" (Identity, rule 24, whose receipt is "not valid" too), "one left out is shown, undoes nothing" (rule 44); "is not valid and is shown beside it" (Money, rule 11), "it is shown so" (rule 13), "is shown and counts for nothing" (rule 16); "Otherwise the pointer is shown" (Agreements, 5.4.4), "each changes nothing, and is shown so" (5.7.4), "is shown so beside it" (5.11.4).
7. **Shown, of an open question, and for *as shown*.** Money, §7: "shown | whether an act made for an agreement counts in its name". That is what Money leaves to Agreements (rule 4); what is shown is that the act names it. Agreements, 5.8.4, gives an order "as shown, with no keeper and no qualifier", and *as shown* is the qualifier; its §7 has "shown | a filling as shown".
8. **Not shown, where an act names it or a check fails.** The frame: "the verifier lacks nothing, the acts it holds do not establish what is asked, and no act held names it". Money, rule 11, says it "where two receipts of the payer's name different purposes". Agreements says it where an assent is lacking (5.3.1), and of a resolve that "fails otherwise" (5.7.8): a failed check, which the frame calls not valid.
9. **Unchecked, where nothing is lacking.** The frame: "the verifier lacks something it would need to answer". "An act that names as its specification an act that is no specification is unchecked to every verifier" (Envelopes, rule 15; Development, rule 10), and the act named is held. Where a Module "answers pending or unknown, the receipt is unchecked" (Money, rule 9), and the Module has answered.
10. **Which, and no word for it.** The *as shown* rows of §7 are of "every answer of which chain act is latest" (Identity), "every answer of which encryption key counts" (Envelopes) and "every answer of which payee pointer counts" (Money). That answer is an act. A qualifier stands where the word should, and none is given, though an answer is "one word of this list". Agreements' rows on *as shown*, *as anchored*, *per anchoring* and "relied on, set aside" put qualifiers in that column too.
11. **One act, a second word "as" something.** "is not valid as its creator's (Identity, rule 17), and is shown so" (Development, rule 3); "not valid as a filling" (Agreements, 5.11.2); "answered not shown as a resolve" (5.7.8); "answers not shown for it as an act of the agreement, naming this rule; the contest is shown" (5.13.1). The list has no way to say in which role an act is answered.
12. **Things that are no act.** A position (Identity, §7), a line ("shows that signer's line as unchecked before it", Agreements, 5.6.1), an entry (Money, rule 3), an obligation. The contract can word such an answer; its record is of one act, and has no place for it. And "closed" of an invoice (Money, rule 14), "read as none" of a declaration (Money, §3) and "**proven dishonest**" of a home (Identity, rule 36) are no words of the list.
13. **Checks that give no word.** "an invoice end by anyone else closes nothing" (Money, rule 14); "is ignored for every purpose", of a receipt that does not agree (Identity, rule 21); "MUST show both with its answer", of receipts in conflict (rule 35); "is not a link" (rule 53); "this part states both and no more" (Money, rule 5).
14. **A signature that does not verify.** The frame's *invalid* lists scheme 3 or a hash, and not this. Only Identity's rule 5 gives the word: "Where a check does not say what its failure means, the act is invalid." By that sentence an act of any layer that lacks its `signer` or `binding` is invalid; the lead's C10 leans to not an act.

### B. One thing, two words

15. **An act named that is no specification**: invalid (Agreements, 5.1.6), not valid ("names no rail Module", Money, rule 9), unchecked (Envelopes, rule 15; Development, rules 1 and 10). Of one receipt, two of them at once (item 13 of `report-money-rules-1.md`).
16. **`objects` where none is written**: "a Text act that carries `objects` is invalid" (Text, rule 14); "not a Development act | `objects`" (Development, §7).
17. **A rule and its row.** Agreements, 5.5.1, of an act of another layer: "a verifier MUST answer valid, naming the cMIP, or not valid". Its §7: "shown | an act of another layer made for the agreement, beside that layer's answer". Envelopes, rule 7: "answers nothing of the inner act from it". Its §7: "unchecked | the inner act of a container that failed".
18. **A cMIP that gives no answer.** Not shown: "Where the body's cMIP gives no part about obligations, the dissolution is not shown" (Agreements, 5.4.3), and "the kind's answer is not shown, naming the need" (5.9.4). Unchecked: "Where the anchoring task gives no answer, or two that contradict each other, the question is unchecked" (5.9.5).
19. **Not settled, of an unchecked receipt.** Money, rule 15: "the receipt fails a condition and the invoice is not settled". The frame, §5: "An answer that depends on an unchecked answer is unchecked." It is the lead's B7.

### C. Grounds that cannot be carried as the text states them

20. **An act nobody has named.** "naming the receipts lacking" (Identity, rules 7 and 9); "naming the assents lacking" (Agreements, 5.3.1). An act not held has an id only where an act held names it. Under a threshold, no one receipt is lacking either. The contract carries whose act it would be, and what (`Lacking::Unnamed`).
21. **Bytes and media.** "the machine or the bytes it lacks" (Development, rule 18); "Where the act or the media named is not held" (Envelopes, rule 6). The frame's list of what can be lacking has neither.
22. **A fork, or a chain.** "is unchecked, naming the fork" (Identity, rule 33): a fork has no name but its acts'. Evidence "whose signer's chain cannot be resolved" (rule 11) is held; what is lacking is somewhere in another identity's chain.
23. **An answer that is there and does not count.** Two "that contradict each other" (Agreements, 5.9.5); "an answer given against another record" (5.9.4).
24. **What *as shown* names.** It "names what it rests on: which acts" (the frame, §5). An attempt is no act: "given as shown, naming the attempt" (Identity, §7). The contract names the home. And of an absence the text does not say which acts: the last one, the line, or all that are held. The record names the latest chain act.
25. **Beside an answer.** "shows beside that answer the copies it holds, as evidence" (Agreements, 5.9.2); "the verifier says which it left out, and why" (5.4.2), a reason for each act, where a ground has one.
26. **The trusted party.** "the answer MUST name that party" (Money, rule 10), and the name has no form. The contract keeps it as the specification gives it.
27. **Per anchoring.** "given with the other anchoring named" (the frame, §5); "each record named" (Agreements, 5.9.5). The contract holds a list, which can be either.

### D. Questions the contract leaves open

28. **Which word stands where one check fails and another is unchecked** (B8). The text says it of *invalid* alone: "where a check of this part shows invalid, that is the answer whatever else the verifier cannot read" (Envelopes, §7). It comes back between two powers of one sort: "not valid, naming the cMIP or cMIPs, where none does", beside "does not implement the power's cMIP answers unchecked" (Agreements, 5.12.2).
29. **What depends on *not shown*.** The frame's sentence is of *unchecked* alone. Agreements has its own: "where it is not shown, the dissolution is not shown, with the same reason" (5.4.3). Money has none: condition (b) "is not shown, the order named as the reason" (rule 5), and the receipt has no word.
30. **Money, judged from above.** Money, §1: its acts are checked "by Envelopes', Text's, Identity's and Agreements' and by the frame"; rule 4 "takes Agreements' answer". The frame, §2: "by nothing above". The contract follows the frame, and hands such an answer back.
31. **A higher layer's answer on a lower act.** "Whether it counts there is Agreements' answer, valid or not valid" (the frame, §4), left beside the layer's own (Agreements, 5.5.1); a payee pointer can be Agreements' *disputed* (5.7.7). A record holds of the layers above what is shown, so these have no place in it. Nor is it said whose word this is: "where the act `for` names is held and is not one that begins an agreement, the act is not valid" (the frame, §4), when the act's own layer "answers only shown".
32. **Envelopes' fork on every layer's acts.** Rule 8: "two acts, of whatever layer", and "this part answers fork for it". Of an act of Money the contract takes it as Money's, under Envelopes' rule. Of an act of Identity it has no place: "An act of Identity is checked in Identity alone" (the frame, §2), and Identity "reads as normal" the same two acts (§3).
33. **A fork of a sequence.** "A verifier holding both answers **fork**", and what it means is "for a sequence, Identity (rule 17)" (the frame, §3). Rule 17 has no fork, and Identity's §7 has it for chain acts and routes. Text says that it is "a matter of the sequence, which Identity checks" (§7).
34. **Development's answers on other layers' acts.** The frame, §2: it "gives no verdict on another layer's act". Its §7: "invalid | an act naming in a socket a held cMIP that does not declare the socket's task". The contract takes such an answer as the act's own layer's, under Development's rule.
35. **Identity's answer in the others' tables.** Text, Envelopes, Money, Agreements and Development each list as theirs what Identity's rule 17 makes not valid. The record holds it once, as Identity's.
36. **One word for one purpose.** "for every purpose but reading and following the identity and its everyday acts it is unchecked" (Identity, rule 50). The record gives the first, *as shown*, and names the attempt. Which purpose a reader has, the reader knows.

## 6. Who adopts it, and how

**Identity's session** replaces:

- `chain::Status`, with `status` and `binding_status`, by answers. `Disputed`, `Scoped` and `NotValid` go, and with them the older draft's question of who relied on an act (`acknowledged`, `Judgement`).
- `identity::IdError` by words with their rule: `Shape` and `UnknownType` are "not an Identity act", `Check` is invalid. That reaches `Payload::decode`, `check_genesis`, `check_rotation_shape`, `check_everyday_shape` and `check_homeless_path_objects`. `check_witness_shape` and `check_chain_signature_shape` go with types 15 and 16.
- `chain::Stop` by the seven reasons of rule 11, as grounds; `Quorum`, `LinkSeen` and `SuccessionSeen`, which have words of their own.
- `sig::Verdict::Unknown`, since "no act is unchecked for its scheme" (the frame, §3).
- In `chain/record.rs`: `Found`, `refused`, `outside_its_format`, `older_pointers` and the two tables of the older readers' sentences. They only translate.

It then names the receipts lacking by home, and the one attempt an answer rests on. `rests_on_own_attempt` becomes `Reach::AsShown`. It needs items 10, 20, 24, 33 and 36.

**Agreements' session**, under its two warnings ("This version of agreements is not to be used bare. Big warning needs to be placed on it."; "If agreements it’s always a cMIP"), replaces in `agreements_new`:

- `check::Verdict`, `check::Answer`, `Rejected` and `Finding`: `Rejected` is "not an Agreements act", `Unopened` is unchecked for want of the key.
- `grammar::answer`: `Word`, `Answer`, `Qualifier`, `Said`, `SaidBy` and `CmipNamed`, by `Word`, `Answer`, `Reach` and `Under`. The mark `disputed` becomes a word that names both sides. `TaskYes` and `TaskNo` are a cMIP's own (item 2). `PerPlace` and `PerClock` have nothing left to answer to.
- `grammar::held::Held` by `Holdings`; `grammar::sockets::Out` and `grammar::layers::PlaceSays` by what the cMIP or the Module answers, apart.

It fills `Reach::AsAnchored`, `per_anchoring`, `relied_on_set_aside` and `Under`. It needs items 2, 3, 11, 18, 25, 27, 28 and 31.

**Text, Envelopes and Development** have no session named. Theirs are `text::NotATextAct`, `envelopes::EnvError`, and `development::NoSpecification` and `Judged`.

**Money's next rules session can now**:

- read any act through `Holdings`, and answer *unchecked* of an invoice, a pointer, a chain act or a receipt not held, with one ground (rules 5, 13, 14 and 16);
- read the answers of the act it names from that act's `Record`, each part's apart, with no change to the contract;
- answer *shown* of `serves`, and of `for` on a receipt and an invoice end (rules 4 and 8);
- keep the rail Module's word apart, with its fingerprint and trusted party, and name it in the answer that rests on it (rules 9 and 10);
- answer *unchecked* for "everything that rests on it" (rule 6), by the frame's sentence;
- give *settled* and *not settled*, *as shown* (rule 15).

It needs items 19, 28, 29 and 30 answered first.
