*A reviewer's record of work, not a decision. A second, independent compare of the Agreements chapter: CURRENT is `docs/mir/MIR.md` lines 1616 to 2003; NEW is `docs/mir/next/MIR.md` lines 1083 to 1451, read with its common frame (lines 1 to 262); DATA is `docs/mir/next/agreements-data.md`. The first compare (`compare-agreements.md`) was not read. Nothing here proposes wording; it names differences. Quotations are exact; "…" marks a cut.*

# Agreements: CURRENT against NEW, second compare

## 1. Every guarantee, by number

Each number has the same subject in both, unless the row says otherwise. Verdicts: SAME, STRONGER, CHANGED, WEAKER, MISSING, ADDED, as the brief defines them.

| # | CURRENT decides | NEW decides | Verdict |
| --- | --- | --- | --- |
| 5.1.1 | Terms MAY name an agreement as a party and MAY carry `for`; "Whether Terms carrying `for` are that agreement's is answered by the cMIP in their `completion` socket (task 19); 5.1.2's fallback is for Statements and does not reach them." | The same, and more: "An agreement signs nothing: every act of an agreement is an act made for it"; with the socket empty, "nothing answers, and the Terms are not shown as that agreement's" (a case CURRENT left open); the one-level reading is moved here: "the verifier MUST NOT read that agreement's Terms in turn". | STRONGER |
| 5.1.2 | An act is x's through a power of x's own Terms, which must be complete and not dissolved; with no power, "x signs by every one of its signers", matched as one signing by E24 (same bytes under keys 1, 2, 3, 9, 10, 11, 12 and same `for`). **One level**: "A party it names as an agreement is not one of them, and neither are that agreement's signers: these rules MUST NOT be read as making an agreement's signing need the signature of anyone inside an agreement it names". | With no power, "one act by each known party of x, each carrying `for` naming x and naming the same thing, a known party that is an agreement signing in turn as this rule says". Known parties include agreements (§2), so the fallback now reaches inside a party that is an agreement: the opposite of CURRENT's one level. E24's byte test is replaced by "naming the same thing". Adds: "the delegate who signed it is bound by nothing of this part for it". | CHANGED |
| 5.2.1 | body, `relies_on` and every cMIP "MUST be named by fingerprint"; the invalid answer is given in §3, case 2. | The same MUST, with "a role's spot socket and a kind's socket among them", and the answer written in the rule: "invalid, naming this rule". | STRONGER |
| 5.2.2 | "The words of Terms MUST be a Text act … and the Terms MUST name it in `body`"; held and not a Text act: invalid; "A Text act invalid under Text's own rules is no Text act here." | Held and not a Text act: invalid; the words are read only through the body's cMIP, which gives the obligations part; a verifier lacking that cMIP "answers unchecked for every obligation, and for the dissolution that rests on them". No MUST on the Terms; the case of a Text act invalid under Text's rules is not decided. | WEAKER |
| 5.2.3 | Anything referred to another way is not part of the Terms, "a verifier MUST NOT read it as part of them"; an entry that is no fingerprint is not read, is no knot, is not a fault. | The same, and "Where an entry names an act the verifier does not hold, every answer that rests on that act is unchecked, and the Terms are not thereby not valid." "MUST NOT read" becomes "is not part"; "names each" becomes "MUST name each". | STRONGER |
| 5.2.4 | "An act whose fields reach no text is **invalid**; one whose route runs through an act the verifier does not hold is **unchecked**" (case 9: "a Statement whose route reaches no text"). | Only "A Statement whose `terms` names a held act that is no Terms act is invalid". A Statement whose Terms are held but whose `body` names no Text act is not decided. Adds the assent resting on the words, and a client-conformance pointer to Text, rule 6. | WEAKER |
| 5.2.5 | Words not held: "whether the Terms are invalid under 5.2.2 is **unchecked**"; words a rotation left out: "the Terms stand", unchecked, disputed by 5.12.10 where an assent rests on them. | Words not held: "every answer that rests on them is unchecked"; rotation case the same. Adds: the words change no answer by themselves; *client conformance*: "a client MUST NOT read a party, a power, a keeper, a record, an ending condition or a price from the words where the field is absent". | STRONGER |
| 5.2.6 | The pair's `spec` names a specification as Development does; held, opens, no specification: invalid; not held or not opened: unchecked "with a note". | The same; it adds the matching rule moved from §3 ("MUST match by those two fields and by nothing else"). | SAME |
| 5.3.1 | `authors` MUST name signer-parties; violations invalid; the signer is first author; for Terms carrying `for`, "whether their signer must be one of their parties, and whose author the signer is, are their completion's cMIP's answer (5.1.1), not this rule's." | The same invalid cases. For Terms carrying `for` the core now decides: "their author is the agreement they are made for (rule 5.1.1), and their signer is its delegate, a party only where `parties` names it." | CHANGED |
| 5.4.1 | Complete where the completion cMIP answers valid; default: an assent in the name of every signer-party; missing: "not shown … and never not valid". | The same, and "Until Terms are complete, a verifier MUST answer not shown … for every question under them but the completion itself and a counter signature". It names "the assents lacking" where CURRENT names "the default". | STRONGER |
| 5.4.2 | Not given (header note). | "Not written, and never reused." | SAME |
| 5.4.3 | "An assent counts in its signer's name only while the Terms it names are complete (5.4.1) and the agreement is not dissolved". | The same, split by `for`; adds who the known parties are, and "an identity that signed as a party is a known party … whatever the words call it". | STRONGER |
| 5.4.4 | Not given. | "Not written, and never reused." | SAME |
| 5.4.5 | Cancels "that assent, and no one else's"; only where it is not shown after the completing assents; the assent "stays an act, readable, **shown**"; where it cancels, "not shown as complete". | It names which assent: "the latest assent … that lies before it in its signer's own line", or the latest one in the agreement's name; "where no order is shown … it cancels, and the Terms are not complete"; after the completion "a party leaves them only as their ending condition, or a spot's cMIP for a filling, allows". | STRONGER |
| 5.5.1 | No versions; "A verifier MUST NOT read any act as changing the Terms". | The same, and "no act carries either; a verifier computes it". | SAME |
| 5.5.2 | (a) what the condition is given, with "Each closing pointer is one attempt, read alone; Statements of every kind that would dissolve it are read together", and "the verifier says which it left out and why"; (c) "A verifier MUST answer **not valid**, and MUST name the condition's cMIP"; (d), (e) default with "**valid**, naming the default … 'by default'"; (g) unchecked. | (a) lists what is given and left out, but has neither the read-alone/read-together rule nor the duty to say what was left out and why. (c) gives "the agreement is not dissolved, as shown", with no MUST. (d) adds "a cMIP MAY answer valid on what it reads from the record … with no act of a party". (e) gives "the condition is met", without the word valid. (b) and (f) are written as not written. | WEAKER |
| 5.5.3 | Dissolved once the condition is valid and no open obligation is not met or disputed; **Where a dissolution stands**: "at the later of the acts that meet the ending condition and the ground the body's cMIP gives for the last obligation met". | The same core. Where a dissolution stands: "at the act, among those the condition's answer names, that is the latest by the order of rule 5.5.5". The obligation ground has gone from the placing. Adds: obligation unchecked, so dissolution unchecked; fillings' obligations included. | CHANGED |
| 5.5.4 | A closing pointer dissolves only where its signatures meet the named condition; it counts once its Terms are complete, "wherever the Terms that carry it are kept". | The same, as MUST; adds "a keeper that no longer relays does not stop it"; "Otherwise the pointer is shown, and the named agreement stays not dissolved as shown"; after a dissolution "no act within it counts for anything new". | STRONGER |
| 5.5.5 | The one proven first is official; anchored acts are ordered by the anchoring and are no fork. Without one, "B, is shown after the other, A, where B meets the ending condition only when signatures shown after A's acts are counted, and does not meet it without them"; otherwise a fork. | Anchored: "the one anchored first dissolves, and the other, shown, counts for nothing". Unanchored: "where one is shown after the other, the first dissolves"; each shown after the other, or no order shown: a fork. CURRENT's signature test is replaced by plain shown-after. | CHANGED |
| 5.6.1 | "An act counts in a signer's name if, and only if": (a) "they signed it in their own name" (any act); (b) through a power, counting in the parties' names; (c) "the act would dissolve an agreement of which they are a known party" (any act, closing-pointer Terms included). | (a) only "A Statement carrying no `for` counts in its signer's name". (b) counts "in the agreement's name", and "Where the signer is no known party of the agreement, the act is not valid". (c) is narrowed to "An act carrying `for` that would dissolve the agreement it names", counted "in the signer's name". The carve-out "Terms carrying `for` aside: 5.1.1" is gone. A Terms act carrying no `for` is in no clause. | CHANGED |
| 5.6.2 | Not given. | "Not written, and never reused." | SAME |
| 5.6.3 | An act with `for` counts only by 5.6.1(b), "in that agreement's name … and so in the names of the parties whose assents those Terms carry; never in its signer's own name". | "an act carrying `for` counts in the agreement's name only as rule 5.6.1 says"; the power "binds the agreement … and the agreement bears it toward its parties". "never in its signer's own name" is gone (5.6.1(c) now counts such an act in the signer's name). The filling-gives-no-power sentence is moved here; "No one acts in a person's name." | CHANGED |
| 5.6.4 | An act through a dissolved agreement's power counts if it was made before the dissolution: "A verifier MUST answer from the order the acts show"; after, not valid; no order, not shown; anchored: "**not shown** … **as anchored**, with the reason that it is not anchored". | The same three answers. Adds a new subject: "A power ends as its own cMIP answers … an act made under a power its cMIP answers ended is not valid … Nothing else ends a power". The unanchored case loses "as anchored" and its reason. | STRONGER (with ADDED content) |
| 5.7.1 | `previous` MUST name the signer's previous act in the agreement; naming a held wrong act: invalid; naming an act not held: the act counts, the line is unchecked before it. | The same, and: "A Terms act … carries `[]`; Terms carrying anything else are invalid"; "A verifier that holds a signer's line … MUST check that each act names the one before it"; every answer resting on the order is unchecked. A Terms act whose `previous` names an act not held was unchecked in CURRENT; it is invalid in NEW. | CHANGED |
| 5.7.2 | A fork of the line; MUST answer fork; MUST NOT choose; assents in a forked line count toward neither the ending nor the completion until resolved. | The same, and "for what rests on either"; adds "Neither a fork of a signer's own line nor a change of the signer's keys releases it from Terms that are complete". | STRONGER |
| 5.8.1 | The keeper is the stated where, asked what any relay is asked; "A keeper gives no order and vouches for nothing"; stated cost. | The same; adds "A relay that keeps a signed, ordered record … offers a service above this part, named by a cMIP"; the single-keeper cost moves to 5.8.3. | SAME |
| 5.8.2 | An act counts only at the where; copies elsewhere are evidence; "Where the Terms name no keeper, an act counts wherever the verifier holds it"; acts of another layer the same way. | The same ("stops nothing" added; the unreachable keeper moved here from 5.8.3). The no-keeper sentence is not repeated (it follows from "Where Terms name keepers"). | SAME |
| 5.8.3 | The keepers' socket; valid or not valid; "the verifier names the keepers that do not hold it"; at none: not shown; unreachable: unchecked with evidence; "A keeper's answer is needed for an act where, without it, the act is not at enough of the keepers; for an answer of absence, where that keeper alone could hold an act that counts." | Socket, default, not shown at none, "not valid at the keepers, naming the count"; every answer names how many keepers and which. The naming of the keepers that do not hold the act, and the test for when a keeper's answer is needed, are absent. | WEAKER |
| 5.8.4 | Terms not supplying what a named cMIP declares it needs are invalid (case 7); unchecked without the cMIP. | The same, and the kind's need gives not shown (moved from task 23); "a part of the words" is added to the needs; "A cMIP the Terms plug in MUST NOT lean on a record the Terms do not name: a verifier MUST set aside an answer given against another record and answer unchecked". | STRONGER |
| 5.8.5 | Counts only once anchored; until then "**not shown**, **as anchored**, with the reason 'not yet anchored'"; the Terms are "provisional"; a reader's own anchoring is given "only as that reader's, named so"; *Stated cost:* "nothing counts before it is anchored; the parties choose that wait". | MUST count only once anchored; "unanchored" replaces provisional; "not shown, with the reason 'not yet anchored'" (no "as anchored"); "Every reader of the agreement uses the record the Terms name, and no other"; adds a written per anchoring rule and the keepers-and-record case. The stated cost is absent. | CHANGED |
| 5.8.6 | "A condition that leans on an anchoring the Terms do not state, or on another anchoring than the one they state, is refused, not answered: where the bytes show it, the Terms are **invalid** (case 8)." | Invalid only where a cMIP declares it needs a record and the Terms name none; "an answer a cMIP gives against a record the Terms do not name is set aside", unchecked (5.8.4). The case of another anchoring than the one stated moves from invalid to unchecked. | CHANGED |
| 5.9.1 | A Statement MAY name its receipt; a payment's place is "through the anchored Statement that names its receipt … and through nothing the receipt itself carries". | `settlement` "names the receipt … and nothing more"; a held act that is no receipt: "not valid"; not held: unchecked; place "as anchored where the Terms name a record, and otherwise ordered … by knots". | STRONGER |
| 5.9.2 | Terms MAY carry the price; "For how it is settled, it points to Money's sockets (Money, §5)"; another act counts only where its cMIP "answers it equal". | "answers it equal to the price, or answers that the difference is what the Terms allow"; "a verifier compares it with nothing"; the pointer to Money's sockets is gone. | CHANGED |
| 5.10.1 | "A role in `parties` MUST name its spot socket"; lacking it is invalid (case 3). | The same answer, without the MUST: "A role whose map holds no spot socket is invalid: the Terms count for nothing"; unchecked without the cMIP. | SAME |
| 5.10.2 | A filling where the spot's cMIP names the holder on a proof, "answered **valid**"; "That cMIP is given those Terms and their acts, acts of no agreement among the acts held, and nothing a later agreement made." | The same; adds "a `role` that names no position of the Terms' `parties`, or a position that is no role, is invalid". The limit on what the cMIP is given is not repeated here (5.10.6 covers new agreements). | STRONGER |
| 5.10.3 | A filler is a party from then on; the filling counts in no other party's name. | The same, and two classes: "the holder is no known party … and leaves only as the spot's cMIP allows". | STRONGER |
| 5.10.4, 5.10.5 | Not given. | "Not written, and never reused." | SAME (two numbers) |
| 5.10.6 | Nothing that follows reaches a filling: it lists new agreement, closing pointer, dissolving act and fork; "A verifier MUST NOT read any ending condition's answer as reaching an unknown party's filling." | "No act within the agreement, no power …, no act carrying `for`, no new agreement, no closing pointer, no dissolving act and no fork reaches a filling's standing"; "is shown so beside it". The MUST NOT on the ending condition's answer is not repeated. | STRONGER |
| 5.10.7 | A filling has exactly what its Terms give; "Nothing changes what a filling has except an assent its holder signs in their own name … to Terms of a new agreement". | "each later act of the holder's own that changes what it has" (any own act, not only an assent to new Terms); adds "A filling whose proof names Terms other than those its `terms` names is not valid"; "once every obligation to and from a filling is met, the filling's tie … is at an end … its holder's standing to contest ends"; "no client duty is written". | CHANGED |
| 5.11 | Not given. | "Not written, and its numbers are never reused." | SAME |
| 5.12.1 | "A verifier answers **fork**, and MUST NOT choose between its sides." | The same, naming the tips, for every act that rests on either; "MUST NOT choose … by their signers, their keepers, the order in which it fetched them, the position …". | STRONGER |
| 5.12.2 | The two forks of §2; both-none tips are a fork with no shared act; an act not at the where is no tip. | The same, and: an unanchored act is no tip; "two anchored acts are no fork"; a counter signature is no fork; two fillings are the spot cMIP's; dissolution fork "no order is shown, or each of which is shown after the other". | STRONGER |
| 5.12.3 | Both tips stop. A fork after the ending does not reach back, made after "where the tip that competes with that signer's counted act is shown after acts enough for the ending condition"; otherwise "the agreement is **not shown** as dissolved". | Both tips are shown; does not reach back; "where the fork is not shown after them, the ending condition is not shown met". The test for "made after" is absent, and so is "neither tip counts" (it is in 5.12.1). | WEAKER |
| 5.12.4 | The resolve names every tip and "MAY name more acts than the tips"; a line's resolve's `previous` names the shared act; the dissolution resolve only through a power: "with no such power, the fork stands"; "answered **shown**, naming this rule"; both-none tips resolved by a resolve naming none; the next act may name the resolve or "the last act of the continued branch", and two acts naming each are a fork. | `previous` names "the last shared act or a tip"; with no power the dissolution fork "stays until the agreement is dissolved by acts that are no fork, or a new agreement made"; "a resolve that is neither is shown, and resolves nothing"; next act names "the resolve or the tip that continues"; adds "Two resolves of one fork that name different acts in `continues` … are themselves a fork". Absent: the MAY of more acts, the both-none case, the fork between resolve-follower and branch-follower, "shown, naming this rule". | CHANGED |
| 5.12.5 | Terms MAY give a power of sort `resolves`; "A power of sort `resolves` is for Statements of kind `resolve`, and for no Statement of another kind"; "it counts in the name of the signer whose line forked as 5.6.1(b) says"; "valid, naming the cMIP … and the signer"; "the ending condition is not asked of it". | The cMIP answers who signs and which tip continues; MUST report with the power; it stands in its signer's line; "A power cannot resolve a fork of the assent it rests on: where the Terms that give the power are themselves in a forked line, only that line's signer can resolve it"; "no default fills an empty `powers`". Absent: sort-for-kind restriction, whose name it counts in, the answer words, the ending not asked. | WEAKER |
| 5.12.6 | An act "signed by someone who signed none of the acts of a branch whose tip is set aside" that rests on that branch (named "in `terms`, `for` or `relies_on`, or was made within or for an agreement of that branch") stands, relied on, set aside; defines the acts of a branch for both forks, and "As if the tip had stood alone". | Protected: "An act by one who is not the signer of a forked line"; rests on: names it in "`terms`, `for`, `relies_on`, `previous`, `settlement`, `resolves`, `continues`, `closing_pointer`, `bake_at`, or a filling's proof"; "it is not disputed". Absent: who is protected in a dissolution fork, and the "as if … stood alone" definition. The field list is wider. | CHANGED |
| 5.12.10 | Disputed: an act a rotation left out or disowned, on which another party's act rests; both names; "neither met nor not met" for the landed obligation. | The same, and "never one of them as the one at fault"; "A dispute locks nothing silently". "is disputed" stands without "neither met nor not met" (the frame gives it). | SAME |
| 5.12.7 | A resolve that resolves nothing is an act like any other; "nothing to resolve" gives not shown; "where it fails otherwise, **not shown**, with the reason it fails"; a third act after the shared act is a further tip. | Nothing to resolve gives not shown, and a third act is a tip; the "fails otherwise" case is answered in 5.12.4 as "shown, and resolves nothing". | CHANGED |
| 5.12.8 | Not given. | "Not written, and never reused." | SAME |
| 5.12.9 | *Client conformance*: MUST NOT show a tip or anything built on one as resolved, "not as that signer's latest act"; "No verifier checks it." | MUST NOT show a tip as resolved nor an act of a fork as taking effect; "MUST show the fork, with both tips, and a resolve only where the verifier counts it". "No verifier checks it" is not repeated (the frame gives it). | SAME |
| 5.13.1 | Every fingerprint in any field is a knot, of any layer; "never an act's content". | The same list, plus "a verifier MUST read every such knot". | SAME |
| 5.13.2 | `relies_on` says the named act still stands; `closing_pointer` the opposite; "A verifier MUST NOT read an act as having relied on an act it does not name"; the chain from payment to Terms. | The same; adds "The acts a filling's proof rests on are read as the filling's holder's reliance". The MUST NOT is not repeated here (5.12.6 has "A party relies on an act only by an act of its own"). | SAME |
| 5.13.3 | One reading of shown after; "any other anchoring, or a keeper's order, is evidence a reader may show, labelled as that reader's"; missing act: unchecked, "No rule goes around it." | The same reading, its questions listed (the payment's place added); "MUST NOT order two acts by a keeper's word, by the position … or by any record the Terms do not name"; "a missing act never makes a fork, and never resolves one". The permission to show other evidence as the reader's is not repeated. | STRONGER |
| 5.13.4 | **Order from naming**: "A verifier MAY give that order as **shown** … with no keeper and no qualifier". **After the ending**: after where "the acts it is shown after are, by themselves, enough for that condition to answer valid"; "not shown as after" where the held acts less those shown after it are not enough; otherwise "no order". | Same number, partly another subject. "After the ending condition is met, every act … is after them where shown after them … and otherwise not shown after": a two-way test against the acts that meet the condition, in place of CURRENT's three-way sufficiency test. ADDED subject: a bake trace ("A verifier MUST answer whether the Terms hold from the baker, as shown … otherwise not shown, naming where the trace stops"). The MAY of order from naming is gone. | CHANGED (with ADDED subject) |
| 5.14.1 | Standing: the maker "is a known party of the agreement, or holds a filling of one of its spots that the spot's cMIP answers **valid**"; otherwise "a verifier answers **not shown** for it as an act of the agreement, naming 5.14.1". | Standing: a known party, or "a filling's holder whose filling counts and whose own obligations under it the body's cMIP answers met"; unchecked without the spot's or the body's cMIP; otherwise "is shown and is no act of the agreement"; "locks nothing, and dissolves nothing". | CHANGED |

**Counts.** 56 numbers (written and not written): SAME 16, STRONGER 18, CHANGED 16, WEAKER 6, MISSING 0, ADDED 0 as numbers. New subjects sit under old numbers: the end of a power (5.6.4) and the bake trace (5.13.4). Outside the numbers, NEW adds a closing "answers of the frame, as this part gives them" paragraph after 5.14.1, and moves task 11 into this chapter's table (§3 below).

Text outside the numbered rules, present in CURRENT and absent from NEW: the included commentary after 5.5.5 ("Of an identity's end (Identity, §4.7): … What it is owed stays owed"); §1's "No rule needs a particular server, platform or software author to remain for an agreement to be left"; the definitions of line, branch, shared act, built on a tip, set aside, stated where, signature of an agreement, attempt to dissolve, "counts in a signer's name" (CURRENT §2).

**Checks of CURRENT not found anywhere in NEW**

- 5.1.2 / §3 E24: one signing matched by identical payload bytes under keys 1, 2, 3, 9, 10, 11, 12 and the same `for`.
- 5.1.2: an agreement's fallback signing never needs the signers of an agreement it names (NEW requires them).
- 5.2.2: "A Text act invalid under Text's own rules is no Text act here."
- 5.2.4 / case 9: a Statement invalid where its Terms' route reaches no text.
- 5.5.2(a): each closing pointer read alone, Statements read together.
- 5.5.2(a): "the verifier says which it left out and why".
- 5.5.3: a dissolution stands no earlier than the ground of the last obligation met.
- 5.5.5: the B-after-A test by signatures shown after A's acts.
- 5.6.1(a): any act signed in its signer's own name counts in that name (NEW: Statements only).
- 5.6.1(c): a non-`for` act that would dissolve (closing-pointer Terms) counts in its signers' names "as that, … and as nothing else".
- 5.6.3: an act with `for` counts "never in its signer's own name".
- 5.8.3: the verifier names the keepers that do not hold the act; the test for when a keeper's answer is needed.
- 5.8.5: the qualifier "as anchored" on "not yet anchored"; a reader's own anchoring shown as that reader's; the stated cost.
- 5.8.6 / case 8: a condition on another anchoring than the stated one is invalid.
- 5.9.1: a payment's place "through nothing the receipt itself carries".
- 5.9.2: the price "points to Money's sockets (Money, §5)".
- 5.12.3: the test for a fork made after the ending.
- 5.12.4: a resolve "MAY name more acts than the tips"; both-none tips resolved by a resolve naming none; a fork between an act naming the resolve and one naming the last act of the continued branch; "answered **shown**, naming this rule".
- 5.12.5: sort `resolves` only for kind `resolve`; the resolve counts in the forked signer's name; "valid, naming the cMIP … and the signer"; "the ending condition is not asked of it".
- 5.12.6: the protected class for a dissolution fork ("the tip and the act that carries it, the assents to Terms that carry a closing pointer among them"); "As if the tip had stood alone" defined.
- 5.12.7: "where it fails otherwise, **not shown**, with the reason it fails".
- 5.13.4: "A verifier MAY give that order as **shown** … with no keeper and no qualifier"; the three-way after-the-ending test.
- §3, one fault, one rule: the order "case 2 … in the order of `powers`", and roles (case 3) before authors (case 5).
- §3: `kind`'s cMIP as `hash` in the bytes (see §2 below).

**Checks of NEW not found in CURRENT**

- 5.1.1: `for` Terms with an empty completion socket are not shown as that agreement's; "An agreement signs nothing".
- 5.1.2: a known party that is an agreement signs the fallback in turn; the delegate is bound by nothing.
- 5.2.3: an entry naming an act not held makes what rests on it unchecked.
- 5.2.5: client conformance on fields absent and words.
- 5.4.1: not shown for every question before completion.
- 5.4.5: the cancelled assent is the latest in the line, or in the agreement's name.
- 5.5.2(d): a cMIP MAY answer valid from the record with no act of a party.
- 5.5.4: an unrelaying keeper does not stop a closing pointer; "Otherwise … not dissolved as shown".
- 5.6.1(b): a signer who is no known party gives not valid.
- 5.6.4: a power ends by its own cMIP; an act under an ended power is not valid.
- 5.7.1: Terms whose `previous` is not `[]` are invalid; MUST check each act of a held line.
- 5.7.2: neither a fork nor a key change releases a signer.
- 5.8.4: an answer against an unnamed record is set aside and unchecked; a part of the words as a need.
- 5.8.5: a per-anchoring rule; keepers and record together.
- 5.9.1: a `settlement` naming a non-receipt is not valid; a receipt not held is unchecked.
- 5.9.2: "or answers that the difference is what the Terms allow".
- 5.10.2: a `role` naming no role is invalid.
- 5.10.7: a proof naming other Terms is not valid; the tie ends once obligations are met; contest standing ends.
- 5.12.1: the list of what a verifier may not choose by.
- 5.12.2: anchored acts and counter signatures are no fork.
- 5.12.4: a dissolution fork stays until non-fork acts dissolve; two resolves with different `continues` are a fork.
- 5.12.6: the wider rests-on field list; "it is not disputed".
- 5.13.4: the bake trace.
- 5.14.1: a holder's own obligations met, for standing.
- Task 20: "whether the power has ended".
- §3 "Not read" list (words, parameters, `content`, hint).
- §3 the kind line `Agreements, Terms` / `Agreements, Statement, …`.

## 2. Formats, field by field

**Terms (type 0).**

| Field | Key C / N | Required C / N | Value: CURRENT | Value: NEW | Difference |
| --- | --- | --- | --- | --- | --- |
| `parties` | 2 / 2 | yes / yes (CDDL C `? 2`, required by E19; N `2 =>`) | `[+ party]` | `[+ party]` | none in the bytes accepted. Read-by unchanged |
| `authors` | 3 / 3 | yes / yes (C `? 3 => [+ uint]`; N `3 => authors`) | `[+ uint]` | `authors` = `[+ uint]` | none in bytes |
| `body` | 4 / 4 | yes / yes (C `? 4`; N `4 =>`) | `body` | `body` | none |
| `relies_on` | 5 / 5 | "if anything else is used" / "where anything else is used" | `[+ any]` | `[+ any]` | read-by adds 5.12 |
| `completion` | 6 / 6 | no / no | `socket` | `socket` | read-by adds 5.1 |
| `powers` | 7 / 7 | no / no | `[+ power]` | `[+ power]` | NEW adds "and how it ends (rule 5.6.4)" |
| `keeper` | 8 / 8 | no / no | `keeper` = `[+ hash]` | `[+ hash]` | none |
| `anchoring` | 9 / 9 | no / no | `hash`, "the anchoring … by its identifier" | `hash`, "the record … by its identifier: the socket of task 11, at key 9" | bytes same; NEW calls the field a socket (see §6) |
| `bake` | 11 / 11 | no / no | `hash` | `hash` ("(Envelopes, type 0)") | none |
| `bake_at` | 12 / 12 | exactly when `bake` is present (both) | `hash` | `hash` | read-by "a client; 5.13" becomes "5.13; the chain line" |
| `condition` | 13 / 13 | no / no | `socket` | `socket` | none |
| `previous` | 19 / 19 | yes / yes | `[] / [hash]` | `previous` = `[] / [hash]`; not `[]` on Terms is invalid | bytes same; NEW adds an invalid case |
| keepers' socket | 20 / 20 | only beside 8 (both) | `socket` | `socket` | none |
| `closing_pointer` | 21 / 21 | no / no | `[+ hash]` | `[+ hash]` | none |
| `amount` | 22 / 22 | no / no | `amount = [ unit: hash, value: uint ]` written here | "`amount` (Money, §3)" (Money writes `[ unit: hash, value: uint ]`, NEW line 936) | none in bytes |
| `for` | inside 11 / inside 11 | no / no | the root | the root | none |

Retired Terms keys: CURRENT "0, 1, 10, 14, 15, 16, 17, 18"; NEW "0, 1, 10 and 14 to 18". Same.

**Statement (type 1).**

| Field | Key C / N | Required C / N | Value: CURRENT | Value: NEW | Difference |
| --- | --- | --- | --- | --- | --- |
| `terms` | 1 / 1 | yes / yes | `hash` | `hash` | read-by: a list becomes "every subsection" |
| `kind` | 2 / 2 | yes / yes | `kind` | `kind` | **byte difference, below**; read-by adds 5.12, drops "task 23" |
| `content` | 3 / 3 | "as the kind requires" (both) | `any`; "never for 0, 1 or 3"; "optional, any value, for a contest and for a kind a cMIP defines" (E20) | `any`; "never for kind 0, 1 or 3; optional for kind 2; as the kind says for a socket" | For a cMIP kind, CURRENT made it optional in the bytes; NEW says "as the kind says" without saying what follows from absence |
| `previous` | 6 / 6 | yes / yes | `[] / [hash]` | `previous` | read-by adds 5.12 |
| `relies_on` | 8 / 8 | if/where relied on | `[+ any]` | `[+ any]` | read-by adds 5.12 |
| `settlement` | 9 / 9 | no / no | `hash` | `hash` | NEW: a non-receipt is not valid |
| `resolves` | 10 / 10 | exactly for kind 3 (both) | `[+ hash]` | `[+ hash]` | none |
| `continues` | 11 / 11 | exactly for kind 3 (both) | `hash` | `hash` | none |
| `role` | 12 / 12 | in an assent that fills a spot (both) | `uint` | `uint` | NEW: a `role` naming no role is invalid |
| `for` | inside 11 / inside 11 | no / no | | | none |

Retired Statement keys: CURRENT "0, 5, 7; and 4"; NEW "0, 4, 5 and 7". Same.

**Kinds of value (CDDL), byte for byte.**

- `socket`: CURRENT `socket = [ cmip: any, params: any ]   ; exactly two items`; NEW `socket = [ cmip: any, params: any ]   ; exactly two items; cmip: a fingerprint (rule 5.2.1)`. Same rule; the comment differs.
- `body`: same rule (`body = [ words: any, socket ]`); the comment differs ("(E5)" becomes "a fingerprint (rule 5.2.1)").
- `party`: same, byte for byte, but the comment `; a role (E10)` becomes `; a role`.
- `role`: same rule; the comment "keys 0 (sort) and 1 (what) retired, never given again under SPEC_DRAFT_26 (section 2)" becomes "keys 0 and 1 are not written, and never reused".
- `authors`: same rule; "(E18)" dropped.
- `power`: same rule; comments drop "(task 23)", "(below; E28)", "(replaces)".
- `layer-type`: identical.
- **`kind`: differs.** CURRENT `kind = 0 / 1 / 2 / 3 / [ cmip: hash, params: any ]`; NEW `kind = 0 / 1 / 2 / 3 / socket`, socket being `[ cmip: any, params: any ]`. A Statement whose kind is `[x, p]` with `x` not 32 bytes is **not an Agreements act** under CURRENT and **is an Agreements act** under NEW. NEW's 5.2.1 says it "MUST be named by fingerprint" but writes the invalid answer for "Terms" only, and NEW's invalid list names "a cMIP in any socket … named by anything but a fingerprint (rule 5.2.1)".
- `previous`: identical.
- `keeper`: CURRENT a named rule `keeper = [+ hash]`; NEW inline `[+ hash]`. Same bytes.
- `amount`: CURRENT defined here; NEW by reference to Money, §3. Same bytes.
- Lists, sets, `parties` order, duplicate party, the root in both `closing_pointer` and `relies_on`: identical wording. Canonical text: same rule, cited to "Envelopes, rule 5" in CURRENT and to "the frame, §3, Text in an act" in NEW.
- The pair: CURRENT "A pair whose `spec` is this part's own specification is not an Agreements act (E28)"; NEW "A pair whose `spec` is this part's own name is not an Agreements act". Same. The stated cost moves to NEW §6, worded "every pair is unchecked as to it" where CURRENT had "every pair gets the 'not held' note".

**The not-an-act list.** NEW's list holds every form of CURRENT's first row, and also writes out `objects`, an empty list, a set out of order, `content` on an assent, counter signature or resolve, and `continues` not among `resolves` (CURRENT had these under E3, E18 and E20 and the Statement table). The one form CURRENT has and NEW lacks is a cMIP-kind written with a non-hash cMIP (the `kind` difference above). No other byte differs.

**The invalid list, and its order.** CURRENT: case 2 (5.2.1 in field order, then 5.2.2, then 5.2.6 per power), case 3 (roles: spot lacking or not by fingerprint), case 5 (5.3), case 6 (5.7), case 7 (5.8.4), case 8 (5.8.6), case 9 (5.2.4 Statements). NEW: 5.2.1; 5.2.2 with 5.2.4; 5.2.6; 5.3.1; 5.7.1 (Terms `previous` now included); 5.8.4 with 5.8.6; 5.10.1; 5.10.2 (new); the frame's cases. Differences: (a) a role with no spot socket moves from before the authors to after 5.8.6, so the first-named fault differs for Terms with both faults; (b) a Statement's route moves from last to second; (c) CURRENT's field-by-field and per-power order inside case 2 is gone; (d) case 8's "another anchoring than theirs" is no longer invalid; (e) two invalid cases are added (Terms `previous` not `[]`; a `role` naming no role).

**Not read.** CURRENT: only "An entry of `relies_on` that is not a fingerprint". NEW adds the words, a socket's parameters, `content` and a hint.

## 3. Header lines A1 to A8, and tasks 11 and 18 to 24

All eight lines are in both. The column "Statement or pointer" is called "kind" in NEW, and "#" is called "line". CURRENT's lines C3, C4, C5 and D1 are NEW's kind, text and chain lines and "the cMIP's own lines (Development)".

- **A1.** CURRENT: "`spot`, and `under` and the cMIP of its spot … shown through the spot's D group". NEW: "`spot`, a space, `under`, a space and the `mspec` of the cMIP of its spot … shown through the cMIP's own lines (Development)". NEW fixes the cMIP's form as `mspec`, where CURRENT left it unwritten. Text: NEW `party 1, spot under mspec1…`, with the position counted from 1 by the frame ("A position that the bytes count from 0 MUST be shown counted from 1", NEW frame §7). CURRENT's line gives "its position" with no counting rule in the chapter, so for the first party it produces `party 0, …` or `party 1, …`, depending on CURRENT's frame (not read). The signer and agreement forms are the same: `signer mid1…`, `agreement mact1…`.
- **A2.** Same output, `agreement mact1…`. What a client shows beside it: CURRENT names "of a Money act, Money's answer"; NEW "of an act of another layer, that layer's answer". NEW 5.6.1(c) now counts an act carrying `for` in its signer's name, while A2 keeps "never `you` of its signer, in whose own name the act is not made" (§6 below).
- **A3.** Same output: `conditions exist under mspec1…` or `empty`. Beside it: "with its reason" becomes "with its ground"; "beside the D1 line of the body's socket" becomes "beside the body's socket as the cMIP's own lines show it".
- **A4.** Same output (the identifier in the anchoring task's form, or `none`); "the anchoring the Terms name" becomes "the record". The note on what is never a line widens from dissolving acts to "an act under the Terms, an act that would dissolve the agreement among them".
- **A5.** Identical: `mact1…`.
- **A6.** Same output; CURRENT's parenthesis "(its specification)" after the unit's `mact` is dropped.
- **A7.** CURRENT: "each keeper's identifier, in the form E6 fixes"; NEW: "each keeper's identifier, `mid`". E6 fixes the bytes (the operator's identity hash), not a human form, so NEW is the first to fix the text: `keepers: mid1…; mid1…; at how many: under mspec1…`, or `…; at how many: empty`, or `none`. "shown by the cMIP's D5 line" becomes "shown through the cMIP's own lines".
- **A8.** CURRENT: "`party` and the position of the role …". NEW adds "counted from 1 (the frame, §7)". Text in NEW: the role at byte position 2 shows as `party 3`.
- **No line.** CURRENT: authors, a settlement or closing pointer as a line of its own, the verifier's answers. NEW: "no line translates `authors`, `completion`, `powers`, `relies_on`, `closing_pointer`, `bake_at`, `previous`, a Statement's `content`, `settlement`, `resolves` or `continues`". CURRENT marked `completion`, `powers`, `body`'s socket and `condition` "(header: D1)". NEW writes each cMIP "by its fingerprint with the tasks it fills" and drops the D group.
- **The kind line** is new in this chapter: "`Agreements, ` and its type's name … a Statement adds `, ` and its kind: `assent`, `counter signature`, …" (with a space, where the CDDL comment and the Statement table write `counter_signature`).
- **Matching.** Same rule (an A8 is matched against the A1 entry, matching only for a `spot`). CURRENT's "a D group against the group whose D1 names the same cMIP" is gone.

**Tasks.**

- **11, Anchoring.** It is not in CURRENT's table, where it is "Envelopes, task 11" throughout. NEW makes it Agreements' own row: asked through "Terms, `anchoring`"; "Is this act anchored to the record the Terms name, and at which point of it?" It produces the point, as anchored, and the order of two anchored acts. ADDED, and the owner changes.
- **18, Body.** Accepts adds "Money's answers on the receipts Statements name in `settlement`…". Produces: CURRENT "as anchored to the anchoring its Terms name" in every case; NEW "as anchored where the Terms name a record". **Changed ground:** CURRENT "where the Terms name an anchoring, the anchored Statement naming the receipt (5.9.1), otherwise the invoice end, its order by knots (5.13)"; NEW "the Statement naming the receipt, as anchored where the Terms name a record, and otherwise that Statement ordered by knots". "met may be answered" becomes "met MAY be answered".
- **19, Completion.** Accepts adds "and the Statements within them". Empty adds "for Terms carrying `for`, nothing, and the Terms are not shown as that agreement's". "the same output for the same inputs, for anyone" moves to the section's head.
- **20, Power.** The question drops "and in its parties' names". Accepts adds "the power's parameters, which say whether and how the power ends (rule 5.6.4); it may read the acts held, other agreements' Terms among them". Produces adds "and whether the power has ended". For `resolves`, "which one is accepted" becomes "which tip continues".
- **21, Ending condition.** Accepts adds "the record the Terms name, through task 11". Otherwise the same.
- **22, Spot.** Accepts adds "the assents whose `role` names it, and the other acts of a would-be holder". The cited rule for "a dissolved agreement's spots take none" is 5.10.2 in CURRENT and 5.5.4 in NEW.
- **23, Kind.** Same. CURRENT's sentence "A kind's cMIP declares what it needs as every cMIP does (Development, §3, field 14; 5.8.4)" shortens to a cite of rule 5.8.4.
- **24, Keepers.** Same.

## 4. Citations

**(a) NEW, lines 1 to 1082, every reference to Agreements.**

Each of these lands on something NEW's chapter holds, with the same meaning:

- Frame lines 19 and 23 (the layer list and the direction).
- Line 154 (route: "Terms by `body`; a Statement through the Terms it names"), though see §6 on not valid against invalid.
- Line 160 (valid under the cMIPs: §4's head).
- Line 169 (disputed: 5.12.10, 5.5.3).
- Line 170 (dissolved and met: 5.5).
- Line 174 (keepers, how many and which: 5.8.3).
- Line 175 (as anchored: 5.8.5).
- Line 177 (per anchoring: 5.8.5).
- Line 178 (relied on, set aside: 5.12.6).
- Lines 215 to 225 (tasks 11, 18 to 24: §5).
- Lines 227 and 257 ("(Agreements, task 11)": the task 11 row).
- Line 231 (header lines: §3).
- Line 236 (`for` "in Agreements' form": A2).
- Lines 243 and 865 (keeper: 5.8.1).
- Line 678 (Text: show the text "where the act is of Agreements": 5.2.4's pointer to Text, rule 6).
- Line 897 (holding from the baker: 5.13.4).
- Lines 906, 921, 969, 1038, 1050 and 1064 (the act of Agreements an invoice `serves`: 5.13.2).
- Line 936 (amount in Terms: key 22).
- Line 942 (an invoice's route through the served act: §3 route).
- Lines 1009 and 1014 (M3 and the two answers: §3, 5.6.1(b)).
- Lines 1030 and 1036 (disputed, counts through power: 5.12.10, 5.6.1).
- Line 1054 (invoice end made for an agreement: 5.6.1).

Lines 548, 723, 1024 and 1058 are general ("that is Agreements'") and land on no rule in particular.

Lines landing with a difference:

- **Line 135**: "Only Agreements reads an anchoring, through its socket (§6, task 11)". NEW §5 says `anchoring` "names the record and not a cMIP", which under the frame's §6 is not a socket, while NEW's Terms table calls it "the socket of task 11".
- **Line 152** (frame §4, `for`): "Whether it counts there is Agreements' answer, valid or not valid (§5), by the power that agreement's own Terms give and by no other act." NEW 5.1.2 lets an agreement count with no power, by every signer, and NEW 5.6.1(c) counts an act carrying `for` "with no power asked", in the signer's name.
- **Line 1028** (Money): "Who writes an agreement's first payee pointer, and what resolves a fork of its pointers where no rotation applies, are Agreements'". NEW's chapter has no rule naming payee pointers' first writer or a fork of pointers. It lands only on the general power (5.6.1(b), pair sorts).

No reference of the form "rule 5.n.m" without the word "Agreements" occurs in NEW lines 1 to 1082.

**(b) CURRENT, whole file, matching lines only.**

| Line | Cites | In NEW, same number and subject? |
| --- | --- | --- |
| 207 | Agreements, §2: what an agreement is; a mandate | Yes: §2 Agreement; a mandate is defined inside the Power bullet |
| 229 | rule 5.5.3: dissolved, met | Yes |
| 230 | rules 5.12.10 and 5.5.3: disputed | Yes |
| 231 | rule 5.8.1 (keepers "how many of them and which") | 5.8.1 exists (keeper as a relay); "how many and which" is in 5.8.3 in NEW, and was in 5.5.3/5.8.3 in CURRENT too |
| 231 | rule 5.8.5: as anchored, per anchoring | Yes; NEW 5.8.5 is the first to write per anchoring |
| 231 | rule 5.12.6: relied on, set aside | Yes |
| 249 | rule 5.12.10 | Yes |
| 276 | rule 5.8.5; "**Anchoring** (§3) is task 11, Envelopes'" | 5.8.5 yes; task 11 is Agreements' in NEW: the owner differs |
| 300 | Agreements, §3, "The header lines" | §3 exists; the heading reads "Header lines of Agreements" in NEW: the quoted title does not match |
| 842 | Agreements, 5.5 | Yes |
| 1038 | Agreements, §2 (Statements); Agreements, 5.2.2 ("the words the Terms' route finds") | §2 yes; 5.2.2 yes (the words are a Text act; the route itself is 5.2.4) |
| 1092, 1298 | rule 5.8.1 (keeper's role) | Yes |
| 1316 | rule 5.12.10 | Yes |
| 1320 | rule 5.8.5 (Terms by `anchoring`) | Yes |
| 1477 | Agreements, §3 (assents, `terms`) | Yes |
| 1506, 1528, 1567 | rule 5.6.1(b) | Yes: 5.6.1(b) holds the act carrying `for` through a power |
| 1508 | Agreements, 5.1; rule 5.6.1(b); §3, `powers` | Yes (5.1.2's closing paragraph; 5.6.1(b); `powers`) |
| 1522 | rules 5.5.3 and 5.12.10 | Yes |
| 1561 | rule 5.13.2 (receipt → invoice → act → Terms) | Yes |
| 2006 | the style "Agreements, 5.n.m" | NEW writes "rule 5.n.m": the citation form differs |
| 2016 | Agreements, §2: keeper, Statement | Yes |
| 2020 | Agreements, §2: kind "what the thing is" | Partly: NEW §2 Statement uses "a kind" without defining it; CURRENT §2 had "Its **kind** says what it is" |
| 2073, 2217 | Agreements, 5.8.4 ("so that a Terms act that lacks one is invalid as Agreements says") | Yes |
| 2113 | Agreements, §2: keeper role | Yes |
| 2129 | Agreements, §3: power sort names | Yes (Kinds of value) |
| 2151, 2191 | Agreements, §3: core words; sockets only | Yes |
| 2169, 2211 | Agreements, 5.5 | Yes |
| 2229 | Agreements, 5.8.4: "a need that depends on its parameters is not declared in bytes, and what then follows is the cMIP's own answer in its socket, not Agreements' invalid" | **Different subject treatment**: NEW 5.8.4 says "the need may depend on the socket's parameters. Where the Terms do not supply it … the Terms are invalid" |

## 5. Differences of answer word or strength

**Answer words.**

1. 5.4.5, no order shown between a counter signature and the completing assents. CURRENT: the Terms are "**not shown** as complete". NEW: "the Terms are not complete".
2. 5.7.1, a Terms act whose `previous` names an act not held. CURRENT: the act counts, the line is "**unchecked** before it". NEW: "Terms carrying anything else [than `[]`] are invalid".
3. 5.8.6, a condition on another anchoring than the one stated. CURRENT: "the Terms are **invalid** (case 8)". NEW: "set aside", "answer unchecked" (5.8.4).
4. 5.8.5, Terms not yet anchored. CURRENT: "**not shown**, **as anchored**". NEW: "not shown, with the reason" and no qualifier. The same holds in 5.6.4 for an unanchored act ("**not shown** … **as anchored**" against "not shown").
5. 5.12.4 / 5.12.7, a resolve that fails other than by "nothing to resolve". CURRENT: "**not shown**, with the reason it fails". NEW: "a resolve that is neither is shown, and resolves nothing".
6. 5.12.3, a line fork not shown after the ending. CURRENT: "the agreement is **not shown** as dissolved". NEW: "the ending condition is not shown met".
7. 5.14.1, a contest without standing. CURRENT: "**not shown** for it as an act of the agreement, naming 5.14.1". NEW: "is shown and is no act of the agreement" (no answer word for that question).
8. 5.6.1(b), a signer who is no known party. CURRENT: the act does not count (no word). NEW: "not valid".
9. 5.9.1, a `settlement` naming a held non-receipt. CURRENT: none. NEW: "not valid".
10. 5.10.7, a proof naming other Terms. CURRENT: none. NEW: "not valid".
11. 5.10.2, a `role` naming no role. CURRENT: none. NEW: "invalid".
12. 5.1.1, `for` Terms with an empty completion. CURRENT: none. NEW: "not shown as that agreement's".
13. 5.2.5, words not held. CURRENT: only "whether the Terms are invalid under 5.2.2 is **unchecked**". NEW: "every answer that rests on them is unchecked".
14. 5.6.1(c), an act carrying `for` that would dissolve. CURRENT 5.6.3: "never in its signer's own name". NEW: counts "in the signer's name".
15. §3 `kind`, a cMIP-kind not named by a hash. CURRENT: not an Agreements act. NEW: an Agreements act (its answer is §6, item 10).
16. 5.5.2(e), the default met. CURRENT: "A verifier answers **valid**, naming the default". NEW: "the condition is met" (no word).
17. 5.12.10, an obligation on a disowned pointer. CURRENT: "disputed: neither met nor not met". NEW: "is disputed" (the frame's word only).

**MUST, MUST NOT, SHOULD, MAY.**

- MUST in CURRENT, no keyword in NEW:
  - 5.2.2 "MUST be a Text act … MUST name it in `body`".
  - 5.3.1 "`authors` MUST name".
  - 5.5.2(c) "MUST answer … MUST name".
  - 5.6.4 "A verifier MUST answer from the order".
  - 5.7.1 "Every act … MUST name in `previous`".
  - 5.10.1 "A role … MUST name its spot socket".
  - 5.12.3 "MUST answer **fork** … MUST NOT choose" (still in NEW 5.12.1).
  - 5.12.4 "A resolve MUST name every tip".
- MUST NOT in CURRENT, gone in NEW:
  - 5.2.3 "a verifier MUST NOT read it as part of them".
  - 5.10.6 "A verifier MUST NOT read any ending condition's answer as reaching an unknown party's filling".
  - 5.13.2 "A verifier MUST NOT read an act as having relied on an act it does not name".
  - 5.1.2 "these rules MUST NOT be read as making an agreement's signing need …" (now reversed).
- MAY in CURRENT, gone in NEW:
  - 5.12.4 "MAY name more acts than the tips".
  - 5.13.4 "A verifier MAY give that order as **shown**".
  - Permission MAYs on Terms: 5.5.4 "Terms MAY carry", 5.8.1 "Terms MAY name", 5.9.1 "A Statement MAY name", 5.9.2 "Terms MAY carry", 5.12.5 "Terms MAY give" (the fields are optional in the CDDL).
- No keyword in CURRENT, MUST or MUST NOT in NEW:
  - 5.1.1 "a verifier MUST read its assent … as acts carrying `for`", "MUST NOT read that agreement's Terms in turn".
  - 5.1.2 "A verifier MUST read the Terms".
  - 5.2.2 "A verifier MUST read the words through the cMIP … MUST take that answer".
  - 5.2.3 "MUST name each entry".
  - 5.2.5 client "MUST NOT read … MUST show".
  - 5.4.1 "MUST answer not shown".
  - 5.5.2 "MUST take the cMIP's valid".
  - 5.5.3 "MUST answer dissolved only where".
  - 5.5.4 "MUST then put … MUST answer".
  - 5.6.1 "MUST answer valid … MUST leave".
  - 5.6.3 "MUST NOT later be counted".
  - 5.7.1 "MUST check".
  - 5.8.3 "MUST take".
  - 5.8.4 "MUST NOT lean … MUST set aside".
  - 5.8.5 "MUST count … MUST count nothing … MUST give it per anchoring … MUST NOT order".
  - 5.10.2 "MUST take".
  - 5.12.4 "MUST count".
  - 5.12.5 "MUST take".
  - 5.12.9 "MUST show".
  - 5.13.1 "MUST read every such knot".
  - 5.13.3 "MUST NOT order".
  - 5.13.4 "MUST answer whether the Terms hold from the baker".
- may to MAY: task 18 "met may be answered" becomes "met MAY be answered"; 5.9.2 "MAY answer met".
- SHOULD: none in either chapter.

## 6. Internal consistency of NEW

Contradictions, each quoted with both places:

1. **One level.** 5.1.1: "where a party of those Terms is itself an agreement, the verifier MUST NOT read that agreement's Terms in turn". 5.1.2: "one act by each known party of x … a known party that is an agreement signing in turn as this rule says". For x to have signed, the verifier must read whether the inner agreement signed, which is 5.1.2 applied to the inner agreement's Terms.
2. **The signer of `for` Terms as known party.** 5.3.1: "their signer is its delegate, a party only where `parties` names it". §2 Known party: "a party named in `parties` as a signer or as an agreement, the signer of the Terms among them (rule 5.3.1)". 5.4.3: "the parties `parties` names as signers or as agreements, the signer of the Terms among them, and no one else". §2 Author: "a known party that wrote the Terms: the signer of the Terms act, and each party `authors` names", against 5.3.1, where the author of `for` Terms is "the agreement they are made for".
3. **A state between.** 5.4.1: before completion "the agreement is neither dissolved nor not dissolved". 5.5.1: "An agreement is dissolved or not dissolved: it has no state between".
4. **Nothing new after dissolution, and the contest.** 5.5.4: "Once an agreement is dissolved, no act within it counts for anything new". 5.14.1: a contest "is made within any agreement, whether the agreement is dissolved or not … It counts as an act of the agreement only from one with standing in it".
5. **`for` acts in the signer's name.** 5.6.1(c): "An act carrying `for` that would dissolve the agreement it names … counts in the signer's name". A2: "never `you` of its signer, in whose own name the act is not made". The frame, §4: "An act that carries `for` is made in that agreement's name … by the power that agreement's own Terms give and by no other act" (5.6.1(c): "with no power asked").
6. **`closing_pointer` as reliance.** 5.12.6: an act rests on another where it names it in "… `closing_pointer`, `bake_at` …"; §2 Reliance: "a party's naming of an act in a field of an act of its own … an act so named is one the party's act **rests on**"; 5.12.6: "A party relies on an act only by an act of its own that rests on it". Against 5.13.2: "as relied on, not as no longer valid; `closing_pointer` alone says that", and the chain line in §3 and the frame, §7: "`closing_pointer`, which says 'no longer valid', apart from every other field, which says 'relied on'".
7. **Is `anchoring` a socket?** Terms table: "the record this agreement's acts are anchored to, by its identifier: the socket of task 11, at key 9". Kinds of value: "An identifier, of a keeper or of a record, is `hash`" (a socket is `[ cmip, params ]`). §5's head: "task 11 through `anchoring`, which names the record and not a cMIP (the frame, §6)" after "Each task below is asked through the socket its row names". The frame, §6: "Every field of an act that names a cMIP as the answer is a socket, and nothing else is: a field that names a relay, a Module or an act is not." The frame, line 135: "through its socket (§6, task 11)".
8. **Not valid or invalid, for no route to a text.** The frame, §4: "An act of those four layers whose fields reach no Text act is not valid". NEW §3 route and 5.2.2/5.2.4: "reach none and are invalid (rule 5.2.4)". (The frame's §5 lets a part say invalid "of one of its checks", but §4 names this check and gives not valid.)
9. **The word fork.** The frame, §5: "fork: two held acts of one chain name the same predecessor (§3, Fork)". NEW §3: "this part defines no chain", and 5.12.2: "This part knows two kinds of fork", the second being two acts that would dissolve, which need not name one predecessor.
10. **A kind's socket by fingerprint.** 5.2.1: "every cMIP named anywhere in a Terms act, a role's spot socket and a kind's socket among them". A kind's socket is in a Statement, not a Terms act. The invalid sentence that follows names only "Terms whose `body` … or a socket of which names its cMIP, by anything but a fingerprint". With `kind = … / socket` now admitting any `cmip`, a Statement's non-fingerprint kind-cMIP has no stated answer, against the invalid list's "a cMIP in any socket … (rule 5.2.1)".
11. **Tip and fork of the dissolution.** §2 Tip: "of a dissolution, each act that would dissolve the agreement with no order shown between them". 5.12.2: "between which no order is shown, or each of which is shown after the other".

Rule numbers cited for a subject the cited rule does not hold:

- 5.10.7 "its holder's standing to contest ends with it (rule 5.14.1)": 5.14.1 gives standing to a holder "whose own obligations under it the body's cMIP answers met" and says nothing of standing ending.
- Terms table, `powers`: "an act counts where the cMIP of any one of them answers valid (rule 5.6.1)". "any one of them" is in 5.1.2; 5.6.1 says "a power of those Terms, of the act's sort, answers valid".
- Answers paragraph, not valid: "a filling the spot's cMIP answers not valid (rule 5.10.2)". 5.10.2 has no not valid.
- Answers paragraph, shown: "a resolve that no one may make (rule 5.12.4)". 5.12.4 says "a resolve that is neither is shown, and resolves nothing", not a resolve no one may make.
- §2 Known party "(rule 5.3.1)": who the known parties are is written in 5.4.3. 5.3.1 has the signer as first author.
- 5.2.4 "An assent rests on the Terms … and, through their `body`, on the words (rule 5.12.6)". 5.12.6: "A party's act rests on nothing it names only in `content` or in the words", and its field list does not include `body` of another act.

Terms used before or without definition in NEW:

- "shared act" (5.12.1 "the line at its last shared act", 5.12.4, 5.12.7): not defined (CURRENT §2 defined it).
- "built on" (5.12.3 "what is built on each"; answers paragraph): not defined. NEW defines "rests on" (5.12.6) instead.
- "set aside", as what happens to a tip (5.12.4 "the other tips are set aside"; 5.12.6): the frame defines only the qualifier "relied on, set aside".
- "the spot's conditions" (5.10.3, 5.10.7): not defined.
- "proof", of a filling: first used in 5.8.5 ("those its proof names (rule 5.10.7)"), explained only later, in 5.10.2 ("the acts the filling rests on"). §2 defines filling and holder without it.
- "the four words" (Kinds of value, power and kind): never named as such. The comment lists them, with "resolves" for the power sort and "resolve" for the kind.
- "kind" of a Statement (§2 Statement, "a Statement of a kind a cMIP defines"): used in §2 before Kinds of value says what a kind is.
- "sort" (§2 Power, "a sort and a socket"): used in §2 before Kinds of value defines it.
- "a filling … its `terms`" (5.10.7 "Terms other than those its `terms` names"): §2 defines a filling as "the act … by which a signer or an agreement fills it", and 5.10.2 lets an agreement fill by an act made for it. Not every such act need carry `terms`, so "its `terms`" is undefined for those.
- The default counter-signature wording in §3's kind line, `counter signature` (with a space), against the format's `counter_signature`: two spellings of one kind, the first not defined as the second.
- Not a contradiction, but no clause of 5.6.1 says in whose name a Terms act carrying no `for` counts. 5.6.1(a) is limited to "A Statement carrying no `for`", while 5.5.4 and 5.5.2(e) count the signatures on such Terms ("each party by its own key").
