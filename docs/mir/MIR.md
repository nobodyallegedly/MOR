# MIR: MOR Inscribed Rules

*The common frame, second draft: the scribe's sessions F1 and F2, 10 December 2026, read again with the six parts by the closing pass, the scribe's session C1, 12 December 2026, for Nobody, allegedly, and the MOR lead to read. Nothing in it is merged or decided; this head stays until the freeze. Every part is written, and no line rests on a part not yet written. A line marked "to check" says beside the mark what it still needs, and whose that is; a number or a word marked "the codemeister's to confirm" is the scribe's. The document holds rules, and commentary marked *included commentary* (§1): why each line is here, and what was moved out, is in `MIR-companion.md`, which no verifier reads.*

## 1. Purpose

**MOR** (Media Over Relays) is the law where bytes can prove it, and keeps the record where they cannot: what a signature, a hash, or the naming of one act by another proves, every **verifier** (whoever applies these rules to the acts it holds) decides alike; what bytes cannot prove, MOR keeps signed and leaves to the people. Its promise is not "nobody can take unfairly" but "nobody can take unseen". "The record becomes an evidence and accounting layer: it proves who owes what and who lied, and it moves nothing. Its only force is what a proven liar stands to lose."

**The core** is what this document, **the MIR** (MOR Inscribed Rules), holds: this common frame, then one **part** for each of six **layers**, Identity first (§3). The core states the bare minimum. In the words of Nobody, allegedly: "Yes, the core documents should only state the bare minimum. Dubsar can then cook documents that explore how the building blocks can be used. Only the sockets matter, and all that goes with it in terms of answers and format, and…" The core gives the language, and nothing else: how the building blocks are used, every rule of agreeing, and every use of MOR are outside it, in the **cMIPs** (community specifications that plug into the core's sockets, §6), the Modules beneath them (§6), and their own documents.

Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no cMIP or Module may be able to break. A rule that rests on a fact nobody can check becomes an act someone signs, a conformance rule, or nothing.

Once frozen, the core never changes. Nothing in MOR is updated: an act, a specification and the core itself are only published or signed again; every change is a new act.

**Included commentary.** A passage marked *included commentary* is, in the words of Nobody, allegedly, "Commentary aimed at ensuring the core is used properly." And: "It’s not a tutorial on how to use Mor. It’s really only needed where the specs could mislead someone to build a solution there when the protocol already has another way to do it". It makes no rule, and no verifier reads it. All other commentary is outside the MIR.

## 2. The act

- **Act**: any signed object. Every act has an **outside**, the part a relay (§7) can read, a locked **inside**, and a **signature** (Envelopes, §3).
- **One signer.** Every act has exactly one **signer**, an **identity**: the hash of its genesis act, which never changes; its keys sign for it (Identity). Anything that needs two identities is two acts, the second naming the first.
- **Fingerprint**: the identifier the core gives to fixed bytes: a hash, SHA-256, 32 bytes, tagged in the style of BIP-340 so that hashes of different kinds of object are never confused; every tag the core uses begins with `MOR/`. "Named by fingerprint" means referred to by that identifier and nothing else. An act's own fingerprint is its **act id**, computed from its outside; the signature is not part of it, so a signature never changes which act is meant (Envelopes, §3). An act is named by its act id, never by a place.
- **How an act is signed.** The signature signs the act id, under a **scheme** Identity names: a founding scheme by its number, or a signature-scheme specification by fingerprint; the key that signs is bound to the signer's identity chain: by the act's `binding` for every act but an act of that chain, whose key the chain act before it commits; the genesis, which has no chain act before it, is signed by the signing key it declares (Identity, rule 1). A verifier MUST check that the signature is valid for the key it names, and, for an act that carries `binding`, that it names an act of the signer's identity chain that bound that key and counts (Identity). A verifier that does not implement the scheme MUST NOT treat the act as valid: it answers unchecked (§5; Identity).
- **How an act is written.** Every act is encoded in deterministic CBOR, in the one shape Envelopes gives (Envelopes, §3, rule 1). Every map a format defines is closed: a key the format does not list, a required key missing, or a value of another kind than the one written puts the act outside its format, and it is answered **not an act of that layer** (§5); the encoding and its conventions are written once, in Identity's part. Every text field is **canonical text**, one form for every text (Text). Every act names, inside, the **specification** that defines its **type**, by fingerprint, and the type within it (Envelopes, §3). A **specification** (this document, or a **chapter** of it, the frame or one of the six parts, §9; a cMIP, a Module, a unit, a media type, a signature scheme, a relay program, a client) is named by fingerprint: this document by one fingerprint computed from its text, each of its seven chapters by a name computed from its own text in the same way, and an act's `spec` names its chapter; every other specification by the act id of the act of Development that publishes it, whose words are a Text act it names (Development, §3 and rule 26); a changed specification is a new specification, with a new name (Development, rule 4).
- **Public and private.** A **public act** carries the key that opens its inside; a **private act**'s key is delivered to chosen recipients only, and a private act counts only once opened (Envelopes, rules 7 and 10).
- **The signer's line.** Every act other than an act of the signer's identity chain names in `prev` the signer's previous act in its sequence, or none where it starts one, and carries its position and running summary (Identity; Envelopes, rule 13).
- **Knot**: an act's naming of another act by fingerprint in one of its fields. What an act names is what it is read against; knots are read in fields, never in an act's content. An act that names another, directly or through acts that name it, came after it; between two acts of which neither so names the other, no order is shown from the acts alone.
- **Fork**: two acts naming the same predecessor, neither replacing the other. A verifier holding both answers **fork** (§5). What a fork means for the acts of a layer, and what resolves it, is that layer's part.
- **Hints never decide.** A hint written in an act MUST NOT be used for any validity decision (Envelopes, rule 6).
- **Held, or not held.** An act counts for a verifier only once the verifier holds it. An act a verifier does not hold decides nothing: it never becomes a yes, and never a no (§5).

## 3. The six layers, and the direction

The core is six layers, counted from Identity and numbered so wherever a format names a layer: 0 Identity, 1 Text, 2 Envelopes, 3 Money, 4 Agreements, 5 Development. The numbers count the layers; the direction between them is below. Each layer has one part of this document, called by its layer's name; a layer's acts, its rules and its sockets are written there, and nowhere else. In the words of Nobody, allegedly: "Envelopes is the layer, keeps layers to one word. The envelope is the term that describes the actual bytes packet."

Identity is the ground: everything rests on it, and nothing works without it. An act of Identity is checked in Identity alone, by Identity's rules, whatever rests on it.

**The direction.** Text, Envelopes, Money and Agreements stack, in that order, on Identity. Among these four, a layer checks an act by its own rules, by those of the stacked layers below it, and by Identity's, on which everything rests; by nothing above. Of what rests on a layer above, it answers **shown** (§5), naming what it rests on: it establishes that the act names that thing, and no more, and leaves the verdict to the layer that holds the rule. So whether an act made for an agreement counts in that agreement's name is Agreements' to answer (§4); the layer the act is of answers shown, naming the agreement, never valid in that name.

Development is read by every layer, and gives no verdict on another layer's act: a layer may read what Development's part defines, and waits on no verdict of Development's.

**Client conformance.** A **client** is software that holds, shows, signs and sends acts for a person. Every client implements Identity, Text and Envelopes. A client MUST implement every layer that defines an act it acts on, whole; a client that meets an act of a layer it does not implement MUST NOT treat it as valid, and a client that reads a layer and not the layers above it is a complete client of that layer: it shows an act that rests on a layer above as shown, naming what it rests on. A client MUST NOT sign, pay or accept anything whose specification it does not implement (Envelopes, rule 30). A rule that only the signer's own client can honour is marked *client conformance*: no verifier can check it, and the text says so. Such a rule holds only in a client that is not **taken**: controlled by someone other than the person it acts for; the bytes cannot tell.

## 4. The common fields

**`for`.** Any act but an act of Identity MAY carry `for`: the **root** of the agreement it is made for. An **agreement** is what Agreements' part defines: one **Terms** act, the act that states what is agreed, and the acts made within it; its root is the act id of its Terms act. Only agreements are acted for: `for` names an agreement, never a person. No one acts in a person's name: a person's acts are signed by that person's own keys, whatever any Terms say; what looks like acting for a person is an agreement of its own, a **mandate**, built by its cMIP. An act that carries `for` is read as made in that agreement's name; the power by which it does is read from that agreement's own Terms, and from no other act; whether it counts is Agreements' answer, **valid** or **not valid**, naming the cMIP or the Terms it was checked under (§5); the layer the act is of answers **shown**, naming the agreement (§3). In every layer, an act with no `for` is made in its signer's own name only, and MUST NOT later be counted as made for anyone (Agreements, rule 5.6.3). An act of Identity never carries `for` (Identity).

**`text`: the link to a Text act.** A **Text act** is an act of Text, type 0, whose payload carries one canonical text, which any client can show (Text). Every act of Envelopes, Money, Agreements and Development MUST have a way to find its **text**, a Text act: directly, by a field naming it by act id, or through an act it names whose own route reaches one. In his words: "The link is compulsory, how it is delivered, directly or indirectly may vary". Acts of Identity, which are universal on the protocol, and acts of Text, which are text, need none; nor does an encryption key (Envelopes, type 4), an act of Identity's kind (Envelopes, rule 8). The field by which each act type reaches its text is that layer's part: Money's acts by `text`, or through the act they serve, answer or close; Agreements' Terms by `body`, its Statements through `terms`; Envelopes' and Development's acts by a field their parts add (Envelopes, §3; Development, §3, field 9). An act whose route reaches no text is **not valid**, by the rule its part gives the route; where the route runs through an act the verifier does not hold, the answer is **unchecked** (§5).

## 5. The answers

A verifier answers questions; it does not decide disputes. Every answer of the core is one of the words below, and no other: the list is closed; a layer's part says of which of its things each is said, and adds no word of its own. An answer names the rule, the cMIP or the acts it rests on, and states its reason.

- **Shown**: the acts held establish it under the rules; also the one answer a layer gives of what rests on a layer above it (§3), naming what it rests on.
- **Not shown**: the acts held do not establish it. Always given with its reason, among them that an act not held, and named by none held, might establish it.
- **Unchecked**: the verifier lacks something it needs to apply a rule: a cMIP named by fingerprint, an act named in a field that it does not hold, or the answer of a relay a rule names, which cannot be reached. A missing act never becomes a yes, and never a no.
- **Invalid**: an act cannot count as what it claims to be, and the act itself shows it: no act the verifier does not hold could make it count. An invalid act counts for nothing, for anything; it stays readable as an act, and a verifier shows it, with the answer. If an act the verifier does not hold could change the answer, the answer is never invalid.
- **Valid**: the bytes and the rules agree: the act passes the rules its layer's part applies to it, among them, where a socket is asked, the rules of the cMIP in that socket, with the core's guarantees beneath (§6): one check, not two verdicts. **Not valid** is that check's answer where the act does not pass. An answer under a socket names the cMIP it was checked under, or, where the socket is empty, the default the layer's part gives it, with the words "by default"; a default a cMIP gives itself is named "by this cMIP's default", never "by default". Not valid is not invalid.
- **Fork**: two acts naming the same predecessor, neither replacing the other (§2).
- **Not an act of that layer**: bytes that claim a layer's type and fall outside its format (§2), said with the layer's name: not a Money act, not an Agreements act; of a type a cMIP defines, said with the cMIP named. One wording, for every layer and every cMIP.
- Of an agreement, **dissolved** or **not dissolved**; of an obligation under one, **met** or **not met**: Agreements, rule 5.5.3. Of an invoice, **settled** or **not settled**: Money's part says when (Money, rule 15).
- **Disputed**: of an act in an agreement that its maker disowned and another party relied on, and of what rests on it; and of whether an agreement is dissolved, where its ending condition is met and an open obligation under it is disputed. Every such answer names who disowned and who relied: Agreements, rules 5.12.10 and 5.5.3.
- **Qualifiers.** **As shown**: as far as the acts this verifier holds show, naming what the answer rests on, and, where Terms name keepers (relays in a role Agreements' part gives, §7; Agreements, rule 5.8.1), how many of them and which. **As anchored**: given against the anchoring (task 11, §6) the Terms name, and **per anchoring**, with another anchoring named: Agreements, rule 5.8.5. **Relied on, set aside**: Agreements, rule 5.12.6.
- **The rail's four words.** A **rail** is a payment system outside MOR, used through a rail Module whose rule checks the rail's proof (Money, §2 and rule 9). A rail Module's rule answers a proof **valid**, **invalid**, **pending** or **unknown**, with that Module's fingerprint and the trusted party it rests on (Money, rules 9 and 10). They are the Module's words about the proof, kept apart from the core's; what the core answers of the receipt that carries the proof is given in the core's words above.
- Development's draft 12 used, for what a verifier answers, "unknown" and "pending", and in its commentary "scoped"; its part gives its answers in this list's words (Development, §2): its "unknown" is unchecked, and a verification rule's output keeps the words its specification gives it, the rail's four among them. Every part gives its answers in this list's words.

**How any reader answers.** These rules hold for every layer.

1. An answer about what is latest, what else exists, or whether anything came after is given **as shown**, naming what it rests on. A verifier MUST NOT give such an answer as latest or whole without saying what it stands on. No reader proves that nothing came after.
2. For any answer about the world (a deed done, a thing's quality or quantity, an event, a person's presence or absence), a verifier MUST report who stated it.
3. A verifier MUST NOT report value as moved on the strength of any act but a **receipt**, Money's act that brings into MOR a payment that happened on a rail, checked as Money's part says (Money, rules 5, 9 and 11).
4. Where a verifier cannot apply a rule it needs, because it lacks a cMIP named by fingerprint, lacks an act named by fingerprint, or cannot get an answer from a relay a rule names, it MUST answer **unchecked** for every answer that depends on it.
5. A verifier that stops before it has applied a rule answers **unchecked** for what lies beyond where it stopped, and says how far it followed. It MUST NOT answer **not shown** or **invalid** because it stopped.

## 6. Sockets

- **Task**: a question the core hands to a cMIP. Most are asked through a **socket**: a field of an act that names the cMIP that answers it. Every field of an act that names a cMIP as the answer to a question is a socket, and nothing else is: a field that names a relay, a Module or an act is not a socket. Where a task is asked another way (tasks 1, 3, 6 and 11), its row says how. A task says its one question, what the cMIP that answers it accepts, what it produces, and whom it makes you trust; each is stated in the part of the layer that defines it. One cMIP per socket, with its parameters; the same question asked in two fields is two tasks. A socket left empty has the default its layer's part gives it, where it gives one, and otherwise asks nothing; the default is always one of the declared options, never a third rule, and an answer under it says "by default" (§5).
- **cMIP**: a community specification that fills a task: it answers that task's question, for some thing or situation. Anyone may write one. A cMIP is named by its fingerprint, which is its MOR name, and declares every task it fills; a verifier counts a cMIP only for the tasks it declares, a guarantee no cMIP may break (below; Development, rule 8: field 2 of its specification). One cMIP may fill several sockets, of one act or of many; it is then asked each socket's question apart. Many cMIPs may compete for one task; which one an act names is its signer's choice.
- **Module**: a specification under a cMIP, or under a layer's part: a rail, the Module an anchoring names, the code that plays a media type. A Module is a specification: it signs nothing, holds nothing and is paid nothing by itself; the identities acting under it do, and the evidence that a Module was used is signed by a party, never by the Module (Development, rules 9 and 15).
- **Answers with their ground.** Every cMIP and Module gives its answer with its ground; a verifier takes a task's output and uses it where its rules say, and never computes it itself.
- **What no cMIP may break.** Beneath every cMIP, the core keeps: who signed (§2); what names what (§2); a fork (§2); the words and how a reader gives them (§5); that a cMIP counts only for the tasks it declares; that a record which decides someone's status or money counts only together with something that the party it benefits could not have produced alone; that every protection others hold over a party needs that party's signature to change; that no cMIP may answer over a dispute without naming it: a disputed act, and what rests on it, is shown as disputed, with who disowned and who relied, until the contest's cMIP settles it (Agreements, rule 5.12.10; the MOR lead's wording; to check: Nobody, allegedly's to read); and each layer's own guarantees, stated in its part.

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

Tasks 1, 3, 6 and 11 are asked another way than through a socket, each as its row says: task 1 of a claim, by the cMIP a reader adopts; task 3 of a link claim's proof, by the cMIP a reader adopts for the protocol the claim names; task 6 through the rail Module a receipt names, whose field 5 names the payment cMIP; task 11 through the anchoring an act names, whose Module names the anchoring cMIP in its field 5 (Identity, §5; Money, rule 6; Envelopes, §5; Development, rule 9).

**Anchoring** is task 11, Envelopes'. An **anchoring** is named by its Module and that Module's parameters; the anchoring cMIP, which answers task 11, is the one that Module works under (Development, rule 9). An act that names an anchoring is **anchored**: placed against what that Module reads, as the Module's specification says, through that task; what an anchoring is, and what a Module under it accepts and produces, is Envelopes' part.

## 7. The header, and the three verbs

**The header is the client's, never the verifier's.** It is the human translation of the bytes of the few fields a person needs in order to decide, written by a tool into the text an act finds (§4), so that a person can compare an act's lines with that text by eye; no verifier reads it, and no answer of any layer rests on it.

**The test for a line.** A field takes a line only where what is needed in order to decide must have the human translation of its bytes. A line with no byte behind it has no place in the template.

**Which acts.** Every act of Envelopes, Money, Agreements and Development carries header lines; acts of Identity and of Text find no text, and carry none. Which layer an act is of, and so whether it carries lines, a tool reads from the act's inside, field 0, `spec`, the specification that defines its type, for every act. On a list of acts, an act of Identity or of Text is written by its layer's name and then its type's name, as its part names them, in C3's form; the header still gives it no lines.

*Included commentary.* The header translates an act where it creates an obligation, and nothing before it: acts of Identity and of Text carry none by design (the MOR lead's wording; to check: Nobody, allegedly's to read).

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

**`for`'s line.** Every act of the four layers that carries `for` (§4) carries the line A2, `for`, as a common line, in the form Agreements' part gives it (Agreements, §3, "The header lines").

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

**The three verbs.** A **relay** is a server operated by an identity, which relays acts; homes and keepers are relays in particular roles (Identity; Envelopes, rule 26). An **uploader** lodges an act at a relay; the relay relays it: it takes the act in, passes it on, reads nothing and vouches for nothing; a client fetches it. The core asks of a relay nothing more: accept the lodge, relay the act, let clients fetch it. A relay MAY do more, as a service; the core does not depend on it. Nothing a relay says is trusted unless it is signed (Envelopes, rule 25). Transport is not specified: how a relay program states what it does, in a language every client reads the same way, is Development's part (Development, §3, "A relay program").

## 8. The warning

*Included commentary.* **Agreements is not to be used bare.** In the words of Nobody, allegedly: "This version of agreements is not to be used bare. Big warning needs to be placed on it." And: "If agreements it’s always a cMIP". What an agreement does is always a cMIP's answer; Agreements' part offers the sockets from which rule books are drafted, and carries this warning again at its head.

## 9. Open technical parameters

The values these rules depend on and this frame does not fix.

- **The keys of `text`** (§4): each part's, in the field by which it gives an act type its route; for Money's acts, the encoding's (Money, §6). `for` is one field, the same in every act that carries it, Agreements' Terms and Statements included: the inside's key 11 (Envelopes, §3).
- **The identifier of a relay** (§5, §7), by which Terms name a keeper and an identity its homes: Identity's part names a home by its operator's identity (Identity), and Envelopes names every relay so: its operator's identity, and none of its own (Envelopes, rule 26).
- **One root, seven names** (§1, §2): this document is named by one fingerprint, computed from its text, the root; each of its seven chapters by a name computed from its own text by the same recipe, and an act's `spec` names its chapter (Development, rule 26). Their values wait for the frozen text.

## Identity

*Layer 0, the ground. Identity's part, fourth draft: the scribe's sessions I1 to I4, 10 and 11 December 2026, written from Identity's draft 16 (`spec/MIR-identity-draft-16.md`, which stays the record) by three moves and no fourth: what served only what is gone is removed; reasoning, advice, history and every example are in `MIR-companion.md`; the rest is said once, in the frame's words. What Identity's rules decide is draft 16's, save where his decisions of 11 December change it (the companion, 5.11 and 5.12). In this part a bare § names one of its own sections; the frame's are written "the frame, §n". Rules keep draft 16's numbers, so that what the other parts cite stays; a number whose rule is not written is named where it falls. The other parts cite them as "Identity, rule n".*

### 1. Purpose

Identity defines what an identity is, how it is born, how its keys are replaced, where others check it, how others reach it, how it relates to other identities, and how it ends. Every act is signed by an identity (the frame, §2), so every client implements Identity (the frame, §3). An act of Identity is checked in Identity alone (the frame, §3). Every format of Identity is closed (the frame, §2) and none lists `for` or a route to a text: an act of Identity carries neither (the frame, §4).

An identity is the act id of its genesis (the frame, §2), and never changes. Keys sign for it, and are replaced by rotation. Its homes are where anyone holding the identity learns which key signs for it, and where its content and its inbox are found.

Nothing is beneath Identity. It reads Envelopes for the shape of an act and for the running summary (Envelopes, §3). Every rule here is decided from identity chains, home receipts, log summaries and the acts a verifier holds; no rule of Identity needs an act of a layer above.

### 2. Definitions

A word in bold is defined where it first appears, here or in the frame; no word the frame defines is defined again.

**The identity and its keys.**

- **Genesis**: the act that founds an identity. The identity is its act id (the frame, §2).
- **Owner**: whoever holds an identity's keys. *Stated cost:* whoever holds both keys is the owner: an identity taken with both keys can be ended, rotated or linked only by whoever took it, and the core has no act by which the one robbed says so (the MOR lead's wording; to check: Nobody, allegedly's to read).
- **Signing key**: the key that signs an identity's everyday acts. It never adds to the identity chain.
- **Chain key**: a key of a post-quantum scheme, committed in advance by its hash in the identity-chain act before, revealed and used once, to sign a rotation. *Included commentary.* The chain key is single use, and has no place in a client.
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
- **End**: the declaration, of the kind this part defines for it, by which this identity ends on MOR (§4.7).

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

**Signature schemes.** A scheme is a founding number, or the fingerprint of a signature-scheme specification (the frame, §2; Development, §3, "A signature scheme") that defines its key encoding, signature encoding and verification.

| Scheme | Name | Public key | Signature | Used by |
| --- | --- | --- | --- | --- |
| 1 | Schnorr over secp256k1 (BIP-340) | 32 bytes (x-only) | 64 bytes | signing keys |
| 2 | SLH-DSA-SHA2-128s (FIPS 205) | 32 bytes | 7,856 bytes | chain keys |
| 3 | SLH-DSA-SHA2-128f (FIPS 205) | 32 bytes | 17,088 bytes | chain keys |
| hash | as the specification defines | as defined | as defined | either, as the specification says |

In a signature, a signing key or a chain-key commitment, the scheme is written as the unsigned integer 1, 2 or 3, or as a 32-byte fingerprint; any other value makes the act invalid. A key or a signature of a founding scheme whose length is not the one in the table makes the act invalid. An act's signature always signs the 32-byte act id; a signature a format carries inside a payload signs what that format says. SLH-DSA signatures are pure FIPS 205 signatures (no pre-hash) with the context string `MOR`, its three ASCII bytes. Both SLH-DSA variants are allowed; the owner's client chooses. A verifier that does not implement a scheme answers **unchecked** for the act, never valid (rule 9). A rotation's own validity never depends on the scheme of the signing key it installs.

**Chain key commitment.** A chain key is committed as `tagged_hash("MOR/safety", scheme || key)`, where `scheme` is the one-byte number or the 32-byte fingerprint, and `key` the public key.

**The specification an act names.** Every act names, inside, the specification that defines its type (the frame, §2). For the acts below it is written `IDENTITY`: this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text.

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

**Proofs, as a verifier is handed them.** Proofs are not acts. How a client asks a home for them is transport's, which is not specified (the frame, §7; Development, §3, "A relay program"); what a verifier checks of a proof it is handed, in this encoding, is the core's:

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
2. `binding` names an act of the signer's identity chain, the genesis or a rotation, that counts, and the key in the signature equals the signing key that act set. Where the key in the signature is not the key that act set, the act is invalid. Where that act is a rotation that does not count yet (rule 28), the act is **unchecked**, naming the rotation and the home receipts lacking, until that rotation counts; where that rotation can no longer count, the binding names no act that counts and the act is **not valid**, save where an escape abandons that rotation (§4.10): an act bound to a rotation an escape abandons is answered as rule 34 answers an act outside a rotation's kept ancestry: not valid. Where the verifier does not hold the act the binding names, the act is unchecked. Where the binding names the rotation that carries an end that counts, or a rotation after it, the act is **not valid**, naming §4.7 and the rotation that carries the end, unless this check shows it invalid.
3. If a later rotation of the signer counts, the act's answer follows rules 33 to 35. A rotation applies only to acts signed with the key it replaces.

#### 4.3 Everyday acts: routes, names and links

Rules 10 and 11 are not written (the companion, 5.11).

**Rule 12. Anyone can find anyone.** Any two identities can find each other without already sharing a relay: an identity's home is known from its declaration, anyone can query the home, where its client speaks the home's transport (§6, "How a home is queried"), and the home serves the routes, which may include an inbox. An act counts for a verifier only once the verifier holds it (the frame, §2); nothing forces propagation, and delivery is the signer's interest (Envelopes, §4.7).

**Rule 13. A stolen signing key and the inbox.** *Stated cost:* a thief holding the signing key can redirect the inbox route until the owner rotates, as with the encryption key (Envelopes, §4.12) and the flow (Money, §4.1). Deliveries made into that window go where the thief pointed; the rotation leaves the thief's routes act not valid, and the sender re-delivers.

**Rule 14. A link needs both sides.** A link counts only when both sides have signed: the claim and a confirmation, in MOR or through a proof from the other protocol. A claim without a confirmation is not a link, and clients MUST NOT display it as a link, wherever they show it.

**Rule 15. Either side may end a link.** Either side MAY end a link alone. The ending applies to every act that names the termination, directly or through acts that name it; it does not erase that the link existed.

**Rule 16. A link gives no authority.** A link gives no authority.

**Rule 17. Private links.** Every act of Identity is a public act, except a link's claim, confirmation and termination (types 6 to 8), which MAY be private, as Envelopes defines a private act (Envelopes, §4.3), their key delivered only to whoever should see them. Copies of a private link MUST be encrypted separately, so that stored copies cannot be matched to each other. For a private link act:

- It counts only if its sealed form is published at the homes its signer's chain names at the link act's binding (its place in that chain); a later move of homes does not undo it. An owner who holds back one half delays the link, which counts only once both are published (rule 14).
- What a verifier found at those homes is an input like its own attempts: a link gives no authority (rule 16), so a link never decides anything binding, and its standing from one verifier's fetch is never needed for anything that does.
- A link nobody can fetch from those homes is unchecked, never invalid.
- A link its signer's rotation left out is not valid whether or not it was fetched: the rotation is read first.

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
4. If audit is required: an inclusion proof shows the home receipt at its log position under a log summary of the home carrying at least the required number of valid cosignatures from the declared auditors. Otherwise the home receipt does not count. Where the position is a fork of two rotations revealing the same chain key, each is checked under the audit requirement in effect before the position; a rotation alone at its position is checked under the requirement it declares, or, if it declares none, the one in effect before it.
5. A home receipt is an everyday act of the home's operator (check 2), and the operator's later rotations apply to it as rule 34 applies them to any act of the operator's, with two exceptions. First, no rotation of the operator can make not valid a home receipt under a cosigned log summary. Second, a home receipt that counted toward the home rule at a position (the rotation it names counted there by it, the operator's later rotations left aside) keeps counting there, whatever the operator's later rotation keeps, disowns or, by an escape, abandons: it stays **valid**, every answer naming this check. Every other home receipt outside the kept ancestry of the operator's later rotation that counts is not valid.

A self-hosted home signs no home receipts: the rotation the identity itself serves stands in for one (§4.5, "Which rotation counts").

**Resolving an operator.** To check a home receipt, a verifier needs the operator's identity chain, which it obtains from the operator's own homes, like any identity's. A self-hosted identity is resolved from its own home, on its own signatures. When resolving operators leads back to an identity already being resolved, the verifier accepts that identity's chain on its own signatures, as for a self-hosted identity.

**A home's address.** An address hint is where the home can be reached. It is not checked: the operator's identity is what counts, and the operator announces a new address through its own routes, so a home can move servers without any owner rotating. A home is named by its operator's identity; a relay has none of its own (the frame, §7, §9). A null operator means self-hosting: the identity runs its own home. Several null entries count as one operator, the identity itself; an identity naming its own act id as operator in a rotation is the same as a null entry.

#### 4.5 A rotation as it usually runs

**Rule 26. Why an owner rotates is the owner's business.** The protocol does not restrict why an owner rotates.

**Rule 27. A valid rotation.** A rotation is valid only if it names as its predecessor the identity-chain act at its own position minus one; the hash of the revealed chain key equals the hash committed by that predecessor; its signature is valid under the revealed key; and it commits the hash of a next chain key.

**Rule 28. A rotation counts once the homes receipt it.** A rotation counts once home receipts from the homes required by the home rule show they hold it. Until then it does not count: it, and every act bound to its new key, are **unchecked**, naming the home receipts lacking. Home receipts are proof, not permission: a home that holds a valid rotation cannot withhold its home receipt without breaking rule 20. A self-hosted identity's rotation counts on the rotation alone.

**Rule 29. One chain key, one rotation.** *Client conformance.* A client MUST submit the exact same rotation bytes to every home, including when resubmitting after a refusal, and MUST NOT sign a second, different rotation with the same chain key. Two exceptions, each allowed once:

- after a homeless rotation is made not valid by an objection, the owner MAY sign one normal rotation with the same chain key;
- after a normal rotation is refused by the homes that count, or the position is a fork of two rotations revealing the same chain key, wherever they were served (at a self-hosted home, rule 4; where one home's conflicting home receipts leave the other homes short of the rule, rule 44; or where competing rotations each miss the home rule, rule 40), the owner MAY sign one endorsed homeless rotation (an escape) with the same chain key, whose endorsement lists the refused rotation as abandoned, or, at a fork, both rotations.

"Each allowed once" no verifier can check; it is a client and Module rule, and the air-gapped chain key Module enforces it. *Client conformance:* that Module signs the escape for a fork only on presentation of the competing rotation, which it checks offline under the chain key that rotation revealed: its signature verifies, its previous act is the same as that of the rotation the Module signed, and it is not the rotation the Module signed. The online side's word alone does not open it. A refusal by the homes that count stays unprovable from bytes: the Module tells the human what it is asked to sign, and why, before signing. *Client conformance:* so it does for a rotation that carries an end (§4.7), a closure (rule 50) or a change of homes.

A rotation that fails the rotation checks was never a rotation: it can count nowhere, so the owner MAY sign again with the same chain key, and that signature is no second rotation under this rule. *Client conformance:* the air-gapped chain key Module accepts as showing that a rotation it signed was invalid only bytes: the identity chain from genesis to the rotation's predecessor, against which the Module runs the rotation checks on the rotation it signed, offline, itself. The online side's word alone opens no exception.

**Rule 30. First held wins, at each home.** A home that holds a valid rotation MUST reject any other rotation revealing the same chain key. The first valid rotation a home holds wins at that home, and its home receipt fixes that order.

**Rule 31. Declarations ride on the chain key.** An entry in the declarations slot is valid only in a genesis or in a rotation that counts. The latest such entry of each kind counts; a null value removes the kind. The layers' parts and cMIPs' specifications define the kinds and what they mean.

**Rule 32. Keep the two keys apart, and back both up.** *Client conformance.* A client keeps the signing key, and a separate key Module the chain key, which has no place in a client. They SHOULD come from separate seeds, on separate devices where possible, and both seeds, with the owner's own identity-chain acts from the genesis on, which a new home needs to check a rotation (rule 18), SHOULD be backed up.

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

**A fork of the identity chain.** Two rotations at one position are a **fork** of the chain (the frame, §2). The home rule resolves it: where one counts, the fork is resolved, and the other, though it passes the rotation checks, is **not valid**, naming the rotation that counts; a client shows it so. The acts bound to it are checked against the chain the rotation that counts leaves: they fail everyday check 2, their binding naming no act that counts, and are not valid, save the acts bound to a rotation an escape abandons, which everyday check 2 answers as rule 34 does. Where none counts, the fork stands (rules 40 and 44; rule 4), and is resolved as §4.8 says, or by the escape (§4.10).

**What stops a chain.** Resolving an identity chain gives the act that counts at each position and the reason the chain stops, which a verifier states with its answer, one of eight: **no genesis** (no genesis is held); **the genesis unchecked** (the genesis is signed under a scheme the verifier lacks, and no check it can apply fails); **the genesis invalid** (the genesis fails its checks); **an end** (the rotation that counts at the position before carries an end that counts: §4.7, naming that rotation); **the end of what is held** (nothing that can count is held for the next position); **none counts yet** (acts that can count are held for the next position, and none counts yet: the home receipts lacking); **a fork** (the next position is a fork none resolves); or **evidence that cannot be checked** (whether one counts there cannot be told: evidence the verifier cannot check, a home receipt, objection, absence statement or cosignature whose signer's chain it cannot resolve, would, taken as valid and taken as absent, change which rotation counts there or whether one does; evidence that does not count yet and would so change it makes the reason "none counts yet" instead: §4.6, "A verifier that cannot tell"). Two verifiers holding the same acts and evidence, and having made the same attempts to reach homes (§4.6), state the same reason.

Where more than one reason fits, the verifier states the first that fits, in this order. Before the first position:

1. no genesis;
2. the genesis unchecked;
3. the genesis invalid.

At a position:

1. an end;
2. the end of what is held;
3. a fork of two or more homeless rotations there that are final;
4. evidence that cannot be checked;
5. a fork under the home rule (rules 40 and 44, and rule 4's two rotations served at a self-hosted identity), or of homeless rotations there that are still provisional;
6. none counts yet.

#### 4.6 What a rotation keeps

Each rotation applies only to the acts signed with the key it replaces, except an escape endorsement naming that rotation, to which it never applies. For such an act:

**Rule 33. Kept acts stay valid.** If it lies within the rotation's kept ancestry and is not disowned, it is **valid**, however old.

**Rule 34. Acts left out or disowned are not valid.** If it lies outside the kept ancestry, or within it but disowned, it is **not valid**, every answer about it naming this rule and the rotation. Later acts in the line stay valid: their validity rests on being inside the kept ancestry, not on a disowned act's.

**Evidence counts only while its signer's chain keeps it.** An act of another identity that a rule reads as evidence (a home receipt, an objection, an absence statement, a cosignature) counts only while its signer's chain keeps it valid. One its signer's rotation left out or disowned, or bound to a rotation its signer's escape abandons, is shown and decides nothing, save a home receipt that counted toward the home rule (home receipt check 5).

**Rule 35. Sequences a rotation does not name.** An act signed with the old key in a sequence the rotation does not name is outside the kept ancestry. A disowned hash that is not in the kept ancestry has no effect. *Client conformance.* Clients SHOULD track every sequence the owner has started, on any device, and warn before a rotation that omits one.

**Every verifier gives the same answer; nothing binding rests on one's own attempts.** These rules are part of validity and MUST give the same answer to every conforming verifier holding the same identity chain, the same acts of the signer's sequences up to the kept tips, inclusion proofs and content keys, having made the same attempts to reach homes, and having found the same acts at the signer's homes (rule 17). An answer that rests on the verifier's own failed attempts to reach a home is given **as shown**, naming the attempt (§4.11, "Re-homed without audit"); reading and following the identity MAY rest on it, and nothing else MAY: for every other purpose the answer is **unchecked**, until it no longer rests on the verifier's own attempts.

**A verifier that cannot tell.** A verifier that holds the acts a rule needs answers as the rule says. One that does not (an act below a kept tip whose line it cannot rebuild, a chain it cannot resolve) answers **unchecked**, never valid or not valid or invalid, unless a rule it can apply shows the act invalid. Not valid under rule 34 needs the line of every kept tip of the rotation rebuilt, and the act in the kept ancestry of none of them. Invalid is only for a rule the verifier can apply and sees fail. An act the verifier does not hold is unchecked to it; a rotation built on a rotation it does not hold, and every act bound to it, is unchecked; and where an objection that would make a homeless rotation not valid is itself unchecked, whether that rotation counts cannot be told either, and the position is unchecked.

Rule 36 is not written (the companion, 5.11).

#### 4.7 The end

Rules 37 to 39 are not written (the companion, 5.11).

**The end.** An end is a declaration (rule 31) under this part, `IDENTITY`, of kind 0, carried by a rotation, so made by the chain key: this identity ends on MOR. Its value is `true`, or a `protocol-id` (§3) naming where the holder continues: a protocol other than MOR, and an identifier there. An end whose `protocol-id` names MOR (its protocol `mor`) is **not valid**, naming this section: the rotation that carries it counts by its own checks, and the identity does not end by it. An end of any other value is **invalid**, naming this section. A genesis carrying an end is invalid.

**One way.** An end counts once the rotation that carries it counts (rules 28 and 31). From then on, nothing the identity signs after it counts: a rotation at a later position of its chain, and every act whose binding names the rotation that carries the end or a later rotation, is **not valid**, every answer naming this section and the rotation that carries the end ("Which rotation counts", 6; everyday check 2). No later rotation revives it. What that rotation keeps is read as every rotation's is: an act signed with the key it replaces is valid within its kept ancestry (rule 33), and not valid outside it or disowned (rule 34).

An end gives no authority, and moves nothing. Its pointer is the holder's own claim, made by the chain key, and shows nothing of the other side: a link confirmed while the identity was alive is what shows both sides (rule 14). In his words: "That’s all that MOR1 sees, plus a pointer to the other protocol."

*Included commentary.* An end is not the way to say where else the holder is while the identity lives: that is a link (rule 14). Nor is it a way to pass anything to another person, or out of an agreement: passing anything between people on MOR is an agreement's business, and what the identity owes in agreements stays standing after its end. What it is owed stays owed, and is met only as the agreement's words say.

#### 4.8 Competing rotations and several homes

**Rule 40. The home rule decides between competing rotations.** A declared home rule decides which rotation counts when homes disagree. Both declared forms ensure that at most one of two competing rotations can ever count. If none meets the rule, the position is a fork until one does; no rotation counts meanwhile.

**Rule 41. With no declared rule, the default.** With several homes and no declared rule, the default of rule 2 applies.

**Rule 42. A rule changed in a fork waits.** A rule changed in a rotation of a standing fork takes effect only once the fork is resolved, and an act bound to such a rotation is **unchecked**, naming the fork, until the fork is resolved, by settlement or by the escape (rule 29's second exception); it is then checked as everyday check 2 says. An invalid rotation never counts.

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

**Rule 52. Auditors for a single home.** *Client conformance.* Clients SHOULD recommend declared auditors to owners with a single home. *Stated cost:* an owner who kept the chain key, lost the signing key, and whose only home vanished without a closure, with no auditors declared, can re-home, and nothing binding may rest on the result, for good (§4.11, "Re-homed without audit") (the MOR lead's wording; to check: Nobody, allegedly's to read).

**The homeless procedure.** A homeless rotation at position n counts only if all of the following hold:

1. It is a valid rotation with the homeless flag, and it declares a new set of homes.
2. No rotation at position n counts under the old home rule. A rotation that does, whenever its home receipts appear, beats the homeless rotation.
3. No valid objection naming it exists from any home of the old set, except a home proven dishonest for that identity at an earlier position.
4. Enough old homes are gone that the old rule can no longer be met: the single or authoritative home, or homes of more than (number of distinct operators minus threshold) operators under a threshold. A home counts as gone when: a rotation of its operator that counts declares closure; or the identity requires audit, and at least the required number of its declared auditors have signed absence statements naming the rotation and that home; or the identity does not require audit, and the verifier itself has tried and failed to reach the home. The audit requirement and the auditors here are those in effect before the homeless rotation, while the old homes served, never the ones it declares. A self-hosted home is never gone: the owner is the home, and re-homes by serving a rotation from anywhere.
5. Home receipts from the new homes meet the new home rule, checked under the audit requirement this rotation declares or inherits.

§4.10 says when steps 3 and 4 do not apply (escape with both keys); §4.11 says when a homeless rotation becomes final, and when it never does by the next rotation.

**The objection and absence statement checks.**

1. Each is valid as an everyday act of the home's operator or the auditor, and counts only while its signer's chain keeps it valid: one its signer's rotation left out is shown, undoes nothing and proves nothing gone.
2. An objection counts only from a home in the old home set of the identity it names, and not from a home whose operator's counting rotation has declared closure. An absence statement counts only from an auditor that identity declares.

Because nobody can know an act id before the act exists, an objection naming a homeless rotation shows the home was alive after that rotation was made, and an absence statement shows the auditor looked for the home after it was made.

#### 4.10 Escape with both keys

**Rule 53. Both keys always get out.** A homeless rotation endorsed with the owner's current signing key cannot be made not valid by an objection. An owner holding both keys can always leave homes that refuse them.

**Escape with both keys.** A homeless rotation that has a valid escape endorsement counts without steps 3 and 4 of the homeless procedure: objections do not undo it, and the old homes need not be gone. Steps 1, 2 and 5 still apply, so a rotation that counts under the old home rule at the same position still beats it, except a rotation the endorsement lists as abandoned. It is also the way out of a fork of two rotations under one chain key, at a self-hosted home (rule 4), where one home's conflict leaves the others short of the rule (rule 44), or where competing rotations each miss the home rule (rule 40): the endorsement lists both as abandoned, and the Module signs it only on the competing rotation's bytes (rule 29).

**The escape endorsement.** An escape endorsement names a homeless rotation in `objects`. Its payload may list, under key 0, earlier rotations at the same position that the owner abandons; an **abandoned** rotation can never count afterwards, and the acts bound to it are checked as everyday check 2 says. It is signed by the owner's current signing key: the one bound by the identity-chain act just before the homeless rotation, which its `binding` names. A homeless rotation with an endorsement carries both of the owner's keys: the chain key in the rotation, the signing key in the endorsement. The rotation it endorses never applies to an escape endorsement (rules 33 to 35): the endorsement cannot lie in that rotation's kept ancestry, since it names the rotation and so is made after it.

#### 4.11 Finality

**Finality.** A homeless rotation at position n is final once a rotation at position n plus one counts under the home rule the homeless rotation declared, unless it counts only through the verifier's own failed attempt (below). After that, no objection can make it not valid. Until then it is provisional. Finality never reaches past step 2 of the homeless procedure: a rotation that counts under the old home rule at the same position beats the homeless rotation, final or not (rule 54).

**Rule 54. The old homes' rotation always wins.** A rotation that counts under the old home rule always beats a homeless rotation at the same position, even one made final by the next rotation.

**Re-homed without audit.** A homeless rotation that counts only through the verifier's own failed attempt (the last case of step 4) MUST be answered **as shown**, naming the attempt, and nothing binding may rely on it, as §4.6 says ("Every verifier gives the same answer"): for every purpose but reading and following the identity and its everyday acts, the answer is **unchecked**. It is never made final by the next rotation: steps 2 and 3 keep applying, so a valid objection from a home of the old set undoes it whenever it surfaces, and with it every rotation built on it. The latest act that counts is then the one at position n minus one. Such a rotation is not valid, with every rotation built on it; the acts bound to them fail everyday check 2 and are not valid while it stands. Should the objection later lose its validity (its signer's rotation disowning it), the position is checked anew, and the acts bound to it with it. It is final like any other homeless rotation only once it counts through something other than the verifier's attempt: a closure by the old home's operator (step 4, first case), or an escape endorsement (§4.10).

**Rule 55. Re-homed without audit is never final by the next rotation.** A homeless rotation that counts only through the verifier's own failed attempt to reach an old home is never made final by the next rotation: a valid objection makes it not valid, and every rotation built on it, whenever the objection surfaces.

#### 4.12 Audit

**Rule 56. Audit is the owner's choice.** An identity MAY require audited home receipts, declaring its auditors and how many cosignatures a log summary needs. The requirement is declared in a genesis or a rotation, so only the chain key can change it. Auditing is never compulsory. Home receipts for a rotation are checked under the requirement that rotation declares, or inherits if it declares none, so an owner can always drop or replace auditors who have stopped cosigning; at a position that is a fork of two rotations revealing the same chain key, under the requirement in effect before the position (home receipt check 4). An auditor is any identity the owner declares; it need run no relay.

**Log summaries and audits.**

1. A home MUST NOT sign two log summaries of which neither extends the other. Two such summaries carry no verdict on any home receipt: auditors MUST NOT cosign further summaries of that home, and clients SHOULD flag the home to its owners. Home receipts already under a cosigned summary stay protected; the rest are checked as before.
2. An auditor MUST check a consistency proof from the last summary of that home it cosigned before cosigning a new one, and MUST NOT cosign two summaries of the same home of which neither extends the other.
3. A cosignature counts only if its signer is declared as an auditor by the identity whose home receipt is being checked, and only while its signer's chain keeps it valid: one the auditor's rotation left out protects no home receipt.

**Inclusion proofs travel.** Proofs are not acts: a home serves them on request, alongside the summary, and anyone may carry them, since each is checked against a signed summary. *Client conformance.* An owner's client SHOULD keep the inclusion proofs of its own home receipts under cosigned summaries, and hand them to its new homes when it re-homes. How often homes publish summaries, and which homes audit which, is left to the homes and the market. The core defines only the acts, and the yes-or-no checks.

### 5. The tasks handed to cMIPs

Identity's tasks are 1, 2 and 3 of the one numbering (the frame, §6). Task 2 is asked through a socket, a name's field 1; tasks 1 and 3 are asked another way, each as its row says (the frame, §6).

| # | Task | Its one question | Accepts | Produces | Whom it makes you trust |
| --- | --- | --- | --- | --- | --- |
| 1 | Identity proofs and credentials (no field of an act names its cMIP: it is asked of a claim by the cMIP a reader adopts, Development, rule 11) | Does this claim about this identity hold? | an identity and a claim | the cMIP's answer about the claim (valid, invalid, pending or unknown: the cMIP's words about the claim, kept apart from the core's, as the frame keeps the rail's), with the fingerprint of the Module that computed it | the Module named, and whoever stands behind the claim |
| 2 | Naming (Name, field 1) | Which identity does this name resolve to, and what names does this identity have? | a name, or an identity | an identity, or the identity's names; a name resolves only if the identity signs it (type 4, "Which value counts", 3) | the naming cMIP named in the name act |
| 3 | Outside link proofs (Link claim, field 1, the proof: asked by the cMIP a reader adopts for the protocol field 0 names) | Did the account named on the other protocol sign this claim's act id? | a link claim and its proof, for the protocol the cMIP is for | the cMIP's answer about the proof (valid, invalid or unknown: the cMIP's words, kept apart as above) | the other protocol, and the cMIP's reading of it; one cMIP per protocol, and clients opt in to the protocols they support |

Key storage, backup and recovery are Modules built on this vocabulary; they need no task because they create no act the core must read. Signature-scheme specifications are published as Development says (Development, §3, "A signature scheme"); a new signing-key scheme is adopted by clients implementing it (Development, rule 11), and installed by rotation.

### 6. Open technical parameters

The values these rules depend on and this part does not fix.

- **The specification an act of Identity names** (`IDENTITY`, §3): this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text.
- **A shorter proof that an act lies within a kept ancestry** than rebuilding the line (the running summary's peaks and a path): not in this draft, and to be written before the freeze: without it, a rotation makes earlier acts unchecked to a reader who cannot rebuild the line. A verifier that cannot rebuild a kept line answers unchecked, never not valid; such a proof can follow without changing any act (to check: the codemeister's to write, in a session of its own).
- **How a home is queried**: the requests and answers for an identity's chain, its home receipts, routes, names, public links, log summaries and proofs: transport's, which is not specified (the frame, §7; Development, §3, "A relay program"). The core fixes only what a verifier checks of what it is handed: the acts, and the proofs in the encoding §3 gives.
- **Length bounds**: none beyond the formats'; homes and relays set their own.

## Text

*Layer 1. Text's part, first draft: the scribe's session T1, 11 December 2026, written from Text's draft 11 (`spec/MIR-text-draft-11.md`, which stays the record) by three moves and no fourth: what served only what is gone is removed; the reasoning, every example and the scenarios are in `MIR-companion.md`; the rest is said once, in the frame's words. What Text's rules decide is draft 11's. In this part a bare § names one of its own sections; the frame's are written "the frame, §n", Identity's "Identity, §n". Rules keep draft 11's numbers, so that what the other parts cite stays; rule 14 stands beside the act it describes, as in draft 11. The other parts cite them as "Text, rule n".*

### 1. Purpose

Text is the only native media of MOR, because the protocol itself speaks in text: the words of Terms, names, messages. This part defines two things: canonical text (the frame, §2), the one form every piece of text takes inside any act, so that the same words always give the same bytes, and therefore the same hash; and the Text act (the frame, §4), a plain message every client can read: whatever cMIPs two clients use, their users can always exchange text. It hands one task to cMIPs, the text format (task 4, §5).

Text reads Identity for signers, for the encoding and for the conventions of every format (Identity, §3), and Envelopes for the shape of an act (Envelopes, §3). Every client implements Text (the frame, §3). A Text act is checked by this part's rules and by Identity's (the frame, §3); no rule here needs an act of a layer above. Every act of Envelopes, Money, Agreements and Development links to a Text act, directly or indirectly (the frame, §4); a Text act itself finds no text and carries no header line (the frame, §4 and §7). A Text act MAY carry `for` (the frame, §4): Text reads nothing in it, and answers shown, naming the agreement (the frame, §3).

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
- **Fork**: none of this part's: a Text act carries no `objects`, so it belongs to no chain this part defines (rule 14). Two Text acts naming one `prev` are a matter of the signer's sequence, which Identity checks (Identity, §2 and §4.6; Envelopes, §4.4); this part says nothing of them.

### 3. The data each act carries

Encoding, formats, hashes, "Written for people" and the envelope are written once, in Identity's part (Identity, §3; the frame, §2); this part uses no tag of its own. Every act of Text names, inside, the specification that defines its type (the frame, §2), written here `TEXT`: this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text.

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

**Rule 1. Every text field is canonical.** Every text field of every act MUST be canonical text. An act with a text field that is not canonical is **invalid**. For a private act, only those who hold its key can check this, and they MUST before counting it (a private act counts only once opened: the frame, §2). This holds whatever else in the act the verifier cannot read: an act of a specification the verifier does not implement, carrying a text field that is not canonical, is invalid, not unchecked (the frame, §5: the act itself shows it).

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

**Rule 2. The client normalizes for the user.** *Client conformance.* A client composing text SHOULD normalize it for the user: convert line breaks to LF, apply NFC, remove trailing spaces and a final line break, remove U+FEFF, replace each TAB with spaces, and remove other control characters and noncharacters, telling the user when it removed something visible, so users never see a rejection for invisible reasons.

**Rule 5. Warnings, not rules.** A client SHOULD warn about lookalike characters (letters from different scripts that look the same) and about invisible characters that can make text display differently from its bytes: the zero-width space (U+200B), the bidirectional marks (U+061C, U+200E, U+200F) and the format characters: every character of the pinned Unicode version whose general category is Cf (format) or whose property is Bidi_Control or Default_Ignorable_Code_Point. These are client warnings, not validity rules: text in every script, mixed as people need, stays valid. The zero-width joiner (U+200D) and non-joiner (U+200C) are needed by emoji sequences and several scripts, and are never warned about for their presence alone.

**Rule 6. What you sign is what you saw.** *Client conformance.* Before any act is signed, a client MUST be able to show all of its text as plain text, character for character, and SHOULD show it that way by default for Terms and the acts made within an agreement, the Statements (Agreements, §2). Before signing Terms or an assent to them (Agreements), a client MUST show every bidirectional control of the words their route finds (Agreements, 5.2.2) visibly, as an escape, in that plain-text view, so that no clause can display in an order different from its bytes (the MOR lead's reading of draft 11's rule; to check: Nobody, allegedly's to read). What you sign is what you saw. No verifier can check it (the frame, §3).

### 5. The task handed to cMIPs

Text's task is 4 of the one numbering (the frame, §6): the field of a Text act that names a cMIP by fingerprint, its payload's field 1.

| # | Task | Its one question | Accepts | Produces | Whom it makes you trust |
| --- | --- | --- | --- | --- | --- |
| 4 | Text format | How is this text displayed? | a canonical text | a rendering for display, within the bound below | the text format named, for how the text looks and for nothing it says: the plain text is always available (rules 3 and 4) |

**What a text format may and may not hide.** A text format must accept every canonical text. It may change how text looks, but it may hide only its own markup: the characters its specification declares as markup, in the positions it declares them, and nothing else; and whatever its declaration says, it never hides a letter, a digit or a combining mark (general categories L, N and M), a currency sign (Sc), a mathematical sign (Sm) next to a digit, the percent, per-mille and per-ten-thousand signs (U+0025, U+066A, U+FE6A, U+FF05, U+2030, U+0609, U+2031), a character between two digits, a plus or minus sign (U+002B, U+002D, U+2212, and the dash-like minus signs U+2010, U+2011, U+2012, U+2013, U+2796, U+FE63, U+FF0D) directly before a digit or a currency sign or directly after a digit, any run of hidden characters between two digits (a line break that ends a block excepted, since a new block is shown, not hidden), emphasis or code markup between two digits, a full stop or comma directly before a digit, a bracket directly around an amount, a space or apostrophe between two letters, or a question or exclamation mark: these are the **floor**, what no declaration can make hideable. A text format's declaration says which of its hidden characters end a block; where the floor forbids hiding a markup character, the text format shows it as text rather than refusing the document; it must never add text that is not in the bytes. It shows the characters it does not hide in the order of the bytes, and it never makes one of them invisible or unreadable by styling: no colour, size or position hides one. Plain display is always the fallback, and before signing, the plain text is always available (rule 6). *Client conformance:* a client implementing a text format checks its rendering against this bound; no verifier can.

### 6. Open technical parameters

The values these rules depend on and this part does not fix.

- **The specification an act of Text names** (`TEXT`, §3): this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text.
- **Length bounds**: none beyond the format's; relays set their own.

## Envelopes

*Layer 2. Envelopes' part, first draft: the scribe's session E1, 11 December 2026, written from Envelopes' draft 12 (`spec/MIR-envelopes-draft-12.md`, which stays the record) by three moves and one addition: what served only what is gone is removed; the reasoning, every example and the scenarios are in `MIR-companion.md`, and the commentary aimed at ensuring the core is used properly stays here, marked *included commentary* (the frame, §1); the rest is said once, in the frame's words; and the field by which an act of this part finds its text is given its form (the frame, §4). What Envelopes' rules decide is draft 12's. In this part a bare § names one of its own sections; the frame's are written "the frame, §n", Identity's "Identity, §n" or "Identity, rule n", Text's "Text, rule n". Rules keep draft 12's numbers, so that what the other parts cite stays; a number whose rule is not written is named where it falls. The other parts cite them as "Envelopes, rule n".*

### 1. Purpose

Envelopes is the shape every act is written in (the frame, §2): the outside a relay reads and the locked inside; how an inside is locked, and how its key is made public or delivered privately; the signer's line and the chains of objects; references; media and the bake; what a relay does by rule; what a client does with an act whose specification it does not implement; and the field by which an act of this part finds its text (the frame, §4). It hands two tasks to cMIPs: media interpretation (task 5) and anchoring (task 11), §5.

Envelopes reads Identity for signers, keys and bindings, for the encoding and the conventions of every format (Identity, §3), for sequences and kept tips (Identity, §2 and §4.6) and for the routes by which an identity is reached (Identity, §4.3); and Text for canonical text in every text field (Text, rule 1). Every client implements Envelopes (the frame, §3). An act of Envelopes is checked by this part's rules, by Text's and by Identity's (the frame, §3); no rule here needs an act of a layer above. Every act of Envelopes finds its text as §3 says. An act of Envelopes MAY carry `for` (the frame, §4): Envelopes reads nothing in it, and answers shown, naming the agreement (the frame, §3).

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
- **Media type**: the cMIP a bake names in its field 0, which answers task 5, what its bytes show or play: a cMIP, kind 0, whose field 2 declares task 5 (Development, §3); the code that plays them is a Module under it (the frame, §6).

**Relays.** A relay, an uploader and the three verbs are the frame's (§7); a home and the routes, an inbox among them, are Identity's (§2); a keeper is a relay in a role Agreements' part gives (the frame, §5 and §7; Agreements, rule 5.8.1). A relay is named by its operator's identity, and has no identifier of its own (rule 26; Identity, §4.4).

**The answers.** Envelopes answers in the frame's words and no other (the frame, §5). Of what each is said here:

- **Invalid**: an act that fails a check its own bytes fix: its locked bytes do not hash to the locked hash, or its opened inside does not match the inside commitment (rule 3); a text field that is not canonical (rule 5; Text, rule 1); a public act whose content key does not open its inside (rule 7); an act of Identity, or an encryption key, that is private, save a private link (rule 8); an everyday act with no `prev`, or with two entries in it (rule 13); an encryption key of version 0, of version 1 carrying field 1 or of a later version without it, or an X-Wing key of another length than its scheme's (§3). Where a rule the verifier can apply shows an act invalid, that is the answer, whatever else in the act the verifier cannot read (the frame, §5): an act of a specification the verifier does not implement, carrying a text field that is not canonical, is invalid, not unchecked (Text, rule 1). Draft 12 said this as "invalid beats unknown".
- **Not an Envelopes act**: bytes that do not decode as deterministic CBOR in the shape of §3 (an unlisted key, outside or inside, among them) or that nest deeper than the encoding allows (rules 1 and 2; Identity, §3); and bytes claiming a type of this part that fall outside its formats: a type this part does not define (2, 3 and 5 among them), a payload not in the form §3 gives, a bake carrying field 7 or 8. Draft 12 called these "invalid". The same test, under its own specification, answers an act of every other layer and of every cMIP whose type that specification does not define, or whose payload is not in the format it gives: it is not an act of that layer, said with the layer's name, or, of a type a cMIP defines, with the cMIP named (the frame, §2 and §5).
- **Unchecked**: the verifier lacks what a rule needs: the specification an act names, which it does not implement (rule 30); a scheme it does not implement (rule 4; Identity, rule 9); a private act's key, for every answer that depends on the inside (rule 10); the act or media a key delivery names, so that whether its key opens it cannot be told; the line a position or a running summary is checked against (rule 13). Draft 12 called the first two "unknown". An act naming as its specification an act that is no specification (Development, §2 and rule 10) is unchecked to every verifier, naming that act: no client has adopted it, and none can.
- **Valid**: an act in this part's shape and formats that passes the rules this part applies to it, Text's and Identity's (the frame, §3).
- **Not valid**: an act of this part whose route reaches no text (§3, "The route to a text"; the frame, §4).
- **Fork**: two acts naming the same predecessor in the same chain (rule 15); and, of the encryption key's chain, two acts naming one predecessor, resolved as Identity resolves a fork of the routes chain (§4.3).
- **Shown**: of an act of this part that carries `for`, naming the agreement (the frame, §3 and §4).
- **As shown**: every answer about which act of a chain is latest, or whether anything came after, is given as shown (the frame, §5, rule 1).

What a client shows of a bake whose size does not match its media (rule 22), or of a key delivery whose key does not open what it names (rule 11), is the client's showing, and no answer of a verifier: the act's answer is unchanged by it.

### 3. The data each act carries

Encoding, formats, hashes and "Written for people" are written once, in Identity's part (Identity, §3; the frame, §2). The tags of this part are `MOR/inside`, `MOR/work`, `MOR/mmr-leaf`, `MOR/mmr-node` and `MOR/sealed/wrap`; every hash below is SHA-256 (Identity, §3). Every act of this part names, inside, the specification that defines its type (the frame, §2), written here `ENVELOPES`: this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text.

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
                        ; Identity (Identity, §1)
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

Types 2, 3 and 5 are not defined, and no such number is reused: 2 was retired by draft 12 (a relay's statement of what it holds is no act of the core: rule 28, not written; how a relay program states what it does is Development's: Development, §3); 3 was retired by draft 12 (a bake is never withdrawn, rule 24); 5 is not written in this part (the companion, 7.2).

On a list of acts an act of Envelopes is written `Envelopes, ` and its type's name as this table gives it (the frame, §7, C3).

#### Bake (type 0)

```cddl
media = {
  0 => hash,            ; the media type: the cMIP of task 5, which interprets the bytes
  1 => hash,            ; work hash
  2 => hash,            ; locked bytes hash: SHA-256 of the media as stored
  3 => uint,            ; size of the media once unlocked, in bytes (rule 22)
  4 => bstr .size 24,   ; nonce of the media lock
  ? 5 => bstr .size 32, ; the media's content key, for public media
  ? 6 => [+ tstr],      ; where the locked bytes can be fetched: hints, never checked (rule 6)
  9 => hash             ; text: the act id of the bake's Text act (the frame, §4); its number the scribe's (§6)
}                       ; fields 7 and 8 are not written, and never reused: a bake carrying either is outside its format
```

A bake is an everyday act of its signer (Identity, §2), and a public act. Its media bytes are stored locked, with a content key of their own, as an inside is: XChaCha20-Poly1305 with the nonce in the payload and no associated data. The size (field 3) is that of the media once unlocked; a relay measures the locked bytes it stores for itself. For public media, the key sits in field 5. For media that is not public, the bake is public and the media key is absent, delivered to each recipient by a key delivery (type 1, with its field 2). A bake carries no price and names nobody it is made for: an upload only stores.

#### Encryption key (type 4) and key delivery (type 1)

**The scheme.** An encryption key, and a bare key, is `[scheme, key]`, in the form Identity defines for keys and in the same number space (Identity, §3): founding number 4 is X-Wing, the hybrid of ML-KEM-768 (FIPS 203) and X25519, as specified in draft-connolly-cfrg-xwing-kem-11 ("X-Wing Construction"): a 1216-byte public key, a 1120-byte ciphertext, a 32-byte shared secret. Numbers 1 to 3 are signature schemes and are never encryption keys. A scheme may also be named by the fingerprint of a key-exchange specification, of which Development gives no kind (Development, §6); a verifier that does not implement it cannot seal to that key. The version MOR names is that draft's revision 11, fixed by the SHA-256 of its text as released, `XWING`, written here at the freeze (§6). No other scheme for sealing is specified.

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

Every act of Envelopes but an encryption key carries header lines (the frame, §7); the encryption key, of Identity's kind (rule 8), finds no text and carries none (the frame, §4). Envelopes' own lines, after the common lines:

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| V1 | `media` | Bake (type 0), field 0, the media type | pointer: the media type | always on a bake | `mspec` |
| V2 | `work` | Bake (type 0), field 1, the work hash | pointer: the work | always on a bake | `mwork` |
| V3 | `size once unlocked` | Bake (type 0), field 3 | statement | always on a bake | a number of bytes |
| V4 | `locked or public` | Bake (type 0), field 5, the media's content key: its presence | statement | always on a bake | `locked` where field 5 is absent, `public` where it is present |
| V5 | `opens` | Key delivery (type 1), field 0, with field 2 | pointer: the act whose key it carries, or the bake whose media key it carries | always on a key delivery | `mact`; where field 2 is present, `the media of` and the bake's `mact` |

**The route to a text** (the frame, §4, C4). A bake finds its text directly, by field 9. A key delivery finds its text through the act it names in field 0: the bake, or the act whose key it carries, and that act's own route; where that act is a Text act, it is the text reached. A bake whose field 9 names an act the verifier holds that is not a Text act reaches no text. An act of Envelopes whose route reaches no text is not valid; where the route runs through an act the verifier does not hold, or holds and cannot open (rule 10), unchecked (the frame, §4).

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

*Included commentary.* A recipient cannot be added to a sealed container, nor a capsule moved to another: to give a private act to one more recipient, its key is delivered to them, by a key delivery or a new container. *Stated cost:* a recipient may show what it was given to anyone: a private inner act stays locked unless its key is shown too, and a key once delivered can be delivered on, or made public, by whoever holds it; nothing in the bytes can stop it.

**Rule 12. A container that fails delivers nothing.** A sealed container MUST follow the format of §3. A container whose capsule or contents fail the checks of "Opening" (§3, step 4), or whose inner act fails "Addressing" (step 5), delivers nothing: a client MUST NOT treat its inner act as delivered, and the inner act is not held by it.

**Going public later.** The signer, or anyone holding the key, publishes a public key delivery addressed to no one, with the key on its outside: one act turns a private act, or locked media, public, with no copy and no new fingerprint.

#### 4.4 Sequences

Every everyday act (Identity, §2) carries, inside, its position in the signer's sequence and the running summary of that sequence before it (§3, "The running summary").

- **Single lines.** Within a sequence, every act names at most one predecessor in `prev`. Parallel devices keep separate sequences (Identity, §2).
- **Position.** The first act of a sequence (empty `prev`) has position 1; every later act has its predecessor's position plus one.

**Rule 13. Position and summary.** An everyday act MUST carry a position and a running summary consistent with the line before it (the empty summary for the first act of a sequence), and `prev` (empty for the first act of a sequence), with at most one entry. An everyday act that carries no `prev` is **invalid**; one whose `prev` carries more than one entry is **invalid** too, act by act, as a missing `prev` is: the field's two bad shapes get one answer, which needs nothing but the act.

Position and summary are not checked act by act, and nor is their absence: an everyday act missing either is read as one whose position or summary does not fit. They are checked when a line is rebuilt (Identity, §4.6, kept ancestry): an act whose position or summary does not fit the line leading to a kept tip cannot be proven kept, and is **unchecked** to a verifier that cannot rebuild the line (Identity, §4.6). Proving that a private act lies on a line needs that act's key, which its recipients and its signer hold.

#### 4.5 Chains

**Rule 14. Chains.** An act that belongs to an object's chain names, in `objects`, that chain and the act it follows in it: one entry normally, several where branches of one chain merge (the same chain in each entry), or where one act belongs to several chains (different chains). A chain may branch and merge.

**Rule 15. Forks.** Two valid acts naming the same predecessor in the same chain are a **fork**, provable from their signatures and insides (the frame, §2). Whether a fork is normal or a conflict, and what resolves it, is defined by the part that defines the object.

**Rule 16. Order.** A chain's order records when acts were added to it, never when the things they refer to were created. Hints are never load-bearing (rule 6). Every "before" in the core is read inside one named chain, by reference to a specific act (the frame, §2).

#### 4.6 References

Rules 17, 18 and 19 are not written (the companion, 7.2).

**Rule 20. References.** An act names other acts, or web resources, in `refs` (the frame, §7), meaning only "look at this": a reference is no entry of any chain, and no part reads what it means beyond that. A web reference MAY carry the hash of what was there when it was referenced, so that a reader can check it has not changed. An act that names a bake, or any other act, in `refs` is never a bake of its own: it pays nobody by itself.

**A reference may name the act's signer.** A reference to an act MAY carry, beside the act id, the identity hash of the act's signer (§3, `ref`). A reader uses it only to know where to look: the signer's identity, its homes, its routes, then the act. It is never a validity rule: a reference that names no signer never makes an act invalid, and an act whose reference names a wrong signer stays valid; a wrong signer shows when the reference is followed, since the act fetched shows its own signer. The signer of a genesis is the identity it makes, whose hash is the genesis's own id.

*Client conformance.* When the act referenced is public, the client that writes the reference MUST hold that act and MUST name its signer. When the act referenced is private, naming its signer is the writer's choice. A web reference names no signer.

#### 4.7 How acts reach people

An act counts for a verifier only once the verifier holds it (the frame, §2). Nothing forces propagation; delivery is the signer's interest (Identity, rule 12). Any two identities can find each other without already sharing a relay, through identity, home and routes (Identity, rule 12). Clients SHOULD deliver an act that concerns a counterparty to that counterparty's inbox route where one is declared (Identity, §2 and §3, "Routes (type 3)").

Whether a relay accepts deliveries, from whom, at what price and for how long, and whether it passes acts on to other relays, is the relays' own business, not the core's; spam control, metadata privacy and gossip are cMIPs'. The first hop from an identity to its home is not the core's: an identity is shared with a pointer to its home, in Identity's where-it-lives form, whose hints decide nothing (Identity, §3, "Where an identity lives"). How a client finds the key deliveries and sealed containers addressed to it is transport's, which is not specified; how a relay program states what it does is Development's (the frame, §7; Development, §3, "A relay program").

*Included commentary.* Content is found per identity and per route: an identity's content of a scope is at the outbox routes it declares for that scope (Identity), and nothing in the core merges them; whatever gathers them for a reader is a relay's service or a cMIP's, above the core, which can leave acts out and never fake them.

#### 4.8 Media

A bake is a neutral carrier: it says only that its uploader lodged these bytes, and never claims the work. What binds a work to anyone, and how it is sold, is Agreements' (the frame, §4). After unlocking, a reader checks the plaintext against the work hash.

**Rule 21. Check the media against the work hash.** A client MUST check unlocked media against the work hash before treating what it unlocked as the work, and before counting a delivery of it as made (Agreements).

**Rule 22. A size that does not match is shown.** A bake whose size (field 3) is not the size of the unlocked media is shown so by the client that unlocks it. It cannot be checked without the media's key, so it is no validity rule on the act, and no answer of a verifier changes by it.

**Rule 23. Money sent to a bare bake is its uploader's.** Said through the fields Money has: money that lands on the uploader's own pointer or vault (Money, rule 5), where Money's routing gives the uploader's payments to land (Money, rule 3), and answers no invoice serving an agreement (Money, §3, the invoice's `serves`), is the uploader's, unsplit; a bake decides nothing of money. A payment made through an agreement goes as that agreement's Terms and cMIP say (Agreements). This rule is said once, here; Money's part cites it.

*Included commentary.* Whoever uploads a bake, someone else's work included, receives the payments sent to that bake; what others hold over the work shows beside it only through Agreements.

**Parts, streams and live media.** Segmentation, chunk fingerprints, streaming and live media are defined by the media type the bake names (field 0, task 5); the fields of the bake then describe the whole, or a manifest of the parts. A live stream has no work hash until it ends; access to it is sold under an agreement (Agreements), never by a bake; everything else about it is its media type's.

#### 4.9 Withdrawals belong where the act lives

**Rule 24. A bake is never withdrawn.** A bake is never withdrawn by the protocol: that its uploader lodged these bytes stays true. Type 3 is not defined, and its number is never reused (§3). Each stop lives where its act lives: what ends an act of another layer is that layer's part; taking a bake's bytes off homes and relays is their own policy, never an answer of a verifier.

#### 4.10 Relays

**Rule 25. Untrusted by default.** A relay takes in the acts, media and sealed containers lodged with it, relays them and lets clients fetch them (the frame, §7). Nothing a relay says is trusted unless it is signed.

**Rule 26. Operated by identities.** A relay's statements are signed by its operator's identity; a relay is named by its operator's identity and has none of its own (Identity, §4.4). Homes and keepers are relays in particular roles (Identity; Agreements, rule 5.8.1), and the relay at an inbox route is a relay in another.

**Rule 27. What relays check.** A relay SHOULD check an act's signature and that its locked bytes match the locked hash; it cannot, and need not, read a private act. A relay holding a copy of an act whose signature it could not verify SHOULD replace it with a copy of the same act id whose signature it can (§3, "How it fits together", step 3).

Rule 28 is not written: a relay's statement of the acts it holds is no act of the core, and how a relay program states what it does is Development's (the frame, §7; Development, §3, "A relay program").

**Rule 29. Storage and delivery policy.** What a relay keeps, whose deliveries it accepts, for how long and at what price is the relay's own, not the core's.

#### 4.11 Fail closed

**Rule 30. Nothing under a specification the client lacks.** A client MUST NOT sign, pay or accept anything whose specification it does not implement (the frame, §3). It answers such an act **unchecked**, naming the specification. An act whose type its specification does not define, or whose payload is not in the format that specification gives for the type, is **not an act of that layer** wherever that specification is implemented (the frame, §2 and §5); a verifier that does not implement the specification answers unchecked. An act naming as its specification an act that is no specification (Development, §2 and rule 10) is unchecked to every verifier, naming that act. A later format is a new specification, with a new name (the frame, §2): an act under it is unchecked to a client that has not adopted it, never invalid.

**Rule 31. Adopted by opt-in.** A client MAY fetch a specification it lacks by its fingerprint, show it to the user, and adopt it by opt-in (Development, rule 11).

Rule 32 is not written: that a text is shown as plain text whatever its text format, and that a text format the client lacks makes nothing unchecked, is Text's (Text, rules 3 and 4; the frame, §5, rule 4).

#### 4.12 Theft of the signing key

*Stated cost:* a thief holding the signing key can publish a new encryption key, and every private delivery until the owner rotates goes to the thief; the rotation leaves the thief's act not valid (Identity, rule 34), and what was delivered into that window is a matter for the layer whose act it served (Agreements, rule 5.12.10). It is the cost of changing the encryption key with the signing key, as the inbox route's is (Identity, rule 13).

A fork in the encryption key's chain is a fork from that point, as for routes (§4.3); a fork behind an act the owner's later rotation kept is settled by that rotation.

### 5. The tasks handed to cMIPs

Envelopes' tasks are 5 and 11 of the one numbering (the frame, §6). Task 5 is asked through a socket: a bake's field 0, which names the media type. Task 11 is asked another way: through the anchoring an act of a layer above names, as that layer's part says (Agreements' Terms by `anchoring`: Agreements, rule 5.8.5), by its Module and that Module's parameters, the Module naming in its field 5 the anchoring cMIP it works under (Development, rule 9).

| # | Task | Its one question | Accepts | Produces | Whom it makes you trust |
| --- | --- | --- | --- | --- | --- |
| 5 | Media interpretation (Bake, field 0) | What do these bytes show or play? | a media object (bytes, or a manifest of parts), unlocked, and the bake that describes it | its interpretation for display or play; the cMIP defines segmentation, chunk fingerprints, streaming and live media for its type | the media type named, for how the media is shown or played and for nothing it says |
| 11 | Anchoring (through the anchoring an act names: its Module's field 5) | Did this act exist by this point? | an act id; and what its Module reads, which the client hands to the Module's rule as its input | a proof that the act existed by a point, with the fingerprint of the Module it is anchored on | the Module named, and whatever that Module reads |

**Anchoring.** The anchoring cMIP fills task 11; what an act is anchored on is a Module under it, the anchoring Module, which names that cMIP in its field 5 (Development, rule 9) (the MOR lead's words; to check: Nobody, allegedly's to read). The cMIP says what an anchoring is, how two anchorings on one Module compare, and what a Module under it must accept and produce; each thing acts can be anchored on is a Module under it, as rails are Modules under the payment cMIP (Money, task 6), and an anchoring is named by its Module and that Module's parameters. Anyone may anchor any act, and an act may be anchored on any number of Modules. Two anchorings are compared only where their Module says they can be; anchorings on Modules that cannot be compared order nothing. What a point is, this part does not say: it is the Module's. A client that relies on an anchoring carries the anchoring cMIP its Module names, as it carries a rail or a media type (rule 30).

### 6. Open technical parameters

The values these rules depend on and this part does not fix.

- **The specification an act of Envelopes names** (`ENVELOPES`, §3): this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text.
- **`XWING`** (§3): the SHA-256 of the X-Wing draft's revision 11 as released, written into "Encryption key (type 4) and key delivery (type 1)" at the freeze, a step of the freeze procedure.
- **The running-summary test vectors** (§3): `S(0)` to `S(11)` and a three-act sequence, given with this part's conformance vectors; the summaries over stand-in act ids are final, and the three-act sequence's at the freeze, when the specification fingerprints its acts name are fixed.
- **The bake's field 9, `text`** (§3): the scribe's number, the codemeister's to confirm.
- **How a client finds the key deliveries and sealed containers addressed to it**, and how a home or relay is queried: transport's, which is not specified (the frame, §7; Development, §3, "A relay program"). The core fixes only what a client checks of what it finds: the act, the sealed container and the key delivery, in the formats of §3.
- **Length bounds**: none beyond the formats' and the encoding's depth (rule 2); homes and relays set their own.

## Money

*Layer 3. Money's part, second pass: the scribe's session M1, 11 December 2026, written from Money's draft 15 (`docs/money-redraft/MIR-money-draft-15.md` at 6fda2ee4, pull request 509, which stays the record) by three moves: what his decisions since draft 15 change is changed, each on his line (an invoice's `serves` widened; nothing of Money turns on a later disowning; `for` and the link to a text given by the frame; Identity as its part is written); the reasoning, every example and the scenarios are in `MIR-companion.md`, and the commentary aimed at ensuring the core is used properly stays here, marked *included commentary* (the frame, §1); the rest is said once, in the frame's words. What Money's rules decide is draft 15's, but where his two answers of 11 December change it (the ledger, "MOR stops at what it can compute: …", 11 December): rule 5's last paragraphs, and the task that left; the scribe's session M2, 12 December 2026, placed them, with the MOR lead's eleven (`docs/lead/notes/2026-12-11-answers-money.md`). In this part a bare § names one of its own sections; the frame's are written "the frame, §n", the other parts' "Identity, rule n", "Text, rule n", "Envelopes, rule n". Development and Agreements are cited by their parts; their tasks by the frame's one numbering (the frame, §6). Rules keep draft 15's numbers, so that what the other texts cite stays. The other parts cite them as "Money, rule n".*

### 1. Purpose

Money gives three payment acts, the same on every payment rail: the invoice, which says "pay this"; the receipt, a payment that happened on a rail, brought into MOR; and the invoice end, which closes an invoice. An invoice is settled or not settled, nothing between (the frame, §5). In the words of Nobody, allegedly: "all we have are invoices and receipts, invoices can then be marked as settled or not".

Money also gives where a payment lands: the payee pointer and the vault, the two pots, each changed by its own key, and sockets for the cMIPs that say which pot a payment goes to and which receipt counts after a change of the chain key. It hands three tasks to cMIPs: payment (task 6), routing (task 16) and custody (task 17), §5.

Money never defines a rail. A rail is used through a rail Module, whose rule checks the rail's proof. Money does no sums, holds no state between settled and not settled, and passes nothing to anyone new: what is paid to someone stays theirs, and anything that moves, moves through agreements.

Money reads Identity for signers and their two keys (Identity, §2; rules 6 and 7), for the declarations slot (Identity, rule 31) and for what a rotation keeps (Identity, rules 33 and 34); Envelopes for the shape of an act, its chains and forks (Envelopes, §3; rules 14 and 15), for private acts (Envelopes, §4.2 and §4.3) and for money sent to a bare bake (Envelopes, rule 23); Text for the Text act to which a Money act links (Text, rule 14; the frame, §4); and Development for a rail Module's specification, its fields 5, 11 and 13, and for a unit, named by its specification's act id (Development, §3). An act of Money is checked by this part's rules, Envelopes', Text's and Identity's (the frame, §3); of what rests on an agreement it answers shown (rule 4). Every act of Money finds its text as §3 says.

### 2. Definitions

A word in bold is defined where it first appears, here, in the frame or in the parts before; no word they define is defined again. A rail, a receipt, settled and not settled, and the rail's four words are the frame's (the frame, §5).

**Rails and units.**

- **Rail Module**: a Module (the frame, §6) for one rail: its address and vault-source formats, its proof format and its verification rule. Its specification states the rail's kind, a **request rail** (0), on which the payee asks before it is paid (a pull rail), or a **push rail** (1), on which the payer pays with no request (Development, §3, field 11), and which of payee (0), purpose (1) and previous hop (2) its proof binds (Development, §3, field 13), the purpose being what the payment answers, its invoice; a verifier reads both there, never from the Module's code. A request rail's proof binds payee and purpose: a request rail Module whose field 13 lacks either is no specification. Its field 5 names the payment cMIP it implements (Development, §3, field 5).
- **Payment cMIP**: the cMIP that fills the payment task (task 6): how rail Modules plug in, how a receipt carries a rail's proof, and how a verifier checks it. It is the one the rail Module of the rail paid names in its field 5 (rule 6).
- **Unit**: what an amount is counted in, in its smallest indivisible part, named by the act id of its specification, the act of Development that publishes it (Development, §3, "A unit"). Two amounts are in one unit only where they name the same act id.
- **Amount**: a value in a unit: the unit's act id, and the value in its smallest part.

**Where a payment lands.**

- **Payee pointer**, or **flow**: an identity's act naming one or more rails, in order of preference, each a rail Module and the rail-specific data only that Module reads. Changed with the signing key.
- **Vault**: an identity's declared set of receiving entries, each a unit, a rail Module and a source from which that Module obtains a fresh receiving address. Changed only with the chain key.
- **The two pots**: the flow and the vault.
- **Routing declaration**: a declaration (Identity, §2) naming the cMIP that fills the routing task (task 16), and its parameters. Changed only with the chain key.
- **Custody declaration**: a declaration naming the cMIP that fills the custody task (task 17), and its parameters. Changed only with the chain key.

**The three payment acts.**

- **Invoice**: a MOR act that says "pay this": an amount, to a payee. An invoice alone binds nobody.
- The receipt (the frame, §5): the confirmation of a transaction, translated from the rail back into MOR: a rail Module's proof that money reached a pointer entry, with its amount. It may answer an invoice, or stand alone.
- **Invoice end**: the act that closes one invoice: naming the receipt that settled it, or naming none, a close without a transaction.
- **Closed**: a fact about the acts held: an invoice end closes its invoice (rule 14). It is no third answer: an invoice is settled or not settled (rule 15).

**The answers.** Money answers in the frame's words and no other (the frame, §5). Of what each is said here:

- **Valid**: a receipt that passes rules 5, 9 and 11 (rule 15).
- **Not valid**: a receipt that fails rule 5's second or third condition (rule 5); one whose `rail` names no rail Module (rule 9); one that rule 11 counts against another receipt of the same payment, a contrary receipt among them (rule 11); any act of Money whose route reaches no text (§3, "The route to a text"); it counts for nothing while the answer stands.
- **Invalid**: an invoice whose signer is neither its `payee` nor acting for a payee agreement (rule 7); a receipt that fails rule 5's first condition (rule 5).
- **Unchecked**: a receipt whose proof its rail Module answers pending or unknown (rule 9).
- **Not shown**: of rule 5's second condition, where the acts held do not show the order of the payment against a later payee pointer or a rotation (rule 5); and of a payment's purpose, where no receipt decides it (rule 11).
- **Shown**: of what rests on an agreement, naming the agreement (rule 4); of a receipt that answers no invoice (rule 13); and of a refund route that counts for nothing (rule 16).
- **As shown**: of which payee pointer is the latest (rule 1; the frame, §5, rule 1), and of settled or not settled (rule 15).
- **Fork**: two payee pointers naming the same predecessor, or both naming none (rule 1); two invoice ends that close one invoice (rule 14).
- **Settled**, **not settled**: of an invoice (rule 15).
- **Not a Money act**: bytes claiming a type of this part that fall outside its formats (§3; the frame, §2).

The rail's four words, valid, invalid, pending and unknown, are a rail Module's words about a proof (rule 9), kept apart from these (the frame, §5).

### 3. The data each act carries

Encoding, formats, hashes and "Written for people" are written once, in Identity's part (Identity, §3; the frame, §2). Every act of this part is an act in Envelopes' shape (Envelopes, §3) and names, inside, the specification that defines its type (the frame, §2), written here `MONEY`: this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text. Payee pointers are public; invoices, receipts and invoice ends are private by default, visible to whom their signer gives them (Envelopes, §4.2 and §4.3). Fields are named here by name; their keys, and the types' numbers, are the encoding's (§6). Every format of this part is closed (the frame, §2): bytes outside it are **not a Money act**.

```cddl
amount = [ unit: hash, value: uint ]      ; unit: the act id of the unit's specification; value in its smallest part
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
| `to` | no | the payer it is addressed to, an identity | rules 8, 11, 16 |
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
| M1 | `receiver` | the field that names who is paid: Payee pointer, `payee`; Invoice, `payee`; Receipt, `paid` (the invoice end names none) | pointer: the identity paid, or the agreement | wherever present | for `payee`, the identity's `mid`, or, where it names an agreement, `agreement` and its root, `mact`; for a receipt's `paid`, the `payee` of the payee pointer it names, or the identity whose vault declaration it names, written as for `payee`, then `, through` the act `paid` names, `mact`, and `rail` or `entry` and its position. **The comparison** (the MOR lead's; to check: Nobody, allegedly's to read): on an invoice whose `serves` names Terms, or an act made within them, read through to the Terms as C4's route reads it, a client that shows it writes after the value, from the bytes, `; ` and one of: `a signer the Terms name`, where `payee` names a party those Terms name as a signer; `the agreement's own pointer`, where `payee` names the agreement's root, those Terms' own act id (rule 4); or `neither`. It is a line the client shows, no rule: never written in a text's header, which holds the line without it; shown: not a line to compare; no verifier reads it |
| M2 | `refund route` | Receipt, `refund route` | statement, with a pointer: the rail Module | wherever present | `exists, through` the rail Module's `mspec`; never that a refund will be made. Whether it counts (rule 16: only in a receipt the payer brings in) is Money's answer, which a client MAY show beside the line and never writes in a header; rule 3's entry does not bound it, and any bound on it is the routing cMIP's (rule 16, task 16), never a line |
| M3 | `your signature` | Invoice, `serves`, and the signer (C2) and `for` of the act it names, with the reader's own assents, their `terms` (Agreements, §3) | statement | on an invoice a client shows to its reader; never written in a text's header, which is written before any reader is known; shown: not a line to compare | one of: `serves an act you signed`, where the act `serves` names is signed by the reader and carries no `for` (an assent of theirs, or Terms they published, which are their assent: Agreements); `serves Terms you assented to`, where it names Terms the reader did not sign, and the reader signed an assent, with no `for`, whose `terms` names them; `serves an act made for` and `agreement` and its root, `mact`, where the act `serves` names carries `for`, whoever signed it, since such an act is made in no one's own name (the frame, §4): it shows a claim, and beside it a client shows the served act's two answers, Money's and Agreements', each marked as its layer's, never one; `serves nothing you signed`, where none of these holds, or where the invoice carries no `serves`. The words say what the bytes say, and never that the reader agreed to the invoice: `serves` is the invoice's signer's to write. The invoice's `to` takes no line |
| M4 | `amount` | Invoice, `amount`; Receipt, `amount` (its unit named by act id, its value the one the rail Module's answer states, rule 9) | statement: the amount | wherever present | its value in the unit's smallest part, a space, then the unit's `mact` (its specification). On a receipt the line is shown: not a line to compare: a receipt states what came, and whether it settles its invoice is Money's answer, settled or not settled (rule 15), which a client MAY show beside the line and never writes in a header (the MOR lead's; to check: Nobody, allegedly's to read) |

**The route to a text** (the frame, §4, C4). A payee pointer finds its text directly, by `text`. An invoice finds it through the act it `serves`, and that act's own route; where it serves none, directly, by `text`. A receipt finds it through the invoice it `answers`; where it answers none, directly, by `text`. An invoice end finds it through the invoice it `closes`. The vault, the routing declaration and the custody declaration are declarations of Identity's slot, and find no text (the frame, §4). An act of Money whose route reaches no text is not valid; where the route runs through an act the verifier does not hold, or holds and cannot open (Envelopes, rule 10), unchecked (the frame, §4).

**Line C5.** The fields of this part that C5 names (the frame, §7): an invoice's `serves`; a receipt's `answers`; an invoice end's `closes` and `settled by`. A payee pointer's `previous` is a field of its signer's own line, never an entry of C5; a receipt's `paid` is M1's.

**Matching** (the frame, §7). An act of Money with no block of its own is compared with the block of the nearest act on its route that has one: a receipt's M1 with that block's M1, by the identity or agreement it shows, what follows `, through` being shown, not compared; M3, M1's comparison and a receipt's M4 are shown: not a line to compare, whatever block they are read against.

**No line**, beyond the frame's list, which already holds an invoice's `to` and the three declarations, fields of an act of Identity: none.

### 4. The validity rules

#### 4.1 Where a payment lands

**Rule 1. The pointer that counts.** The payee pointer that counts is the latest of an unbroken chain from version 1, each naming the one before in `previous`, all signed for the same `payee`. Two pointers naming the same predecessor (or both naming none) are a **fork**: a client uses the last pointer before the fork, and shows the fork to the owner. Where the owner's later rotation keeps one side of a fork, that rotation decides it (Identity, rule 33).

**Rule 2. The two pots change with different keys.** A payee pointer is changed with the signing key. The vault, the routing declaration and the custody declaration are changed only with the chain key, in genesis or a rotation that counts (Identity, rules 7 and 31). An identity that declares no vault has one pot, the flow. A bake has no pointer of its own: money sent to a bare bake lands where its uploader's payments land (rule 3; Envelopes, rule 23).

*Stated cost:* MOR stops at what it can compute. A thief holding the signing key can point the flow elsewhere until the owner rotates, as with the inbox route (Identity, rule 13); a payment to a flow pointer its owner later disowned (Identity, rule 34) is a dispute for people to settle, of which Money states the facts (rule 5).

*Included commentary.* The protocol's way to keep money out of a taken signing key's reach is not built beside the flow: it is the vault, which only the chain key changes, and the routing declaration that sends payments there, which only that key changes too (rule 3).

**Rule 3. Which pot: the receiver's to say.** Where a payment lands is the receiver's to say. Where the payee's chain declares a routing cMIP, the entry to pay is that cMIP's answer (task 16), read from the bytes the payer sees; with none declared, the flow.

*Client conformance:* a payer's client works out the entry before paying, on request rails and push rails alike, from the payee's pointer, vault and routing declaration as their chain stands, and pays only there. A payer's client that cannot run the routing cMIP the payee declares says so before paying.

**Rule 4. For an agreement.** An invoice, a receipt, an invoice end or a payee pointer MAY be made for an agreement: it then carries `for` (§3), and nothing more of the agreement, and is signed by whoever acts for it. Whether such an act counts in the agreement's name is Agreements' (rule 5.6.1(b); task 20; the frame, §3 and §4). Where a rule of this part asks whether an act is an agreement's own, or counts in its name, Money answers from its own facts (who signed, the amount, the pointer entry, a receipt meeting an amount) and answers **shown**, naming the agreement the act is made for, for the rest: settled, closed or invalid in an agreement's name is never Money's alone.

An agreement holds a payee pointer only through acts made for it; it has no vault, no routing declaration and no rotation. Who writes its first pointer, and what decides a fork of its pointers, where rule 1's rotation is none, are Agreements' (rule 5.6.1(b); §3, `powers`): Money shows such pointers and decides nothing between them. *Stated cost:* a payee that is an agreement has one pointer, no vault and no routing by amount (the MOR lead's wording; to check: Nobody, allegedly's to read).

**Rule 5. The payee accepts its rails.** A receipt counts only if all of these hold:

- the rail Module its `rail` names is the one named by the rail or vault entry its `paid` names, and the entry the rail Module's answer states (rule 9) is the one `paid` names;
- that pointer or vault is the payee's own, the vault declared in the payee's chain or the pointer whose `payee` names the payee, and counts by rules 1 and 2 as the chain stood for that payment; where the payee is an agreement, Money reads that the pointer names it and is made for it (rule 4), and answers shown for whether it is the agreement's own, naming the agreement;
- that entry is the one rule 3 gives for that payment.

A receipt that fails the first is **invalid**, naming this rule; one that fails the second or the third is **not valid**, naming this rule: either counts for nothing, whatever its rail's proof shows. A payer whose rail the payee does not accept cannot pay on it.

"As the chain stood for that payment" is read from the acts held. Where they do not show the order of the payment against a later payee pointer for that payee, or against a rotation that changed the vault or left the pointer out, the second condition's answer is **not shown**, naming this rule, that order being its reason; the rail's proof, or an anchoring (task 11), where there is one, is what would show it.

Where the payee's chain declares a custody cMIP, that cMIP answers which receipt counts after a change of the chain key, for a vault (task 17).

The receipt states, by its rail Module, that the payment happened (rule 9). Where the pointer or vault entry it paid is one its owner's rotation left out or disowned (Identity, rule 34), Money states both and answers no more: it does not say that the receipt goes toward anything, and it does not say that it is not valid for the disowning. An invoice is settled only by an invoice end (rule 15), which is the payee's to sign (rule 14). Whether an obligation the payment was made for is met, not met or disputed is Agreements' answer (Agreements, rules 5.5.3 and 5.12.10), **shown**, naming the agreement (rule 4).

**Rule 6. The payment cMIP is the rail Module's.** The payment cMIP by which a receipt is checked is the one the rail Module of the rail paid names in its field 5 (Development, §3, field 5). Nothing else names it: no field of an invoice, a receipt or an invoice end, and no field of the Terms an invoice serves.

#### 4.2 The invoice

**Rule 7. Who signs an invoice.** An invoice is signed by its `payee`, the one asking to be paid. An invoice whose `for` names the root its `payee` names (rule 4) is not invalid for its signer: Money shows it, made for that agreement, and whether it counts in the agreement's name is Agreements' (rule 5.6.1(b)). An invoice whose signer is neither its `payee` nor so acting for a payee agreement is **invalid**.

**Rule 8. An invoice binds nobody.** An invoice alone binds nobody, addressed or not. It may roam in the open, naming no payer, or name in `to` the payer it is addressed to. Whether a payer owes it is never Money's: it is read from the act it `serves`, by Agreements (task 18), or sits in a person's mind.

*Client conformance:* a client shows, beside an invoice addressed to its user, whether it serves an act that user signed, and which. An invoice that serves nothing its user signed is shown so.

**Rule 9. Checked by the rail Module's rule.** A receipt's proof is checked by running the rule of the rail Module its `rail` names, as that Module's specification gives it. The answer is valid, invalid, pending or unknown, with that Module's fingerprint, and the trusted party it rests on where there is one (rule 10). Anyone can run the same rule. The answer states the amount the payment moved, read from the proof, and the entry it reached; a Module whose proof shows no amount, or no entry, is no rail Module. A receipt whose `rail` names no rail Module is **not valid**, naming this rule; one whose proof its rail Module answers pending or unknown is **unchecked**, naming this rule.

A client MUST NOT treat a receipt as valid unless its proof's answer is valid.

**Rule 10. A trusted party, named.** Where a rail cannot give a proof anyone can check, as with card and bank rails, the rail Module's rule MAY rest on a named trusted party's signed confirmation. The answer MUST name that party.

#### 4.3 The receipt

**Rule 11. Who brings a receipt in.** A receipt is signed by whoever brings it in: the payee that received, or the payer that paid; where either is an agreement, a receipt brought in on its side is made for it (rule 4). Either is evidence on equal footing. A specification never signs one (the frame, §6). **The payer** is the MOR identity tied to the payment: the identity the invoice a receipt answers names in `to` (rule 8); a receipt the payer brings in is one that identity signs. In his words: "Agreed. It need a Mor identity tied to it"

**One payment, one count.** Which payment a proof shows is its rail Module's answer; two proofs of one payment are one payment, counted once. Receipts of one payment are records of one payment, never shares of it.

**Where two receipts of one payment disagree** in payee (read from `paid`, whose pointer or vault names it), in the invoice they answer, or in amount:

- for each of payee and purpose that the rail Module's field 13 holds, the proof decides: the receipt naming what the proof commits to counts, the other is **not valid**, naming this rule;
- for the purpose, where field 13 does not hold it, the payer's receipt decides, and the payee's contrary receipt is **not valid**, naming this rule, and stays shown beside it; where the invoice names none in `to`, no receipt decides the purpose: the purpose is **not shown**, naming this rule, and no refund route counts (rule 16); where two payers' receipts of one payment name different purposes, the same answer;
- for the payee, where field 13 does not hold it, neither receipt decides: the entry the rail Module's answer shows paid (rule 5) decides whose payment it is;
- the amount received is the one the rail Module's answer states (rule 9).

Where a payer holds a valid proof and the payee has brought in no receipt, the payer's receipt alone shows the money arrived.

*Stated cost:* a payment on a rail whose proof does not bind the purpose, to an invoice addressed to nobody, shows that money arrived, and not what it was for (the MOR lead's wording; to check: Nobody, allegedly's to read).

**Rule 12. What a receipt carries of the payer.** A receipt carries what proves the money arrived, as its rail Module's specification defines that proof, and nothing more of the payer. The payer is read from the invoice's `to` (rule 11); any other link to the payer's MOR identity is the payer's to add, by an act of the payer's own; a payee adds none beyond that `to`. Where a rail's proof cannot be checked without what identifies the payer, that is the rail's stated cost, said in its Module's specification; the receipt's signer may seal it (Envelopes, rule 11).

*Stated cost:* anyone holding a push rail's public proof can bring it in as a receipt; where it names no payer, it names nobody.

**Rule 13. A payment names what it answers.** A receipt that answers an invoice names it in `answers`; through that invoice it names the act of Agreements that makes the invoice due, and through that act the Terms it was made within (Agreements, rule 5.13.2). That is how a payment names the Terms it read. A receipt that answers no invoice is **shown**, answering nothing.

A receipt answers one invoice at most. One payment answering several invoices is a cMIP's, plugged into Agreements' body task (task 18); Money keeps only the receipt naming its invoice.

#### 4.4 The invoice end, and settled or not

**Rule 14. Who closes an invoice.** An invoice end is signed by the invoice's signer. An invoice end made for the agreement its invoice was made for (rule 4), by a signer other than the invoice's, Money shows, made for that agreement; whether it closes the invoice in the agreement's name is Agreements' (rule 5.6.1(b)). An invoice end signed by anyone else closes nothing. It closes one invoice, whole.

Whether its signer may close the invoice without a transaction is the agreement's condition, read above Money; Money checks only who signed.

An invoice end closes its invoice whatever receipt it names: where that receipt does not settle it (rule 15), the invoice is closed, not settled. Two invoice ends that close one invoice are a **fork**, two acts naming the same predecessor in `closes`, shown.

**Rule 15. Settled or not settled.** An invoice is **settled** where an invoice end that closes it names, in `settled by`, a receipt that:

- is valid (rules 5, 9 and 11);
- answers that invoice;
- moved an amount, in the invoice's unit, that meets the invoice's amount: at least that amount.

Otherwise the invoice is **not settled**: where no invoice end closes it; where its invoice end names no receipt; and where the receipt it names fails any of the three. A receipt never settles an invoice by itself; where it answers one, the invoice end says so. Money does no sums: two receipts never add up to one invoice's amount. An invoice paid in parts is several invoices, each settled or not settled whole. What a receipt moved beyond its invoice's amount answers nothing.

The answer is **as shown**: it rests on the invoice ends and receipts the verifier holds. Where two invoice ends close one invoice (rule 14, a fork), the answer is given for each end, beside the fork, as shown; no end wins. Where the invoice, its end or the pointer paid is made for an agreement (rule 4), Money answers settled or not settled from its own facts alone, who signed each act, that the receipt answers the invoice and that its amount meets the invoice's, and answers shown, naming the agreement, for whether those acts count in its name: settled in an agreement's name is never Money's alone.

**Rule 16. The refund route.** A receipt the payer (rule 11) brings in MAY name a `refund route`: where money owed back on that payment is to be paid. Whether anything is owed back is never Money's. A payment to the refund route a payer's receipt names is read by rule 5 as if the payer had named that route as its own pointer entry: the first two conditions are met by that route, as the payer's own; the third, the routing, does not apply to it, and any bound on it is the payer's routing cMIP's (task 16). The receipt of such a payment MAY name in `paid` the receipt refunded. A refund route in any other receipt, the payee's among them, is shown, and counts for nothing.

#### 4.5 The owner is told

**Rule 17. Client conformance.**

- **Before signing.** The payee's client SHOULD warn before its user signs an invoice in a unit that no rail of its pointer carries, as the rail Module's specification states in its words, and no entry of its vault carries: nobody could pay it.
- **Nowhere to pay.** A payer's wallet that finds nowhere to pay by rules 3 and 5 SHOULD send the payee an ordinary message to its inbox route (Identity, §3, "Routes (type 3)"; Envelopes, §4.7), saying what it tried to pay, in which unit, and why it could not. The message is a text act like any other: it is no Money act.

### 5. The tasks handed to cMIPs

Money's tasks are 6, 16 and 17 of the one numbering (the frame, §6). The payment cMIP is named by the field 5 of the rail Module a receipt's `rail` names (rule 6), and by no field of any act; the routing cMIP by the routing declaration, and the custody cMIP by the custody declaration (§3). The last column of the three rows is the MOR lead's (to check: Nobody, allegedly's to read).

| # | Task | Its one question | Accepts | Produces | Whom it makes you trust |
| --- | --- | --- | --- | --- | --- |
| 6 | Payment (through the rail Module a receipt's `rail` names: its field 5, rule 6) | How is a payment on a rail carried and proven? | the invoice answered, if any; an amount; the entry paid | how rail Modules plug in, one per rail; how a payment on a rail carries what its receipt will say (who is paid, how much, for which invoice); how a receipt carries a rail's proof; how a verifier checks it, by the named rail Module's rule: valid, invalid, pending, unknown, and the trusted party it rests on | the rail Module named, its rule and the rail it reads, and the trusted party it names, where there is one (rule 10) |
| 16 | Routing | Which entry does this payment land in? | the routing declaration's parameters, and the bytes the payer sees: the amount, its unit, the rail, the invoice and what it serves | one entry of the payee's pointer or vault; with no cMIP declared, the flow, by default | the routing cMIP the payee declares, for which entry, and for nothing that a payment arrived |
| 17 | Custody | Which receipt counts after a change of the chain key? | the custody declaration's parameters; a receipt; the payee's chain as the acts held show it, before the change and after; the rail's proof or an anchoring that orders the payment against the change, where there is one | which receipt counts after a change of the chain key, for a vault | the custody cMIP the payee declares, for which receipt counts |

Each rail Module defines how a fresh receiving address is obtained from a source; its specification states its kind (field 11) and what its proof binds (field 13), and the payment cMIP reads both there. The evidence that a rail Module carried a payment is a receipt naming it in `rail`, signed by a party (the frame, §6).

**The split is no task of Money's.** One payment answering several invoices is a cMIP's, in Agreements' body task (task 18); Money keeps only the receipt naming its invoice (rule 13).

### 6. Open technical parameters

The values these rules depend on and this part does not fix.

- **The keys of the three payment acts and of the payee pointer**, and the numbers of their types (§3): the encoding's. Draft 14's act types 1 to 5 and their keys are not carried over.
- **The routing declaration's kind and the custody declaration's kind** in the declarations slot, of the specification `MONEY`: the encoding's. Draft 14's kinds were 0, the vault, and 1, the anchoring declaration.
- **The vault entry's form**, without draft 14's limit: the encoding's.
- **The specification an act of Money names** (`MONEY`, §3): this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text.
- **The payment commitment**: whether a payment on a rail carries one hash over the payee, the amount, the invoice answered and the entry paid, and how: the payment cMIP's and its rail Modules', as is how a payment on a rail carries what its receipt will say.
- **Rail proof formats and vault-source formats**: each rail Module's.
- **The unit's name**: the act id of the unit's specification (§2; M4; Development, §3, "A unit"). What a unit's text says is Development's.

## Agreements

*Layer 4. Agreements' part, third pass: the scribe's session A3, 12 December 2026, on the second, the scribe's session A2's, and the first, A1's, of the same day, written from Agreements' draft 26 (`docs/agreements-from-scratch/draft-26.md` at 3d887056, pull request 292, which stays the record) and from its encoding, the third (`encoding-3.md` at 6c4d9125 on the same branch, which stays the record of the bytes), by a trim to the bare minimum: what a cMIP does with an ingredient is not written; what the ingredient is, what each socket is given and must answer, and what no cMIP may break, is. What draft 26's rules decide is not changed, save where his lines of 10 and 11 December say (no reading but the anchoring the Terms name; the core's words; the tasks by the frame's numbers; and one rule that is new, 5.12.10); the reasoning, every example and the scenarios are in `MIR-companion.md`, and the commentary aimed at ensuring the core is used properly stays here, marked *included commentary* (the frame, §1). Rules keep draft 26's numbers (5.1.1 to 5.14.1), so that what the other texts cite still points right; the numbers draft 26 no longer gives (§3.5; 5.4.2, 5.4.4, 5.5.2(b) and (f), 5.5.6, 5.6.2, 5.10.4, 5.10.5, 5.11 and 5.12.8; case 4) are not given here, and never reused. The formats are encoding 3's, its rules E1 to E28 cited by number; one move of bytes, `for` as one field (§3), is written here and handed to the codemeister with the vectors, and no other byte of them is moved. In this part a bare § names one of its own sections, and a number of the form 5.n.m, or 5.n, one of its rules, or a group of them, which stand under §4 with draft 26's numbers: §5 is the tasks, never a rule; the frame's sections are written "the frame, §n", the other parts' "Identity, rule n", "Text, rule n", "Envelopes, rule n", "Money, rule n". Development is cited by its part.*

*Included commentary.* **Agreements is not to be used bare.** In the words of Nobody, allegedly: "This version of agreements is not to be used bare. Big warning needs to be placed on it." And: "If agreements it’s always a cMIP". Agreements is not one way of agreeing: it offers the sockets from which rule books are drafted, more a language used to decide how to agree than a set of rules for agreeing; what an agreement does is always a cMIP's answer, and every rule people agree by is written in a cMIP built on it. An act disowned by its maker and relied on by another party is disputed, both sides named (5.12.10): the core settles nothing of it; humans settle it, and a contest may follow, whose cMIP says how it is settled (task 23).

### 1. Purpose

Agreements gives two acts, Terms and the Statement, and the rules by which a verifier decides, from acts alone, in whose name each act counts, within which Terms, and what is shown, not shown or a fork; and it hands seven tasks to cMIPs (tasks 18 to 24: §5, "The tasks handed to cMIPs"). An agreement may be a party to another agreement (5.1). Agreements decides nothing of what anyone must agree, and nothing of whether anything happened in the world: it records who said so. What an agreement does is always a cMIP's answer; beneath every cMIP this part keeps what no cMIP may break (§5, "The tasks handed to cMIPs").

Every rule of this part is checked from copies of acts alone, and from what the keepers the Terms name hold, where 5.8 applies. No rule needs a particular server, platform or software author to remain for an agreement to be left: its parties dissolve it by a new agreement whose closing pointer meets its ending condition, wherever the new one is kept (5.5); what no later act reaches is said once, in 5.10.6.

Agreements reads Identity for signers and their two keys, for what a rotation keeps and leaves out (Identity, rules 33 and 34) and for the declarations slot (Identity, rule 31); Text for the Text act that carries the words of Terms (Text, rule 14; the frame, §4); Envelopes for the shape of an act, `prev`, sequences and forks (Envelopes, §3; rules 13 and 15), for private acts (Envelopes, rule 10), for relays and the three verbs (the frame, §7; Envelopes, rule 26), for the bake and its chain, which Terms may name (Envelopes, §3 and §4.5), and for the anchoring task (Envelopes, task 11); Money for the invoice, the receipt and the invoice end, for what a receipt names (Money, rule 13), for every act of Money made for an agreement (Money, rule 4) and for an amount (Money, §2); and Development for how a cMIP is named and declares the tasks it fills and what it needs (the frame, §6; Development, rules 1 and 8, and §3, fields 2 and 14). An act of Agreements is checked by this part's rules, Money's, Envelopes', Text's and Identity's (the frame, §3); whether an act of another layer made for an agreement counts in its name is answered here (the frame, §3 and §4). Every act of Agreements finds its text as §3 says.

### 2. Definitions

A word in bold is defined where it first appears, here, in the frame or in the parts before; no word they define is defined again. An act, a signer, a fingerprint, an act id, a knot, a fork, a verifier, a client, an agreement, its root, Terms, a mandate, `for`, a Text act, a task, a socket, a cMIP, a Module, an anchoring, an anchored act and the answers are the frame's (the frame, §2, §4, §5 and §6); a receipt, an amount and a unit are Money's (the frame, §5; Money, §2); the bake and the relay are Envelopes' (Envelopes, §2; the frame, §7).

**The acts.**

- **Statement**: any act of Agreements other than Terms, made within an agreement: its `terms` names the Terms act. Its **kind** says what it is: assent, counter signature, contest, resolve, or a kind a cMIP defines (task 23). The frame's lowercase "statement", a header line whose value is shown (the frame, §7), is another word.
- **Assent**: a Statement by which its signer agrees to one Terms act. The Terms act is also its signer's assent to it (§3, "An author's first act").
- **Counter signature**: a Statement that cancels an earlier assent to one Terms act: its signer's own, or one made in the same party's name (5.4.5).
- **Contest**: a Statement of kind `contest`, or of a kind whose cMIP declares it a contest (task 23), made within an agreement, dissolved or not: its signer's word (5.14.1).
- **Resolve**: the Statement that resolves a fork, and nothing more (5.12.4).
- **The words** (of Terms): the Text act, public or private, that carries what Terms say, named in `body` by its act id and made before the Terms that name it (5.2.2). No rule of this part reads the words; the body's cMIP does (task 18).
- **Settlement**: a receipt, named by a Statement in `settlement` (5.9.1). Agreements names it and defines nothing of it.
- **Signature of an agreement**: an act made in an agreement's name, through a power its own Terms give (5.1.2). An act signed so is signed by that agreement.

**The parties.** The participants of an agreement are of two classes: the known parties, protected by their signatures or the signature scheme they agreed to (5.6); and the unknown parties, protected by 5.10.6.

- **Party**: one named in Terms, in one of three ways: as a signer, an identity, by its identity hash (Identity, §3); as a **role**, an entry of `parties` that is a spot, for someone not yet known, linked later to a signer or to an agreement (5.10); or as an agreement, by its root (5.1). Signers, and the signers and agreements that fill a spot, are the parties in whose name acts may count. An agreement named as a party need not sign to be named; where it has not signed, nothing counts in its name; where it signs, it signs by its own signature, as its own Terms require (5.1.2), and that signature counts in its parties' names as its own Terms say.
- **Author**: a party named as a signer, whose words the Terms are and who signs them (5.3.1); for Terms carrying `for`, as their completion's cMIP answers (5.1.1).
- **Known party**: a party the Terms name as a signer, or an agreement they name as a party, which signs as its own Terms require (5.1.2). The author is one.
- **Unknown party**: the holder of a filling who is no known party of the Terms that name its spot (5.10.6).
- **Spot**: a role's place among the parties, before and after it is filled. What it asks is in its socket's parameters (5.10.1); whether it still takes new identities is its cMIP's (task 22).
- **Filling**: a spot is **filled** when the cMIP its role names (task 22) says that a signer, or an agreement, is linked to it by a **proof**, the acts that cMIP reads to name them; a filling is one such link, tied to its proof and to the Terms that proof names (5.10.2). A spot may be filled more than once.
- **Counts in a signer's name**: said of an act where 5.6 says so.
- **Power**: an entry of `powers` saying that an act of a given kind or type, made for the agreement, counts in the agreement's name, and in its parties' names, when the cMIP in its socket (task 20) answers valid. Its **sort** is the kind of Statement it is for, or the act type of another layer, named as a **pair**: that layer's specification and the act type (§3). A filling gives no power (5.10.7).

**Dissolving, and forks.**

- **Line**: acts of which each names the one before it: one signer's acts within an agreement, by `previous` (5.7). A signer's acts across their whole life, by `prev`, are the frame's (the frame, §2).
- **Ending condition**, **condition** for short: the cMIP Terms name in `condition` (task 21), which answers whether the acts held meet it, valid or not valid (5.5.2). Where the field is empty, the default asks for the signature of every known party (5.5.2(e)). An act that would dissolve an agreement is an **attempt to dissolve** it.
- Dissolved or not dissolved, and met or not met, are the frame's words (the frame, §5): an agreement is dissolved or not dissolved, no state between, and is dissolved once its ending condition answers valid and no open obligation under it is not met or disputed; where one is disputed, whether it is dissolved is disputed, both sides named (5.5.3; 5.12.10). An **obligation** is what is owed under an agreement, by its Terms' words as the body's cMIP reads them (task 18): met or not met (5.5.3). New obligations are opened through unknown-party spots, until the spot's conditions apply (5.10.2).
- **Closing pointer**: a naming, in `closing_pointer` of a Terms act, of an earlier agreement by its root, saying two things and no more: that agreement is no longer valid, and it once existed. That is the pointer's claim: it dissolves that agreement only as 5.5.4 says, and is no reliance on it (5.13.2).
- A fork is the frame's (the frame, §2). In Agreements it is one of two: two attempts to dissolve one agreement, each respecting all signatures and conditions, neither proven first (5.5.5); or two acts of one signer's line naming the same previous act, whatever orders them (5.7.2). Three or more such acts are one fork. Each competing act is a **tip**; where the fork is of a line, the act both follow is the **shared act**, and a tip with what follows it in the line is a **branch**. Neither tip takes effect, and the earlier state stays, until the fork is resolved (5.12).
- **Set aside**: a tip is set aside when a resolve continues another tip; it never counted (5.12.4).
- **Built on a tip**: an act is built on a tip when it follows the tip in its line, or rests on the tip or on an act built on it, however many namings lie between; an act rests on another when it names it in `terms`, `for` or `relies_on`, or was made within or for an agreement of that act's branch (5.12.3, 5.12.6).
- **Shown after**: act B is shown after act A when the verifier holds acts, each naming the one before by fingerprint, that lead from B back to A (5.13.3).
- **Keeper**: a relay that Terms name in `keeper` as the **stated where** of the agreement's acts, so that the where itself can be checked (5.8). A keeper is named by an identifier and is not a cMIP: the keepers named are no task; the socket beside them is (task 24).
- The anchoring the Terms name is the one their field `anchoring` names (5.8.5).

**The answers.** A verifier of this part answers in the frame's words (the frame, §5), and of these things: shown, not shown and unchecked, of what the acts held establish; invalid, of an act in the cases §3 lists ("One fault, one rule"), in that order; valid or not valid, of every check made under a socket but one, and of two things more, an act of another layer for whose type the Terms give no power (5.6.1(b)) and an act shown after its agreement's dissolution (5.6.4); fork, where 5.5.5 and 5.7.2 say; dissolved or not dissolved of an agreement, and met or not met of an obligation, where 5.5.3 says; disputed, where 5.12.10 and 5.5.3 say, naming both sides as 5.12.10 says; and the qualifiers as shown, as anchored and per anchoring, and relied on, set aside, where 5.5.3, 5.8.5, 5.12.6 and 5.12.10 say. Where one answer would carry two qualifiers, a second answer is given beside the first, each with its own. **A task's output.** Every check made under a socket is one check, made by the core under the rules of the cMIP in that socket (the frame, §5): the completion (task 19), an act through a power (task 20), the ending condition (task 21), a filling and whether a spot still takes new identities (task 22), what a Statement of a kind states (task 23), an act at enough of the keepers (task 24), and whether an obligation is met (task 18). It is answered met or not met where it asks whether an obligation is met, dissolved or not dissolved of the agreement, and valid or not valid otherwise, naming the cMIP, or the default this part gives the socket, with the words "by default", and the ground the check gives; where it rests on the acts held, as shown; where the verifier lacks the cMIP, unchecked. Not shown is always given with its reason: among them, that an act not held and named by none held might establish it; that there is nothing to resolve; that no order is shown; that the Terms are not yet anchored (5.8.5). Bytes or fields at fault in their form never reach these rules: they are **not an Agreements act** (§3).

### 3. The data each act carries

Every format of this part is closed (the frame, §2): bytes outside it are not an Agreements act, answered under the rule of encoding 3 that gives the form at fault (case 1, below), and never reach §4. The acts are written as every act is (Envelopes, §3): the payload of a Terms act and of a Statement is a closed map with numbered fields, in deterministic CBOR, with the conventions of Identity's part (Identity, §3). Every field here is listed with the rules that read it; a field no rule reads is not here. Every socket holds a cMIP by fingerprint, with its parameters, which only that cMIP reads. An act of another layer, of a type a power's sort names, is read by this part for its `for` only: its other fields and its form are its own layer's; made for an agreement, it counts in the agreement's name where 5.6.1(b) says so, and is that layer's act, not one of the agreement's acts. A mark "(header: A1)" names the line of the header that translates the field for people (below); no rule reads the header.

**The specification an act names, and its type** (E2). Terms are type 0, a Statement type 1. The specification is written `AGREEMENTS`: this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text. Encoding 3 computes it as the core computes this document's fingerprint (`Spec::mir_file_hash`; Development, rule 26 and §3), and gives draft 26's own, `SPEC_DRAFT_26` (`7ddb3b11…`), as the value its vectors rest on (§6). Under `AGREEMENTS`, a type other than 0 or 1 is not an Agreements act; an act that names another specification is no act of this part, and gets no answer here (the frame, §2).

**The act around the payload** (E1, E3). A Terms act and a Statement are everyday acts: their outside names their signer and the binding of their signing key (Identity, §4.2), their inside carries `prev`, a position and a running summary, the next of all the signer's acts, a Text act included (Envelopes, rule 13), and they MAY be public or private. An act of this part MUST NOT carry `objects`: one that does is not an Agreements act (E3). It MAY carry `refs` and a hint (Envelopes, rules 6 and 20); `prev` and `refs` are knots, read by 5.13 as a naming in the payload is.

#### Kinds of value

Each field holds one kind of value (E5 to E18); a field holding another kind is not an Agreements act, under the rule that gives the field's form (case 1), save the two exceptions named by the table of this section, "Not an Agreements act, invalid, or not read", below.

- **A fingerprint** (E5) is `hash`, a byte string of exactly 32 bytes: an act (a Terms act, a Statement, a Text act, a receipt) by its act id; the root of an agreement by the act id of its Terms act; the words by the act id of the Text act that carries them; a cMIP, or another layer's specification, as Development names every specification: by the act id of the act that publishes it, or, a chapter of this document, by the chapter's name (Development, rules 1 and 26; the vectors' stand-ins, spec hashes, until the codemeister moves them: E28); a signer by its identity hash; a unit by the act id of its specification (Money, §2). A verifier cannot tell two kinds of fingerprint apart by their bytes: the field says which it is.
- **An identifier** (E6) of a keeper or of an anchoring is `hash`. A keeper's identifier is the relay's: its operator's identity (Envelopes, rule 26; the frame, §9), the 32 bytes being the operator's identity hash. *Stated cost:* the identifier cannot tell two relays of one operator apart, so Terms cannot name two relays of one operator as two keepers (E18). An anchoring's identifier is 32 bytes, key 9: it names the anchoring, by its Module and that Module's parameters (the frame, §6; Envelopes, §5); how the 32 bytes name them is the anchoring task's (Envelopes, task 11; §6).
- **A socket** (E7) is a cMIP and its parameters; a cMIP that takes no parameters is given `null` (E7); an empty socket is the field left out, and the default this part gives the field then applies.

```cddl
socket = [ cmip: any, params: any ]   ; exactly two items
```

- **The body** (E8) is the words, named by the act id of the Text act that carries them, and the socket of the cMIP that reads them (task 18):

```cddl
body = [ words: any, socket ]   ; words: the Text act's act id (E5)
```

- **A party** (E9) is named in one of three ways, told apart by its first item; **a role** (E10) is a closed map holding its spot socket (task 22), optional in the bytes because its lack is invalid, not a fault of form (5.10.1):

```cddl
party = [0, signer: hash]   ; a signer, by identity hash
      / [1, role]           ; a role (E10)
      / [2, root: hash]     ; an agreement, by its root
```

```cddl
role = {
  ? 2 => socket,    ; spot socket (task 22)
}
; keys 0 (sort) and 1 (what) retired, never given again under SPEC_DRAFT_26 (section 2)
```

- **Authors** (E13) are positions in `parties`, counted from 0; **a power** (E14) is its sort and its rule, the sort told apart by its CBOR major type alone (an unsigned integer one of the words, a byte string a cMIP's act id for a kind a cMIP defines, an array the pair); **a kind** (E15) is one of the words or a socket; **`previous`** (E17) is written as `prev` is:

```cddl
authors = [+ uint]   ; sorted, each once (E18)
```

```cddl
power = [ sort: 0 / 1 / 2 / 3 / hash / layer-type, rule: socket ]
; 0 assent, 1 counter_signature, 2 contest, 3 resolves; hash: the cMIP of a kind a cMIP defines (task 23);
; layer-type: an act type of another layer (below; E28)
; sort 4 (replaces) retired, never given again under SPEC_DRAFT_26 (section 2)

layer-type = [ spec: hash, type: uint ]   ; exactly two items: that layer's specification; the act type, numbered within it
```

```cddl
kind = 0 / 1 / 2 / 3 / [ cmip: hash, params: any ]   ; assent, counter_signature, contest, resolve, or a socket (task 23)
```

```cddl
previous = [] / [hash]   ; [] for none: the signer's first act in this agreement
```

- **The pair** (E14, E28): `spec` is that layer's specification, 32 bytes, and `type` the act type as the act format writes it (Envelopes, §3, inside key 1). A pair whose `spec` is this part's own specification is not an Agreements act (E28). What the pair names among the acts held is 5.2.6's. The grammar matches an act of another layer against the pair by the act's own `spec` and `type`; the pair's `spec` is a fingerprint, the name the act's own `spec` carries: a chapter's name, for an act of a layer of this document (Development, rule 26; the frame, §2), or the act id of the specification that defines the type (Development, rule 1), compared byte for byte with the act's `spec` field; the vectors' stand-ins are spec hashes of draft 12's form, labelled so (E28), until the codemeister moves them at the one re-signing (§6). *Stated cost:* until then, 5.2.6 finds no held act in real use, and every pair gets the "not held" note.
- **Lists** (E18). A list field holds one or more entries: an empty list is not an Agreements act, save `previous`, which writes none as `[]`. `authors`, `relies_on`, `powers`, `resolves`, `keeper` and `closing_pointer` are sets: their entries in the bytewise lexicographic order of their deterministic encodings, each once; an entry out of order, or twice, is not an Agreements act. `parties` keeps the writer's order, because positions in it are named; the same party twice in it, by the same bytes, is not an Agreements act. One root in both `closing_pointer` and `relies_on` of the same Terms is not an Agreements act.
- Every text string anywhere in an act, a socket's parameters and a Statement's content included, is canonical text (Envelopes, rule 5).

#### Terms (type 0)

| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `parties` | yes | each party: a signer; or a role, with its spot socket (task 22); or an agreement, by its root. Each party is named once; a spot that several fill is one role, filled more than once (5.10) (header: A1) | 5.1, 5.4, 5.5, 5.6, 5.10, 5.14 |
| `authors` | yes | one or more of the parties, each by its position among the parties, each named as a signer (5.3.1) | 5.3, 5.10 |
| `body` | yes | the act id of the Text act that carries the words (5.2), and the socket of the cMIP that says how to read them (task 18); the act id names an act, not a cMIP, and is no task (header: C4; D1 for its socket) | 5.2, 5.13 |
| `relies_on` | if anything else is used | fingerprints of every other piece the Terms use, and of every act they relied on; the words and the body's cMIP, which `body` names, are not other pieces (header: C5) | 5.2, 5.13 |
| `closing_pointer` | no | the root of each earlier agreement these Terms say is no longer valid, and that it once existed: the only field whose naming attempts to dissolve another agreement (header: C5) | 5.5, 5.13 |
| `completion` | no | a socket (task 19): the cMIP saying which assents complete the Terms; empty means, for Terms that carry no `for`, the default of 5.4.1 (header: D1) | 5.4, 5.10 |
| `powers` | no | a list of powers, each a sort and a socket (task 20). A power whose sort is a kind a cMIP defines is for every Statement whose kind names that cMIP, whatever parameters the kind carries; one whose sort is a pair is for every act of that type made for this agreement. Where these Terms give two or more powers of one sort, an act they are for counts where the cMIP in any one of their sockets answers valid (5.6). Of two acts of another layer, of one type, made for this agreement, which counts in its name is that cMIP's answer; where both count, both are shown, and no rule chooses. A power may name whether its holder may end it (header: D1) | 5.6, 5.12, 5.14 |
| `keeper` | no | one keeper or several, each by its identifier (E6); not a task. Beside them, the keepers' socket (task 24): the cMIP that says at how many of them an act must be; empty means every keeper named (5.8.3) (header: A7) | 5.4, 5.5, 5.8 |
| `anchoring` | no | the anchoring this agreement's acts are anchored to, by its identifier (E6; Envelopes, task 11) (header: A4) | 5.5, 5.8 |
| `bake` | no | the act id of the bake these Terms are for (header: A5) | Envelopes (§4.8) |
| `bake_at` | exactly when `bake` is present | the act of that bake's chain these Terms relied on (5.13). Terms that name the bake name it in both fields. What follows from the act it names is Envelopes' (header: C5) | Envelopes (§4.5) |
| `condition` | no | a socket (task 21): the ending condition (5.5.2). Empty means the default, the signature of every known party (5.5.2(e)) (header: A3, D1) | 5.5, 5.6, 5.10, 5.12 |
| `amount` | no | the price, in Money's form (Money, §2) (5.9.2) (header: A6) | 5.9 |
| `previous` | yes | the signer's previous act in this agreement, or none: for a Terms act, none, since it is its signer's first act within it (5.7) | 5.7, 5.12 |
| `for` | no | the frame's common field, at the inside's key 11 (Envelopes, §3), not in the payload: the root of the agreement in whose name these Terms are made, an agreement authoring them (5.1.1) (header: A2) | 5.1 |

```cddl
terms = {
  ? 2 => [+ party],        ; parties, in the writer's order (header: A1)
  ? 3 => [+ uint],         ; authors: positions in parties
  ? 4 => body,             ; body: [words, socket]; words: the Text act's act id (E8) (header: C4; D1 for its socket)
  ? 5 => [+ any],          ; relies_on: fingerprints; an entry that is not one is not read (5.2.3) (header: C5)
  ? 6 => socket,           ; completion (task 19); absent: 5.4.1's default, for Terms with no `for` (header: D1)
  ? 7 => [+ power],        ; powers: [sort, rule] (task 20) (header: D1)
  ? 8 => keeper,           ; keeper: one keeper or several, by identifier (E6): always a list, sorted (below) (header: A7)
  ? 9 => hash,             ; anchoring, by identifier (E6) (header: A4)
  ? 11 => hash,            ; bake: the bake's act id (header: A5)
  ? 12 => hash,            ; bake_at: the act of the bake's chain these Terms cite (header: C5)
  ? 13 => socket,          ; condition (task 21): the ending condition; absent: every known party (5.5.2(e)) (header: A3, D1)
  19 => [] / [hash],       ; previous
  ? 20 => socket,          ; the keepers' socket (task 24): only beside key 8; absent: every keeper named (5.8.3) (header: A7)
  ? 21 => [+ hash],        ; closing_pointer: the roots it attempts to dissolve, sorted, each once (E18) (header: C5)
  ? 22 => amount,          ; amount: the price, Money's form (below) (header: A6)
}
; retired, never given again under SPEC_DRAFT_26 (section 2): 0, 1, 10, 14, 15, 16, 17, 18

amount = [ unit: hash, value: uint ]   ; Money's form: unit, the act id of the unit's specification; value in its smallest part
```

```cddl
keeper = [+ hash]              ; one keeper is a list of one; sorted, each keeper once (E18)
```

**Presence** (E19). `parties`, `authors`, `body` and `previous` are required; `bake_at` is written exactly when `bake` is, and the keepers' socket (key 20) only beside `keeper` (key 8): one without the other is not an Agreements act. Every other field is optional. A `keeper` present and holding no keeper, a bare `hash` in key 8, and `amount` holding anything but Money's form are not an Agreements act (E6, E18, E19). A key the map does not list, a retired key among them (keys 0, 1, 10, 14, 15, 16, 17 and 18), is not an Agreements act (E4): a retired key is never given again.

#### Statement (type 1)

| Field | Required | What it holds | Read by |
| --- | --- | --- | --- |
| `terms` | yes | the Terms act it is made within, by act id (header: C4, C5) | 5.2, 5.4, 5.5, 5.6, 5.7, 5.14 |
| `kind` | yes | `assent`, `counter_signature`, `contest`, `resolve`, or a socket (task 23): the cMIP that says what a Statement of this kind states. A Statement of such a kind whose cMIP declares it a contest is read by 5.14.1's standing (header: C3; D1 where it is a socket) | 5.4, 5.5, 5.6, 5.14, task 23 |
| `content` | as the kind requires | what is stated, by fingerprint or inline as the kind says | task 23 |
| `role` | in an assent that fills a spot | the position, among the parties of the Terms its `terms` names, of the role whose spot it fills (5.10.2) (header: A8) | 5.10 |
| `for` | no | the frame's common field, at the inside's key 11 (Envelopes, §3), not in the payload: the root of the agreement the act is made for: the agreement in whose name it counts, where 5.6 says so; never a signer (the frame, §4). The power is read from that agreement's own Terms, which its root names (header: A2) | 5.1, 5.6, 5.8, 5.12, 5.14 |
| `previous` | yes | the signer's previous act in this agreement, or none | 5.7 |
| `relies_on` | if anything else was relied on | every act, of this agreement or another, that this act relied on and names in no other field. An entry another field also names is read once, as one naming (header: C5) | 5.13 |
| `settlement` | no | the receipt this act is tied to, by act id (header: C5) | 5.9 |
| `resolves` | in a Statement of kind `resolve`, and in no other | the list of the tips' ids of a fork. A Statement of kind `resolve` carries `terms`, `kind`, `previous`, `resolves` and `continues`, and MAY carry `for` (a resolve made for the agreement through a power to resolve, 5.12), `relies_on` and `settlement`; it carries no `content` (header: C5) | 5.12 |
| `continues` | in a Statement of kind `resolve`, and in no other | one of the entries of `resolves`: the tip that continues. A `continues` that is not one of them is not an Agreements act (header: C5) | 5.12 |

```cddl
statement = {
  1 => hash,               ; terms: the Terms act it is made within (header: C4, C5)
  2 => kind,               ; E15 (header: C3; D1 where it is a socket)
  ? 3 => any,              ; content: as the kind requires; never for 0, 1 or 3
  6 => [] / [hash],        ; previous
  ? 8 => [+ any],          ; relies_on: an entry that is not a fingerprint is not read (header: C5)
  ? 9 => hash,             ; settlement: the Money act it is tied to (header: C5)
  ? 10 => [+ hash],        ; resolves: the list of the tips' ids; exactly for kind 3 (header: C5)
  ? 11 => hash,            ; continues: one of the entries of 10; exactly for kind 3 (header: C5)
  ? 12 => uint,            ; role: the role's position in the parties of the Terms key 1 names; only in kind 0, an assent
}
; retired, never given again under SPEC_DRAFT_26 (section 2): 0, 5, 7; and 4, `for`, moved to the inside's key 11 (below)
```

**Presence, in a Statement** (E20). `terms`, `kind` and `previous` are required. `role` is written only in an assent; `content` is left out for an assent, a counter signature and a resolve, and is optional, any value, for a contest and for a kind a cMIP defines; `resolves` and `continues` are written together, exactly in a resolve. Any of these otherwise, and a retired key (0, 4, 5 or 7), is not an Agreements act (E4, E20). An assent's `content` is empty: its `terms` is what it agrees to; an assent MAY carry `for`, which is how an agreement that is a party signs by each of its signers (5.1.2). A counter signature's `terms` names the Terms whose assent it cancels (5.4). A contest's `terms` names the Terms of the agreement it is made within, dissolved or not (5.14); no rule of this part reads its `content`.

**`for` is one field** (the MOR lead's reading of the ledger's entry of 1 December, its heading and "Arrived at" line, the lead's; to check: Nobody, allegedly's to read). Terms and Statements carry `for` as every act but an act of Identity does: the frame's common field (the frame, §4), at the inside's key 11 (Envelopes, §3), the root of the agreement the act is made for, by the act id of its Terms act. A Statement's own `for`, encoding 3's payload key 4 in the form `[2, root]` (E11), is retired, never given again. This is the one move of bytes from encoding 3; every format line it changes is listed for the codemeister, who regenerates the vectors.

**One signing of an agreement** (E24; 5.1.2). An agreement that signs by all its signers signs by one act of each: Statements whose payloads have the same bytes under the payload's keys 1, 2, 3, 9, 10, 11 (`continues`) and 12, a key absent in one being absent in the other, and which carry the same `for`, at the inside's key 11, not the payload's; their `previous` and `relies_on` may differ.

**An author's first act.** The act that publishes Terms is its signer's assent to them: it is the assent counted in that signer's name, and the signer does not assent to them again. For Terms carrying `for`, whose assent that act is, is their completion's cMIP's answer (5.1.1). The other parties assent later, each in an act of their own. The Terms act is its signer's first act within the agreement (5.7): that signer's next act there, whatever it is, names it in `previous`. A party that has made no act within the agreement yet names none.

#### Not an Agreements act, invalid, or not read

Each field holds one kind of value, given in its row. A form at fault is answered so (§4.1 of draft 26):

| The form at fault | The answer |
| --- | --- |
| Bytes that cannot be read as an act; a field these tables do not give; a required field lacking; a field allowed only beside another (`bake_at` beside `bake`, `continues` beside `resolves`, the keepers' socket beside `keeper`) without it; a field the act does not carry, being what it is (`resolves` or `continues` on a Statement of another kind than `resolve`; `role` on a Statement of another kind than `assent`); the same party named twice; a `keeper` present and holding no keeper (E18); one root in both `closing_pointer` and `relies_on` of the same Terms (E18); a field holding another kind than its own, a socket not written as a socket and a power's sort that is neither one of its words, nor a fingerprint among them, nor the pair that names another layer's act type | not an Agreements act (case 1): it never reaches the rules of §4 |
| A `body`, or a cMIP in a socket (a role's spot included), held in a socket's own place and not named by fingerprint | the Terms **invalid**, under 5.2.1 and no other rule (cases 2 and 3) |
| An entry of `relies_on` that is not a fingerprint | not read (5.2.3): no knot, and no fault |

**One fault, one rule.** Where one fault fits two rules, it is answered under one, and a verifier that finds several faults in one act names the first, in this order.

- *Case 1. Not an Agreements act*, under the rule of encoding 3 that gives the form at fault: each form the first row above names. None of these reaches §4.
- *Case 2. Invalid*, under 5.2: the body's words, then the cMIP of the body's socket, of `completion`, of `condition`, and of each power's socket, in the order of `powers`, and of the keepers' socket, not named by fingerprint; then the act `body` names (5.2.2), and the act each power's pair names as a specification (5.2.6), in the order of `powers`, held and no specification. Where such an act is not held, or cannot be opened, there is no case: the note of what is lacking names 5.2.5 for `body`, 5.2.6 for a pair's specification.
- *Case 3. Invalid*, for each role in `parties`, in their order: its spot's cMIP lacking (5.10), or not named by fingerprint (5.2).
- *Case 5. Invalid*, under 5.3: Terms whose `authors` name a party named by role or as an agreement, or one who is not one of their parties, in the order of `authors`; then Terms whose signer is not one of the parties they name as signers.
- *Case 6. Invalid*, under 5.7: an act whose `previous` names, among the acts held, anything that is not an act of the same signer within the same agreement.
- *Case 7. Invalid*, under 5.8.4: Terms that do not supply what a cMIP they name declares it needs.
- *Case 8. Invalid*, under 5.8.6: a condition that leans on an anchoring the Terms do not state, or on another anchoring than theirs.
- *Case 9. Invalid*, under 5.2.4: a Statement whose route reaches no text. A Terms act whose `body` reaches none is case 2.

#### The header lines

Every act of this part carries header lines (the frame, §7). Agreements' own lines, after the common lines:

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| A1 | `parties` | Terms, `parties` | statement: the list, in its order, with pointers inside | always on Terms | for each party, `party` and its position, a comma, a space, then one of: `signer` and its `mid`; `spot`, and `under` and the cMIP of its spot, what the spot asks being that cMIP's parameters (task 22), shown through the spot's D group; or `agreement` and its root, `mact` |
| A2 | `for` | the frame's common field, at the inside's key 11 (the frame, §4; Envelopes, §3), of every act of the four layers that carries it: a common line (the frame, §7) | pointer: the agreement in whose name the act claims to count | wherever `for` is present | `agreement` and its root, `mact`: the agreement the act is made for, in whose name it claims to count (5.6.3); never a person, and never `you` of its signer, in whose own name the act is not made. Its power is read from that agreement's own Terms, which the root names (5.1.2): no second fingerprint. It states the claim only. Beside it, the verifier's answer, shown by the client and never written in a header: of an Agreements act, valid, naming the cMIP of the power's socket (task 20), or not valid (5.6.1(b)); of a Money act, Money's answer, shown, naming the agreement (Money, rule 4), and Agreements' answer, valid naming the cMIP, or not valid, and, where the agreement's Terms give no power for an act of that type, not valid, naming those Terms as what it was checked under, with the reason "these Terms give no power for an act of this type" (5.1.2, 5.6.1(b)): where both answer, two answers, each marked as its layer's, never one |
| A3 | `ending` | Terms, `condition` | statement, with a pointer: the cMIP | always on Terms | `conditions exist under` and the cMIP's `mspec`; or `empty`, written only where the socket holds no cMIP. Never what the conditions are. A client MAY label `empty` with the default, marked "by default", beside the line; a default a cMIP gives itself is never so labelled. Whether the agreement is dissolved, not dissolved or disputed, with its reason (for disputed, both sides, as 5.12.10 says), where a dissolution stands, and whether an obligation is met or not met, are the verifier's answers (5.5.3), which a client MAY show beside the line in those words and never writes in a header; met or not met, the body's cMIP's answer (task 18), also beside the D1 line of the body's socket |
| A4 | `anchoring` | Terms, `anchoring` | pointer: the anchoring the Terms name (Envelopes, task 11) | always on Terms | the anchoring the Terms name, by its identifier, in the form the anchoring task fixes (5.8.5; Envelopes, task 11); `none` where `anchoring` is absent. Where the Terms name an anchoring, an act that would dissolve the agreement counts only once anchored to it (5.5.5): an answer of the verifier, never a line |
| A5 | `bake` | Terms, `bake` | pointer: the bake the Terms are for | wherever present | `mact` |
| A6 | `amount` | Terms, `amount` (5.9.2), one per Terms; Money's invoice and receipt, `amount` (Money, M4) | statement: on Terms, the price; on Money's acts, the amount | wherever present | Money's amount: its value in the unit's smallest part, a space, then the unit's `mact` (its specification). On a receipt the line is shown, not compared (Money, M4) |
| A7 | `keepers` | Terms, `keeper`, and the keepers' socket beside it (task 24) | pointers: each keeper, and the cMIP | always on Terms | each keeper's identifier, in the form E6 fixes, separated by `; `; then `; at how many: under` and the cMIP's `mspec`, or `; at how many: empty`; `none` alone where `keeper` is absent, the keepers' socket being then absent too. The number is in the cMIP's parameters, shown by the cMIP's D5 line |
| A8 | `role` | Statement, `role` | statement | wherever present | `party` and the position of the role whose spot the assent fills, among the parties of the Terms its `terms` names |

**The route to a text** (the frame, §4, C4). A Terms act finds its text directly, by `body`, the Text act that carries its words (5.2.2); a Statement through the Terms its `terms` names, by their `body` (5.2.4). An act whose route reaches no text is invalid (5.2.4); where the route runs through an act the verifier does not hold, or holds and cannot open (Envelopes, rule 10), unchecked.

**Line C5.** The fields of this part that C5 names (the frame, §7): a Terms act's `relies_on`, `closing_pointer` and `bake_at`; a Statement's `terms`, `relies_on`, `settlement`, `resolves` and `continues`. The words a client writes for an entry of `closing_pointer` tell it from an entry of `relies_on`: the two namings say opposite things (5.13.2). `previous` is a field of the signer's own line, never an entry of C5.

**Matching** (the frame, §7). An act of this part with no block of its own is compared with the block of the nearest act on its route that has one: a Statement with its Terms' block, each of its lines but C1 to C5 and A2 against the line of the same name there, a D group against the group whose D1 names the same cMIP, and an A8 against the A1 entry at the position it names, matching only where that entry is a `spot`; its common lines, A2, and a D group whose cMIP no group there names, are shown, not compared.

**No line**, beyond the frame's list: an agreement's authors (`authors`), which stay in the bytes; a settlement or a closing pointer as a line of its own (each is an entry of C5); and every answer of a verifier: dissolved or not dissolved, met or not met, disputed, a fork, an answer relied on, set aside.

### 4. The validity rules

Rules keep draft 26's numbers, 5.n.m, under this §4. The answers are the frame's (the frame, §5), said of this part's things as §2 says.

#### 5.1 An agreement as a party

- **5.1.1** Terms MAY name a party as an agreement, by its root. Terms MAY carry `for`, naming an agreement by its root (the frame, §4; §3): an agreement may author Terms. Whether Terms carrying `for` are that agreement's is answered by the cMIP in their `completion` socket (task 19); 5.1.2's fallback is for Statements and does not reach them.
- **5.1.2** **An agreement's signature.** An act is signed by an agreement x when its `for` names x, by its root; x's Terms, which that root names, are complete (5.4.1) and not dissolved (5.5.3), and give a power for acts of that kind, or of that type (§3); and the cMIP in that power's socket (task 20), applied to the acts held, answers valid (where they give two or more powers for that kind or type, any one of them). The power is read from x's own Terms, and from no other Terms. Where x's Terms give no such power, x signs by every one of its signers: one act by each of them, its `for` naming x, x's Terms complete and not dissolved. That is for Statements: an act of another layer is x's only through a power, and where x's Terms give none for its type it is not x's: **not valid**, naming x's Terms, with no qualifier (5.6.1(b)). **Which acts are one signing.** Those acts are one signing of x where they are the same act but for their signer and their place in that signer's own line; their `previous` and `relies_on` may differ (§3, E24). x has signed once an act so matched is held from every one of its signers; until then x is **not shown** as having signed, **as shown**. **One level.** Its signers are the parties its own Terms name as signers. A party it names as an agreement is not one of them, and neither are that agreement's signers: these rules MUST NOT be read as making an agreement's signing need the signature of anyone inside an agreement it names, unless its own Terms say so. A verifier reads what they require from that agreement's Terms (5.4); where it lacks them, the answer is **unchecked**.

#### 5.2 The words, and what the Terms use

- **5.2.1** The `body`, every piece in `relies_on`, and every cMIP named anywhere in a Terms act MUST be named by fingerprint.
- **5.2.2** **The words are a Text act.** The words of Terms MUST be a Text act (Text, rule 14), public or private, and the Terms MUST name it in `body` by its act id, beside the socket of the cMIP that reads it (task 18). The Text act comes first: Terms can name only an act that already exists, and naming it by its act id is all that this asks of them. Where the act `body` names is held and is not a Text act, the Terms are **invalid**. A Text act invalid under Text's own rules is no Text act here. These rules read that act id as any fingerprint (5.2.1); they do not read the words.
- **5.2.3** Anything a Terms act refers to in another way is not part of those Terms, and a verifier MUST NOT read it as part of them. An entry of `relies_on` that is not a fingerprint is not read, is no knot, and does not make the Terms invalid; a verifier names each entry it did not read.
- **5.2.4** **Every act finds its text.** A Terms act finds its text directly, by `body` (5.2.2); a Statement, through the Terms its `terms` names, by their `body`. An act whose fields reach no text is **invalid**; one whose route runs through an act the verifier does not hold is **unchecked**.
- **5.2.5** **Words not held.** Where the act `body` names is not held, or is held and cannot be opened, whether the Terms are invalid under 5.2.2 is **unchecked**, with a note of what is lacking; where several acts are checked together, the note names each. Where that act is one its signer's rotation left out or disowned (Identity, rule 34), the Terms stand, and whether they are invalid under 5.2.2 is **unchecked**, with that reason; whether they are disputed is 5.12.10's, an answer of **disputed** naming both sides as 5.12.10 says: words whose signer's rotation left them out or disowned them, on which another party's assent rests (it names the Terms in `terms`, and the Terms name the words in `body`), are **disputed**, both sides named, by 5.12.10's own terms.
- **5.2.6** **A specification, named as Development names it.** The specification a power's sort names in its pair (§3) is named as Development names every specification: by a chapter's name, or by the act id of the act of Development that publishes it (Development, rules 1 and 26). Where it names an act that is held, opens and is no specification (Development, §2), the Terms are **invalid**, as 5.2.2 says of `body` (case 2). Where the act it names is not held, or cannot be opened, the Terms are **unchecked** as to it, with a note of what is lacking, as 5.2.5 says of the words.

#### 5.3 Authors

- **5.3.1** `authors` MUST name one or more of the parties these Terms name, each named as a signer: never a party named by role, and never one named as an agreement. Terms whose `authors` name a party named by role or as an agreement, or one who is not one of their parties, are **invalid**; so are Terms whose signer is not one of the parties they name as signers. The signer of a Terms act is its first author, whether or not `authors` names them: `authors` names the other authors, and MAY name the signer too; no Terms are invalid for leaving their signer out of it. The other authors sign by assents of their own, made after the Terms act (§3, "An author's first act"; 5.4). For Terms carrying `for`, whether their signer must be one of their parties, and whose author the signer is, are their completion's cMIP's answer (5.1.1), not this rule's.

#### 5.4 The completion, and what an assent counts for

- **5.4.1** **The completion.** Terms are **complete** when the assents their `completion` socket requires are present: the check made under its cMIP (task 19) answers valid, naming it. Where they carry no `completion`, they are complete when there is an assent to them in the name of every party they name as a signer, the Terms act itself being its signer's (§3), and a party named as an agreement is not counted; the answer names the default, with the words "by default"; where one is lacking, the Terms are **not shown** as complete, naming the default in the same way, and never **not valid**: the missing assent may exist. The ending condition's default counts a party named as an agreement (5.5.2(e)); this default does not. Terms carrying `for` are complete only as their completion's cMIP answers (5.1.1): this default does not reach them.
- **5.4.3** **What an assent counts for.** An assent counts in its signer's name only while the Terms it names are complete (5.4.1) and the agreement is not dissolved (5.5.3). An unknown party's assent, which the proof of its filling holds, is read as 5.10.6 says.
- **5.4.5** **What a counter signature cancels.** A counter signature is a Statement of kind `counter_signature` whose `terms` names the Terms an assent names, and which cancels that assent, and no one else's: an assent so cancelled is not counted by 5.4.1. It sets nothing aside: the assent stays an act, readable, **shown** with the counter signature that cancels it. It cancels only where it is not shown after the assents that complete the Terms (5.4.1): one shown after them comes after the completion, and cancels nothing. Where it cancels, the Terms are **not shown** as complete until a new assent.

#### 5.5 The ending condition, and the closing pointer

- **5.5.1** **No versions.** Terms are never replaced. An agreement has one Terms act, and is dissolved or not dissolved (5.5.3). No act changes what its Terms say: what its parties want changed is its dissolution and a new agreement, whose Terms MAY carry a closing pointer to it (5.5.4). A verifier MUST NOT read any act as changing the Terms of an agreement, or as making one agreement go on as another.
- **5.5.2** **The ending condition: valid or not valid.** Terms MAY name in `condition` (task 21) a cMIP, by fingerprint (5.2.1), with its parameters: their ending condition. These rules read one thing of it: asked whether the acts held meet it, **valid** or **not valid**, the one check the core makes under that cMIP's rules, which the answer names. Which acts meet it, and whose signatures they need, are that cMIP's to specify.
  - (a) **What it is given.** The Terms that name it, and the acts held, among them the acts that would dissolve the agreement and the signatures counted on them: the assents counted for complete Terms that carry a closing pointer naming it (5.5.4), and Statements made within it of a kind that would dissolve it; and the answers of the anchoring the Terms name (5.8.5). Each closing pointer is one attempt, read alone; Statements of every kind that would dissolve it are read together. An act that is not at the stated where is not among them (5.8.2), nor an act in a tip that has stopped (5.12.3), nor, where the Terms name an anchoring, an act not yet anchored to it (5.5.5), and the verifier says which it left out and why. A condition that needs an anchoring or a keeper is given one only where the Terms name it (5.8.4).
  - (c) **Not valid.** Where the cMIP answers not valid, those acts do not meet it, whoever signed them. A verifier MUST answer **not valid**, and MUST name the condition's cMIP as what it was checked under, with the ground the cMIP gives: an act, with who signed it, or what it read from the anchoring the Terms name, **as anchored**. It has no other ground: no reader's anchoring answers for the Terms.
  - (d) **Valid.** Where the cMIP answers valid, the verifier answers **valid**, named and qualified in the same way, and the ending condition is met; whether the agreement is dissolved is 5.5.3's. It is the whole answer about whether the ending condition is met, who must sign included: nothing more is asked of the ending's signatures, and no power is read for it (5.6).
  - (e) **The default ending condition.** Where Terms name no ending condition, it is met where every known party has signed an act that would dissolve the agreement (5.5.4; (a)). A party named as an agreement is among them whether or not it has ever signed: how it signs is 5.1.2's. A verifier answers **valid**, naming the default as what it was checked under, with the words "by default", where an act in the name of each of them is held; where one is lacking it answers **not shown**, naming the default in the same way, and never **not valid**: the missing act may exist. The parties' own ending condition, where they signed one, replaces this default. These rules name no Statement kind that would dissolve an agreement: a kind that does is a cMIP's (task 23), and an agreement dissolved without a new agreement is dissolved by a Statement of such a kind. *Stated cost:* the default needs every known party's signature, so it can never be met once one of them can no longer sign (the MOR lead's wording; to check: Nobody, allegedly's to read).
  - (g) Where the verifier lacks the cMIP, whether the ending condition is met is **unchecked**, and so is every answer that rests on it.
- **5.5.3** **Dissolved or not dissolved.** An agreement is dissolved or not dissolved; no state lies between. It is dissolved once its ending condition answers valid (5.5.2) and no open obligation under it is not met or disputed. **Met or not met.** Obligations under it are met or not met, as the body's cMIP answers (task 18). If open obligations are not met, the agreement cannot be dissolved, whatever its ending condition says: where that cMIP answers not met, a verifier answers **not dissolved**, with the reason "an open obligation is not met". Without that cMIP, whether an obligation is met is **unchecked**; where it gives no part about obligations, which task 18 asks of every body's cMIP, "none" being an answer, a verifier answers **not shown** for the dissolution, with the reason that the body gives no such part; where the acts held do not show that no open obligation is not met, **not shown**, with the reason, and never a yes. **Disputed.** An obligation that is disputed (5.12.10) is neither met nor not met. Where the ending condition answers valid and an open obligation under the agreement is disputed, a verifier states that the ending condition is met, and by which signatures (5.5.2(d)); states that the obligation is disputed, naming who disowned, with the rotation, and who relied, with the act (5.12.10); and answers **disputed** for whether the agreement is dissolved. **Not dissolved** stays for an open obligation that is not met. Nothing made within an agreement after it is dissolved counts under it, but as 5.14.1 says. **Where a dissolution stands.** A dissolution stands at the later of the acts that meet the ending condition and the ground the body's cMIP gives for the last obligation met; where the Terms name an anchoring, as anchored to it (5.5.5). **Answers of absence.** That an agreement is not dissolved, that no act that would dissolve it exists, that no open obligation is not met: each is given as far as the acts held show, **as shown**, naming how many keepers it rests on, and never as a proof that nothing came after (the frame, §5).
- **5.5.4** **The closing pointer.** Terms MAY carry, in `closing_pointer`, one or more closing pointers, each naming an earlier agreement by its root. A closing pointer dissolves the agreement it names only where its signatures meet that agreement's ending condition (5.5.2), and as 5.5.3 says: its signatures are the assents to the Terms that carry it, each counted in the name 5.6.1 counts it in, the Terms act being its signer's (5.4.1; for Terms carrying `for`, 5.1.1); its signers are the parties those Terms name as signers or as agreements, never a filling. It counts once those Terms are complete (5.4.1), and not before. Whether it meets that condition is answered as 5.5.2 says, naming the cMIP, or the default, it was checked under. Each pointer meets its own agreement's ending condition, and dissolves that agreement alone. It counts wherever the Terms that carry it are kept: the where the agreement it names states is not asked for the pointer, which is an act of the new agreement.
- **5.5.5** **Two attempts to dissolve.** Of two acts that would each dissolve the same agreement, each meeting its ending condition with the other left out, whichever can be proven to be first, respecting all signatures and conditions, is the official one; the later dissolves nothing, and an act that names the agreement after it is dissolved is read as 5.5.3 says. **An anchored agreement dissolves anchored.** Where the Terms name an anchoring, an act that would dissolve the agreement counts only once anchored to it, and the anchoring orders two such acts: they are no fork (5.8.5). Two anchored at the same point are the anchoring's to order; where it cannot, the anchoring task's to answer (Envelopes, task 11). Where they name none, knots alone order them (5.13): one attempt, B, is shown after the other, A, where B meets the ending condition only when signatures shown after A's acts are counted, and does not meet it without them. Two attempts ordered both ways by their signers' own lines are a fork, unless the anchoring the Terms name orders them. Where neither is proven first, the two are a **fork** (5.12): neither dissolves the agreement until the fork is resolved (5.12.4, 5.12.5). Where the acts that could show the order need an act named in a field of an act held, and the verifier does not hold it, the order is **unchecked** (5.13.3). An act that is not at the stated where makes no fork (5.8.2).

#### 5.6 In whose name an act counts

- **5.6.1** An act counts in a signer's name if, and only if (Terms carrying `for` aside: 5.1.1):
  - (a) they signed it in their own name (an act made for an agreement through a power is not made in its signer's own name: 5.6.3), or
  - (b) the act's `for` names an agreement whose Terms carry their own assent, counted in their name, as a known party of them (5.1.2); those Terms were complete (5.4.1) and not dissolved when the act was made, as 5.6.4 places it; they give a power for acts of this kind, or of this type (§3); and the cMIP in that power's socket (task 20), applied to the acts held, answers valid (where those Terms give two or more powers for that kind or type, any one of them). `for` names an agreement, never a person: no Terms give a power to act in a known party's own name. A filling gives no power (5.10.7). Where the agreement's Terms give no power and it signs by every one of its signers (5.1.2), each of those acts counts in its signer's name as their signature of the agreement's act. An act of another layer made for an agreement whose Terms give no power for an act of its type counts in no name: the answer is **not valid**, naming the Terms as what it was checked under, with the reason "these Terms give no power for an act of this type". Where they give a power for its type and no cMIP of such a power answers valid for it, the answer is **not valid**, naming the cMIP; or
  - (c) the act would dissolve an agreement of which they are a known party, meeting its ending condition (5.5.2): it counts in their name as that, as that agreement's ending condition says, and as nothing else in the act: Terms that carry a closing pointer count only in their own signers' names (5.5.4). No such act counts in an unknown party's name (5.10.6).
- **5.6.3** An act with no `for` is made in its signer's own name only, and MUST NOT later be counted as made for anyone else (the frame, §4). An act with `for` is made for the agreement its `for` names, acting through the powers its Terms give (5.1.2), and counts only as 5.6.1(b) says: in that agreement's name, as its Terms say, and so in the names of the parties whose assents those Terms carry; never in its signer's own name, and never in the name of a person. Terms carrying `for` count, in the agreement's name or their signer's, only as 5.1.1 says. Where that agreement signs by every one of its signers (5.1.2), each of those acts counts in its signer's name as 5.6.1(b) says. A party cannot later delegate to another within an agreement they are in: a party that wants a delegate is, from the start, an agreement as a party (5.1), a mandate (the frame, §4).
- **5.6.4** **An act through a power whose agreement is dissolved.** Where an act counts in a name through `for` only through Terms whose agreement is dissolved (5.5.3), it counts if it was made before the agreement was dissolved, and not if it was made after, the dissolution standing where 5.5.3 says. A verifier MUST answer from knots (5.13), **as shown**: the act counts where acts enough for the agreement to be dissolved (5.5.3) are shown after it; it does not count where it is shown after such acts, and the answer is **not valid**, naming 5.6.4. For an ending by the anchoring the Terms name, the act's place against it is shown only by its own anchoring to that anchoring (5.8.5), **as anchored**; an act not anchored to it is **not shown** as counting through those Terms, **as anchored**, with the reason that it is not anchored to the anchoring the Terms name (the MOR lead's answer; to check: Nobody, allegedly's to read). Only where nothing shows their order is the act **not shown** as counting through those Terms, and nothing more.

#### 5.7 A signer's own line

- **5.7.1** Every act within an agreement MUST name in `previous` its signer's previous act within the same agreement, or none if it is the signer's first. A signer's line starts afresh in each agreement: the first act of a signer within a new agreement names none, whatever that signer made within an agreement its closing pointer names. An act whose `previous` names, among the acts held, anything that is not an act of the same signer within the same agreement (an act of another signer, or of another agreement; a receipt; any record that is no Terms act and no Statement, an act held that is not an Agreements act among them) is **invalid**. Where `previous` names nothing the verifier holds, or names an act the verifier holds and cannot open, the act counts, and the verifier shows that signer's line as **unchecked** before it. Whether two acts of a line are a fork, and whether a line is unchecked before an act, are answered from the acts held, **as shown**. Whether anything is later in a line is an answer of absence, and is given as 5.5.3 says.
- **5.7.2** Two acts by one signer within one agreement that name the same `previous` (or that both name none) are a fork. A verifier holding both MUST answer **fork** for that signer. Where the Terms name keepers, an act that is not at the stated where is no act of the agreement and no tip: it makes no fork (5.8.2); where a keeper cannot be reached for it, whether it is a tip is **unchecked** (5.8.3). It MUST NOT choose between the tips. Both tips stop (5.12), and the fork is resolved only as 5.12 says. Where the two acts are assents, neither counts toward the ending condition (5.5.2), nor for the completion of Terms (5.4.1), until that signer's line is resolved, by a resolve in it (5.12).

#### 5.8 The keeper, and anchoring

- **5.8.1** **The keeper.** Terms MAY name, in `keeper`, one keeper or several, each by its identifier (§3). A keeper so named is the stated where of the agreement's acts. The core asks of a keeper what it asks of any relay: it accepts the lodge, relays the act and lets clients fetch it (the frame, §7). A keeper gives no order and vouches for nothing: every verifier checks each act for itself, and knots order acts (5.13). *Stated cost:* where the keepers the Terms name can no longer be reached, every answer that needs them is unchecked for good (5.8.3), a filling's standing (5.10.6) and the dissolution (5.5.3) with it; naming one keeper is naming that risk (the MOR lead's wording; to check: Nobody, allegedly's to read).
- **5.8.2** **An act counts where it is at the where.** Where the Terms name keepers, an act counts for the agreement where it is at the where they state, at as many of them as 5.8.3 asks. An act that is not there is no act of the agreement: it counts for no answer, and makes no fork (5.5.5, 5.7.2). Copies of an agreement's acts MAY be lodged at any relay; a copy at a relay the Terms do not name is evidence a reader may show, and makes no act count. Where the Terms name no keeper, an act counts wherever the verifier holds it. A keeper's where is for the agreement's own acts: the Terms act and the Statements made within it. An act of another layer made for the agreement (§3) counts in the agreement's name only where it is at the where the Terms state, at as many of them as 5.8.3 asks; held anywhere else, it is that layer's act and counts in no agreement's name. Terms that carry a closing pointer are an act of the agreement they make, and count where that agreement's own Terms state (5.5.4).
- **5.8.3** **Several keepers.** Where the Terms name several keepers, at how many of them an act must be is said by the cMIP the same Terms name beside them (task 24): a count or a set of the keepers named, never an order. Where that socket is empty, an act must be at every keeper named. Whether an act is at enough of them is answered **valid** or **not valid**, naming that cMIP or the default; where it is not valid, the act is no act of the agreement (5.8.2), and the verifier names the keepers that do not hold it. Where the verifier lacks the cMIP, the answer is **unchecked**. **One keeper or several.** An act that is at none of the keepers named, one or several, is an absence, never a no: it is **not shown** at the where, naming the keepers asked; **not valid** is for an act at some of several keepers and not at as many as the socket asks. **A keeper that cannot be reached.** What a keeper holds, does not hold, or cannot be reached for, is the fetch's answer (the frame, §7). Where a keeper whose answer an act needs cannot be reached, whether the act is at the where is **unchecked**, and every signed act the verifier holds that bears on it is shown beside that answer as evidence. A keeper's answer is needed for an act where, without it, the act is not at enough of the keepers; for an answer of absence, where that keeper alone could hold an act that counts.
- **5.8.4** **What a cMIP needs.** Terms that do not supply what a cMIP they name, in any socket, declares it needs (an anchoring, a keeper) are **invalid** (case 7). What a cMIP needs may depend on its parameters. A cMIP declares what it needs in its specification, field 14 (Development, §3 and §5), and a verifier reads it from that act; where the verifier lacks the cMIP, this rule is **unchecked** for it.
- **5.8.5** **The anchoring the Terms name.** Terms MAY name an `anchoring`: the anchoring (the frame, §6; Envelopes, task 11) this agreement's acts are anchored to. Three things hold of it, and no more (the MOR lead's wording; to check: Nobody, allegedly's to read). **One anchoring, for every reader.** The anchoring the Terms name is the one every reader uses for that agreement's answers that turn on an anchoring, whether a party to it or not, qualified **as anchored**; for a filling, it is the one its own Terms name, the Terms its proof names (5.10.6). **Acts count once anchored.** Where the Terms name an anchoring, an act under them counts once anchored to it: a Statement names the anchoring of the Terms its `terms` names; an act that would dissolve the agreement counts only once anchored to it (5.5.5); an act's place against the anchoring is shown only by its own anchoring to it, and an act not anchored to it is not shown as placed against it. **No other anchoring.** A cMIP the Terms plug in reads the anchoring the Terms name and no other (5.8.6). **Provisional until anchored.** Terms that name an anchoring are provisional until their own anchoring to it is shown: until then, a verifier answers **not shown** for them as anchored, with the reason "not yet anchored", and nothing counts under them; an obligation under them is neither met nor not met but **not shown**, with that reason (task 18); once anchored, they are read from their anchoring, and an act made while they were provisional is counted from the later of its own anchoring and theirs. A keeper or an anchoring of the reader's own choosing, or one named only by a rule the parties never signed, gives an answer only as that reader's, named so, and never the Terms' own. Where the verifier holds no answer from the anchoring the Terms name, or holds two that contradict each other, every answer that rests on it is **unchecked**, and not as shown. What an act is anchored on is the Module's, and how an anchoring is identified is the anchoring task's (Envelopes, task 11). *Stated cost:* under Terms that name an anchoring, nothing counts before it is anchored; the parties choose that by naming an anchoring. An act's anchoring shows that it existed by a point: a verifier can show that an act was anchored at a point, never that it was made after one (the MOR lead's wording; to check: Nobody, allegedly's to read).
- **5.8.6** **No stated anchoring, no condition on one.** A condition that leans on an anchoring the Terms do not state, or on another anchoring than the one they state, is refused, not answered: where the bytes show it, the Terms are **invalid** (case 8). Terms that state an anchoring and are not yet anchored are not refused: they are provisional (5.8.5).

#### 5.9 The settlement, and the price

- **5.9.1** **The receipt a Statement names.** A Statement MAY name in `settlement` the receipt it is tied to (Money, rule 11). This field is where a receipt plugs into Agreements; what a receipt is, is Money's to say. It names an act and no cMIP, and is not a task. **A payment's place in order.** A payment takes its place in order through the anchored Statement that names its receipt in `settlement` (5.8.5), and through nothing the receipt itself carries. A payment the agreement makes is placed in order the same way as one it receives: by an anchored Statement, made for the agreement, that names the payout's receipt in `settlement`.
- **5.9.2** **The price.** Terms MAY carry, in `amount`, the price, in Money's form (Money, §2). The field is optional. For how it is settled, it points to Money's sockets (Money, §5). It is held once, in the Terms: any other act that carries it counts in the agreement's name only where the cMIP that act is checked under answers it equal. Anything more (a split, a price per unit, payouts) is in the words and the cMIPs.

#### 5.10 Spots, and the unknown party

- **5.10.1** A role in `parties` MUST name its spot socket (task 22): the cMIP that says who fills it, by fingerprint, with its parameters. What the spot asks of whoever fills it is in those parameters, which only that cMIP reads. The role is that task's input, and not a task of its own.
- **5.10.2** A spot is filled, by a signer or by an agreement, when its cMIP (task 22), applied to the acts held, names that signer, or that agreement by its root, on the strength of a proof; the check is answered **valid**, naming that cMIP. Whether a given spot admits an agreement is its cMIP's (task 22). A filling rests on an act of its holder's own, the spot's cMIP naming which: an agreement's own act is one it signs as 5.1.2 has an agreement sign; an assent that fills a spot names the role's position in `role` (§3). A filling is read from the Terms its proof names, its role and that role's cMIP as those Terms state them: the spot is the one named by those Terms and the role's position among their parties. That cMIP is given those Terms and their acts, acts of no agreement among the acts held, and nothing a later agreement made. Whether a spot still takes new identities is its cMIP's, by the spot's conditions; a dissolved agreement's spots take none. An assent that fills a spot, with no order shown against the acts that would dissolve the agreement, is read as a filling, **as shown**.
- **5.10.3** Each signer or agreement that fills a spot is a party in it from then on; filling it counts in no other party's name (5.10.6).
- **5.10.6** **Nothing that follows reaches a filling.** For an unknown party's filling, what exists for the holder is the Terms the filling's proof names (5.10.7): those Terms count in the holder's name, by the assent its proof holds, and count in the known parties' names toward the holder, by their words, as anchored to the anchoring those Terms name (task 18). What they owe toward the holder are obligations under the agreement: while they are not met, it cannot be dissolved (5.5.3). No new agreement, no closing pointer, no act that would dissolve the agreement, and no fork of a known party's line reaches a filling in any way (5.12.3), and no power the Terms carry is used for its holder (5.10.7): its holder has no say in the agreement's dissolution (5.5.2), and no act that would dissolve it counts in their name (5.6.1(c)). A verifier MUST NOT read any ending condition's answer as reaching an unknown party's filling. Where a keeper the agreement names cannot be reached, whether such a filling stands is **unchecked**, with every signed act that bears on it shown beside that answer as evidence (5.8.3).
- **5.10.7** **What a filling has.** An unknown party's filling has exactly what the Terms its proof names give, as their body's cMIP reads them (task 18), with every condition they put on it. Nothing changes what a filling has except an assent its holder signs in their own name (5.6.1(a)), or, where the holder is an agreement, one it signs as 5.1.2 says, to Terms of a new agreement. **A filling gives no power.** An assent that fills an unknown party's spot gives no power: a power the Terms carry is given by their known parties and counts only in their names. A verifier MUST name, with each filling, the Terms its proof names, and each later act that changes what it has, with the holder's own assent it rests on.

#### 5.12 Forks

- **5.12.1** **A fork is a fork.** Where acts are a fork (§2), these rules know one thing: the fork. Neither act takes effect, and the earlier state stays, until the fork is resolved by a new act, made in an order that can be told, as the agreement's own rules allow (5.12.4, 5.12.5). A verifier answers **fork**, and MUST NOT choose between its sides.
- **5.12.2** **Which forks.** A fork, its tips, and for a line its shared act and branches, are as §2 defines them: two attempts to dissolve one agreement, neither proven first (5.5.5), and a fork of one signer's line, by `previous` (5.7.2). Only one act may follow each act of a line. Two acts of one signer that both name no `previous` are a fork with no shared act. An act that is not at the stated where is no tip (5.8.2).
- **5.12.3** **Both tips stop.** While a fork stands, neither tip counts, and nothing built on either tip counts (§2). No fork of a known party's line reaches an unknown party's filling (5.10.6). For two attempts to dissolve, neither dissolves the agreement; the act that carries each dissolves nothing until the fork is resolved. A verifier MUST show both tips, and what it holds that is built on them, with the fork; MUST answer **fork** where 5.5.5 and 5.7.2 say; and MUST NOT choose between the tips, by position or in any other way. A fork stands until 5.12.4 resolves it. A fork of a signer's line made after the acts that meet an agreement's ending condition does not reach back: those acts stand, and the fork is that signer's, resolved in that signer's line (5.7.2). The fork is made after them where the tip that competes with that signer's counted act is shown after acts enough for the ending condition (5.13); where nothing shows that, the agreement is **not shown** as dissolved, with the reason that a line whose act it counts forked, no order being shown.
- **5.12.4** **The resolve.** A fork is resolved by a Statement of kind `resolve` that names every tip in `resolves`, by the list of the tips' ids (§3), and one of them in `continues`. A resolve MUST name every tip, and MAY name more acts than the tips. For a fork of one signer's line, it is an act of that line whose `previous` names the shared act, and it resolves the fork only when that signer signs it (5.7), or it is made through a power to resolve (5.12.5). For two attempts to dissolve, it is made within the agreement through a power to resolve its Terms give (5.12.5), its `for` naming the agreement by its root (5.1.2); with no such power, the fork stands. A resolve that resolves is answered **shown**, naming this rule, for what it does; one made through a power to resolve is also answered **valid** for that power's check (5.12.5). The tip it names in `continues` then counts: for a line, as the next act of the line, which goes on from that branch; for two attempts to dissolve, as the attempt that counts. Every other tip is set aside, and no act that follows it in the line counts; a pointer set aside dissolves nothing (5.5.4). Where the two tips of a signer's line both name no `previous`, a resolve that also names none resolves them. **After a line's fork is resolved.** An act that names the resolve as the one before it, in `previous`, is read as following the last act of the continued branch. So the next act MAY name either. But two acts, one that names the resolve and one that names the last act of the continued branch, both follow the same act, and are a fork.
- **5.12.5** **A power to resolve.** Terms MAY give, in advance, a power (5.6) to sign the resolve of a fork: an entry in `powers` of sort `resolves`, whose cMIP (task 20) says who may sign it, and which resolve it accepts. A resolve signed through such a power resolves the fork as 5.12.4 says. For a fork in one signer's line, it is in Terms that carry that signer's assent: a power to make that act for the agreement (5.6.1(b)): the resolve then stands in the line of whoever signed it, its `previous` is that signer's own, its `for` names the agreement by its root, it counts in the name of the signer whose line forked as 5.6.1(b) says, and it resolves by naming the tips. A power cannot resolve a fork of the assent it rests on: only that assent's signer can (5.7.2). A power of sort `resolves` is for Statements of kind `resolve`, and for no Statement of another kind. How the fork is resolved is the power's cMIP's. A verifier MUST report such a resolve with the power it was signed through and whoever it rests on (5.6.1). Its answer about the power's check is **valid**, naming the cMIP of the power's socket (task 20) it was checked under, and the signer; what the resolve then does is answered **shown**, under 5.12.4; the ending condition is not asked of it.
- **5.12.6** **What others relied on stands.** An act signed by someone who signed none of the acts of a branch whose tip is set aside, and that rests on an act of that branch (it names it, in `terms`, `for` or `relies_on`, or was made within or for an agreement of that branch), stands: it has the effect these rules gave it, or would have given it had that tip stood alone. A verifier MUST show that act, and every answer resting on it, as **relied on, set aside**. "The acts of a branch" are the tip and what follows it in the line, or, for two attempts to dissolve, the tip and the act that carries it, the assents to Terms that carry a closing pointer among them; whoever signed one of them is not protected here for what they built on it. **As if the tip had stood alone** means: the fork is read with every other tip of it, every act built on them, and the resolve, left out.
- **5.12.10** **Disputed: an act disowned, and relied on** (the MOR lead's proposal, read by Nobody, allegedly, with one change, 5.5.3: the ledger, 12 December; to check: his reading of the lead's wording there). An act made within an agreement, or a payee pointer a party's receipt paid for it (Money, rules 4 and 5), that Identity answers **not valid** because its signer's rotation left it out or disowned it (Identity, rule 34), and on which another party's act rests (as 5.12.6 reads "rests on": it names it, in `terms`, `for` or `relies_on`, or, a receipt, in `paid` (Money, §3), or was made within or for an agreement of that act's branch), is **disputed**, **as shown**: the answer rests on the acts held, the rotation and the act relied on. **Both names, always.** Every answer of disputed, of that act and of all that rests on it, names both sides: who disowned, the disowned act's signer, with the act and the rotation that left it out or disowned it; and who relied, the signer of the act that rests on it, with that act. It is never worded as one side's alone. Identity's answer, not valid, stands beside it, each answer marked as its layer's (the frame, §3). What rests on a disputed act is disputed with it. An obligation whose payment landed on a pointer its payee disowned is disputed: neither met nor not met. Where no other party's act rests on it, it is Identity's answer alone: not valid. The core settles nothing of a dispute: a contest may follow (§2; 5.14.1), and how the dispute is settled is that contest's cMIP's (task 23).
- **5.12.7** **A resolve that resolves nothing.** An act that names `resolves` and does not in fact resolve the fork it sits in (it is not signed as 5.12.4 asks, or does not name every tip, or there is no fork: what it names in `resolves` is one act and no other) is an act like any other, and may itself be a tip: a fork is not hidden by adding the field. Where what it names in `resolves` are not the tips of a fork, a verifier answers **not shown** for it as a resolve, with the reason: nothing to resolve; where it fails otherwise, **not shown**, with the reason it fails. Where such an act names the shared act of a line as the one before it, it is a third act after that act, and the line's fork has one more tip.
- **5.12.9** **A client's duty.** *Client conformance.* A client that holds both tips of a fork MUST NOT show either tip, or anything built on either, as a resolved act: not as the act that counts, not as an attempt that dissolved the agreement, not as that signer's latest act. It shows the fork as unresolved, until 5.12.4 resolves it. No verifier checks it.

#### 5.13 Knots: what an act names, and "shown after"

- **5.13.1** **What an act is read against.** An act is read against the acts it names, in any field that holds a fingerprint (`body`, `terms`, `for`, `closing_pointer`, `previous`, `resolves`, `continues`, `relies_on`, `settlement`, `bake`, `bake_at`, the frame's `prev` and `refs`, and any other). Each such naming is a knot (the frame, §2): any fingerprint in any field of any act the verifier holds, whatever layer either act belongs to; a verifier reads the fields of every layer of the core, and never an act's content. An agreement's dissolution does not change what these rules read an act made within it before the dissolution as having done; whether it counts in its signer's name from then on is 5.4.3's, 5.5.3's and 5.6's.
- **5.13.2** **An act names what it relied on.** An act that relied on an act, of its own agreement or of another, names it: a Statement in `relies_on` where no other field names it, a Terms act in `relies_on` (5.2). A naming in `relies_on` says that what it names still stands, and is relied on; a naming in `closing_pointer` says the opposite (5.5.4). A verifier MUST NOT read an act as having relied on an act it does not name. An assent agrees to what the Terms' own bytes hold (the words, a socket's parameters), not to what `relies_on` names. A payment names the Terms it read through the invoice its receipt answers: the receipt names the invoice, the invoice the act of Agreements that makes it due, and that act the Terms it was made within (Money, rule 13). Where the verifier cannot reach the where an act it relies on was at, that reliance is evidence beside the answer (5.8.3), and no more.
- **5.13.3** **Act B after act A.** Act B is shown after act A when the verifier holds acts, each naming the one before by fingerprint, that lead from B back to A. Knots between acts count wherever the verifier holds them, at the stated where for acts of an agreement that names keepers (5.8.2). An anchoring places an act against what its Module reads, not after another act: an act's place against the anchoring the Terms name is shown only by its own anchoring to it (5.8.5); any other anchoring, or a keeper's order, is evidence a reader may show, labelled as that reader's, or a cMIP's output where it is one (task 20). This is the one reading of "shown after" in this part, and every rule that asks whether one act came after another reads it so: a counter signature (5.4.5), two attempts to dissolve (5.5.5), an act through a power whose agreement is dissolved (5.6.4), a fork made after an ending (5.12.3), and a signer's line (5.7). It proves that B came after A, and nothing more: never that an act came before one that does not name it, and never that an act does not exist. **A missing act.** Where the acts that could show B after A need an act that is named in a field of an act held, and the verifier does not hold it, the answer is **unchecked**: never a yes, and never a no. No rule goes around it.
- **5.13.4** **Order from naming.** An act that names another, directly or through acts that name it, came after it. A verifier MAY give that order as **shown**, from the acts alone, with no keeper and no qualifier. Between two acts of which neither so names the other, no order is shown from the acts alone. **After the ending, from naming.** An act came after the acts that meet an agreement's ending condition where the acts it is shown after are, by themselves, enough for that condition to answer valid (5.5.2). It is **not shown** as after them where the acts held, less those shown after it, are not enough. Otherwise no order between them is shown.

#### 5.14 The contest

- **5.14.1** **A contest, in every agreement.** A contest (§2) is made within any agreement: its `terms` names that agreement's Terms, whether the agreement is dissolved or not, and it is **shown** either way. It is its signer's word, and stands in its signer's own line (5.7). It changes no answer of these rules, but as any act of its signer's line does (5.7). A contest counts, as an act of the agreement that cMIPs read, only where the one in whose name it is made, its signer or the agreement its `for` names (5.1.2, 5.6.1(b)), is a known party of the agreement, or holds a filling of one of its spots that the spot's cMIP answers **valid** (task 22, its proof named); without that cMIP, whether it counts is **unchecked**. A contest by anyone else is shown as its signer's act, and a verifier answers **not shown** for it as an act of the agreement, naming 5.14.1. What a contest does, and whom it reaches, are a cMIP's: a kind a cMIP defines (task 23), or the cMIP of a power of sort `contest` (task 20, 5.6.1(b)).

### 5. The tasks handed to cMIPs

Agreements' tasks are 18 to 24 of the one numbering (the frame, §6). Each is a field of an act that names a cMIP by fingerprint; a list field has one socket for each entry: each entry of `powers` is its own socket, and so is each role in `parties`, so an agreement may name many cMIPs, and never two cMIPs in one socket. Every cMIP in a socket is given its own parameters, the acts held, and the answers of the anchoring the Terms name (5.8.5); the column "Accepts" lists what it is given beyond those. What a cMIP declares it needs is read as 5.8.4 says. What an agreement does is always a cMIP's answer, given by the cMIP in its socket; where the verifier lacks that cMIP, the answer is **unchecked**. Beneath every cMIP, this part keeps what no cMIP may break: who signed (5.1, 5.4, 5.6, 5.7), what names what (5.13), a fork (5.12), the stated where (5.8), the anchoring the Terms name (5.8.5), dissolved or not dissolved, and met or not met (5.5.3), the unknown party's protection (5.10.6), and a dispute named (5.12.10; the frame, §6).

| # | Task | Its one question | Accepts | Produces | Whom it makes you trust |
| --- | --- | --- | --- | --- | --- |
| 18 | Body (Terms, `body`: the socket beside the words) | What do these words say? | the Text act `body` names, by its act id (5.2.2); for its parts about fillings, task 22's answers; it may ask, from the acts held, whether another agreement's ending condition is met, or whether it is dissolved (5.5.3) | a reading for people, and any parts for machines that other cMIPs and these rules read: among them, in every case, the part about obligations, which a body's cMIP MUST give, "none" being an answer, and, for each obligation, met or not met, with its ground, as anchored to the anchoring its Terms name (5.5.3, 5.10.6), or not shown where the Terms are not yet anchored (5.8.5); where Money settles an obligation by an invoice end, the ground is, where the Terms name an anchoring, the anchored Statement naming the receipt (5.9.1), otherwise the invoice end, its order by knots (5.13), or else unchecked; met may be answered from a valid receipt that meets the amount, with no invoice end, and a cMIP that waits for the invoice end states that cost; there, the payer is the identity the invoice names in `to` (Money, rule 11), and where Money answers the purpose not shown, met is not shown from that receipt. One payment answering several invoices is this task's (Money, rule 13). A cMIP that reads parts names them in its own parameters; the core gives no form (Development, §6; §6) | none: format only |
| 19 | Completion (Terms, `completion`) | Are the assents that complete these Terms present? | the Terms that name it; it may ask whether an assent in a given name counts (5.4.1, 5.4.5, 5.1.2) | yes or no, and which assents it requires (5.4.1); for Terms carrying `for`, whether they are that agreement's (5.1.1); the same output for the same inputs, for anyone. Empty: for Terms that carry no `for`, the default of 5.4.1 | none: anyone can recompute |
| 20 | Power (Terms, each entry of `powers`) | Does this act, of the kind or type this power's sort names, count in the agreement's name, and in its parties' names: was it made by those who may? | the Terms that give the power; the act asked about (a Statement of that kind, or an act of that type, made for the agreement), and the acts its fields name, by fingerprint; for sort `resolves`, the fork's tips; it may ask whether an assent in a given name counts, as task 19 may | yes or no. For sort `resolves`: who may sign the resolve, and which one is accepted (5.12.5), the same output for the same inputs, for anyone. It never answers about the Terms themselves. No entry: no power | none where the cMIP only computes; otherwise whoever its Modules name (Development, rule 9) |
| 21 | Ending condition (Terms, `condition`) | Do these acts meet the ending condition? | the Terms that name it, and the acts that would dissolve the agreement, with the signatures counted on them (5.5.2(a)); it may ask, from the acts held, whether another agreement's ending condition is met, or whether it is dissolved (5.5.3) | valid or not valid, with its ground: an act, or what it read from the anchoring the Terms name, as anchored; which acts meet it, and whose signatures they need, is part of that one answer (5.5.2); the same output for the same inputs, for anyone. Empty: the default, every known party (5.5.2(e)) | none: anyone can recompute |
| 22 | Spot (Terms, the socket of each role in `parties`) | Who fills this spot, by which proof, and on whose word; and does it still take new identities? | the role (its socket's parameters) as the Terms its proof names state it (5.10.2); the answers of the ending condition and of the completion | each filling: the signer, or the agreement by its root, who fills it, its proof (the acts it rests on, an act of its holder's own among them), and the Terms that proof names (5.10.7); or none; whether the spot holds one filling or many; whether it admits an agreement; whether it still takes new identities, and why; a dissolved agreement's spots take none (5.10.2) | whoever the cMIP names as confirming |
| 23 | Kind (Statement, `kind`, where it is a socket) | What does a Statement of this kind state, and which cMIPs read it? | the kind's cMIP, by fingerprint, the Statement's `content`, and the acts its fields name, by fingerprint | the meaning of `content`, and how cMIPs may read it; among them, whether a Statement of this kind would dissolve the agreement it is made within (5.5.2), or whether it is a contest (5.14.1). Acts it relies on are named in a field (5.13), never in `content` alone. A kind's cMIP declares what it needs as every cMIP does (Development, §3, field 14; 5.8.4); where the Terms the Statement is made within do not supply it, the kind's answer is **not shown**, naming the need | none: definition only |
| 24 | Keepers (Terms, the keepers' socket beside `keeper`) | Is this act at enough of the keepers named? | what the keepers named hold, for the act asked about, as the verifier fetched it | yes or no: whether the act is at enough of them, a count or a set, never an order (5.8.3); the same output for the same inputs, for anyone. Empty: every keeper named (5.8.3) | the keepers it counts; anyone can recompute what the keepers hold |

### 6. Open technical parameters

The values these rules depend on and this part does not fix.

- **The specification an act of Agreements names** (`AGREEMENTS`, §3): this chapter's name, computed from its own text (Development, rule 26; the frame, §9); its value waits for the frozen text. The vectors on `claude/verifier-3` rest on draft 26's own, `SPEC_DRAFT_26` (encoding 3, E2), which this part does not reuse.
- **How Terms name their anchoring** (§3, `anchoring`; 5.8.5): how the 32 bytes of key 9 name an anchoring's Module and that Module's parameters (the frame, §6; Envelopes, §5): the anchoring task's.
- **How an act is anchored** (5.8.5, 5.6.4): what the Module named gives, through the anchoring task (Envelopes, task 11), as an act's anchoring, and how a verifier holds it.
- **How a cMIP declares what it needs** (5.8.4; §5, "The tasks handed to cMIPs"): field 14 of its specification (Development, §3 and §5); **how a cMIP names a part** (task 18): a cMIP that reads parts names them in its own parameters; the core gives no form (Development, §6).
- **The pair's `spec`** (§3, E28): a fingerprint, a chapter's name or a specification's act id (Development, rules 1 and 26); the vectors' stand-ins are spec hashes of draft 12's form, labelled so, until the codemeister moves them.

## Development

*Layer 5, the last. Development's part, second draft: the scribe's sessions D1 and D2, 12 December 2026, written from Development's draft 12 (`spec/MIR-development-draft-12.md`, which stays the record) by three moves and what his lines since add: what served only what is gone is removed; the reasoning, every example and the scenarios are in `MIR-companion.md`, and the commentary aimed at ensuring the core is used properly stays here, marked *included commentary* (the frame, §1); the rest is said once, in the frame's words. What draft 12's rules decide is not changed, save where his lines say (the companion, §10): one document, one root, and a name for each of its seven chapters; a specification published as an act, its words a Text act; a relay program and a client published as a cMIP is; an identity's leaving for another protocol an end; the tasks the frame's; what is gone from the other parts gone here; and what his lines of 12 December take out of the core (the companion, 10.13). The subjects of draft 12 that remain are written at the bare minimum as draft 12 decides them. In this part a bare § names one of its own sections; the frame's are written "the frame, §n", the other parts' "Identity, rule n", "Text, rule n", "Envelopes, rule n", "Money, rule n", "Agreements, 5.n.m". Rules keep draft 12's numbers, so that what the other parts cite stays; a number whose rule is not written is named where it falls. The other parts cite them as "Development, rule n".*

### 1. Purpose

Development is the grammar in which everything built above the core is written. Every layer reads it, and it gives no verdict on another layer's act (the frame, §3). It defines one act, the specification (the frame, §2): how a specification is published and named, what it carries by kind, and what a verifier reads from it; how a cMIP declares the tasks it fills, what it needs, and the act types and the declaration kinds it defines; how a Module names what it works under, and what a rail Module's specification states; what a unit's and a signature scheme's text must say; how a relay program and a client are published; how a client adopts a specification, and what it answers under one it has not adopted; how a verification rule anyone can run names what it runs on; how this document and its chapters are named; and the prefix a successor protocol changes. It hands no task to cMIPs (§5).

Development reads Identity for signers, for the encoding and the conventions of every format (Identity, §3), for what a rotation keeps (Identity, rules 33 and 34) and for the declarations slot (Identity, rule 31); Text for the Text act that carries a specification's words (Text, rule 14; the frame, §4); Envelopes for the shape of an act (Envelopes, §3), for the bake that carries a rule's binary (Envelopes, §3) and for what a client does under a specification it lacks (Envelopes, rules 30 and 31); and Money for the form of an amount (Money, §2), a reading and no verdict. A specification is checked by this part's rules, Envelopes', Text's and Identity's (the frame, §3); no rule here needs an act of Money or of Agreements. Every specification finds its text as §3 says. A specification MAY carry `for` (the frame, §4): Development reads nothing in it, and answers shown, naming the agreement (the frame, §3).

### 2. Definitions

A word in bold is defined where it first appears, here, in the frame or in the parts before; no word they define is defined again. A specification, a chapter, a cMIP, a Module, a task, a socket, a client, a relay, an uploader, a fingerprint, an act id, a Text act, a reference, an anchoring and the answers are the frame's (the frame, §2, §3, §5, §6 and §7); a declaration and the declarations slot, a home and an operator are Identity's (Identity, §2); a media type and a bake are Envelopes' (Envelopes, §2 and §3); a rail Module, a payment cMIP, a unit and an amount are Money's (Money, §2); a keeper and a Statement are Agreements' (Agreements, §2).

**Specifications.**

- A specification is an act of this part, type 0, named by its act id; its words are the Text act its field 9 names (§3). What a specification is, its kind, is its field 0: a cMIP (a media type among them), a Module, a unit, a signature scheme, a relay program or a client; this document and a test suite are specifications of two more kinds, and are no act (§3). The word is used of a specification as Agreements uses it of a Statement (Agreements, §2): what the thing is.
- **Creator**: the signer of a specification. A specification is its creator's by its signature, and by nothing inside it (rule 3).
- **Adopted**: of a specification, that a client implements it and has taken it, by its user's opt-in, as one it counts acts under (rules 10 and 11; Envelopes, rules 30 and 31). A client never signs, pays or accepts under a specification it has not adopted, and answers unchecked for every act under one.
- **Verification rule**: a program a specification names in field 6, which anyone can run to check what the specification says a verifier checks, a rail Module's check of a rail's proof among them. The rule decides; the text explains it (rule 23).
- **No specification**: of an act named as a specification, that it is not one: it is not a Development act (§3), or it is a Development act that is invalid (§4.1). An act whose `spec` names such an act is unchecked to every verifier, naming that act (rule 10; Envelopes, rule 30).
- **Relay program**: the software a relay runs, published as a specification of its own kind (§3). A relay program is not the relay: what the program does is its specification's to say; what a running relay keeps, for whom, at what price and for how long is its operator's, in the operator's signed acts and in Terms (Envelopes, rules 26 and 29; Agreements).
- **The MIR's fingerprint**: the one fingerprint by which this whole document is named, computed from its canonical text (rule 26; §3).
- **Test suite**: the text that states what is tested of the core, named as this document is, by its content (rule 26; §3).

**The answers.** Development answers in the frame's words and no other (the frame, §5). Of what each is said here:

- **Not a Development act**: bytes claiming a type under `DEVELOPMENT` that fall outside the format of §3: a type other than 0; a payload not in its form; a field given against its rule by the act's own bytes (a kind not listed; a field a kind does not carry, or one absent where its kind carries it; field 13 out of order or outside 0 to 2; a request rail whose field 13 lacks the payee or the purpose; field 11 without 13, or 13 without 11). Draft 12 called this "not in the format" and "no specification".
- **Invalid**: a Module that lacks fields 11 and 13 and whose field 5 names an act the verifier holds that is a payment cMIP (§3, "A rail Module's kind and binding"); a text field that is not canonical (Text, rule 1); whatever Envelopes and Identity make invalid in any act. The act itself, with the acts held, shows it: no act the verifier does not hold could make it count.
- **Unchecked**: the verifier does not hold an act a field names (the Text act of field 9; the specification field 5 names; a rule's binary; what a rule runs on, rule 22), or does not implement the scheme the act is signed under (Identity, rule 9); every act under a specification the verifier has not adopted, naming the specification (rule 10); an act whose `spec` names an act that is no specification, naming that act (rule 10); a cMIP named in a socket of a task it does not declare, where the verifier does not hold the cMIP (rule 8). Draft 12 called the second and the third "unknown".
- **Not valid**: a specification whose route reaches no text: its field 9 names an act the verifier holds that is not a Text act (§3; the frame, §4); and, as Identity's answer, a specification its creator's rotation left out or disowned (Identity, rule 34; rule 3).
- **Valid**: a specification in this part's format that passes the rules this part applies to it, Envelopes', Text's and Identity's (the frame, §3).
- **Shown**: of a specification that carries `for`, naming the agreement (the frame, §3 and §4).
- **Fork**: none of this part's: a specification carries no `objects` and belongs to no chain this part defines (§3). Two specifications naming one `prev` are a matter of the signer's sequence, which Identity checks (Identity, §2 and §4.6).

The words draft 12 gave a verification rule's output and a task's answer, "valid, invalid, pending or unknown", are not this part's answers. A rule's output is in the words the specification that names it gives it: for a rail Module's rule, the rail's four words, the Module's about the proof (the frame, §5; Money, rule 9); for a cMIP in a socket, the words the part whose socket it is takes from it (the frame, §6). Draft 12's "unknown" for what a verifier answers is **unchecked** here, as in Envelopes' part; its "scoped" was a word of its commentary, and is not written.

### 3. The data each act carries

Encoding, formats, hashes and "Written for people" are written once, in Identity's part (Identity, §3; the frame, §2). This part's one tag is `MOR/spec`, used in the recipe that names this document and each of its chapters (below; rule 26); the recipe may be computed over any text, and a value so made over another text is a different protocol's name (rule 26). Every specification names, inside, the specification that defines its type (the frame, §2), written here `DEVELOPMENT`: this chapter's name, computed from its own text (rule 26); its value waits for the frozen text.

#### Types defined by Development

| Type | Name | Signed by | Adds to |
| --- | --- | --- | --- |
| 0 | Specification | signing key | a sequence |

On a list of acts a specification is written `Development, Specification`, then `, ` and the name of its kind as the table below gives it (the frame, §7, C3).

#### Specification (type 0)

A specification is an everyday act of its signer (Identity, §2), public or private as any act is (the frame, §2); a private specification can be adopted only by those who hold its key.

```cddl
specification = {
  0 => uint,               ; kind: 0 a cMIP, a media type among them, 1 a Module, 2 a unit, 5 a signature scheme,
                           ; 9 a relay program, 10 a client; 4, this document, and 7, a test suite, are
                           ; never an act (rule 26); 3, 6 and 8 are not given, and never reused
  ? 2 => [+ uint],         ; tasks: each task this cMIP fills, by its number in the frame's table (the frame, §6);
                           ; ascending, without repeats
  ? 3 => [+ type-def],     ; the act types it defines, for discovery (below)
  ? 4 => [+ hash],         ; dependencies: the specifications it relies on or implements, by fingerprint, for discovery
  ? 5 => hash,             ; implements: for a Module, the cMIP it implements, by act id, or this document or a chapter of it, by its fingerprint
  ? 6 => [+ rule-ref],     ; its verification rules (rule 22)
  9 => hash,               ; text: the act id of the Text act that carries the specification's words (the frame, §4)
  ? 11 => uint,            ; a rail Module's kind: 0 a request rail, 1 a push rail (Money, §2)
  ? 13 => [* uint],        ; what a rail Module's proof binds: ascending, without repeats, from 0 the payee,
                           ; 1 the purpose, 2 the previous hop; empty, none; holding 0 and 1 where field 11 is 0
  ? 14 => [+ uint],        ; needs: the fields, by key, that an act naming this cMIP in a socket must carry for it
                           ; (Agreements, 5.8.4); ascending, without repeats
  ? 15 => [+ kind-def],    ; the declaration kinds it defines (Identity, rule 31), for discovery (below)
  ? 16 => [+ uint]         ; layers: for a relay program or a client, the layers whose acts it implements,
                           ; numbered as the frame counts them (the frame, §3); ascending, without repeats
}                          ; fields 1, 7, 8, 10 and 12 are not written (below): a specification carrying one is outside its format

type-def = [ type: uint, name: tstr, payload-schema: tstr ]   ; the schema in CDDL, under Identity's conventions
kind-def = [ kind: uint, name: tstr ]
rule-ref = [ bytes-hash: hash, machine: hash ]   ; the rule's binary, by its work hash; the machine it runs on,
                           ; by its fingerprint (rule 22)
```

The payload is decoded strictly (Identity, §3, "Formats"): a closed map, every field of the type written, every array of the length its form gives, `hash` 32 bytes, `tstr` canonical text (Text, rule 1). Bytes whose payload is not in this form, or whose type under `DEVELOPMENT` is not 0, are **not a Development act** (the frame, §2 and §5). The numbers of fields 14, 15 and 16, and of kinds 9 and 10, are the scribe's (§6).

**Numbers never reused.** Fields 1, 7, 8, 10 and 12 of a specification are not written; kinds 3, 6 and 8 are not given; rules 14, 16, 19, 21 and 25 of this part are not written. None of these numbers is reused.

**Kinds.** On a list of acts, and in a header, a kind is written by this name:

| Kind | Name | An act | Carries, besides fields 0 and 9 |
| --- | --- | --- | --- |
| 0 | cMIP | yes | field 2 where it fills a task; MAY carry 3, 4, 6, 14, 15 |
| 1 | Module | yes | field 5; where field 5 names a payment cMIP, 11 and 13; MAY carry 3, 4, 6, 15 |
| 2 | unit | yes | MAY carry 4 |
| 3 | not given | no | draft 12's media type; a media type is a cMIP, kind 0, whose field 2 declares task 5; the number is never reused |
| 4 | the MIR | no | its fingerprint, and each chapter's name, computed from their text (rule 26) |
| 5 | signature scheme | yes | MAY carry 4, 6 |
| 7 | test suite | no | as the MIR |
| 9 | relay program | yes | MAY carry 4, 16 |
| 10 | client | yes | MAY carry 4, 16 |

A field present on a kind that does not carry it, or absent where its kind carries it, puts the act outside its format: not a Development act. Field 2 cannot be required by bytes: no decoder can tell that a text fills a task; a cMIP without it fills none (rule 8). Kind 3, draft 12's media type, is not given again: a media type is a cMIP, kind 0, whose field 2 declares task 5 (below). Kinds 6 and 8, draft 12's, are not given: neither is a kind of specification of this document (the companion, §10); the numbers are never reused.

**A rail Module's kind and binding (fields 11 and 13).** A Module whose field 5 names a payment cMIP, a cMIP whose field 2 lists the payment task, 6 (Money, §2 and rule 6), carries field 11, the rail's kind, and field 13, what its proof binds, ascending and without repeats from 0 the payee, 1 the purpose and 2 the previous hop, empty where it binds none; where field 11 is 0, a request rail, field 13 holds 0 and 1. The payment cMIP reads both from the Module's specification, never from its code (Money, §2 and rule 9). A Module carrying one without the other, a field 11 other than 0 or 1, a field 13 out of order or outside 0 to 2, or a request rail whose field 13 lacks 0 or 1, is not a Development act. A Module lacking both whose field 5 names an act the verifier holds that is a payment cMIP is **invalid**: no act the verifier does not hold could make it a rail Module; where the verifier does not hold that act, whether the Module is a specification is **unchecked**, and so is every answer that rests on it. Where field 13 holds part of the set, Money reads it element by element (Money, rule 11); a proof binding the purpose binds the invoice the payment answers (Money, §2).

**A unit (kind 2).** A unit is a specification whose text MUST say: what one smallest, indivisible part of the unit is, which every amount naming it counts (Money, §2); how many smallest parts make the unit as people write it, and the symbol or code a client shows, for display only; and what makes it distinct from any other unit. A verifier reads nothing of a unit but its name, the act id of its specification, as every specification is named (rule 1): two amounts are in one unit only where they name the same specification, and no rule of the core converts between units (Money, §1). Money names a unit so (Money, §2).

**A media type.** A media type is a cMIP, kind 0, whose field 2 declares task 5: the cMIP a bake names in its field 0 (Envelopes, §3), the socket of task 5 (Envelopes, §5); the code that plays its bytes is a Module under it. What it must say, and what that Module accepts and produces, is that task's. Draft 12 gave it a kind of its own, 3, which is not given again, and never reused.

**A signature scheme (kind 5).** A scheme named by fingerprint (Identity, §3) is a specification of this kind, and the fingerprint is its act id. Its text MUST state: its public key's encoding and length, as the bytes Identity's `signing-key` and a signature's `key` carry; its signature's encoding and length, as the bytes a signature's `sig` carries; how a signature is verified over the 32-byte act id, with any context string it uses; which roles it may fill, a signing key, a chain key or both, and, for a chain key, that its commitment is Identity's `tagged_hash("MOR/safety", scheme || key)`, `scheme` being this specification's act id; and test vectors: keys, act ids and signatures, valid and invalid. It MAY carry field 6. A verifier that has not adopted the scheme answers unchecked for every act signed under it, never valid or invalid, whatever the lengths (Identity, rule 9); one that has adopted it verifies as the text says. No kind of this part names a scheme for sealing: the key-exchange specification Envelopes names has none here (Envelopes, §3; §6).

**A relay program (kind 9).** A relay program is published as a specification, as a cMIP is. Its text says what the program does, in the core's names and no other: for which of the three verbs it answers, the lodge and the fetch (the frame, §7); what it keeps, acts, sealed containers or media, public acts or private too, of which layers (field 16); the roles it can play, a relay, a home, an inbox or a keeper (the frame, §7; Identity, §2; Agreements, §2); where an act that names, in `refs`, an act it holds is delivered; the grounds on which it refuses a lodge on its own account; and the limits the program fixes. The core decides none of these, and depends on none of them (the frame, §7): it gives the names. A relay program's specification says nothing of a running relay: not its address, not its operator, not its price, not how long it keeps, not whom it serves; those are the operator's signed acts and the Terms it sells under (Identity, §2; Envelopes, rules 26 and 29; Agreements). Transport is not specified (the frame, §7).

**A client (kind 10).** A client is published as a specification of its own kind: its text names it and states what it implements, the layers (field 16) and the specifications (field 4); a new build is a new specification. Nothing is added to any other act for it: no act carries a mark of the client that made it, and this part reads none. An act MAY name the client that made it among its references (Envelopes, rule 20), which say "look at this" and decide nothing. *Included commentary.* Publishing a client proves nothing of any act: it cannot show which client made an act, and it cannot make a maker publish. It gives a client a name, by fingerprint, that a person can read before trusting their keys to it, and that a community can point at; a community that wants an act to say which client made it builds that above the core, in the references, and the core vouches for none of it.

**The MIR's fingerprint, and a test suite's (kinds 4 and 7).** This document is named by one fingerprint: `tagged_hash("MOR/spec", content)`, `content` the deterministic CBOR encoding of the map `{ 0 => 4, 9 => text }`, 4 the number of its kind and `text` its whole canonical text (Text, §4.1); a test suite's is the same, with 7. Each chapter of this document is named the same way, with 4 and the chapter's text, cut as rule 26 says. None is an act, and none has a creator (rule 26); the number of the kind and the key of the text stand in the map as draft 12 gave them, so that the computation the core already makes (`Spec::mir_file_hash`) stands as it is. The frozen text is committed to the genesis repository as a file of canonical text, save that the file may end with exactly one line break, which is not part of the text: the text is the file's content as UTF-8 with that one final line break removed, if present; a file whose text so read is not canonical text is refused. Anyone MAY publish the text as a Text act, so that it can be fetched as every text is; that act names nothing: the fingerprint names the document.

**A rule's bytes (field 6).** A verification rule's binary is a media object of its own, carried by a bake (Envelopes, §3); `bytes-hash` is its work hash, `tagged_hash("MOR/work", binary)` over its complete bytes (Envelopes, §3), and `machine` the fingerprint of the machine the rule runs on (rule 22). A verifier reads both: the binary, to run it; the machine, to answer unchecked, naming it, where it lacks it. The binary's length, its step budget, and what else running it needs are the machine's: no verifier of the core reads them.

**Type definitions and declaration kinds (fields 3 and 15).** Both serve discovery only. The act types a specification defines are those its text defines, as a verifier that implements it knows them, and so are the declaration kinds; no verifier checks an act, or a declaration, against field 3 or field 15. A `type-def`'s `payload-schema` is a CDDL rule for the type's payload, under Identity's conventions, naming the shared parts of the formats by the names they carry there; its `name` is what the header's line C3 writes for the type (the frame, §7). A `kind-def`'s `name` is what a client shows for a declaration of that kind.

#### The header lines

Every specification carries header lines (the frame, §7). Development's own lines translate a cMIP's specification, for every act of the four layers that names a cMIP by fingerprint in a socket, and for a specification itself:

| # | Name | Translates | Statement or pointer | Carried | Form |
| --- | --- | --- | --- | --- | --- |
| D1 | `cmip` | the field of the act that names the cMIP, as its layer's part lists its sockets (Text, task 4; Envelopes, tasks 5 and 11; Money, tasks 6, 16 and 17; Agreements, tasks 18 to 24); and inside field 0, `spec`, where it names a cMIP's act type | pointer: the cMIP, by its fingerprint, which is its MOR name | for each cMIP named | `mspec`, then `in` and the field's name; for an entry of a list, its position (`in parties, party 3`; `in powers, entry 1`), and for an entry of `powers` then `, sort` and its sort, as Agreements' part names it (Agreements, §3); on a specification's own act, one group for itself, its D1 written `this act` |
| D3 | `tasks` | the cMIP's specification, field 2 | statement | for each cMIP named | each task it declares, by its layer's name and the task's name in the frame's table (`Agreements, Ending condition`; `Money, Routing`), entries separated by `; `: every task it declares, not only the one it is named for; `none` where field 2 is absent |
| D5 | `parameters` | the parameters the socket holds beside the cMIP | statement | wherever the socket holds parameters | `as` the cMIP's `mspec` `reads them:`, then the translation of those bytes that the cMIP's own specification gives; where it gives none, `no translation given`; never a translation of the header's own, and never a fingerprint of the parameters. The form in which a specification gives the translation is not given (§6) |

D2's number is not used (the header's draft 2), nor D4's, which translated field 7, not written (§3). A media type in a bake's field 0, a rail Module and the Module an anchoring names are each shown by their own layer's line (Envelopes, V1; Money, M2; Agreements, A4), with no D group.

**The route to a text** (the frame, §4, C4). A specification finds its text directly, by field 9. A specification whose field 9 names an act the verifier holds that is not a Text act is **not valid**; where that act is not held, **unchecked** (the frame, §4).

**Line C5.** A specification stands on the specification field 5 names: it is an entry of C5, after `implements` and a space (the scribe's word, §6). Field 4 names what a specification relies on for discovery, and is no entry.

### 4. The validity rules

#### 4.1 A specification, named and frozen

**Rule 1. Named by its act.** A specification is named by its act id (the frame, §2), and its creator is its signer: names cannot collide, and there is no registry. What its text says is what the specification says; what its fields declare, a verifier reads from the act (§3). This document is named by its one fingerprint (rule 26), and by nothing else.

**Rule 2. Types by specification.** Every act names its type within the specification that defines it (the frame, §2; Envelopes, §3). Two specifications never define the same type: a type is a specification and a number. The types a specification defines are those its text defines, as a verifier implementing it knows them; field 3 only lists them. An act whose type its specification does not define, or whose payload is not in the form the specification gives it, is not an act of that layer, or of that cMIP, wherever the specification is implemented (Envelopes, rule 30).

**Rule 3. The creator's signature.** A specification is its creator's by the signature of its act, and by nothing inside it: no field names a creator, and field 1 is not written. A specification whose act its creator's rotation left out or disowned is **not valid** as its creator's (Identity, rule 34), and is shown so; it keeps its name, and a client that adopted it chose to (rule 11). This document has no creator (rule 26).

*Included commentary.* A specification's act id leads, by its creator's signature, to an identity, or, where it carries `for`, an agreement (§1), and to its payee pointer (Money, §2); and, by the specifications it names (fields 4 and 5), to theirs in the same way, every node of that map signed. What is paid along that map is the Terms' business (Agreements). Its limit: field 5 is read by verifiers (rule 9); field 4 is its creator's own claim, which no verifier checks (the MOR lead's wording; to check: Nobody, allegedly's to read).

**Rule 4. Never updated.** A changed specification is a new specification, with a new name (the frame, §1 and §2). The earlier one stays exactly as it was.

**Rule 5. Data formats outlive Modules.** Every act made under a cMIP or a Module is in the core's shape (Envelopes, §3), and what is agreed under one is in the core's words (Agreements, §3): what rests on a fading specification is taken to another by new acts, never by changing the old (the frame, §1; rule 12).

#### 4.2 Tasks

**Rule 6. One numbering.** Every task has one number, in the frame's table (the frame, §6), and a number is never reused. A cMIP declares each task it fills by that number, in field 2. A successor protocol may add tasks with new numbers; this document's never change.

**Rule 7. What a task asks.** For each task, the part of the layer that defines it states its one question, what the cMIP accepts and what it produces (the frame, §6). A cMIP that fills a task MUST accept everything the task requires and produce only what it allows; what it produces is taken by the layer whose socket it is, in that part's words.

**Rule 8. Only the tasks it declares.** A verifier counts a cMIP only for the tasks its specification declares in field 2, a guarantee no cMIP may break (the frame, §6). A cMIP named in a socket of a task it does not declare fills that socket with nothing: where the verifier holds the cMIP, the act that so names it is **invalid**, naming the cMIP and the task, since no act the verifier does not hold could make the cMIP declare it (the frame, §5); where it does not hold the cMIP, **unchecked**. One cMIP per socket (the frame, §6).

**Rule 9. Modules within cMIPs.** Several Modules may work at once under one cMIP (several rail Modules under the payment cMIP, one per rail: Money, §2), each naming that cMIP in field 5. A Module that works under this document with no cMIP (a key Module: Identity, §5) names this document, or a chapter of it, in field 5. A Module is a specification: it signs nothing, holds nothing and is paid nothing by itself; the identities acting under it do (the frame, §6).

#### 4.3 Adopting

**Rule 10. Unchecked until adopted.** A verifier that has not adopted a specification answers **unchecked** for every act under it, naming the specification, and never signs, pays or accepts under it (Envelopes, rule 30); an act signed under a scheme it has not adopted is unchecked in the same way (Identity, rule 9). An act whose `spec` names an act that is no specification (§2) is unchecked to every verifier, naming that act: no client has adopted it, and none can. Where a rule the verifier can apply shows such an act invalid (a text field that is not canonical: Text, rule 1), that is the answer (the frame, §5). A verifier that implements a text whose published specification is no specification has not adopted that specification, since adoption is of a published specification; an act naming it is unchecked to that verifier as to every other.

**Rule 11. Adoption by opt-in.** A client MAY fetch a specification by its fingerprint, show its text to the user, and adopt it on the user's choice (Envelopes, rule 31). Adoption is the client's own act, and no verifier checks it.

**Rule 12. Moving off a cMIP.** What rests on a cMIP moves to another by new acts: an agreement, by a new agreement whose closing pointer meets the old one's ending condition (Agreements, 5.5); never by changing the old (the frame, §1).

#### 4.4 Signing what a rule computes

**Rule 13. Signing what it computes.** *Client conformance.* Before its user signs anything that runs through a rule (a condition, a division of a payment), a client MUST show what the rule computes on a concrete example, with the specification's creator and enough of its fingerprint to tell it apart. The signer approves the numbers the code produces, not the description (Text, rule 6). No verifier can check this.

#### 4.5 Usage

Rule 14 is not written (§3, "Numbers never reused").

**Rule 15. Usage is evidenced by a party, never by the Module.** The evidence that a Module or a cMIP was used is an act signed by a party, never by the specification, which signs nothing (the frame, §6).

Rule 16 is not written (§3, "Numbers never reused").

#### 4.6 Discovery

**Rule 17. No core registry.** Discovery happens through use. Indexes, catalogues and repositories of specifications are clients and services, built above the core and competing like everything else above it; the core keeps none.

#### 4.7 New act types

**Rule 18. New act types need no task.** A cMIP may define act types for what no task foresaw, built from the core's pieces. Its acts are checked by its own rules, as a verifier that adopted it implements them, with the core's rules beneath (rule 20); a verifier that has not adopted it answers unchecked (rule 10). A cMIP that fills no task is named in no socket; its act types are named in `spec` and `type`, as every act's are (rule 2).

Rule 19 is not written: an agreement names cMIPs in its sockets and nowhere else (Agreements, §3), and Terms have no field for a specification outside them; what rule 19 asked of a client, that it sign nothing under a specification it does not implement, is Envelopes' rule 30 (the frame, §3). Draft 12's "extension", a cMIP Terms named outside the tasks, is not a thing of this part.

**Rule 20. Add, never subtract.** A cMIP may add rules, never relax the core's: what no cMIP may break (the frame, §6), and each part's own guarantees, hold whatever a specification says; an act the core's rules make invalid or not valid is so whatever a cMIP answers of it, and a verifier MUST NOT count it as valid under the cMIP.

Rule 21 is not written (§3, "Numbers never reused").

#### 4.8 Verification rules

**Rule 22. A rule names its machine.** Where a specification says that anyone can run its rule, the rule is published as a program, and its reference names the machine it runs on, by fingerprint (§3, field 6). The machine is a Module (rule 9). A client that lacks it answers **unchecked**, naming it (the frame, §5).

**Rule 23. The rule decides; the text explains.** Every verifier runs the rule and reaches the same answer, so the published rule decides what the specification checks. The text should match it.

**Rule 24. A mismatch is a bug.** Where a rule and its text disagree, the fix is a new specification with its own name; people adopt it by choice. The faulty specification stays on record, its creator's.

Rule 25 is not written (§3, "Numbers never reused").

#### 4.9 The root and a successor

**Rule 26. One root, seven names.** Below every specification there is one root: the frozen text of this document, named by its one fingerprint, computed from its canonical text as §3 says. Each of its seven chapters, the frame and the six parts, has a name computed from its own text by the same recipe (§3), and an act's `spec` names its chapter (the frame, §2). A chapter's text is a cut of the document's text, no byte changed. The frame's begins at the first byte of the document's text; each part's at the first byte of its heading line, `## ` and its layer's name (`## Identity`, `## Text`, `## Envelopes`, `## Money`, `## Agreements`, `## Development`), the one line of the document that is so written. Each chapter but the last ends at the last byte before the line break that ends its last line, which is out, as is the empty line after it: the two line breaks before the next chapter's heading line are in no chapter. Development's ends at the last byte of the document's text. So each chapter's text is canonical text on its own. A client ships the text, or its canonical bytes, and recomputes the fingerprint it accepts and the seven names, so that two clients can differ only about a text, which anyone can read. Every act a client accepts names this document, a chapter of it, or a specification whose text rests on it. This document has no creator: it is the protocol itself, and every identity's acts name it, so it cannot name a creator whose own genesis needs its name. A test suite is named the same way (§3). A text presenting another fingerprint is a different protocol: an act naming it names a specification this document does not (rule 10). *Included commentary.* A build and a list of fingerprints are signed by the same author, so checking one against the other checks nothing; a text anyone can read and hash is a root nobody has to take on trust.

**Rule 27. A successor changes the prefix.** A protocol that succeeds MOR and reuses its formats MUST use a different tag prefix in every tagged hash (the frame, §2), so that no act of one protocol is valid in the other. Nothing crosses as it is, and nothing is reinterpreted: an identity leaves for a successor by its end (Identity, §4.7); an agreement by its dissolution here, under its own ending condition, and new Terms there (Agreements, 5.5); what is owed is settled here or stays owed here (Money). A successor's specifications have new names.

### 5. The tasks handed to cMIPs

Development hands no task to cMIPs, and no field of a specification is a socket: fields 4 and 5 name specifications, cMIPs among them, and ask them no question, so neither is a socket (the frame, §6); field 2 names tasks by number. The tasks the other parts hand to cMIPs are numbered once, in the frame's table (the frame, §6): 1 to 3 Identity's, 4 Text's, 5 and 11 Envelopes', 6, 16 and 17 Money's, 18 to 24 Agreements'; 7, draft 12's conversion task, left the core (Money, §1); 8 to 10 and 12 to 15, given by draft 12 to tasks of the earlier texts, are not given, and never reused. Draft 12's own table is not written: the frame's is the one table, and each task's row is in its layer's part.

**What a cMIP declares.** A cMIP declares in its specification, and a verifier reads there and nowhere else: the tasks it fills (field 2; rule 8); the fields that an act naming it in a socket must carry for it (field 14; Agreements, 5.8.4), by their keys in the format of the layer whose socket it fills, so that a Terms act that lacks one is invalid as Agreements says; and, for discovery, the act types (field 3) and the declaration kinds (field 15) it defines. What a cMIP needs that depends on its parameters is not declared in bytes (§6). How a cMIP names a part of a body it reads, which Agreements' task 18 leaves to this part: a cMIP that reads parts names them in its own parameters; the core gives no form (§6).

**A declaration's kind.** A declaration in Identity's slot names a specification and a kind (Identity, rule 31). The kinds a specification defines are those its text defines, listed in field 15 for discovery; what a declaration of that kind means, and what its value carries, is that specification's text, read by a verifier that has adopted it. A verifier that has not adopted the specification answers unchecked for the declaration, and for nothing else of the chain act that carries it (Identity, rule 31). Each part defines its own kinds under its own name (Identity, §4.7; Money, §3).

### 6. Open technical parameters

The values these rules depend on and this part does not fix.

- **The seven names** (§3, `DEVELOPMENT`; rule 26; the frame, §9): each computed by rule 26's recipe over its chapter's text, cut as rule 26 says; their values wait for the frozen text.
- **The numbers of fields 14, 15 and 16, and of kinds 9 and 10** (§3): the scribe's, the codemeister's to confirm.
- **The form in which a specification gives the translation of its parameters** (D5): not given; a tool writes `no translation given`.
- **How a cMIP names a part of a body it reads** (Agreements, task 18): a cMIP that reads parts names them in its own parameters; the core gives no form.
- **What a cMIP needs that depends on its parameters** (field 14; Agreements, 5.8.4): field 14 declares what the cMIP needs in every case; a need that depends on its parameters is not declared in bytes, and what then follows is the cMIP's own answer in its socket, not Agreements' invalid.
- **The word of line C5's entries** (`implements`): the scribe's, the codemeister's to confirm.
- **How a specification's text states, for people, what its fields declare** (§3): its header (the frame, §7) and its words; no further form is given.
- **A key-exchange specification for sealing** (Envelopes, §3): no kind of this part gives one; where one is looked at is the MOR2 case study (the ledger, 6 December, "The post-quantum door: not specified yet").
- **Length bounds**: none beyond the formats'; relays set their own.
