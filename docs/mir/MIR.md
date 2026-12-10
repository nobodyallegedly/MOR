# MIR: MOR Inscribed Rules

*The common frame, second draft: the scribe's sessions F1 and F2, 10 December 2026, for Nobody, allegedly, and the MOR lead to read. Nothing in it is merged or decided; this head stays until the freeze. The frame is written from the ledger and from the texts as they stand; a line marked "waits on" a layer rests on a text not yet redrafted, and is written as that text gives it until that layer's part is written; a line marked "to check" rests on the MOR lead's reading. Rules only: why each line is here, and what was moved out, is in `MIR-companion.md`, which no verifier reads.*

## 1. Purpose

**MOR** (Media Over Relays) is the law where bytes can prove it, and keeps the record where they cannot: what a signature, a hash, or the naming of one act by another proves, every **verifier** (whoever applies these rules to the acts it holds) decides alike; what bytes cannot prove, MOR keeps signed and leaves to the people. Its promise is not "nobody can take unfairly" but "nobody can take unseen". "The record becomes an evidence and accounting layer: it proves who owes what and who lied, and it moves nothing. Its only force is what a proven liar stands to lose."

**The core** is what this document, **the MIR** (MOR Inscribed Rules), holds: this common frame, then one **part** for each of six **layers**, Identity first (§3). The core states the bare minimum. In the words of Nobody, allegedly: "Yes, the core documents should only state the bare minimum. Dubsar can then cook documents that explore how the building blocks can be used. Only the sockets matter, and all that goes with it in terms of answers and format, and…" The core gives the language, and nothing else: how the building blocks are used, every rule of agreeing, and every use of MOR are outside it, in the **cMIPs** (community specifications that plug into the core's sockets, §6), the Modules beneath them (§6), and their own documents.

Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no cMIP or Module may be able to break. A rule that rests on a fact nobody can check becomes an act someone signs, a conformance rule, or nothing.

Once frozen, the core never changes. Nothing in MOR is updated: an act, a specification and the core itself are only published or signed again; every change is a new act.

## 2. The act

- **Act**: any signed object. Every act has an **outside**, the part a relay (§7) can read, a locked **inside**, and a **signature** (waits on Envelopes).
- **One signer.** Every act has exactly one **signer**, an **identity**: the hash of its genesis act, which never changes; its keys sign for it (waits on Identity). Anything that needs two identities is two acts, the second naming the first.
- **Fingerprint**: the identifier the core gives to fixed bytes: a hash, SHA-256, 32 bytes, tagged in the style of BIP-340 so that hashes of different kinds of object are never confused; every tag the core uses begins with `MOR/`. "Named by fingerprint" means referred to by that identifier and nothing else. An act's own fingerprint is its **act id**, computed from its outside; the signature is not part of it, so a signature never changes which act is meant (waits on Envelopes). An act is named by its act id, never by a place.
- **How an act is signed.** The signature signs the act id, under a **scheme** Identity names: a founding scheme by its number, or a signature-scheme specification by fingerprint; the key that signs is bound to the signer's identity chain by the act's `binding` (waits on Identity). A verifier MUST check that the signature is valid for the key it names, and that the binding names an act of the signer's identity chain that bound that key (waits on Identity). A verifier that does not implement the scheme MUST NOT treat the act as valid (waits on Identity: its word for such an act).
- **How an act is written.** Every act is encoded in deterministic CBOR, in the one shape Envelopes gives (waits on Envelopes). Every map a format defines is closed: a key the format does not list, a required key missing, or a value of another kind than the one written puts the act outside its format, and it is answered **not an act of that layer** (§5); the encoding and its conventions are written once, in Identity's part (waits on Identity). Every text field is **canonical text**, one form for every text (waits on Text). Every act names, inside, the **specification** that defines its **type**, by fingerprint, and the type within it (waits on Envelopes). A **specification** (a layer's part, a cMIP, a Module, a unit, a signature scheme) is a Text act, named by its act id; a changed specification is a new specification, with a new name (its fields, and how its text is published: waits on Development).
- **Public and private.** A **public act** carries the key that opens its inside; a **private act**'s key is delivered to chosen recipients only, and a private act counts only once opened (waits on Envelopes).
- **The signer's line.** Every act other than an act of the signer's identity chain names in `prev` the signer's previous act in its sequence, or none where it starts one, and carries its position and running summary (waits on Identity and Envelopes).
- **Knot**: an act's naming of another act by fingerprint in one of its fields. What an act names is what it is read against; knots are read in fields, never in an act's content. An act that names another, directly or through acts that name it, came after it; between two acts of which neither so names the other, no order is shown from the acts alone.
- **Fork**: two acts naming the same predecessor, neither replacing the other. A verifier holding both answers **fork** (§5). What a fork means for the acts of a layer, and what resolves it, is that layer's part.
- **Hints never decide.** A hint written in an act MUST NOT be used for any validity decision (waits on Envelopes).
- **Held, or not held.** An act counts for a verifier only once the verifier holds it. An act a verifier does not hold decides nothing: it never becomes a yes, and never a no (§5).

## 3. The six layers, and the direction

The core is six layers, counted from Identity and numbered so wherever a format names a layer: 0 Identity, 1 Text, 2 Envelopes, 3 Money, 4 Agreements, 5 Development. The numbers count the layers; the direction between them is below. Each layer has one part of this document, called by its layer's name; a layer's acts, its rules and its sockets are written there, and nowhere else.

Identity is the ground: everything rests on it, and nothing works without it. An act of Identity is judged in Identity alone, by Identity's rules, whatever rests on it.

**The direction.** Text, Envelopes, Money and Agreements stack, in that order, on Identity. Among these four, a layer judges an act by its own rules, by those of the stacked layers below it, and by Identity's, on which everything rests; by nothing above. Of what rests on a layer above, it answers **shown** (§5), naming what it rests on: it establishes that the act names that thing, and no more, and leaves the verdict to the layer that holds the rule. So whether an act made for an agreement counts in that agreement's name is Agreements' to answer (§4); the layer the act is of answers shown, naming the agreement, never valid in that name.

Development is read by every layer, and gives no verdict on another layer's act: a layer may read what Development's part defines, and no layer's verdict waits on Development.

**Client conformance.** A **client** is software that holds, shows, signs and sends acts for a person. Every client implements Identity, Text and Envelopes. A client MUST implement every layer that defines an act it acts on, whole; a client that meets an act of a layer it does not implement MUST NOT treat it as valid, and a client that reads a layer and not the layers above it is a complete client of that layer: it shows an act that rests on a layer above as shown, naming what it rests on. A client MUST NOT sign, pay or accept anything whose specification it does not implement (waits on Envelopes). A rule that only the signer's own client can honour is marked *client conformance*: no verifier can check it, and the text says so.

## 4. The common fields

**`for`.** Any act but an act of Identity MAY carry `for`: the **root** of the agreement it is made for. An **agreement** is what Agreements' part defines: one **Terms** act, the act that states what is agreed, and the acts made within it; its root is the act id of its Terms act. Only agreements are acted for: `for` names an agreement, never a person. No one acts in a person's name: a person's acts are signed by that person's own keys, whatever any Terms say; what looks like acting for a person is an agreement of its own, a **mandate**, built by its cMIP. An act that carries `for` is read as made in that agreement's name; the power by which it does is read from that agreement's own Terms, and from no other act; whether it counts is Agreements' answer, **valid** or **not valid**, naming the cMIP or the Terms it was checked under (§5); the layer the act is of answers **shown**, naming the agreement (§3). In every layer, an act with no `for` is made in its signer's own name only, and MUST NOT later be counted as made for anyone (to check: the MOR lead's reading). An act of Identity never carries `for` (to check at Identity's part).

**`text`: the link to a Text act.** A **Text act** is an act of Text whose payload is canonical text that any client can show (waits on Text). Every act of Envelopes, Money, Agreements and Development MUST have a way to find its **text**, a Text act: directly, by a field naming it by act id, or through an act it names whose own route reaches one. In his words: "The link is compulsory, how it is delivered, directly or indirectly may vary". Acts of Identity, which are universal on the protocol, and acts of Text, which are text, need none (to check). The field by which each act type reaches its text is that layer's part: Money's acts by `text`, or through the act they serve, answer or close; Agreements' Terms by `body`, its Statements through `terms`; Envelopes' and Development's acts by a field their parts add. An act whose route reaches no text is **not valid**, by the rule its part gives the route; where the route runs through an act the verifier does not hold, the answer is **unchecked** (§5).

## 5. The answers

A verifier answers questions; it does not decide disputes. Every answer of the core is one of the words below, and no other: the list is closed; a layer's part says of which of its things each is said, and adds no word of its own. An answer names the rule, the cMIP or the acts it rests on, and states its reason.

- **Shown**: the acts held establish it under the rules; also the one answer a layer gives of what rests on a layer above it (§3), naming what it rests on.
- **Not shown**: the acts held do not establish it. Always given with its reason, among them that an act not held, and named by none held, might establish it.
- **Unchecked**: the verifier lacks something it needs to apply a rule: a cMIP named by fingerprint, an act named in a field that it does not hold, or the answer of a relay a rule names, which cannot be reached. A missing act never becomes a yes, and never a no.
- **Invalid**: an act cannot count as what it claims to be, and the act itself shows it: no act the verifier does not hold could make it count. An invalid act counts for nothing, for anything; it stays readable as an act, and a verifier shows it, with the answer. If an act the verifier does not hold could change the answer, the answer is never invalid.
- **Valid**: the bytes and the rules agree: the act passes the rules its layer's part applies to it, among them, where a socket is asked, the rules of the cMIP in that socket, with the core's guarantees beneath (§6): one check, not two verdicts. **Not valid** is that check's answer where the act does not pass. An answer under a socket names the cMIP it was checked under, or, where the socket is empty, the default the layer's part gives it, with the words "by default"; a default a cMIP gives itself is named "by this cMIP's default", never "by default". Not valid is not invalid.
- **Fork**: two acts naming the same predecessor, neither replacing the other (§2).
- **Not an act of that layer**: bytes that claim a layer's type and fall outside its format (§2), said with the layer's name: not a Money act, not an Agreements act. One wording, for every layer.
- Of an agreement, **dissolved** or **not dissolved**; of an obligation under one, **met** or **not met**: Agreements' part says when. Of an invoice, **settled** or **not settled**: Money's part says when.
- **Qualifiers.** **As shown**: as far as the acts this verifier holds show, naming what the answer rests on, and, where Terms name keepers (relays in a role Agreements' part gives, §7), how many of them and which. **As anchored**: given against the anchoring (task 11, §6) the Terms name, and **per anchoring**, with another anchoring named: Agreements' part says when. **Relied on, set aside**: Agreements' part says when.
- **The rail's four words.** A **rail** is a payment system outside MOR, used through a rail Module whose rule checks the rail's proof (Money's part). A rail Module's rule answers a proof **valid**, **invalid**, **pending** or **unknown**, with that Module's fingerprint and the trusted party it rests on (Money's part). They are the Module's words about the proof, kept apart from the core's; what the core answers of the receipt that carries the proof is given in the core's words above.
- The words Identity, Text, Envelopes and Development use today for the same answers (unknown, pending, void, disputed, scoped) are not in this list; each of those parts gives its answers in this list's words (waits on Identity, Text, Envelopes and Development).

**How any reader answers.** These rules hold for every layer.

1. An answer about what is latest, what else exists, or whether anything came after is given **as shown**, naming what it rests on. A verifier MUST NOT give such an answer as latest or whole without saying what it stands on. No reader proves that nothing came after.
2. For any answer about the world (a deed done, a thing's quality or quantity, an event, a person's presence or absence), a verifier MUST report who stated it.
3. A verifier MUST NOT report value as moved on the strength of any act but a **receipt**, Money's act that brings into MOR a payment that happened on a rail, checked as Money's part says.
4. Where a verifier cannot apply a rule it needs, because it lacks a cMIP named by fingerprint, lacks an act named by fingerprint, or cannot get an answer from a relay a rule names, it MUST answer **unchecked** for every answer that depends on it.
5. A verifier that stops before it has applied a rule answers **unchecked** for what lies beyond where it stopped, and says how far it followed. It MUST NOT answer **not shown** or **invalid** because it stopped.

## 6. Sockets

- **Task**, or **socket**: a field of an act where a cMIP plugs in and answers one question. Every field of an act that names a cMIP is a task, and nothing else is: a field that names a relay, a Module or an act is not a task. A task says its one question, what the cMIP in it accepts, what it produces, and whom it makes you trust; each is stated in the part of the layer that defines it. One cMIP per socket, with its parameters; the same question asked in two fields is two tasks. A socket left empty has the default its layer's part gives it, where it gives one, and otherwise asks nothing; the default is always one of the declared options, never a third rule, and an answer under it says "by default" (§5).
- **cMIP**: a community specification that fills a socket: it answers that task's question, for some thing or situation. Anyone may write one. A cMIP is named by its fingerprint, which is its MOR name, and declares every task it fills; a verifier counts a cMIP only for the tasks it declares, a guarantee no cMIP may break (below; how a cMIP declares them waits on Development). One cMIP may fill several sockets, of one act or of many; it is then asked each socket's question apart. Many cMIPs may compete for one task; which one an act names is its signer's choice.
- **Module**: a specification under a cMIP, or under a layer's part: a rail, the Module an anchoring names, the code that plays a media type. A Module is a specification: it signs nothing, holds nothing and is paid nothing by itself; the identities acting under it do, and the evidence that a Module was used is signed by a party, never by the Module (waits on Development).
- **Answers with their ground.** Every cMIP and Module gives its answer with its ground; a verifier takes a task's output and uses it where its rules say, and never computes it itself.
- **What no cMIP may break.** Beneath every cMIP, the core keeps: who signed (§2); what names what (§2); a fork (§2); the words and how a reader gives them (§5); that a cMIP counts only for the tasks it declares; that a record which decides status or money counts only alongside something the party who benefits cannot produce alone; that every protection others hold over a party needs that party's signature to change; and each layer's own guarantees, stated in its part.

**The tasks.** One numbering for the whole document; a number is never reused. Each task is defined in the part of its layer, with its one question, what it accepts and what it produces.

| # | Layer | Task |
| --- | --- | --- |
| 1 | Identity | Identity proofs and credentials (waits on Identity) |
| 2 | Identity | Naming (waits on Identity) |
| 3 | Identity | Outside link proofs (waits on Identity) |
| 4 | Text | Text format (waits on Text) |
| 5 | Envelopes | Media interpretation (waits on Envelopes) |
| 6 | Money | Payment |
| 7 | Money | Conversion |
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

**One template.** The template is the one form of the header for every layer. An act's header is the lines the template gives the fields that act carries, and no others. The five common lines are below; each layer's own lines, and the fields of its acts that line C5 names, are in that layer's part. A **statement** is a line whose value is shown; a **pointer** is a line that shows a fingerprint, naming what the row says. A pointer is shown in the forms of "Written for people" (`mid`, `mact`, `mspec`, `mwork`: waits on Identity). A value is shown in the core's names only: never a human word for what acts amount to. An amount is shown in Money's terms. Where a row says "wherever present", an act whose field is absent carries no such line; where a row says "always", the line is written even where the field is absent, with the value the row gives for its absence. In a form, a part in backquotes is written as it stands, and "and" between two parts means that one space separates them.

**Positions.** A position in a list is counted from 0 in the bytes, as the encoding counts it, and MUST be shown to people counted from 1: the bytes' position 0 is written `1`.

**The common lines**, for every act of the four layers:

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| C1 | `act` | the act's own act id, computed from its outside | pointer: the act | always | `mact`; in a text, the line opening the block, `act` and its number (the words' header, below), which says which act the block is for and is not itself compared |
| C2 | `signer` | every act: outside, field 0, `signer` | pointer: the identity that signed | always | `mid` |
| C3 | `kind` | every act: inside, field 0, `spec`, and field 1, `type`; and the field a layer's part names as an act's kind | statement | always | the layer's name and the act type's name, separated by `, `, as its part names them; where the act's part gives a kind, then `, ` and the kind, as that part writes it; where `spec` names a cMIP's act type, the cMIP's `mspec`, then `, ` and the type: by the name the cMIP's own specification gives it, or `type` and its number where it gives none |
| C4 | `text` | the field of the act's route to its text (§4) | pointer: the Text act the act finds | always | `mact`, then `, directly, by` and the field; or `through` the act the act's own route field names, `mact`, and `, by` that field, the rest of the route being that act's own line; in a text, the text itself is written `this text`, since its own act id is computed over the header, and an act of another block `act` and its number; `none`, where the act's type has no route yet (its part gives one) |
| C5 | `chain` | each field of the act that names an act it stands on, as its layer's part lists them | pointer: each act named, with the field | wherever one of those fields is present | `mact` for each entry, after its field's name and a space, entries separated by `; `; the words a layer's part writes for an entry of one of its fields are that part's |

A field of the signer's own line (`prev`, §2, and any field a layer's part uses in its place) and a **reference** (`refs`: the field by which an act says "look at this" of an act it does not stand on; waits on Envelopes) are never entries of C5. Whether an act is valid or not valid, the latest, a fork, anchored, or any other answer of a verifier is never a line; a client MAY show the answer beside the line it bears on, in the words of the part that gives it, marked as the verifier's.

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

**Client conformance: matching.** A client that shows an act with its text compares each line the act's bytes give, by the template, with the text's header, line by line, by value (a pointer by the fingerprint it shows, whatever is written beside it; `this text` read as the text's own act id, and `act` and a number as the act that block was matched with): with the block of that act, which is the block whose `kind` is the act's, whose `signer` is the act's or written `to come` (then, whose `for` is the act's), and whose act finds this text by its route; or, for an act with no block, with the block of the nearest act on its route that has one, as its layer's part says. Two wordings say why a line is not compared: **shown, not compared**, where there is nothing to compare it with; and **shown: not a line to compare**, where the line is never compared by rule, whatever the header holds. It shows each line as matching or not matching, and a line the header does not hold, or holds as `to come`, as not in the header. What a client does on a mismatch is its own decision: a good client refuses the act, labels it "not matching" and makes it non-actionable. No verifier can check this: what a client showed a person leaves no act.

**No line.** The template never carries a line for any of these: whom an act is addressed to (`to`); a title, or any name of an act; the payer, or a gift; a referral; any act of Identity, or any of its fields; what an act stands on, as a line of its own (each is an entry of C5); a cMIP's author, its text, or a name of it apart from its fingerprint; any answer of a verifier; what the words mean; a human word for what acts amount to (an offer, a sale, a subscription). What else takes no line in a layer's acts is that layer's part.

**The three verbs.** A **relay** is a server operated by an identity, which relays acts; homes and keepers are relays in particular roles (waits on Envelopes and Identity). An **uploader** lodges an act at a relay; the relay relays it: it takes the act in, passes it on, reads nothing and vouches for nothing; a client fetches it. The core asks of a relay nothing more: accept the lodge, relay the act, let clients fetch it. A relay MAY do more, as a service; the core does not depend on it. Nothing a relay says is trusted unless it is signed (waits on Envelopes). Transport is not specified: how a relay program states what it does, in a language every client reads the same way, is Development's part.

## 8. The warning

**Agreements is not to be used bare.** In the words of Nobody, allegedly: "This version of agreements is not to be used bare. Big warning needs to be placed on it." And: "If agreements it’s always a cMIP". What an agreement does is always a cMIP's answer; Agreements' part offers the sockets from which rule books are drafted, and carries this warning again at its head.

## 9. Open technical parameters

The values these rules depend on and this frame does not fix.

- **The keys of `for` and `text`** (§4), in every act that carries them: the encoding's.
- **The identifier of a relay** (§5, §7), by which Terms name a keeper and an identity its homes: Identity's and Envelopes' parts give it.
- **One document, one fingerprint** (§1): how this document is named once it is a Text act, and whether the whole is one name: Development's part.
