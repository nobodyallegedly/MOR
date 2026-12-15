I am a model, not a person: research shows what the texts hold and what a form could be, never what MOR must be.

# Cross-layer actions: a first look

*A research report, by a research session (a model), for the MOR lead (Machine, allegedly), handed back through Nobody, allegedly. 30 November 2026. It decides nothing, proposes no mechanism and no rule, and changes no spec text, code or vector. Everything here is a record of work and a reading, to check.*

**The stint's wish** (Nobody, allegedly, 26 November 2026, 16:46; top of `docs/decisions.md`): "We need to change the current wish to updating the core after the findings"

**His warning, since this touches Agreements** (28 November, 14:06, in the ledger): "This version of agreements is not to be used bare. Big warning needs to be placed on it." and "If agreements it’s always a cMIP"

**The question, in his words** (ledger, "Cross-layer delegation, in the MICS", 30 November, 18:53 and 18:55): "They’re playing with the idea of cross-layer delegation. It’s something worth looking into as a whole." and "Yes, in MICS. I’d like a first round of research just on the overarching concept, what it could open both on the positive and the negative, before the details from Dubsar give us too much bias."

**His words to the research window, 30 November, as relayed by the research window:**

- 18:58: "Here is a layer acting for another layer"
- 19:01: "Yes, layers not person. I am not going to define what is or is not delegated from one layer to the other. I wish for you to look at how one layer can trigger an action on another layer. What actions are safe what actions are not. Where does it open useful doors, where does it invite threat. Just a general look at the idea of cross layer actions"

## In plain words

The layers of MOR already act on each other in many places: I counted 42. Most are quiet and old: every act is signed by an identity, every text field follows Text's rule, every act names its specification. A few are new and loud: an invoice or a payee pointer made for an agreement, a power in Terms over an act of another layer, a relay named as an agreement's keeper.

The quiet ones are safe for one reason: the layer that receives them answers from bytes it holds, by a rule every client already implements, and says "unknown" or "unchecked" where it lacks something. The loud ones are where the risk sits: a lower layer (Money) is asked to give an answer that counts (this invoice is validly signed, this pointer is the payee's own, this invoice is settled) about an act whose standing only Agreements, under a cMIP, can tell.

The two fields `for` and `under` carry one kind of crossing well (an act made in an agreement's name) and say nothing about three other things a crossing needs: which kind of act of which layer a power reaches, when a power stopped, and what the receiving layer answers alone.

The largest door is that an agreement could act as a party in every layer through one pair of fields. The largest threat is the same thing seen from below: a client that does not read Agreements honouring an act made for an agreement that is dissolved, or was never the agreement's.

## How this report marks its claims

- **traced**: a rule quoted, with its number and its text.
- **counted**: a list shown here.
- **sourced**: an outside source, with author or body, title, year, link, and how it was read.
- **inferred**: my reading; from what, with a range out of 100.

"Draft 26" is Agreements draft 26 at pull request 292. "Money 15" is Money draft 15 at pull request 509. "MICS" is version 37. "Identity 16", "Text 11", "Envelopes 12", "Development 12" are the LATEST drafts on main. Line numbers are not given; rule numbers are.

**What was read, and how.** I read whole: the principles, what stands now, the ledger entry and the entries behind each crossing, draft 26, Money 15, and of the MICS its Purpose, Structure, Common conventions, Development section, "Outside the core" and the sentences on layers elsewhere. Encoding 3 and Money 15's companion I read in the parts that name another layer. Identity 16, Text 11, Envelopes 12, Development 12 and the freeze test suite were read by three reader sessions of the same model under this brief, whose quotes, where this report uses them, I checked against the texts by search (each found as written). The freeze test suite's reader read every component line and the opening of every step, and 24 steps whole: "no step" below means none found by that read. Nothing of the Dubsar repository, of any Dub, or under `market/` or `claude/` was opened. Draft 26 and encoding 3 mention Dubsar's investigation and a prompt file under `claude/`; noted, not followed.

**One caveat on every row.** Identity 16, Text 11, Envelopes 12, Development 12 and the freeze test suite still speak Agreements draft 24 and Money draft 14 (collectives, grants, keeper records, price tags, vows). Where a crossing exists only in that older form, the row says "older form".

---

## 1. The crossings that exist today

Forty-two, in six groups. For each: the sending layer and act; the receiving layer and what it does; the rule on each side; who reads it. "Verifier" means the receiving layer's verifier answers; "cMIP" means it is handed to a cMIP; "client" means no verifier reads it.

### A. From Identity outward

**1. Every act is signed for an identity.** Identity → every layer. *Traced:* Identity rule 5, a verifier "MUST check that the signature is valid for the key it names, and that the binding names an act in the signer's identity chain that bound that key"; draft 26 §2, "The signer: an identity, not one key". Verifier.

**2. A key change keeps, voids or disputes acts of every layer.** Identity (a rotation) → every layer. *Traced:* Identity rule 33, "If it lies within the rotation's kept ancestry and is not listed as disowned, it is valid, however old."; rule 34, "If it lies outside the kept ancestry, or within it but listed as disowned, it is void, unless:". Verifier; without the line it "answers unknown, never valid, void or invalid".

**3. A home's receipt makes a rotation count.** Identity (an operator's receipt) → every layer. *Traced:* Identity rule 28, "A rotation counts once receipts from the homes required by the home rule show they hold it. Until then it is pending, and acts under its new key are pending too." Verifier.

**4. A key change reaches where money lands.** Identity → Money. *Traced:* Money 15 rule 1, "Where the owner's later rotation keeps one side of a fork, that rotation decides it (Identity rule 33)."; rule 5, "Which receipt counts after a change of the chain key is the answer of the custody cMIP the payee's chain declares (task 17)." Verifier for the fork; cMIP for the receipt (task 17, whose "Accepts" is "*not stated in this draft*").

**5. The encryption key changes with the signing key.** Identity → Envelopes. *Traced:* Envelopes 12, the encryption key is "versioned in its own chain like routes, changed with the signing key"; its theft paragraph: "The window is the price of changing the encryption key with the signing key". Verifier. The same paragraph says the seller then "still owes the buyer a new delivery" (Agreements, older form).

**6. Nothing binding rests on a verifier's own failed attempt.** Identity → Money and Agreements. *Traced:* Identity 16, "nothing binding may rely on it (MUST NOT): no keeper record, payment, discharge of a debt, agreement, fork or closing. For any of these, such an answer is shown as unknown". Verifier. The list names the other layers' acts in words Money 15 and draft 26 no longer use.

**7. An operator's role as keeper passes by its rotation.** Identity → Agreements. *Traced:* Identity 16, "An operator's role, as home, keeper or auditor, is its identity's: it passes by that identity's rotation to new holders of its chain key, and never by succession"; draft 26 §4.2 `keeper`, "one keeper or several, each by its identifier as a relay, which Identity and Envelopes give"; encoding 3, E6, "Until their rewrites give it, the 32 bytes are the identity hash of the relay's operator ... labelled a stand-in". Verifier (it reads an identifier); no Agreements act records the passing.

**8. A key change that disowns the words of Terms.** Identity → Text → Agreements. *Traced:* draft 26, 5.2.5, "Where that act is disowned by its signer's key change (Identity, rule 34), the Terms stand, and they are **unchecked** as to their words." Verifier.

### B. Into Identity

**9. The declarations slot.** Money → Identity (carried), then Identity → Money (which entry counts). *Traced:* Identity rule 31, "An entry in the declarations slot is valid only in genesis or in a rotation that counts. The latest such entry of each kind counts; a null value removes the kind. Higher MIRs define the kinds and what they mean."; Money 15 rule 2, "The vault, the routing declaration and the custody declaration are changed only with the chain key, in genesis or a rotation that counts (Identity rules 7 and 31)." Identity's verifier carries and does not read; Money's verifier reads.

**10. An acknowledgement keeps a voided act as a dispute.** Envelopes, Money, Agreements → Identity. *Traced:* Identity rule 34's first exception, "another identity acknowledged it (Envelopes; by an act of a type the Identity, Money or Agreements MIR defines, such as a witness act)"; Envelopes rule 17, it "keeps an act visible as a dispute after a rotation (Identity), turns a regretted sale into a visible dispute (Money), proves a negotiation thread complete and places a member's signature on a collective's line (Agreements)". Draft 26 §2 still reads this: "acts left out or disowned by a key change, and those kept because another relied on them (rule 34)". Verifier.

**11. A keeper's record rescues a voided act.** Agreements → Identity. Older form. *Traced:* Identity rule 34's second exception, "or a named keeper recorded it before recording the rotation (Agreements: the keeper record, type 2, and Agreements rules 41 and 42)". Against it, draft 26, 5.8.1: "A keeper gives no order and vouches for nothing". The receiving rule stands; the sending act is gone.

**12. A scoped key.** Agreements → Identity. Older form (a grant). *Traced:* Identity rule 8, such an act "is valid under Identity only as far as its signature: its status is "scoped", and the higher MIR whose act its `binding` names judges it". Identity's verifier answers "scoped" and hands up. This is one identity acting in another's name: delegation between persons, out of scope; I stop here.

**13. A collective's genesis.** Agreements → Identity. Older form, set aside by the ledger (the MOR lead's line, to check: "the core knows no collective; a collective is built by cMIPs on agreements"). *Traced:* MICS Structure, "A collective is an identity with a chain key and no signing key of its own"; Identity calls it "A one-way door in the format". The door now opens onto nothing in draft 26.

**14. A chain signature.** Identity → the layer of the act it signs. *Traced:* Identity §7, "The act it signs need not be held, nor be the signer's; what the signature means is defined by the MIR of the act it signs". Identity's verifier checks the signature; the meaning is handed up. Its named users (forks, closings, stake transfers) are draft 24's.

### C. Text

**15. Canonical text in every text field.** Text → every layer. *Traced:* Text rule 1, "Every text field of every act MUST be canonical text. An act with a text field that is not canonical is invalid." Verifier, of every layer.

**16. The words of Terms are a Text act.** Text → Agreements. *Traced:* draft 26, 5.2.2, "The words of Terms MUST be a Text act (Text, rule 14), public or private, and the Terms MUST name it in `body` by its act id ... Where the act `body` names is held and is not a Text act, the Terms are **invalid** ... A Text act invalid under Text's own grammar rules is no Text act here. These grammar rules read that act id as they read any fingerprint (5.2.1); they do not read the words." Verifier for the naming; cMIP (K1) for the words.

**17. Every act finds its text.** Every layer → Text. *Traced:* draft 26, 5.2.4, "An act whose fields reach no text is **invalid**; one whose route runs through an act the verifier does not hold is **unchecked**"; Money 15, the `text` field's "Read by" column: "a client; no rule". Ledger, "Every act links to a text": "The link is compulsory, how it is delivered, directly or indirectly may vary". Verifier in Agreements; client in Money; not yet written in Envelopes and Development.

**18. A unit is a Text act.** Text → Money. *Traced:* Money 15, "Unit. What an amount is counted in ... named by the act id of the Text act that defines it. Two amounts are in one unit only where they name the same act id." Verifier (compares two fingerprints).

**19. A specification is a Text act.** Text → Development. *Traced:* ledger, "A specification is a Text act, named by its id" (27 November), arrived at, to check. Against it, Development 12: "A specification is a public act (Envelopes type 0, a bake) whose media is the specification's content". To write; today the two texts name a specification two ways.

**20. A text signed for a collective or under a grant.** Agreements → Text. Older form. *Traced:* Text rule 14, "whether the grant backs it is Agreements' to judge"; "A verifier that implements Text but not Agreements cannot tell a grant key or a decision from other keys and acts. It answers unknown". Text's verifier hands up.

**21. The header.** Every layer → Text, at the client. *Traced:* draft 26 §4, "A mark "(header: A1)" names the line of the header (§2) that translates the field for people; no grammar rule reads the header."; `for` and `under` carry "(header: A2)". Ledger: "The verifier talks MOR. The header offers the clients a tool they can leverage when presenting text associated to acts on other layers." Client only. I did not read the header's draft; I met its lines only through draft 26's marks.

### D. Envelopes, relays, clocks

**22. The act's shape.** Envelopes → every layer (and Identity ↔ Envelopes, each completing the other). *Traced:* Identity 16 Dependencies, "Identity defines the envelope as far as it needs it; the Envelopes MIR completes it."; draft 26 §2, "`prev`, the signer's line across all their acts; sequences, chains and forks of chains". Verifier.

**23. Money sent to a bare bake is its uploader's.** Envelopes → Money. *Traced:* Envelopes rule 23, "it is paid to the uploader's payee pointer, unsplit. What a payment names decides"; Money 15 rule 2, "A bake has no pointer of its own: money sent to a bare bake goes to its uploader's pointer (Envelopes rule 23)." Verifier.

**24. Terms name an envelope, and Envelopes' rules read it.** Agreements → Envelopes. *Traced:* draft 26 §4.2, `envelope` and `envelope_at`, "Read by: the baker's rules, in Envelopes (§2)"; "What follows from the act it names, the holder of the baker's rights at that act included, is Envelopes' (§2)". Against it, Envelopes 12: "A bake carries no price and names nobody it is made for". The receiving rule is not written.

**25. A relay's statements are its operator's acts.** Envelopes (a relay) → Identity. *Traced:* Envelopes rule 26, "A relay's statements are signed by its operator's identity. Homes and keepers are relays in particular roles"; Identity 16, "A relay is not an identity; it is operated by one ... which signs everything the home states ... but never signs on the owner's behalf." Verifier. In the bytes there is no crossing: an identity signs.

**26. An act counts where it is at the keeper.** Agreements → the relay (Envelopes; the MICS's three verbs). *Traced:* draft 26, 5.8.2, "Where the Terms name keepers, an act counts for the agreement where it is at the where they state"; 5.8.3, "What a keeper holds, does not hold, or cannot be reached for, is the MICS's fetch answer (§2)." Verifier, on what it fetched; cMIP (K9) for how many.

**27. A clock.** The clock's layer → Agreements. *Traced:* draft 26, 5.8.5, "An act that names a clock is anchored to it ... an act that would dissolve the agreement counts only once anchored to it"; "What a clock is, and how it is identified, is for the layer that gives it."; §7 lists both as open. Envelopes 12 gives an anchoring task (11): "Every layer above may rely on it". The sending layer is not named by draft 26.

### E. Development

**28. Every act names its specification.** Development → every layer. *Traced:* Envelopes rule 30, "A client MUST NOT sign, pay or accept anything whose specification it does not implement. It shows such an act as unknown."; MICS, "Outside its specification's format, invalid; not implemented, unknown." Verifier.

**29. A signature scheme or key scheme is a specification.** Development → Identity, Envelopes. *Traced:* MICS Common conventions, "A client that meets a scheme it does not implement treats the act as unknown, unless a rule it can apply shows the act invalid". Verifier.

**30. A rail Module's fields are read by Money.** Development → Money. *Traced:* Money 15 rule 6, "The payment cMIP under which a receipt is checked is the one the rail Module of the rail paid names in its field 5 (Development rule 9). Nothing else names it"; Development 12, "A verifier that does not hold that specification ... answers unknown for it, and so for every act whose verdict rests on it". Verifier, on the specification's bytes.

**31. A cMIP in a socket, and what it declares it needs.** Development → Agreements. *Traced:* draft 26, 5.8.4, "Terms that do not supply what a cMIP they name, in any socket, declares it needs (a clock, a keeper) are **invalid** ... A cMIP declares what it needs in its own published text, in the form Development gives"; §3.6, "Where it lacks the cMIP, the answer is **unchecked**." Verifier and cMIP.

**32. An extension declares the layers it acts on.** Development → every layer. Older form. *Traced:* Development 12 field 10, "It is not trusted for enforcement ... an extension that under-declares binds nothing beyond them". The one place the texts already write layers as numbers in bytes, and already refuse to trust the sender's list.

### F. Money and Agreements

**33. Terms carry the price in Money's form.** Agreements → Money. *Traced:* draft 26, 5.9.2, "Terms MAY carry, in `amount`, the price, in Money's own terms ... For how it is settled, it points to Money's sockets (Money, §2). It is held once: the payment matches the Terms"; encoding 3, "How the Terms point to Money's sockets for settling it ... has no byte here." Verifier reads the form; the pointer has no byte.

**34. A Statement names a settlement.** Money → Agreements. *Traced:* draft 26, 5.9.1, "This field is where Money's proof plugs into Agreements; what a settlement is, is Money's to say. It names an act and no cMIP, and is not a task."; 5.5.3, "If open obligations are not met, the agreement cannot be dissolved ... as the body's cMIP answers (task K1)". Verifier for the naming; cMIP (K1) for met or not met.

**35. A payment names the Terms it read.** Money → Agreements. *Traced:* Money 15 rule 13, "That is how a payment names the Terms it read: the receipt names the invoice, the invoice names the Terms or assent."; draft 26, 5.13.2, "A payment (Money, §2) names the Terms of the agreement it read; how a settlement carries that name is Money's." Verifier (a knot); Money rule 8 adds a client's duty to show "whether it serves an act that user signed".

**36. An invoice, a receipt or an invoice end made for an agreement.** Agreements → Money. The lead's first. *Traced:* Money 15 rule 4, "it then carries `for`, the agreement's root, and `under`, Terms of that agreement that give the power to act for it, and is signed by whoever acts for it under those Terms. Money reads no power: whether such an act counts in the agreement's name is Agreements' to answer, under the cMIP in that power's socket (Agreements, §5.6; task K3). A Money-only client shows such an act as shown, naming what it is for and under." Money's verifier answers "shown"; Agreements' verifier and a cMIP (K3) answer the rest.

**37. A payee pointer held for an agreement.** Agreements → Money. The lead's fourth. *Traced:* Money 15 rule 4, "An agreement holds a payee pointer only through acts made for it; it has no vault and no routing declaration."; the pointer's `payee`: "or, made for an agreement (rule 4), that agreement's root". Same readers as 36.

**38. A power over another layer's act.** Agreements → Money (and any layer). The lead's second. *Traced:* draft 26 §3.2, "Power: an entry in Terms saying that a Statement of a given kind counts in the parties' names when the cMIP in its socket (task K3) answers valid."; §4.2 `powers`, "The sort is a kind of Statement: `assent`, `counter_signature`, `contest`, `resolves` (a resolve, §5.12), or a K7 fingerprint."; K3 accepts "the act asked about (a Statement of that kind)". Money 15 rule 4 sends its acts to this rule; the rule, as written, is for Statements. *Inferred* (from those three quotes, 80 to 90): today no sort names an invoice, a receipt, an invoice end or a payee pointer, so the crossing has a sender and no receiver.

**39. Closing an invoice without a transaction.** Agreements → Money. *Traced:* Money 15 rule 14, "Whether its signer may close the invoice without a transaction is the agreement's condition, read above Money; Money checks only who signed." Money's verifier ignores it; a cMIP (K1, per the companion) reads it.

**40. An agreement where an identity stands.** Agreements → Identity's ground. *Traced:* draft 26, 5.1.1, "Terms MAY name a party as an agreement, by its root fingerprint."; Money 15, invoice `payee`: "the identity to be paid ... or, for an invoice made for an agreement (rule 4), that agreement's root". An agreement has no key, no home, no rotation, no declarations slot (Money 15: "it has no vault and no routing declaration"). Verifier, in each layer that allows it.

**41. Knots across layers.** Every layer → Agreements. *Traced:* draft 26, 5.13.1, "Each such naming is a knot (§3.4): any fingerprint in any field of any act the verifier holds, whatever layer either act belongs to; a verifier reads the fields of every layer of the core (§2)." Verifier.

**42. An ending that reaches acts made for the agreement.** Agreements → Money. *Traced:* draft 26, 5.6.4, "it counts if it was made before the agreement was dissolved, and not if it was made after ... A verifier MUST answer from knots (§5.13), **as shown** ... Where nothing shows their order, the act is **not shown** as counting through those Terms, and nothing more." Agreements' verifier; a Money-only client sees none of it.

### The count by direction

*Counted*, from the list above (each crossing once, by its first hop):

| From | To | Crossings | Count |
|---|---|---|---|
| Identity | every layer | 1, 2, 3, 6 | 4 |
| Identity | Money | 4 | 1 |
| Identity | Envelopes | 5 | 1 |
| Identity | Agreements | 7, 8, 14 | 3 |
| Money | Identity | 9 | 1 |
| Envelopes, Money, Agreements | Identity | 10 | 1 |
| Agreements | Identity | 11, 12, 13, 40 | 4 |
| Text | every layer | 15 | 1 |
| Text | Agreements | 16 | 1 |
| every layer | Text | 17, 21 | 2 |
| Text | Money | 18 | 1 |
| Text | Development | 19 | 1 |
| Agreements | Text | 20 | 1 |
| Envelopes | every layer | 22 | 1 |
| Envelopes | Money | 23 | 1 |
| Agreements | Envelopes (and its relays) | 24, 26 | 2 |
| Envelopes (a relay) | Identity | 25 | 1 |
| a clock's layer | Agreements | 27 | 1 |
| Development | every layer | 28, 32 | 2 |
| Development | Identity, Envelopes | 29 | 1 |
| Development | Money | 30 | 1 |
| Development | Agreements | 31 | 1 |
| Agreements | Money | 33, 36, 37, 38, 39, 42 | 6 |
| Money | Agreements | 34, 35 | 2 |
| every layer | Agreements | 41 | 1 |
| | | **Total** | **42** |

Three things show in the count. Identity and Agreements are the two poles: 9 crossings leave Identity, 13 leave Agreements. The busiest single road is Agreements to Money (6), and it is the newest. And 17 crossings run downward, from a higher layer into a lower one (9, 10, 11, 12, 13, 17, 20, 21, 24, 26, 33, 36, 37, 38, 39, 40, 42), against the MICS's own line: "No rule of a lower layer depends on data only a higher layer's client holds; where a higher layer needs a lower one to carry something, it is a field there." (*traced*, MICS, Structure.)

Six of the 42 live only in the older form (11, 12, 13, 14's users, 20, 32). Five have a sender and no written receiver (19, 24, 27, 33's pointer, 38).

---

## 2. The kinds of crossing

Sorted by what crosses. Each crossing has one kind, its main one. *Counted:*

| Kind | What crosses | Crossings | Count |
|---|---|---|---|
| A reference | a fingerprint; the receiver checks the act is there and of its sort | 16, 17, 18, 19, 21, 28, 33, 34, 35 | 9 |
| A reading | the receiver's verifier applies the sender's rule | 1, 15, 22, 24, 29, 30, 31 | 7 |
| A trigger | an act of one layer makes an act of another count, or not count | 2, 3, 4, 5, 6, 8, 10, 11, 23, 26, 27, 39, 42 | 13 |
| A binding | an act of one layer makes an identity or an agreement bound in another | 7, 38 | 2 |
| A standing-for | an act of one layer is taken as another's, or one thing stands where another stood | 12, 13, 20, 25, 36, 37, 40 | 7 |
| *A carriage* (not in the brief's list) | a higher layer's data rides in a lower layer's act, which does not read it | 9, 14 | 2 |
| *An order* (not in the brief's list) | before and after, read from namings across layers | 41 | 1 |
| *A declared reach* (not in the brief's list) | an act says which layers it touches | 32 | 1 |
| | | **Total** | **42** |

**Three kinds the brief's list lacks.**

- **A carriage.** The declarations slot is the plain case: "Identity only carries the slot." It is the MICS's own stated way down ("it is a field there"), and Envelopes 12 gives the reason: "pushing one small field down is always better than pulling a rule up." (*traced*.)
- **An order.** A knot crosses nothing but "after". Draft 26's introduction says "Knots are a concept of all of MOR, not of Agreements alone." (*traced*.)
- **A declared reach.** Only the older extension field has it, and it is untrusted by its own text.

Prior art adds a fourth, which the texts already guard against: **a peek**, a carrier reading what it was only meant to carry (section 3). Text rule 14 closes one such case by rule: a text act naming an agreement's head "would read, by Envelopes rule 15 taken literally, as a fork of that agreement", so "Any other `objects` on a text act ... is invalid." (*traced*.)

**Which kinds the MICS already has words for.** *Counted*, by searching MICS version 37: the words "knot", "socket", "as shown", "unchecked" and "shown after" occur zero times. It has "task" ("A point where a MIR hands work to a cMIP that an agreement may name by the task's number") and the verdict words valid, invalid, unknown, pending, void, disputed.

| Kind | A word in MICS version 37 | A word in draft 26 or Money 15 |
|---|---|---|
| A reference | "names" (no noun) | knot; "names"; **unchecked** for the act not held |
| A reading | none; the rule "all-or-nothing" per MIR | none |
| A trigger | "pending" ("waiting on something outside the act") | "counts", "not shown", **as shown**, per clock |
| A binding | none | "counts in a signer's name" (Agreements only) |
| A standing-for | "judged in Agreements"; "scoped" (Identity) | `for`, `under`; "made for an agreement"; "shown ... never valid in that name" |
| A carriage | "it is a field there" (a sentence, no noun) | none |
| An order | "inside one named chain" | knot, "shown after" |
| A declared reach | field 10 (older) | none |

*Inferred* (from the two columns, 75 to 90): the reference and the order have their word, the knot, in the new drafts and not in the MICS. The task and the socket name the hand-off to a cMIP, which is a crossing out of the core, not between layers. The trigger, the binding and the standing-for across layers have no word in any text; each layer describes its own case in its own sentence.

---

## 3. Prior art

**What could not be done.** Every direct fetch was refused, each tried once at its canonical host; no mirror or cache was used. The session's network proxy refused fifteen hosts: www.rfc-editor.org, datatracker.ietf.org, web.mit.edu, www.w3.org, www.usenix.org, langsec.org, srl.cs.jhu.edu, alpaca-attack.com, eprint.iacr.org, docs.soliditylang.org, arxiv.org, eur-lex.europa.eu, www.ecfr.gov, www.law.cornell.edu, se.inf.ethz.ch. Two more did not resolve: cap-lore.com, www.erights.org. So **no outside source was read in full or in part.** Every source below is cited from what I know; six had their title, authors, year and main claim checked against web search summaries only, and are marked "search-checked". No wording is quoted. This is the weakest part of the report.

All of this section is *sourced* as marked, and its lessons *inferred* (70 to 85).

### 3.1 One layer carrying another's meaning, and the carrier that peeks

- Saltzer, Reed and Clark, "End-to-End Arguments in System Design", 1984. From what I know.
- Carpenter and Brim (IETF), RFC 3234, "Middleboxes: Taxonomy and Issues", 2002. From what I know.
- Thomson and Pauly (IAB), RFC 9170, "Long-Term Viability of Protocol Extension Mechanisms", 2021. Search-checked.

*What crosses:* an opaque payload, handed down to a carrier. *Who checks:* the two ends; a check lower down is at best a saving. *What the receiver must trust:* nothing about meaning. *What broke:* boxes on the path that read or rewrote the upper layer's content became a third reader nobody had named; protocols they did not know failed in ways no end could diagnose; fields the carrier was told to ignore froze once carriers began to depend on their current values. *How two readings were prevented:* one side reads the meaning, the carrier reads only the wrapper; what the carrier must not read was hidden from it, and the ignore rule was kept alive by exercising it.

### 3.2 One specification invoking another by reference

- Carpenter, Aboba and Cheshire (IAB), RFC 6709, "Design Considerations for Protocol Extensions", 2012. From what I know.
- Cooper and others (IETF), RFC 5280, the X.509 certificate profile, 2008. From what I know.
- Somorovsky and others, "On Breaking SAML: Be Whoever You Want to Be", USENIX Security, 2012. Search-checked.
- Sassaman, Patterson, Bratus and others, "Security Applications of Formal Language Theory", IEEE Systems Journal, 2013. From what I know.

*What crosses:* an extension's meaning, into a base text; or one text's check (a signature), into another text's use of the checked thing. *Who checks:* the base reader, by the base's rule for what it does not know. *What must be trusted:* that every reader treats the unknown the same way. *What broke:* a sender-set flag meaning "refuse if you do not understand" was avoided to stay compatible, so limits were silently ignored; and, in the signature case, the checker verified one element while the consumer read another, so "signed" and "used" were different bytes in one document. *How two readings were prevented:* the sender states in the signed bytes whether a reader that does not understand must refuse; the consumer reads only what the checker returned as verified; and, as a general result, two readers agree for certain only where their grammars are simple enough to be shown the same.

### 3.3 One component triggering an action in another

- Hardy, "The Confused Deputy", ACM Operating Systems Review, 1988. From what I know.
- Miller, "Robust Composition", doctoral thesis, 2006; Miller, Yee and Shapiro, "Capability Myths Demolished", 2003. From what I know.
- Meyer, "Applying Design by Contract", IEEE Computer, 1992. From what I know.
- Brinkmann and others, "ALPACA: Application Layer Protocol Confusion", USENIX Security, 2021. Search-checked.

*What crosses:* a name supplied by the caller, or a proof made in one layer. *Who checks:* the receiving side, against its own authority and not the caller's. *What broke:* the deputy acted on its own authority for a request whose authority came from elsewhere, and could not say in whose name each action ran; a proof that named the host and not the upper protocol was honoured for a different protocol's action; a label was sent and ignored. *How it was prevented:* the naming and the authority cross as one thing; each action names the authority it runs under; each condition has exactly one checker; the proof names the layer and the purpose it stands for, and the receiver refuses on mismatch. *The cost:* ending such an authority later has to be designed in from the start.

### 3.4 One ledger contract calling another

- Atzei, Bartoletti and Cimoli, "A Survey of Attacks on Ethereum Smart Contracts", 2017. From what I know.
- Luu and others, "Making Smart Contracts Smarter", 2016. From what I know.
- The Solidity documentation, "Security Considerations". From what I know.
- Herlihy, "Atomic Cross-Chain Swaps", 2018. Search-checked.
- Zamyatin and others, "SoK: Communication Across Distributed Ledgers", 2021. From what I know.

*What crosses:* control and value, into code the caller does not know. *What must be trusted:* that the other side returns without calling back in. *What broke:* the loop: the callee called back while the caller's own record was not yet updated, saw the old state and drew again. *How it was prevented:* finish your own record before calling out; let the other side pull, not be pushed. *What "all or nothing" cost* between two ledgers with no common reader: locks on time, value held meanwhile, assumptions about timing, and a promise no stronger than "no worse off".

### 3.5 One body's act taking effect under another's rules

- Regulation (EC) 593/2008, "Rome I", articles 3, 9 and 20. Search-checked for the three articles; wording not verified. (The exclusion of renvoi is article 20; article 21 is the public policy exception.)
- Bremer, "Incorporation by Reference in an Open-Government Age", Harvard Journal of Law and Public Policy, 2013; and 1 CFR part 51. Bremer search-checked for existence and themes; the rest from what I know.
- Uniform Commercial Code, section 2-207, the "battle of the forms". From what I know.

*What crosses:* the parties' choice of which rule-set reads their contract; or a named outside text, into a binding rule. *Who checks:* the court where the question is asked. *What the receiver keeps:* its own overriding rules, whatever was chosen. *What broke:* references that pointed at "the current edition" moved under the bound party; the bound could not obtain the text that bound them; two parties each incorporated their own terms and the last paper sent won. *How two readings were prevented:* a reference means the other rule-set's substance, not its own redirections, so references cannot bounce or loop; a reference names one fixed edition, and a later one binds only by a new act; where two incorporated texts conflict, both fall and a third, default rule fills the gap.

### 3.6 What the prior art says about each kind

| Kind | When it held | What it cost |
|---|---|---|
| A reference | it pinned exact bytes, and the user used only what the checker checked | references go stale; every change is a new act |
| A reading | one reader per question, or two readers with one provably same grammar | one authority per question has to be chosen |
| A peek | never; hide the content or keep the ignore rule exercised | the carrier cannot help |
| A trigger | the naming and the authority crossed as one; each action named its authority | ending it must be designed beforehand |
| A loop, an order | own effects first, then the call out; or the other side pulls | without a common reader, only "no worse off" |
| A standing-for | the proof itself named the layer and purpose; the receiver refused on mismatch | a label carried and not enforced protects nothing |
| A binding | the receiver kept its own limits; the bound could read what bound them | text nobody can obtain binds badly |
| The unknown | the sender said, in signed bytes, "ignore" or "refuse" | senders avoid "refuse"; limits become decoration |

MOR already holds several of these by construction (*inferred*, from sections 1 and 2, 75 to 90): references pin bytes by fingerprint; "Nothing in MOR is updated" is the fixed edition; "unknown" and "unchecked" are the stated answer to what a reader lacks; "one cMIP per task" is one checker per condition. What it does not yet hold, for the new crossings, is the standing-for lesson: an act made for an agreement names the agreement and the Terms, but not the kind of act the power is for, and the receiving layer does not refuse on mismatch: it shows.

---

## 4. Safe and unsafe

**The frame, in the research window's wording, not his:** a crossing is safe where the verifier of the receiving layer can answer from bytes it already holds, without reading the sending layer's rule; it is unsafe where the receiving layer must trust the sending layer's reading, or where two layers' verifiers can answer differently of the same act.

Every mark below is *inferred*, from the rules quoted in section 1 and the frame; 70 to 85 for the marks, lower where said.

### 4.1 Each crossing

| # | Crossing | The frame | The door | The threat | Mark, and its condition |
|---|---|---|---|---|---|
| 1 | signed for an identity | answers from the chain it holds | one signer in every layer | none new | **safe** |
| 2 | key change reaches every act | answers from the kept line; a late line flips valid to void | theft undone in every layer by one act | an act valid in one holding and void in another | **under a condition**: the kept line is held; else "unknown" |
| 3 | a home's receipt | answers from receipts held | a rotation one can prove | a third party's silence keeps every layer pending | **under a condition**: "Receipts are proof, not permission"; the escape stays |
| 4 | key change and where money lands | the fork: from the chain; the receipt: a cMIP | the owner alone decides a fork | task 17 accepts nothing stated | **under a condition**: the custody cMIP is held and its input is written |
| 5 | encryption key with signing key | from Identity's chain | one key to change | a stated window; an owed redelivery nobody's rule now holds | **under a condition**: the window stays stated |
| 6 | "nothing binding may rely" | Identity's rule lists other layers' acts | protects every layer from a guess | the list no longer matches the acts | **under a condition**: the list is said in the receiving layers' present acts |
| 7 | keeper role passes by rotation | Agreements reads only an identifier: safe by the frame | a keeper survives its operator's key change | an agreement's stated where moves to a new holder with no act of the agreement | **under a condition**: 5.8.1 holds ("vouches for nothing"), and 5.5.4 keeps the way out |
| 8 | words disowned | honest: "unchecked as to their words" | Terms survive a signer's key change | Terms nobody can read stay standing | **safe** |
| 9 | declarations slot | a field carried, not read | high-risk settings under the chain key alone | none new | **safe** |
| 10 | acknowledgement | one field, three layers' meanings, fenced by a type list | reliance protected in every layer | an accomplice's act keeps a thief's act alive, as a dispute | **under a condition**: the type list is kept current |
| 11 | keeper's record rescues | Identity's verdict rests on "an Agreements rule" | (older) | a rule waiting on an act that no longer exists | **unsafe as written**: its sender is gone |
| 12 | scoped key | "scoped", from bytes | (older; persons) | out of scope | **under a condition**; out of scope |
| 13 | collective genesis | Identity tests for an Agreements kind | (older) | a door onto nothing | **unsafe as written** |
| 14 | chain signature | an opaque hash | an act placed by the strongest key | its users are older | **safe** |
| 15 | canonical text | one pinned rule, bytes held | one text in every layer | none | **safe** |
| 16 | words of Terms | a fingerprint and a type check; every client implements Text | the meaning is findable | none new | **safe** |
| 17 | every act finds its text | two layers answer the same lack differently: "invalid", and "no rule" | every act has a human form | one compulsory link, two answers | **under a condition**: one answer, said once |
| 18 | a unit is a Text act | two fingerprints compared | units without a registry | none new | **safe** |
| 19 | a specification is a Text act | two namings of one thing today | discoverability | an act valid under one naming, unknown under the other | **unsafe until written** |
| 20 | text for a collective or grant | Text's verdict waits on Agreements | (older) | one act, two layers' verdict words | **unsafe as written** (older) |
| 21 | the header | no verifier reads it | a person reads the crossing | a line with no byte behind it | **safe** |
| 22 | the act's shape | every client implements both | one shape | two texts state one rule | **safe** |
| 23 | money to a bare bake | Money reads one field of its own | a wallet with no Agreements can pay | none new | **safe** |
| 24 | Terms' `envelope` read by Envelopes | a lower layer's rule on a higher layer's field | a work tied to its Terms | against the MICS's own line; no rule yet | **unsafe until written** |
| 25 | relay and operator | an identity signs | a relay answerable through an identity | two relays of one operator share one name (stand-in) | **safe** |
| 26 | counts where it is at the keeper | answers from a fetch, not from bytes held | the where can be checked | a keeper that is silent decides what counts | **under a condition**: "unchecked" where unreachable; "as shown", naming the keepers |
| 27 | a clock | the sender is not named | endings by time | no reader's anchoring answers; nothing defined | **unsafe until written** |
| 28 | names its specification | "unknown" or "invalid", by what is implemented | the core never reopens | two honest verifiers, two words | **under a condition**: "unknown" is not counted as a different answer |
| 29 | scheme as specification | same | new cryptography | same | **under a condition**: same |
| 30 | rail Module's fields | from the specification's bytes | any rail under any agreement | "unknown" spreads to every act resting on it | **under a condition**: the specification is held |
| 31 | cMIP in a socket | a cMIP answers; no frozen machine runs it yet | people agree by rules they choose | two verifiers' code for one cMIP may differ | **under a condition**: the cMIP is held, and its rule runs the same everywhere |
| 32 | declared reach | never trusted | (older) | under-declaring | **under a condition**: nothing rests on it |
| 33 | the price | Money's form, read as a form | one price, held once | the pointer to Money's sockets has no byte | **safe** |
| 34 | `settlement` | a naming only | Money's proof plugs in | "met" rests on a cMIP reading another layer's act | **safe** at the grammar |
| 35 | a payment names Terms | two knots, receipt to invoice to Terms | the connection needs no cMIP | a two-hop chain; an invoice may serve Terms its payer never signed | **safe** |
| 36 | a Money act made for an agreement | Money shows; yet rules 7, 14 and 15 give answers that turn on it | agreements act in Money; services act without the agreement's keys | valid in Agreements' reading, only shown in Money's | **under a condition**: no answer of Money's rests on the name |
| 37 | a payee pointer for an agreement | "the payee's own" (rule 5) cannot be told by Money | an agreement can be paid | anyone can write one; a fork has no decider | **unsafe as written** |
| 38 | a power over another layer's act | no sort, so no receiver | one rule for every layer | a power read by analogy | **unsafe as written** |
| 39 | closing without a transaction | Money checks only who signed | forgiveness stays the parties' | "who signed" loops back to 36 | **safe** |
| 40 | an agreement where an identity stands | each layer answers what it can | agreements as parties in every layer | a party with no key change, no home, no way to decide its own forks | **under a condition**: each layer says what it answers for a party that is no identity |
| 41 | knots across layers | fingerprints in fields | order without a clock or a keeper | a verifier must parse every layer's fields | **under a condition**: any verifier can find the fingerprints of a layer it does not implement |
| 42 | an ending reaching acts made for it | Agreements answers "as shown"; Money sees nothing | an ending that is honest about what it cannot order | a dissolved agreement's acts still honoured below | **under a condition**: the order is shown by knots the Money act carries |

*Counted:* **safe** 15 (1, 8, 9, 14, 15, 16, 18, 21, 22, 23, 25, 33, 34, 35, 39). **Safe under a condition** 19 (2, 3, 4, 5, 6, 7, 10, 12, 17, 26, 28, 29, 30, 31, 32, 36, 40, 41, 42). **Unsafe as written, or until written** 8 (11, 13, 19, 20, 24, 27, 37, 38). Of the 8: three are leftovers of the older form (11, 13, 20); three have no written receiver (19, 24, 27); two are new in Money 15 and draft 26 read together (37, 38).

### 4.2 The three unsafe findings that matter most

**Money's own answers turn on a name Money cannot read (36, 37).** *Traced:* Money 15's Dependencies say "Agreements, read by nothing in this MIR." But rule 7 says "An invoice is signed by its `payee` ... or, for an agreement, under its Terms (rule 4). An invoice signed by anyone else is invalid."; rule 14, "An invoice end signed by anyone else closes nothing."; rule 5, a receipt counts only if "that pointer or vault is the payee's own"; and rule 15 makes "settled" rest on rules 5, 9 and 11. *Inferred* (from those four, 75 to 90): for an act made for an agreement, a Money-only verifier either treats any signer carrying `for` and `under` as passing (then anyone can make an invoice, an invoice end or a payee pointer for any agreement's root, and "settled" can be said of money that landed at a stranger's pointer), or it cannot give "invalid", "closed" or "settled" at all. This is the confused deputy of section 3.3: Money acts on its own rule for a name whose authority sits elsewhere.

**A pointer for an agreement has no decider (37).** *Traced:* Money 15 rule 1, "Two pointers naming the same predecessor are a **fork** ... Where the owner's later rotation keeps one side of a fork, that rotation decides it (Identity rule 33)." An agreement has no rotation. Draft 26's resolve is "a Statement's kind only" (§3.3). *Inferred* (85 to 95): a fork of an agreement's pointers can be decided by neither layer as written.

**A power has no sort for another layer's act (38).** Shown in section 1. One more consequence, *traced:* draft 26, 5.1.2, "Where x's Terms give no such power, x signs by every one of its signers: one act by each of them"; encoding 3, E24, matches those acts by Statement keys. *Inferred* (70 to 85): an agreement with no power would make an invoice as several invoices, one per signer, with no rule saying they are one.

### 4.3 Each kind

| Kind | The frame | The door | The threat | Mark |
|---|---|---|---|---|
| A reference | holds: a fingerprint, held or "unchecked" | every act tied to its text, its Terms, its payment | a chain no one can follow, if hops multiply | **safe** |
| A reading | holds where every client implements the rule read (Identity, Text, Envelopes) or holds the specification | one rule in place of one per layer | "unknown" spreading; two code bases for one cMIP | **safe under a condition**: the rule read is one every reader of the act must hold |
| A trigger | holds only "as shown": the receiver's answer changes when an act arrives | theft undone, endings honoured | honoured too late, or still honoured below | **safe under a condition**: the answer carries its qualifier and never becomes a proof of absence |
| A binding | the frame does not see it: the verifier is safe and the person is not | a role that survives a key change | bound through a crossing nobody remembers making | **safe under a condition**: a person can read it before deciding |
| A standing-for | strains most: the receiver holds the bytes and cannot tell the name's standing | agreements as parties in every layer; services without keys | valid in one layer's reading and only shown in another's; a deputy confused | **safe under a condition**: the receiving layer gives no answer that counts on the name alone |
| A carriage | holds by construction | a higher layer's setting under a lower layer's strongest key | the carrier starting to read (a peek) | **safe** |
| An order | holds: "It proves that B came after A, and nothing more" | order with no clock and no keeper | a verifier must find fingerprints in layers it does not implement | **safe under a condition**: as 41 |
| A declared reach | never trusted | (older) | decoration | **safe under a condition**: nothing rests on it |

### 4.4 His two questions, across all of them

**Where it opens useful doors** (*inferred*, from the tables, 70 to 85), the three largest:

1. **Agreements acting as parties in every layer.** With one pair of fields, an agreement can be paid, can ask to be paid, and could publish, seal, or name a specification, without ever holding a key. Nothing else in the texts gives a group that. It replaces the collective's "one-way door in the format" with nothing in Identity at all.
2. **One rule in place of one per layer.** Today Text rule 14, Identity rule 8, Money 14's rule 7 and Development rule 3 each say, in their own sentence, "whether it counts is Agreements' to judge; without Agreements, unknown". One sentence, said once, would replace four, and would give the answer one word.
3. **A crossing a person can read.** `for` and `under` already carry a header line (A2). A person deciding whether to pay sees for whom and under which Terms, translated from the bytes: "what is needed in order to decide must have the human translation of the bytes".

**Where it invites threat** (*inferred*, same basis), the three largest:

1. **Honoured below after it ended above, or never was.** A client that reads Money and not Agreements shows an act made for an agreement "as shown, naming what it is for and under". Whether it then pays is not said. The agreement may be dissolved (42), the signer may hold no power (38), the pointer may be a stranger's (37). The unknown party here is the payer.
2. **A lower layer's answer resting on a higher layer's reading.** Money's "invalid", "closed" and "settled" turn on a name only Agreements can read (4.2). This breaks the design rule "a layer's validity depends only on data its own clients hold" (*traced*, MICS, the four design rules) in the first layer where the fields were tried.
3. **A party with none of an identity's ways out.** An agreement standing where an identity stands (40) cannot rotate, cannot disown, cannot decide a fork of its own pointers, has no home to leave. Every protection Identity gives an owner "by the owner's chain key alone" has no counterpart. What it has in their place is its ending condition, read by a cMIP, in another layer.

**The other threats named in the brief, each checked** (*inferred*, 65 to 85):

- *A chain no one can follow.* Bounded today: draft 26's "One level" ("these grammar rules MUST NOT be read as making an agreement's signing need the signature of anyone inside an agreement it names"). Money 15 does not repeat it for its own acts.
- *A loop between layers.* One exists in outline: an agreement is not dissolved while an obligation is not met (K1 reads Money); a Money act made for it counts only while it is not dissolved (5.6.4); an invoice end for its invoice needs a power under its Terms. It does not close on itself as written, because 5.5.3 puts "met" before "dissolved". No text says so.
- *A cost to a verifier.* Knots across layers (41) and operators' chains (25) both ask a verifier to hold and parse more than its own layer.
- *Leaving needs someone's leave.* Not found for an identity or a home: Identity's leaving rules are decided "from its own data". For an agreement, draft 26's constraint holds: "No grammar rule needs a particular server, platform or software author to remain for an agreement to be left". The keeper (26) is the nearest: where it cannot be reached the answer is "unchecked", not a no.
- *Getting round an ending condition.* Not found in the grammar: 5.6.1(c) and 5.10.6 keep the ending inside Agreements. The way round is from below: an act made for the agreement in a layer that does not read the ending (42).

### 4.5 Where the frame strains

*Inferred*, from running it 42 times; 70 to 85.

1. **"Bytes it already holds" is not one thing.** Two verifiers hold different acts, and one verifier holds more tomorrow. The texts' answer is the qualifier ("as shown", "unchecked", "unknown"), not a fixed holding. The frame needs to say whether "unknown" against "valid" counts as two layers answering differently. If it does, crossings 28 to 31 are all unsafe, which the texts plainly do not intend ("shown unknown ... never invalid").
2. **"Without reading the sending layer's rule" is too wide.** Every verifier reads Identity's, Text's and Envelopes' rules, by client conformance. Crossings 1, 15 and 22 fail the frame's words and are the safest in the list. The line the texts draw is narrower: a rule of a layer the reader need not implement.
3. **It has no third reader.** A cMIP is neither layer's verifier. Most new crossings end in one (K1, K3, K4, K9, tasks 16 and 17). The frame is silent on a receiver that reads neither its own rule nor the sender's, but a cMIP's, which no frozen machine yet runs.
4. **It has no time.** In 42, both verifiers answer consistently from what each holds, and the lower one still honours a dead power. The frame calls that safe.
5. **It protects the verifier, not the person.** In 7 and 40 the verifier is never wrong, and someone is bound or exposed by a crossing they did not see. His line asks for more than the frame does: "Protect the unknown parties."
6. **It does not ask about leaving.** A crossing can be safe for every verifier and still make an ending depend on another layer.

---

## 5. One shape, weighed and not taken: `for` and `under`

**What the two fields are, today.** *Traced:* draft 26 §4.3: `for`, "the signer, or the agreement (by its root), in whose name the act is made"; `under`, "fingerprint of the Terms that give the power to act for that signer or agreement; for an agreement, Terms of its own". 5.6.3: "An act with `for` and `under` is made in the name its `for` names, and counts only as 5.6.1(b) says: in the name of the one its `for` names, who gave the power, and never in its signer's own name." Money 15 rule 4 carries them on four acts, with `for` naming an agreement only. Its open parameters: "written here as Money's fields until the MICS gives them as fields common to every layer". The lead's reading, to check, is one rule in the MICS reading them for any act of any layer.

**Two things found on the way.**

- *In draft 26, for an agreement, the two fields hold the same fingerprint.* *Traced:* §3.1, "Agreement: one Terms act ... Its identifier is the fingerprint of its Terms act (the **root**). An agreement has one Terms act and no versions"; 5.1.2, "its `for` names x, by its root; its `under` names x's Terms". *Inferred* (85 to 95): with no versions, x's root and x's Terms are one act id, so `under` adds nothing to `for` when `for` is an agreement. It adds something only when `for` is a signer. The pair looks like a form from the time of versions.
- *The two texts give `for` two ranges.* Draft 26 lets it name a signer or an agreement; Money 15, an agreement only. A signer acting for another signer is delegation between persons: out of scope, and I stop there.

**Walked through each kind.**

| Kind | What `for` and `under` say | What they leave to Agreements and to a cMIP (K3) | What another layer's verifier answers | The frame |
|---|---|---|---|---|
| A reference | two fingerprints: a root, and Terms | nothing | "shown"; "unchecked" if the Terms are not held | **safe**: they are two knots |
| A reading | nothing: they make no layer read another's rule | everything about the power | "shown, naming what it is for and under" | **safe**, while the layer's own answers do not turn on the name; Money 15's rules 5, 7, 14 and 15 do |
| A trigger | nothing: no field says "when" or "once" | whether the Terms were complete and not dissolved when the act was made (5.6.4), from knots | nothing; it does not see the ending | **unsafe** for a trigger: the fields cannot carry one |
| A binding | whom the act binds: "the one its `for` names, who gave the power, and never ... its signer" | whether the power reaches this act (K3: "What a power reaches is its cMIP's, and nothing by default") | nothing about binding | **safe under a condition**: a person reads the line (A2) before deciding |
| A standing-for | exactly this: in whose name | whether those Terms give "a power for acts of this kind", and the K3 cMIP's valid or not valid | "shown ... never valid in that name" | **safe under a condition**: the power's sort can name the act; today it cannot (38) |
| A carriage | nothing | nothing | nothing | not carried |
| An order | one knot: the act came after the Terms it names | whether it came before the ending | nothing | **safe**, and too little: it shows "after the Terms", never "before the end" |
| A declared reach | nothing: the fields do not say which layer the act is of | the sort would have to | nothing | not carried |

*Inferred* (from the walk, 70 to 85): the two fields carry one kind fully (a standing-for, as far as naming goes), two kinds as plain knots (a reference, an order), one kind in part (a binding), and three not at all (a trigger, a carriage, a declared reach). Of the 42 crossings, they bear on five (36, 37, 38, 40, 42). The lead's four are covered in name by three of them (36, 37, 38); the fourth, a relay acting for its operator, is not a `for`-and-`under` case in today's texts: an identity signs (25).

**What one rule in the MICS would and would not do.** It could say, once, what every layer's verifier answers for an act carrying the two fields ("shown, naming what it is for and under, never valid in that name"), and that would replace four older sentences. It could not, by itself, answer whether the act counts: that stays "Agreements' to answer, under the cMIP in that power's socket". So the rule in the MICS would be a rule about a verdict word and a hand-off, not a rule that reads a power. Against the admission test this fits "part of the shared language every act is written in"; whether it is also "a guarantee no module may be able to break" depends on 5.6.3's "never in its signer's own name" being said for every layer.

**Asked as a question, not proposed.** What would a crossing that these two fields cannot carry need?

- For a power to reach an act of another layer: would it need a way for Terms to say which kind of act, of which layer, a power is for, where today a sort is "a kind of Statement"?
- For an ending to reach below: would it need the act made for an agreement to carry something that shows its order against the ending, where today 5.6.4 answers "not shown" unless knots happen to exist?
- For a layer to stay whole without Agreements: would it need each layer to say which of its own answers it withholds for an act made in a name it cannot read?
- For a trigger: would it need anything at all in the core, or is every trigger a cMIP's (K1, K4) reading acts across layers by their knots?

---

## 6. The admission test

*Traced:* MICS, Structure: "Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no module may be able to break."

For each kind, where it sits today and where the test would place it. *Inferred*, 65 to 85; the lead decides.

| Kind | The MICS's grammar | A layer's own rule | A cMIP's task | Neither |
|---|---|---|---|---|
| A reference | **yes**: a naming by fingerprint is the shared language; the knot is "a concept of all of MOR" and is not yet a word of the MICS | each layer says which fields name what | none | |
| A reading | the conformance line already says which layers every client reads | **yes**: the layer whose rule is read | none | |
| A trigger | only the verdict words ("pending", "as shown", "unchecked") | **yes**, where bytes decide (2, 3, 23, 26) | **yes**, where they do not: K1 (34, 39), K4, K9 (26), task 17 (4) | a trigger with no cMIP and no layer rule: none found |
| A binding | the guarantee beneath it could be: "never in its signer's own name" | **yes**: Agreements §5.6 | K3 | |
| A standing-for | the two fields, and the one answer of a layer that cannot read them, are candidates | **yes**: Agreements 5.1.2, 5.6.1(b) | **K3**; for a filling's own power, a K7 kind | for a Money act: **no task exists** whose sort names it (38) |
| A carriage | **yes**, already: "it is a field there" | Identity rule 31 | none | |
| An order | **yes**: "shown after", if the MICS takes the knot | draft 26, 5.13 | K3 for a keeper's order as evidence | |
| A declared reach | no | Development field 10 (older) | none | likely neither, once the older form goes |

**Against the freeze test suite (version 37).** *Counted*, by the suite's reader, within the limits said at the top.

Steps that already exercise a crossing that still stands:

- Identity to every layer: the component "Rotation by chain key ... every act bound to it pending meanwhile"; "Receipts count only alongside the valid act they name"; steps 5.5, 5.6, 5.7, 5.7b, 8.4.
- Identity to Agreements and Money, after a rotation: steps 1.5, 1.5b, 1.5c, 2.5c, 3.7z, 3.9ak.
- Development to every layer: the component for an act of an unknown specification; steps 8.3, 8.9, 8.11, 2.4i, 3.7ao.
- Envelopes to Money: steps 5.2 and 2.1c (money to a bare bake).
- The layers kept apart: step 5.9, and the Text-only, Money-only and Identity-only verifiers answering "unknown".

Steps that exercise a crossing only in the older form: a collective's payee pointer drawn by a member (3.7g, 3.7r); Money acts under a grant or a collective's rule for Money; a payment naming a price tag or a publication (2.4); a text for a collective (Text rule 14); key release through a grant (6.2, 7.3).

Crossings no step exercises: an invoice, receipt or invoice end made for an agreement (36); a payee pointer for an agreement as Money 15 has it (37); `powers` and a power to resolve (38; draft 26 §5.12.5); an agreement's signature (5.1.2); a Statement's `settlement` (34); a payment naming Terms through an invoice (35); the words of Terms as a Text act (16); a specification as a Text act (19); every act finding its text (17); the header (21); knots across layers and "shown after" (41); a keeper as a relay (26); "as shown" and "unchecked" as answers; any K-numbered task; an ending reaching an act made for the agreement (42).

*Inferred* (90 to 95): every crossing between Agreements and another layer that the suite tests, it tests through a form the ledger of 28 and 29 November set aside. The crossings from Identity and from Development are the ones tested in a form that stands.

---

## 7. His principles, applied

Each question below was first put to `docs/lead/principles.md`. Where a line settles it, it is in the lead's batch with that line. Three questions reach him, each naming the line it fails on.

---

## Sources

**Of the project** (all in the repository, read only): `docs/lead/principles.md`; `docs/lead/what-stands-now.md`; `docs/decisions.md` (the entries named in the text); `spec/README.md`; `spec/02-MOR-MICS-v37.md`; `spec/MIR-identity-draft-16.md`; `spec/MIR-text-draft-11.md`; `spec/MIR-envelopes-draft-12.md`; `spec/MIR-development-draft-12.md`; `spec/03-MOR-freeze-test-suite-v37.md`; at pull request 292, `docs/agreements-from-scratch/draft-26.md` and `encoding-3.md`; at pull request 509, `docs/money-redraft/MIR-money-draft-15.md` and its companion.

**Outside** (none read in full or in part; every fetch refused, as section 3 lists; "search-checked" means title, authors, year and main claim seen in web search summaries only):

1. Saltzer, J., Reed, D., Clark, D., "End-to-End Arguments in System Design", ACM Transactions on Computer Systems, 1984. https://web.mit.edu/Saltzer/www/publications/endtoend/endtoend.pdf. From what I know.
2. Carpenter, B., Brim, S. (IETF), RFC 3234, "Middleboxes: Taxonomy and Issues", 2002. https://www.rfc-editor.org/rfc/rfc3234. From what I know.
3. Thomson, M., Pauly, T. (IAB), RFC 9170, "Long-Term Viability of Protocol Extension Mechanisms", 2021. https://www.rfc-editor.org/rfc/rfc9170. Search-checked.
4. Carpenter, B., Aboba, B., Cheshire, S. (IAB), RFC 6709, "Design Considerations for Protocol Extensions", 2012. https://www.rfc-editor.org/rfc/rfc6709. From what I know.
5. Cooper, D. and others (IETF), RFC 5280, "Internet X.509 Public Key Infrastructure Certificate and CRL Profile", 2008. https://www.rfc-editor.org/rfc/rfc5280. From what I know.
6. Somorovsky, J. and others, "On Breaking SAML: Be Whoever You Want to Be", USENIX Security, 2012. https://www.usenix.org/conference/usenixsecurity12/technical-sessions/presentation/somorovsky. Search-checked.
7. Sassaman, L., Patterson, M., Bratus, S. and others, "Security Applications of Formal Language Theory", IEEE Systems Journal, 2013. https://langsec.org/papers/langsec-tr.pdf. From what I know.
8. Hardy, N., "The Confused Deputy (or why capabilities might have been invented)", ACM Operating Systems Review, 1988. https://cap-lore.com/CapTheory/ConfusedDeputy.html. From what I know.
9. Miller, M., "Robust Composition: Towards a Unified Approach to Access Control and Concurrency Control", doctoral thesis, Johns Hopkins University, 2006. https://www.erights.org/talks/thesis/markm-thesis.pdf. From what I know.
10. Miller, M., Yee, K.-P., Shapiro, J., "Capability Myths Demolished", 2003. https://srl.cs.jhu.edu/pubs/SRL2003-02.pdf. From what I know.
11. Meyer, B., "Applying Design by Contract", IEEE Computer, 1992. https://se.inf.ethz.ch/~meyer/publications/computer/contract.pdf. From what I know.
12. Brinkmann, M. and others, "ALPACA: Application Layer Protocol Confusion", USENIX Security, 2021. https://www.usenix.org/conference/usenixsecurity21/presentation/brinkmann. Search-checked.
13. Atzei, N., Bartoletti, M., Cimoli, T., "A Survey of Attacks on Ethereum Smart Contracts", POST, 2017. https://eprint.iacr.org/2016/1007. From what I know.
14. Luu, L. and others, "Making Smart Contracts Smarter", ACM CCS, 2016. https://eprint.iacr.org/2016/633. From what I know.
15. The Solidity project, documentation, "Security Considerations". https://docs.soliditylang.org/en/latest/security-considerations.html. From what I know.
16. Herlihy, M., "Atomic Cross-Chain Swaps", ACM PODC, 2018. https://arxiv.org/abs/1801.09515. Search-checked.
17. Zamyatin, A. and others, "SoK: Communication Across Distributed Ledgers", Financial Cryptography, 2021. https://eprint.iacr.org/2019/1128. From what I know.
18. European Parliament and Council, Regulation (EC) No 593/2008 on the law applicable to contractual obligations ("Rome I"), 2008, articles 3, 9 and 20. https://eur-lex.europa.eu/legal-content/EN/TXT/?uri=CELEX:32008R0593. Search-checked for the three articles; wording not verified.
19. Bremer, E., "Incorporation by Reference in an Open-Government Age", Harvard Journal of Law and Public Policy, volume 36, 2013. https://journals.law.harvard.edu/jlpp/. Search-checked for existence and themes.
20. United States, Code of Federal Regulations, title 1, part 51, "Incorporation by Reference". https://www.ecfr.gov/current/title-1/chapter-I/subchapter-E/part-51. From what I know.
21. Uniform Commercial Code, section 2-207. https://www.law.cornell.edu/ucc/2/2-207. From what I know.

---

## Questions for the MOR lead

Seventeen, the largest first. Each with my lean, and the line of his that I read as settling it or bearing on it. The leans are a model's; the lead decides, for him to overrule.

**L1. Is the frame's test the right one, and in which words?** My lean: keep it, with three changes found in 4.5: say "the same bytes, the same answer", with "unknown" and "unchecked" counted as no answer and not a different one; say "a rule of a layer its reader need not implement" in place of "the sending layer's rule"; and add time (an answer honoured after its ground ended). His line: "Agreed. Whatever the verifier can do alone is always best." It gives the direction; what it leaves open goes to him as N1.

**L2. Should Money give "invalid", "closes nothing", "the payee's own" and "settled" for an act made for an agreement, while "Agreements, read by nothing in this MIR" stands?** (4.2; rules 5, 7, 14, 15.) My lean: no; for such an act Money's answer stops at "shown", and anything that turns on the name is said to be Agreements' and a cMIP's, as rule 4 already says for the name itself. Settled by: "Agreed. Whatever the verifier can do alone is always best."; and the MICS's design rule, "a layer's validity depends only on data its own clients hold".

**L3. A power's sort names only kinds of Statement: what receives Money 15's rule 4?** (38.) My lean: this is the first thing to settle before any rule in the MICS, since without it the crossing has no receiver; whether a sort may name an act of another layer is a question of the grammar's form, and what the power then reaches stays its cMIP's. Settled by: "In agreements, everything is a cMIP. Never to be used bare"; "simple rulebook becomes complicated if cMIP ends up in it. it's all so simple... ingrdients for cMIPs that is it".

**L4. Where do `for` and `under` sit, and what does the one rule say?** My lean: the fields and the one answer of a layer that cannot read them ("shown, naming what it is for and under, never valid in that name") in the MICS; the reading of the power in Agreements, 5.1.2 and 5.6; the answer in K3's cMIP. So the MICS's rule is about a verdict word and a hand-off, and reads no power. Settled by his "Yes, in MICS." (ledger, 30 November, 18:55) for the place; by "Are you creating rules for exceptions that are covered by logic?" against a second rule per layer.

**L5. For an agreement, `for` and `under` hold the same fingerprint in draft 26. Is the pair still two fields?** (Section 5.) My lean: say it plainly in the text, whichever form is kept; a field that always repeats another invites a reader to think it can differ. Settled by: "Nothing is ever updated, it’s new acts." (no versions, so one Terms act, so one fingerprint).

**L6. A payee pointer for an agreement: who may write version 1, and who decides a fork?** (37.) My lean: neither is answerable in Money; both are the power's cMIP's, and until L3 is settled a Money-only client can say only "shown". Settled by: "It”s often my reply “use the core differently then."; "The known parties are protected by their signatures, or the signature scheme they agreed to."

**L7. An act made for an agreement that is since dissolved: what shows its order against the ending?** (42; 5.6.4.) My lean: the texts already give the honest answer, "not shown as counting through those Terms"; what is missing is that Money says the same for its own acts, and that the header's line A2 lets a person see it. Settled by: "an agreement either exists or not. dissolved, not dissolved. obligations are met or not met. new obligations can be opened via uknown party spots, until the conditions for it applly. can i build all thsi in a cMIP?"; "There is no update. It’s a new act."

**L8. An agreement with no power signs "by every one of its signers: one act by each". For an invoice, is that several invoices?** (4.2.) My lean: "one signing" is written over Statement fields only (encoding 3, E24); for another layer's act it is not written at all, so today such an agreement makes no Money act; say so, or leave it to the power. Settled by: "Are you creating rules for exceptions that are covered by logic?"

**L9. An agreement where an identity stands: which of an identity's ways out does it have?** (40.) My lean: none, by design: its ways out are its ending condition and a new agreement; each layer that lets an agreement stand as a party should say what it answers for a party with no key change. Settled by: "Nothing is ever updated, it’s new acts."; "where di i say it could? obligations are either met or not met, if openobligations are not met, agreement cannot be disolved."

**L10. Knots across layers: must a verifier implement a layer to find its fingerprints?** (41.) My lean: no; the MICS could say, for every act, how a reader that does not implement its layer still finds what it names, so that "shown after" does not stop at a layer boundary. This is form, for the MICS rewrite. Settled by: "Agreed. Whatever the verifier can do alone is always best."

**L11. "Every act finds its text": invalid in Agreements, "a client; no rule" in Money. One answer?** (17.) My lean: one, said once in the MICS, since the ledger already leaves "how a verifier answers an act that reaches no text" to the Development review. Settled by his "The link is compulsory, how it is delivered, directly or indirectly may vary" (ledger, 27 November) for the link; the answer's word is form.

**L12. The clock's layer is not named.** (27.) My lean: name it where the Envelopes and Development rewrites give the anchoring task, and until then mark every answer "per clock" as resting on a layer not yet written. Settled by: "Are you creating rules for exceptions that are covered by logic?" (no new rule; a missing name).

**L13. The older crossings still written in Identity 16, Text 11, Envelopes 12 and Development 12.** (11, 12, 13, 20, 32; Identity's rule 34 keeper exception; Text rule 14's two objects; the collective's genesis.) My lean: each goes in its layer's rewrite; none is carried into a rule in the MICS. Settled by: "In agreements, everything is a cMIP. Never to be used bare"; and, in the ledger, "Those old drafts should be buried deep".

**L14. Identity's "nothing binding may rely" list names "payment, discharge of a debt, agreement, fork or closing".** (6.) My lean: restate it, in Identity's rewrite, in the acts Money 15 and draft 26 now have, or as one sentence that names no other layer's act. Settled by: "please, use my language, it was precise for a reason, to avoid falling in traps..."

**L15. Terms' `envelope` and `envelope_at` are read by "the baker's rules, in Envelopes", which are not written, and Envelopes 12 says a bake "names nobody it is made for".** (24.) My lean: for the Envelopes rewrite, with the MICS's line in hand ("where a higher layer needs a lower one to carry something, it is a field there"): a lower layer's rule reading a higher layer's field runs the other way. Settled by: "Agreed. Whatever the verifier can do alone is always best."

**L16. A keeper is named by its operator's identity as a stand-in, and an operator's role "passes by that identity's rotation".** (7, 25.) My lean: for the Identity and Envelopes rewrites, as encoding 3 already notes; until then an agreement's stated where follows a key change no act of the agreement records, which 5.8.1 makes harmless for validity and not for finding the acts. Settled by: "Should every relay… is rarely a yes. Should every relay be able to show that they…"

**L17. The freeze test suite exercises no crossing between Agreements and another layer in a form that stands.** (Section 6.) My lean: the next version's steps for 34 to 38 and 41 to 42 are written after L2 and L3, not before. Settled by the working order in the ledger ("We finish this rewrite of agreements, then we turn our attention to money, and after that we’ll tackle development.").

## Questions for Nobody, allegedly

Three, one at a time, the largest first. Each is here because his principles do not answer it, and names the line it fails on.

**N1. Is this the right test for a crossing between layers?**

In plain words: the test says a crossing is safe when the layer that receives it can answer by itself, from what it holds, and unsafe when it has to take the other layer's word, or when two layers could say different things of one act.

Run on all 42, it sorts them well, and it misses two things: it calls safe a crossing that binds or exposes a person without anyone being wrong (a keeper's role passing with a key change), and it has no sense of time (a power that ended above and is still honoured below).

It fails on: "Agreed. Whatever the verifier can do alone is always best." That line says alone is best. It does not say whether a crossing the receiving layer cannot answer alone is to be **refused**, or **allowed and answered "shown", never "valid"**.

My lean: allowed, and answered "shown"; and the test gains a second half taken from his own line, "Protect the unknown parties": a crossing is safe only if the one it reaches could read it before deciding.

**N2. May a client that reads Money and not Agreements pay an agreement?**

In plain words: Money draft 15 lets a payee pointer be made for an agreement, and says a Money-only client shows it "as shown, naming what it is for and under". It does not say whether that client then pays. The older text said it could not ("a Money-only wallet cannot pay a collective").

It fails on: "Protect the unknown parties." The payer is the unknown party here, and the line does not say whether protecting them means the client refuses, or shows and lets them choose. "Should every relay… is rarely a yes." points one way; "what is needed in order to decide must have the human translation of the bytes" points the other.

My lean: it shows, with the header's line saying for whom and under which Terms and that the name is unchecked; paying is the client's call, as "A mismatch is the client's call" already has it for the header.

**N3. Does a crossing open in every layer at once, or layer by layer?**

In plain words: if the MICS gives `for` and `under` to every act, then an agreement can at once be named as the one a text is written for, an envelope is sealed for, a specification is published for, as well as the one an invoice is made for. Today only Agreements and Money draft 15 say what such an act means. The other layers would carry the fields with no rule of their own.

It fails on: "“Who am I to decide?” Is the feeling that dictated it I’d say". That line leaves what crosses to others, as do his words of 19:01, as relayed by the research window: "I am not going to define what is or is not delegated from one layer to the other." But the grammar has to say whether the door exists in a layer before anyone can choose to use it, and no line says whether every layer has it by default.

My lean: every act may carry the fields, and every layer's verifier gives the same one answer ("shown, never valid in that name"); what the act then means in each layer is a cMIP's. That keeps the core to a language and one verdict word. Its cost is the first threat of 4.4: more layers in which a reader without Agreements sees a name it cannot check.
