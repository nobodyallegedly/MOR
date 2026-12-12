# MIR: MOR Inscribed Rules

*The common frame, second draft: the scribe's sessions F1 and F2, 10 December 2026, for Nobody, allegedly, and the MOR lead to read. Nothing in it is merged or decided; this head stays until the freeze. The frame is written from the ledger and from the texts as they stand; a line marked "waits on" a layer rests on a text not yet redrafted, and is written as that text gives it until that layer's part is written; a line marked "to check" rests on the MOR lead's reading. Rules only: why each line is here, and what was moved out, is in `MIR-companion.md`, which no verifier reads.*

## 1. Purpose

**MOR** (Media Over Relays) is the law where bytes can prove it, and keeps the record where they cannot: what a signature, a hash, or the naming of one act by another proves, every **verifier** (whoever applies these rules to the acts it holds) decides alike; what bytes cannot prove, MOR keeps signed and leaves to the people. Its promise is not "nobody can take unfairly" but "nobody can take unseen". "The record becomes an evidence and accounting layer: it proves who owes what and who lied, and it moves nothing. Its only force is what a proven liar stands to lose."

**The core** is what this document, **the MIR** (MOR Inscribed Rules), holds: this common frame, then one **part** for each of six **layers**, Identity first (§3). The core states the bare minimum. In the words of Nobody, allegedly: "Yes, the core documents should only state the bare minimum. Dubsar can then cook documents that explore how the building blocks can be used. Only the sockets matter, and all that goes with it in terms of answers and format, and…" The core gives the language, and nothing else: how the building blocks are used, every rule of agreeing, and every use of MOR are outside it, in the **cMIPs** (community specifications that plug into the core's sockets, §6), the Modules beneath them (§6), and their own documents.

Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no cMIP or Module may be able to break. A rule that rests on a fact nobody can check becomes an act someone signs, a conformance rule, or nothing.

Once frozen, the core never changes. Nothing in MOR is updated: an act, a specification and the core itself are only published or signed again; every change is a new act.

**Included commentary.** A passage marked *included commentary* is, in the words of Nobody, allegedly, "Commentary aimed at ensuring the core is used properly." It makes no rule, and no verifier reads it. All other commentary is outside the MIR.

## 2. The act

- **Act**: any signed object. Every act has an **outside**, the part a relay (§7) can read, a locked **inside**, and a **signature** (Envelopes, §3).
- **One signer.** Every act has exactly one **signer**, an **identity**: the hash of its genesis act, which never changes; its keys sign for it (Identity). Anything that needs two identities is two acts, the second naming the first.
- **Fingerprint**: the identifier the core gives to fixed bytes: a hash, SHA-256, 32 bytes, tagged in the style of BIP-340 so that hashes of different kinds of object are never confused; every tag the core uses begins with `MOR/`. "Named by fingerprint" means referred to by that identifier and nothing else. An act's own fingerprint is its **act id**, computed from its outside; the signature is not part of it, so a signature never changes which act is meant (Envelopes, §3). An act is named by its act id, never by a place.
- **How an act is signed.** The signature signs the act id, under a **scheme** Identity names: a founding scheme by its number, or a signature-scheme specification by fingerprint; the key that signs is bound to the signer's identity chain: by the act's `binding` for every act but an act of that chain, whose key the chain act before it commits (Identity). A verifier MUST check that the signature is valid for the key it names, and, for an act that carries `binding`, that it names an act of the signer's identity chain that bound that key and counts (Identity). A verifier that does not implement the scheme MUST NOT treat the act as valid: it answers unchecked (§5; Identity).
- **How an act is written.** Every act is encoded in deterministic CBOR, in the one shape Envelopes gives (Envelopes, §3, rule 1). Every map a format defines is closed: a key the format does not list, a required key missing, or a value of another kind than the one written puts the act outside its format, and it is answered **not an act of that layer** (§5); the encoding and its conventions are written once, in Identity's part. Every text field is **canonical text**, one form for every text (Text). Every act names, inside, the **specification** that defines its **type**, by fingerprint, and the type within it (Envelopes, §3). A **specification** (a layer's part, a cMIP, a Module, a unit, a signature scheme) is a Text act, named by its act id; a changed specification is a new specification, with a new name (its fields, and how its text is published: waits on Development).
- **Public and private.** A **public act** carries the key that opens its inside; a **private act**'s key is delivered to chosen recipients only, and a private act counts only once opened (Envelopes, rules 7 and 10).
- **The signer's line.** Every act other than an act of the signer's identity chain names in `prev` the signer's previous act in its sequence, or none where it starts one, and carries its position and running summary (Identity; Envelopes, rule 13).
- **Knot**: an act's naming of another act by fingerprint in one of its fields. What an act names is what it is read against; knots are read in fields, never in an act's content. An act that names another, directly or through acts that name it, came after it; between two acts of which neither so names the other, no order is shown from the acts alone.
- **Fork**: two acts naming the same predecessor, neither replacing the other. A verifier holding both answers **fork** (§5). What a fork means for the acts of a layer, and what resolves it, is that layer's part.
- **Hints never decide.** A hint written in an act MUST NOT be used for any validity decision (Envelopes, rule 6).
- **Held, or not held.** An act counts for a verifier only once the verifier holds it. An act a verifier does not hold decides nothing: it never becomes a yes, and never a no (§5).

## 3. The six layers, and the direction

The core is six layers, counted from Identity and numbered so wherever a format names a layer: 0 Identity, 1 Text, 2 Envelopes, 3 Money, 4 Agreements, 5 Development. The numbers count the layers; the direction between them is below. Each layer has one part of this document, called by its layer's name; a layer's acts, its rules and its sockets are written there, and nowhere else.

Identity is the ground: everything rests on it, and nothing works without it. An act of Identity is judged in Identity alone, by Identity's rules, whatever rests on it.

**The direction.** Text, Envelopes, Money and Agreements stack, in that order, on Identity. Among these four, a layer judges an act by its own rules, by those of the stacked layers below it, and by Identity's, on which everything rests; by nothing above. Of what rests on a layer above, it answers **shown** (§5), naming what it rests on: it establishes that the act names that thing, and no more, and leaves the verdict to the layer that holds the rule. So whether an act made for an agreement counts in that agreement's name is Agreements' to answer (§4); the layer the act is of answers shown, naming the agreement, never valid in that name.

Development is read by every layer, and gives no verdict on another layer's act: a layer may read what Development's part defines, and no layer's verdict waits on Development.

**Client conformance.** A **client** is software that holds, shows, signs and sends acts for a person. Every client implements Identity, Text and Envelopes. A client MUST implement every layer that defines an act it acts on, whole; a client that meets an act of a layer it does not implement MUST NOT treat it as valid, and a client that reads a layer and not the layers above it is a complete client of that layer: it shows an act that rests on a layer above as shown, naming what it rests on. A client MUST NOT sign, pay or accept anything whose specification it does not implement (Envelopes, rule 30). A rule that only the signer's own client can honour is marked *client conformance*: no verifier can check it, and the text says so. Such a rule holds only in a client that is not taken; the bytes cannot tell.

## 4. The common fields

**`for`.** Any act but an act of Identity MAY carry `for`: the **root** of the agreement it is made for. An **agreement** is what Agreements' part defines: one **Terms** act, the act that states what is agreed, and the acts made within it; its root is the act id of its Terms act. Only agreements are acted for: `for` names an agreement, never a person. No one acts in a person's name: a person's acts are signed by that person's own keys, whatever any Terms say; what looks like acting for a person is an agreement of its own, a **mandate**, built by its cMIP. An act that carries `for` is read as made in that agreement's name; the power by which it does is read from that agreement's own Terms, and from no other act; whether it counts is Agreements' answer, **valid** or **not valid**, naming the cMIP or the Terms it was checked under (§5); the layer the act is of answers **shown**, naming the agreement (§3). In every layer, an act with no `for` is made in its signer's own name only, and MUST NOT later be counted as made for anyone (to check: the MOR lead's reading). An act of Identity never carries `for` (Identity).

**`text`: the link to a Text act.** A **Text act** is an act of Text, type 0, whose payload carries one canonical text, which any client can show (Text). Every act of Envelopes, Money, Agreements and Development MUST have a way to find its **text**, a Text act: directly, by a field naming it by act id, or through an act it names whose own route reaches one. In his words: "The link is compulsory, how it is delivered, directly or indirectly may vary". Acts of Identity, which are universal on the protocol, and acts of Text, which are text, need none (to check). The field by which each act type reaches its text is that layer's part: Money's acts by `text`, or through the act they serve, answer or close; Agreements' Terms by `body`, its Statements through `terms`; Envelopes' and Development's acts by a field their parts add. An act whose route reaches no text is **not valid**, by the rule its part gives the route; where the route runs through an act the verifier does not hold, the answer is **unchecked** (§5).

## 5. The answers

A verifier answers questions; it does not decide disputes. Every answer of the core is one of the words below, and no other: the list is closed; a layer's part says of which of its things each is said, and adds no word of its own. An answer names the rule, the cMIP or the acts it rests on, and states its reason.

- **Shown**: the acts held establish it under the rules; also the one answer a layer gives of what rests on a layer above it (§3), naming what it rests on.
- **Not shown**: the acts held do not establish it. Always given with its reason, among them that an act not held, and named by none held, might establish it.
- **Unchecked**: the verifier lacks something it needs to apply a rule: a cMIP named by fingerprint, an act named in a field that it does not hold, or the answer of a relay a rule names, which cannot be reached. A missing act never becomes a yes, and never a no.
- **Invalid**: an act cannot count as what it claims to be, and the act itself shows it: no act the verifier does not hold could make it count. An invalid act counts for nothing, for anything; it stays readable as an act, and a verifier shows it, with the answer. If an act the verifier does not hold could change the answer, the answer is never invalid.
- **Valid**: the bytes and the rules agree: the act passes the rules its layer's part applies to it, among them, where a socket is asked, the rules of the cMIP in that socket, with the core's guarantees beneath (§6): one check, not two verdicts. **Not valid** is that check's answer where the act does not pass. An answer under a socket names the cMIP it was checked under, or, where the socket is empty, the default the layer's part gives it, with the words "by default"; a default a cMIP gives itself is named "by this cMIP's default", never "by default". Not valid is not invalid.
- **Fork**: two acts naming the same predecessor, neither replacing the other (§2).
- **Not an act of that layer**: bytes that claim a layer's type and fall outside its format (§2), said with the layer's name: not a Money act, not an Agreements act. One wording, for every layer.
- Of an agreement, **dissolved** or **not dissolved**; of an obligation under one, **met** or **not met**: Agreements' part says when. Of an invoice, **settled** or **not settled**: Money's part says when (Money, rule 15).
- **Disputed**: of an act in an agreement that its maker disowned and another party relied on: Agreements' part says when.
- **Qualifiers.** **As shown**: as far as the acts this verifier holds show, naming what the answer rests on, and, where Terms name keepers (relays in a role Agreements' part gives, §7), how many of them and which. **As anchored**: given against the anchoring (task 11, §6) the Terms name, and **per anchoring**, with another anchoring named: Agreements' part says when. **Relied on, set aside**: Agreements' part says when.
- **The rail's four words.** A **rail** is a payment system outside MOR, used through a rail Module whose rule checks the rail's proof (Money, §2 and rule 9). A rail Module's rule answers a proof **valid**, **invalid**, **pending** or **unknown**, with that Module's fingerprint and the trusted party it rests on (Money, rules 9 and 10). They are the Module's words about the proof, kept apart from the core's; what the core answers of the receipt that carries the proof is given in the core's words above.
- The words Development uses today for the same answers (unknown, pending, void, scoped) are not in this list; its part gives its answers in this list's words (waits on Development). Identity's, Text's and Envelopes' parts give their answers in this list's words.

**How any reader answers.** These rules hold for every layer.

1. An answer about what is latest, what else exists, or whether anything came after is given **as shown**, naming what it rests on. A verifier MUST NOT give such an answer as latest or whole without saying what it stands on. No reader proves that nothing came after.
2. For any answer about the world (a deed done, a thing's quality or quantity, an event, a person's presence or absence), a verifier MUST report who stated it.
3. A verifier MUST NOT report value as moved on the strength of any act but a **receipt**, Money's act that brings into MOR a payment that happened on a rail, checked as Money's part says (Money, rules 5, 9 and 11).
4. Where a verifier cannot apply a rule it needs, because it lacks a cMIP named by fingerprint, lacks an act named by fingerprint, or cannot get an answer from a relay a rule names, it MUST answer **unchecked** for every answer that depends on it.
5. A verifier that stops before it has applied a rule answers **unchecked** for what lies beyond where it stopped, and says how far it followed. It MUST NOT answer **not shown** or **invalid** because it stopped.

## 6. Sockets

- **Task**, or **socket**: a field of an act where a cMIP plugs in and answers one question. Every field of an act that names a cMIP is a task, and nothing else is: a field that names a relay, a Module or an act is not a task. A task says its one question, what the cMIP in it accepts, what it produces, and whom it makes you trust; each is stated in the part of the layer that defines it. One cMIP per socket, with its parameters; the same question asked in two fields is two tasks. A socket left empty has the default its layer's part gives it, where it gives one, and otherwise asks nothing; the default is always one of the declared options, never a third rule, and an answer under it says "by default" (§5).
- **cMIP**: a community specification that fills a socket: it answers that task's question, for some thing or situation. Anyone may write one. A cMIP is named by its fingerprint, which is its MOR name, and declares every task it fills; a verifier counts a cMIP only for the tasks it declares, a guarantee no cMIP may break (below; how a cMIP declares them waits on Development). One cMIP may fill several sockets, of one act or of many; it is then asked each socket's question apart. Many cMIPs may compete for one task; which one an act names is its signer's choice.
- **Module**: a specification under a cMIP, or under a layer's part: a rail, the Module an anchoring names, the code that plays a media type. A Module is a specification: it signs nothing, holds nothing and is paid nothing by itself; the identities acting under it do, and the evidence that a Module was used is signed by a party, never by the Module (waits on Development).
- **Answers with their ground.** Every cMIP and Module gives its answer with its ground; a verifier takes a task's output and uses it where its rules say, and never computes it itself.
- **What no cMIP may break.** Beneath every cMIP, the core keeps: who signed (§2); what names what (§2); a fork (§2); the words and how a reader gives them (§5); that a cMIP counts only for the tasks it declares; that a record which decides status or money counts only alongside something the party who benefits cannot produce alone; that every protection others hold over a party needs that party's signature to change; and each layer's own guarantees, stated in its part.

**The tasks.** One numbering for the whole document; a number is never reused. Number 7, given to a task of Money's in its earlier drafts, which left the core, is not given here, and never reused. Each task is defined in the part of its layer, with its one question, what it accepts and what it produces.

| # | Layer | Task |
| --- | --- | --- |
| 1 | Identity | Identity proofs and credentials |
| 2 | Identity | Naming |
| 3 | Identity | Outside link proofs |
| 4 | Text | Text format |
| 5 | Envelopes | Media interpretation |
| 6 | Money | Payment |
| 8, 9, 10 | | given by Development draft 12 to tasks of the earlier texts of Agreements and Money; not given here, and never reused |
| 11 | Envelopes | Anchoring |
| 12, 13, 14, 15 | | given by Development draft 12 to tasks of the earlier text of Agreements; not given here, and never reused |
| 16 | Money | Routing |
| 17 | Money | Custody |
| 18 | Agreements | Body |
| 19 | Agreements | Completion |
| 20 | Agreements | Power |
| 21 | Agreements | Ending condition |
| 22 | Agreements | Spot |
| 23 | Agreements | Kind |
| 24 | Agreements | Keepers |

**Anchoring** is task 11, Envelopes'. An **anchoring** names a Module; an act that names an anchoring is **anchored**: placed against what that Module reads, as the Module's specification says, through that task; what an anchoring is, and what a Module under it accepts and produces, is Envelopes' part.

## 7. The header, and the three verbs

**The header is the client's, never the verifier's.** It is the human translation of the bytes of the few fields a person needs in order to decide, written by a tool into the text an act finds (§4), so that a person can compare an act's lines with that text by eye; no verifier reads it, and no answer of any layer rests on it.

**The test for a line.** A field takes a line only where what is needed in order to decide must have the human translation of its bytes. A line with no byte behind it has no place in the template.

**Which acts.** Every act of Envelopes, Money, Agreements and Development carries header lines; acts of Identity and of Text find no text, and carry none. Which layer an act is of, and so whether it carries lines, a tool reads from the act's inside, field 0, `spec`, the specification that defines its type, for every act. On a list of acts, an act of Identity or of Text is written by its layer's name and then its type's name, as its part names them, in C3's form; the header still gives it no lines.

**One template.** The template is the one form of the header for every layer. An act's header is the lines the template gives the fields that act carries, and no others. The five common lines are below; each layer's own lines, and the fields of its acts that line C5 names, are in that layer's part. A **statement** is a line whose value is shown; a **pointer** is a line that shows a fingerprint, naming what the row says. A pointer is shown in the forms of "Written for people" (`mid`, `mact`, `mspec`, `mwork`: Identity). A value is shown in the core's names only: never a human word for what acts amount to. An amount is shown in Money's terms (Money, §2). Where a row says "wherever present", an act whose field is absent carries no such line; where a row says "always", the line is written even where the field is absent, with the value the row gives for its absence. In a form, a part in backquotes is written as it stands, and "and" between two parts means that one space separates them.

**Positions.** A position in a list is counted from 0 in the bytes, as the encoding counts it, and MUST be shown to people counted from 1: the bytes' position 0 is written `1`.

**The common lines**, for every act of the four layers:

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| C1 | `act` | the act's own act id, computed from its outside | pointer: the act | always | `mact`; in a text, the line opening the block, `act` and its number (the words' header, below), which says which act the block is for and is not itself compared |
| C2 | `signer` | every act: outside, field 0, `signer` | pointer: the identity that signed | always | `mid` |
| C3 | `kind` | every act: inside, field 0, `spec`, and field 1, `type`; and the field a layer's part names as an act's kind | statement | always | the layer's name and the act type's name, separated by `, `, as its part names them; where the act's part gives a kind, then `, ` and the kind, as that part writes it; where `spec` names a cMIP's act type, the cMIP's `mspec`, then `, ` and the type: by the name the cMIP's own specification gives it, or `type` and its number where it gives none |
| C4 | `text` | the field of the act's route to its text (§4) | pointer: the Text act the act finds | always | `mact`, then `, directly, by` and the field; or `through` the act the act's own route field names, `mact`, and `, by` that field, the rest of the route being that act's own line; in a text, the text itself is written `this text`, since its own act id is computed over the header, and an act of another block `act` and its number; `none`, where the act's type has no route yet (its part gives one) |
| C5 | `chain` | each field of the act that names an act it stands on, as its layer's part lists them | pointer: each act named, with the field | wherever one of those fields is present | `mact` for each entry, after its field's name and a space, entries separated by `; `; the words a layer's part writes for an entry of one of its fields are that part's |

A field of the signer's own line (`prev`, §2, and any field a layer's part uses in its place) and a **reference** (`refs`: the field by which an act says "look at this" of an act it does not stand on; Envelopes, rule 20) are never entries of C5. Whether an act is valid or not valid, the latest, a fork, anchored, or any other answer of a verifier is never a line; a client MAY show the answer beside the line it bears on, in the words of the part that gives it, marked as the verifier's.

**The words' header is lines inside the text.** A text that acts are to find carries its header as lines of its own canonical text, written by a tool from the bytes of every act the text is used for, directly or indirectly. A header MUST NOT be written by hand: a tool writes it, from bytes, and from nothing else.

**Text first.** The text is published first, and the acts that find it after, each pointing back to it. The software prepares, from what the person asks, every act beneath the request, writes the text with its header from their fields, publishes the text, then the acts that point to it. The text's header names no act that comes after it; it states the lines that act will carry, and the act's pointer to the text closes the loop. One text may serve several acts, reached directly or indirectly; its header holds the lines of every one of them.

**Blocks.** The header holds one block for each act the software prepares with the text, the acts that point to it right after it is published. An act made before the text is named in the lines of a block by its fingerprint. Every act made after the text and not prepared with it has no block of its own: its lines are compared with the block of the nearest act on its route that has one, as its layer's part says; its common lines are shown, not compared, there being nothing there to compare them with.

**The least form**, for a tool and a reading eye:

1. The header is the first lines of the text: a line `MOR header`, then the blocks, then a line `MOR header end`, then one empty line, then the words.
2. A block opens with a line `act` and its number, counting from 1 in the order the acts are published. That number stands for the act, which has no act id yet.
3. Every other line is the line's name, a colon, one space, and its value, in the template's form.
4. A block's lines are in the template's order: C2 to C5, then the layers' lines in their parts' order, as each part says.
5. Entries of a list are separated by `; `. A value that names an act of another block is written `act` and that block's number. A value the tool cannot know from bytes when it writes the text is written `to come`.
6. Every line is canonical text (Text): no tab, no space at the end of a line.

**The routes.** Each act type of Envelopes, Money, Agreements and Development finds its text as its layer's part says (§4). An act whose route reaches no text is not valid; where the route runs through an act not held, unchecked (§4).

**Client conformance: matching.** A client that shows an act with its text compares each line the act's bytes give, by the template, with the text's header, line by line, by value (a pointer by the fingerprint it shows, whatever is written beside it; `this text` read as the text's own act id, and `act` and a number as the act that block was matched with): with the block of that act, which is the block whose `kind` is the act's, whose `signer` is the act's or written `to come` (then, whose `for` is the act's), and whose act finds this text by its route; or, for an act with no block, with the block of the nearest act on its route that has one, as its layer's part says. Two wordings say why a line is not compared: **shown, not compared**, where there is nothing to compare it with; and **shown: not a line to compare**, where the line is never compared by rule, whatever the header holds. It shows each line as matching or not matching, and a line the header does not hold, or holds as `to come`, as not in the header. What a client does on a mismatch is its own decision: a good client refuses the act, labels it "not matching" and makes it non-actionable. No verifier can check this: what a client showed a person leaves no act. The check protects the reader of a text another's tool wrote; where one taken client writes the text, its header and the act, they match, and the check sees nothing.

**No line.** The template never carries a line for any of these: whom an act is addressed to (`to`); a title, or any name of an act; the payer, or a gift; a referral; any act of Identity, or any of its fields; what an act stands on, as a line of its own (each is an entry of C5); a cMIP's author, its text, or a name of it apart from its fingerprint; any answer of a verifier; what the words mean; a human word for what acts amount to (an offer, a sale, a subscription). What else takes no line in a layer's acts is that layer's part.

**The three verbs.** A **relay** is a server operated by an identity, which relays acts; homes and keepers are relays in particular roles (Identity; Envelopes, rule 26). An **uploader** lodges an act at a relay; the relay relays it: it takes the act in, passes it on, reads nothing and vouches for nothing; a client fetches it. The core asks of a relay nothing more: accept the lodge, relay the act, let clients fetch it. A relay MAY do more, as a service; the core does not depend on it. Nothing a relay says is trusted unless it is signed (Envelopes, rule 25). Transport is not specified: how a relay program states what it does, in a language every client reads the same way, is Development's part.

## 8. The warning

*Included commentary.* **Agreements is not to be used bare.** In the words of Nobody, allegedly: "This version of agreements is not to be used bare. Big warning needs to be placed on it." And: "If agreements it’s always a cMIP". What an agreement does is always a cMIP's answer; Agreements' part offers the sockets from which rule books are drafted, and carries this warning again at its head.

## 9. Open technical parameters

The values these rules depend on and this frame does not fix.

- **The keys of `for` and `text`** (§4), in every act that carries them: the encoding's.
- **The identifier of a relay** (§5, §7), by which Terms name a keeper and an identity its homes: Identity's part names a home by its operator's identity (Identity), and Envelopes names every relay so: its operator's identity, and none of its own (Envelopes, rule 26).
- **One document, one fingerprint** (§1): how this document is named once it is a Text act, and whether the whole is one name: Development's part.

## Identity

*Layer 0, the ground. Identity's part, fourth draft: the scribe's sessions I1 to I4, 10 and 11 December 2026, written from Identity's draft 16 (`spec/MIR-identity-draft-16.md`, which stays the record) by three moves and no fourth: what served only what is gone is removed; reasoning, advice, history and every example are in `MIR-companion.md`; the rest is said once, in the frame's words. What Identity's rules decide is draft 16's, save where his decisions of 11 December change it (the companion, 5.11 and 5.12). In this part a bare § names one of its own sections; the frame's are written "the frame, §n". Rules keep draft 16's numbers, so that what the other parts cite stays; a number whose rule is not written is named where it falls. The other parts cite them as "Identity, rule n".*

### 1. Purpose

Identity defines what an identity is, how it is born, how its keys are replaced, where others check it, how others reach it, how it relates to other identities, and how it ends. Every act is signed by an identity (the frame, §2), so every client implements Identity (the frame, §3). An act of Identity is judged in Identity alone (the frame, §3). Every format of Identity is closed (the frame, §2) and none lists `for` or a route to a text: an act of Identity carries neither (the frame, §4).

An identity is the act id of its genesis (the frame, §2), and never changes. Keys sign for it, and are replaced by rotation. Its homes are where anyone holding the identity learns which key signs for it now, and where its content and its inbox are found.

Nothing is beneath Identity. It reads Envelopes for the shape of an act and for the running summary (Envelopes, §3). Every rule here is decided from identity chains, home receipts, log summaries and the acts a verifier holds; no rule of Identity needs an act of a layer above.

### 2. Definitions

A word in bold is defined where it first appears, here or in the frame; no word the frame defines is defined again.

**The identity and its keys.**

- **Genesis**: the act that founds an identity. The identity is its act id (the frame, §2).
- **Owner**: whoever holds an identity's keys.
- **Signing key**: the key that signs an identity's everyday acts. It never adds to the identity chain.
- **Chain key**: a key of a post-quantum scheme, committed in advance by its hash in the identity-chain act before, revealed and used once, to sign a rotation. *Included commentary.* Two keys, so that they can be kept separately, for safety: the chain key is single use, and has no place in a client.
- **Identity chain**: the genesis, then the identity's rotations, each naming the one before. Only the chain key adds to it. The genesis is at **position** 0 of the chain, the first rotation at 1, and so on.
- **Rotation**: an act of the identity chain, signed with the chain key its predecessor committed, that installs a new signing key, commits the next chain key, and names the acts it keeps.
- **Sequence**: a line of everyday acts of one identity, each naming the one before in `prev` (the frame, §2). An identity may keep one sequence or several; the split is the owner's choice.
- **Everyday act**: every act of an identity but an act of its identity chain. It is signed with the signing key, carries `signer`, `binding` and `prev`, and sits in a sequence.
- **Binding**: the outside field of an everyday act naming the act of the signer's identity chain that set the key signing it.
- **Kept tip**: an act a rotation names as the latest genuine act of a sequence, with its position in the sequence and the running summary of the sequence up to and including it (Envelopes, §3, "The running summary"). **Kept ancestry**: the kept tips and every act they descend from, so that anyone can show an act lies within it without opening a private act.
- **Disowned**: named by a rotation as not kept, though within its kept ancestry.

**Homes.**

- **Home**: a relay (the frame, §7) in the role of storing and serving identity chains. A relay is not an identity: it is operated by one, which signs everything the home states. A home is declared by its operator's identity and an **address hint**, a text that says where the home can be reached and is never checked. A home checks what it stores and signs home receipts for it, and never signs for the owner. "Home" names a role, not a size.
- **Operator**: the identity that runs a home and signs its home receipts, log summaries and objections. Homes are counted per operator.
- **Self-hosted home**: a home operated by the identity itself; a **self-hosted identity** is one that is its own home, trusted on its own signatures.
- **Home receipt**: a home's signed act stating that it holds a given identity-chain act, at a given position of that chain, as the first valid act it accepted at that position, recorded at a given position of the home's own log. It counts only alongside the act it names. (The frame's "receipt" is Money's; Identity's is the home receipt, so named here.)
- **Home rule**: the identity's declared rule for which homes count: one **authoritative** home, or a **threshold** of distinct operators.
- **Log summary**: a home's signed act summarising its whole log of home receipts as a Merkle tree root.
- **Auditor**: an identity the owner declares as such: it checks that a home's new log summary extends the one before, cosigns it, and signs absence statements. It need run no relay.
- **Audit**: the owner's declared requirement that its home receipts be audited: a home receipt then counts only under a log summary **cosigned** by the required number of its auditors.
- **Counts**: of an act of the identity chain, that it is the chain's act at its position for every verifier (§4.5); of a home receipt, that it is read toward the home rule (§4.4).

**Reaching an identity, and relating to others.**

- **Route**: where an identity's content of a given scope is found (an **outbox** route), or where others deliver acts of that scope addressed to it (an **inbox** route).
- **Name**: a text an identity gives itself under a naming cMIP (task 2), which defines its form and its resolution.
- **Link**: a two-way statement, a **link claim** by one side and a **link confirmation** by the other, that two identities belong to the same entity; one side may be an account on another protocol. A **link termination** ends it.
- **Declaration**: an entry of the **declarations slot** of a genesis or a rotation: a specification, a kind that specification defines, and a value. The layers' parts and cMIPs' specifications define the kinds and what they mean; Identity carries the slot, and only the chain key changes it.
- **End** (to check: the MOR lead's name): the declaration, of the kind this part defines for it, by which this identity ends on MOR (§4.7).

**Rare cases.**

- **Homeless rotation**: a rotation that names new homes and counts without home receipts from the old ones, where those are gone (§4.9).
- **Gone**: of a home, shown no longer to serve, as the homeless procedure says (§4.9).
- **Objection**: an old home's act naming a homeless rotation, which shows the home alive after the rotation was made.
- **Absence statement**: an auditor's act naming a homeless rotation and a home it found not answering.
- **Closure**: a declaration, carried in a rotation of a home's operator, that the home stops serving every identity.
- **Escape endorsement**: an act signed with the owner's current signing key, naming a homeless rotation: with it the rotation carries both of the owner's keys (§4.10).
- **Final**: of a homeless rotation, that no objection can make it not valid any longer (§4.11); until then it is **provisional**.
- **Proven dishonest**: of a home, for one identity at one position, as rule 45 says.

**The answers.** Identity answers in the frame's words and no other (the frame, §5). Of what each is said here:

- **Invalid**: an act that fails a check the bytes of the act, and of the acts it names, fix: no act the verifier does not hold could make it count. Where a check below says what a failure means, that is the answer; where it does not, the failure makes the act invalid.
- **Not valid**: an act that does not pass a rule as the acts held stand, where acts not yet held could change the answer: an act its signer's rotation left out or disowned (rule 34); an act its signer signed after an end (§4.7); a rotation that passes its checks but does not count, because another counts at its position or an objection stands against it; a home receipt its operator's rotation did not keep. Not valid is not invalid: what is not valid is shown, with the rule it fails and what it rests on, and counts for nothing while the answer stands.
- **Unchecked**: the verifier lacks what a rule needs: an act named in a field that it does not hold; the home receipts a home rule needs, so that no rotation counts yet at a position; the line below a kept tip, which it cannot rebuild; evidence whose signer's chain it cannot resolve; a scheme it does not implement. An act the verifier does not hold is unchecked to it, and so is every act that rests on it. Where a rule the verifier can apply shows an act invalid, invalid is the answer, whatever else is lacking.
- **Fork**: two acts of one identity chain at one position, or two acts of the Routes type (type 3) naming one predecessor. What resolves each is below (§4.5, §4.3).
- **Not an Identity act**: bytes claiming an Identity type that fall outside its format (§3).
- **As shown**: every answer about which act of a chain is latest, or whether anything came after, is given as shown (the frame, §5, rule 1); and an answer that rests on the verifier's own attempt to reach a home is given as shown, naming the attempt (§4.11).

### 3. The data each act carries

#### Encoding and conventions

Written here once, for every part (the frame, §2).

**Encoding.** Every act, and every structure the core hashes or signs, is encoded in deterministic CBOR: RFC 8949's core deterministic encoding (section 4.2.1), which is:

1. Every integer, length and tag number is in the shortest form that holds it.
2. Every string, array and map has a definite length.
3. The keys of each map are distinct and ordered by the bytewise lexicographic order of their encodings.
4. A floating-point value is in the shortest of the half, single and double forms that preserves its value exactly, NaN payloads included (RFC 8949, section 4.1, preferred serialization).
5. A text string is valid UTF-8.
6. No data item is nested more than 128 levels below the outermost one (Envelopes, rule 2): an array's items, a map's keys and values, and a tag's content each sit one level below what holds them.
7. The bytes hold exactly one data item, with nothing after it.
8. A simple value is written in one byte where it can be (0 to 23, `false`, `true`, `null`, `undefined`); a two-byte simple value below 32 is not well-formed.

A verifier MUST reject bytes that are not in this encoding. Tags and simple values are allowed by the encoding and carried as they are, a tag's content decoded and checked as any item (its text strings are text fields: Text) and its meaning never checked; whether a field may hold one is its format's to say, and no format of the core allows a tag, a float or a simple value other than `true`, `false` and `null` where it does not write `any`.

**Formats.** Formats are written in CDDL (RFC 8610), with these conventions, which every part follows:

- Every map a format defines is closed. Its keys are the small unsigned integers it lists. A key it does not list, a key that is not an unsigned integer, a required key missing, or a value of another type than the one written puts the act outside its format: it is **not an act of that layer** (the frame, §2 and §5). Duplicate keys never reach this point: the encoding refuses them.
- `? n => x` is optional: absent, the field is not given. It is never written as `null` unless the format writes `/ null`. Where a format says a value is written as absent (a route's kind 0), writing it puts the act outside the format.
- `uint` is an unsigned integer (major type 0), from 0 to 2^64 − 1; a negative integer is never a `uint`. `bstr` is a byte string; `bstr .size n` one of exactly `n` bytes; `hash` is `bstr .size 32`. `tstr` is a text string, and every `tstr` is canonical text (the frame, §2), address hints included. `true` is the value true alone. `any` is any data item the encoding allows.
- A map written `{ * any => any }` (an act's payload in the envelope) takes any keys at the encoding's level; the format of the act's type closes it.
- `[ a, b ]` is an array of exactly those items, in that order, a trailing `? c` being one item more or none; `[+ x]` is an array of one or more `x`; `[* x]` of zero or more.

The core sets no length bound beyond these; homes and relays set their own.

**Hashes.** Every hash is SHA-256, 32 bytes. A tagged hash is computed as in BIP-340: `tagged_hash(tag, x) = SHA-256(SHA-256(tag) || SHA-256(tag) || x)`, the tag hashed as its UTF-8 bytes. Every tag the core uses begins with `MOR/` (the frame, §2); Identity's are `MOR/act` and `MOR/safety`; each other part names its own. A tag is a fixed string, never a reference to a layer. A plain SHA-256, untagged, is used only where a part says so: in Identity, the Merkle tree of a home's log (RFC 9162, below).

**The act id.** It is `tagged_hash("MOR/act", outside)`, where `outside` is the encoded outside of the act, which commits to its locked inside (Envelopes, §3). The signature is not part of it (the frame, §2).

**Signature schemes.** A scheme is a founding number, or the fingerprint of a signature-scheme specification (the frame, §2; its fields wait on Development) that defines its key encoding, signature encoding and verification.

| Scheme | Name | Public key | Signature | Used by |
| --- | --- | --- | --- | --- |
| 1 | Schnorr over secp256k1 (BIP-340) | 32 bytes (x-only) | 64 bytes | signing keys |
| 2 | SLH-DSA-SHA2-128s (FIPS 205) | 32 bytes | 7,856 bytes | chain keys |
| 3 | SLH-DSA-SHA2-128f (FIPS 205) | 32 bytes | 17,088 bytes | chain keys |
| hash | as the specification defines | as defined | as defined | either, as the specification says |

In a signature, a signing key or a chain-key commitment, the scheme is written as the unsigned integer 1, 2 or 3, or as a 32-byte fingerprint; any other value makes the act invalid. A key or a signature of a founding scheme whose length is not the one in the table makes the act invalid. An act's signature always signs the 32-byte act id; a signature a format carries inside a payload signs what that format says. SLH-DSA signatures are pure FIPS 205 signatures (no pre-hash) with the context string `MOR`, its three ASCII bytes. Both SLH-DSA variants are allowed; the owner's client chooses. A verifier that does not implement a scheme answers **unchecked** for the act, never valid (rule 9). A rotation's own validity never depends on the scheme of the signing key it installs.

**Chain key commitment.** A chain key is committed as `tagged_hash("MOR/safety", scheme || key)`, where `scheme` is the one-byte number or the 32-byte fingerprint, and `key` the public key.

**The specification an act names.** Every act names, inside, the specification that defines its type (the frame, §2). For the acts below it is written `IDENTITY`: how this document, or this part of it, is named once it is a Text act is the frame's §9 (Development's part).

#### Written for people

**The form.** An object a person copies is written in bech32m (BIP-350), in small letters: its label, the separator `1`, its data in bech32's 32 characters, and a six-character checksum. A reader also accepts the same string written all in capitals (BIP-350; a QR code's), and refuses one mixing capitals and small letters.

**The labels**, one per kind of thing hashed, never per meaning:

| Label | What it names | Its data |
| --- | --- | --- |
| `mid` | an identity | its 32 bytes, the act id of its genesis |
| `mact` | an act | its 32-byte act id |
| `mkey` | a public key, signing or encryption | Identity's `[scheme, key]`, or for an encryption key Envelopes' `enc-key` (Envelopes, §3), in deterministic CBOR |
| `mspec` | a specification | its 32-byte fingerprint |
| `mwork` | a work: the hash of its complete plaintext (Envelopes, §3) | its 32-byte work hash |

**A reader refuses, saying why:** a checksum that does not hold; mixed capitals and small letters; a label neither this section nor a specification the reader implements defines; data of the wrong length or shape for its label; and a string of another kind than the one asked, naming both.

**No form for any secret.** No label writes a private key, a seed or a content key: nothing secret can look like something safe to paste.

**Where an identity lives.** The where-it-lives form is the short form followed by `?r=` and an address hint, percent-encoded where it must be (RFC 3986), repeated with `&r=` for each further hint. The hints lie outside the checksum: hints never decide (the frame, §2). A reader MAY look there first; what it finds counts only as the signed acts it gets back.

**Bare hexadecimal stays accepted** for a 32-byte hash: 64 characters, 0 to 9 and a to f, read as the kind the reader asked for.

**A kind a cMIP defines** MAY write its own objects in the same form under a label of its own, written in its text, never one of the five above.

#### The envelope

Every act is an act in Envelopes' shape: an outside (`signer`, `binding`, commitments, and for a public act its content key), a locked inside (`spec`, `type`, `prev`, `objects`, payload, position, summary, `refs`, hint, salt, `for`), and a signature (Envelopes, §3). Below, `signer` and `binding` are outside fields; `prev`, `objects` and payload are inside fields.

Every act of Identity is a public act, except a private link (rule 17).

The genesis and a rotation carry neither `binding` nor `prev`: they belong to the identity chain, not to a sequence. Their position is the one in their payload (field 1; the genesis is position 0); an inside position or running summary (inside keys 5 and 6) on an identity-chain act is not read, and nor are its `refs`, hint and outside `to`. The genesis carries no `objects`; a rotation's `objects`, if any, are not read.

**What an Identity act names in `objects`.** Where this part says an act names another in `objects`, the act carries the entry `[ chain, named ]`, `named` being the act named, and `chain` the identity whose chain or sequence it concerns:

| Act | Its entry | What a verifier reads |
| --- | --- | --- |
| Name withdrawal (5) | `[ signer, name act ]` | an entry whose second item is the name act |
| Link confirmation (7), of a claim | `[ claim's signer, claim ]` | an entry whose second item is the claim |
| Link termination (8) | `[ claim's signer, claim ]` | an entry whose second item is the claim |
| Cosignature (10) | `[ home's operator, log summary ]` | an entry whose second item is the log summary |
| Objection (12), absence statement (13), escape endorsement (14) | `[ identity, homeless rotation ]`, `identity` the one the rotation is for | exactly that one entry and no other; more puts the act outside its format. The chain MUST be that identity |

For the acts of the first four rows, one entry is enough, and an act carrying more names each act an entry names. Such an entry names an act; two acts of this part naming one act so are a fork of that chain as Envelopes reads it (Envelopes, rule 15), which this part reads as normal: each such act counts as its own rule says, and nothing of Identity turns on the fork.

```cddl
hash   = bstr .size 32
scheme = 1 / 2 / 3 / hash
```

#### Shared parts

```cddl
signing-key      = [ scheme, key: bstr ]
chain-key-commit = [ scheme, commit: hash ]

home      = [ operator: hash / null, hint: tstr ]   ; null: self-hosted, operated by this identity
home-rule = [ 0, index: uint ]                      ; one authoritative home
          / [ 1, threshold: uint ]                  ; a threshold of distinct operators

audit = [ threshold: uint, auditors: [+ hash] ]     ; cosignatures required, and from whom

declaration = [ spec: hash, kind: uint, value: any / null ]   ; null removes the kind
protocol-id = [ protocol: tstr, identifier: bstr ]  ; protocol "mor" for a MOR identity, its identifier the identity's 32 bytes;
                                                    ; a "mor" identifier (the three small letters exactly) of another length names no MOR identity, and no client follows it
```

How an address hint and a null operator are read is in §4.4 ("A home's address").

#### Types defined by Identity

| Type | Name | Signed by | Adds to |
| --- | --- | --- | --- |
| 0 | Genesis | the first signing key | identity chain |
| 1 | Rotation | the revealed chain key | identity chain |
| 2 | Home receipt | the operator's signing key | the operator's sequence |
| 3 | Routes | signing key | a sequence |
| 4 | Name | signing key | a sequence |
| 5 | Name withdrawal | signing key | a sequence |
| 6 | Link claim | signing key | a sequence |
| 7 | Link confirmation | signing key | a sequence |
| 8 | Link termination | signing key | a sequence |
| 9 | Log summary | the operator's signing key | the operator's sequence |
| 10 | Cosignature | the auditor's signing key | the auditor's sequence |
| 12 | Objection | the operator's signing key | the operator's sequence |
| 13 | Absence statement | the auditor's signing key | the auditor's sequence |
| 14 | Escape endorsement | the owner's current signing key | a sequence |

Types 11, 15 and 16 are not defined, and no such number is reused: 11 was retired by draft 16 (a home closes by a rotation of its operator, rule 50); 15 and 16 are not written in this part (the companion, 5.11 and 5.4).

On a list of acts an act of Identity is written `Identity, ` and its type's name as this table gives it (the frame, §7, C3); it carries no header line (the frame, §7).

#### Genesis (type 0)

```cddl
genesis-payload = {
  0 => signing-key,       ; the first signing key
  1 => chain-key-commit,  ; commitment to the first chain key
  2 => [+ home],          ; one or more homes
  ? 3 => home-rule,       ; only with several homes; absent means the default (rule 2)
  ? 4 => [+ declaration], ; declarations, of the kinds the layers' parts and cMIPs' specifications define
  ? 5 => audit            ; require audited home receipts; absent means not required
}
```

Outside: no `signer` or `binding`. Inside: `spec`, `type` 0 and the payload, with no `prev` or `objects`. The signature is by the first signing key. The identity is the act id of the genesis.

#### Rotation (type 1)

```cddl
rotation-payload = {
  0 => hash,               ; the previous identity-chain act
  1 => uint,               ; position in the identity chain: 1 for the first rotation
  2 => signing-key,        ; the new signing key
  3 => chain-key-commit,   ; commitment to the next chain key
  4 => [* kept-tip],       ; kept: the latest genuine act of each kept sequence
  ? 5 => [+ hash],         ; disowned: acts within the kept ancestry the owner does not keep
  ? 6 => [+ home],         ; a new set of homes
  ? 7 => home-rule / null, ; a new home rule; null returns to the default
  ? 8 => [+ declaration],  ; new declarations, replacing those of the same kind
  ? 10 => audit / null,    ; a new audit requirement; null removes it
  ? 11 => true,            ; homeless: counts without the old homes (field 6 required)
  ? 12 => true             ; closure: the signer's home stops serving every identity
}

kept-tip = [ act: hash, position: uint, summary: hash ]   ; the tip's id, its position, and the running summary including it
```

Outside: `signer`, no `binding`. Inside: `spec`, `type` 1 and the payload, with no `prev`. The signature is by the chain key committed in the previous identity-chain act; its public key is revealed in the signature itself. Field 1 is at least 1. A rotation carrying field 11 carries field 6; one that does not is invalid (rotation check 4). Fields 11 and 12 are written only as `true`, absent otherwise. Field 9 is not written, and never reused (the companion, 5.11).

#### Home receipt (type 2)

```cddl
receipt-payload = {
  0 => hash,   ; the identity whose chain act is held
  1 => hash,   ; the identity-chain act held
  2 => uint,   ; its position in that identity chain
  3 => uint    ; its position in the home's own log
}
```

A home receipt is an everyday act of the home's operator. Its log position is a counter kept by the home, starting at 0 for the first home receipt it signs and increasing by one with every home receipt, for any identity; it is the home receipt's index in the home's Merkle tree (below).

#### Routes (type 3)

```cddl
routes-payload = {
  0 => uint,               ; version: 1 for the first routes act, then the previous version plus one
  ? 1 => hash,             ; the previous routes act (absent only for version 1)
  2 => [* route]
}
route = [ scope: hash / null, hints: [+ tstr], ? kind: 0 / 1 ]
; scope: a specification's fingerprint, or null for everything else
; kind 0 (default): outbox, where this identity's content of that scope is found; written as absent, never as 0
; kind 1: inbox, where others deliver acts of that scope addressed to this identity
```

Version 0 is no version: a routes act carrying it is invalid, as is version 1 carrying field 1, or a later version without it. Routes acts form their own chain: each names the one before it, and its version is exactly one more. An identity MAY declare no inbox.

#### Name (type 4) and name withdrawal (type 5)

```cddl
name-payload = {
  0 => tstr,   ; the name
  1 => hash    ; the naming cMIP that defines its form and resolution (task 2)
}
```

A name withdrawal names the name act in `objects` and has an empty payload.

#### Link claim (type 6), confirmation (type 7) and termination (type 8)

```cddl
link-claim-payload = {
  0 => protocol-id, ; the other side: protocol and identifier
  ? 1 => bstr       ; proof from the other protocol, as a cMIP defines it (task 3)
}
```

A confirmation names the claim in `objects` and has an empty payload; it is signed by the MOR identity the claim names. Where the other side is an account on another protocol, it confirms instead by signing the claim's act id in its own protocol; that signature is carried in the claim's proof field, and a cMIP for that protocol defines how to check it (task 3). Either side may start: an account elsewhere can sign first, and the MOR identity then publishes the claim carrying that proof. A termination names the claim in `objects`, has an empty payload, and is signed by the MOR side; an account elsewhere ends a link by the means its own protocol offers. A private link is stored as private acts, their keys delivered in sealed containers (Envelopes, §4.3).

#### Log summary (type 9) and cosignature (type 10)

```cddl
log-summary-payload = {
  0 => uint,          ; size: number of home receipts in the home's log
  1 => hash,          ; root: Merkle tree root over the home receipts' act ids, in log order
  ? 2 => hash         ; the home's previous log summary; absent for the first
}
```

The Merkle tree is built as in RFC 9162, section 2.1, with plain SHA-256, over the home receipts' act ids in log order: a leaf is `SHA-256(0x00 || act id)`, a node `SHA-256(0x01 || left || right)`, the empty tree's root `SHA-256()` of nothing. A home receipt's log position is its index in that tree, from 0. An **inclusion proof** shows that a home receipt sits at its position under a root; a **consistency proof** shows that a later summary extends an earlier one.

**Proofs, as a verifier is handed them.** Proofs are not acts. How a client asks a home for them is transport's (Development's part); what a verifier checks of a proof it is handed, in this encoding, is the core's:

```cddl
inclusion-proof   = [ summary: hash, receipt: hash, index: uint, path: [* hash] ]
consistency-proof = [ old: hash, new: hash, path: [* hash] ]
```

- In an inclusion proof, `summary` is the act id of a log summary, `receipt` the act id of a home receipt signed by the same operator, `index` its log position (equal to the home receipt's field 3; otherwise the proof proves nothing), and `path` the audit path of RFC 9162, section 2.1.3.1, from the leaf upward. The verifier holds both acts and checks the path as RFC 9162, section 2.1.3.2, against the summary's size (field 0) and root (field 1); `index` lower than the size.
- In a consistency proof, `old` and `new` are the act ids of two log summaries of one operator, `path` the proof of RFC 9162, section 2.1.4.1. The verifier holds both and checks it as section 2.1.4.2, against their sizes and roots; an old size of 0, or larger than the new, proves nothing.

A proof that fails its check proves nothing, and makes no act invalid.

A cosignature names the log summary in `objects` and has an empty payload. It is signed by the auditing identity.

#### Objection (type 12) and absence statement (type 13)

```cddl
objection-payload = {
  0 => hash                       ; the identity the homeless rotation claims
}

absence-payload = {
  0 => hash,                      ; the home found not answering (its operator)
  ? 1 => hash                     ; the last log summary of that home the auditor has seen
}
```

An objection and an absence statement name the homeless rotation in `objects` (§4.9).

#### Escape endorsement (type 14)

```cddl
escape-endorsement-payload = {
  ? 0 => [+ hash]       ; earlier rotations at the same position the owner abandons
}
```

An escape endorsement names a homeless rotation in `objects` (`[ identity, homeless rotation ]`). What it abandons and who signs it are in §4.10.

### 4. The validity rules

#### 4.1 An identity is born

**Rule 1. Genesis.** A genesis MUST be signed by the signing key it declares, and MUST declare at least one home.

**Rule 2. Several homes: the home rule, and its default.** With several homes, a genesis MAY declare a home rule, in one of two forms: one authoritative home, or a threshold greater than half the distinct operators of the declared homes. If it declares none, the default applies: the threshold of the smallest number greater than half the distinct operators (n divided by 2, rounded down, plus 1, for n operators), computed from the home list, with a single operator's homes counted as one; or, where one of the homes is self-hosted, that home is authoritative and the others are backups. The default is always one of the two declared forms, never a third.

**Rule 3. A single home's security is the owner's.** *Client conformance.* An owner who relies on a single home or an authoritative home SHOULD be told plainly that the home's key security is part of their own.

**Rule 4. Self-hosting is a trust model.** A self-hosted identity is trusted on its own signatures: its rotation counts with no home receipt and no first-held-wins. A verifier that holds only one rotation at a position of it counts that rotation. A self-hosted identity re-homes by a rotation that counts on its own signatures; a homeless rotation at a self-hosted identity counts only with an escape endorsement (§4.10), and then only once the new homes' home receipts meet the rule it declares (the homeless procedure, step 5): its old home, the identity itself, is never gone (step 4). Two rotations served at one position of a self-hosted identity are a fork nothing resolves: no rotation counts there, and the owner leaves it by the escape (§4.10; rule 29's second exception).

**The genesis checks.**

1. `signer`, `binding`, `prev` and `objects` are absent.
2. The key in the signature equals the signing key in the payload.
3. At least one home is declared.
4. If a home rule is present: the homes have at least two distinct operators; an index is lower than the number of homes; a threshold is greater than half the number of distinct operators and no greater than that number. Homes are counted per operator: several homes run by one operator count as one.
5. If an audit requirement is present: at least one auditor is declared, and the threshold is at least one and no greater than the number of auditors. The auditors are distinct identities: a list naming one twice counts it once, and a threshold above the distinct count makes the genesis invalid.

#### 4.2 Signing: keys and bindings

Every act has exactly one signer (the frame, §2). An act that needs the agreement of two identities, such as a link, is two acts, one by each, the second naming the first.

**The verification procedures** are: the checks on every act (§4.2), the genesis checks (§4.1), the rotation checks (§4.5), the everyday checks (§4.2), the home receipt checks (§4.4), conflicting home receipts (§4.8), log summaries and audits (§4.12), the homeless procedure (§4.9), the objection and absence statement checks (§4.9), resolving an operator (§4.4), which rotation counts (§4.5), and which value counts (§4.3). A verifier runs the steps of each procedure in order. Where a procedure does not say what a failure means, the failure makes the act invalid. A check the verifier cannot run, because it does not hold an act the check needs, makes the act **unchecked**, not invalid (§4.6, "A verifier that cannot tell").

**Rule 5. The verifier runs the checks.** A verifier MUST run the verification procedures of this part. In particular, it MUST check that the signature is valid for the key it names, and, for an everyday act, that its binding names an act of the signer's identity chain that bound that key and counts.

**Rule 6. A signing key never adds to the identity chain.** A signing key MUST NOT sign an act that adds to the identity chain, save the genesis that declares it (rule 1).

**Rule 7. A chain key signs only rotations.** An act signed with a chain key MUST be a rotation. Any other act signed with a chain key is invalid.

Rule 8 is not written (the companion).

**Rule 9. A client implements every layer it acts on.** A client MUST implement every layer that defines an act it acts on (the frame, §3). A client that meets an act of a layer it does not implement, or an act signed under a scheme it does not implement, answers **unchecked**, never valid.

**The checks on every act.**

1. Decode the act; reject it unless it is deterministic CBOR in Envelopes' shape (Envelopes, rule 1).
2. Check that it is public, save a private link (rule 17): its content key is on the outside, and it opens the inside, which matches the inside commitment.
3. Compute the act id from the outside.
4. Check that the scheme is one this verifier implements and the signature is valid for the act id under the key in the signature. A scheme this verifier does not implement makes the act unchecked, not invalid.

**The everyday checks** (types 2 to 14).

1. `signer`, `binding` and `prev` are present.
2. `binding` names an act of the signer's identity chain, the genesis or a rotation, that counts, and the key in the signature equals the signing key that act set. Where the key in the signature is not the key that act set, the act is invalid. Where that act is a rotation that does not count yet (rule 28), the act is **unchecked**, naming the rotation and the home receipts lacking, until that rotation counts; where that rotation can no longer count, the binding names no act that counts and the act is **not valid**, save where an escape abandons that rotation (§4.10): an act bound to a rotation an escape abandons is judged as rule 34 judges an act outside a rotation's kept ancestry: not valid. Where the verifier does not hold the act the binding names, the act is unchecked. Where the binding names the rotation that carries an end that counts, or a rotation after it, the act is **not valid**, naming §4.7 and the rotation that carries the end, unless this check shows it invalid.
3. If a later rotation of the signer counts, the act's answer follows rules 33 to 35. A rotation judges only acts signed with the key it replaces.

#### 4.3 Everyday acts: routes, names and links

Rules 10 and 11 are not written (the companion, 5.11).

**Rule 12. Anyone can find anyone.** Any two identities can find each other without already sharing a relay: an identity's home is known from its declaration, anyone can query the home, and the home serves the routes, which may include an inbox. An act counts for a verifier only once the verifier holds it (the frame, §2); nothing forces propagation, and delivery is the signer's interest (Envelopes, §4.7).

**Rule 13. A stolen signing key and the inbox.** A thief holding the signing key can redirect the inbox route until the owner rotates, as with the encryption key (Envelopes, §4.12). Deliveries made into that window go where the thief pointed; the rotation leaves the thief's routes act not valid, and the sender re-delivers.

**Rule 14. A link needs both sides.** A link counts only when both sides have signed: the claim and a confirmation, in MOR or through a proof from the other protocol. A claim without a confirmation is not a link, and clients MUST NOT display it next to the identity it names.

**Rule 15. Either side may end a link.** Either side MAY end a link alone. The ending applies to every act that names the termination, directly or through acts that name it; it does not erase that the link existed.

**Rule 16. A link gives no authority.** A link gives no authority.

**Rule 17. Private links.** Every act of Identity is a public act, except a link's claim, confirmation and termination (types 6 to 8), which MAY be private, as Envelopes defines a private act (Envelopes, §4.3), their key delivered only to whoever should see them. Copies of a private link MUST be encrypted separately, so that stored copies cannot be matched to each other. For a private link act:

- It counts only if its sealed form is published at the homes its signer's chain names at the link act's binding (its place in that chain); a later move of homes does not undo it. An owner who holds back one half delays the link, which counts only once both are published (rule 14).
- What a verifier found at those homes is an input like its own attempts: a link gives no authority (rule 16), so a link never decides anything binding, and its standing from one verifier's fetch is never needed for anything that does.
- A link nobody can fetch from those homes is unchecked, never invalid.
- A link its signer's rotation left out is not valid whether or not it was fetched: the rotation is judged first.

Only key holders can tell a private act's type, so a verifier that opens a private Identity act of any other type answers invalid.

**Which value counts: declarations, routes, names and links.**

1. **Declarations**: for each specification and kind, the entry in the counting identity-chain act with the highest position counts. A null value means the kind is not declared.
2. **Routes**: follow the routes chain from version 1; each act must name the previous one and carry its version plus one. The latest act of an unbroken chain with no fork counts. Two valid routes acts naming the same predecessor, or two of version 1, are a **fork** of the routes chain from that point (from the start, for two of version 1, so that no routes act counts): clients use the last act before the fork and warn the owner, who resolves it by rotating. A fork behind an act the owner's later rotation kept is resolved by that rotation; clients need not rewind past it.
3. **Names**: a name counts while its name act is valid and no valid withdrawal by the same identity names it.
4. **Links**: a link counts when a valid claim and a valid confirmation by the identity it names both exist, and no valid termination by either side names the claim.

#### 4.4 Homes and home receipts

**Rule 18. A home checks before it stores.** A home MUST check a rotation's validity before storing it, and MUST NOT store an invalid one.

**Rule 19. A home keeps and serves.** A home MUST NOT drop a valid rotation it has accepted, and MUST serve the full identity chain it holds.

**Rule 20. A home receipt for every chain act.** A home MUST sign a home receipt for every identity-chain act it accepts, and MUST serve its home receipts with the chain. No verifier can check a home's compliance with rules 19 and 20: it shows only through its home receipts, its cosigned summaries and the other homes, and no verifier can prove an omission. The core decides alike on the same evidence and does not promise the same evidence; completeness and freshness are the market's.

**Rule 21. Rely on home receipts.** Clients SHOULD rely on home receipts, not on a home's unsigned answers.

**Rule 22. What a home serves besides the chain.** A home SHOULD store and serve the identity's latest routes act, name acts and public links, and MUST store and serve the sealed form of its private links, since a private link counts only where it is published (rule 17).

**Rule 23. Consult the homes.** A client SHOULD consult the homes before relying on an identity's act.

**Rule 24. A home's own acceptance conditions.** A home MAY apply its own conditions before accepting a rotation. A home's acceptance conditions can refuse the owner as well as a thief. Where a condition depends on a device the owner may lose, losing that device at a single or authoritative home, or at homes enough to block the home rule, can mean losing the identity: the normal rotation is refused, the homeless rotation is objected to, and the escape needs the signing key that was on the device.

**Rule 25. Device-bound policies are never the default.** *Client conformance.* A client MUST NOT choose a device-bound acceptance policy at a single or authoritative home, or at homes enough to block the home rule, by default. Where the owner chooses one, the client MUST say what it costs, and SHOULD require a backup of the signing seed first.

**The home receipt checks.**

1. **The home receipt names a real act.** The verifier holds the identity-chain act the home receipt names; that act passes the checks for its type (the genesis checks or the rotation checks); its identity, or its signer, is the identity the home receipt names; and its position is the position the home receipt states. A home receipt that fails this check is neither support nor conflict: it is ignored for every purpose below.
2. The home receipt is valid as an everyday act of the home's operator.
3. The home is declared in the home set in effect for that chain position: the homes set by the identity-chain act at the position before; or, for a homeless rotation, a home in the new set it declares (the homeless procedure, step 5).
4. If audit is required: an inclusion proof shows the home receipt at its log position under a log summary of the home carrying at least the required number of valid cosignatures from the declared auditors. Otherwise the home receipt does not count. Where the position is a fork of two rotations revealing the same chain key, each is judged under the audit requirement in effect before the position; a rotation alone at its position is judged under the requirement it declares, or, if it declares none, the one in effect before it.
5. The operator's own rotations judge its home receipts as rule 34 judges any act of the operator's, with two exceptions. A home receipt under a cosigned log summary can never be made not valid by the operator's rotation. A home receipt that counted toward the home rule at a position (the rotation it names counting there by it, the operator's later rotations left aside) keeps counting there whatever the operator's later rotation keeps, disowns or, by an escape, abandons, and stays **valid**, every answer naming this check. Every other home receipt outside the kept ancestry of the operator's later counting rotation is not valid.

A self-hosted home signs no home receipts: the rotation the identity itself serves stands in for one (§4.5, "Which rotation counts").

**Resolving an operator.** To check a home receipt, a verifier needs the operator's identity chain, which it obtains from the operator's own homes, like any identity's. A self-hosted identity is resolved from its own home, on its own signatures. When resolving operators leads back to an identity already being resolved, the verifier accepts that identity's chain on its own signatures, as for a self-hosted identity.

**A home's address.** An address hint is where the home can currently be reached. It is not checked: the operator's identity is what counts, and the operator announces a new address through its own routes, so a home can move servers without any owner rotating. A home is named by its operator's identity; a relay has none of its own (the frame, §7, §9). A null operator means self-hosting: the identity runs its own home. Several null entries count as one operator, the identity itself; an identity naming its own act id as operator in a rotation is the same as a null entry.

#### 4.5 A rotation as it usually runs

**Rule 26. Why an owner rotates is the owner's business.** The protocol does not restrict why an owner rotates.

**Rule 27. A valid rotation.** A rotation is valid only if it names as its predecessor the identity-chain act at its own position minus one; the hash of the revealed chain key equals the hash committed by that predecessor; its signature is valid under the revealed key; and it commits the hash of a next chain key.

**Rule 28. A rotation counts once the homes receipt it.** A rotation counts once home receipts from the homes required by the home rule show they hold it. Until then it does not count: it, and every act bound to its new key, are **unchecked**, naming the home receipts lacking. Home receipts are proof, not permission: a home that holds a valid rotation cannot withhold its home receipt without breaking rule 20. A self-hosted identity's rotation counts on the rotation alone.

**Rule 29. One chain key, one rotation.** *Client conformance.* A client MUST submit the exact same rotation bytes to every home, including when resubmitting after a refusal, and MUST NOT sign a second, different rotation with the same chain key. Two exceptions, each allowed once:

- after a homeless rotation is made not valid by an objection, the owner MAY sign one normal rotation with the same chain key;
- after a normal rotation is refused by the homes that count, or the position is a fork of two rotations revealing the same chain key, wherever they were served (at a self-hosted home, rule 4; where one home's conflicting home receipts leave the other homes short of the rule, rule 44; or where competing rotations each miss the home rule, rule 40), the owner MAY sign one endorsed homeless rotation (an escape) with the same chain key, whose endorsement lists the refused rotation as abandoned, or, at a fork, both rotations.

"Each allowed once" no verifier can check; it is a client and Module rule, and the air-gapped chain key Module enforces it. *Client conformance:* that Module signs the escape for a fork only on presentation of the competing rotation, which it checks offline under the chain key that rotation revealed: its signature verifies, its previous act is the same as that of the rotation the Module signed, and it is not the rotation the Module signed. The online side's word alone does not open it. A refusal by the homes that count stays unprovable from bytes: the Module tells the human what it is asked to sign, and why, before signing.

A rotation that fails the rotation checks was never a rotation: it can count nowhere, so the owner MAY sign again with the same chain key, and that signature is no second rotation under this rule. *Client conformance:* the air-gapped chain key Module accepts as showing that a rotation it signed was invalid only bytes: the identity chain from genesis to the rotation's predecessor, against which the Module runs the rotation checks on the rotation it signed, offline, itself. The online side's word alone opens no exception.

**Rule 30. First held wins, at each home.** A home that holds a valid rotation MUST reject any other rotation revealing the same chain key. The first valid rotation a home holds wins at that home, and its home receipt fixes that order.

**Rule 31. Declarations ride on the chain key.** An entry in the declarations slot is valid only in a genesis or in a rotation that counts. The latest such entry of each kind counts; a null value removes the kind. The layers' parts and cMIPs' specifications define the kinds and what they mean.

**Rule 32. Keep the two keys apart, and back both up.** *Client conformance.* A client keeps the signing key, and a separate key Module the chain key, which has no place in a client. They SHOULD come from separate seeds, on separate devices where possible, and both seeds SHOULD be backed up.

**The rotation checks.**

1. `signer` is present; `binding` and `prev` are absent.
2. The previous act named is the signer's identity-chain act at position (this position minus one).
3. The signature's scheme and key hash to the chain-key commitment of that previous act: `tagged_hash("MOR/safety", scheme || key)` equals it.
4. A next chain-key commitment and a new signing key are present; the position (field 1) is at least 1; a homeless rotation (field 11) declares a new set of homes (field 6).
5. Any new home rule or audit requirement meets the conditions for a genesis, counted against the new set of homes if one is given. A home rule the rotation leaves in place must meet them too, against the new set of homes; if it does not, the rotation is invalid.
6. A closure flag is valid on any rotation; it has effect only for identities whose declared homes name the signer as operator.
7. A kept tip fits when the running summary the rotation records for it is the running summary of its sequence up to and including the tip (Envelopes, §3, "The running summary"); a verifier can tell only where it holds every act of that sequence up to the tip. A tip that does not fit keeps nothing, itself included; where the verifier does not hold the sequence, the tip itself is kept by its name, and what lies below it is unchecked to the verifier (§4.6). This check decides what the rotation keeps, never whether the rotation is valid: a tip that does not fit never makes the rotation invalid, whatever the verifier holds, and is no failure of the rotation checks under rule 29.

**Which rotation counts.** For each position n of an identity chain, starting at 1:

1. Take the home set and home rule in effect: those set by the act that counts at position n minus one. If several homes are declared and no rule, the default of rule 2 applies.
2. Collect the home receipts for position n from those homes that pass the home receipt checks. Leave out home receipts that are not valid, home receipts in a standing conflict, and every home receipt from a home proven dishonest for this identity at an earlier position. For a self-hosted home, the rotation the identity itself serves at position n stands in for a home receipt; two different rotations served at one position are a fork nothing resolves: no rotation counts there, and the owner leaves it by the escape (rule 4).
3. Apply the rule: with one home, or an authoritative home, the rotation that home has a home receipt for counts; with a threshold k, a rotation counts if homes of at least k distinct operators have home receipts for it.
4. If no rotation counts at position n under the rule, a homeless rotation at n may count under the homeless procedure (§4.9).
5. If nothing counts at position n, later positions are not evaluated: the latest act that counts is the one at n minus one.
6. If the rotation that counts at position n carries an end (§4.7), later positions are not evaluated: it is the latest act that counts, and a rotation at a later position is **not valid**, naming §4.7 and the rotation that carries the end.

**A fork of the identity chain.** Two rotations at one position are a **fork** of the chain (the frame, §2). The home rule resolves it: where one counts, the fork is resolved, and the other, though it passes the rotation checks, is **not valid**, naming the rotation that counts; a client shows it so. The acts bound to it are judged by the chain the rotation that counts leaves: they fail everyday check 2, their binding naming no act that counts, and are not valid, save the acts bound to a rotation an escape abandons, which everyday check 2 judges as rule 34 does. Where none counts, the fork stands (rules 40 and 44; rule 4), and is resolved as §4.8 says, or by the escape (§4.10).

**What stops a chain.** Resolving an identity chain gives the act that counts at each position and the reason the chain stops, which a verifier states with its answer, one of seven: **no genesis** (no genesis is held); **the genesis unchecked** (the genesis is signed under a scheme the verifier lacks, and no check it can apply fails); **the genesis invalid** (the genesis fails its checks); **the end of what is held** (nothing that can count is held for the next position); **none counts yet** (acts that can count are held for the next position, and none counts yet: the home receipts lacking); **a fork** (the next position is a fork none resolves); or **evidence that cannot be judged** (whether one counts there cannot be told: evidence the verifier cannot judge, a home receipt, objection, absence statement or cosignature whose signer's chain it cannot resolve, would, taken as valid and taken as absent, change which rotation counts there or whether one does; evidence that does not count yet and would so change it makes the reason "none counts yet" instead: §4.6, "A verifier that cannot tell"). Two verifiers holding the same acts and evidence, and having made the same attempts to reach homes (§4.6), state the same reason.

Where more than one reason fits, the verifier states the first in this order. Before the first position: no genesis, then the genesis unchecked, then the genesis invalid. At a position: the end of what is held; then a fork, where two or more homeless rotations there are final; then evidence that cannot be judged; then a fork, where the fork is under the home rule (rules 40 and 44, and rule 4's two rotations served at a self-hosted identity), or between homeless rotations there that are still provisional; then none counts yet.

#### 4.6 What a rotation keeps

Each rotation judges only the acts signed with the key it replaces, except an escape endorsement naming that rotation, which it never judges. For such an act:

**Rule 33. Kept acts stay valid.** If it lies within the rotation's kept ancestry and is not disowned, it is **valid**, however old.

**Rule 34. Acts left out or disowned are not valid.** If it lies outside the kept ancestry, or within it but disowned, it is **not valid**, every answer about it naming this rule and the rotation. Later acts in the line stay valid: their validity rests on being inside the kept ancestry, not on a disowned act's.

**Evidence counts only while its signer's chain keeps it.** An act of another identity that a rule reads as evidence (a home receipt, an objection, an absence statement, a cosignature) counts only while its signer's chain keeps it valid. One its signer's rotation left out or disowned, or bound to a rotation its signer's escape abandons, is shown and decides nothing, save a home receipt that counted toward the home rule (home receipt check 5).

**Rule 35. Sequences a rotation does not name.** An act signed with the old key in a sequence the rotation does not name is outside the kept ancestry. A disowned hash that is not in the kept ancestry has no effect. *Client conformance.* Clients SHOULD track every sequence the owner has started, on any device, and warn before a rotation that omits one.

**Every verifier gives the same answer; nothing binding rests on one's own attempts.** These rules are part of validity and MUST give the same answer to every conforming verifier holding the same identity chain, the same acts of the signer's sequences up to the kept tips, inclusion proofs and content keys, having made the same attempts to reach homes, and having found the same acts at the signer's homes (rule 17). An answer that rests on the verifier's own failed attempts to reach a home is given **as shown**, naming the attempt (§4.11, "Re-homed without audit"); reading and following the identity MAY rest on it, and nothing else MAY: for every other purpose the answer is **unchecked**, until it no longer rests on the verifier's own attempts.

**A verifier that cannot tell.** A verifier that holds the acts a rule needs answers as the rule says. One that does not (an act below a kept tip whose line it cannot rebuild, a chain it cannot resolve) answers **unchecked**, never valid or not valid or invalid, unless a rule it can apply shows the act invalid. Not valid under rule 34 needs the line of every kept tip of the rotation rebuilt, and the act in the kept ancestry of none of them. Invalid is only for a rule the verifier can apply and sees fail. An act the verifier does not hold is unchecked to it; a rotation built on a rotation it does not hold, and every act bound to it, is unchecked; and where an objection that would make a homeless rotation not valid is itself unchecked, whether that rotation counts cannot be told either, and the position is unchecked.

Rule 36 is not written (the companion, 5.11).

#### 4.7 The end

Rules 37 to 39 are not written (the companion, 5.11).

**The end.** An end is a declaration (rule 31) under this part, `IDENTITY`, of kind 0, carried by a rotation, so made by the chain key: this identity ends on MOR. Its value is `true`, or a `protocol-id` (§3) naming where the holder continues: a protocol other than MOR, and an identifier there. An end whose `protocol-id` names MOR (its protocol `mor`) is **not valid**, naming this section: the identity does not end by it. A genesis carrying an end is invalid.

**One way.** An end counts once the rotation that carries it counts (rules 28 and 31). From then on, nothing the identity signs after it counts: a rotation at a later position of its chain, and every act whose binding names the rotation that carries the end or a later rotation, is **not valid**, every answer naming this section and the rotation that carries the end ("Which rotation counts", 6; everyday check 2). No later rotation revives it. What that rotation keeps is judged as every rotation's is: an act signed with the key it replaces is valid within its kept ancestry (rule 33), and not valid outside it or disowned (rule 34).

An end gives no authority, and moves nothing.

*Included commentary.* An end is not the way to say where else the holder is while the identity lives: that is a link (rule 14). Nor is it a way to pass anything to another person, or out of an agreement: passing anything between people on MOR is an agreement's business, and what the identity owes in agreements stays standing after its end.

#### 4.8 Competing rotations and several homes

**Rule 40. The home rule decides between competing rotations.** A declared home rule decides which rotation counts when homes disagree. Both declared forms ensure that at most one of two competing rotations can ever count. If none meets the rule, the position is a fork until one does; no rotation counts meanwhile.

**Rule 41. With no declared rule, the default.** With several homes and no declared rule, the default of rule 2 applies.

**Rule 42. A rule changed in a fork waits.** A rule changed in a rotation of a standing fork takes effect only once the fork is resolved, and an act bound to such a rotation is **unchecked**, naming the fork, until the fork is resolved, by settlement or by the escape (rule 29's second exception); it is then judged as everyday check 2 says. An invalid rotation never counts.

**Rule 43. An outvoted home.** A home left holding a losing rotation is outvoted. The owner may drop it in a later rotation.

**Rule 44. Two home receipts from one home: a conflict.** Two home receipts that pass home receipt check 1, from the same home, for different acts at the same position of the same identity chain are a **conflict**. While it stands, both are left out ("Which rotation counts", step 2): the other homes' home receipts may still meet the rule, and a rotation they meet it for counts; where they do not, the position is a fork none resolves while the conflict stands. Anyone may publish the pair, and clients SHOULD flag the home to the owner.

**Rule 45. Dishonesty, proven at a position.** A home is **proven dishonest** for an identity at a position only when a conflict there survives the home's own rotations and, where the identity requires audit, both home receipts sit under cosigned log summaries. Its home receipts then count for nothing for that identity at later positions. A conflict survives once a rotation of the home that counts keeps both home receipts, or both sit under cosigned summaries; until then the home is not yet proven. Its two home receipts are left out at that position before proof and after it (rule 44).

**Conflicting home receipts.** Two home receipts that pass home receipt check 1 from the same operator, for the same identity and chain position but different acts, are a conflict, even if they come from different relays of that operator.

1. While a conflict stands, neither home receipt counts, and that home counts for nothing at that position. Where the other homes do not meet the rule without it, the position is a fork none resolves meanwhile.
2. The conflict ends when one of the two home receipts becomes not valid: through the home's own rotation, or, for an identity that requires audit, because only one of them is included under a cosigned log summary.
3. The home is proven dishonest for that identity at that position only as rule 45 says. From then on, its home receipts count for nothing for that identity at positions after that one. Its home receipts at earlier positions keep counting.

#### 4.9 Homeless rotations

**Rule 46. The way out of homes that are gone.** A homeless rotation lets an owner holding the current chain key leave homes that are gone, with no home receipt from them. It counts only under the homeless procedure below.

**Rule 47. A client first tries the old homes.** A client meeting a homeless rotation MUST first try to reach the old homes and ask for an objection or a normal rotation.

**Rule 48. An old home objects.** A home of the old set that sees a homeless rotation for an identity it serves MUST NOT hold it as that identity's rotation. It SHOULD sign an objection naming it, and it remains open to a normal rotation from the owner.

**Rule 49. One objection undoes it.** A single valid objection from a live home of the old set makes a homeless rotation **not valid**, and with it every rotation built on it, not valid too, never invalid.

**Rule 50. Closure, by the operator's rotation.** A rotation MAY declare closure. Closure ends the signer's role as a home operator for good; it does not affect the signer's own sequences or identity.

**Rule 51. A home that closes says so.** A home that closes SHOULD do so by a rotation of its operator declaring closure, so that its identities are provably homeless. An operator who has lost the chain key cannot close gracefully; its identities rely on auditors' absence statements or the verifier's own attempt.

**Rule 52. Auditors for a single home.** *Client conformance.* Clients SHOULD recommend declared auditors to owners with a single home.

**The homeless procedure.** A homeless rotation at position n counts only if all of the following hold:

1. It is a valid rotation with the homeless flag, and it declares a new set of homes.
2. No rotation at position n counts under the old home rule. A rotation that does, whenever its home receipts appear, beats the homeless rotation.
3. No valid objection naming it exists from any home of the old set, except a home proven dishonest for that identity at an earlier position.
4. Enough old homes are gone that the old rule can no longer be met: the single or authoritative home, or homes of more than (number of distinct operators minus threshold) operators under a threshold. A home counts as gone when: a rotation of its operator that counts declares closure; or the identity requires audit, and at least the required number of its declared auditors have signed absence statements naming the rotation and that home; or the identity does not require audit, and the verifier itself has tried and failed to reach the home. The audit requirement and the auditors here are those in effect before the homeless rotation, while the old homes served, never the ones it declares. A self-hosted home is never gone: the owner is the home, and re-homes by serving a rotation from anywhere.
5. Home receipts from the new homes meet the new home rule, judged under the audit requirement this rotation declares or inherits.

§4.10 says when steps 3 and 4 do not apply (escape with both keys); §4.11 says when a homeless rotation becomes final, and when it never does by the next rotation.

**The objection and absence statement checks.**

1. Each is valid as an everyday act of the home's operator or the auditor, and counts only while its signer's chain keeps it valid: one its signer's rotation left out is shown, undoes nothing and proves nothing gone.
2. An objection counts only from a home in the old home set of the identity it names, and not from a home whose operator's counting rotation has declared closure. An absence statement counts only from an auditor that identity declares.

Because nobody can know an act id before the act exists, an objection naming a homeless rotation shows the home was alive after that rotation was made, and an absence statement shows the auditor looked for the home after it was made.

#### 4.10 Escape with both keys

**Rule 53. Both keys always get out.** A homeless rotation endorsed with the owner's current signing key cannot be made not valid by an objection. An owner holding both keys can always leave homes that refuse them.

**Escape with both keys.** A homeless rotation that has a valid escape endorsement counts without steps 3 and 4 of the homeless procedure: objections do not undo it, and the old homes need not be gone. Steps 1, 2 and 5 still apply, so a rotation that counts under the old home rule at the same position still beats it, except a rotation the endorsement lists as abandoned. It is also the way out of a fork of two rotations under one chain key, at a self-hosted home (rule 4), where one home's conflict leaves the others short of the rule (rule 44), or where competing rotations each miss the home rule (rule 40): the endorsement lists both as abandoned, and the Module signs it only on the competing rotation's bytes (rule 29).

**The escape endorsement.** An escape endorsement names a homeless rotation in `objects`. Its payload may list, under key 0, earlier rotations at the same position that the owner abandons; an **abandoned** rotation can never count afterwards, and the acts bound to it are judged as everyday check 2 says. It is signed by the owner's current signing key: the one bound by the identity-chain act just before the homeless rotation, which its `binding` names. A homeless rotation with an endorsement carries both of the owner's keys: the chain key in the rotation, the signing key in the endorsement. An escape endorsement is never judged by the rotation it endorses (rules 33 to 35): it cannot lie in that rotation's kept ancestry, since it names the rotation and so is made after it.

#### 4.11 Finality

**Finality.** A homeless rotation at position n is final once a rotation at position n plus one counts under the home rule the homeless rotation declared, unless it counts only through the verifier's own failed attempt (below). After that, no objection can make it not valid. Until then it is provisional. Finality never reaches past step 2 of the homeless procedure: a rotation that counts under the old home rule at the same position beats the homeless rotation, final or not (rule 54).

**Rule 54. The old homes' rotation always wins.** A rotation that counts under the old home rule always beats a homeless rotation at the same position, even one made final by the next rotation.

**Re-homed without audit.** A homeless rotation that counts only through the verifier's own failed attempt (the last case of step 4) MUST be answered **as shown**, naming the attempt, and nothing binding may rely on it, as §4.6 says ("Every verifier gives the same answer"): for every purpose but reading and following the identity and its everyday acts, the answer is **unchecked**. It is never made final by the next rotation: steps 2 and 3 keep applying, so a valid objection from a home of the old set undoes it whenever it surfaces, and with it every rotation built on it. The latest act that counts is then the one at position n minus one. Such a rotation is not valid, with every rotation built on it; the acts bound to them fail everyday check 2 and are not valid while it stands. Should the objection later lose its validity (its signer's rotation disowning it), the position is judged anew, and the acts bound to it with it. It is final like any other homeless rotation only once it counts through something other than the verifier's attempt: a closure by the old home's operator (step 4, first case), or an escape endorsement (§4.10).

**Rule 55. Re-homed without audit is never final by the next rotation.** A homeless rotation that counts only through the verifier's own failed attempt to reach an old home is never made final by the next rotation: a valid objection makes it not valid, and every rotation built on it, whenever the objection surfaces.

#### 4.12 Audit

**Rule 56. Audit is the owner's choice.** An identity MAY require audited home receipts, declaring its auditors and how many cosignatures a log summary needs. The requirement is declared in a genesis or a rotation, so only the chain key can change it. Auditing is never compulsory. Home receipts for a rotation are judged under the requirement that rotation declares, or inherits if it declares none, so an owner can always drop or replace auditors who have stopped cosigning; at a position that is a fork of two rotations revealing the same chain key, under the requirement in effect before the position (home receipt check 4). An auditor is any identity the owner declares; it need run no relay.

**Log summaries and audits.**

1. A home MUST NOT sign two log summaries of which neither extends the other. Two such summaries carry no verdict on any home receipt: auditors MUST NOT cosign further summaries of that home, and clients SHOULD flag the home to its owners. Home receipts already under a cosigned summary stay protected; the rest are judged as before.
2. An auditor MUST check a consistency proof from the last summary of that home it cosigned before cosigning a new one, and MUST NOT cosign two summaries of the same home of which neither extends the other.
3. A cosignature counts only if its signer is declared as an auditor by the identity whose home receipt is being checked, and only while its signer's chain keeps it valid: one the auditor's rotation left out protects no home receipt.

**Inclusion proofs travel.** Proofs are not acts: a home serves them on request, alongside the summary, and anyone may carry them, since each is checked against a signed summary. *Client conformance.* An owner's client SHOULD keep the inclusion proofs of its own home receipts under cosigned summaries, and hand them to its new homes when it re-homes. How often homes publish summaries, and which homes audit which, is left to the homes and the market. The core defines only the acts, and the yes-or-no checks.

### 5. The tasks handed to cMIPs

Identity's tasks are 1, 2 and 3 of the one numbering (the frame, §6). Each is a field of an act that names a cMIP by fingerprint, as the frame says of every task.

| # | Task | Its one question | Accepts | Produces | Whom it makes you trust |
| --- | --- | --- | --- | --- | --- |
| 1 | Identity proofs and credentials | Does this claim about this identity hold? | an identity and a claim | the cMIP's answer about the claim (valid, invalid, pending or unknown: the cMIP's words about the claim, kept apart from the core's, as the frame keeps the rail's), with the fingerprint of the Module that computed it | the Module named, and whoever stands behind the claim |
| 2 | Naming | Which identity does this name resolve to, and what names does this identity have? | a name, or an identity | an identity, or the identity's names; a name resolves only if the identity signs it (type 4, "Which value counts", 3) | the naming cMIP named in the name act |
| 3 | Outside link proofs | Did the account named on the other protocol sign this claim's act id? | a link claim and its proof, for the protocol the cMIP is for | the cMIP's answer about the proof (valid, invalid or unknown: the cMIP's words, kept apart as above) | the other protocol, and the cMIP's reading of it; one cMIP per protocol, and clients opt in to the protocols they support |

Key storage, backup and recovery are Modules built on this vocabulary; they need no task because they create no act the core must read. Signature-scheme specifications are published through Development; a new signing-key scheme is adopted by clients implementing it, and installed by rotation.

### 6. Open technical parameters

The values these rules depend on and this part does not fix.

- **The specification an act of Identity names** (`IDENTITY`, §3): whether it is this part's fingerprint or the whole document's: the frame's §9, Development's part.
- **A shorter proof that an act lies within a kept ancestry** than rebuilding the line (the running summary's peaks and a path): not in this draft; a verifier that cannot rebuild a kept line answers unchecked, never not valid; such a proof can follow without changing any act.
- **How a home is queried**: the requests and answers for an identity's chain, its home receipts, routes, names, public links, log summaries and proofs: transport's, which is not specified (the frame, §7; Development's part). The core fixes only what a verifier checks of what it is handed: the acts, and the proofs in the encoding §3 gives.
- **Length bounds**: none beyond the formats'; homes and relays set their own.

## Text

*Layer 1. Text's part, first draft: the scribe's session T1, 11 December 2026, written from Text's draft 11 (`spec/MIR-text-draft-11.md`, which stays the record) by three moves and no fourth: what served only what is gone is removed; the reasoning, every example and the scenarios are in `MIR-companion.md`; the rest is said once, in the frame's words. What Text's rules decide is draft 11's. A line marked "to check" rests on this pass's reading, listed in `report.md`. In this part a bare § names one of its own sections; the frame's are written "the frame, §n", Identity's "Identity, §n". Rules keep draft 11's numbers, so that what the other parts cite stays; rule 14 stands beside the act it describes, as in draft 11. The other parts cite them as "Text, rule n".*

### 1. Purpose

Text is the only native media of MOR, because the protocol itself speaks in text: the words of Terms, names, messages. This part defines two things: canonical text (the frame, §2), the one form every piece of text takes inside any act, so that the same words always give the same bytes, and therefore the same hash; and the Text act (the frame, §4), a plain message every client can read: whatever cMIPs two clients use, their users can always exchange text. It hands one task to cMIPs, the text format (task 4, §5).

Text reads Identity for signers, for the encoding and for the conventions of every format (Identity, §3), and Envelopes for the shape of an act (Envelopes, §3). Every client implements Text (the frame, §3). A Text act is judged by this part's rules and by Identity's (the frame, §3); no rule here needs an act of a layer above. Every act of Envelopes, Money, Agreements and Development links to a Text act, directly or indirectly (the frame, §4); a Text act itself finds no text and carries no header line (the frame, §4 and §7). A Text act MAY carry `for` (the frame, §4): Text reads nothing in it, and answers shown, naming the agreement (the frame, §3).

### 2. Definitions

A word in bold is defined where it first appears, here, in the frame or in Identity's part; no word either defines is defined again.

- **Text field**: every CBOR text string anywhere in an act: on its outside, in its inside, in its payload, as a map key, inside an array or a tag, whatever specification defines the field, and whether or not the verifier implements it. Every text field of every act, of every part and of every cMIP, is canonical text (rule 1).
- Canonical text is a text string that meets rules 7 to 12 (§4.1).
- **Text format**: a cMIP in the one socket of a Text act (task 4), which gives a text extra meaning when displayed, such as emphasis or links. The text stays readable as plain text without it.
- **Pinned Unicode version**: the version of the Unicode Standard whose tables every verifier uses for the normalization check: Unicode 17.0.
- **Bidirectional controls**: the characters U+202A to U+202E and U+2066 to U+2069, which change the visual order of text without changing its bytes.

**The answers.** Text answers in the frame's words and no other (the frame, §5). Of what each is said here:

- **Invalid**: an act with a text field that is not canonical (rule 1), whatever else in it the verifier cannot read; a Text act carrying `acks` or `objects` (rule 14). The act itself shows each: no act the verifier does not hold could make it count.
- **Not a Text act**: bytes claiming a type under `TEXT` that fall outside the format of §3: a type this part does not define, or a payload not in its form.
- **Valid**: a Text act in its format, carrying what rule 14 says and no more, whose every text field is canonical (rule 1), and which passes Identity's checks on every act and its everyday checks (Identity, §4.2).
- **Unchecked**: nothing of this part's own: no rule here needs a cMIP or an act the verifier might lack, and a text format the verifier does not implement is lacking for no rule (rule 4). A Text act is unchecked where Identity makes it so: the act its binding names, or its signer's chain, not held, or a scheme the verifier does not implement (Identity, §4.2; the frame, §2). Draft 11 called this "unknown".
- **Shown**: of a Text act that carries `for`, naming the agreement (the frame, §3 and §4).
- **Fork**: none of this part's: a Text act carries no `objects`, so it belongs to no chain this part defines (rule 14). Two Text acts naming one `prev` are a matter of the signer's sequence, which Identity judges (Identity, §2 and §4.6; Envelopes, §4.4); this part says nothing of them.

### 3. The data each act carries

Encoding, formats, hashes, "Written for people" and the envelope are written once, in Identity's part (Identity, §3; the frame, §2); this part uses no tag of its own. Every act of Text names, inside, the specification that defines its type (the frame, §2), written here `TEXT`: how this document, or this part of it, is named once it is a Text act is the frame's §9 (Development's part).

#### Types defined by Text

| Type | Name | Signed by | Adds to |
| --- | --- | --- | --- |
| 0 | Text act | signing key | a sequence |

On a list of acts a Text act is written `Text, Text act` (the frame, §7, C3); it carries no header line (the frame, §7).

#### Text act (type 0)

A Text act is an everyday act of its signer (Identity, §2), public or private as any act is (the frame, §2).

```cddl
text-payload = {
  0 => tstr,        ; the text, canonical
  ? 1 => hash       ; the text format: the cMIP that gives the text extra meaning (task 4)
}
```

The payload is decoded strictly: a closed map, field 0 a text string, field 1, if present, a 32-byte hash, and no other field (Identity, §3, "Formats"). Bytes whose payload is not in this form, or whose type under `TEXT` is not 0, are **not a Text act** (the frame, §2 and §5); every client implements Text, so every client answers so.

**Rule 14. What a Text act carries.** Besides what every act carries (Envelopes, §3), a Text act carries, on its outside, `signer`, `binding`, its content key if it is public, and `to` where it is addressed or answers someone; inside, `spec` (`TEXT`), `type` 0, the fields of the signer's line (`prev`, its position and its running summary: the frame, §2), the payload above, and optionally `refs` (the acts or web resources it responds to or mentions) and `hint`; and `for`, as any act of the four layers MAY carry it (the frame, §4). A Text act carrying `objects` is **invalid**: a Text act belongs to no chain but its signer's sequence.

### 4. The validity rules

#### 4.1 Canonical text

**Rule 1. Every text field is canonical.** Every text field of every act MUST be canonical text. An act with a text field that is not canonical is **invalid**. For a private act, only those who hold its key can check this, and they MUST before relying on it (a private act counts only once opened: the frame, §2). This holds whatever else in the act the verifier cannot read: an act of a specification the verifier does not implement, carrying a text field that is not canonical, is invalid, not unchecked (the frame, §5: the act itself shows it).

**The six rules.** A canonical text is a sequence of Unicode characters, encoded as a CBOR text string, that meets all of rules 7 to 12.

**Rule 7. UTF-8.** It is valid UTF-8. The character U+FEFF (byte order mark, zero-width no-break space) never appears, anywhere in the text.

**Rule 8. One line break.** Lines are separated by LF (U+000A) only. CR (U+000D), and the line and paragraph separators U+2028 and U+2029, never appear.

**Rule 9. No control characters.** No control characters other than LF: nothing from U+0000 to U+001F except U+000A, nothing from U+007F to U+009F. This excludes TAB.

**Rule 10. No trailing spaces or line break.** No line ends with a space character, the text does not end with one, and the text does not end with LF. The **space characters** are: U+0020, U+00A0, U+1680, U+2000 to U+200A, U+202F, U+205F, U+3000. The list is fixed, so it cannot change with Unicode.

**Rule 11. No noncharacters.** None of the 66 code points Unicode reserves for internal use, its **noncharacters**: U+FDD0 to U+FDEF, and the last two code points of every plane (U+FFFE, U+FFFF, U+1FFFE, U+1FFFF, and so on up to U+10FFFE, U+10FFFF).

**Rule 12. NFC.** The text is in Normalization Form C, checked with the tables of the pinned Unicode version. A character not yet assigned in that version is left as it is.

The empty string is canonical text. Bidirectional controls are canonical text: the protection against their misuse is in display (rule 6), not in validity.

**Rule 13. Exactly, with the pinned tables.** A verifier MUST check rules 7 to 11 exactly, and rule 12 with the tables of the pinned Unicode version, never with whatever version its system happens to have. Where a text breaks more than one of rules 7 to 12, a verifier that names the rule broken names the lowest-numbered of them; the answer, invalid, is the same whichever is named.

The words' header is lines of a text's own canonical text (the frame, §7); the least form's "no tab, no space at the end of a line" is rules 9 and 10.

#### 4.2 The Text act

**Rule 3. Plain text, always.** A client MUST be able to display any valid Text act as plain text, whatever its text format.

**Rule 4. A text format the client lacks still shows its text.** A client that does not implement the text format a Text act names MUST still display its text as plain text. A text format the verifier does not implement is lacking for no rule of this part, so it makes nothing unchecked (the frame, §5, rule 4): the text itself is always understood.

#### 4.3 What a client does

**Rule 2. The client normalizes for the user.** A client composing text SHOULD normalize it for the user: convert line breaks to LF, apply NFC, remove trailing spaces and a final line break, remove U+FEFF, replace each TAB with spaces, and remove other control characters and noncharacters, telling the user when it removed something visible, so users never see a rejection for invisible reasons.

**Rule 5. Warnings, not rules.** A client SHOULD warn about lookalike characters (letters from different scripts that look the same) and about invisible characters that can make text display differently from its bytes: the zero-width space (U+200B), the bidirectional marks (U+061C, U+200E, U+200F) and the format characters: every character of the pinned Unicode version whose general category is Cf (format) or whose property is Bidi_Control or Default_Ignorable_Code_Point. These are client warnings, not validity rules: text in every script, mixed as people need, stays valid. The zero-width joiner (U+200D) and non-joiner (U+200C) are needed by emoji sequences and several scripts, and are never warned about for their presence alone.

**Rule 6. What you sign is what you saw.** *Client conformance.* Before any act is signed, a client MUST be able to show all of its text as plain text, character for character, and SHOULD show it that way by default for Terms and the acts made within an agreement (Agreements; to check). Before signing Terms (Agreements), a client MUST show every bidirectional control visibly, as an escape, in that plain-text view, so that no clause can display in an order different from its bytes. What you sign is what you saw. No verifier can check it (the frame, §3).

### 5. The task handed to cMIPs

Text's task is 4 of the one numbering (the frame, §6): the field of a Text act that names a cMIP by fingerprint, its payload's field 1.

| # | Task | Its one question | Accepts | Produces | Whom it makes you trust |
| --- | --- | --- | --- | --- | --- |
| 4 | Text format | How is this text displayed? | a canonical text | a rendering for display, within the bound below | the text format named, for how the text looks and for nothing it says: the plain text is always available (rules 3 and 4) |

**What a text format may and may not hide.** A text format must accept every canonical text. It may change how text looks, but it may hide only its own markup: the characters its specification declares as markup, in the positions it declares them, and nothing else; and whatever its declaration says, it never hides a letter, a digit or a combining mark (general categories L, N and M), a currency sign (Sc), a mathematical sign (Sm) next to a digit, the percent, per-mille and per-ten-thousand signs (U+0025, U+066A, U+FE6A, U+FF05, U+2030, U+0609, U+2031), a character between two digits, a plus or minus sign (U+002B, U+002D, U+2212, and the dash-like minus signs U+2010, U+2011, U+2012, U+2013, U+2796, U+FE63, U+FF0D) directly before a digit or a currency sign or directly after a digit, any run of hidden characters between two digits (a line break that ends a block excepted, since a new block is shown, not hidden), emphasis or code markup between two digits, a full stop or comma directly before a digit, a bracket directly around an amount, a space or apostrophe between two letters, or a question or exclamation mark: these are the **floor**, what no declaration can make hideable. A text format's declaration says which of its hidden characters end a block; where the floor forbids hiding a markup character, the text format shows it as text rather than refusing the document; it must never add text that is not in the bytes. It shows the characters it does not hide in the order of the bytes, and it never makes one of them invisible or unreadable by styling: no colour, size or position hides one. Plain display is always the fallback, and before signing, the plain text is always available (rule 6). *Client conformance:* a client implementing a text format checks its rendering against this bound; no verifier can.

### 6. Open technical parameters

The values these rules depend on and this part does not fix.

- **The specification an act of Text names** (`TEXT`, §3): whether it is this part's fingerprint or the whole document's: the frame's §9, Development's part.
- **Length bounds**: none beyond the format's; relays set their own.

## Envelopes

*Layer 2. Envelopes' part, first draft: the scribe's session E1, 11 December 2026, written from Envelopes' draft 12 (`spec/MIR-envelopes-draft-12.md`, which stays the record) by three moves and one addition: what served only what is gone is removed; the reasoning, every example and the scenarios are in `MIR-companion.md`, and the commentary aimed at ensuring the core is used properly stays here, marked *included commentary* (the frame, §1); the rest is said once, in the frame's words; and the field by which an act of this part finds its text is given its form (the frame, §4). What Envelopes' rules decide is draft 12's. A line marked "to check" rests on this pass's reading, listed in `report.md`. In this part a bare § names one of its own sections; the frame's are written "the frame, §n", Identity's "Identity, §n" or "Identity, rule n", Text's "Text, rule n". Rules keep draft 12's numbers, so that what the other parts cite stays; a number whose rule is not written is named where it falls. The other parts cite them as "Envelopes, rule n".*

### 1. Purpose

Envelopes is the shape every act is written in (the frame, §2): the outside a relay reads and the locked inside; how an inside is locked, and how its key is made public or delivered privately; the signer's line and the chains of objects; references; media and the bake; what a relay does by rule; what a client does with an act whose specification it does not implement; and the field by which an act of this part finds its text (the frame, §4). It hands two tasks to cMIPs: media interpretation (task 5) and anchoring (task 11), §5.

Envelopes reads Identity for signers, keys and bindings, for the encoding and the conventions of every format (Identity, §3), for sequences and kept tips (Identity, §2 and §4.6) and for the routes by which an identity is reached (Identity, §4.3); and Text for canonical text in every text field (Text, rule 1). Every client implements Envelopes (the frame, §3). An act of Envelopes is judged by this part's rules, by Text's and by Identity's (the frame, §3); no rule here needs an act of a layer above. Every act of Envelopes finds its text as §3 says. An act of Envelopes MAY carry `for` (the frame, §4): Envelopes reads nothing in it, and answers shown, naming the agreement (the frame, §3).

### 2. Definitions

A word in bold is defined where it first appears, here, in the frame or in the parts before; no word they define is defined again.

**The act's two parts.** Every act has an outside, a locked inside and a signature (the frame, §2).

- **Locked bytes**: the inside, encoded and locked with a content key. The outside commits to them by their hash, the **locked hash**, and to the unlocked inside by the **inside commitment**, a tagged hash of the encoded inside (§3).
- **Content key**: the key that locks one inside or one media object; a new one for every object (rule 9).
- **Salt**: 16 bytes of the inside, unpredictable to anyone without the signer's secrets, so that the inside commitment cannot be guessed from a short inside.
- **Hint**: a text field of the inside, never load-bearing (the frame, §2).
- **Chain**: the acts on one object, each naming in `objects` the chain and the act it follows in it, that act being its **predecessor** in the chain. A chain is named by its root act. Each part that defines an object defines its chain's rules; this part defines what all chains share (§4.5).

**Locking and delivery.**

- **Encryption key**: a public key an identity publishes, in an act of this part (type 4), so that others can deliver content keys to it. It is changed with the signing key, and its acts form their own chain (§4.3).
- **Bare key**: a key of the same scheme that no identity publishes, a device's or an application's, supplied by the one who will open with it.
- **Key delivery**: an act of this part (type 1) that says which key opens which act or media object. Sent privately, it travels in a sealed container to its recipient; made public, addressed to no one, it makes what it names public.
- **Sealed container**: a wrapper, not an act, that carries a private act and its content key to its recipients, locked to their encryption keys or to a bare key, and shows a relay its recipients and never its sender. A **capsule** is the part of it by which one recipient opens it.
- **Going public**: making a private act or media public by a public key delivery that names it.

**Media.**

- **Work**: what a media object holds, taken whole as plaintext, wherever it travels and however it is locked or cut. Its **work hash** is `tagged_hash("MOR/work", plaintext)`, over its complete plaintext; for a text work, over its canonical text.
- **Media object**: bytes stored locked under a content key of their own, and described by a bake.
- **Bake**: the act of this part (type 0) that locks and stores a media object and says one thing: that its signer lodged these bytes. Its signer is its uploader (the frame, §7). Anyone may bake the same bytes; each bake is its uploader's. A **bare bake** is a bake paid itself, named by the payment and not through an agreement (rule 23).
- **Media type**: the Module a bake names as the one that interprets its bytes (task 5).

**Relays.** A relay, an uploader and the three verbs are the frame's (§7); a home and the routes, an inbox among them, are Identity's (§2); a keeper is a relay in a role Agreements' part gives (the frame, §5 and §7). A relay is named by its operator's identity, and has no identifier of its own (rule 26; Identity, §4.4).

**The answers.** Envelopes answers in the frame's words and no other (the frame, §5). Of what each is said here:

- **Invalid**: an act that fails a check its own bytes fix: its locked bytes do not hash to the locked hash, or its opened inside does not match the inside commitment (rule 3); a text field that is not canonical (rule 5; Text, rule 1); a public act whose content key does not open its inside (rule 7); an act of Identity, or an encryption key, that is private, save a private link (rule 8); an everyday act with no `prev`, or with two entries in it (rule 13); an encryption key of version 0, of version 1 carrying field 1 or of a later version without it, or an X-Wing key of another length than its scheme's (§3). Where a rule the verifier can apply shows an act invalid, that is the answer, whatever else in the act the verifier cannot read (the frame, §5): an act of a specification the verifier does not implement, carrying a text field that is not canonical, is invalid, not unchecked (Text, rule 1). Draft 12 said this as "invalid beats unknown".
- **Not an Envelopes act**: bytes that do not decode as deterministic CBOR in the shape of §3 (an unlisted key, outside or inside, among them) or that nest deeper than the encoding allows (rules 1 and 2; Identity, §3); and bytes claiming a type of this part that fall outside its formats: a type this part does not define (2, 3 and 5 among them), a payload not in the form §3 gives, a bake carrying field 7 or 8. Draft 12 called these "invalid". The same test, under its own specification, answers an act of every other layer and of every cMIP whose type that specification does not define, or whose payload is not in the format it gives: it is not an act of that layer, said with the layer's name (the frame, §2 and §5); of a cMIP's type, with the cMIP named (to check).
- **Unchecked**: the verifier lacks what a rule needs: the specification an act names, which it does not implement (rule 30); a scheme it does not implement (rule 4; Identity, rule 9); a private act's key, for every answer that depends on the inside (rule 10); the act or media a key delivery names, so that whether its key opens it cannot be told; the line a position or a running summary is judged against (rule 13). Draft 12 called the first two "unknown". An act naming as its specification an act that is no specification (Development) is unchecked to every verifier, naming that act: no client has adopted it, and none can.
- **Valid**: an act in this part's shape and formats that passes the rules this part applies to it, Text's and Identity's (the frame, §3).
- **Not valid**: an act of this part whose route reaches no text (§3, "The route to a text"; the frame, §4).
- **Fork**: two acts naming the same predecessor in the same chain (rule 15); and, of the encryption key's chain, two acts naming one predecessor, resolved as Identity resolves a fork of the routes chain (§4.3).
- **Shown**: of an act of this part that carries `for`, naming the agreement (the frame, §3 and §4).
- **As shown**: every answer about which act of a chain is latest, or whether anything came after, is given as shown (the frame, §5, rule 1).

What a client shows of a bake whose size does not match its media (rule 22), or of a key delivery whose key does not open what it names (rule 11), is the client's showing, and no answer of a verifier: the act's answer is unchanged by it.

### 3. The data each act carries

Encoding, formats, hashes and "Written for people" are written once, in Identity's part (Identity, §3; the frame, §2). The tags of this part are `MOR/inside`, `MOR/work`, `MOR/mmr-leaf`, `MOR/mmr-node` and `MOR/sealed/wrap`; every hash below is SHA-256 (Identity, §3). Every act of this part names, inside, the specification that defines its type (the frame, §2), written here `ENVELOPES`: how this document, or this part of it, is named once it is a Text act is the frame's §9 (Development's part).

#### The act

```cddl
act = [ outside, locked: bstr, signature ]

outside = {
  ? 0 => hash,          ; signer: identity hash (absent only in a genesis)
  ? 1 => hash,          ; binding: the identity-chain act that bound the signing key (Identity, §2)
  2 => hash,            ; inside commitment: tagged_hash("MOR/inside", inside)
  3 => hash,            ; locked hash: SHA-256 of the locked bytes
  4 => bstr .size 24,   ; nonce for the lock
  ? 5 => bstr .size 32, ; content key: present on a public act, absent on a private one
  ? 6 => [+ hash]       ; to: recipients' identity hashes (key deliveries, and acts addressed to someone)
}

inside = {
  0 => hash,            ; spec: the specification defining the type
  1 => uint,            ; type, numbered within that specification
  ? 2 => [* hash],      ; prev: the previous act in the signer's sequence, at most one; required on every
                        ; everyday act, empty on the first of a sequence (rule 13)
  ? 3 => [+ object],    ; objects: the chains this act belongs to, and the act it follows in each (rule 14)
  4 => { * any => any },; payload, defined by the type
  ? 5 => uint,          ; position in the signer's sequence (rule 13)
  ? 6 => hash,          ; running summary of the signer's sequence before this act (rule 13)
  ? 8 => [+ ref],       ; refs: acts or web resources this act refers to (rule 20)
  ? 9 => tstr,          ; hint: never load-bearing (rule 6)
  10 => bstr .size 16,  ; salt
  ? 11 => hash          ; for: the root of the agreement the act is made for (the frame, §4); never on an act of
                        ; Identity (Identity, §1); its key is the scribe's number, to check (§6)
}

object = [ chain: hash, predecessor: hash ]   ; the chain's root act, and the act in that chain this one follows

ref = hash                           ; another act, by its id
    / [ act: hash, signer: hash ]    ; another act, and the identity that signed it (rule 20)
    / [ address: tstr, ? hash ]      ; a web resource, and optionally the hash of what was there

signature = [ scheme: 1 / 2 / 3 / hash, key: bstr, sig: bstr ]   ; scheme as Identity defines it (Identity, §3)
```

Inside key 7 is not written, and never reused (the companion, 7.2). The two array forms of `ref` are told apart by their first item: a byte string names an act, a text string a web address.

**How it fits together.**

1. The inside is encoded in deterministic CBOR, then locked with the content key using XChaCha20-Poly1305 and the nonce, with no associated data. The result is `locked`: the ciphertext followed by the 16-byte authentication tag.
2. The outside commits to both: the hash of the locked bytes, so that a relay can check what it stores, and the hash of the unlocked inside, so that a reader can check that what it opened is exactly what was signed.
3. The act id is `tagged_hash("MOR/act", outside)` (Identity, §3). The signature signs the act id and is not part of it (the frame, §2): a verifier that holds two copies of one act id, differing in their signature, keeps the one whose signature is valid (a relay's part is rule 27).

Each `objects` entry names its chain, so two entries with the same chain are a merge of two branches of it, and two entries with different chains are one act touching two objects.

#### Types defined by Envelopes

| Type | Name | Public or private |
| --- | --- | --- |
| 0 | Bake | public; its media may be locked |
| 1 | Key delivery | private, addressed to its recipient, in a sealed container; or public, addressed to no one, to make something public |
| 4 | Encryption key | public (rule 8) |

Types 2, 3 and 5 are not defined, and no such number is reused: 2 was retired by draft 12 (a relay's statement of what it holds is no act of the core: Development's part, rule 28); 3 was retired by draft 12 (a bake is never withdrawn, rule 24); 5 is not written in this part (the companion, 7.2).

On a list of acts an act of Envelopes is written `Envelopes, ` and its type's name as this table gives it (the frame, §7, C3).

#### Bake (type 0)

```cddl
media = {
  0 => hash,            ; spec of the media type (a Module), which interprets the bytes (task 5)
  1 => hash,            ; work hash
  2 => hash,            ; locked bytes hash: SHA-256 of the media as stored
  3 => uint,            ; size of the media once unlocked, in bytes (rule 22)
  4 => bstr .size 24,   ; nonce of the media lock
  ? 5 => bstr .size 32, ; the media's content key, for public media
  ? 6 => [+ tstr],      ; where the locked bytes can be fetched: hints, never checked (rule 6)
  9 => hash             ; text: the act id of the bake's Text act (the frame, §4); the scribe's number, to check (§6)
}                       ; fields 7 and 8 are not written, and never reused: a bake carrying either is outside its format
```

A bake is an everyday act of its signer (Identity, §2), and a public act. Its media bytes are stored locked, with a content key of their own, as an inside is: XChaCha20-Poly1305 with the nonce in the payload and no associated data. The size (field 3) is that of the media once unlocked; a relay measures the locked bytes it stores for itself. For public media, the key sits in field 5. For media that is not public, the bake is public and the media key is absent, delivered to each recipient by a key delivery (type 1, with its field 2). A bake carries no price and names nobody it is made for: an upload only stores.

#### Encryption key (type 4) and key delivery (type 1)

**The scheme.** An encryption key, and a bare key, is `[scheme, key]`, in the form Identity defines for keys and in the same number space (Identity, §3): founding number 4 is X-Wing, the hybrid of ML-KEM-768 (FIPS 203) and X25519, as specified in draft-connolly-cfrg-xwing-kem-11 ("X-Wing Construction"): a 1216-byte public key, a 1120-byte ciphertext, a 32-byte shared secret. Numbers 1 to 3 are signature schemes and are never encryption keys. A scheme may also be named by the fingerprint of a key-exchange specification (Development); a verifier that does not implement it cannot seal to that key. The version MOR names is that draft's revision 11, fixed by the SHA-256 of its text as released, `XWING`, written here at the freeze (§6). No other scheme for sealing is specified now.

```cddl
enc-key = [ scheme: 4 / hash, key: bstr ]   ; 4: X-Wing, a 1216-byte public key

encryption-key-payload = {     ; type 4
  0 => uint,                   ; version: 1 for the first, then the previous version plus one
  ? 1 => hash,                 ; the encryption-key act it replaces (absent only for version 1)
  2 => enc-key
}
; versions as the routes act's (Identity, "Routes (type 3)"): version 0 is no version, and an act carrying it is invalid,
; as is version 1 carrying field 1, or a later version without it; an X-Wing key (scheme 4) of another length than
; 1216 bytes makes the act invalid

key-delivery-payload = {       ; type 1
  0 => hash,                   ; the act whose content key this is; with 2, the bake whose media key it is
  1 => bstr .size 32,          ; the key
  ? 2 => true                  ; the key of the media the bake describes
}
```

An encryption key is an everyday act of the identity it is for, and a public act (rule 8). Its "version" is a counter of new acts: nothing is updated (the frame, §1). A key delivery is an everyday act of whoever holds the key it delivers (rule 11).

#### Sealed container

```cddl
sealed = [ to: [* hash], locked-act: bstr ]   ; no key of its own, no signature

; locked-act is locked-act-content, encoded, and is not itself locked: only its `locked` is ciphertext
locked-act-content = [ capsules: [+ capsule], nonce: bstr .size 24, locked: bstr ]
capsule = [ ct: bstr .size 1120, wrapped: bstr .size 48 ]
; locked opens to, encoded:
contents = [ act: bstr, ? key: bstr .size 32 ]   ; the inner act, encoded whole, and its content key if it is private
```

1. **Recipients.** `to` lists the recipients' identity hashes, and `capsules` holds one capsule per entry, in the same order. A container for a bare key has an empty `to` and exactly one capsule; a bare key is never combined with other recipients.
2. **Locking.** A fresh 32-byte container key locks `contents` with XChaCha20-Poly1305 under the nonce, with no associated data. For each recipient, X-Wing encapsulates to its key (the identity's encryption key that counts, or the bare key) with fresh randomness: `ct` is the X-Wing ciphertext, and `wrapped` is the container key locked with XChaCha20-Poly1305 under the key `tagged_hash("MOR/sealed/wrap", shared secret)` and a nonce of 24 zero bytes.
3. **No signature.** The container carries no key of its own and no signature: nothing on its outside is signed, and nothing in the core relies on it (rule 12). The core's one tag for the container is `MOR/sealed/wrap`; nothing is hashed under `MOR/sealed`, and a relay's own name for a container, a hash of its bytes, is the relay's business, above the core.
4. **Opening.** A recipient decapsulates its own capsule, unwraps the container key, opens `contents`, and opens the inner act with the key given (or its own, for a public act), checked against its outside as any act is (rules 1 to 7). A key given for a public act fails this step.
5. **Addressing (rule 11).** An inner act sent to an identity names that identity in its own `to`; one sent to a bare key names no one.

#### The running summary

**The summary of n acts.** `S(n)`, the summary of a sequence's first `n` acts, is the root of a Merkle mountain range over their act ids, in order:

- a leaf is `tagged_hash("MOR/mmr-leaf", act id)` (`tagged_hash` as Identity, §3, defines it), and a node `node(left, right) = tagged_hash("MOR/mmr-node", left || right)`;
- the range is a list of perfect binary trees, its peaks, highest on the left, one per binary digit 1 of `n`: adding an act adds its leaf as a peak of height 0, then, while the peak to its left has the same height, the two become one, `node(left peak, new peak)`;
- the peaks are bagged right to left into one root: start from the rightmost peak, and hash each peak to its left as `node(peak, bagged so far)`, so left stays left; a single peak is its own root, with no further hashing;
- `S(0)`, the empty summary, is 32 zero bytes.

**Which summary an act carries.** The act at position `p` of a sequence carries `S(p − 1)`: the summary over every act before it, up to and including the previous one; the first act, at position 1, carries `S(0)`. A rotation records, in its kept tip for the act at position `p`, `S(p)`, the summary including that act: the one the act after it would carry (Identity, §3, "Rotation (type 1)"). Its test vectors, `S(0)` to `S(11)` and a three-act sequence among them, are given with this part's conformance vectors (§6), computed exactly as written here.

#### The header lines

Every act of Envelopes but an encryption key carries header lines (the frame, §7); the encryption key, of Identity's kind (rule 8), finds no text and carries none (to check). Envelopes' own lines, after the common lines:

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| V1 | `media` | Bake (type 0), field 0, the media type | pointer: the media type | always on a bake | `mspec` |
| V2 | `work` | Bake (type 0), field 1, the work hash | pointer: the work | always on a bake | `mwork` |
| V3 | `size once unlocked` | Bake (type 0), field 3 | statement | always on a bake | a number of bytes |
| V4 | `locked or public` | Bake (type 0), field 5, the media's content key: its presence | statement | always on a bake | `locked` where field 5 is absent, `public` where it is present |
| V5 | `opens` | Key delivery (type 1), field 0, with field 2 | pointer: the act whose key it carries, or the bake whose media key it carries | always on a key delivery | `mact`; where field 2 is present, `the media of` and the bake's `mact` |

**The route to a text** (the frame, §4, C4). A bake finds its text directly, by field 9. A key delivery finds its text through the act it names in field 0: the bake, or the act whose key it carries, and that act's own route. An act of Envelopes whose route reaches no text is not valid; where the route runs through an act the verifier does not hold, or holds and cannot open (rule 10), unchecked (the frame, §4).

**Line C5.** An act of Envelopes stands on no act by a field of its own: an entry of `objects` is written as the part that defines the chain says (the frame, §7); a key delivery's field 0 is its route to a text (C4), and `refs` are never entries of C5.

**No line**, beyond the frame's list: the nonce, the salt, the locked hash and the inside commitment, the content key, a bake's locked-bytes hash and its fetch hints, a key delivery's key, an encryption key's fields.

### 4. The validity rules

#### 4.1 Every act

Every act names, inside, the specification that defines its type, by fingerprint, and a type number within it (the frame, §2). Every tag used by MOR begins with `MOR/` (the frame, §2).

A verifier checks the rules below in the order the bytes allow: the outside, then the locked bytes against the locked hash, then the inside once unlocked, against the inside commitment, then the inside's shape and its text. Bytes that fail rule 1 or 2 are not an Envelopes act; an act that fails rule 3, 5 or 7 is invalid, whichever the verifier finds first; a scheme it does not implement (rule 4) makes the act unchecked only where no rule it can apply fails (§2, "Invalid").

**Rule 1. One shape, in deterministic CBOR.** An act MUST decode as deterministic CBOR in the shape §3 gives ("The act"), the encoding and its conventions being Identity's (Identity, §3). Bytes with a key the shape does not list, outside or inside, are **not an Envelopes act** (the frame, §2).

**Rule 2. No deeper than 128 levels.** In an encoded act, and in an encoded inside, no data item is nested more than 128 levels below the outermost item, the outermost item being at level 0 (Identity, §3, the encoding's item 6). Bytes that nest deeper are **not an Envelopes act**, for every verifier.

**Rule 3. The lock and the commitments match.** The locked bytes MUST hash to the locked hash. Whoever unlocks the inside MUST check it against the inside commitment; an inside that does not match makes the act **invalid**.

**Rule 4. The signature scheme.** An act's signature and scheme are checked as Identity says (the frame, §2; Identity, §3 and rule 9): a scheme the verifier does not implement makes the act **unchecked**, never valid.

**Rule 5. Canonical text.** Every text field MUST be canonical text (Text, rule 1): every CBOR text string in the inside, map keys included, at any depth, whatever specification the act names. An act with one that is not is **invalid**.

**Rule 6. Hints never decide.** A hint MUST NOT be used for any validity decision (the frame, §2): the inside's hint, and a bake's fetch hints (field 6), among them.

#### 4.2 Public and private

**Rule 7. A public act carries the key that opens it.** A public act's content key sits on its outside (key 5), and MUST open its inside; one whose key does not is **invalid**. The locked bytes and their key travel together: anyone can open a public act.

**Rule 8. Identity acts are public.** Every act of Identity, and every encryption key (type 4), MUST be a public act, save a private link (Identity, rule 17): one that is private is **invalid**. They go through the same lock as every act, with their key attached, so that every act has one shape.

**Rule 9. A new key for every object.** *Client conformance.* A content key MUST NOT be reused for two objects. No verifier checks it, and no answer reads it.

#### 4.3 Private delivery

A private act carries no key on its outside. Its key reaches each recipient in a sealed container: with the act itself, or in a key delivery for an act the recipient fetches elsewhere. A relay carries a sealed container as opaque bytes, and sees only its recipients, none for a delivery to a bare key, and its size.

**The encryption key.** An identity that is to receive private content publishes an encryption key (type 4); its acts form their own chain, each naming the one before and carrying its version plus one, as the routes acts do (Identity, "Which value counts", 2), and the one that counts is read as Identity reads the routes act that counts. Two valid encryption-key acts naming one predecessor, or two of version 1, are a **fork** of that chain from that point, and are resolved as a fork of the routes chain is (Identity, "Which value counts", 2). A fork behind an act the owner's later rotation kept is settled by that rotation.

**The key delivery.** A key delivery (type 1) names the act whose content key it carries, or the bake whose media key it carries, and the key itself. Sent privately, it is a private act addressed (`to`) to its recipient, and travels in a sealed container locked to that recipient's encryption key that counts; sent to a bare key, it carries no `to`, and its container is locked to that bare key. Made public, addressed to no one, it makes the act or media it names public. Anyone holding a key may deliver it.

**The sealed container.** A private act reaches its recipients inside a sealed container, with its content key (§3). Nothing on the container's outside is signed, and nothing in the core relies on it: who wrote, to whom (the inner act's own `to`) and what are proven inside, by the inner act, signed by its sender. The container's outside gives its recipients, which are its address, and the core gives it no name; what anyone handling it can do to its outside, leave a recipient out with that recipient's capsule, is no more than withholding the container from that recipient.

**Rule 10. A private act counts only once opened.** Rules about an act's inside can be checked only by those who hold its key. A verifier MUST NOT treat a private act as valid for anything that depends on its inside unless it has opened and checked it; until then every such answer is **unchecked** (the frame, §2).

**Rule 11. A private act reaches its recipients with its key.** A private act MUST reach its recipients in a sealed container that carries its content key, or have its content key delivered by a key delivery that does. A key delivery MUST name the act or bake whose key it carries; a private one MUST be addressed to the recipient whose encryption key its container is locked to, or, for a bare key, carry no `to`. A key delivery is valid as an act by its shape; its key is used only if it opens what it names (rule 7's test), and one that does not is ignored, and shown so by the client.

*Included commentary.* A recipient may show what it was given to anyone: a private inner act stays locked unless its key is shown too, and a key once delivered can be delivered on, or made public, by whoever holds it; nothing in the bytes can stop it.

**Rule 12. A container that fails delivers nothing.** A sealed container MUST follow the format of §3. A container whose capsule or contents fail the checks of "Opening" (§3, step 4), or whose inner act fails "Addressing" (step 5), delivers nothing: a client MUST NOT treat its inner act as delivered, and the inner act is not held by it.

**Going public later.** The signer, or anyone holding the key, publishes a public key delivery addressed to no one, with the key on its outside: one act turns a private act, or locked media, public, with no copy and no new fingerprint.

#### 4.4 Sequences

Every everyday act (Identity, §2) carries, inside, its position in the signer's sequence and the running summary of that sequence before it (§3, "The running summary").

- **Single lines.** Within a sequence, every act names at most one predecessor in `prev`. Parallel devices keep separate sequences (Identity, §2).
- **Position.** The first act of a sequence (empty `prev`) has position 1; every later act has its predecessor's position plus one.

**Rule 13. Position and summary.** An everyday act MUST carry a position and a running summary consistent with the line before it (the empty summary for the first act of a sequence), and `prev` (empty for the first act of a sequence), with at most one entry. An everyday act that carries no `prev` is **invalid**; one whose `prev` carries more than one entry is **invalid** too, act by act, as a missing `prev` is: the field's two bad shapes get one answer, which needs nothing but the act.

Position and summary are not checked act by act, and nor is their absence: an everyday act missing either is judged as one whose position or summary does not fit. They are checked when a line is rebuilt (Identity, §4.6, kept ancestry): an act whose position or summary does not fit the line leading to a kept tip cannot be proven kept, and is **unchecked** to a verifier that cannot rebuild the line (Identity, §4.6). Proving that a private act lies on a line needs that act's key, which its recipients and its signer hold.

#### 4.5 Chains

**Rule 14. Chains.** An act that belongs to an object's chain names, in `objects`, that chain and the act it follows in it: one entry normally, several where branches of one chain merge (the same chain in each entry), or where one act belongs to several chains (different chains). A chain may branch and merge.

**Rule 15. Forks.** Two valid acts naming the same predecessor in the same chain are a **fork**, provable from their signatures and insides (the frame, §2). Whether a fork is normal or a conflict, and what resolves it, is defined by the part that defines the object.

**Rule 16. Order.** A chain's order records when acts were added to it, never when the things they refer to were created. Hints are never load-bearing (rule 6). Every "before" in the core is judged inside one named chain, by reference to a specific act (the frame, §2).

#### 4.6 References

Rules 17, 18 and 19 are not written (the companion, 7.2).

**Rule 20. References.** An act names other acts, or web resources, in `refs` (the frame, §7), meaning only "look at this": a reference is no entry of any chain, and no part reads what it means beyond that. A web reference MAY carry the hash of what was there when it was referenced, so that a reader can check it has not changed. A repost is a reference to a bake or a post, never a bake of its own: it pays nobody by itself.

**A reference may name the act's signer.** A reference to an act MAY carry, beside the act id, the identity hash of the act's signer (§3, `ref`). A reader uses it only to know where to look: the signer's identity, its homes, its routes, then the act. It is never a validity rule: a reference that names no signer never makes an act invalid, and an act whose reference names a wrong signer stays valid; a wrong signer shows when the reference is followed, since the act fetched shows its own signer. The signer of a genesis is the identity it makes, whose hash is the genesis's own id.

*Client conformance.* When the act referenced is public, the client that writes the reference MUST hold that act and MUST name its signer. When the act referenced is private, naming its signer is the writer's choice. A web reference names no signer.

#### 4.7 How acts reach people

An act counts for a verifier only once the verifier holds it (the frame, §2). Nothing forces propagation; delivery is the signer's interest (Identity, rule 12). Any two identities can find each other without already sharing a relay, through identity, home and routes (Identity, rule 12). Clients SHOULD deliver an act that concerns a counterparty to that counterparty's inbox route where one is declared (Identity, §2 and §3, "Routes (type 3)").

Whether a relay accepts deliveries, from whom, at what price and for how long, and whether it passes acts on to other relays, is the relays' own business, not the core's; spam control, metadata privacy and gossip are cMIPs'. The first hop from an identity to its home is not the core's: an identity is shared with a pointer to its home, in a form that is a cMIP's. How a client finds the key deliveries and sealed containers addressed to it is transport's, which is not specified; how a relay program states what it does is Development's part (the frame, §7).

*Included commentary.* Content is found per identity and per route: an identity's content of a scope is at the outbox routes it declares for that scope (Identity), and nothing in the core merges them. A reader following many identities across several scopes reaches as many places as identities and scopes it follows, and consults their homes besides (Identity, rule 23); whatever gathers them for a reader is a relay's service or a cMIP's, above the core, which can leave acts out and never fake them.

#### 4.8 Media

A bake is a neutral carrier: it says only that its uploader lodged these bytes, and never claims the work. What binds a work to anyone, and how it is sold, is Agreements' (the frame, §4). After unlocking, a reader checks the plaintext against the work hash.

**Rule 21. Check the media against the work hash.** A client MUST check unlocked media against the work hash before treating what it unlocked as the work, and before counting a delivery of it as made (Agreements).

**Rule 22. A size that does not match is shown.** A bake whose size (field 3) is not the size of the unlocked media is shown so by the client that unlocks it. It cannot be judged without the media's key, so it is no validity rule on the act, and no answer of a verifier changes by it.

**Rule 23. Money sent to a bare bake is its uploader's.** Money sent to a bake itself, a bare bake (a payment naming the bake, Money), is its uploader's: it is paid to the uploader's payee pointer (Money), unsplit. What a payment names decides: one naming the bake is a bare bake's, whatever agreement also sells that bake; a payment made through an agreement goes as that agreement's Terms and cMIP say (Agreements). This rule is said once, here; Money's part cites it.

*Included commentary.* Whoever uploads a bake, someone else's work included, receives the payments sent to that bake; what others hold over the work shows beside it only through Agreements.

**Parts, streams and live media.** Segmentation, chunk fingerprints, streaming and live media are defined by the media type the bake names (field 0, task 5); the fields of the bake then describe the whole, or a manifest of the parts. A live stream has no work hash until it ends; access to it is sold under an agreement (Agreements), never by a bake; everything else about it is its media type's.

#### 4.9 Withdrawals belong where the act lives

**Rule 24. A bake is never withdrawn.** A bake is never withdrawn by the protocol: that its uploader lodged these bytes stays true. Type 3 is not defined, and its number is never reused (§3). Each stop lives where its act lives: what ends an act of another layer is that layer's part; taking a bake's bytes off homes and relays is their own policy, never an answer of a verifier.

#### 4.10 Relays

**Rule 25. Untrusted by default.** A relay takes in the acts, media and sealed containers lodged with it, relays them and lets clients fetch them (the frame, §7). Nothing a relay says is trusted unless it is signed.

**Rule 26. Operated by identities.** A relay's statements are signed by its operator's identity; a relay is named by its operator's identity and has none of its own (Identity, §4.4). Homes and keepers are relays in particular roles (Identity; Agreements), and the relay at an inbox route is a relay in another.

**Rule 27. What relays check.** A relay SHOULD check an act's signature and that its locked bytes match the locked hash; it cannot, and need not, read a private act. A relay holding a copy of an act whose signature it could not verify SHOULD replace it with a copy of the same act id whose signature it can (§3, "How it fits together", step 3).

Rule 28 is not written: a relay's statement of the acts it holds is no act of the core, and how a relay program states what it does is Development's part (the frame, §7).

**Rule 29. Storage and delivery policy.** What a relay keeps, whose deliveries it accepts, for how long and at what price is the relay's own, not the core's.

#### 4.11 Fail closed

**Rule 30. Nothing under a specification the client lacks.** A client MUST NOT sign, pay or accept anything whose specification it does not implement (the frame, §3). It answers such an act **unchecked**, naming the specification. An act whose type its specification does not define, or whose payload is not in the format that specification gives for the type, is **not an act of that layer** wherever that specification is implemented (the frame, §2 and §5); a verifier that does not implement the specification answers unchecked. An act naming as its specification an act that is no specification (Development) is unchecked to every verifier, naming that act. A later format is a new specification, with a new name (the frame, §2): an act under it is unchecked to a client that has not adopted it, never invalid.

**Rule 31. Adopted by opt-in.** A client MAY fetch a specification it lacks by its fingerprint, show it to the user, and adopt it by opt-in (Development).

Rule 32 is not written: that a text is shown as plain text whatever its text format, and that a text format the client lacks makes nothing unchecked, is Text's (Text, rules 3 and 4; the frame, §5, rule 4).

#### 4.12 Theft of the signing key

*Included commentary.* A thief holding the signing key can publish a new encryption key, and every private delivery until the owner rotates goes to the thief; the rotation leaves the thief's act not valid (Identity, rule 34), and what was delivered into that window is a matter for the layer whose act it served (Agreements). The window is the price of changing the encryption key with the signing key; the same window applies to the inbox route (Identity, rule 13).

A fork in the encryption key's chain is a fork from that point, as for routes (§4.3); a fork behind an act the owner's later rotation kept is settled by that rotation.

### 5. The tasks handed to cMIPs

Envelopes' tasks are 5 and 11 of the one numbering (the frame, §6). Each is a field of an act that names a cMIP by fingerprint, as the frame says of every task: the media type a bake names (field 0), and the anchoring an act of a layer above names, as that layer's part says (Agreements' Terms by `anchoring`).

| # | Task | Its one question | Accepts | Produces | Whom it makes you trust |
| --- | --- | --- | --- | --- | --- |
| 5 | Media interpretation | What do these bytes show or play? | a media object (bytes, or a manifest of parts), unlocked, and the bake that describes it | its interpretation for display or play; the cMIP defines segmentation, chunk fingerprints, streaming and live media for its type | the media type named, for how the media is shown or played and for nothing it says |
| 11 | Anchoring | Did this act exist by this point? | an act id, or a commitment an act determines under its specification (to check); and what its Module reads, handed to the Module's rule by the client as input (Development) | a proof that the act, or the act the commitment binds, existed by a point, with the fingerprint of the Module it is anchored on | the Module named, and whatever that Module reads |

**Anchoring.** One anchoring cMIP fills task 11; what an act is anchored on is a Module under it, the anchoring Module (the lead's words, to check). The cMIP says what an anchoring is, how two anchorings on one Module compare, and what a Module under it must accept and produce; each thing acts can be anchored on is a Module under it, as rails are Modules under the payment cMIP (Money, task 6), and an anchoring is named by its Module and that Module's parameters. Anyone may anchor any act, and an act may be anchored on any number of Modules. Two anchorings are compared only where their Module says they can be; anchorings on Modules that cannot be compared order nothing. What a point is, this part does not say: it is the Module's. An anchoring may be of a commitment naming its act: a hash the act determines under the specification that defines it, so that the proof shows that what the commitment binds existed by that point, the act itself being written later (to check: the companion, 7.4). A client that relies on an anchoring carries the anchoring cMIP it names, as it carries a rail or a media type (rule 30).

### 6. Open technical parameters

The values these rules depend on and this part does not fix.

- **The specification an act of Envelopes names** (`ENVELOPES`, §3): whether it is this part's fingerprint or the whole document's: the frame's §9, Development's part.
- **`XWING`** (§3): the SHA-256 of the X-Wing draft's revision 11 as released, written into "Encryption key (type 4) and key delivery (type 1)" at the freeze, a step of the freeze procedure.
- **The running-summary test vectors** (§3): `S(0)` to `S(11)` and a three-act sequence, given with this part's conformance vectors; the summaries over stand-in act ids are final now, and the three-act sequence's at the freeze, when the specification fingerprints its acts name are fixed.
- **The keys of `for` and of the bake's `text`** (§3): inside key 11 and the bake's field 9 are the scribe's numbers, to check (the frame, §9).
- **The encryption key's route to a text** (§3, "The header lines"): written as finding none, of Identity's kind; to check against the frame's §4.
- **How a client finds the key deliveries and sealed containers addressed to it**, and how a home or relay is queried: transport's, which is not specified (the frame, §7; Development's part). The core fixes only what a client checks of what it finds: the act, the sealed container and the key delivery, in the formats of §3.
- **Length bounds**: none beyond the formats' and the encoding's depth (rule 2); homes and relays set their own.

## Money

*Layer 3. Money's part, second pass: the scribe's session M1, 11 December 2026, written from Money's draft 15 (`docs/money-redraft/MIR-money-draft-15.md` at 6fda2ee4, pull request 509, which stays the record) by three moves: what his decisions since draft 15 change is changed, each on his line (an invoice's `serves` widened; nothing of Money turns on a later disowning; `for` and the link to a text given by the frame; Identity as its part now stands); the reasoning, every example and the scenarios are in `MIR-companion.md`, and the commentary aimed at ensuring the core is used properly stays here, marked *included commentary* (the frame, §1); the rest is said once, in the frame's words. What Money's rules decide is draft 15's, but where his two answers of 11 December change it (the ledger, "MOR stops at what it can compute: …", 11 December): rule 5's last paragraphs, and the task that left; the scribe's session M2, 12 December 2026, placed them, with the MOR lead's eleven (`docs/lead/notes/2026-12-11-answers-money.md`). A line marked "to check" rests on a pass's reading, listed in `report.md`. In this part a bare § names one of its own sections; the frame's are written "the frame, §n", the other parts' "Identity, rule n", "Text, rule n", "Envelopes, rule n". Development and Agreements are cited as their drafts 12 and 26 give them, until their parts are written; their tasks by the frame's one numbering (the frame, §6). Rules keep draft 15's numbers, so that what the other texts cite stays. The other parts cite them as "Money, rule n".*

### 1. Purpose

Money gives three statements, the same on every payment rail: the invoice, which says "pay this"; the receipt, a payment that happened on a rail, brought into MOR; and the invoice end, which closes an invoice. An invoice is settled or not settled, nothing between (the frame, §5). In the words of Nobody, allegedly: "all we have are invoices and receipts, invoices can then be marked as settled or not".

Money also gives where a payment lands: the payee pointer and the vault, the two pots, each changed by its own key, and sockets for the cMIPs that say which pot a payment goes to and which receipt counts after a change of the chain key. It hands three tasks to cMIPs: payment (task 6), routing (task 16) and custody (task 17), §5.

Money never defines a rail. A rail is used through a rail Module, whose rule checks the rail's proof. Money does no sums, holds no state between settled and not settled, and passes nothing to anyone new: what is paid to someone stays theirs, and anything that moves, moves through agreements.

Money reads Identity for signers and their two keys (Identity, §2; rules 6 and 7), for the declarations slot (Identity, rule 31) and for what a rotation keeps (Identity, rules 33 and 34); Envelopes for the shape of an act, its chains and forks (Envelopes, §3; rules 14 and 15), for private acts (Envelopes, §4.2 and §4.3) and for money sent to a bare bake (Envelopes, rule 23); Text for the Text act, by whose act id a unit is named and to which a Money act links (Text, rule 14; the frame, §4); and Development for a rail Module's specification, its fields 5, 11 and 13 (Development). An act of Money is judged by this part's rules, Envelopes', Text's and Identity's (the frame, §3); of what rests on an agreement it answers shown (rule 4). Every act of Money finds its text as §3 says.

### 2. Definitions

A word in bold is defined where it first appears, here, in the frame or in the parts before; no word they define is defined again. A rail, a receipt, settled and not settled, and the rail's four words are the frame's (the frame, §5).

**Rails and units.**

- **Rail Module**: a Module (the frame, §6) for one rail: its address and vault-source formats, its proof format and its verification rule. Its specification states the rail's kind, a **request rail** (0), on which the payee asks before it is paid (a pull rail), or a **push rail** (1), on which the payer pays with no request (Development, field 11), and which of payee (0), purpose (1) and previous hop (2) its proof binds (Development, field 13), the purpose being what the payment answers, its invoice; a verifier reads both there, never from the Module's code. A request rail's proof binds payee and purpose: a request rail Module whose field 13 lacks either is no specification. Its field 5 names the payment cMIP it implements (Development).
- **Payment cMIP**: the cMIP that fills the payment task (task 6): how rail Modules plug in, how a receipt carries a rail's proof, and how a verifier checks it. It is the one the rail Module of the rail paid names in its field 5 (rule 6).
- **Unit**: what an amount is counted in, in its smallest indivisible part, named by the act id of the Text act that defines it. Two amounts are in one unit only where they name the same act id.
- **Amount**: a value in a unit: the unit's act id, and the value in its smallest part.

**Where a payment lands.**

- **Payee pointer**, or **flow**: an identity's act naming one or more rails, in order of preference, each a rail Module and the rail-specific data only that Module reads. Changed with the signing key.
- **Vault**: an identity's declared set of receiving entries, each a unit, a rail Module and a source from which that Module obtains a fresh receiving address. Changed only with the chain key.
- **The two pots**: the flow and the vault.
- **Routing declaration**: a declaration (Identity, §2) naming the cMIP that fills the routing task (task 16), and its parameters. Changed only with the chain key.
- **Custody declaration**: a declaration naming the cMIP that fills the custody task (task 17), and its parameters. Changed only with the chain key.

**The three statements.**

- **Invoice**: a MOR act that says "pay this": an amount, to a payee. An invoice alone binds nobody.
- The receipt (the frame, §5): the confirmation of a transaction, translated from the rail back into MOR: a rail Module's proof that money reached a pointer entry, with its amount. It may answer an invoice, or stand alone.
- **Invoice end**: the act that closes one invoice: naming the receipt that settled it, or naming none, a close without a transaction.
- **Closed**: a fact about the acts held: an invoice end closes its invoice (rule 14). It is no third answer: an invoice is settled or not settled (rule 15).

**The answers.** Money answers in the frame's words and no other (the frame, §5). Of what each is said here:

- **Valid**: a receipt that passes rules 5, 9 and 11 (rule 15).
- **Not valid**: a receipt that fails rule 5's second or third condition (rule 5); one whose `rail` names no rail Module (rule 9); one that rule 11 counts against another receipt of the same payment, a contrary receipt among them (rule 11); any act of Money whose route reaches no text (§3, "The route to a text"); it counts for nothing while the answer stands.
- **Invalid**: an invoice whose signer is neither its `payee` nor acting for a payee agreement (rule 7); a receipt that fails rule 5's first condition (rule 5).
- **Unchecked**: a receipt whose proof its rail Module answers pending or unknown (rule 9).
- **Not shown**: of rule 5's second condition, where the acts held do not show the order of the payment against a later payee pointer or a rotation (rule 5).
- **Shown**: of what rests on an agreement, naming the agreement (rule 4); of a receipt that answers no invoice (rule 13); and of a refund route that counts for nothing (rule 16).
- **As shown**: of which payee pointer is the latest (rule 1; the frame, §5, rule 1), and of settled or not settled (rule 15).
- **Fork**: two payee pointers naming the same predecessor, or both naming none (rule 1); two invoice ends that close one invoice (rule 14).
- **Settled**, **not settled**: of an invoice (rule 15).
- **Not a Money act**: bytes claiming a type of this part that fall outside its formats (§3; the frame, §2).

The rail's four words, valid, invalid, pending and unknown, are a rail Module's words about a proof (rule 9), kept apart from these (the frame, §5).

### 3. The data each act carries

Encoding, formats, hashes and "Written for people" are written once, in Identity's part (Identity, §3; the frame, §2). Every act of this part is an act in Envelopes' shape (Envelopes, §3) and names, inside, the specification that defines its type (the frame, §2), written here `MONEY`: how this document, or this part of it, is named is the frame's §9. Payee pointers are public; invoices, receipts and invoice ends are private by default, visible to whom their signer gives them (Envelopes, §4.2 and §4.3). Fields are named here by name; their keys, and the types' numbers, are the encoding's (§6). Every format of this part is closed (the frame, §2): bytes outside it are **not a Money act**.

```cddl
amount = [ unit: hash, value: uint ]      ; unit: the act id of the unit's Text act; value in its smallest part
rail   = [ module: hash, address: bstr ]  ; a rail Module, and the rail-specific data only that Module reads
```

#### Types defined by Money

| Type | Name | Public or private |
| --- | --- | --- |
| the encoding's | Payee pointer | public |
| the encoding's | Invoice | private by default |
| the encoding's | Receipt | private by default |
| the encoding's | Invoice end | private by default |

On a list of acts an act of Money is written `Money, ` and its type's name as this table gives it (the frame, §7, C3).

**`for`.** Every act of this part MAY carry `for`, the frame's common field (the frame, §4), at inside key 11 (Envelopes, §3); rule 4 says what Money reads of it. A payee pointer made for an agreement carries in `for` the root its `payee` names. The vault, the routing declaration and the custody declaration are declarations, entries of an act of Identity, and carry none (Identity, §1).

#### Payee pointer

| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `payee` | yes | the identity this pointer is for, its signer; or, made for an agreement (rule 4), that agreement's root | rules 1, 4 |
| `version` | yes | a counter of new acts: 1, then the previous version plus one | rule 1 |
| `previous` | from version 2 | the previous payee pointer for this payee | rule 1 |
| `rails` | yes | one or more `rail`, in order of preference | rules 3, 5 |
| `text` | yes | the Text act this pointer links to, by act id (the frame, §4) | a client; no rule |

#### Vault, routing declaration and custody declaration

Each is declared in the declarations slot (Identity, rule 31), of the specification `MONEY`, so only the chain key changes it; a null value removes it.

| Declaration | What its value holds | Read by |
| --- | --- | --- |
| Vault | `entries`: one or more entries, each a unit (its act id), a rail Module, and a `source`: what the rail Module needs to obtain a fresh receiving address (a descriptor or extended key, the key of a node that issues one, or a fixed address for rails with neither) | rules 2, 3, 5 |
| Routing declaration | `routing`: the cMIP filling the routing task (task 16), by fingerprint, and its parameters, which only that cMIP reads | rule 3 |
| Custody declaration | `custody`: the cMIP filling the custody task (task 17), by fingerprint, and its parameters, which only that cMIP reads | rule 5 |

For each payment a fresh receiving address is obtained from a vault entry's source as its rail Module defines. Several entries may share a unit, on different rails.

#### Invoice

| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `payee` | yes | the identity to be paid, whose pointer and vault the payment lands in; or, for an invoice made for an agreement (rule 4), that agreement's root | rules 3, 5, 7 |
| `amount` | yes | an `amount` | rules 15, 17 |
| `to` | no | the payer it is addressed to, an identity | rule 8 |
| `serves` | no | the act of Agreements that makes this invoice due, by act id | rules 8, 13 |
| `text` | where `serves` is absent; allowed beside it | the Text act this invoice links to, by act id (the frame, §4) | a client; no rule |

#### Receipt

| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `rail` | yes | the rail Module that carried the payment | rules 5, 6, 9 |
| `proof` | yes | the rail's proof, as the payment cMIP and that rail Module define it | rules 9, 10, 11 |
| `amount` | yes | how much was received, an `amount`: its unit named by act id, the value the rail Module's answer states (rule 9) | rules 11, 15 |
| `paid` | yes | the pointer entry paid: the payee pointer act and the rail in it, or the vault declaration and the entry in it; or, for a payment to a refund route, the receipt refunded, which names that route (rule 16) | rules 3, 5, 16 |
| `answers` | no | the invoice this payment answers, by act id | rules 11, 13, 15 |
| `text` | where `answers` is absent; allowed beside it | the Text act this receipt links to, by act id (the frame, §4) | a client; no rule |
| `refund route` | no | a `rail`: where money owed back on this payment is to be paid; counted only in a receipt the payer brings in (rule 16) | rule 16 |

#### Invoice end

| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `closes` | yes | the invoice it closes, by act id | rules 14, 15 |
| `settled by` | no | the receipt that settled it, by act id; absent, a close without a transaction | rule 15 |

#### The header lines

Every act of this part carries header lines (the frame, §7). Money's own lines, after the common lines:

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| M1 | `receiver` | the field that names who is paid: Payee pointer, `payee`; Invoice, `payee`; Receipt, `paid` (the invoice end names none) | pointer: the identity paid, or the agreement | wherever present | for `payee`, the identity's `mid`, or, where it names an agreement, `agreement` and its root, `mact`; for a receipt's `paid`, the `payee` of the payee pointer it names, or the identity whose vault declaration it names, written as for `payee`, then `, through` the act `paid` names, `mact`, and `rail` or `entry` and its position. **The comparison** (the lead's, to check): on an invoice whose `serves` names Terms, or an act made within them, read through to the Terms as C4's route reads it, a client that shows it writes after the value, from the bytes, `; ` and one of: `a signer the Terms name`, where `payee` names a party those Terms name as a signer; `the agreement's own pointer`, where `payee` names the agreement's root, those Terms' own act id (rule 4); or `neither`. It is a line the client shows, no rule: never written in a text's header, which holds the line without it; shown: not a line to compare; no verifier reads it |
| M2 | `refund route` | Receipt, `refund route` | statement, with a pointer: the rail Module | wherever present | `exists, through` the rail Module's `mspec`; never that a refund will be made. Whether it counts (rule 16: only in a receipt the payer brings in) is Money's answer, which a client MAY show beside the line and never writes in a header; rule 3's entry does not bound it, and any bound on it is the routing cMIP's (rule 16, task 16), never a line |
| M3 | `your signature` | Invoice, `serves`, and the signer (C2) and `for` of the act it names, with the reader's own assents, their `terms` (the lead's, to check) | statement | on an invoice a client shows to its reader; never written in a text's header, which is written before any reader is known; shown: not a line to compare | one of: `serves an act you signed`, where the act `serves` names is signed by the reader and carries no `for` (an assent of theirs, or Terms they published, which are their assent: Agreements); `serves Terms you assented to`, where it names Terms the reader did not sign, and the reader signed an assent, with no `for`, whose `terms` names them; `serves an act made for` and `agreement` and its root, `mact`, where the act `serves` names carries `for`, whoever signed it, since such an act is made in no one's own name (the frame, §4): it shows a claim, and beside it a client shows the served act's two answers, Money's and Agreements', each marked as its layer's, never one; `serves nothing you signed`, where none of these holds, or where the invoice carries no `serves`. The words say what the bytes say, and never that the reader agreed to the invoice: `serves` is the invoice's signer's to write. The invoice's `to` takes no line |
| M4 | `amount` | Invoice, `amount`; Receipt, `amount` (its unit named by act id, its value the one the rail Module's answer states, rule 9) | statement: the amount | wherever present | its value in the unit's smallest part, a space, then the unit's `mact` (its Text act). On a receipt the line is shown: not a line to compare: a receipt states what came, and whether it settles its invoice is Money's answer, settled or not settled (rule 15), which a client MAY show beside the line and never writes in a header (the lead's, to check) |

**The route to a text** (the frame, §4, C4). A payee pointer finds its text directly, by `text`. An invoice finds it through the act it `serves`, and that act's own route; where it serves none, directly, by `text`. A receipt finds it through the invoice it `answers`; where it answers none, directly, by `text`. An invoice end finds it through the invoice it `closes`. The vault, the routing declaration and the custody declaration are declarations of Identity's slot, and find no text (the frame, §4). An act of Money whose route reaches no text is not valid; where the route runs through an act the verifier does not hold, or holds and cannot open (Envelopes, rule 10), unchecked (the frame, §4).

**Line C5.** The fields of this part that C5 names (the frame, §7): an invoice's `serves`; a receipt's `answers`; an invoice end's `closes` and `settled by`. A payee pointer's `previous` is a field of its signer's own line, never an entry of C5; a receipt's `paid` is M1's.

**Matching** (the frame, §7). An act of Money with no block of its own is compared with the block of the nearest act on its route that has one: a receipt's M1 with that block's M1, by the identity or agreement it shows, what follows `, through` being shown, not compared; M3, M1's comparison and a receipt's M4 are shown: not a line to compare, whatever block they are read against.

**No line**, beyond the frame's list, which already holds an invoice's `to` and the three declarations, fields of an act of Identity: none.

### 4. The validity rules

#### 4.1 Where a payment lands

**Rule 1. The pointer that counts.** The payee pointer that counts is the latest of an unbroken chain from version 1, each naming the one before in `previous`, all signed for the same `payee`. Two pointers naming the same predecessor (or both naming none) are a **fork**: a client uses the last pointer before the fork, and shows the fork to the owner. Where the owner's later rotation keeps one side of a fork, that rotation decides it (Identity, rule 33).

**Rule 2. The two pots change with different keys.** A payee pointer is changed with the signing key. The vault, the routing declaration and the custody declaration are changed only with the chain key, in genesis or a rotation that counts (Identity, rules 7 and 31). An identity that declares no vault has one pot, the flow. A bake has no pointer of its own: money sent to a bare bake goes to its uploader's pointer (Envelopes, rule 23).

*Included commentary.* MOR stops at what it can compute. A thief holding the signing key can point the flow elsewhere until the owner rotates, as with the inbox route (Identity, rule 13); a payment to a flow pointer its owner later disowned (Identity, rule 34) is a dispute for people to settle, of which Money states the facts (rule 5). The protocol's way to keep money out of a taken signing key's reach is not built beside the flow: it is the vault, which only the chain key changes, and the routing declaration that sends payments there, which only that key changes too (rule 3).

**Rule 3. Which pot: the receiver's to say.** Where a payment lands is the receiver's to say. Where the payee's chain declares a routing cMIP, the entry to pay is that cMIP's answer (task 16), read from the bytes the payer sees; with none declared, the flow.

*Client conformance:* a payer's client works out the entry before paying, on request rails and push rails alike, from the payee's pointer, vault and routing declaration as their chain stands, and pays only there. A payer's client that cannot run the routing cMIP the payee declares says so before paying.

**Rule 4. For an agreement.** An invoice, a receipt, an invoice end or a payee pointer MAY be made for an agreement: it then carries `for` (§3), and nothing more of the agreement, and is signed by whoever acts for it. Whether such an act counts in the agreement's name is Agreements' (task 20; the frame, §3 and §4). Where a rule of this part asks whether an act is an agreement's own, or counts in its name, Money answers from its own facts (who signed, the amount, the pointer entry, a receipt meeting an amount) and answers **shown**, naming the agreement the act is made for, for the rest: settled, closed or invalid in an agreement's name is never Money's alone.

An agreement holds a payee pointer only through acts made for it; it has no vault, no routing declaration and no rotation. Who writes its first pointer, and what decides a fork of its pointers, where rule 1's rotation is none, are Agreements': Money shows such pointers and decides nothing between them.

**Rule 5. The payee accepts its rails.** A receipt counts only if all of these hold:

- the rail Module its `rail` names is the one named by the rail or vault entry its `paid` names, and the entry the rail Module's answer states (rule 9) is the one `paid` names;
- that pointer or vault is the payee's own, the vault declared in the payee's chain or the pointer whose `payee` names the payee, and counts by rules 1 and 2 as the chain stood for that payment; where the payee is an agreement, Money reads that the pointer names it and is made for it (rule 4), and answers shown for whether it is the agreement's own, naming the agreement;
- that entry is the one rule 3 gives for that payment.

A receipt that fails the first is **invalid**, naming this rule; one that fails the second or the third is **not valid**, naming this rule: either counts for nothing, whatever its rail's proof shows. A payer whose rail the payee does not accept cannot pay on it.

"As the chain stood for that payment" is read from the acts held. Where they do not show the order of the payment against a later payee pointer for that payee, or against a rotation that changed the vault or left the pointer out, the second condition's answer is **not shown**, naming this rule, that order being its reason; the rail's proof, or an anchoring (task 11), where there is one, is what would show it.

Where the payee's chain declares a custody cMIP, that cMIP answers which receipt counts after a change of the chain key, for a vault (task 17) (to check).

The receipt states, by its rail Module, that the payment happened (rule 9). Where the pointer or vault entry it paid is one its owner's rotation left out or disowned (Identity, rule 34), Money states both and answers no more: it does not say that the receipt goes toward anything, and it does not say that it is not valid for the disowning. An invoice is settled only by an invoice end (rule 15), which is the payee's to sign (rule 14). Whether an obligation the payment was made for is met, not met or disputed is Agreements' answer, **shown**, naming the agreement (rule 4).

**Rule 6. The payment cMIP is the rail Module's.** The payment cMIP by which a receipt is checked is the one the rail Module of the rail paid names in its field 5 (Development). Nothing else names it: no field of an invoice, a receipt or an invoice end, and no field of the Terms an invoice serves.

#### 4.2 The invoice

**Rule 7. Who signs an invoice.** An invoice is signed by its `payee`, the one asking to be paid. An invoice whose `for` names the root its `payee` names (rule 4) is not invalid for its signer: Money shows it, made for that agreement, and whether it counts in the agreement's name is Agreements'. An invoice whose signer is neither its `payee` nor so acting for a payee agreement is **invalid**.

**Rule 8. An invoice binds nobody.** An invoice alone binds nobody, addressed or not. It may roam in the open, naming no payer, or name in `to` the payer it is addressed to. Whether a payer owes it is never Money's: it is read from the act it `serves`, by Agreements, or sits in a person's mind.

*Client conformance:* a client shows, beside an invoice addressed to its user, whether it serves an act that user signed, and which. An invoice that serves nothing its user signed is shown so.

**Rule 9. Checked by the rail Module's rule.** A receipt's proof is checked by running the rule of the rail Module its `rail` names, as that Module's specification gives it. The answer is valid, invalid, pending or unknown, with that Module's fingerprint, and the trusted party it rests on where there is one (rule 10). Anyone can run the same rule. The answer states the amount the payment moved, read from the proof, and the entry it reached; a Module whose proof shows no amount, or no entry, is no rail Module. A receipt whose `rail` names no rail Module is **not valid**, naming this rule; one whose proof its rail Module answers pending or unknown is **unchecked**, naming this rule.

A client MUST NOT treat a receipt as valid unless its proof's answer is valid.

**Rule 10. A trusted party, named.** Where a rail cannot give a proof anyone can check, as with card and bank rails, the rail Module's rule MAY rest on a named trusted party's signed confirmation. The answer MUST name that party.

#### 4.3 The receipt

**Rule 11. Who brings a receipt in.** A receipt is signed by whoever brings it in: the payee that received, or the payer that paid; where either is an agreement, a receipt brought in on its side is made for it (rule 4). Either is evidence on equal footing. A specification never signs one (the frame, §6).

**One payment, one count.** Which payment a proof shows is its rail Module's answer; two proofs of one payment are one payment, counted once. Receipts of one payment are records of one payment, never shares of it.

**Where two receipts of one payment disagree** in payee (read from `paid`, whose pointer or vault names it), in the invoice they answer, or in amount:

- for each of payee and purpose that the rail Module's field 13 holds, the proof decides: the receipt naming what the proof commits to counts, the other is **not valid**, naming this rule;
- for the purpose, where field 13 does not hold it, the payer's receipt decides, and the payee's contrary receipt is **not valid**, naming this rule, and stays shown beside it;
- for the payee, where field 13 does not hold it, neither receipt decides: the entry the rail Module's answer shows paid (rule 5) decides whose payment it is;
- the amount received is the one the rail Module's answer states (rule 9).

Where a payer holds a valid proof and the payee has brought in no receipt, the payer's receipt alone shows the money arrived.

**Rule 12. What a receipt carries of the payer.** A receipt carries what proves the money arrived, as its rail Module's specification defines that proof, and nothing more of the payer. A link to the payer's MOR identity is the payer's to add, by an act of the payer's own; a payee adds none. Where a rail's proof cannot be checked without what identifies the payer, that is the rail's stated cost, said in its Module's specification; the receipt's signer may seal it (Envelopes, rule 11).

*Stated cost:* anyone holding a push rail's public proof can bring it in as a receipt; where it names no payer, it names nobody.

**Rule 13. A payment names what it answers.** A receipt that answers an invoice names it in `answers`; through that invoice it names the act of Agreements that makes the invoice due, and through that act the Terms it was made within (Agreements). That is how a payment names the Terms it read. A receipt that answers no invoice is **shown**, answering nothing.

A receipt answers one invoice at most. One payment answering several invoices is a cMIP's, plugged into Agreements' body task (task 18); Money keeps only the receipt naming its invoice.

#### 4.4 The invoice end, and settled or not

**Rule 14. Who closes an invoice.** An invoice end is signed by the invoice's signer. An invoice end made for the agreement its invoice was made for (rule 4), by a signer other than the invoice's, Money shows, made for that agreement; whether it closes the invoice in the agreement's name is Agreements'. An invoice end signed by anyone else closes nothing. It closes one invoice, whole.

Whether its signer may close the invoice without a transaction is the agreement's condition, read above Money; Money checks only who signed.

An invoice end closes its invoice whatever receipt it names: where that receipt does not settle it (rule 15), the invoice is closed, not settled. Two invoice ends that close one invoice are a **fork**, two acts naming the same predecessor in `closes`, shown.

**Rule 15. Settled or not settled.** An invoice is **settled** where an invoice end that closes it names, in `settled by`, a receipt that:

- is valid (rules 5, 9 and 11);
- answers that invoice;
- moved an amount, in the invoice's unit, that meets the invoice's amount: at least that amount.

Otherwise the invoice is **not settled**: where no invoice end closes it; where its invoice end names no receipt; and where the receipt it names fails any of the three. A receipt never settles an invoice by itself; where it answers one, the invoice end says so. Money does no sums: two receipts never add up to one invoice's amount. An invoice paid in parts is several invoices, each settled or not settled whole. What a receipt moved beyond its invoice's amount answers nothing.

The answer is **as shown**: it rests on the invoice ends and receipts the verifier holds. Where two invoice ends close one invoice (rule 14, a fork), the answer is given for each end, beside the fork, as shown; no end wins. Where the invoice, its end or the pointer paid is made for an agreement (rule 4), Money answers settled or not settled from its own facts alone, who signed each act, that the receipt answers the invoice and that its amount meets the invoice's, and answers shown, naming the agreement, for whether those acts count in its name: settled in an agreement's name is never Money's alone.

**Rule 16. The refund route.** A receipt the payer brings in MAY name a `refund route`: where money owed back on that payment is to be paid. Whether anything is owed back is never Money's. A payment to the refund route a payer's receipt names meets rule 5's first two conditions as a payment to a rail of the payer's own naming; the third does not apply to it, and any bound on it is the payer's routing cMIP's (task 16). The receipt of such a payment MAY name in `paid` the receipt refunded. A refund route in a receipt the payee brings in is shown, and counts for nothing.

#### 4.5 The owner is told

**Rule 17. Client conformance.**

- **Before signing.** The payee's client SHOULD warn before its user signs an invoice in a unit that no rail of its pointer and no entry of its vault carries: nobody could pay it.
- **Nowhere to pay.** A payer's wallet that finds nowhere to pay by rules 3 and 5 SHOULD send the payee an ordinary message to its inbox route (Identity, §3, "Routes (type 3)"; Envelopes, §4.7), saying what it tried to pay, in which unit, and why it could not. The message is a text act like any other: it is no Money act.

### 5. The tasks handed to cMIPs

Money's tasks are 6, 16 and 17 of the one numbering (the frame, §6). The payment cMIP is named by the field 5 of the rail Module a receipt's `rail` names (rule 6); the routing cMIP by the routing declaration, and the custody cMIP by the custody declaration (§3).

| # | Task | Its one question | Accepts | Produces | Whom it makes you trust |
| --- | --- | --- | --- | --- | --- |
| 6 | Payment | How is a payment on a rail carried and proven? | the invoice answered, if any; an amount; the entry paid | how rail Modules plug in, one per rail; how a payment on a rail carries what its receipt will say (who is paid, how much, for which invoice); how a receipt carries a rail's proof; how a verifier checks it, by the named rail Module's rule: valid, invalid, pending, unknown, and the trusted party it rests on | the rail Module named, its rule and the rail it reads, and the trusted party it names, where there is one (rule 10) (to check) |
| 16 | Routing | Which entry does this payment land in? | the routing declaration's parameters, and the bytes the payer sees: the amount, its unit, the rail, the invoice and what it serves | one entry of the payee's pointer or vault; with no cMIP declared, the flow, by default | the routing cMIP the payee declares, for which entry, and for nothing that a payment arrived (to check) |
| 17 | Custody | Which receipt counts after a change of the chain key? | the custody declaration's parameters; a receipt; the payee's chain as the acts held show it, before the change and after; the rail's proof or an anchoring that orders the payment against the change, where there is one | which receipt counts after a change of the chain key, for a vault (to check) | the custody cMIP the payee declares, for which receipt counts (to check) |

Each rail Module defines how a fresh receiving address is obtained from a source; its specification states its kind (field 11) and what its proof binds (field 13), and the payment cMIP reads both there. The evidence that a rail Module carried a payment is a receipt naming it in `rail`, signed by a party (the frame, §6).

**The split is no task of Money's.** One payment answering several invoices is a cMIP's, in Agreements' body task (task 18); Money keeps only the receipt naming its invoice (rule 13).

### 6. Open technical parameters

The values these rules depend on and this part does not fix.

- **The keys of the three statements and of the payee pointer**, and the numbers of their types (§3): the encoding's. Draft 14's act types 1 to 5 and their keys are not carried over.
- **The routing declaration's kind and the custody declaration's kind** in the declarations slot, of the specification `MONEY`: the encoding's. Draft 14's kinds were 0, the vault, and 1, the anchoring declaration.
- **The vault entry's form**, without draft 14's limit: the encoding's.
- **The specification an act of Money names** (`MONEY`, §3): the frame's §9, Development's part.
- **The payment commitment**: whether a payment on a rail carries one hash over the payee, the amount, the invoice answered and the entry paid, and how: the payment cMIP's and its rail Modules', as is how a payment on a rail carries what its receipt will say.
- **Rail proof formats and vault-source formats**: each rail Module's.
- **The unit's Text act**: what its text says, Development's.
