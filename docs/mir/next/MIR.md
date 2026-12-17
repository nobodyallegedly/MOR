# MIR: MOR Inscribed Rules

*A draft. Nothing in it is frozen.*

## 1. Purpose

**MOR** (Media Over Relays) is the law where bytes can prove it, and the record where they cannot. Everything in it is an **act**: a few bytes signed by an identity, naming the act that came before it (§3). Every **verifier**, whoever applies these rules, decides alike what a signature, a hash or the naming of one act by another proves.

**The core** is the frozen part of the protocol. Its rules are held in this document, **the MIR** (MOR Inscribed Rules): MOR's common frame, then one **part** for each of six **layers**, Identity first (§2). The core states the bare minimum. It gives the language, and nothing else: how the building blocks are used, every rule of agreeing, and every use of MOR are outside it, in the **cMIPs** (community specifications that plug into the core's sockets, §6), the Modules beneath them (§6), and their own documents.

Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no cMIP or Module may be able to break. A rule that rests on a fact nobody can check becomes an act someone signs, a conformance rule, or nothing.

Once frozen, the core never changes. Nothing in MOR is updated: an act, a specification and the core itself are only published or signed again; every change is a new act.

***Included commentary.** A passage marked included commentary is commentary aimed at ensuring the core is used properly, where the specs could mislead someone into building a solution in one place when the protocol already has one to offer. It makes no rule, and no verifier reads it. Additional commentary is in the companion, `MIR-companion.md`.*

## 2. The six layers, and the direction

The core is six layers, counted from Identity and numbered so wherever a format names a layer: 0 Identity, 1 Text, 2 Envelopes, 3 Money, 4 Agreements, 5 Development. The numbers count the layers; the direction between them is below. Each layer has one part of this document, called by its layer's name; a layer's acts (§3), its rules and its sockets are written there, and nowhere else.

Identity is the ground: everything rests on it, and nothing works without it. An act of Identity is checked in Identity alone, by Identity's rules, whatever rests on it.

**The direction.** Text, Envelopes, Money and Agreements stack, in that order, on Identity. Among these four, a layer checks an act by its own rules, by those of the stacked layers below it, and by Identity's, on which everything rests; by nothing above. Of what rests on a layer above, it answers **shown** (§5), naming what it rests on: it establishes that the act names that thing, and no more, and leaves the verdict to the layer that holds the rule. Each stop lives where its act lives: what ends an act of a layer is that layer's part.

Development is read by every layer, and gives no verdict on another layer's act: a layer may read what Development's part defines, and waits on no verdict of Development's.

**Client conformance.** A **client** is software that holds, shows, signs and sends acts for a person. Every client implements Identity, Text and Envelopes. A client MUST implement every layer that defines an act it acts on, whole; a client that meets an act of a layer it does not implement MUST NOT treat it as valid, and a client that reads a layer and not the layers above it is a complete client of that layer: it shows an act that rests on a layer above as shown, naming what it rests on. A client MUST NOT sign, pay or accept anything whose specification it does not implement. A rule that only the signer's (§3) own client can honour is marked *client conformance*: no verifier can check it, and the text says so. Such a rule holds only in a client that is not compromised; the bytes cannot tell.

## 3. The act

- **Act**: any signed object. Every act has an **outside**, the part a relay (§7) can read, a locked **inside**, and a **signature**.
- **One signer.** Every act has exactly one **signer**, an **identity**: the hash of its genesis act, which never changes; its keys sign for it (Identity). Anything that needs two identities is two acts, the second naming the first.
- **Fingerprint**: the identifier the core gives to fixed bytes. It is a SHA-256 hash, 32 bytes, tagged in the style of BIP-340 so that hashes of different kinds of object are never confused; every tag the core uses begins with `MOR/`. What is named by fingerprint is referred to by that identifier and nothing else.
- **Act id**: an act's fingerprint. It is computed from the act's outside and not from its signature, so a signature never changes which act is meant. An act is named by its act id, never by a place.
- **How an act is signed.** The signature signs the act id, with a key of the signer's identity, under a scheme Identity names. Which key signs which act, and how it is bound to the identity, is Identity's (Identity, rules 1, 5 and 27). A verifier MUST check that the signature is valid for that key, and that the key is bound to the signer's identity by an act that counts. A verifier that does not implement the scheme MUST NOT treat the act as valid: it answers **unchecked** (§5).
- **How an act is written.** Every act is encoded in deterministic CBOR, in one shape; the encoding and its conventions are written once, below. Every text field is canonical text (Text).
- **Format**: what a type of act carries, written out field by field: which fields, of what kind, and which are required. Each layer's part gives the formats of its acts.
- **Closed formats.** Every map a format defines is closed. A key the format does not list, a required key missing, or a value of the wrong kind puts the bytes outside the format, and the answer is **not an act of that layer** (§5).
- **Specification**: a text that defines kinds of act and the rules they are read by: a chapter of this document, or one published as Development's part says, a cMIP or a Module among them. It is named by fingerprint.
- **Type**: one kind of act that a specification defines, with its format. Every act names, inside, its specification and its type within it.
- **Public and private.** A **public act** carries the key that opens its inside; a **private act**'s key is delivered to chosen recipients only, and a private act counts only once opened (rules 7 and 8).
- **The signer's line.** Every act other than an act of the signer's identity chain names in `prev` the signer's previous act in its sequence, or none where it starts one, and carries its position and running summary (Identity; rule 4).
- **Knot**: an act naming another act by its act id, in one of its fields. An act that names another came after it, providing a trace of order; combined, these traces order acts across signers. Where no knot ties two acts, directly or through others, the acts show no order between them.
- **Anchoring**: an act pointing to a record outside MOR, to state that the act existed at that point in time. Time is defined by that record, never by MOR.
- **Fork**: two acts naming the same predecessor, neither replacing the other. A verifier holding both answers **fork** (§5). What a fork means for the acts of a layer, and what resolves it, is that layer's part.
- **Hint**: a field that only helps a reader find or show something: where a home can be reached, where bytes can be fetched, a note for a client. A hint is never checked, and MUST NOT be used for any validity decision (Envelopes, rule 6).
- **Held, or not held.** An act counts for a verifier only once the verifier holds it fully. An act a verifier does not hold, or only holds in part, decides nothing: it never becomes a yes, and never a no (§5).

### Encoding and conventions

- **Deterministic CBOR.** An act is one CBOR data item in the core deterministic encoding of RFC 8949, section 4.2.1, with no bytes after it. In such an item every integer, length and tag argument is in its shortest form; no string, array or map has indefinite length; the keys of every map are in bytewise lexicographic order of their encodings, and no key appears twice; every floating-point value is in the shortest form that preserves it; every text string is valid UTF-8; no data item is nested more than 128 levels below the outermost one. A verifier MUST answer not an act (§5) for bytes that are not such an item.
- **Keys.** Every map the shape of an act defines has small unsigned integers as keys, numbered below. A map that carries a key the shape does not list, that lacks a key the shape requires, or whose value is of the wrong kind or length, is outside the shape: the bytes are not an act.
- **Hashes in an act.** Every hash an act carries is a byte string of 32 bytes. A tagged hash, under a tag written as its UTF-8 bytes, is SHA-256 of the tag's SHA-256, twice, followed by the bytes hashed: SHA-256(SHA-256(tag) ‖ SHA-256(tag) ‖ x). The shape of an act uses four tags: `MOR/act`, `MOR/inside`, `MOR/mmr-leaf` and `MOR/mmr-node`. Each layer's part gives the tags of the hashes it defines.
- **Text in an act.** Every text string in an act, a map's key included, MUST be canonical text, as Text defines it. An act that carries one that is not is not an act.

### The shape of an act

An act is an array of three items: `[ outside, locked, signature ]`.

The outside is a map with these keys, 2, 3 and 4 required:

| key | name | value | on which acts |
| --- | --- | --- | --- |
| 0 | signer | the signer's identity, a hash | every act but the one that begins an identity (Identity) |
| 1 | binding | the act of the signer's identity chain that bound the signing key, a hash | as Identity says |
| 2 | inside commitment | the tagged hash, tag `MOR/inside`, of the encoded inside | every act |
| 3 | locked hash | SHA-256, untagged, of the locked bytes | every act |
| 4 | nonce | 24 bytes | every act |
| 5 | content key | 32 bytes | a public act only |
| 6 | to | the recipients' identities, a non-empty array of hashes | where the signer names recipients |

The locked bytes are the encoded inside, locked with the content key and the nonce by XChaCha20-Poly1305 with no associated data: the ciphertext followed by its 16-byte tag.

The inside is a map with these keys, 0, 1, 4 and 10 required:

| key | name | value |
| --- | --- | --- |
| 0 | spec | the fingerprint of the act's specification |
| 1 | type | an unsigned integer: the type within that specification |
| 2 | prev | an array of at most one hash: the act before this one in the signer's sequence; empty on the first act of a sequence |
| 3 | objects | a non-empty array of pairs `[ chain, predecessor ]`, each a hash |
| 4 | payload | a map: the fields the type's format defines |
| 5 | position | an unsigned integer: the act's position in the signer's sequence |
| 6 | summary | a hash: the running summary of the signer's sequence before this act |
| 7 | acks | a non-empty array of hashes: acts of other signers this act acknowledges |
| 8 | refs | a non-empty array of references (§4) |
| 9 | hint | a text string: a hint |
| 10 | salt | 16 bytes |
| 11 | for | a hash: the agreement the act is made for (§4) |

The signature is an array of three items: `[ scheme, key, sig ]`. The scheme is an unsigned integer, 1, 2 or 3, naming a founding scheme, or a hash, the fingerprint of a specification that defines a scheme; the key and the signature are byte strings. The founding schemes, and the length of the key and of the signature under each, are Identity's.

- The act id is the tagged hash, tag `MOR/act`, of the encoded outside. A verifier MUST compute it from the outside as held, and MUST name the act by it and by nothing else.
- **Opening.** A verifier that holds the key of an act MUST check, in this order, that SHA-256 of the locked bytes equals the locked hash; that the key opens the locked bytes with the nonce; that the tagged hash, tag `MOR/inside`, of what they open to equals the inside commitment; and that what they open to is deterministic CBOR in the shape of the inside, with canonical text in every text string. An inside outside its shape makes the bytes not an act. An act whose locked bytes, key and commitment do not agree is not valid (§5) (open: the lead).
- The payload is read by the act's format (§3, Format). A key the format does not list, a required key missing, or a value of the wrong kind in the payload answers not an act of that layer, as Closed formats says; the shape itself is not in question.
- **Fresh values.** *Client conformance:* a client MUST draw a new content key, a new nonce and a new salt for every act it signs. No verifier can check it.

### Sequences

- **Sequence**: the line of one signer's acts outside its identity chain, in the order the signer made them, each naming in `prev` the act before it. Which acts begin a sequence, and how a sequence meets the signer's identity chain, is Identity's.
- A verifier that holds a sequence from its first act MUST check each act as the next of it: `prev` names the act before it, and is empty on the first; `position` is the position of the act before it plus one, and 1 on the first; `summary` is the running summary over every act before it, and the empty summary on the first. An act that does not fit its place in its sequence is not valid.
- **Running summary**: the root of a Merkle mountain range over the act ids of a sequence, in order. A leaf is the tagged hash, tag `MOR/mmr-leaf`, of an act id. A node is the tagged hash, tag `MOR/mmr-node`, of its left child followed by its right child. The range is a list of perfect binary trees, its peaks, highest on the left, as the binary digits of the number of acts. The root bags the peaks from right to left: the rightmost peak is the start, and each peak to its left is hashed with the result so far as a node, the peak on the left. The root of one peak is that peak. The **empty summary**, the root over no acts, is 32 zero bytes.

### Chains

- **Chain**: a line of acts that begins at one act, its **root**, and is named by the root's act id. Every later act of the chain names, in one entry of `objects`, the chain and its **predecessor**: the act of that chain it follows. An act MAY belong to several chains, one entry each. Which acts open a chain and which join one is each layer's part.
- A chain's order records when acts were added to it, never when the things they refer to were created. Inside a chain, "before" is read by reference to a specific act. Across chains, order is read from knots.
- A verifier holding two acts of one chain that name the same predecessor MUST answer fork (§3, Fork; §5). What a fork means for a layer's acts, and what resolves it, is that layer's part.

### Order

- Any act id in a field of an act the verifier holds is a knot, whatever layer either act belongs to. A verifier reads fields, never the content of a text or a work.
- **Shown after**: act B is shown after act A when the verifier holds a path of acts from B back to A, each naming the one before it by act id. The path proves after, never before, and never that something did not happen. Where an act on the path is not held, the order is unchecked (§5). Two acts joined by no path, directly or through others, show no order between them.
- Order against a record outside MOR is read through an anchoring (§3, Anchoring). Any act can be anchored. Only Agreements reads an anchoring, through its socket (§6, task 11); no other layer's answer rests on one.
- *Stated cost:* no answer of the core says that nothing came after an act, or that an act does not exist. Every answer of absence is given as far as the acts held show (§5, as shown).

### Public and private

- A public act (§3, Public and private) carries its content key at key 5 of the outside; any holder of the act opens it with that key. A private act carries none; how its key reaches its recipients is Envelopes'. A verifier that holds a private act and not its key holds the act in part: it decides nothing, and answers unchecked for whatever depends on the inside.
- The outside of every act, public or private, is readable by whoever holds the act. Anyone MAY check that the locked bytes hash to the locked hash; it needs no key.
- `to` names the recipients the signer chose. No verifier's answer rests on it; delivery is transport, which the core does not define (§7).

## 4. The common fields

A **common field** is a field of an act that the frame defines and that every layer reads the same way. There are six: `prev` (inside key 2), `objects` (key 3), `acks` (key 7), `refs` (key 8), `for` (key 11), and `text`, a field of the payload whose key each format gives. Every one of them that names an act names it by its act id.

- **`prev`** is read as Sequences says (§3).
- **`objects`** is read as Chains says (§3).
- **`acks`** names acts of other signers that this act acknowledges. Each is a knot (§3, Order). What a layer reads from an acknowledgement beyond order is that layer's part. Whether the field stands at all is not settled by the ground this draft was given (open: the lead).
- **`refs`** names acts or web resources this act refers to. A **reference** has one of three forms: an act id; an array `[ act id, signer ]`, the signer being the identity that signed the act named, a hint of where to look; or an array `[ address, hash ]`, the address a text string naming a web resource, the hash optional. A reference of the first two forms is a knot. An act fetched by following a reference MUST have the act id the reference names, or it is not the act referred to. Where the reference names a signer and the act fetched was signed by another identity, the reference is wrong and the act stands: neither act is made not valid by it. Nothing in a web resource is checked by a verifier; a reader MAY compare what it fetches at the address with the hash given.
- **`for`** names the act that begins an agreement, as Agreements' part defines it. An act that carries `for` is made in that agreement's name. Whether it counts there is Agreements' answer, valid or not valid (§5), by the power that agreement's own Terms give and by no other act. The layer the act belongs to answers only shown (§5), naming the agreement. Only agreements are acted for: where the act `for` names is held and is not one that begins an agreement, the act is not valid; a person's acts are signed by that person's own keys, whatever any Terms say. An act of Identity MUST NOT carry `for` (Identity).
  *Stated cost:* a party cannot later hand their voice to another within an agreement they are in. A party that wants an agent is, from the start, a mandate: an agreement as a party.
- **`text`** names, by act id, the Text act that carries the act's human form, with its header (§7). Every act of Envelopes, Money, Agreements and Development MUST reach such a Text act: directly, by `text` in its own format, or indirectly, through the acts it names. The Text act comes first; the acts that need it are made after it and point to it. An act of those four layers whose fields reach no Text act is not valid; one whose route to it runs through an act the verifier does not hold is unchecked. Acts of Identity and of Text carry no `text` and need none.

## 5. The answers

A **verifier's answer** is one word of this list, given with its ground: the rule it is given under, and the acts it rests on. The list is closed: a verifier MUST give one of these words and no other.

- **valid**: the core can verify it. The act is held fully, and passes every check the core makes from bytes: the shape, the signature, its place in its sequence, what it names, the rules of its layer and of the layers below it. In Agreements, valid is always given under the cMIPs the agreement names, and the answer names them.
- **not valid**: the act is held fully and fails a check the core makes.
- **not an act**: the bytes are outside the shape of an act (§3).
- not an act of that layer: the bytes have the shape of an act and fall outside the format of every type of that layer (§3, Closed formats).
- **unchecked**: the verifier lacks something it would need to answer: an act it does not hold or holds in part, a scheme, a cMIP or a Module it does not implement, a key it was not given. Unchecked is never a yes and never a no. An answer that depends on an unchecked answer is unchecked. A verifier that lacks a cMIP an act names MUST answer unchecked for every question that cMIP answers; it has no other way to the result.
- **not shown**: the verifier lacks nothing and the acts it holds do not show what is asked: no order between two acts, nothing to resolve, an act not yet anchored. A verifier MUST state, with not shown, what is not shown and why.
- **shown**: the act names the thing in question, and no more; the verdict is left to the layer that holds the rule (§2, The direction; §4, `for`).
- fork: two held acts of one chain name the same predecessor (§3, Fork).
- **disputed**: an answer of Agreements only. An act its signer's rotation left out, or its signer disowned, on which another party's act rests, is disputed, and what rests on it is disputed with it; Agreements' part says which acts. A disputed answer MUST name both: who disowned, with the rotation, and who relied, with the act. It never names one as the one at fault. The core settles nothing of a dispute: it stays disputed until it is settled within the rules and the agreement of those involved; a contest may follow.

Two qualifiers mark how far an answer reaches:

- **as shown**: as far as the acts the verifier holds show. Every answer of absence (nothing later, not ended, no second act) carries it, and names what it rests on: which acts, and, where Agreements names keepers, how many.
- **as anchored**: against the record the Terms name (§6, task 11), through the Module that reads it. Only Agreements gives it.
- An answer carries one of the two qualifiers, or neither; never both.

Rules on every answer:

- A verifier MUST answer alike for the same acts held, whoever runs it.
- Every refusal states its reason. Where an answer rests on a cMIP's answer, the verifier MUST name that cMIP by fingerprint; where a socket is empty, it MUST name the default of the layer's part.
- What a layer or a cMIP computes beyond these words (an agreement dissolved or not, an invoice settled or not) is given as the ground of an answer, never as an answer of its own. No word of human speech is an answer of the core.
- An act a verifier does not hold decides nothing (§3, Held, or not held). Where the acts held cannot compute an answer, the verifier says so, by unchecked, not shown or disputed, and leaves it to people.

## 6. Sockets

- **Task**: one question an act leaves to a cMIP. **Socket**: the field of an act's format that names the cMIP answering that question. A task is a socket: the table names each task and the socket that carries it. Every field of an act that names a cMIP is a task, and nothing else is.
- A cMIP (§1) is a specification (§3) that fills one or more sockets. **Module**: a specification a cMIP leans on and names by fingerprint: a signature scheme, a rail, a machine a rule runs on, the reading of a record outside MOR. A socket MUST name at most one cMIP; a cMIP MAY name several Modules, and MAY fill several sockets.
- **Answers with their ground.** A cMIP checks an act and gives its answer in the words of §5, with its ground. The verifier takes that answer for the socket's question and plugs it in where the layer's part says; it names the cMIP with its answer. The core says of a cMIP only that it gives its answer with its ground.
- A cMIP declares the tasks it fills (Development). A verifier MUST count a cMIP only for the tasks it declares, and MUST ignore any answer or act it gives for a task it did not declare.
- A cMIP MAY add rules and MUST NOT relax the core's: where a cMIP's answer and a rule of this document disagree, the rule of this document decides. **What no cMIP may break**: the shape of an act and the act id; one signer and its signature; held, or not held; the reading of knots and of a fork; the closed list of answers and their grounds; the direction between the layers. Each layer's part names its own guarantees beside these.
- Where a socket is empty, the layer's part gives the default, and every answer under it names the default. A verifier that does not hold the cMIP a socket names answers unchecked.
- A specification is named by its fingerprint (§3). Its publishing act is signed, and its signer is read from it (Development).

***Included commentary.** The core keeps no registry of specifications. A cMIP, a Module, a relay program or a client is found by its fingerprint, and its publishing act leads, by its signature, to the identity or the agreement that published it; what it names leads on in the same way (Development). A registry built beside the core adds nothing a verifier reads.*

**The one numbering.** Every task of the core has one number, given once across this document; a number names one task for good and is never given again. The numbers 7, 8, 9, 10 and 12 to 15 are not given.

| number | layer | name | socket |
| --- | --- | --- | --- |
| 1 | Identity | Identity proofs and credentials | (open: the lead) |
| 2 | Identity | Naming | (open: the lead) |
| 3 | Identity | Outside link proofs | (open: the lead) |
| 4 | Text | Text format | (open: the lead) |
| 5 | Envelopes | Media interpretation | (open: the lead) |
| 6 | Money | Payment | (open: the lead) |
| 11 | Agreements | Anchoring | `anchoring`, in Terms |
| 16 | Money | Routing | (open: the lead) |
| 17 | Money | Custody | (open: the lead) |
| 18 | Agreements | Body | a field of Terms or of a Statement, as Agreements' part names it |
| 19 | Agreements | Completion | as above |
| 20 | Agreements | Power | as above |
| 21 | Agreements | Ending condition | as above |
| 22 | Agreements | Spot | as above |
| 23 | Agreements | Kind | as above |
| 24 | Agreements | Keepers | as above |

Which field carries each socket is that layer's part; where the row says open, this draft was given the task's number and name and not its socket.

## 7. The header, and the three verbs

- **Header**: lines at the head of a Text act that is the human form of one or more acts, each line the human translation of one field of one of those acts, written from the bytes. The header is the client's: no verifier reads it, and no answer of §5 rests on it.
- **Template**: the one list of lines a header may carry: the common lines below, then the lines each layer's part adds. A header uses only the lines the acts it serves need. A field earns a line only where a person needs to know it in order to decide; what no byte holds is never a line: a name for a thing, what the words mean, whether something is the latest, and every answer of §5, which a client shows beside the header and never in it.
- The Text act comes first (§4, `text`), and contains the lines of every act it is the human form of, whether an act names it directly or reaches it through the acts it names. An act made before its text is named in the header by act id; an act made after it points to it.
- *Client conformance:* a client MUST write every line from the fields of the act, never from a person's hand. A client that shows an act with its text MUST check that each line the act's fields state is found in the header of the Text act the act reaches, as those fields state it. What a client does where they do not match is the client's decision; the core sets no rule for it.
- **The common lines**, carried by every act that has a header, in this order: the act's own id; the signer; the kind of the act, its layer and its type, in the core's own names; the text, the route by which the act reaches its Text act (§4); the chain, what the act stands on, a pointer that says "no longer valid" told apart from one that says "relied on", where the act has such a field; the agreement it is made for, where it carries `for`; each cMIP it names, by fingerprint, with the tasks that cMIP fills. The lines of each layer's acts are in that layer's part.

***Included commentary.** No verifier reads the header. A client that wants a line checked reads the field the line translates, and the verifier's answer on it.*

**The three verbs.** A **relay program** is a piece of code; a **relay** is a server running one. Three verbs name what happens to an act between people, one per actor: an uploader **lodges** an act at a relay; the relay **relays** it, taking it in and passing it on, reading nothing of its inside and vouching for nothing; a client **fetches** it from a relay.

- The core defines no transport. It defines how transport is specified: the form in which a relay program states what it does, on which layer, and which questions of clients it answers, and the names of those questions, in Development's part. What relays build in that form is theirs.
- No rule of the core requires a relay to answer any question or to accept any act. A relay program MAY refuse whole kinds of act, and states so in its statement.
- An act is the same act wherever it is fetched from: its act id names it, never a place (§3). What a layer makes of where an act was fetched from is that layer's part.
- A relay reads the outside of an act. It MAY check the locked hash (§3, Public and private); it needs no key.
- The first hop to an identity's acts is not the core's: an identity is shared with a pointer to where its acts are found, in a form a cMIP gives. MOR names no place where everything is found.

## 9. Open technical parameters

- **The fingerprints of this document.** The fingerprint over the whole document is the root. Each of its seven chapters, the frame among them, has a fingerprint computed from the chapter's own text by the recipe Development's part gives; an act names its chapter at key 0 of the inside. Development's part states to the byte where each chapter begins and ends. The values are fixed at the freeze.
- **The founding signature schemes** are numbered 1, 2 and 3, and the numbers do not change. No post-quantum signing scheme is specified in this version; a scheme published as a specification is named in the signature by its fingerprint, and an act under a scheme a verifier does not implement is unchecked (§3, How an act is signed) (open: the lead).
- **The lock** is one scheme, XChaCha20-Poly1305, and the shape of an act has no field that names another.
- **How an act is anchored**: where the proof that an act was pointed at a record outside MOR is held, and by which act, is not written (open: the lead).
- **The nesting depth** of an act is at most 128 levels below the outermost item (§3, Encoding and conventions).
