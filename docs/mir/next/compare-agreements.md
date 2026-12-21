# Comparison: the Agreements chapter, CURRENT against NEW

*A reviewer's record of work, not a decision. CURRENT is `docs/mir/MIR.md`, lines 1616 to 2003. NEW is `docs/mir/next/MIR.md`, lines 1083 to 1418 (Agreements) with lines 1 to 262 (the frame). DATA is `docs/mir/next/agreements-data.md`. Quotations are exact; "C" is CURRENT, "N" is NEW. No rewrite is proposed; only differences are named.*

**What to read first.** NEW keeps the numbers but often moves a subject to another number (5.2, 5.4.3/5.4.5, 5.6.3, 5.8.6, 5.10.6/5.10.7, 5.12.2 to 5.12.9, 5.13.2 to 5.13.4). A citation by number from another chapter, the vectors or the tools then points at a different rule. NEW also drops CURRENT's Terms and Statement CDDL maps, so it writes none of the payload keys. It changes several byte forms (section 2), and it reverses three CURRENT rules: the fallback signature by all of an agreement's signers, the signer's own resolve of a line fork, and `content` on a contest.

## 1. Every guarantee, by number

The heading line of CURRENT names the numbers "draft 26 no longer gives": "§3.5; 5.4.2, 5.4.4, 5.5.2(b) and (f), 5.5.6, 5.6.2, 5.10.4, 5.10.5, 5.11 and 5.12.8; case 4". DATA's list of numbers not written leaves out **5.5.6**, **5.5.2(b)**, **5.5.2(f)**, "§3.5" and "case 4". NEW writes "Not written, and never reused" for 5.4.2, 5.4.4, 5.6.2, 5.10.4 and 5.10.5, 5.11 and 5.12.8. All of these are also not given in CURRENT. NEW **does not name 5.5.6** anywhere. It **gives 5.5.2(b) again**, with a new subject. It writes no letter (f) and no cases at all.

| number | CURRENT decides | NEW decides | verdict |
| --- | --- | --- | --- |
| 5.1.1 | Terms MAY name an agreement as a party and MAY carry `for`. "Whether Terms carrying `for` are that agreement's is answered by the cMIP in their `completion` socket (task 19)". | "An agreement is a party wherever a party can be"; "an agreement signs nothing, and a verifier MUST read its assent, its filling, its contest and its Terms as acts carrying `for`". Terms carrying `for` "count as its Terms where a power of that agreement's own Terms, of sort the pair naming this part and type 0, answers valid of them". | **changed**: the deciding socket moves from completion (task 19) to a power (task 20). This contradicts N's own Kinds of value: "A pair whose `spec` is this part's own name is not an Agreements act … never the pair" (see §6). |
| 5.1.2 | An agreement signs through a power, read only from its own Terms. "Where x's Terms give no such power, x signs by every one of its signers: one act by each of them". Also "Which acts are one signing" (E24), "One level", and "until then x is **not shown** as having signed". Followed by the paragraph "An agreement has no vault, no routing declaration and no rotation … The core specifies no single way." | The power is read from the agreement's own Terms. With no power of the sort: "not valid, naming the Terms". Unchecked where the Terms or the cMIP is lacking. "the delegate who signed it is bound by nothing of this part for it". | **changed**: the fallback "signs by every one of its signers" is **dropped**, and with it "one signing" (E24) and the not-shown answer. N drops the "One level" MUST NOT, which 5.1.1 restates in part. N drops the vault/routing paragraph that Money (C line 1508) cites as "Agreements, 5.1". |
| 5.2.1 | "The `body`, every piece in `relies_on`, and every cMIP named anywhere in a Terms act MUST be named by fingerprint." Its fault is invalid (cases 2 and 3). | "The words are a Text act, first." A held non-Text `body`: "not valid"; not held: unchecked. | **changed**: the subject is C 5.2.2's. C's fingerprint rule is now carried by the bytes (`cmip: hash`, `words: hash`, `relies_on: [+ hash]`), so its fault becomes "not an Agreements act". C's invalid becomes N's not valid. |
| 5.2.2 | The words are a Text act. Terms naming a held non-Text act are "**invalid**"; "they do not read the words". | "What the body's cMIP answers": the obligations part, met/not met; unchecked without the cMIP. | **changed**: new subject, drawn from task 18 and C 5.5.3. C's 5.2.2 subject is now N 5.2.1. Text (C line 1038) cites "Agreements, 5.2.2" for "the words the Terms' route finds". |
| 5.2.3 | Anything referred to "in another way is not part of those Terms". "An entry of `relies_on` that is not a fingerprint is not read, is no knot, and does not make the Terms invalid; a verifier names each entry it did not read." | `relies_on` names every other act used. Each naming is a knot and the authors' reliance. An entry not held makes what rests on it unchecked, "and the Terms are not thereby not valid". | **changed**: the "not read" entry is gone, because `relies_on` is now `[+ hash]`, and a non-hash entry is not an act. The duty to name unread entries is dropped. |
| 5.2.4 | "Every act finds its text": by `body`, or for a Statement through its Terms. Fault "**invalid**"; not held, unchecked. | "An assent rests on the words": through `terms` and `body` (rule 5.12.6). A disowned Text act goes to 5.12.10. Client conformance: Text, rule 6. | **changed**: C's subject moves to N §3 "The route to a text", where the answer is "not valid" rather than invalid. N 5.2.4 is new. |
| 5.2.5 | "Words not held": unchecked, "with a note of what is lacking". Words left out or disowned by a rotation are unchecked, or disputed under 5.12.10. | "The words change no answer": only a field counts. Client conformance: "MUST NOT read a party, a power, a keeper, a record, an ending condition or a price from the words where the field is absent". | **changed**: new subject. C's content is scattered into N 5.2.1 (unchecked) and N 5.2.4 (5.12.10). The note "of what is lacking" is dropped. |
| 5.2.6 | The pair's specification is "named as Development names every specification". Held and no specification: "**invalid**" (case 2). Not held: "**unchecked** as to it". | The power is for every held act whose `spec` and `type` equal the pair's, carrying `for` to this agreement. With no such act held: "the power has answered nothing … as shown". | **changed**: the invalid case for a held non-specification is **dropped**. "unchecked" becomes "shown". The match now requires `for` to name this agreement, which C wrote in the `powers` row and not in the rule. |
| 5.3.1 | `authors` names only parties named as signers, and its faults are "invalid". Also: "so are Terms whose signer is not one of the parties they name as signers". The signer is the first author, whether listed or not. For `for`: the completion's cMIP answers. | The signer is an author and a known party, "whether or not `authors` lists its position". The publishing act is its assent. `authors` faults are invalid. With `for`: "their author is the agreement … their signer is its delegate, a party only where `parties` names it". | **changed**: the invalid for "signer is not one of the parties they name as signers" is **dropped** (see §6 on 5.4.5's "the signer of the Terms among them"). For `for`, a delegate replaces the completion's answer. |
| 5.4.1 | Complete when the `completion` cMIP answers valid. Default: an assent in every signer-party's name, an agreement party not counted. If one is lacking: "**not shown** … never **not valid**". The default does not reach Terms with `for`. | The same default, written out. With `for`, "an empty socket asks nothing of this part beyond rule 5.1.1". Added: "Until Terms are complete, a verifier MUST answer not shown … for every question under them but the completion itself and a counter signature … and the agreement is neither dissolved nor not dissolved." | **changed**: the blanket not-shown before completion is **added**. N writes no "never not valid". |
| 5.4.2 | not given | "Not written, and never reused." | same |
| 5.4.3 | "What an assent counts for": only while the Terms are complete and not dissolved. An unknown party's assent is read as 5.10.6 says. | "The counter signature": it cancels every assent its signer made to the Terms that "lies before it in the signer's own line". It counts where shown after that assent with no completion shown before it. Where no order is shown against the completing assent, "the two are a fork … and the Terms are not complete". | **changed** (the number swaps subject with 5.4.5). The rule itself also differs from C 5.4.5; see that row. |
| 5.4.4 | not given | "Not written, and never reused." | same |
| 5.4.5 | "What a counter signature cancels": "that assent, and no one else's", either its signer's own or one "made in the same party's name". "It cancels only where it is not shown after the assents that complete the Terms". With no order shown, it therefore cancels. | "In whose name an assent counts". Also: "The known parties of Terms are the parties `parties` names as signers, the signer of the Terms among them, and no one else". | **changed**: new subject. C's counter-signature rule (now N 5.4.3) differs in three ways. It cancels every earlier assent of its signer, where C cancelled one assent. "in the same party's name" is dropped. No order shown is now a fork, where C let the counter signature cancel. The new known-party definition excludes agreements (C §2 included them). |
| 5.5.1 | "No versions": Terms are never replaced; the verifier "MUST NOT read any act as changing the Terms … or as making one agreement go on as another". | "Dissolved, or not dissolved": computed under 5.5.2 to 5.5.5. Not dissolved is given as shown, naming keepers, or as anchored. | **changed**: new subject. C's "no versions" moves to N §2 "Agreement" and the end of 5.5.4 ("No act of this part names a root as continued"). |
| 5.5.2 | The condition answers valid or not valid. (a) what it is given, and what is left out: acts not at the where, a stopped tip, acts not anchored. (c) not valid, with its ground. (d) valid: "nothing more is asked of the ending's signatures". (e) the default, every known party, "A party named as an agreement is among them", and "not shown" where one is lacking. (g) unchecked. (b) and (f) not given. Stated cost. | (a) one answer. (b) the acts put to it. (c) "a cMIP MAY answer valid on what it reads from the record … with no act of a party". (d) unchecked. (e) the default, each party "by its own key or, for a party that is an agreement, by an act counting in its name". "the ending condition met is not yet dissolved". Stated cost, reworded. | **changed**: the letters are **re-lettered**, and **(b), never to be reused, is given again**. C (c) "not valid" and C (d) "valid" no longer have letters. C (a)'s list of acts left out is dropped here. C (e)'s "not shown … never not valid" is dropped. C's "These rules name no Statement kind that would dissolve an agreement" is dropped. |
| 5.5.3 | Dissolved once the condition is valid and "no open obligation under it is not met or disputed". The ground for not dissolved is "an open obligation is not met". A body with no obligations part: not shown. Disputed: both named, "as shown". "Where a dissolution stands" is defined. Answers of absence: "as shown, naming how many keepers". | Dissolved only where the condition is met and every obligation is met. A disputed obligation makes the dissolution disputed. Unchecked follows unchecked; not shown follows not shown. Added: "a filling whose obligations are met is owed nothing, and is no party to the dissolving." | **changed**: "Where a dissolution stands" is **dropped**, though C 5.6.4 and A3 rely on it. The "as shown" on disputed is dropped. The case of a body giving no obligations part is dropped. |
| 5.5.4 | The closing pointer dissolves only where its signatures meet the named ending condition. "its signers are the parties those Terms name as signers or as agreements, never a filling". "It counts once those Terms are complete". It counts wherever kept. | The same core claim. The verifier MUST put those Terms and their assents to the named condition, wherever kept. Added: "a keeper that no longer relays does not stop it"; "Once an agreement is dissolved, no act within it counts for anything new: its spots take no filling"; "No act of this part names a root as continued". | **changed**: "never a filling" and "once those Terms are complete" are no longer stated here (completion follows from N 5.4.1). The after-dissolution sentences are added. |
| 5.5.5 | The first proven is official. Anchored: counted only once anchored, ordered by the record. "Two anchored at the same point are the anchoring's to order; where it cannot, the anchoring task's". Unanchored: B is after A by counted signatures. "Two attempts ordered both ways by their signers' own lines are a fork". Unproven: fork. Missing act: unchecked. | Anchored: "the one anchored first dissolves, and the other, shown, counts for nothing; they are no fork". Unanchored: by knots alone; with no order, a fork, "and the agreement is not dissolved". | **changed**: three C sentences are **dropped**: same-point anchoring, ordered both ways, and B after A by signatures. The missing-act unchecked moves to N 5.12.9. |
| 5.6.1 | (a) signed in their own name. (b) `for` names an agreement "whose Terms carry their own assent, counted in their name, as a known party of them"; complete and not dissolved; a power answers valid. The act counts in the signer's name, and no power means not valid. (c) "the act would dissolve an agreement of which they are a known party … counts in their name as that". | (a) "A Statement carrying no `for` counts in its signer's name". (b) An act carrying `for` "counts in the agreement's name where the power … answers valid"; the other layer's answer stays beside it. Two acts of another layer: the cMIP chooses. | **changed**: C (b)'s condition that the signer is an assenting known party is **dropped**, so a delegate need not be a party. N counts in the agreement's name, where C counted in the signer's. **(c) is dropped**. |
| 5.6.2 | not given | "Not written, and never reused." | same |
| 5.6.3 | An act with no `for` is in its signer's name only. An act with `for` counts only as 5.6.1(b) says. "A party cannot later delegate to another within an agreement they are in … a mandate". | "A power binds those who wrote it": given by the known parties and binding the agreement. "An assent that fills an unknown party spot gives no power". "No one acts in a person's name". | **changed**: new subject (C 5.10.7's "a filling gives no power" plus the frame's §4). C's no-later-delegation now sits only in the frame's §4 stated cost. N §2 adds "Delegate". |
| 5.6.4 | An act through the power of a dissolved agreement counts if made before the dissolution, "the dissolution stands where 5.5.3 says", as shown. Shown after: not valid. "Where nothing shows their order, it is **not shown**". Anchored: as anchored, and an act not anchored is not shown. | Counts only where not shown after the dissolution. "where no order is shown … the two are a fork". **Added**: "A power ends as its own cMIP answers … an act made under a power its cMIP answers ended is not valid … Nothing else ends a power". Anchored: ordered by the record. | **changed**: no order is now a fork, where C answered not shown. The power ending is **added**. |
| 5.7.1 | `previous` names the previous act in the same agreement. A line starts afresh in each agreement, "whatever that signer made within an agreement its closing pointer names". A wrong `previous` is invalid. "Where `previous` names nothing the verifier holds … the act counts, and the verifier shows that signer's line as **unchecked** before it." | The same, plus: "A Terms act … carries `[]`; Terms carrying anything else are not valid". Not held: "the line before it is unchecked, and every answer that rests on the order … is unchecked". | **changed**: C's "the act counts" with an unheld `previous` is **dropped**. The Terms `[]` rule is **added**; §3's Invalid list calls the same fault "invalid" (see §6). The closing-pointer clause is dropped. |
| 5.7.2 | Two acts naming the same `previous` are a fork. An act not at the where makes no fork, and an unreachable keeper leaves it unchecked. "MUST NOT choose". "Where the two acts are assents, neither counts toward the ending condition … nor for the completion … until that signer's line is resolved, by a resolve in it". | Fork, for both and what rests on either. "Neither a fork of a signer's own line nor a change of the signer's keys releases it from Terms that are complete". | **changed**: the assent sentence and the resolve "in it" are **dropped**. The keeper sentences move to N 5.8.2. The no-release rule is **added**. |
| 5.8.1 | A keeper is a relay that "gives no order and vouches for nothing". *Stated cost:* unreachable keepers make answers unchecked for good. | The keeper is a relay in the role; "reads nothing a keeper states that is not signed". Added: "A relay that keeps a signed, ordered record … offers a service above this part, named by a cMIP." | **changed**: the stated cost moves to N 5.8.3 with new wording ("can never be dissolved"). The service sentence is added. |
| 5.8.2 | An act counts where it is "at the where", at as many keepers as 5.8.3 asks. A copy elsewhere "is evidence a reader may show". An act of another layer made for the agreement "counts in the agreement's name only where it is at the where the Terms state". | An act counts "only as fetched from the keepers the keepers' socket requires". From elsewhere it "is shown and counts for nothing … makes no fork, and stops nothing". An unreachable keeper gives unchecked, naming it. "an act of another layer made for the agreement is read where that layer finds it, and the power's cMIP decides". | **changed**: acts of another layer are **no longer bound to the keepers**. |
| 5.8.3 | The socket says how many keepers. "An act that is at none of the keepers named … is **not shown** at the where … **not valid** is for an act at some of several keepers". An unreachable keeper gives unchecked, with acts shown as evidence. | The socket answers. Answers name how many keepers and which, with an example. Stated cost: one keeper makes the Terms unreadable for good. | **changed**: C's distinction between not shown (at none) and not valid (at too few) is **dropped**. The evidence beside unchecked is dropped. |
| 5.8.4 | Terms not supplying what a cMIP declares it needs are "**invalid** (case 7)". The need may depend on parameters. It is read from field 14. Without the cMIP: unchecked. | "the Terms are not valid, naming the need and the cMIP". A kind's need: not shown. Added: "A cMIP the Terms plug in MUST NOT lean on a record the Terms do not name: a verifier MUST ignore an answer … and answer unchecked". | **changed**: invalid becomes **not valid**, though Development (C line 2217) says "invalid as Agreements says". The ignore/unchecked rule is added from C 5.8.6, with another answer. "A part of the words" is added as a need. |
| 5.8.5 | Counts only once anchored. "not yet anchored" gives not shown. The Terms are "provisional" until anchored; an obligation under them is not shown. Acts made while provisional count "from the later of its own anchoring and theirs". A filling uses its own Terms' anchoring. No answer from the anchoring, or two that contradict: unchecked. | Counts only once anchored (task 11). "not yet anchored". Every reader uses the record, as anchored. "Where the Terms name no record … no condition that would read a record can be met". | **changed**: "provisional", "the later of its own anchoring and theirs", the filling's own anchoring, and "two that contradict … **unchecked**" are **dropped**. |
| 5.8.6 | "No stated anchoring, no condition on one": such a condition is "**invalid** (case 8)". Terms anchored late are provisional, not refused. | "Per anchoring": answers spanning two records, or an act anchored to a record not named, are given "per anchoring, each record named", and the verifier "MUST NOT order one record's point against another's". Keepers and record together: both rules hold. | **changed**: new subject. C's rule is now N 5.8.4/5.8.5 with not valid or unchecked. Per anchoring is defined for the first time (C named the qualifier in §2 but no rule gave it). |
| 5.9.1 | `settlement` names the receipt (Money, rule 11). "A payment takes its place in order through the anchored Statement that names its receipt". A payment the agreement makes is placed the same way. | A knot only. Settling is Money's (rule 15), meeting is task 18's. "A Statement whose `settlement` names a held act that is no receipt is not valid"; not held: unchecked. Ground: the anchored Statement, or "the invoice end or the receipt, ordered by knots". | **changed**: the not valid and unchecked are **added**. The payout sentence is dropped. The unanchored ground is added (from task 18). |
| 5.9.2 | `amount` is optional and pointed to Money's sockets. "It is held once, in the Terms: any other act that carries it counts in the agreement's name only where the cMIP that act is checked under answers it equal." | "a verifier compares it with nothing". Met from a receipt is the body's cMIP's, which MAY answer met without an invoice end. | **changed**: C's "answers it equal" condition is **dropped**. |
| 5.10.1 | A role MUST name its spot socket by fingerprint. Its parameters are read only by its cMIP. | The same, plus "A role whose map holds no spot socket is invalid: the Terms count for nothing", and unchecked without the cMIP. | same (unchecked made explicit) |
| 5.10.2 | Filled when the cMIP names a signer or an agreement "on the strength of a proof". "A filling rests on an act of its holder's own, the spot's cMIP naming which", and "an assent that fills a spot names the role's position". It is read from the Terms the proof names. "An assent that fills a spot, with no order shown against the acts that would dissolve the agreement, is read as a filling, **as shown**." | "A spot is filled by an assent whose `role` names the role's position … where the spot's cMIP answers valid". A bad `role` is invalid. "Where a spot holds one filling and two assents fill it with no order shown between them, they are a fork". | **changed**: a filling must now be an assent. C's "read as a filling, as shown" is **dropped**. The fork of two fillings and the invalid `role` are **added**. |
| 5.10.3 | "Each signer or agreement that fills a spot is a party in it from then on; filling it counts in no other party's name". | "Two classes": known parties and fillings' holders. Nothing after the proof reaches a filling. "A verifier MUST answer not valid, naming this rule, for any act that would, by the known parties' signatures alone, change what a filling counts for." | **changed**: new subject (C 5.10.6's protection, with a new answer). "a party in it from then on" is contradicted by N 5.10.6, "nothing of this part names it a party". |
| 5.10.4, 5.10.5 | not given | "Not written, and never reused." | same |
| 5.10.6 | "Nothing that follows reaches a filling": no new agreement, pointer, dissolving act or fork reaches it. The holder has no say in the dissolution. Unreachable keeper: unchecked, with evidence. | "Obligations to fillings": met or not met as anchored; while unmet, not dissolved; "once every obligation to and from a filling is met, the filling's tie to the agreement is at an end". A spot opens new obligations. | **changed**: new subject. C's content is now N 5.10.3. |
| 5.10.7 | "What a filling has": exactly what its proof's Terms give. "A filling gives no power". "A verifier MUST name, with each filling, the Terms its proof names, and each later act that changes what it has". | "A filling's proof": "a filling whose proof names Terms other than those its `terms` names is not valid". Keepers apply. "No client duty is written for keeping a filling's proof." | **changed**: C's MUST name with each filling is **dropped**. No power moves to N 5.6.3. The not valid is **added**. |
| 5.11 | not given | "Not written, and its numbers are never reused." | same |
| 5.12.1 | "A fork is a fork": neither act takes effect until resolved. "MUST NOT choose". | "What a fork is in this part": acts that each would change the same thing, with no order shown. Five cases: two dissolutions, a counter signature against the completing assent, two fillings of a one-filling spot, an act for the agreement against the dissolution, and a line fork. Anchored acts are no fork. | **changed**: three fork cases are **added**. The "neither takes effect" content moves to N 5.12.2. |
| 5.12.2 | "Which forks": as §2, two kinds. "Only one act may follow each act of a line". Two with no `previous` are a fork with no shared act. An act not at the where is no tip. | "Neither takes effect": answer fork for both and what rests on either. "MUST NOT choose … by their signers, their keepers, the order in which it fetched them". | **changed** (C 5.12.3's subject). C's "three or more such acts are one fork" (§2) is **dropped**; N speaks only of "both acts". |
| 5.12.3 | "Both tips stop". Show both tips and what is built on them. "A fork of a signer's line made after the acts that meet an agreement's ending condition does not reach back", otherwise not shown. | "The resolve": counts "only where such a power's cMIP answers valid"; "where the Terms give no power of that sort, no resolve counts, and the fork stays until the agreement is dissolved". Nothing to resolve: not shown. Two rival resolves are a fork. | **changed** (C 5.12.4's subject). **A line fork resolved by its own signer, with no power, is dropped.** "Does not reach back" is **dropped**. Rival resolves are added. |
| 5.12.4 | "The resolve": names every tip; for a line, it is an act of that line signed by that signer, or made through a power; for dissolutions, only through a power. Shown, plus valid for the power. "After a line's fork is resolved", the next act MAY name either. | "Relied on, set aside": the act `continues` names takes effect "from the resolve on", the other is set aside, and the relied-upon act is shown "relied on, set aside … it is not disputed". | **changed** (C 5.12.6's qualifier). C's "after a line's fork is resolved" sentences are **dropped**. |
| 5.12.5 | "A power to resolve": the resolve stands in its signer's line. "A power cannot resolve a fork of the assent it rests on: only that assent's signer can". Report it with the power. | "What the power answers": who may sign, which act continues. "no default fills an empty `powers`". | **changed**: "only that assent's signer can" and the reporting duty are **dropped**. |
| 5.12.6 | "What others relied on stands": an act by a non-signer of the branch that rests on it "stands: it has the effect these rules gave it, or would have given it had that tip stood alone", shown as relied on, set aside. "rests on" means `terms`, `for`, `relies_on`, or made within or for an agreement of that branch. | "Resting on an act": names it in `terms`, `previous`, `relies_on`, `settlement`, `resolves`, `continues`, `closing_pointer`, `bake_at`, `for`, or a filling's proof. Reliance only by one's own act. | **changed**: the protection that the relying act **stands is dropped** (N 5.12.4 only qualifies it, and "nothing of this part settles what follows"). "Rests on" now includes `previous` and more, and "made within or for an agreement of that branch" is dropped. |
| 5.12.7 | "A resolve that resolves nothing" is an act like any other, "may itself be a tip". Nothing to resolve gives not shown. A third act after the shared act. | "Order, and the record": a record orders; otherwise knots alone, "MUST NOT order them by a keeper's word, by the position … or by any record the Terms do not name". | **changed**: new subject. C's content is partly in N 5.12.3; "may itself be a tip" and the "third act" are **dropped**. |
| 5.12.8 | not given | "Not written, and never reused." | same |
| 5.12.9 | "A client's duty" (client conformance): MUST NOT show a tip as resolved. | "A missing act": unchecked, "a missing act never makes a fork, and never resolves one". | **changed**: **the client duty is dropped**. N's content comes from C 5.13.3's "A missing act". |
| 5.12.10 | Disputed: a disowned act, or a payee pointer paid, on which another party's act rests (including a receipt's `paid`), is disputed "as shown". Both names. "Identity's answer, not valid, stands beside it". "An obligation whose payment landed on a pointer its payee disowned is disputed". | Disputed for it and what rests on it, both named. With no reliance: not valid as Identity says. "A dispute locks nothing silently". Settling is the cMIPs'. | **changed**: "as shown", the side-by-side Identity answer, and the obligation-on-disowned-pointer sentence are **dropped**. "rests on" now follows N 5.12.6, without a receipt's `paid`. |
| 5.13.1 | Knot fields include "the frame's `prev` and `refs`, and any other". "An agreement's dissolution does not change what these rules read an act made within it before the dissolution as having done". | The fields include `bake` and the words, but not `prev` or `refs`. "never in `content` or in the words alone". | **changed**: `prev`/`refs` and the dissolution sentence are **dropped**. |
| 5.13.2 | "An act names what it relied on": `relies_on` against `closing_pointer`; "An assent agrees to what the Terms' own bytes hold … not to what `relies_on` names"; the payment chain receipt → invoice → act → Terms (cited by Money, rule 13). | "The questions this part answers by 'shown after'": six questions "and no other". | **changed**: new subject. "An assent agrees to what the Terms' own bytes hold" and the payment chain are **dropped**. The rest moves to N 5.13.4. |
| 5.13.3 | "Act B after act A": the one reading of shown after; an anchoring does not place one act after another; "A missing act" gives unchecked. | "Holding from the baker": `bake_at` traces back to the bake; shown or not shown; "It is a trace and no right". | **changed**: wholly new subject. C's content moves to the frame's §3 Order and N 5.12.9. |
| 5.13.4 | "Order from naming"; "After the ending, from naming": counted against the acts that meet the condition. | "Reliance is a field": `relies_on` is reliance; a filling's proof is its holder's reliance. | **changed**: C's "after the ending, from naming" is **dropped**. |
| 5.14.1 | A contest is made within any agreement, "whether the agreement is dissolved or not", and is shown. It counts where its maker is a known party or "holds a filling … that the spot's cMIP answers valid"; without the cMIP, unchecked. Its effect is a kind's or a power of sort `contest`. | It counts from a known party, or "a filling's holder whose filling counts and whose own obligations under it the body's cMIP answers met". "changes no answer … locks nothing, and dissolves nothing". | **changed**: a filling's standing now **requires its own obligations met**. "dissolved or not" is **dropped**, which may conflict with N 5.5.4 ("no act within it counts for anything new"). Unchecked without the cMIP and the `contest` power are dropped. |
| one fault, one rule; cases 1 to 9 | A fixed order of faults (cases 1, 2, 3, 5 to 9). | Absent: N has a Not an act / Invalid / Not read list and a closing list of answers. | **dropped** |
| E24 "One signing of an agreement" | A byte rule matching signatures. | Absent. | **dropped** |

## 2. Formats, field by field

### Terms (CURRENT table and CDDL = DATA table)

| field | C (key, required, value) | N | verdict |
| --- | --- | --- | --- |
| `parties` | key 2, yes, `[+ party]` | yes, `[+ party]` | present. **Key not written in N.** |
| `authors` | key 3, yes, `[+ uint]` | yes, `authors` | present; key not written |
| `body` | key 4, yes, `body = [ words: any, socket ]` | yes, `body = [ words: hash, socket ]` | **byte form changed**: `any` becomes `hash` |
| `relies_on` | key 5, "if anything else is used", `[+ any]`; a non-fingerprint entry is "not read" | "where anything else is used", `[+ hash]` | **byte form changed**: a non-hash entry is now not an Agreements act. Read-by adds 5.12. |
| `closing_pointer` | key 21, no, `[+ hash]` | no, `[+ hash]` | present. N §6 calls its key "open: the codemeister", though C fixes 21. |
| `completion` | key 6, no, socket | no, `socket` | present |
| `powers` | key 7, no, `[+ power]`; "A power may name whether its holder may end it" | no; "A power may name, in its parameters, whether and how it ends (rule 5.6.4)" | value description changed (ending moves to the cMIP). C's "Of two acts of another layer … no rule chooses" moves to N 5.6.1. |
| `keeper` | key 8 `[+ hash]`, and a separate key 20 socket "only beside key 8" | one row: "one keeper or several … and beside them the keepers' socket … Not a socket itself; its form is the encoding's (§6)" | **merged and made open**: N writes neither the key nor the form, and §6 lists "The form of `keeper` with the keepers' socket beside it … (open: the codemeister)". |
| keepers' socket | key 20 | key "open" (N §6) | key dropped |
| `anchoring` | key 9, `hash` | "at key 9" | present, the same key |
| `bake` | key 11, `hash`, "the act id of the bake" | `hash`, "(Envelopes, type 0)" | present; key not written |
| `bake_at` | key 12, "exactly when `bake` is present": "the act of that bake's chain these Terms relied on" | "exactly where": "the act these Terms rely on for holding from the baker … the bake itself, or earlier Terms about it" | **value description changed**: an act of the bake's chain becomes the bake or earlier Terms |
| `condition` | key 13, socket; "Empty means the default, the signature of every known party" | `socket`; "the default of rule 5.5.2" | present |
| `amount` | key 22, `amount = [ unit: hash, value: uint ]` (Money, §2) | "an `amount`" (Money, §3) | present; the key is called "open" in §6; the form is the same by Money's reference |
| `previous` | key 19, yes, `[] / [hash]` | yes, `[]` required on Terms | **value narrowed**: anything other than `[]` is "not valid" (5.7.1), or "invalid" (§3 list) |
| `for` | the inside's key 11 | the inside's key 11 | same |
| retired keys | "0, 1, 10, 14, 15, 16, 17, 18": a retired key "is not an Agreements act (E4)" | none listed; "No other field is written" | the **list of retired keys is dropped** |
| Presence (E19) | `bake_at` with `bake`, key 20 with key 8, "A `keeper` present and holding no keeper, a bare `hash` in key 8" | N's not-an-act list has no entry for `bake_at` without `bake`, or for the socket without `keeper` | partly **dropped** (unless "a missing … key" covers it) |

### Statement

| field | C | N | verdict |
| --- | --- | --- | --- |
| `terms` | key 1, yes, hash | yes, hash; read by "every subsection" | present; key not written |
| `kind` | key 2, `kind = 0/1/2/3/[ cmip: hash, params: any ]` | `kind = 0/1/2/3/socket` | the bytes are the same (N's socket is `[hash, any]`) |
| `content` | key 3, "left out for an assent, a counter signature and a resolve, and is optional, any value, for a contest"; CDDL "never for 0, 1 or 3" | "the four words of `kind` require none, and a Statement of one of them that carries `content` is not an Agreements act" | **changed**: a contest (kind 2) with `content` was accepted and is now not an act |
| `role` | key 12, `uint`, "only in kind 0, an assent"; on another kind, not an act | `uint`, "in an assent that fills a spot" | N's not-an-act list leaves out "`role` on a Statement of another kind" |
| `previous` | key 6 | present | key not written |
| `relies_on` | key 8, `[+ any]` | `[+ hash]` | **byte form changed** |
| `settlement` | key 9, hash | hash; a held non-receipt is not valid | present; answer added |
| `resolves` | key 10, `[+ hash]`, "the list of the tips' ids" | `[+ hash]`, "the acts of a fork it resolves" | present |
| `continues` | key 11, hash | hash | present |
| `for` | the inside's key 11 (payload key 4 retired) | the inside's key 11 | same; N does not say that payload key 4 is retired |
| retired keys | "0, 5, 7; and 4" | none listed | **dropped** |
| `objects` | "An act of this part MUST NOT carry `objects`: one that does is not an Agreements act (E3)" | "An act of this part carries `objects`, `refs`, `hint`, `for` and `to` as the frame gives them" | **changed**: `objects` is now allowed |

### Kinds of value (bytes)

- **socket**: C `[ cmip: any, params: any ]`; N `[ cmip: hash, params: any ]`. **Byte form changed.** C answered a non-fingerprint cMIP "invalid (cases 2 and 3)"; N answers "not an Agreements act". This also affects the role's spot socket.
- **body**: `words: any` becomes `words: hash`. **Changed**, as above.
- **party, role**: the same CDDL. C's comment "keys 0 (sort) and 1 (what) retired" becomes "keys 0 and 1 are not written, and never reused".
- **authors, power, layer-type, previous**: the same CDDL. Sort 4 is still not reused.
- **kind**: the same bytes.
- **pair**: same, except that C's "stand-ins … until the codemeister moves them … every pair gets the 'not held' note" stated cost moves to N §6 without the stated cost.
- **identifier**: same (anchoring becomes "record").
- **amount**: C writes the CDDL inline. N refers to Money, §3, whose line 936 gives the same `[ unit: hash, value: uint ]`. Same.
- **lists**: same text.
- **The Terms and Statement maps**: C gives full CDDL with keys 2 to 22 and 1 to 12. **N gives no CDDL map and no key**, apart from 9 and the inside's 11. N §6 says "The keys … are the encoding's, fixed with the chapter", then calls four of them open. No byte has moved, but **N no longer states the bytes**: every key except 9 is missing from the specification.

## 3. Header lines and tasks

| line | difference |
| --- | --- |
| A1 | C: "`spot`, and `under` and the cMIP of its spot … shown through the spot's D group"; N: "`spot, under` and the `mspec` …, shown through the cMIP's own lines (Development)". **The output changes**: by the frame's rule that "and" is one space, C produces "spot under …" and N produces "spot, under …". The D group reference is dropped. |
| A2 | The same claim. C's "Money act" becomes "an act of another layer". C's "Its power is read from that agreement's own Terms … no second fingerprint" is dropped. |
| A3 | Same, except that "where a dissolution stands" and "also beside the D1 line of the body's socket" are dropped. |
| A4 | "anchoring" becomes "record". The commentary changes from "an act that would dissolve the agreement counts only once anchored" to "an act under the Terms counts only once anchored". The output is the same. |
| A5 | same |
| A6 | C translates Terms' `amount` **and** "Money's invoice and receipt, `amount` (Money, M4)", "On a receipt the line is shown, not compared". N: "Terms, `amount` … one per Terms" only. **Its scope is narrowed.** "smallest part" becomes "smallest parts". |
| A7 | The identifier form "in the form E6 fixes" becomes "`mid`". "D5 line" becomes "the cMIP's own lines". |
| A8 | N adds "counted from 1 (the frame, §7)". The frame already requires this, so the output is the same. |
| C4/C5/D1 marks, "Line C5", "Matching", "No line" | C names fields by the lines C4, C5 and D1. N uses the frame's `text` and `chain` lines and adds a **kind line** (`Agreements, Terms`, `counter signature`, …). C's matching ("an A8 against the A1 entry … matching only where that entry is a `spot`") is **dropped**. N's "no line" list differs in wording, and it adds `completion` and `powers`, which C showed through D1. |

| task | difference |
| --- | --- |
| 11 | C: "Envelopes, task 11", and C's §6 hands it to Envelopes. N writes task 11 as Agreements' own row (as DATA records from the ledger). It accepts an act and the record, and produces "anchored … and the point of the record", and "the order of two anchored acts". **Added** to this chapter. |
| 18 | Accepts **adds** "Money's answers on the receipts and invoice ends Statements name in `settlement`". Produces **drops** "where Money settles an obligation by an invoice end, the ground is … the anchored Statement … otherwise the invoice end … or else unchecked" (now in N 5.9.1). "the identity the invoice names in `to`" becomes "the identity the invoice names". |
| 19 | Accepts adds "and the Statements within them". Produces **drops** "for Terms carrying `for`, whether they are that agreement's (5.1.1)", since that is now a power. "the same output for the same inputs" moves to §5's preamble. |
| 20 | The question **drops** "and in its parties' names". Accepts adds the power's parameters on its ending and "other agreements' Terms". Produces **adds** "whether the power has ended". |
| 21 | Accepts adds "the record the Terms name, through task 11". |
| 22 | Accepts adds "the assents whose `role` names it". |
| 23 | "or whether it is a contest" becomes "and whether". N drops the declaration sentence "as every cMIP does (Development, §3, field 14; 5.8.4)" from the row (it is in the preamble). |
| 24 | same |

**Open values** (C §6 against N §6). `AGREEMENTS`: same. Anchoring naming: same, under "record". "How an act is anchored": N adds "No act of this part carries it, and none is defined for it (open: the lead)". cMIP needs: same. Pair's `spec`: same. **Added**: "The keys …", which makes the keys of `closing_pointer`, `amount`, `role` and the keepers' socket and the `keeper` form open, where C fixed them. Also added: "The default completion of Terms made for an agreement (open: the lead)" and "No bound".

## 4. Citations

### (a) NEW lines 1 to 1082 pointing at Agreements

| line | what it points at | in N's Agreements? |
| --- | --- | --- |
| 135 | "Only Agreements reads an anchoring, through its socket (§6, task 11)" | yes, task 11 and 5.8.5. But the frame's §6 says "a field that names a relay, a Module or an act is not" a socket, and N §5 says `anchoring` "names the record and not a cMIP"; see §6. |
| 152 | `for` names the root "as Agreements' part defines it"; "Whether it counts there is Agreements' answer … by the power" | yes: §2 Agreement and root; 5.1.2 and 5.6.1 |
| 154 | "Terms by `body`; a Statement through the Terms it names" | yes: §3 "The route to a text" |
| 160 | "In Agreements, valid is always given under the cMIPs the agreement names" | yes: §4 preamble |
| 169 | disputed: "so is a dissolution where an obligation it would end is disputed; Agreements' part says which acts" | yes: 5.12.10 and 5.5.3 |
| 170 | dissolved/not dissolved, met/not met "given as Agreements' part says" | yes: 5.5, 5.5.3 and 5.10.6 |
| 174 | as shown names keepers "how many and which" | yes: 5.8.3 and 5.5.1 |
| 175 | as anchored "(§6, task 11)" | yes: 5.8.5 |
| 177 | per anchoring: "an answer that would differ under another anchoring, given with the other anchoring named, as Agreements' part says" | yes, 5.8.6, but **with a different definition**: N's is "acts under two agreements whose Terms name different records, or … an act anchored to a record the Terms it is read under do not name … each record named". |
| 178 | "relied on, set aside … as Agreements' part says" | yes: 5.12.4 |
| 215 to 225 | the tasks 11 and 18 to 24 | yes: §5 |
| 227, 257 | "how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11)" | yes: task 11 and §6 |
| 231 | "the kind line's form" | yes: §3 "The kind line" |
| 236 | `for` "in Agreements' form" | yes: A2 |
| 243, 865 | "a keeper … relays in roles that … Agreements name" | yes: §2 Keeper and 5.8.1 |
| 548 | passing anything "out of an agreement: that is Agreements'" | yes in general (5.5) |
| 678 | Text rule 6, "SHOULD show it so by default where the act is of Agreements" | yes: 5.2.4 cites Text, rule 6 |
| 723 | "binding a work to anyone, and selling it, are Agreements'" | general; 5.13.3 |
| 897 | "Whether an agreement about a work holds from its baker is read by Agreements" | yes: 5.13.3 |
| 921, 969, 1050 | "the act of Agreements that makes it due"; "where that act is made within Terms, those Terms (Agreements)" | yes: §3, a Statement's `terms`. N no longer has C 5.13.2's payment chain sentence. |
| 936 | "Terms among them (Agreements)" carry an amount | yes: `amount` |
| 942 | "through the act its `serves` names, by that act's own route (Agreements)" | yes: §3 route |
| 1009 | M3 "its assents and their `terms` among them (Agreements, §3)" | yes |
| 1014, 1064 | "the served act's two answers, this part's and Agreements'" | yes: 5.6.1 and A2 |
| 1028 | "Whether the act counts in the agreement's name is Agreements' answer, through the power its Terms give (task 20)"; "**Who writes an agreement's first payee pointer, and what resolves a fork of its pointers where no rotation applies, are Agreements'**" | the first: yes (5.6.1). The second: **N's Agreements says nothing of payee pointers, their first writer or their forks** (5.12.1's fork list does not include them). |
| 1038 | "whether anything is owed under it is Agreements' answer (task 18)" | yes |
| 1054 | an invoice end made for an agreement, "Agreements deciding whether it counts" | yes: 5.6.1 |
| 1058 | "Whether money is owed back … is Agreements', through the act the invoice serves" | only through task 18 in general; no rule names refunds |
| — | "Agreements, task 11", "Terms by `body`", "a Statement through the Terms it names", dissolved/met, disputed, relied on, per anchoring, as anchored, keepers, the `for` line | all present, with the caveats on line 177 (per anchoring) and line 135 (socket) |

No line from 1 to 1082 cites a guarantee number 5.x.y.

### (b) CURRENT's citations outside lines 1616 to 2003

| C line | citation, subject | N: does the number exist with the same subject? |
| --- | --- | --- |
| 207 | Agreements, §2 (agreement; mandate) | yes |
| 229 | rule 5.5.3: dissolved/met | yes |
| 230 | rules 5.12.10 and 5.5.3: disputed | yes |
| 231 | rule 5.8.1: keepers as relays in a role | yes |
| 231 | rule 5.8.5: as anchored **and per anchoring** | as anchored: yes. **Per anchoring is now 5.8.6.** |
| 231 | rule 5.12.6: relied on, set aside | **no**: N 5.12.6 is "Resting on an act"; the qualifier is N 5.12.4 |
| 249 | rule 5.12.10: disputed until settled | yes |
| 276 | rule 5.8.5, with "task 11, Envelopes'" | 5.8.5 yes; **task 11 is now Agreements'** |
| 300 | §3, "The header lines" | the heading is renamed "Header lines of Agreements" |
| 536, 693, 830, 834 | "5.11" of the companion | not an Agreements citation |
| 842 | Agreements, 5.5 | yes |
| 1038 | Agreements, §2 (Statements) | yes |
| 1038 | Agreements, 5.2.2: "the words the Terms' route finds" | **no**: N 5.2.2 is "What the body's cMIP answers"; the words are 5.2.1 and the route is §3 |
| 1092, 1298 | rule 5.8.1: keeper as relay | yes |
| 1316 | rule 5.12.10 | yes |
| 1320 | rule 5.8.5: anchoring's socket | yes |
| 1477 | §3: assents' `terms` | yes |
| 1506, 1528, 1567 | rule 5.6.1(b): an act for an agreement counts through a power | yes (N 5.6.1(b)) |
| 1508 | Agreements, 5.1: "what it has not, and where money owed to it lands" | **no**: C's vault/routing paragraph under 5.1 is not in N |
| 1508 | rule 5.6.1(b); §3 `powers`: who writes the first pointer, and pointer forks | the number exists; the subject is not written |
| 1522 | rules 5.5.3 and 5.12.10 | yes |
| 1561 | rule 5.13.2: receipt → invoice → act → Terms | **no**: N 5.13.2 is "questions answered by shown after" |
| 2006 | "Agreements, 5.n.m" convention | unaffected |
| 2016, 2020, 2113 | §2: keeper, Statement | yes |
| 2073, 2229 | 5.8.4: what a cMIP needs | yes |
| 2217 | 5.8.4: "a Terms act that lacks one is **invalid** as Agreements says" | the number exists, but **N answers not valid** |
| 2129 | §3: sorts of `powers` | yes |
| 2151, 2191 | §3: core's words; cMIPs only in sockets | yes. N's `anchoring` names a record, not a cMIP. |
| 2169, 2211 | 5.5: dissolution by closing pointer | yes |
| 2228 | task 18: how a cMIP names a part | yes |

## 5. What one says and the other does not

**In NEW, not in CURRENT**
- §2: "Delegate", "delegating", "Record", "Reliance", "Completion" as a state.
- §3: the kind line text; "No tag"; Terms `previous` must be `[]`; `objects` allowed.
- 5.1.1: an agreement's Terms count through a power of sort the pair naming this part and type 0.
- 5.1.2: "the delegate who signed it is bound by nothing of this part for it".
- 5.2.2: what the body's cMIP answers (as a rule).
- 5.2.5: the words change no answer, with a client duty.
- 5.4.1: not shown for every question before completion.
- 5.4.3: a counter signature with no order shown against the completing assent is a fork.
- 5.5.2(c): a condition may answer valid from the record with no act of a party.
- 5.5.4: once dissolved, no act counts for anything new; a keeper that no longer relays does not stop it.
- 5.6.4: a power ends as its cMIP answers; "Nothing else ends a power".
- 5.7.2: a fork or a key change releases nobody.
- 5.8.1: an ordered-record relay is a cMIP's service.
- 5.8.3: the one-keeper stated cost, worded "can never be dissolved".
- 5.8.4: a verifier ignores an answer against another record; "a part of the words" counts as a need.
- 5.8.5: with no record, a condition reading a record cannot be met.
- 5.8.6: per anchoring, defined.
- 5.9.1: a non-receipt `settlement` is not valid.
- 5.10.2: a fork of two fillings of a one-filling spot.
- 5.10.3: not valid for known parties changing a filling.
- 5.10.6: a filling's tie ends once obligations are met.
- 5.10.7: a proof naming other Terms is not valid.
- 5.12.1: three new fork cases.
- 5.12.3: rival resolves are a fork; with no power, a fork stays until dissolution.
- 5.12.4: "it is not disputed".
- 5.12.7: no ordering by sequence position.
- 5.13.3: holding from the baker.
- 5.14.1: a filling's holder needs its obligations met.
- Task 11 is written here; task 20 outputs "whether the power has ended".
- §6: open keys, the open default completion for `for` Terms, "No bound".
- The closing list of answers by word.

**In CURRENT, not in NEW**
- The CDDL maps with every key, and the retired keys of Terms (0, 1, 10, 14 to 18) and of the Statement (0, 4, 5, 7).
- E3: no `objects`.
- E24: one signing; 5.1.2's fallback signature by all signers.
- 5.1: the vault and routing paragraph.
- "One fault, one rule", cases 1 to 9.
- 5.2.3: a verifier names each unread entry.
- 5.2.5: a note of what is lacking.
- 5.2.6: invalid for a held non-specification.
- 5.3.1: invalid where the signer is not among the signer-parties.
- 5.4.5: "in the same party's name".
- 5.5.2(e): "A party named as an agreement is among them".
- 5.5.3: "Where a dissolution stands"; disputed "as shown".
- 5.5.5: same-point anchoring; ordered both ways; B after A by signatures.
- 5.6.1(c).
- 5.6.1(b): the signer must be an assenting known party.
- 5.7.1: "the act counts" with an unheld `previous`.
- 5.7.2: line-fork assents count for nothing until resolved "by a resolve in it".
- 5.8.3: not shown at none against not valid at too few; evidence beside unchecked.
- 5.8.5: provisional Terms; "the later of its own anchoring and theirs"; contradicting answers give unchecked; a filling's own anchoring.
- 5.9.2: "answers it equal".
- 5.10.2: "read as a filling, as shown"; a filling by any act of its holder's own.
- 5.10.3: "a party in it from then on".
- 5.10.7: the MUST to name the proof's Terms and later acts.
- 5.12.3: a line fork after the ending "does not reach back".
- 5.12.4: the signer's own resolve of a line fork; "After a line's fork is resolved".
- 5.12.5: "only that assent's signer can".
- 5.12.6: the relied-on act "stands".
- 5.12.7: "may itself be a tip".
- 5.12.9: the client's duty.
- 5.12.10: "Identity's answer, not valid, stands beside it"; an obligation on a disowned pointer is disputed.
- 5.13.1: `prev`, `refs` and the dissolution sentence.
- 5.13.2: an assent agrees to the bytes, and the payment chain.
- 5.13.4: "After the ending, from naming".
- 5.14.1: "dissolved or not"; unchecked without the cMIP.
- A6 on Money's acts; Matching A8 against A1.
- The "three or more such acts are one fork" (§2).

## 6. Wording

- **5.1.1 against Kinds of value.** 5.1.1: "a power of that agreement's own Terms, of sort the pair naming this part and type 0". Kinds of value: "A pair whose `spec` is this part's own name is not an Agreements act: a power over Terms or Statements names one of the four words or a kind's cMIP, never the pair." The not-an-act list repeats "a pair naming this part". These contradict each other.
- **Known party.** 5.4.5: "The known parties of Terms are the parties `parties` names as signers, the signer of the Terms among them, and no one else". 5.5.2(e): "every known party … for a party that is an agreement, by an act counting in its name". 5.14.1: "a known party, by its own key or by an act counting in its name where the party is an agreement". Under 5.4.5 no known party is an agreement, so the other two sentences speak of a case that cannot occur, or they contradict it. §2 "Known party: a party named as a signer, the signer of the Terms among them" agrees with 5.4.5. It is also unclear whether "among them" requires the signer to be in `parties`; 5.3.1 says the signer is a known party "whether or not `authors` lists its position", and with `for` "a party only where `parties` names it".
- **Terms `previous`.** The Terms table and 5.7.1 say "not valid". §3 "Invalid" lists "Terms whose `previous` is not `[]`". The closing list gives it under Not valid. The same fault is given two answers.
- **Fork against the frame.** The frame §3: "Fork: two acts naming the same predecessor"; §5: "fork: two held acts of one chain name the same predecessor". N 5.12.1 calls a fork two acts "each would change the same thing … and no order is shown": a counter signature against an assent, two fillings, an act against a dissolution. None of these name the same predecessor. N uses "fork" in a sense the frame defines differently. CURRENT also did this for the two dissolutions.
- **`anchoring` as a socket.** The frame §6: "Every field of an act that names a cMIP as the answer is a socket, and nothing else is: a field that names a relay, a Module or an act is not." N's Terms table: "`anchoring` … the socket of task 11, at key 9". N §5: "task 11 through `anchoring`, which names the record and not a cMIP". The frame §6 itself also says "the one socket named `anchoring`". The definition contradicts the usage.
- **Neither dissolved nor not dissolved.** 5.4.1: "the agreement is neither dissolved nor not dissolved". 5.5.1: "An agreement is dissolved or not dissolved; it has no state between". These conflict unless "not shown" is read as no state.
- **A filling as a party.** 5.10.6: once obligations are met "nothing of this part names it a party". §2 "Party: whoever the Terms bind, … a role". 5.10.3 says the holder "is bound by the Terms its proof names". It is unclear whether a holder whose obligations are met is still bound.
- **A fork with no power to resolve.** 5.12.3: "where the Terms give no power of that sort, no resolve counts, and the fork stays until the agreement is dissolved and a new agreement made". 5.5.5: a fork of two dissolving acts means "the agreement is not dissolved". 5.12.7: "A fork is not settled by anything but a resolve … or the dissolution". With no power to resolve, a fork of the dissolution itself has no way out that N names.
- **"both acts".** 5.12.3 "naming both acts" and 5.12.2 "naming both acts" leave unclear what happens with three rival acts. `resolves` is `[+ hash]`.
- **The contest after dissolution.** 5.5.4: "Once an agreement is dissolved, no act within it counts for anything new". 5.14.1 does not say whether a contest within a dissolved agreement counts. CURRENT said "whether the agreement is dissolved or not".
- **5.8.4's unchecked.** "MUST ignore an answer given against another record, and answer unchecked". The frame §5 defines unchecked as "the verifier lacks something it would need". Here nothing is lacking; the answer is set aside.
- **5.13.2's list.** "these questions and no other" includes "whether a payment's ground is shown after what it meets (rule 5.9.1)". 5.9.1 asks no such question.
- **`keeper`.** "one keeper or several … and beside them the keepers' socket … Not a socket itself": it is unclear whether the row is one field or two, and what "itself" refers to.
- **Two words for one thing.** §2 "Record" is "what the Terms name in `anchoring`". Elsewhere N keeps "anchoring" for the act of pointing (the frame §3) and also writes "the record the Terms name". The frame §5 "per anchoring … with the other anchoring named" uses "anchoring" where N 5.8.6 says "each record named".
- **Unclear.** 5.6.4, "An act made for an agreement is shown after the Terms that give the power, which its `for` names": it is unclear whether this is a fact stated or a condition.
