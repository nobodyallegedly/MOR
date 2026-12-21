# The rewrite: Agreements. The writing session's report

*A record of work, the writing session's. Nothing in it is a decision; what it marks open is for the MOR lead, and what it sets apart is for Nobody, allegedly.*

## In plain words

Agreements is the chapter of the MIR that says how people, and agreements themselves, bind themselves on MOR. It has two acts. Terms begin an agreement: they name who is bound, the Text act that holds the words, and, in sockets, the cMIPs that answer every question the words raise. Statements are made within Terms: an assent, a counter signature, a contest, a resolve, or a kind a cMIP defines. The core reads none of the words. It computes a few things from the bytes: whose assents complete the Terms; in whose name an act counts, through a power the agreement's own Terms give; whether an agreement is dissolved, which takes the ending condition met and every obligation met, the cMIPs answering both; which acts are a fork, and what resolves one; which acts are disputed, when a signer's rotation drops an act another party relied on, named with both names and never a fault; where an act must be fetched from, the keepers, and when it counts, once anchored where the Terms name a record. Everything else is a cMIP's answer. The chapter opens with the warning that it is not to be used bare: what an agreement does is always a cMIP's answer.

The chapter was written without reading the current one, from the frame, the five chapters before it, the ledger under the rule of generations, and the current chapter's field tables, kinds of value, header lines and tasks as data. A fresh reader then compared it with the current chapter, quoting its key phrases; what the current chapter held and no decision had dropped went back in, written fresh; what a decision dropped stayed out. A second fresh reader compared the restored chapter. A third, given only the new document, answered five questions. A script checked the text.

## What the chapter holds

- **The warning** at the head, once, in the MIR's voice.
- **§1 Purpose**: what the part gives, what it reads of each other part and of Development, and that of a cMIP's answer it states only that it is given with its ground and plugged in.
- **§2 Definitions**: agreement and root, Terms, Statement, party with role and spot, known and unknown party with filling and holder, author, assent and counter signature, completion, power with delegate, delegating and mandate, ending condition, obligation, closing pointer, keeper with the keepers' socket and "at the keepers", record and unanchored Terms, tip, resolve, contest, reliance and "rests on", settlement; disputed and the three qualifiers left to the frame.
- **§3 The data**: the conventions (two types, no tag, no `objects`, the kind line, the route to a text, the chain line, matching), the kinds of value with their CDDL as the data gives them, the two payload maps with every key and the retired keys, the two field tables, the not-an-act, invalid and not-read lists with "one fault, one rule", and the header lines A1 to A8.
- **§4 The validity rules**: fifty-three numbered entries under the current chapter's fourteen subsections and numbers, the not-written numbers named where they fall, then the answers paragraph listing every answer word by case.
- **§5 The tasks**: 11 Anchoring, 18 Body, 19 Completion, 20 Power, 21 Ending condition, 22 Spot, 23 Kind, 24 Keepers, each with its one question, what it accepts and what it produces.
- **§6 Open technical parameters**: the fingerprint, the keys, how Terms name their record, the anchoring cMIP's proof, a cMIP's declaration of needs and parts, the pair's `spec` with the vectors' stand-ins, no bound.

## Rules by number

| rule | heading | what it decides |
| --- | --- | --- |
| 5.1.1 | An agreement is a party wherever a party can be | named in `parties`, filling a spot, authoring Terms by `for`; Terms carrying `for` are the agreement's where their completion's cMIP says so; one level |
| 5.1.2 | How an agreement signs | through a power of its own Terms; with no power, by every one of its signers, not shown until then; no vault, routing declaration or rotation |
| 5.2.1 | Named by fingerprint | the words, `relies_on`, every cMIP; invalid otherwise, an unread entry excepted |
| 5.2.2 | The words are a Text act | invalid where held and no Text act; read only through the body's cMIP; the obligations part |
| 5.2.3 | What the Terms use, and nothing else | `relies_on`; an entry that is no fingerprint not read and named; not held, unchecked |
| 5.2.4 | Every act finds its text | by `body` or through `terms`; invalid for the wrong kind; an assent rests on the words |
| 5.2.5 | Words not held | unchecked with a note of what is lacking; left out or disowned, rule 5.12.10; the words change no answer by themselves |
| 5.2.6 | The pair | `spec` as Development names it; invalid for a held non-specification, unchecked when not held; matched by `spec` and `type` |
| 5.3.1 | No Terms are nobody's | the signer is the first author and must be a signer-party; `authors` faults invalid; `for` Terms have the agreement as author |
| 5.4.1 | Nothing counts before the completion | the completion's cMIP; the default; not shown, never not valid; everything under incomplete Terms not shown |
| 5.4.3 | What an assent counts for | only while complete and not dissolved; in whose name; the known parties |
| 5.4.5 | What a counter signature cancels | one assent, its own or in the same party's name; cancels where not shown after the completion, and where no order is shown |
| 5.5.1 | Nothing is replaced | no act changes the Terms or continues an agreement; dissolved or not dissolved, no state between |
| 5.5.2 | The ending condition | (a) what it is given and what is left out, (c) not valid, (d) valid, (e) the default, (g) unchecked; (b) and (f) not written; stated cost |
| 5.5.3 | No dissolving with an obligation not met | dissolved only with the condition met and every obligation met; disputed as shown; where a dissolution stands; answers of absence as shown |
| 5.5.4 | The closing pointer | two things and no more; counts once complete, wherever kept; never a filling; after the dissolution nothing counts anew |
| 5.5.5 | Which dissolution is first | by the record where named, the same point the record's or the task's; by knots otherwise; both ways or no order, a fork |
| 5.6.1 | Two names, and one answer | (a) no `for`, the signer's; (b) `for`, a known party under a power, both answers beside each other; (c) a dissolving act in the known party's name |
| 5.6.3 | In whose name, and no later delegation | no later counting for anyone; a power binds the agreement; a mandate; a filling gives no power |
| 5.6.4 | A power, against the agreement's end and its own | before the dissolution counts, after not valid, no order not shown; by the record where named; a power ends as its cMIP answers |
| 5.7.1 | One line per signer, within one agreement | `previous`; afresh in each agreement; `[]` on Terms; wrong `previous` invalid; not held, the act counts and the line is unchecked |
| 5.7.2 | A fork of the line | fork for both; forked assents count for nothing until resolved; not at the keepers no fork; a fork or a key change releases nobody |
| 5.8.1 | A keeper is a relay | lodged, relayed, fetched; no order, no vouching; stated cost of unreachable keepers |
| 5.8.2 | An act exists where the Terms say | counts only at the keepers, acts of other layers made for the agreement included; a copy elsewhere is evidence; unreachable, unchecked with evidence |
| 5.8.3 | How many keepers | the socket's answer; at none not shown, at too few not valid; every answer names how many and which; stated cost of one keeper |
| 5.8.4 | What a cMIP needs | field 14; invalid where not supplied; a kind's need not shown; no leaning on another record |
| 5.8.5 | Anchoring | counts once anchored; unanchored Terms; the later of two anchorings; a filling under its own Terms; contradicting answers unchecked; as anchored; per anchoring |
| 5.8.6 | No stated record, no condition on one | invalid where a cMIP needs a record and none is named; late anchoring not refused |
| 5.9.1 | The settlement is a knot | names a receipt and no more; not valid for a held non-receipt; a payment's place in the order |
| 5.9.2 | The price is a statement of the Terms | held once; another amount counts only where its cMIP answers it equal; met from a receipt is the body's cMIP's |
| 5.10.1 | A role has a spot | the spot socket; no socket invalid; unchecked without the cMIP |
| 5.10.2 | A filling | by the spot's cMIP on a proof with the holder's own act; `role` on the assent; read as a filling, as shown |
| 5.10.3 | Two classes | known parties and fillings' holders; a holder is a party in it from then on, in no other's name |
| 5.10.6 | Nothing that follows reaches a filling | no act, power, agreement, pointer, dissolution or fork; no say in the dissolution |
| 5.10.7 | What a filling has | exactly what its proof's Terms give; obligations to and from it; named with each filling; the tie ends when all are met |
| 5.12.1 | A fork is a fork | neither tip takes effect; the state before stays; MUST NOT choose |
| 5.12.2 | Which forks | a line fork and a dissolution fork, three or more one fork; what is no fork |
| 5.12.3 | Both tips stop | both shown; a late fork does not reach back |
| 5.12.4 | The resolve | names every tip; a line by its signer or a power, a dissolution only a power; set aside; rival resolves a fork |
| 5.12.5 | A power to resolve | who may sign and which tip; reported with the power; not the fork of the assent it rests on |
| 5.12.6 | What others relied on stands | the relying act stands, relied on, set aside, not disputed; what "rests on" means |
| 5.12.10 | A disputed act | left out or disowned, relied on: disputed as shown, both names; Identity's answer beside; a payment on a disowned pointer |
| 5.12.7 | A resolve that resolves nothing | not shown as a resolve; may be a tip |
| 5.12.9 | A client's duty | client conformance: no tip shown as resolved |
| 5.13.1 | The fields that knot | every act id in a field, `prev` and `refs` included; the dissolution changes nothing done before it |
| 5.13.2 | An act names what it relied on | `relies_on` is reliance, `closing_pointer` alone ends; an assent agrees to the bytes; the payment chain |
| 5.13.3 | Act B after act A | one reading of shown after; the six questions; no ordering by a keeper or a sequence; a missing act, unchecked |
| 5.13.4 | Order from naming | after the ending, from naming; holding from the baker, a trace and no right |
| 5.14.1 | Standing, and nothing more | a known party or a filling's holder with its obligations met; otherwise shown and no act of the agreement; changes nothing |

Not written, named where they fall: 5.4.2, 5.4.4, 5.5.2(b) and (f), 5.6.2, 5.10.4, 5.10.5, 5.11 whole, 5.12.8.

## Where the ledger is silent

Each marked "(open: the lead)" in the text, or named here; the chapter writes the least.

1. **How an act is anchored, and how a verifier holds the proof** (§6): the anchoring cMIP's; no act of this part carries it. The ledger of 17 December decided nothing of "a Statement anchors".
2. **Two classes of answer word the current chapter gives that the frame's definitions would give otherwise.** The current chapter answers invalid where the fault is read from another act: a held `body` that is no Text act (5.2.2), a held pair `spec` that is no specification (5.2.6), Terms that do not supply what a cMIP's declaration says it needs (5.8.4, cited by Development as "invalid as Agreements says"), a condition on a record where none is named (5.8.6), a Statement whose `previous` names an act not its signer's (5.7.1). The frame (§5) reserves invalid for what the act's own bytes show. The chapter keeps the current chapter's words, as the Money restore did; the lead decides whether the frame's definition or the chapter's words give way. Asked below.
3. **Terms whose `previous` is not `[]`.** The current chapter has the fact (a Terms act is its signer's first act within the agreement) and no answer word. The chapter writes invalid, by the frame's definition: the bytes alone show it.

## Stops

Where the bare minimum would have changed what a rule decides with no decision, the first draft was put back to the current chapter's decision at the restore. Named, so the lead sees them:

1. **The bytes.** The first draft wrote `socket`, `body` and `relies_on` with `hash` where the current chapter has `any`, left the payload keys to the encoding, allowed `objects`, refused `content` on a contest, and wrote no retired keys. All are the current chapter's again: `any` with the fingerprint rule (5.2.1) and the unread entry (5.2.3), the two maps with keys 2 to 22 and 1 to 12, `objects` refused, `content` optional on a contest, `role` only on an assent, the presence rules for `bake_at` and the keepers' socket, the retired keys named. The keys were not in the data file, which has no key column; they came through the first compare's reading of the current chapter's CDDL, and agree with the keys of the draft-25 code (`core/src/agreements_new/`) read as keys at the start.
2. **Subjects to their numbers.** The data lists the numbers under their subsections and gives no subject per number; the first draft kept the numbers and gave several another subject. The restore put each current subject back at its number (5.2.1 to 5.2.6, 5.4.3 and 5.4.5, 5.5.1, 5.6.3, 5.8.6, 5.10.3, 5.10.6, 5.10.7, 5.12.1 to 5.12.9, 5.13.2 to 5.13.4), and placed the first draft's own content where it belongs: the obligations part in 5.2.2, "the words change no answer" in 5.2.5, the power's end in 5.6.4, the no-release rule in 5.7.2, per anchoring in 5.8.5, the six questions in 5.13.3, holding from the baker in 5.13.4, the fork cases that are no fork in 5.12.2. The current MIR's citations by number (Text to 5.2.2, the frame to 5.12.6 and 5.8.5, Money to 5.13.2 and 5.1, Development to 5.8.4) land again.
3. **Reversed rules put back.** The fallback by which an agreement with no power signs by every one of its signers, and "one signing" (5.1.2); a signer's own resolve of a fork of its line (5.12.4); a power cannot resolve the fork of the assent it rests on (5.12.5); the relying act stands (5.12.6); the client's duty (5.12.9); the counter signature cancelling one assent, and cancelling where no order is shown (5.4.5); no order between an act made for the agreement and the dissolution is not shown, not a fork (5.6.4); 5.6.1(b)'s condition that the signer is an assenting known party, and 5.6.1(c); acts of another layer made for the agreement bound to the keepers (5.8.2); not shown at none of the keepers against not valid at too few (5.8.3); unanchored Terms, the later of two anchorings, a filling under its own Terms' anchoring, contradicting answers unchecked (5.8.5); "answers it equal" (5.9.2); a filling by any act of its holder's own the spot's cMIP names, read as shown (5.10.2); the MUST to name each filling's Terms (5.10.7); "does not reach back" (5.12.3); "may itself be a tip" (5.12.7); `prev`, `refs` and the dissolution sentence (5.13.1); an assent agrees to the bytes, and the payment chain (5.13.2); a contest in a dissolved agreement, unchecked without the cMIP (5.14.1); A1's output, A2's two sentences, A3's "where a dissolution stands", A6's scope over Money's acts, matching A8 against A1.
4. **Answer words put back.** Invalid for the held non-Text `body`, the held non-specification, the unsupplied need and the unnamed record, where the first draft had not valid; "never not valid" at the completion and at the default ending; unchecked where the first draft had shown for a pair that matched no act.
5. **Terms carrying `for`.** The first draft had them count under a power of sort the pair naming this part, which the kinds of value forbid; the current chapter has their own completion's cMIP answer, and so does the chapter now (5.1.1, task 19). Where that socket is empty, the Terms are not shown as the agreement's: the current chapter said only that the default does not reach them.
6. **Known parties.** The first draft's known parties were the signers named; the current chapter's include a party named as an agreement, and the first draft itself spoke of known parties that are agreements. The chapter now says signers or agreements, the signer of the Terms among them (5.4.3).
7. **What stayed out, each by its decision.** Task 20's question no longer asks "in its parties' names" (2 December, no one acts in a person's name). A filling's standing to contest requires its own obligations met (the ledger's "unknown party who fulfilled"). Task 11 is this part's, through `anchoring`, and the word is "record" (17 December). The keeper is a relay with no ordered record (the keeper decisions). A condition may be met from the record with no act of a party (the ending condition decision). The one-keeper stated cost and the default's stated cost (the ledger). Holding from the baker as a trace (20 December). No version, no update, no pin, no stake, no grant, no arbiter, no Control, no clock.
8. **Kept from the first draft as form, no new decision**: the kind line; the closing list of answers; the blanket not shown before the completion (follows from 5.4.1); after the dissolution nothing counts anew (5.5.4); a power ends as its cMIP answers (5.6.4); rival resolves a fork (5.12.4); no ordering by a keeper's word or a sequence position (5.13.3); a non-receipt `settlement` not valid (5.9.1); a proof naming other Terms not valid (5.10.7); `role` naming no role invalid (5.10.2).

## The two compares

**The first** (`docs/mir/next/compare-agreements.md`): every number of the current chapter found, none missing as a row; 5 same (the not-written numbers), the rest changed, most by a subject moved to another number; byte forms changed in `socket`, `body`, `relies_on`, `objects` and `content`; the two CDDL maps and the keys absent; five rules reversed; several invalid answers written not valid; four citations of the current MIR landing on another subject; about 40 checks of the current chapter not found, about 35 of the draft not in the current chapter; four contradictions inside the draft. The restore put back every check it listed except what a decision dropped, as "Stops" says.

**The second** (`docs/mir/next/compare-agreements-2.md`): 56 numbers, 16 SAME, 18 STRONGER, 16 CHANGED, 6 WEAKER, none missing or added as a row; one byte difference, `kind`'s cMIP written `any` where the current chapter has `hash`; 17 differences of answer word, 11 contradictions inside the chapter, 6 cites to a rule that did not hold the subject, and a list of terms used without definition. After it, what needed no choice was put right: the `kind` bytes; the fallback signing's one level and "one signing" by bytes (5.1.2); "MUST name in `body`", a Text act invalid under Text's rules, and the Statement whose Terms reach no text (5.2.2, 5.2.4); the completion's cMIP deciding the signer of `for` Terms (5.3.1); not shown in place of "neither dissolved nor not dissolved" (5.4.1); "not shown as complete" (5.4.5); attempts read alone and together, what was left out said, not valid and valid by name, "by default" (5.5.2); the placing of a dissolution at the later of the condition and the last obligation's ground (5.5.3); the signature test for which attempt is first, and the commentary on an identity's end (5.5.5); any act in its signer's own name, (c) for closing-pointer Terms, never in the signer's own name for `for` (5.6.1, 5.6.3); the order answered under MUST and "as anchored" (5.6.4); the keepers that do not hold an act named, and when a keeper's answer is needed (5.8.3); "not shown, as anchored", a reader's own record as that reader's, the stated cost (5.8.5); another record than the one named, invalid by the bytes (5.8.6); "through nothing the receipt carries", Money's sockets, "answers it equal" alone (5.9.1, 5.9.2); nothing changes a filling but its holder's assent to new Terms (5.10.7); the test for a fork made after the ending (5.12.3); more acts than the tips, the shared act, two `[]` tips, "shown, naming this rule", the follower fork (5.12.4); sort `resolves` for kind `resolve` only, the forked signer's name, the ending not asked (5.12.5); the protected class and "as if the tip had stood alone", `closing_pointer` out of reliance (5.12.6); "neither met nor not met" (5.12.10); the resolve that fails otherwise (5.12.7); order from naming as shown and the three-way test after the ending (5.13.4); the contest after the dissolution and not shown without standing (5.5.4, 5.14.1); the definitions of line, shared act, branch, built on, set aside, attempt, the four words and a filling's proof; the MUSTs, MUST NOTs and permission MAYs the current chapter had; the one-fault order with roles before authors and the pair in the order of `powers`; the six cites.

**What remains different from the current chapter, each with why:**

- Task 11 is this part's, through `anchoring`, and the word is "record": the decision of 17 December.
- Task 20's question no longer asks "and in its parties' names": the decision of 2 December that no one acts in a person's name; the power binds the agreement, and the agreement's Terms bind its parties (5.6.3).
- A filling's holder has standing to contest only with its own obligations met (5.14.1): the ledger's "unknown party who fulfilled".
- The ending condition may be met from the record with no act of a party (5.5.2(d)): the decision on conditions the bytes can check.
- The route that reaches no Text act is not valid, where the current chapter said invalid: the frame's §4 names this check and its word.
- Terms whose `previous` is not `[]` are invalid: no word in the current chapter; asked below.
- STRONGER verdicts: the current chapter's checks written with MUST, MUST NOT or MAY where it had none; the decisions are the same.
- Written here for the first time, as form: the kind line; the closing list of answers; nothing counts before the completion; nothing counts anew after the dissolution, a contest excepted; a power ends as its cMIP answers; the no-release rule; the written per anchoring rule; a non-receipt `settlement` and a proof naming other Terms not valid; a `role` naming no role invalid; rival resolves a fork; holding from the baker as a trace; the one-keeper stated cost; "the delegate is bound by nothing of this part".
- Named for the lead and not changed: `anchoring` called the socket of task 11, the frame's own exception; the dissolution fork beside the frame's same-predecessor fork, which the current chapter also has; Development's line that a need depending on parameters is "not Agreements' invalid", against the current chapter's and this chapter's 5.8.4; "kind" defined in §3 and not in §2, where the current MIR's Development cites §2.

## Citations from other chapters

- In the new MIR (`docs/mir/next/MIR.md`), by the first compare's count: the frame's §3 (only Agreements reads an anchoring, task 11), §4 (`for`, the route to a text), §5 (valid under the cMIPs; disputed and which acts; dissolved, met; as shown with keepers; as anchored; per anchoring; relied on, set aside), §6 (the tasks), §7 (the kind line, the `for` line), §9 (the anchoring cMIP's proof); Envelopes' keepers as relays in a role, and "holds from its baker"; Text's rule 6; Money's §2, §3, rules 4, 8, 11, 13, 15 and the task 18 pointers. All land, two with a note: per anchoring is now written in the frame's own words in rule 5.8.5, and Money's line that who writes an agreement's first payee pointer, and what resolves a fork of its pointers, is Agreements' lands on rule 5.1.2's closing paragraph, which says the core specifies no single way.
- In the current MIR, by the first compare's table: 39 citing lines; after the restore every number cited exists with its subject: 5.2.2 (the words), 5.12.6 (relied on, set aside), 5.8.5 (as anchored, and per anchoring), 5.13.2 (the payment chain), 5.1 (what an agreement has not), 5.8.4 (invalid as Agreements says), 5.5, 5.5.3, 5.12.10, 5.8.1, 5.6.1(b), §2, §3. Task 11 is cited as Envelopes' in the current frame and is this part's here, by the decision of 17 December.

## The stranger's five answers

The file: `docs/mir/next/stranger-agreements.md`, read against the first draft, before the two restores.

1. Terms begin an agreement and name parties, authors, words and cMIPs; a Statement is made within Terms; the signer's publishing is its assent; complete when the completion's cMIP has every assent; the default is every known party. Right.
2. Disputed: a signer's rotation drops an act another party built on, both named, never a fault, settled by the cMIPs; a contest is standing and nothing more, shown, changing no answer. Right, and it saw that disputed does not come from a contest.
3. Ending: two words and no state between; the condition met, then every obligation met; the default; a condition's cMIP; the closing pointer; the order by record or knots. Right.
4. An act `for` an agreement by a non-party: a delegate under a power read from the agreement's own Terms, one level, two answers side by side, binding the agreement and not the delegate. Right of the first draft; the restore put back the current chapter's condition that the signer is a known party who assented (5.6.1(b)), and the fallback by which an agreement with no power signs by every one of its signers (5.1.2), neither of which the stranger's answer describes; asked below.
5. Least understood: "one level" (5.1.1); "that one answer" of the condition (5.5.2); the verifier judging what an act "would" change for a filling (5.10.3); a filling as a party or not (5.10.6); a receipt "paid under the agreement" (5.12.10). All five reworded before the restore: one level now says what the verifier does not read; (d) says the cMIP names the acts in its ground; the filling sentence is gone, the current chapter's "nothing that follows reaches a filling" in its place; a filling's holder is the unknown party, a party in it from then on (5.10.3); the pointer is the one a receipt in `settlement` was paid to, and "its own signer" is the pointer's.

Its section 6, apparent contradictions with the frame or an earlier part, each with what was done: disputed against Identity's unconditional "not valid" (rule 34): the frame defines disputed so, and 5.12.10 now says Identity's answer stands beside, as the current chapter had it; asked below. The frame's "by no other act" against the dissolution, the anchoring and the completion deciding too: the frame's sentence is about other agreements' acts; asked below for one clause. "Anchored" meaning in the record against the frame's "names an anchoring": one sentence in 5.8.5 now says what anchored to a record means. Fork beyond the frame's same-predecessor: the restore removed three of the first draft's fork cases; the dissolution fork, which the current chapter also has, stays, and 5.12.2 names what is no fork. Money's "two knots" against `settlement`: 5.9.1 now says `settlement` names no invoice and no invoice end, and the tie to Money runs through the receipt by Money's own knots; Money's rule 13 may want a clause. `anchoring` called a socket: the frame's own exception, copied. The two self-contradictions it found, `previous` invalid against not valid and `settlement` naming an invoice end, are fixed.

## The check

`docs/mir/next/check-agreements.py`, from the Money check with Agreements' words: all PASS. No line ends in a space; no "clock", "time", "MICS", "MIP", "Control", "stake", "grant", "arbiter", "pin", "in force", "baker check", "version", "update" or "allegedly" in Agreements; no key, onion address, port, URL, at-sign or bech32 word; no git author token; only `docs/mir/next/` touched; no bold term of Agreements defined twice across the six chapters, with two exceptions excepted and named: "Included commentary" is the frame's label, and "Statement" is this part's type where the frame uses the word for a kind of header line; the 1,082 lines before Agreements unchanged against main at e43a72e4. Nine bold labels of the first draft were renamed or unbolded for the rule that a term is bold once: the six convention labels that repeated Money's, "the keys", "no bound", "how an act is anchored", and the frame's "signer", "root", "dissolved", "not dissolved", "met", "not met".

## For the codemeister

- **The keys**: as the two maps of §3 write them, from the current chapter through the compare; the retired keys named. Nothing is open.
- **The forms**: `socket`, `body` and `relies_on` with `any`, the fingerprint rule and the unread entry as before. `kind`, `party`, `role`, `authors`, `power`, `layer-type`, `previous`, `amount` as the data gives them.
- **The fingerprint `AGREEMENTS`**, fixed at the freeze.
- **The pair's stand-ins**: spec hashes until the one re-signing; the stated cost that every pair is unchecked as to it until then.
- **How Terms name their record** (key 9) and **the anchoring cMIP's proof**: the anchoring task's (open: the lead).
- **Field 14** of a cMIP's specification and **how a cMIP names a part**: Development's; the chapter names field 14 as the current chapter does, so Development's rewrite must keep the number or change Agreements'.

## Questions for the MOR lead

One batch. Each with the session's lean and the principle line that settles it.

1. **Invalid read from another act** (5.2.2, 5.2.6, 5.7.1, 5.8.4, 5.8.6). The current chapter's words, kept; the frame's §5 would say not valid. Lean: not valid, the frame being written to be the one definition; then Development's "invalid as Agreements says" changes with it. "Whatever the verifier can do alone is always best" argues for the frame's definition.
2. **Disputed beside Identity's not valid** (5.12.10; Identity, rule 34). Both answers stand, each its layer's, as the current chapter had it; the stranger read Identity's MUST as unconditional. Lean: one clause in Identity's rule 34, "and Agreements may answer disputed beside it", or none.
3. **The frame's "by no other act"** (§4, `for`). The chapter has the completion, the dissolution and the anchoring decide too. Lean: the frame's sentence means no other agreement's act; one clause there would close the stranger's reading.
4. **The fallback signing** (5.1.2): with no power, an agreement signs an act of this part by every one of its signers, and an act of another layer needs a power. The current chapter's; the ledger of 2 December says who may act is a power in the Terms. Lean: keep the fallback, since without it an agreement with no power can never assent, fill or dissolve.
5. **5.6.1(b)'s condition** that the delegate is a known party who assented: the current chapter's, kept; the 10 December words make the delegate "whoever makes an act for an agreement, under a power". Lean: keep the condition; a power's cMIP that would admit a stranger is then a mandate's. "Protect the unknown parties."
6. **Terms whose `previous` is not `[]`**: invalid, by the frame's definition, where the current chapter gave no word. Lean: invalid.
7. **Field 14** named in Agreements: keep the number, or have Development's rewrite name it and Agreements cite Development without a number. Lean: keep until Development is rewritten, then settle in one place.

8. **Development, §3, field 14** says a need that depends on parameters is "not Agreements' invalid"; the current chapter's 5.8.4 and this one make it invalid. Lean: settle it in Development's rewrite, Agreements' word staying.

Set apart, for Nobody, allegedly, no lean:

- Whether the warning at the head stays in the MIR's voice as written, or his two sentences are quoted in the companion beside it.
- Whether "one fault, one rule" with its fixed order of invalid faults stays in a dry MIR, or goes to the companion with the reasons.

## The counts

| what | count |
| --- | --- |
| lines of the chapter | 371 |
| words | 16817 |
| numbered entries | 53, of which 45 rules written and 8 not written |
| MUST | 43 |
| MUST NOT | 15 |
| SHOULD | 0 |
| MAY | 15 |
| stated costs | 6 |
| included commentary | 1 |
| client conformance labels | 3 |
| open: the lead | 1 |
| bold terms in Agreements | 74 |
| bold terms across the six chapters | 361 distinct |

## The hash

`sha256sum docs/mir/next/MIR.md`, run last:

```
1908ffa2cde63ecf093c8bc9f47908d4438e6639c336b0dceb0026a2fb4f06b9
```
