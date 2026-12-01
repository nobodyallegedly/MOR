I am Fable 5.1, a model, not a person: an attack shows where an idea breaks, never where it holds for people.

# The sub-act, attacked by theory

*A review session, Fable 5.1, for the MOR lead (Machine, allegedly), relayed by Nobody, allegedly; 1 December 2026. An attack by theory on one idea, the sub-act. It decides nothing, proposes no wording, and changes no spec text, code or vector. Every claim is marked **traced** (to a rule, a ledger line or an act), **counted** (a list or a count shown here) or **inferred** (my reading, from what, with a range out of 100). The Dubsar repository and anything of the Dubs' were not opened: the two tests stay apart until both report.*

**The wish** (Nobody, allegedly, 26 November 2026, 16:46, at the top of `docs/decisions.md` on main): "We need to change the current wish to updating the core after the findings"

**His warning, since sub-acts touch Agreements** (28 November): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

**The idea, in his words** (ledger, "Sub-acts: "also sign this", one hop", 30 November and 1 December): "Yes, sub-act socket really means “also sign this”" "So, sub-acts is not be used bare. It plugs into a cMIP on the target layer. Its purpose is to sign multiple acts with a single signature." "Yes, the sub act needs its full text somewhere so naturally it’s on the same header as the act above" "One hop, never more." "True, the verifier sees the unsigned act, the socket and the signature. It knows it’s a hop."

**The idea, in the lead's words, attacked here and not decided:** a signed act may carry a sub-act socket naming a cMIP. That cMIP computes a second act from public bytes (the signed act, and acts it names, such as an assent under the Terms). The second act carries no signature of its own: the first act's signature covers it, since the signer saw it on the first act's header and fixed the cMIP that computes it. It is named by a computed fingerprint (the acts it comes from, with the cMIP), so that a receipt can answer it and an invoice end close it. One hop: only an act with its own signature may open a sub-act. The first case: an open offer, where Ana's Terms carry a price and a sub-act socket, and each taker's assent yields that taker's invoice, computed, with nobody online to sign it. The second: a payee's receipt that also signs the end of the invoice it meets.

**What was read, and at which commit.** The ledger entries "Sub-acts" and "Invoices and receipts" whole, with the stint's entries they rest on; the lead's note `docs/lead/notes/2026-11-30-exploration-sub-acts.md`; the cross-layer research `docs/reviews/cross-layer-delegation-research.md` (pull request 525, at 1406ae65); Agreements draft 26 with `encoding-3.md` (pull request 292, at d631e713); Money draft 15 (pull request 509, at 50dc49b6); the header's draft 2 (pull request 433, at 54e5566a); the MICS version 37, Identity draft 16 and Development draft 12 as `spec/README.md` names them LATEST (main at 3b0a1b83); `docs/lead/principles.md`. "Draft 26" below is Agreements draft 26; "Money 15" is Money draft 15; "the header" is its draft 2.

**Two words of this review's own, not core terms.** "The carrying act" is the signed act that carries the socket. "The inputs" are the acts the cMIP computes from. Where the ledger's phrase "the act above" fits, it is used instead.

---

## In plain words

The idea is that Ana signs once and two acts come out: the one she signed, and a second one a named program computes from it, which everyone treats as if she had signed it too. The second act has no signature; it borrows hers.

The attack finds that the idea holds cleanly in exactly one of its two cases, and that case is the one that gains almost nothing. When Ana's receipt computes the end of the invoice it meets, the second act comes from bytes Ana signed at that moment, with her key online; a sub-act saves her one more signature with the same key. When Ana's Terms compute an invoice for each taker, the second act comes from bytes Ana never saw: Ben's assent, made after she signed, by someone she does not know, in a number she cannot bound. There her signature does not cover an act. It covers a function, and the function's range is open.

From that one fact the serious breaks follow. A sub-act exists or does not exist depending on which acts a verifier happens to hold, so two honest verifiers compute different invoices, and Money's "settled" stops being the same answer everywhere. The program that computes it is, until Development's machine profile exists, "one client's code", so two clients can compute two different acts under one hash, and no byte says which is right. A Money-only client can never find a sub-act invoice, because it is not an act anywhere: it is recomputed in each verifier's memory, and a wallet without the computing cMIP that still wants to pay pays a gift that answers nothing. And "one hop" counted by who opens the sub-act does not stop a sub-act from being fed into the next signed act's socket, so chains return through the inputs.

What survives is narrow and useful: a sub-act as a pure function of a fixed, named set of signed acts, opened by one signed act whose signer it inherits, producing one declared Money act type, named by the core and never by the cMIP, with the stated cost that its existence is "as shown" and that a client without Agreements only ever sees it as "shown". Whether that narrow thing is still the idea he had is his to say.

---

## 0. The frame: what a signature covers, and what a sub-act has

**What a signature covers, today.** An act's id is `tagged_hash("MOR/act", outside)` over "the act's encoded outside, which commits to its locked inside; the signature is not part of it" (*traced*, encoding 3, E5). The signature is over the act id (*traced*, E1: "it is signed by that key over the act id"). "The outside commits to the unlocked inside, so one signature can never open to two contents" (*traced*, MICS, Envelopes). So a signature covers one byte string and nothing else; whatever a verifier reads as covered must be those bytes or be derived from them by a rule every verifier holds.

**What a cMIP answers, today.** A verdict. In draft 26 every check under a socket is "answered **valid** or **not valid**, naming that cMIP ... Where it lacks the cMIP, the answer is **unchecked**" (*traced*, §3.6, "A task's output"). A cMIP's output is read where the grammar needs it; "they never compute it themselves" (*traced*, §3.1, **Task**). No rule of any text today reads an *act* out of a cMIP. Development's rule for rules says the output is "valid, invalid, pending or unknown" (*traced*, rule 22).

**What a sub-act has.** No outside, so no act id (E5's recipe needs an outside). No signature. No `prev`, no position, no running summary (*traced*, E1: every act of the encoding carries them; Envelopes rule 13). No `previous` in a signer's line within an agreement (*traced*, draft 26, 5.7.1: "Every act within an agreement MUST name in `previous` ..."). No place at a keeper: it is lodged nowhere, and "an act counts for the agreement where it is at the where they state" (*traced*, 5.8.2). Its signer is borrowed; its name is computed; its bytes are produced by a program. *Inferred* (from the above, 90 to 95): a sub-act is the first thing in the core whose existence, bytes and name all come out of a cMIP's computation rather than its verdict. Every break below is a consequence of that.

**What the header is, for this attack.** "The header is the client's, never the verifier's" (*traced*, the header, "What the header is"; ledger, 29 November: "The verifier talks MOR."). So "the signer saw it on the first act's header" is a conformance fact, not a bytes fact: no verifier can check what a signer saw. The header's `parameters` line (D5) translates a socket's parameters "as the cMIP's own specification gives it; where it gives none, `no translation given`" (*traced*, D5). The author of the computing cMIP writes both the computation and its translation.

---

## 1. The signature: can the computed act differ from what the header showed the signer?

### 1.1 Swapped: no. Upgraded: not by bytes. Ambiguous: yes, and in two ways.

**Swapped.** The socket names the cMIP by its spec hash, a fingerprint over its content (*traced*, E5, E7; Development rule 1). "A changed specification is a new specification, with a new hash" (*traced*, Development rule 4). A swap changes the socket's bytes, so the carrying act's id, so its signature fails: **a provable lie**, caught by E1. Nothing to attack here.

**Upgraded.** "Anyone can upload a specification naming another as predecessor; nothing ties a predecessor to the same creator" (*traced*, Development rule 25). A client that runs the successor where the socket names the predecessor is a broken client; whether the bytes show it depends on the name (section 3): if the sub-act's name commits to the cMIP's hash, the successor computes another name, and a receipt answering the wrong name is **a visible pattern**. If the name is the cMIP's to compute, nothing shows it. Which it is, is open (question 2).

**Ambiguous, first way: one hash, two codes.** "Until a profile is uploaded, no rule is uploaded under this rule. A founding cMIP or Module with a verification rule says in its text that its rule is a reference implementation ... a reference implementation is one client's code, and says so" (*traced*, Development rule 22). "The rule decides validity; the text explains it" and "a mismatch is a bug" fixed "only by a new specification" (*traced*, rules 23, 24). Today a mismatch between two implementations of one cMIP yields two verdicts of one act, which the texts already call a stated cost. With a sub-act, the same mismatch yields **two different acts**: Omar's client computes an invoice of 10, Pia's an invoice of 10 plus a rounding the code adds; if the name is over the output, two names, and Ben's receipt answers one of them; if over the inputs, one name for two contents, and whether the invoice is settled depends on whose code met Ben's amount. The bytes show **nothing**: both clients are honest, both hold the same acts, and the cMIP's hash is the same. *Inferred* (from rules 22 to 24 and the frame, 85 to 95). This is the break that stays even if every other question below is answered well, until a machine profile exists.

**Ambiguous, second way: the parameters' translation is the cMIP's own.** The header shows Ana "an invoice of 10 to Ana, by cMIP X, into Money" by translating the socket's parameters as X's text says they read (*traced*, D5). X's author writes X's code too. A cMIP whose text says "amount: the Terms' `amount`" and whose code adds a fee shows Ana one thing and computes another. Against this, two things hold today: for an invoice, the header already compares "the Terms' `amount` ... with what an invoice asks" (*traced*, the header, "Client conformance: matching"), so Ben's client, holding the Terms' block, sees the computed invoice's amount against the Terms' A6 line; and Development's "Signing what it computes" asks the signer's client to "show what the rule actually computes on a concrete example" (*traced*, rule 13), which is conformance "no verifier can check". So: **a visible pattern** for a client that matches, **nothing** for a verifier, and nothing at all for any line the header does not already compare (the invoice's `to`, which "takes no line", M3; a second computed act the header did not list).

### 1.2 Inputs the signer did not name

Every cMIP in a socket "is also given its own parameters, the acts held, and the answers of the clock the Terms name" (*traced*, draft 26, §6, its opening). If the computing cMIP is given "the acts held" as every other socket's cMIP is, its output is a function of what this verifier holds. Omar holds Ben's assent and Carla's; Pia holds Ben's only. A cMIP that computes "an invoice for each assent" gives Omar two acts and Pia one; a cMIP that computes "an invoice of 10 to the first taker, 8 to the next" gives them different invoices for Carla. Nothing in the signed bytes bounds the inputs unless the task's definition does. The lead's own condition in the exploration was "inputs declared"; the texts' only place for it is Development's task table, which states what a task accepts *in kind*, never which acts (*traced*, rule 7: "what a cMIP must accept and produce, in core terms"). *Inferred* (80 to 90): without a rule that a sub-act's inputs are the acts the carrying act and the input act name by fingerprint, and no others, a sub-act is a function of a verifier's holding, and section 4's break (two honest verifiers, two acts) is not a rare case but the normal one.

### 1.3 Acts that arrive after signing: the open offer itself

This is not an attack I had to construct; it is the first case as stated. Ana signs Terms T with a socket. Ben's assent A exists only later. The invoice I is computed from T and A. Whose signature covers I?

- If T's (Ana's): she signed before A existed. Her signature covers T's bytes; I is derived from T's bytes *and A's*. "The signer saw it on the first act's header" is true of the socket and false of the act: she saw a line that says what any taker's invoice will be, not Ben's invoice. His own words put the sub-act "under the signed acts that requests it" (plural) and "inherit its signature" (singular): the open offer has two signed acts of two signers under one sub-act, and "One signer per act. Anything that needs two identities is two acts, the second naming the first" (*traced*, MICS, Common conventions).
- If A's (Ben's): then Ben's signature covers an invoice whose payee is Ana. "An invoice is signed by its `payee`, the one asking to be paid ... An invoice signed by anyone else is invalid" (*traced*, Money 15, rule 7). So under this reading every open-offer invoice is invalid.

*Inferred* (from the two readings, 90 to 95): the idea as written does not say which signed act a sub-act inherits its signer from when its inputs carry two signers, and each answer costs something. Inheriting from the carrying act (T) keeps Money rule 7 and makes "the signer saw it" false of the act; inheriting from the input (A) keeps "the signer saw it" and breaks rule 7. The only reading under which the open offer works is the first, and under it the sentence "one signature covers two acts" should be read as "one signature covers one act and a function". That is a different promise, and the rest of this review attacks it as that.

**What Ana loses under the first reading.** Money's client duty, "The payee's client SHOULD warn before its user signs an invoice in a unit that no rail of its pointer and no entry of its vault carries" (*traced*, rule 17), has no moment to fire: she signs no invoice. Development's "Signing what it computes" fires once, on an example. And she cannot close the function. The Terms stand until the agreement is dissolved; dissolution needs the ending condition and "no open obligation under it is not met" (*traced*, 5.5.3); and after dissolution "a dissolved agreement's spots take none", yet "An assent that fills a spot, with no order shown against the acts that would dissolve the agreement, is read as a filling, **as shown**" (*traced*, 5.10.2). So a taker's assent made after the dissolution, which names T and nothing later, still computes an invoice for every verifier that holds no knot ordering it after the ending. Today Ana would simply not sign that invoice; the sub-act removes the hand that would have refused. The bytes show **nothing** unless a knot happens to order the late assent after the ending acts (5.13.3), in which case it is **a visible pattern**, never a provable lie: Ben's late assent is an honest act.

### 1.4 A header that shows less than the cMIP computes

The header shows one line per socket, translating that socket's bytes. A cMIP's output is bytes. Nothing in the socket's bytes says *which act type, of which layer*, the output is; that sits in the cMIP's text ("which task its result plugs into", the lead's note) and in Development's task table. So the header line "an invoice ... into Money" has, in the socket, no byte behind "invoice" and "Money" unless the socket carries them. "A line with no byte behind it has no place in the template" (*traced*, the header, "The test for a line"). *Inferred* (85 to 95): either the socket's bytes state the target layer and act type, or the header's `opens` line is partly the cMIP's word, and a cMIP whose text says "an invoice" and whose code emits an invoice end for some other invoice, or an invoice and a payee pointer, is caught by no line and no rule before the verifier has run it. With the bytes in the socket, a verifier refuses an output of another type without trusting the cMIP: **a provable lie** of the cMIP against its socket. Without them: **nothing**.

---

## 2. The hop

### 2.1 Does "only an act with its own signature may open a sub-act" hold from bytes alone?

For *opening*, yes, and cheaply: a verifier sees a socket on an act whose signature it checked (E1) and computes; a sub-act, being computed, is never checked under E1, so a socket inside a sub-act's bytes is one the verifier can refuse to run by a rule it can apply: **a provable lie** of the cMIP against the rule. The ledger's wording holds for this.

For *inputs*, no, because the rule does not speak of them. Three smugglings, each counted against what the rule says:

### 2.2 A sub-act fed into the next signed act's socket

Ana's Terms T compute invoice I from Ben's assent (hop one). Ana's receipt R', signed by Ana, carries a socket computing invoice end E that closes I and names R' as settling it (hop one, counted from R'). E's input I is a sub-act. By openers, each hop is one; by inputs, E stands two computations away from any signature, and a verifier asked whether I is settled must compute I (run X on T and A) and then E (run Y on R' and I): two cMIPs, two layers' acts, and I's name, which may itself rest on acts held (section 3). Alternate signed acts and sub-acts and a chain of any length forms, each link "one hop". This is the "whole workflows" the lead feared, back through the inputs. *Inferred* (85 to 95). The bytes show the chain, so it is **a visible pattern**; no rule today refuses it.

### 2.3 Two sub-acts feeding each other

T's socket computes I from A "and from E", where E is computed by R'’s socket from R' "and from I". Each sub-act's name, if it commits to its inputs, needs the other's name first: neither is computable. A verifier that tries loops or answers unchecked. A cMIP's text can declare "no loops" (the lead's condition); a rule that a sub-act's inputs are signed acts only makes the loop impossible to write. Without that rule: **nothing**, since no byte says a name must be computable.

### 2.4 A signed act whose signature is only a carrier

Mallory signs a cheap act carrying a socket whose inputs are Ana's Terms and Ben's assent (both public) and whose cMIP computes "invoice: payee Mallory, to Ben, serves A, amount 10". If a sub-act inherits its carrying act's signer, the invoice is Mallory's own, and Money rule 7 is met: Mallory is its payee. The header's M3 line, computed by Ben's client from `serves`, says `you agreed to this`, since Ben signed A; M1's comparison says `neither` (*traced*, the header, M1, M3). Nothing here is new: Mallory can sign that invoice by hand today, with no socket. What the carrier adds is only that Mallory's one signature can emit such an invoice for every taker of Ana's offer, without her key online. **A visible pattern** (M1's `neither`; rule 8's "serves nothing its user signed" does not fire, since Ben did sign A). The defence is the one the texts already have: the client shows it, the person decides.

The carrier attack that would matter, Mallory emitting an invoice *with Ana as payee*, fails under rule 7 if the sub-act inherits Mallory's signature, and succeeds if it inherits the input's (Ana's Terms). So question 1 (whose signer) is not a detail: under the wrong answer a stranger's socket writes invoices in Ana's name from her public Terms.

### 2.5 A sub-act across three layers

Agreements to Money to Envelopes: an invoice end computed from a receipt could, by its cMIP, "release the key" only by emitting a key delivery, whose key must be among the inputs, so public: no secret can be computed from public bytes, as the lead's note already says. Agreements to Agreements to Money: Terms whose socket computes a *Statement* (an assent in an agreement's name under a power) which another socket feeds into an invoice: two hops by inputs, and the Statement breaks the grammar on its own (section 6). The three-layer case does not add a break the two-layer cases lack; it adds a layer whose rules the verifier must hold.

---

## 3. The name

The name is "the fingerprint of the acts it comes from with the cMIP". Four things it does not yet say, each of which a verifier's answer turns on.

### 3.1 Two different computations with the same name

**The carrying act left out.** If the name is over the inputs and the cMIP and not over the carrying act, Ana's Terms T and Mallory's carrier act (section 2.4) with the same cMIP and the same inputs compute two acts with one name, one valid under rule 7 and one not, depending on which carrying act the verifier holds. Two verifiers, one name, two validities. *Inferred* (80 to 90). **Nothing** in bytes: both carrying acts are honest acts.

**One text, two specifications.** "Two bakes of one text that differ in optional fields are two specifications, with two hashes; a listing shows them as versions of one text" (*traced*, Development, "What each kind must carry"). Two sockets naming the two hashes compute, from the same inputs, two acts with two names. The reverse of the heading: one computation, two names. Harmless and **visible**.

### 3.2 One computation with two names

If the name is over the computed bytes, section 1.1's one hash, two codes gives two names for one recipe, and Ben's receipt answers the one his client computed. If the name is over the inputs' ids, one name, and the content is whatever each verifier's code says. The first makes the mismatch visible (a receipt answers a name the payee's verifier never computes), the second hides it inside "settled or not". *Inferred* (75 to 85): over the inputs is safer for a verifier (it recomputes and judges by its own result; a payer's client's bad computation is the payer's own loss) and worse for a reader, who cannot tell from a name what act it names.

### 3.3 A name that changes with an act the signer did not hold

If the name commits to "the acts it comes from" and those are "the acts held" (section 1.2), the name of Carla's invoice changes when Ben's assent arrives at Pia's verifier. If the computing cMIP reads K5's answer (did Carla fill the spot?) and K5 counts fillings, the name, or the act's existence, changes with each earlier assent that arrives. A receipt that answered yesterday's name answers nothing today. *Inferred* (80 to 90). **Nothing** in bytes.

### 3.4 A name is not an act id, and every field that holds one says so

Money's `answers` holds "the invoice this payment answers, by act id"; `closes` "the invoice it closes, by act id"; `settled by` "the receipt that settled it, by act id" (*traced*, Money 15, the three tables). A Statement's `terms` is "fingerprint of the Terms act it is made within" (*traced*, draft 26, §4.3). A sub-act has no act id (section 0). "A verifier cannot tell two kinds of fingerprint apart by their bytes: the field says which it is" (*traced*, E5). So either every such field admits a second kind of fingerprint, and the verifier learns which it holds only by failing to find an act, or the name is built so that it can never equal an act id and the field says it may hold either. A real act whose id equals a chosen name is infeasible (the id is over an outside with a signer's key; Mallory cannot sign as Ana), so a collision is not the risk; the risk is a verifier that fetches a name as an act, finds nothing, and answers as Money 15 answers an invoice not held, which Money 15 does not say (section 5). *Inferred* (85 to 95).

---

## 4. The fan-out

### 4.1 One signature, sub-acts without limit

Under the reading that works (section 1.3), Ana's one signature on T stands behind one invoice per assent, and the assents are not hers to count. *Counted*, what one verifier spends to answer "is Ben's invoice settled": hold T, A, Ben's receipt R, Ana's receipt R' and the cMIPs X and Y; run X once (budget B_X steps) and Y once (B_Y); compute two names. To answer "which invoices did T open", it needs every assent to T: an answer of absence, "as far as the acts this verifier holds show" (*traced*, 5.5.3, "Answers of absence"), and N runs of X. To answer "how much is Ana owed under T", it reads every receipt, which are "private by default, visible to whom their signer gives them" (*traced*, Money 15, "The data each act carries"). For the signer: N acts in her name she never enumerated, each a Money act that rule 7 counts as hers, none passing her client's warnings (section 1.3), none she can withdraw one by one. The verifier's cost is linear and honest; the signer's cost is that her name is on an open set.

### 4.2 A spot that fills by count, read without a clock

Ana's spot takes 100. K5 says who fills it "by the acts held" (*traced*, §6, K5: "applied to the acts held"). Omar holds 99 earlier assents and Ben's; Pia holds 100 earlier assents and Ben's. For Omar, Ben fills; for Pia, he does not. If the computing cMIP reads K5, Omar computes Ben's invoice and Pia does not: Ben's receipt is settled for Omar and answers nothing for Pia. If it does not read K5, both compute the invoice, Ben pays, his receipt is settled for both, and Pia's Agreements verifier says he filled nothing: he paid a settled invoice that serves an assent K5 answers not valid, and what he is owed back is a cMIP's. *Inferred* (85 to 95): either Money's "settled" is as shown as Agreements' answers are, across verifiers, or settled money serves nothing. The first breaks "every verifier decides alike" on a Money answer that today needs no Agreements act; the second is **a visible pattern** (a receipt answers an invoice whose `serves` K5 refuses), which the honest texts would show and no rule refuses. Neither is **a provable lie**.

---

## 5. The reader without the cMIP

Four readers, *counted*.

- **A Money-only client holding Ben's receipt.** It reads `answers`, a fingerprint. It fetches; no act has that id (section 3.4). Money 15 has no word for it: its answers are valid, shown, as shown, fork, and settled or not settled (*traced*, "Answers"); the word "unchecked" occurs in Money 15 zero times (*counted*, by search). Rule 15 says settled "rests on the invoice ends and receipts the verifier holds", not on the invoices. So the client shows the receipt as shown, answering a name it cannot resolve, and, if it must answer settled or not, "not settled", while Omar's full client answers "settled". Two honest verifiers, two words, on a Money question. **Nothing** provable; the pattern is that `answers` resolves to no act.
- **A client with Agreements but without X.** It holds T and A and sees the socket; "Where it lacks the cMIP, the answer is **unchecked**" (*traced*, §3.6). It cannot compute I, so it cannot show Ben what he owes. If Ben wants to pay anyway, his wallet pays Ana's pointer with a receipt that answers no invoice: "A receipt that answers no invoice is shown, answering nothing" (*traced*, rule 13); the lead's reading, to check, calls it a gift. Ben's money reaches Ana with no link to T. This is the one place a reader without the cMIP *loses money by paying*, and the bytes show **a visible pattern** (a receipt naming no invoice from a payer who holds an assent). A conforming wallet "never signs, pays or accepts under a specification it does not implement" (*traced*, Envelopes rule 30, via the MICS): the rule protects Ben only if the wallet counts X as a specification it needs to *pay*, which no text says of a cMIP named in another layer's act.
- **A client with X but without Agreements.** It cannot read T or A: Agreements acts are unknown to it (*traced*, MICS, "Client conformance"). It has the program and none of the inputs. It answers nothing.
- **What any of them can be made to believe.** Not that a computed invoice exists where it does not, if the name is the core's: a name presented without its inputs is just a fingerprint. That a computed invoice is Ana's where it is Mallory's: only under the wrong answer to question 1. That a payment settled an invoice: only its own verifier's word, which is the point.

---

## 6. Layers

### 6.1 A lower layer opening into a higher one

Ben's receipt R, a Money act, carries a socket computing "Ben's assent to T": pay and you have accepted. The assent inherits Ben's signature (the carrying act's), so 5.10.2's "a filling rests on an act of its holder's own" holds in spirit. Then the grammar refuses it three times. It has no `previous`: "Every act within an agreement MUST name in `previous` its signer's previous act within the same agreement" (*traced*, 5.7.1), and encoding 3 writes `previous` always (*traced*, E17); two such assents by one signer "that both name none ... are a fork with no shared act" (*traced*, 5.12.2). Where T names keepers, "an act that is not there is no act of the agreement" (*traced*, 5.8.2), and a sub-act is lodged nowhere. And receipts are private by default, so Ana's co-parties cannot see the act that filled the spot. *Inferred* (90 to 95): Agreements' own grammar, as it stands, admits no unsigned act into a signer's line or at a keeper, so Agreements is closed as a *target* layer without new rules, whatever is decided about it as the *carrying* layer. "Judging works top down" (the lead's line) survives here by accident: the higher layer refuses what the lower one computed, not because it is lower, but because it has no place for it.

### 6.2 Envelopes and Text

Envelopes: the lead's note already closes it (a secret cannot be computed from public bytes). One addition: a *bake* could be computed (public bytes, a media module, a work hash), and "whoever uploads a bake receives the tips and tag payments sent to it" (*traced*, MICS, Envelopes); a computed bake "uploaded" by inheritance from Ana's signature would make Ana the uploader of bytes she never chose. The rule that a sub-act's type is declared in the socket (section 1.4) closes it.

Text: a Text act could be computed; the header's lines are themselves "written by a tool, from bytes, and from nothing else" (*traced*, the header, "The bytes of the words' header"), so a computed text is possible in principle. But Text is where "what you sign is what you saw" lives (*traced*, MICS, Text), and a Text act nobody signed, shown as Ana's, is the exact thing the header exists to prevent. *Inferred* (80 to 90): Text as a target is not unsafe for a verifier and is unsafe for a person. By his line "Protect the unknown parties", it is the reader who is unprotected.

### 6.3 Does "judging works top down" hold?

In the open offer, the invoice is a Money act whose existence rests on T and A (Agreements acts) and on X (a cMIP named in an Agreements act). "No rule of a lower layer depends on data only a higher layer's client holds; where a higher layer needs a lower one to carry something, it is a field there" (*traced*, MICS, Structure). "Money reads nothing above it" (*traced*, Money 15, its second line). A Money verifier that must run X on T and A to know that an invoice exists reads above it. The MICS's own way down is a field in the lower layer's act; the only lower-layer act in the open offer is Ben's receipt, and a receipt that carries the computed invoice as a field carries an invoice "covered" by a signature on an Agreements act, which Money still cannot check. *Inferred* (85 to 95): the sub-act into Money is the cross-layer research's threat 2 ("a lower layer's answer resting on a higher layer's reading") in its purest form, and the honest answer for a Money-only verifier is the research's "shown, never valid in that name", here "shown, answering a name this verifier cannot compute". "Settled" is then an answer only clients that implement Agreements and hold X can give. That is a cost, stated, not a break, if the texts say it.

---

## 7. The cases

Each case is run under the reading of section 1.3 that works: a sub-act inherits the signer of the act that carries the socket, and its inputs are the acts that act and the input act name by fingerprint.

### 7.1 The open offer

Acts, *counted*: the Text act with its header (first); Ana's Terms T (parties: Ana as signer; a role with a K5 spot; `body`; `amount` 10; the socket naming X); Ben's assent A (`terms` T, `kind` assent, `role` the spot's position); the computed invoice I (payee Ana, `to` Ben, `amount` from T's, `serves` A; signer by inheritance Ana; name n(I)); Ben's payment on a rail, and his receipt R (`answers` n(I), `paid` Ana's entry); Ana's receipt R' (socket naming Y) and the computed invoice end E (`closes` n(I), `settled by` R').

Rule by rule: rule 7 holds (payee Ana, signer Ana by inheritance); rule 13 holds (R names n(I), I names A, A names T: "the receipt names the invoice, the invoice names the Terms or assent"); rule 3's routing cMIP reads "the invoice and what it serves" (*traced*, task 16), so Ben's wallet must compute I before it can know where to pay: a Money-side cMIP given a sub-act as input, which works only if the wallet holds X and Agreements; rule 14 holds (E's signer by inheritance is Ana, the invoice's signer by inheritance); rule 15 holds where R's proof is valid and its amount meets 10. Three places it strains: `answers` and `closes` hold a name that is no act id (section 3.4); I exists only for verifiers holding A, X and T, and only "as shown" where K5 counts (section 4.2); and after T's agreement is dissolved, a late assent computes an invoice "as shown" that Ana would never have signed (section 1.3). **Survives**, as a mechanism, with those three said plainly.

### 7.2 The receipt that ends its invoice

Ana's receipt R' for a hand-signed invoice I0 carries the socket; E closes I0 and names R'. Rule 14 holds. Rule 15 judges R' as any receipt: where its proof is pending or invalid, "the invoice is closed, not settled" (*traced*, rule 14), which Ana could do by hand too. Where Ben also signs a hand invoice end? He cannot: rule 14. Where Ana also signs an invoice end by hand: two invoice ends closing one invoice, "a fork, shown" (*traced*, rule 14): **a visible pattern**, harmless, hers. **Survives**, and gains one signature of a key that was online anyway. *Inferred* (85 to 95): this case needs no sub-act; two signed acts by Ana, R' and E, do the same work, and the second costs her nothing she had not already paid by bringing R' in.

### 7.3 Should fail: an agent deciding what to sell

Ana's Terms T0 carry a socket computing *new Terms* T1 from a price oracle's signed act P: a new offer at today's price, with a spot. T1 inherits Ana's signature. As Terms, T1's `previous` is `[]` always (*traced*, E17: "a Terms act writes `[]`"), so 5.7.1 does not refuse it. Its root would be its name, no act id. Carla assents: her `terms` names n(T1); E27 finds no such act held and the assent is "unchecked" for ever (*traced*, E27), unless `terms` admits a computed name. If it does, Ana's one signature founds an unbounded family of agreements at prices she never saw, each opening obligations toward fillers that "cannot be dissolved" while open (*traced*, 5.5.3; ledger, 28 November, 08:57). **Fails today** only because no field admits a computed name, which is the very change the open offer needs (section 3.4). *Inferred* (85 to 95): the agent attack and the open offer ask for the same door, and what tells them apart is not a hop count but the target type: Terms carry sockets and open obligations; an invoice "alone binds nobody" (*traced*, rule 8). A rule that no sub-act may be an act that itself carries sockets, or that targets are Money's invoice and invoice end only, closes it from bytes; "a choice still needs its own signature" does not, since a verifier cannot see a choice.

### 7.4 Should fail: a cancellation

An invoice end with no transaction computed from Ben's signed Statement "cancel", under a socket on Ana's Terms. E inherits Ana's signature; rule 14 is met; Ana signed the condition in advance. Does it fail? It does not, and by the bytes it should not: Ana chose, when she signed T, that Ben's word closes his invoice. By his line "Are you creating rules for exceptions that are covered by logic?", the lead's "a cancellation ... still needs its own signature" is met by Ana's signature on the condition. What would fail, and does: an invoice end computed from a Statement of Mallory's, since T's socket names what it reads; and an invoice end computed under a socket *Ben* carries, since it would inherit Ben's signature and "closes nothing" (*traced*, rule 14). **Fails where it should, by the signer rule**, not by the hop rule.

### 7.5 Should fail, and does, from bytes alone

*Counted*: an invoice whose computed payee is not the carrying act's signer (rule 7); an invoice end opened by the payer's receipt (rule 14); an assent computed under another signer's socket (5.10.2: "an act of its holder's own"; by inheritance it is the carrying signer's, not the filler's); any sub-act Statement in an agreement that names keepers (5.8.2); a sub-act Statement in a signer's line (5.7.1, E17). Each is **a provable lie** against a rule that exists today, once a sub-act is read as an act with its inherited signer. That is the one place the idea is stronger than it looks: the layers' who-signs rules do real work on a borrowed signature.

---

## 8. Ranked by harm

1. **The function, not the act** (1.3, 4.1). In the open offer the signer's signature covers a recipe with an open range; her client's warnings have no moment to fire, she cannot stop the range short of dissolving the agreement, and dissolution does not reach a late taker "as shown". A payer after the ending pays an offer nobody would have signed. Bytes: **nothing**, or **a visible pattern** where a knot orders the late assent.
2. **Existence as shown** (1.2, 4.2, 3.3). A sub-act exists, or has this name, by what a verifier holds (the inputs; K5's count). Two honest verifiers compute different invoices; Money's "settled" differs between them on an answer that today needs no Agreements act. Bytes: **nothing**.
3. **One hash, two codes** (1.1). Until a machine profile exists, the computing cMIP is one client's code; two clients compute two acts under one hash, and no byte says which is the act. Today's verdict mismatch becomes an act mismatch. Bytes: **nothing**.
4. **Money reads above it, or sees nothing** (5, 6.3, 3.4). A sub-act is no act anywhere; a Money-only client can never resolve its name, Money has no word for that, and "settled" is lost to it for every open-offer invoice; a wallet with Agreements but without the cMIP that pays anyway pays a gift. Bytes: **a visible pattern** (a receipt answering a fingerprint no act carries, or none).
5. **The hop counted by openers, not inputs** (2.2, 2.3, 7.3). Sub-acts fed into the next socket chain without limit; two can loop; and the one field change the open offer needs (a computed name in `terms`, `answers`, `closes`) is the door an agent's computed Terms would walk through. Bytes: **a visible pattern** for the chain, **nothing** for the loop, and for the agent **a provable lie** only once a rule names the allowed targets.

Below these: the carrying act left out of the name (3.1); the socket without a byte for the target type (1.4); Text as a target (6.2); the parameters' translation written by the cMIP's own author (1.1, second way). The receipt case (7.2) carries no break of its own and no gain worth a core mechanism.

---

## 9. What the core would need

Each item with its reason and its cost. Not wording.

**Fields.**

- *The socket, as a field of the acts that may carry it.* Money's tables are closed ("An act of Money that has a field these tables do not give ... is not a Money act", *traced*), and so are draft 26's (§4.1, case 1). Reason: without the field the act is refused before any rule. Cost: a decision on *which* act types carry it (Terms; a receipt; both; every act, as `for` and `under` may become): each type added is a layer whose readers meet a socket they may lack.
- *In the socket, the target layer and act type as bytes,* beside the cMIP and its parameters. Reason: section 1.4: the header's line needs a byte, and the verifier refuses an output of another type without running the cMIP. Cost: a second place that says what a cMIP does, which can disagree with the cMIP's own text; the bytes win.
- *A kind of fingerprint for a computed name,* in every field that may hold one (`answers`, `closes`, `settled by`, `serves`, `terms`, `relies_on`), or a rule that such fields hold act ids only and a sub-act is reached another way. Reason: section 3.4. Cost: every verifier that follows a fingerprint learns a second resolution path; the alternative, naming only act ids, closes the open offer.

**The rule** (one rule, in the MICS, as the ledger has it, with these parts).

- *The sub-act's signer is the signer of the act that carries the socket.* Reason: section 1.3 and 2.4: it is the only reading under which Money's rules 7 and 14 do their work and a stranger's socket writes nothing in Ana's name. Cost: in the open offer the signer's signature then covers acts whose inputs arrive after it, and the text must say so, as a stated cost, not as "the signer saw it".
- *Its inputs are signed acts named by fingerprint, in the carrying act or in an act that names the carrying act, and nothing else: never a sub-act, never "the acts held".* Reason: sections 1.2, 2.2, 2.3, 3.3. Cost: a sub-act can read no cMIP answer (K5's included), so whether a taker filled the spot is not the invoice's to know; what is owed back on an invoice that served a refused filling is a cMIP's, and section 4.2's second horn is chosen knowingly.
- *Its name is the core's, over the carrying act's id, the inputs' ids in a fixed order and the cMIP's hash, under a tag of its own.* Reason: sections 3.1, 3.2, 3.4. Cost: the name says nothing of the content, so a reader holding a name holds nothing until it recomputes.
- *Its bytes carry no socket, and are of the type the socket states.* Reason: sections 2.1, 1.4. Cost: none beyond the field above.
- *Its allowed targets.* Reason: sections 6.1, 6.2, 7.3: Agreements' grammar refuses unsigned acts in a line or at a keeper; Terms would hand an agent the door; Text and the bake harm the reader. Cost: the rule names act types of another layer, which the MICS has avoided doing in a rule; if the targets are Money's invoice and invoice end, the rule is small and the idea is a Money mechanism opened from Agreements.
- *What a verifier answers without the cMIP or an input.* "Unchecked" must enter Money, or Money must say what "settled" means for a receipt answering a name it cannot compute. Reason: section 5. Cost: Money-only clients answer "shown" on every open-offer invoice, and the texts say that "settled" for such an invoice is an answer of clients that implement Agreements and hold the cMIP.
- *The stated cost of rule 22's gap.* Until a machine profile exists, a sub-act is one client's computation. Reason: section 1.1. Cost: either sub-acts wait for the profile, or every cMIP that computes one says in its text that two clients may compute two acts and a receipt may answer one of them.

**The task,** in Development's table: from these signed acts, compute one act of this type; accepts the carrying act, the named inputs and the parameters, and nothing of the acts held; produces the act's payload bytes, deterministic; trust: none where a rule under rule 22 runs, one client's code until then. Reason: the table is where a task's inputs and outputs are fixed "in core terms" (rule 7). Cost: the first task whose product is an act, which every rule that reads a cMIP's output as a verdict must be read against.

**The header line,** on the carrying act's block: that the act opens a sub-act, its layer and type (from the socket's bytes), the cMIP (D1), its tasks (D3) and its parameters as the cMIP translates them (D5). The input act (a taker's assent) has no block of its own and is compared with the Terms' block (*traced*, the header, "Blocks"), so the taker sees the same line. Reason: his test, "what is needed in order to decide must have the human translation of the bytes". Cost: the line's translation of the amount is the cMIP's own (D5), so the client's comparison of the computed invoice's `amount` against the Terms' A6 line is the only check not written by the cMIP's author; and nothing on the line can say how many sub-acts the signature will cover.

**Whether a power for another layer's act is still needed beside it.** Yes, and in a different place, *inferred* (80 to 90). A sub-act is no signing: it serves where the second act is a pure function of signed bytes. A power is a delegation of signing: it serves where the second act needs a choice no public byte holds (a service deciding stock, a shipping cost, a discount) by a signer narrower than the seller's whole key, which is DubPay's second missing ingredient as the lead's note reports it. The open offer with a flat price needs the sub-act and no power; an offer whose invoice varies by something a service decides needs a power and no sub-act; the receipt case needs neither. The power's place is draft 26's `powers`, whose sort today names only kinds of Statement (*traced*, §4.2: "The sort is a kind of Statement"), and Money 15's rule 4 already sends Money acts to it; the cross-layer research's L3 is the same question. The sub-act's place is a socket on the carrying act and one rule in the MICS. They do not replace each other, and a text that gives one should say which cases the other still covers.

---

## Questions, with my lean

Those that would change a verifier's answer first. Fourteen.

1. **Whose signer does a sub-act inherit when its inputs carry several signers?** Lean: the signer of the act that carries the socket, alone; the input acts are named, not signing. Under the other reading every open-offer invoice is invalid (Money rule 7), and under no reading does the sub-act have two signers (MICS, "One signer per act").
2. **Is the name the core's or the cMIP's, over the inputs' ids or the output's bytes, and under its own tag?** Lean: the core's, over the carrying act's id, the inputs' ids and the cMIP's hash, under a tag that is not `MOR/act`, so that no field can take a name for an act id.
3. **May a sub-act be an input to another socket, or a cMIP's answer be?** Lean: neither; inputs are signed acts only. Else "one hop" counts openers and the chain returns through inputs, and a loop is writable.
4. **Does a sub-act exist for every input set, or only where a cMIP (the spot's K5) answers valid?** Lean: for every input set, as a pure function; whether it was owed is Agreements' and a cMIP's. The other horn makes Money's "settled" differ between honest verifiers.
5. **Which act types may be targets in MOR 1?** Lean: Money's invoice and invoice end only. Agreements' grammar refuses unsigned acts in a line or at a keeper; Terms would carry sockets and open obligations; Text and the bake harm the reader.
6. **Which acts may carry the socket?** Lean: Terms and a receipt, as fields of those two tables, not a field common to every layer; each layer added is a layer whose readers meet a socket they may lack.
7. **Does "unchecked" enter Money, for a receipt whose `answers` names a sub-act the verifier cannot compute?** Lean: yes, and Money says that "settled" for such an invoice is an answer of a client that implements Agreements and holds the cMIP.
8. **Must the socket's bytes state the target layer and type?** Lean: yes; it is the byte behind the header's line and the rule by which a verifier refuses an output of another type without trusting the cMIP.
9. **Are sub-acts allowed before a machine profile exists under Development rule 22?** Lean: allowed, with the cost said in every computing cMIP's text; the alternative holds the open offer until the first profile, which the MICS already calls "MOR 1's first technical specification after the freeze".
10. **Is a sub-act at a where?** Lean: it is lodged nowhere and counts wherever its carrying act and inputs count; a Terms act that names keepers opens sub-acts that are at no keeper, and the text says so.
11. **Can the signer close the range short of dissolving the agreement?** Lean: no new rule; dissolution; and the text states that a late assent with no order shown still computes "as shown" (5.10.2), so that a seller knows what signing a socket on Terms with a spot means.
12. **Is a pre-signed conditional invoice end, closing on the payer's own Statement, "a choice" needing its own signature?** Lean: no; the carrying signer signed the condition, and the hop rule plus Money rule 14 refuse the cases that should fail. The lead's "a cancellation still needs its own signature" is then read as "its own, or the condition's".
13. **Is a power whose sort names another layer's act still needed beside the sub-act?** Lean: yes, in draft 26's `powers`, for acts that need a choice by a narrower signer; the sub-act covers only what is a pure function of signed bytes; a text that gives one says which cases the other still covers.
14. **Does the receipt case earn a place in the core at all?** Lean: no; two signed acts by the same online key do its work, and every break above lives in the open offer. If the core takes the sub-act, it takes it for the open offer and says so.
