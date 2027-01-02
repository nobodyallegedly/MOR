# MIR: MOR Inscribed Rules

*A draft. Nothing in it is frozen.*

## How to read this document

This document is read by three kinds of reader: someone implementing a verifier or a client; someone designing a cMIP, a Module or a market above the core; and someone reviewing the core. Each reads the frame first, then the parts for the layers they implement or build on. Every client implements Identity, Text and Envelopes (§2), so those three parts are read by whoever writes a client.

The answers a verifier gives are a closed list (§5): one of those words, given with its ground, and no other. The words of that list are reserved for the verifier's answers: what a Module computes in its own words is kept apart from them (§5); a cMIP answers in those words, with its ground, and what else it says is its own (§6).

Three markings stand in the text. *Client conformance* marks a rule that only a client can honour, the signer's or a reader's: no verifier can check it, and the text says so (§2). *Stated cost* marks a consequence a rule has that the core accepts and does not mend, written beside the rule so that nobody builds as if it were not there (§2). *Included commentary* marks a passage that makes no rule and that no verifier reads, kept so that the core is used properly (§1).

Five conventions hold throughout:

- **Bold.** A term in bold is defined where it first appears, and is defined once. Bold also opens a bullet, an open parameter or a marking as its label; a definition is a bold term followed by what it means.
- **Field N.** In a format, "field N" is the entry of a map whose key is the unsigned integer N: every map the shape of an act defines has small unsigned integers as keys (§3, Encoding, Keys).
- **Counted from 1.** A position that the bytes count from 0 is displayed to a person counted from 1 (Appendix B).
- **Numbers are stable from the freeze.** From the freeze on, a rule, a type, a field, a kind and a task keep their numbers; a number retired after it is named where it falls, "Not written", and is never given again. Type, field, kind and task numbers retired before the freeze are already so named, and stay so.
- **A bare §N.** In a part, "§N" alone is that part's own section; "the frame, §N" is the frame's. In the frame, "§N" alone is the frame's own.

Words a reader meets before their definition, each with where it is defined:

- Act: any signed object; a few bytes signed by an identity, naming the act that came before it (§1; §3).
- Verifier: whoever applies these rules (§1).
- Layer: the core is six of them, counted from Identity, each with one part of this document (§2).
- Part: the chapter of this document that holds one layer's acts, rules and sockets, called by its layer's name (§1; §2).
- Specification: a text that defines kinds of act and the rules they are read by, named by fingerprint (§3).
- Fingerprint: the identifier the core gives to fixed bytes, a tagged SHA-256 hash of 32 bytes (§3).
- cMIP: a community specification that plugs into the core's sockets, filling one or more tasks (§1; §6).
- Module: a specification a cMIP or a layer's part leans on and names by fingerprint, a signature scheme or a rail among them (§6).
- Socket: the channel through which a task is asked, the place in an act that says who answers (§6).
- Task: one question the core hands to a cMIP, with what it accepts and what it produces (§6).
- Text act: an act of Text, type 0, whose payload carries one canonical text, the human form of the acts that reach it (§4, `text`; Text).
- Chain act: a genesis or a rotation, an act of an identity's chain (Identity, §2).
- Everyday act: every act of an identity but its chain acts, signed with the signing key (Identity, §2).
- Sequence: the line of one signer's acts outside its identity chain, each naming in `prev` the act before it (§3, Sequences).
- Chain: a line of acts that begins at one act, its root, and is named by the root's act id (§3, Chains).
- Knot: an act naming another act by its act id, in one of its fields; a trace of order (§3).
- Anchoring: the entry of an act, by its act id, in a record outside MOR, which shows that the act existed by that point of the record (§3).
- Home: a relay in the role Identity's part gives it; it holds an identity's chain acts and the acts of its sequences, and serves them (Identity, §2).
- Relay: a server running a relay program, operated by an identity (§7).
- Keeper: a relay in the role Terms give it; the relay an agreement's acts are fetched from (Agreements, §2).

## 1. Purpose

**MOR** (Media Over Relays) is the law where bytes can prove it, and the record where they cannot. Everything in it is an **act**: a few bytes signed by an identity, naming the act that came before it (§3). Every **verifier**, whoever applies these rules, decides alike what a signature, a hash or the naming of one act by another proves.

**The core** is the frozen part of the protocol. It is less a protocol than a building ground: one head everyone shares, an identity and a text that are the same for all, and as many arms and legs as people build on it, each working with its own set of community rules and sharing common implementations where they wish. Its rules are held in this document, **the MIR** (MOR Inscribed Rules): MOR's common frame, then one **part** for each of six **layers**, Identity first (§2). The core states the bare minimum. It gives the language, and nothing else: how the building blocks are used, every rule of agreeing, and every use of MOR are outside it, in the **cMIPs** (community specifications that plug into the core's sockets, §6), the Modules beneath them (§6), and their own documents.

Something belongs in the core only if it is part of the shared language every act is written in, or a guarantee no cMIP or Module may be able to break. A rule that rests on a fact nobody can check becomes an act someone signs, a conformance rule, or nothing.

Once frozen, the core never changes. Nothing in MOR is updated: an act, a specification and the core itself are only published or signed again; every change is a new act.

***Included commentary.** A passage marked included commentary is commentary aimed at ensuring the core is used properly, where the specs could mislead someone into building a solution in one place when the protocol already has one to offer. It makes no rule, and no verifier reads it. Additional commentary is in the companion, `MIR-companion.md`.*

## 2. The six layers, and the direction

The core is six layers, counted from Identity and numbered so wherever a format names a layer: 0 Identity, 1 Text, 2 Envelopes, 3 Money, 4 Agreements, 5 Development. The numbers count the layers; the direction between them is below. Each layer has one part of this document, called by its layer's name; a layer's acts (§3), its rules and its sockets are written there, and nowhere else.

Identity is the ground: everything rests on it, and nothing works without it. An act of Identity is checked in Identity alone, by Identity's rules, whatever rests on it.

**The direction.** Text, Envelopes, Money and Agreements stack, in that order, on Identity. Among these four, a layer checks an act by its own rules, by those of the stacked layers below it, and by Identity's, on which everything rests; by nothing above. Of what rests on a layer above, it answers **shown** (§5), naming what it rests on: it establishes that the act names that thing, and no more, and leaves the verdict to the layer that holds the rule. What ends an act of a layer, where anything does, is that layer's part: no layer above ends an act below it.

Development is read by every layer, and gives no verdict on another layer's act: a layer may read what Development's part defines, and waits on no verdict of Development's.

**Client conformance.** A **client** is software that holds, shows, signs and sends acts for a person. Every client implements Identity, Text and Envelopes. A client MUST implement every layer that defines an act it acts on, whole; a client that meets an act of a layer it does not implement MUST NOT treat it as valid, and a client that reads a layer and not the layers above it is a complete client of that layer: it shows an act that rests on a layer above as shown, naming what it rests on. A client MUST NOT sign, pay or accept anything whose specification it does not implement. A rule that only a client can honour, the signer's (§3) or a reader's, is marked *client conformance*: no verifier can check it, and the text says so. Such a rule holds only in a client that is not compromised; the bytes cannot tell.

**Stated cost.** A consequence a rule has that the core accepts and does not mend is marked *stated cost*, written beside the rule so that nobody builds as if it were not there.

## 3. The act

- **Act**: any signed object. Every act has an **outside**, the part a relay (§7) can read, a locked **inside**, and a **signature**.
- **One signer.** Every act has exactly one **signer**, an **identity**: the hash of its genesis act, which never changes; its keys sign for it (Identity). Anything that needs two identities is two acts, the second naming the first.
- **Fingerprint**: the identifier the core gives to fixed bytes. It is a SHA-256 hash, 32 bytes, tagged in the style of BIP-340 so that hashes of different kinds of object are never confused; every tag the core uses begins with `MOR/`. What is named by fingerprint is referred to by that identifier and nothing else.
- **Act id**: an act's fingerprint. It is computed from the act's outside and not from its signature, so a signature never changes which act is meant. An act is named by its act id, never by a place.
- **Counts**: an act, a value or a key counts where every verifier, from the bytes it holds, reckons it as holding: as the one in effect at its place, as valid toward what a rule reads it for, or as made in the name it claims. The **counting** act or value is the one that counts.
- **How an act is signed.** The signature signs the act id, with a key of the signer's identity, under a scheme Identity names. Which key signs which act, and how it is bound to the identity, is Identity's (Identity, rules 1, 5 and 8). A verifier MUST check that the signature is valid for that key, and that the key is bound to the signer's identity by an act that counts. Every verifier implements both founding schemes (§8); no act is unchecked for its scheme.
- **How an act is written.** Every act is encoded in deterministic CBOR, in one shape; the encoding and its conventions are written once, below. Every text field is canonical text (Text).
- **Format**: what a type of act carries, written out field by field: which fields, of what kind, and which are required. Each layer's part gives the formats of its acts.
- **Closed formats.** Every map a format defines is closed. A key the format does not list, a required key missing, or a value of the wrong kind puts the bytes outside the format, and the answer is **not an act of that layer** (§5).
- **Specification**: a text that defines kinds of act and the rules they are read by: a chapter of this document, or one published as Development's part says, a cMIP or a Module among them. It is named by fingerprint.
- **Type**: one kind of act that a specification defines, with its format. Every act names, inside, its specification and its type within it.
- **Public and private.** A **public act** carries the key that opens its inside; a **private act**'s key is delivered to chosen recipients only, and a private act counts only once opened (§3, Public and private).
- **The signer's line.** Every act other than an act of the signer's identity chain names in `prev` the signer's previous act in its sequence, or none where it starts one, and carries its position and running summary (Identity; §3, Sequences).
- **Knot**: an act naming another act by its act id, in one of its fields. An act that names another came after it, providing a trace of order; combined, these traces order acts across signers. Where no knot ties two acts, directly or through others, the acts show no order between them.
- **Anchoring**: the entry of an act, by its act id, in a record outside MOR, one the core neither defines nor reads, a chain, a log or a service read through its Module (§6), which shows that the act existed by that point of the record; the proof stands beside the act, in an act that points to the record. Time is defined by that record, never by MOR.
- **Line**: acts that follow one another, each naming the act before it, its **predecessor**, in the field its line gives; the first names none. The core has five kinds of line: a signer's sequence, by `prev` (§3, Sequences); the identity chain, by field 0, the chain act a rotation follows (Identity); a numbered line, by its own field (§3, Numbered lines); a chain in `objects`, by its entry (§3, Chains); a signer's line within an agreement, by `previous` (Agreements, 5.6).
- **Fork**: two acts naming the same predecessor, neither replacing the other. A verifier holding both answers **fork** (§5). What a fork means for the acts of a layer, and what resolves it, is that layer's part: for a sequence, Identity (rule 17); for the identity chain, Identity (rules 12 and 30); for a numbered line, §3, Numbered lines; for a chain in `objects`, §3, Chains; within an agreement, Agreements (5.7).
- **Hint**: a field that only helps a reader find or show something: where a home can be reached, where bytes can be fetched, a note for a client. A hint is never checked, and MUST NOT be used for any validity decision (Envelopes, rule 3).
- **Held, or not held.** An act counts for a verifier only once the verifier holds it fully. An act a verifier does not hold, or only holds in part, decides nothing: it never becomes a yes, and never a no (§5).

### Encoding

- **Deterministic CBOR.** An act, and every structure the core hashes or signs, is one CBOR data item in the core deterministic encoding of RFC 8949, section 4.2.1, with no bytes after it. In such an item every integer, length and tag argument is in its shortest form; no string, array or map has indefinite length; the keys of every map are in bytewise lexicographic order of their encodings, and no key appears twice; every floating-point value is in the shortest of the half, single and double forms that preserves it, a NaN's payload included; every text string is valid UTF-8; a simple value is written in one byte where it can be (0 to 23, `false`, `true`, `null` and `undefined`), and a two-byte simple value below 32 is not well formed; no data item is nested more than 128 levels below the outermost one, a level being counted at each array item, each map key and each map value, and the content of each tag. A verifier MUST answer not an act (§5) for bytes that are not such an item.
- **Tags and simple values** are allowed by the encoding and are carried: a tag's content is decoded and checked as the item it holds, and its meaning is never read. Whether a field may hold a tag, a floating-point value or a simple value is its format's; no format of the core allows a tag, a floating-point value, or a simple value other than `true`, `false` and `null`, except where the format says `any`.
- **Formats** are written in CDDL (RFC 8610). The kinds a format uses: `uint`, an unsigned integer of major type 0, from 0 to 2^64 − 1, which a negative integer never is; `bstr`, a byte string, `bstr .size n` one of exactly n bytes; `tstr`, a text string, canonical text (Text), an address or a hint included; `hash`, a byte string of 32 bytes; `true`, the value true alone; `any`, a value of any kind. An array is written `[ a, b ]` with its items in order, `[+ x]` for one or more items, `[* x]` for none or more, and `? x` marks an optional item or field.
- **Absent fields.** An optional field that is absent is not written, and is never written as `null` unless its format says `/ null`. A value written where the format says the field is absent puts the bytes outside the format.
- **Keys.** Every map the shape of an act defines has small unsigned integers as keys, numbered below. This document calls such an entry a field, and writes it field N. A map that carries a key the shape does not list, that lacks a key the shape requires, or whose value is of the wrong kind or length, is outside the shape: the bytes are not an act. A key that is not an unsigned integer puts the bytes outside the shape; a key that appears twice is refused by the encoding.
- **Hashes in an act.** Every hash an act carries is a byte string of 32 bytes. A tagged hash, under a tag written as its UTF-8 bytes, is SHA-256 of the tag's SHA-256, twice, followed by the bytes hashed: SHA-256(SHA-256(tag) ‖ SHA-256(tag) ‖ x). A tag is a fixed string, never a reference to a layer or to anything else. Plain SHA-256, untagged, is used only where a text says so. The shape of an act uses four tags: `MOR/act`, `MOR/inside`, `MOR/mmr-leaf` and `MOR/mmr-node`. Each layer's part gives the tags of the hashes it defines. A specification's hashes (§6) are under tags of its own: fixed strings given in its words, beginning `MOR/`, never a tag a part of this document names; whether two specifications share a tag is theirs.
- **Text in an act.** Every text string in an act, a map's key included, MUST be canonical text, as Text defines it. An act that carries one that is not is invalid (§5).
- **A signature inside a payload** signs what its format says it signs, and nothing of the frame's.
- **No length bound.** The core sets no bound on the length of an act. A home or a relay MAY set its own.

### The shape of an act

An act is an array of three items: `[ outside, locked, signature ]`.

The outside is a map with these fields, 2, 3 and 4 required:

| field | name | value | on which acts |
| --- | --- | --- | --- |
| 0 | signer | the signer's identity, a hash | every act but the one that begins an identity (Identity) |
| 1 | binding | the act of the signer's identity chain that bound the signing key, a hash | as Identity says |
| 2 | inside commitment | the tagged hash, tag `MOR/inside`, of the encoded inside | every act |
| 3 | locked hash | SHA-256, untagged, of the locked bytes | every act |
| 4 | nonce | 24 bytes | every act |
| 5 | content key | 32 bytes | a public act only |
| 6 | to | the recipients' identities, a non-empty array of hashes | where the signer names recipients |

Bytes whose outside lacks a required field are outside the shape: not an act (§5). An act that carries no `signer` is read as one that begins an identity; where it is not one, it is outside the shape, not an act, said with no layer's name. An act that carries no `binding` where Identity requires one is invalid, whatever its layer: its own bytes show that no key can be found for its signature (Identity, rule 7).

The **content key** locks one inside, or one media object (Envelopes); it is drawn new for every act, and for every object, as Envelopes says. The locked bytes are the encoded inside, locked with the content key and the nonce by XChaCha20-Poly1305 with no associated data: the ciphertext followed by its 16-byte tag.

The inside is a map with these fields, 0, 1, 4 and 10 required:

| field | name | value |
| --- | --- | --- |
| 0 | spec | the fingerprint of the act's specification |
| 1 | type | an unsigned integer: the type within that specification |
| 2 | prev | an array of hashes: the act before this one in the signer's sequence; empty on the first act of a sequence |
| 3 | objects | a non-empty array of pairs `[ chain, predecessor ]`, each a hash |
| 4 | payload | a map: the fields the type's format defines |
| 5 | position | an unsigned integer: the act's position in the signer's sequence |
| 6 | summary | a hash: the running summary of the signer's sequence before this act |
| 7 | | not written, and never reused |
| 8 | refs | a non-empty array of references (§4) |
| 9 | hint | a text string: a hint |
| 10 | salt | 16 bytes |
| 11 | for | a hash: the agreement the act is made for (§4) |

The salt is 16 bytes, unpredictable to anyone without the signer's secrets, so that the inside commitment cannot be computed by guessing the inside.

The signature is an array of three items: `[ scheme, key, sig ]`. The scheme is an unsigned integer, 1, 2 or 3, or a hash, the fingerprint of a specification; the key and the signature are byte strings. In an act's signature the scheme is 1 or 2, naming a founding scheme; a signature whose scheme is 3 or a hash is invalid. The founding schemes, which of an identity's keys each is tied to, and the length of the key and of the signature under each, are Identity's.

- The act id is the tagged hash, tag `MOR/act`, of the encoded outside. A verifier MUST compute it from the outside as held, and MUST name the act by it and by nothing else. A verifier that holds two copies of one act id that differ in their signature MUST keep the one whose signature is valid; what a relay does with the other is Envelopes'.
- **Opening.** A verifier MUST check an act in this order: that the outside is in its shape; that SHA-256 of the locked bytes equals the locked hash; then, where it holds the key, that the key opens the locked bytes with the nonce; that the tagged hash, tag `MOR/inside`, of what they open to equals the inside commitment; and that what they open to is deterministic CBOR in the shape of the inside, with canonical text in every text string. Bytes outside the shape of the outside or of the inside, or nested too deep, are not an act. An act whose locked bytes do not hash to its locked hash, or whose key does not open them, or whose inside does not hash to its commitment, is invalid (§5).
- The payload is read by the act's format (§3, Format). A key the format does not list, a required key missing, or a value of the wrong kind in the payload answers not an act of that layer, as Closed formats says; the shape itself is not in question.
- **Fresh values.** *Client conformance:* a client MUST draw a new content key, a new nonce and a new salt for every act it signs. No verifier can check it.

### Sequences

- **Sequence**: the line of one signer's acts outside its identity chain, in the order the signer made them, each naming in `prev` the act before it. Which acts begin a sequence, and how a sequence meets the signer's identity chain, is Identity's.
- Every act outside the signer's identity chain MUST carry `prev`, `position` and `summary`. An act that lacks `prev`, or whose `prev` has more than one entry, is invalid, act by act. `position` and `summary` are not checked act by act: their absence reads as not fitting the sequence, and their values are checked when the sequence is rebuilt from its first act to a tip an act of the signer's identity chain keeps (Identity). An act that does not fit its place cannot be proven kept. To a verifier that cannot rebuild the sequence, they are unchecked. Proving that a private act lies on a sequence needs its key.
- A verifier that holds a sequence from its first act MUST check each act as the next of it: `prev` names the act before it, and is empty on the first; `position` is the position of the act before it plus one, and 1 on the first; `summary` is the running summary over every act before it, and the empty summary on the first. An act that does not fit its place in its sequence cannot be proven kept, and is not shown as kept.
- **Running summary**: the root of a Merkle mountain range over the act ids of a sequence, in order. A leaf is the tagged hash, tag `MOR/mmr-leaf`, of an act id. A node is the tagged hash, tag `MOR/mmr-node`, of its left child followed by its right child. The range is a list of perfect binary trees, its peaks, highest on the left, as the binary digits of the number of acts: a leaf is added as a peak of height 0, and while the two rightmost peaks are of one height they are merged into a node, which takes their place. The root bags the peaks from right to left: the rightmost peak is the start, and each peak to its left is hashed with the result so far as a node, the peak on the left. The root of one peak is that peak. The **empty summary**, the root over no acts, is 32 zero bytes. What an act of the identity chain records of a sequence's tip is Identity's. Test vectors for the summary over 0 to 11 acts, a three-act sequence among them, are given with Envelopes' conformance vectors (§8).

### Chains

- **Chain**: a line of acts that begins at one act, its **root**, and is named by the root's act id. Every later act of the chain names, in one entry of `objects`, the chain and its predecessor: the act of that chain it follows. An act MAY belong to several chains, one entry each. A chain MAY branch and merge: an act that merges branches names, in several entries, the same chain with a predecessor of each branch. Which acts open a chain and which join one is each layer's part.
- A chain's order records when acts were added to it, never when the things they refer to were created. Inside a chain, "before" is read by reference to a specific act. Across chains, order is read from knots.
- A verifier holding two acts of one chain that name the same predecessor, neither of which the other names, MUST answer fork (§3, Fork; §5). What a fork means for a layer's acts, and what resolves it, is that layer's part.

### Numbered lines

- **Numbered line**: a line of acts of one type by which a value is stated and replaced: each act carries a version and, after the first, names the act before it in the field its format gives. In the core, three lines are numbered, each read by its own part: Identity's routes, Envelopes' encryption key and Money's payee pointer; the part says what the line is of, which field names the act before, and what is read of the act that counts.
- A verifier follows a numbered line from version 1, each act naming the one before it and carrying its version plus one; the latest act of an unbroken, unforked line counts. Two acts naming one predecessor, or two of version 1, are a fork from that point, from the start for two of version 1, so that none counts from there; a client uses the last act before the fork and warns the owner, who resolves it by rotating: a fork behind an act the owner's later rotation kept is resolved by that rotation (Identity, rules 16 and 17).

### Order

- Any act id in a field of an act the verifier holds is a knot, whatever layer either act belongs to. A verifier reads fields, never the content of a text or a work.
- **Shown after**: act B is shown after act A when the verifier holds a path of acts from B back to A, each naming the one before it by act id. The path proves after, never before, and never that something did not happen. Where an act on the path is not held, the order is unchecked (§5). Two acts joined by no path, directly or through others, show no order between them.
- Order against a record outside MOR is read through an anchoring (§3, Anchoring). Any act can be anchored. Only Agreements reads an anchoring, through its socket (§6, task 11); no other layer's answer rests on one.
- *Stated cost:* no answer of the core says that nothing came after an act, or that an act does not exist. Every answer of absence is given as far as the acts held show (§5, as shown).

### Public and private

- A public act (§3, Public and private) carries its content key at field 5 of the outside; any holder of the act opens it with that key. A public act whose content key does not open its inside is invalid. A private act carries none; how its key reaches its recipients is Envelopes'. A verifier that holds a private act and not its key holds the act in part: it decides nothing, MUST NOT treat the act as valid for anything that depends on its inside, and answers unchecked for it.
- The outside of every act, public or private, is readable by whoever holds the act. Anyone MAY check that the locked bytes hash to the locked hash; it needs no key.
- `to` names the recipients the signer chose. No verifier's answer rests on it; delivery is transport, which the core does not define (§7).

## 4. The common fields

A **common field** is a field of an act that the frame defines and that every layer reads the same way. There are five: `prev` (inside field 2), `objects` (field 3), `refs` (field 8), `for` (field 11), and `text`, a field of the payload whose number each format gives. Every one of them that names an act names it by its act id.

- **`prev`** is read as Sequences says (§3). The field is an array so that the first act of a sequence carries it empty; it never holds more than one entry (§3, Sequences).
- **`objects`** is read as Chains says (§3).
- **`refs`** names acts or web resources this act refers to. A **reference** says "look at this" and no more: it is no entry of a chain, and no layer's part reads more into it. It has one of three forms: an act id; an array `[ act id, signer ]`, the signer being the identity that signed the act named, a hint of where to look; or an array `[ address, hash ]`, the address a text string naming a web resource, the hash optional. The two array forms are told apart by their first item, a byte string or a text string. A reference of the first two forms is a knot for order (§3) and nothing else to the core; a cMIP MAY read a reference under its own rules, for its own answer, and the core reads nothing more into it for that. An act fetched by following a reference MUST have the act id the reference names, or it is not the act referred to. Where the reference names a signer and the act fetched was signed by another identity, the reference is wrong and the act stands: neither act is made invalid by it. The signer of an act that begins an identity is as Identity says. Nothing in a web resource is checked by a verifier; a reader MAY compare what it fetches at the address with the hash given.
  *Client conformance:* a client that writes a reference to a public act MUST hold that act and MUST name its signer; for a private act, naming the signer is the writer's choice; a reference to a web resource names no signer.
- **`for`** names the **root of an agreement**: the act id of the Terms act that begins it, as Agreements' part defines it. Any act but an act of Identity MAY carry it; an act of Identity MUST NOT. An act that carries `for` is made in that agreement's name. Whether it counts there is Agreements' answer, valid or not valid (§5), by the power that agreement's own Terms give and by no other act, the completion, the dissolution and the anchoring of those Terms deciding too; what else of them bears on it is Agreements' part. The layer the act belongs to answers only shown (§5), naming the agreement. An act that carries no `for` is made in its signer's name only, and MUST NOT later be counted as made for anyone. Only agreements are acted for: where the act `for` names is held and is not one that begins an agreement, the act is not valid; a person's acts are signed by that person's own keys, whatever any Terms say.
  *Stated cost:* a party cannot later hand their voice to another within an agreement they are in. A party that wants an agent is, from the start, a mandate: an agreement as a party, built by its cMIP.
- **`text`** names, by act id, the **Text act** that carries the act's human form: an act of Text, type 0, whose payload carries one canonical text, which any client can display, with its header (§7). Every act of Envelopes, Money, Agreements and Development MUST reach such a Text act: directly, by `text` in its own format, or indirectly, through the acts it names. The route is each layer's: each part names, in its §3, the field by which its acts reach their Text act; an act of a type a specification defines reaches it through its specification (Development, rule 16). The Text act comes first; the acts that need it are made after it and point to it. An act of those four layers whose fields reach no Text act is not valid; one whose route to it runs through an act the verifier does not hold is unchecked. Acts of Identity and of Text carry no `text` and need none; nor does an encryption key (Envelopes, type 4), an act of Identity's kind (Envelopes, rule 4), nor a key delivery for an act that needs none (Envelopes, §3).

## 5. The answers

A **verifier's answer** is one word of this list, given with its ground: the rule it is given under, and the acts it rests on. The list is closed: a verifier MUST give one of these words and no other, and no layer's part adds a word of its own; each layer's part says of which of its things each word is said. A verifier answers questions; it decides no dispute.

- **valid**: the core can verify it. The act is held fully, and passes every check the core makes from bytes: the shape, the signature, its place in its sequence, what it names, the rules of its layer and of the layers below it, and the rules of the cMIP each of its sockets names, with the core's guarantees (§6) beneath them: one check, not two. In Agreements, valid is always given under the cMIPs the agreement names, and the answer names them.
- **not valid**: the act is held fully and fails a check the core makes. Not valid is not invalid.
- **invalid**: the act's own bytes show that it cannot count as what it claims to be: its locked bytes, key or commitment do not agree (§3, Opening), its `prev` is missing or has more than one entry (§3, Sequences), its signature's scheme is 3 or a hash (§3, The shape of an act), a text string of its inside is not canonical (§3, Text in an act), or a layer's part says so of one of its checks. An invalid act counts for nothing; it stays readable, and a verifier shows it, with the answer. Invalid is given only where nothing that could still arrive would change the answer: from the act's own bytes and the specifications it names, or from them with a held act they name, where no act the verifier does not hold could make it otherwise. Where a later act could change the answer, the word is not valid. Each part says which of its checks gives which.
- **not an act**: the bytes are outside the shape of an act (§3). It is said with no layer's name.
- not an act of that layer: the bytes have the shape of an act and fall outside the format of the type they claim (§3, Closed formats). It is said with the layer's name, "not a Money act", or with the specification's where a type a specification defines was named (Development, rule 16); one wording, so that a client displays one thing.
- **unchecked**: the verifier lacks something it would need to answer: an act it does not hold or holds in part, a cMIP or a Module it does not implement, a key it was not given, a relay a rule names that it could not reach. Of a specification, not held, not implemented and not adopted are read alike here: one a verifier does not hold it cannot have adopted, and one it does not implement it has not adopted (Development, §2 and rule 1). Unchecked is never a yes and never a no. An answer that depends on an unchecked answer is unchecked. A verifier that lacks a cMIP an act names MUST answer unchecked for every question that cMIP answers; it has no other way to the result.
- **not shown**: the verifier lacks nothing, the acts it holds do not establish what is asked, and no act held names it: no order between two acts, nothing to resolve, an act not yet anchored. A verifier MUST state, with not shown, what is not shown and why, and, where an act it does not hold might show it, that too.
- **shown**: the acts the verifier holds establish it under the rules. Of a thing that rests on a higher layer, shown says that the act names it, and no more; the verdict is left to the layer that holds the rule (§2, The direction; §4, `for`).
- fork: two held acts of one chain name the same predecessor (§3, Fork).
- **disputed**: an answer of Agreements only. An act its signer's rotation left out, or its signer disowned (Identity, §2), on which another party's act rests, is disputed, and what rests on it is disputed with it; so is a dissolution where an obligation it would end is disputed; Agreements' part says which acts. A disputed answer MUST name both: who disowned, with the rotation, and who relied, with the act. It never names one as the one at fault. The core settles nothing of a dispute: it stays disputed until it is settled within the rules and the agreement of those involved; a contest may follow.
- **dissolved** and **not dissolved**, of an agreement, and **met** and **not met**, of an obligation, are Agreements' answers, given as Agreements' part says. **settled** and **not settled**, of an invoice, are Money's. Each is given with its ground, as every word of this list is.

Qualifiers mark how far an answer reaches:

- **as shown**: as far as the acts the verifier holds show. Every answer of absence (nothing later, not ended, no second act) carries it, and names what it rests on: which acts, and, where Agreements names keepers, how many and which.
- **as anchored**: against the record the Terms name (§6, task 11), through the Module that reads it. Only Agreements gives it.
- An answer carries one of the two qualifiers, or neither; never both. Where an answer rests on the anchoring the Terms name, as anchored takes the place of as shown.
- **per anchoring**: Agreements' qualifier for an answer that would differ under another anchoring, given with the other anchoring named, as Agreements' part says.
- **relied on, set aside**: Agreements' qualifier for an act set aside that another party had relied on, as Agreements' part says.

Rules on every answer:

- A verifier MUST answer alike for the same acts held, whoever runs it.
- Every refusal states its reason. Where an answer rests on a cMIP's answer, the verifier MUST name that cMIP by fingerprint; where a socket is empty, it MUST say "by default", naming the default of the layer's part; where a cMIP's own default answered, "by this cMIP's default".
- No word of human speech is an answer of the core. What a Module computes in its own words (a rail's valid, invalid, pending and unknown among them) is the Module's and is kept apart from these words; the core's answer on it is given in the words of this list. Development gives its answers in the words of this list; the output of a verification rule a specification defines keeps that specification's own words, and is given as the ground of an answer.
- Where two layers answer of one act, each answers in its own right, and a client displays each answer marked as its layer's.
- An answer about the world, a payment made (Money, §2), a record read, MUST report who stated it: the act, the Module or the cMIP it rests on.
- A verifier MUST NOT report that value moved except on a receipt, as Money says.
- A verifier that stops before it has followed every act an answer rests on answers unchecked, and says how far it followed. It MUST NOT answer not shown or invalid because it stopped.
- An act a verifier does not hold decides nothing (§3, Held, or not held). Where the acts held cannot compute an answer, the verifier says so, by unchecked, not shown or disputed, and leaves it to people.
- A check that fails decides. Where one check of an act fails and another cannot be made, the answer is the failing check's word, not valid or invalid as its rule says, and the unchecked check is named beside it; an act is unchecked only where no check of it fails and one cannot be made. Each part runs its checks in the order it states, so that where two fail every verifier names the same reason first.

## 6. Sockets

- **Task**: one question the core hands to a cMIP, with what it accepts and what it produces, each stated in its layer's part. **Socket**: the channel through which a task is asked: the place in an act, named by its layer's part, that says who answers and through which the answers the task allows come back (§5). Task and socket are two sides of one coin: each socket asks one task, and the same question asked in two fields is two tasks. What stands at the other end, a cMIP with its parameters, a Module reached for its cMIP, a record, each part says of its own sockets.
- A cMIP (§1) is a specification (§3) that fills one or more tasks. Anyone MAY write one. It is named by its fingerprint, which is its MOR name. **Module**: a specification a cMIP or a layer's part leans on and names by fingerprint: a signature scheme, a rail, a machine a rule runs on, the reading of a record outside MOR, the code that plays a kind of media. A socket MUST name at most one cMIP, with the parameters that cMIP takes; a cMIP MAY name several Modules, and MAY fill several sockets, asked each apart. Many cMIPs MAY compete for one task; the signer of the act chooses, by naming one.
- A Module signs nothing, holds nothing and is paid nothing; evidence that a Module was used is signed by a party, as Development says.
- **Answers with their ground.** A cMIP checks an act and gives its answer in the words of §5, with its ground. Three tasks change no answer of the core: Identity's task 1, Text's task 4 and Envelopes' task 5; there the cMIP answers in its own words, which are never the core's. The verifier takes that answer for the task and plugs it in where the layer's part says; it never computes the task's output itself; it names the cMIP with its answer. The core says of a cMIP only that it gives its answer with its ground.
- A cMIP declares the tasks it fills (Development). A verifier MUST count a cMIP only for the tasks it declares, and MUST ignore any answer or act it gives for a task it did not declare.
- A cMIP MAY add rules and MUST NOT relax the core's: where a cMIP's answer and a rule of this document disagree, the rule of this document decides. **What no cMIP may break**: the shape of an act and the act id; one signer and its signature; held, or not held; the reading of knots and of a fork; the closed list of answers and their grounds, and how they are given; a cMIP counts only for the tasks it declares; a record of status or of money counts only with something the one it benefits could not have produced alone; a protection over a party changes only with that party's signature; no cMIP answers over a dispute without naming it, and what is disputed is shown disputed until it is settled; the direction between the layers. Each layer's part names its own guarantees beside these.
- Where a socket is empty, the layer's part gives the default, and every answer under it says "by default" and names it; where the part gives none, an empty socket asks nothing. A default is a declared option, never a third rule. A verifier that does not hold the cMIP a socket names answers unchecked.
- A specification is named by its fingerprint (§3). Its publishing act is signed, and its signer is read from it (Development).

***Included commentary.** The core keeps no registry of specifications. A cMIP, a Module, a relay program or a client is found by its fingerprint, and its publishing act leads, by its signature, to the identity or the agreement that published it; what it names leads on in the same way (Development). A registry built beside the core adds nothing a verifier reads.*

**The one numbering.** Every task of the core has one number, given once across this document; a number names one task for good and is never given again. The numbers 7, 8, 9, 10 and 12 to 15 are not given.

| number | layer | name |
| --- | --- | --- |
| 1 | Identity | Identity proofs and credentials |
| 2 | Identity | Naming |
| 3 | Identity | Outside link proofs |
| 4 | Text | Text format |
| 5 | Envelopes | Media interpretation |
| 6 | Money | Payment |
| 7, 8, 9, 10 | | not given, and never reused |
| 11 | Agreements | Anchoring |
| 12, 13, 14, 15 | | not given, and never reused |
| 16 | Money | Routing |
| 17 | Money | Custody |
| 18 | Agreements | Body |
| 19 | Agreements | Completion |
| 20 | Agreements | Power |
| 21 | Agreements | Ending condition |
| 22 | Agreements | Spot |
| 23 | Agreements | Kind |
| 24 | Agreements | Keepers |

Task 11 is asked through the one socket named `anchoring`, in Agreements' Terms, which names the record; the anchoring cMIP is the one the Module that reads that record works under. An act is **anchored** once entered in the record, as the anchoring task answers (Agreements, rule 5.9.5); an act that names an anchoring without that answer merely claims one. How an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11).

## 7. Relays, and the header's one rule

- **Header**: lines at the head of a Text act that is the human form of one or more acts, each line the human translation of one field of one of those acts, written from the bytes. The header is the client's: no verifier reads it, and no answer of §5 rests on it. Acts of Envelopes, Money, Agreements and Development carry header lines, the encryption key (Envelopes, type 4) excepted; acts of Identity and of Text carry none, and where one is listed in a header it is written by its layer and type, in the kind line's form (Appendix B). A tool reads an act's layer from the inside's `spec`, for every act.
- The Text act comes first (§4, `text`), and contains the lines of every act it is the human form of, whether an act names it directly or reaches it through the acts it names. The software prepares every act beneath what the person asks, then the text with their header, and publishes the text first. The header names no act that comes after it: it states the lines that act will carry. An act made before its text is named in the header by act id, as a value in a block's line; an act made after it points to it.
- *Client conformance:* a client MUST write every line from the fields of the act, never from a person's hand. A client that displays an act with its text MUST check that each line the act's fields state is found in the header of the Text act the act reaches, as those fields state it. What a client does where they do not match is the client's decision; the core sets no rule for it. A good client refuses the act, labels it "not matching" and makes it non-actionable. No verifier can check this: a compromised client writes the text, the header and the act alike, and nothing shows.

***Included commentary.** No verifier reads the header. A client that wants a line checked reads the field the line translates, and the verifier's answer on it.*

**The three verbs.** A **relay program** is a piece of code; a **relay** is a server running one, operated by an identity, whose identifier the relay's is (§8). A home and a keeper are relays in roles that Identity and Agreements name. Three verbs name what happens to an act between people, one per actor: an uploader **lodges** an act at a relay; the relay **relays** it, taking it in and passing it on, reading nothing of its inside and vouching for nothing; a client **fetches** it from a relay.

- The core defines no transport. It defines how transport is specified: the form in which a relay program states what it does, on which layer, and which questions of clients it answers, and the names of those questions, in Development's part. What relays build in that form is theirs.
- No rule of the core requires a relay to answer any question or to accept any act. A relay program MAY refuse whole kinds of act, and states so in its statement. A relay MAY do more than lodge, relay and fetch, as a service; the core does not depend on it.
- Nothing a relay says is trusted unless it is signed: a relay's word about what it holds, what it has seen or when, counts only as the signed act of the identity that operates it.
- An act is the same act wherever it is fetched from: its act id names it, never a place (§3). What a layer makes of where an act was fetched from is that layer's part.
- A relay reads the outside of an act. It MAY check the locked hash (§3, Public and private); it needs no key.
- The first hop to an identity's acts is not the core's: an identity is shared with a pointer to where its acts are found, in a form a cMIP gives. MOR names no place where everything is found.

## 8. Open technical parameters

- **The fingerprints of this document.** The fingerprint over the whole document is the root. Each of its seven chapters, the frame among them, has a fingerprint computed from the chapter's own text by the recipe Development's part gives; an act names its chapter at field 0 of the inside. Development's part states to the byte where each chapter begins and ends. The values are fixed at the freeze.
- **The founding signature schemes** are two, each tied to one of an identity's keys: scheme 1 is the signing key's, scheme 2 the chain key's (Identity, §3, Identity's conventions). Scheme 3 is named and not given, and its number is never reused; the numbers do not change. Every verifier implements both. A post-quantum scheme for the signing key is MOR2's; none is specified in this version, the chain key's scheme being post-quantum already. A scheme published as a specification is not an identity's: its fingerprint names it only for a signature inside a payload, as a cMIP or an agreement defines it, never for the key that signs an act.
- **The lock** is one scheme, XChaCha20-Poly1305, and the shape of an act has no field that names another.
- **How an act is anchored**, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11).
- **The field of `text`** in each layer's formats is that layer's part's. `for` is one field, field 11, in Terms and Statements too (Agreements, §2).
- **The identifier of a relay** is the identity that operates it, and none of its own.
- **The nesting depth** of an act is at most 128 levels below the outermost item (§3, Encoding).
- **Test vectors** of the running summary over 0 to 11 acts are given with Envelopes' conformance vectors.

## Appendix A. Written for people

*Client conformance. No verifier reads this appendix.*

The core names everything by hash; a person reads a hash in one of these forms, and a verifier reads none of them.

- **The human form of a hash** is bech32m (BIP-350): a label, the separator `1`, the data in bech32's alphabet of 32 characters, and a checksum of six characters, in lowercase. A reader MUST accept the same string written all in capitals, and MUST refuse one in mixed case.
- **The labels**: `mid`, an identity, the hash of its genesis act; `mact`, an act id; `mkey`, a key: Identity's `[ scheme, key ]`, or Envelopes' encryption key, in deterministic CBOR; `mspec`, the fingerprint of a specification, a chapter's name and the root's among them (Development, rule 21); `mwork`, the hash of a work's complete plaintext (Envelopes). A label names what kind of thing follows and nothing more; the same bytes under another label are another thing.
- A reader MUST refuse, and say why, a string whose checksum fails; one in mixed case; one whose label neither this appendix nor a specification the reader implements defines; one whose data is of the wrong length or shape for its label; and one of another kind than the kind asked for, naming both the kind asked and the kind given.
- **No form for a secret.** No secret, a private key or a content key among them, has a human form; a reader that is shown one in a human form has been shown something no client writes.
- **Where it lives.** An identity's human form MAY be followed by `?r=` and a hint of where its acts can be fetched, percent-encoded (RFC 3986), each further hint after `&r=`. The hints stand outside the checksum and are checked by nothing; a reader MAY look there first, and what it gets back counts only as the signed acts it is, and not because of where it was found.
- A bare string of 64 hexadecimal characters, `0` to `9` and `a` to `f`, is read as a hash only where it comes from a program the client calls or is called by, or from a file the client wrote itself, and is read as the kind asked for. From a person, or from any text a person may have written, a client accepts the human form only.
- A cMIP MAY define a label of its own for the hashes it introduces, never one of the five above, and says so in its specification.

## Appendix B. The header

*Client conformance. No verifier reads this appendix.*

- **Template**: the one list of lines a header may carry: the common lines below, then the lines each layer's part adds. A header uses only the lines the acts it serves need. A field earns a line only where a person needs to know it in order to decide; what no byte holds is never a line: a name for a thing, what the words mean, whether something is the latest, and every answer of §5, which a client displays beside the header, marked as the verifier's, and never in it.
- A line is a **value line**, whose value is read from a field and written in the core's own names, or a **pointer**, whose value is a hash, written in a human form (Appendix A). An amount is written in Money's terms. A line marked *always* is carried by every act that has a header, with the value its row gives where the field is absent; one marked *wherever present*, by every act that carries its field. What stands in backquotes is written as it stands; "and" between two parts of a value is one space. A position that the bytes count from 0 MUST be displayed counted from 1.
- **The common lines**, in this order: `act`, the act's own id, a pointer in the form `mact`, always, which in a text is the line that opens the act's block, `act` and its number, and is not itself compared; `signer`, the identity that signed, from the outside's field 0, a pointer in the form `mid`, always; `kind`, the **kind line**, the layer and the type of the act, in the core's own names, read from the inside's `spec` and `type`, separated by `, `, with the kind the layer's part adds, a value line, always; a type a specification defines is written as that specification's `mspec` and the type's name, or `type` and its number where the specification gives no name; `text`, the **text line**, the route by which the act reaches its Text act (§4), a pointer, always: the text's `mact`, then `, directly, by` and the field, or `through` the acts on the route and `, by` the field; `this text` where the act is the text's own, whose id is computed over the header; `act` and a number for the act of another block; `none` where the act's type has no route yet; `chain`, the **chain line**, what the act stands on, each field its layer's part lists as a stand-on field, written as the field's name, a space and the `mact`, entries separated by `; `, a pointer, wherever present, a pointer that says "no longer valid" told apart from one that says "relied on", and never `prev`, `refs` or any field a layer's part uses in their place; `for`, the agreement the act is made for, where it carries `for`, in Agreements' form. Each cMIP an act names is written by its fingerprint, with the tasks it fills. The lines of each layer's acts are in that layer's part.
- **No line** for: `to`; a title or a name; a referral; an act or a field of Identity; the nonce, the salt, a bake's locked hash and the content key; a stand-on field as a line of its own outside the chain line; a cMIP's author, text or name, beyond its fingerprint; a verifier's answer; what the words mean; any word of human speech. What is not a common line is each layer's part.
- **The least form.** *Client conformance:* the first lines of the text are the header: the line `MOR header`, the blocks, the line `MOR header end` and one empty line; then the words. One block per act prepared with the text, each opened by `act` and its number, counted from 1 in the order the acts are published; the number stands for an act that has no act id yet, and a value of another block is written as `act` and that block's number. Each line is a name, a colon, a space and a value; several values on one line are separated by `; `; a value not yet known when the text is written is `to come`. The lines of a block are in the template's order: the common lines, then the layer's. The header is canonical text: no tab, no line ending in a space.
- **Matching.** *Client conformance:* a client compares an act with its own block: the block whose kind is the act's, whose signer is the act's or `to come`, then whose `for` is the act's, and which the act's route reaches. An act that has no block, one made after the text, is compared with the nearest block on its route, and its common lines are displayed and not compared, each marked "displayed, not compared". A pointer is compared by the fingerprint it shows, whatever is written beside it; `this text` with the text's own act id; `act` and a number with the act of that block. A line that no rule compares is marked "shown: not a line to compare", whatever the header holds. Each line compared is one of: matching; not matching; not in the header, which a line still held as `to come` is.

# Identity

## 1. Purpose

Identity gives every act its signer. This part states which keys sign for an identity, how those keys change, where an identity's acts are kept and found, what of an identity's acts a change of keys keeps, how an identity is named and linked, and how an identity ends. An act of Identity is checked by this part and the frame, and by nothing else. No format of this part lists `for`, `text` or a route to a text (the frame, §4).

## 2. Definitions

- **Signing key**: the key that signs an identity's acts outside its identity chain. It is a key of founding scheme 1, declared by the chain act that binds it, and signs for the identity until the next rotation binds another. It never adds to the identity chain (rule 6).
- **Chain key**: the key that signs an identity's rotations, and nothing else. It is a key of founding scheme 2, committed before it is used: each chain act carries the commitment of the chain key that will sign the next rotation, and that rotation's signature reveals the key. A chain key signs once.
  ***Included commentary.** There are two keys so that they can be kept apart, for safety. The chain key is used once, for one rotation; storing it in a client makes no sense.*
- **Owner**: whoever holds an identity's current signing key and the chain key its chain last committed. *Stated cost:* whoever holds both keys is the owner: an identity taken with both keys can be ended, rotated or linked only by whoever took it, and the core has no act by which the one robbed says so.
- **Identity chain**: the line of one identity's chain acts: its genesis, then its rotations, each naming the one before it by act id and carrying its **position**, 0 for the genesis and 1 for the first rotation. A **chain act** is a genesis or a rotation.
- **Genesis**: the act that begins an identity (type 0). Its act id is the identity.
- **Rotation**: a chain act (type 1), signed by the chain key, that binds a new signing key, commits the next chain key and records what of the identity's sequences is kept; it may also change the homes, the home rule, the declarations or the audit, disown acts, or carry the end.
- **Everyday act**: every act of an identity but its chain acts. It is signed with the signing key, carries `signer`, `binding` and `prev`, and lies in one of the identity's sequences (the frame, §3, Sequences). Its `binding` names the chain act that bound the key that signs it. An identity keeps one sequence or several, as its owner chooses; devices working in parallel keep separate sequences.
- **Kept tip**: an entry of a rotation naming, for one sequence of the identity, the last act the rotation keeps, with that act's position and the running summary over the sequence up to and including it. The **kept ancestry** of a rotation is its kept tips and every act they descend from through `prev`, so that anyone can show that an act lies within it without opening a private act.
- **Disowned**: named by a rotation, by act id, as not the identity's own, though within its kept ancestry.
- **Home**: a relay (the frame, §7) in the role this part gives it: it holds an identity's chain acts and the acts of its sequences, serves them to whoever asks, and signs a home receipt for each chain act it accepts. A home is declared by the identity of its **operator**, which signs the home's receipts, log summaries and objections, and by an **address hint**, a text saying where the home can be reached, never checked. A home is named by its operator's identity and by nothing of its own; it never signs for the owner; "home" names a role, not a size. Homes are counted per operator (rule 2). A home whose operator is the identity itself is **self-hosted**, and an identity that is its own home is a **self-hosted identity**.
- **Home receipt**: an act (type 2) by a home's operator stating that the chain act it names is the first valid act the home accepted for that identity at that position, and at which position in the home's own log. It counts only alongside the act it names.
- **Home rule**: what decides, among an identity's homes, which homes' receipts make a rotation count, and which of two competing rotations counts: one home **authoritative**, or a **threshold** of distinct operators; declared by the identity, or the default this part gives (rule 32).
- Counts, in this part (the frame, §3): of a chain act, that it is the chain's act at its position for every verifier; of a receipt, an objection, an absence statement or a cosignature, that it is read toward what it is evidence of.
- **Log summary**: an act (type 9) by a home's operator stating the size of the home's log of receipts and its root, a Merkle tree hash over the log. An **auditor** is any identity the owner declares to check that each new log summary of a home extends the last, to cosign it, and to sign absence statements; an auditor need run no relay. A **cosignature** (type 10) is an auditor's act over a log summary; an **absence statement** (type 13) is an auditor's act naming a homeless rotation and a home it found not answering. An **audit** is a declaration by the identity that its homes' receipts count only under a log summary **cosigned** by at least a stated number of its auditors (rule 37).
- **Route**: an entry of a routes act (type 3) stating where acts of one **scope** are found, the scope being a specification or everything else. An **outbox route** says where the identity's own acts of that scope are fetched; an **inbox route** says where others deliver acts of that scope addressed to it. Everything in a route is a hint.
- **Name**: an act (type 4) by which an identity claims a text as its name under a naming cMIP (task 2); a **name withdrawal** (type 5) ends the claim.
- **Link**: a two-sided tie between an identity and another identity, or an account on another protocol: a **link claim** (type 6) by one side and a **link confirmation** (type 7) by the other; a **link termination** (type 8) by either side ends it. Either side may start a link: an account on another protocol signs first, and the MOR identity publishes the claim carrying that signature as its proof. A link gives no authority.
- **Declaration**: an entry of a genesis or a rotation stating, under a specification and a kind that specification defines, a value; the layers' parts and cMIPs' specifications define the kinds. The **declarations slot** is the field that carries them, which only the chain key changes (rule 14).
- **End**: the declaration, of the kind this part defines under its own name, by which the identity ends on MOR. An end whose value points to an account on another protocol is the **transfer**: the identity ends here, one way, and points to where its holder continues.
- **Homeless rotation**: a rotation marked homeless, by which an owner whose homes are **gone**, shown no longer to serve as rule 42 says, moves the identity to new homes under the new homes' receipts.
- **Objection**: an act (type 12) by the operator of a home a homeless rotation leaves, naming the homeless rotation and showing the home alive after it was made.
- **Closure**: a flag carried in an operator's own rotation stating that every home of that operator stops serving every identity (rule 46).
- **Escape endorsement**: an act (type 14) signed with the owner's current signing key, naming a homeless rotation; with it the homeless rotation carries both keys, and is an **escape with both keys** (rule 48). It may name earlier rotations at the same position as **abandoned**: rotations the owner gives up, which never count afterwards.
- **Final**: of a homeless rotation, that no objection can make it not valid any longer (rule 50); until then it is **provisional**.
- **Succession** and **recovery**: Identity has no succession: no act of this part makes an identity another's, and no one acts in an identity's name. The recovery this part gives an owner is the escape with both keys; there is no other.

## 3. The data each act carries

### Identity's conventions

- **The chain key commitment** is the tagged hash, tag `MOR/safety`, of the scheme's bytes followed by the key's bytes. The scheme's bytes are one byte holding the number of the chain key's scheme, 2 (rules 1 and 8). A verifier MUST compute it from the scheme and the key as the rotation's signature gives them, the scheme having been checked to be 2; a signature whose scheme is not the one the commitment was computed over does not match it.
- **The signature schemes.** The founding schemes and the lengths each sets:

| scheme | name | public key | signature | used by |
| --- | --- | --- | --- | --- |
| 1 | Schnorr over secp256k1 (BIP-340) | 32 bytes, x-only | 64 bytes | the signing key |
| 2 | SLH-DSA-SHA2-128s (FIPS 205) | 32 bytes | 7,856 bytes | the chain key |

  A signature under scheme 2 is made in FIPS 205's pure mode, with no pre-hash, over the 32 bytes of the act id, with the context string `MOR`. A key or a signature of a founding scheme whose length is not the table's makes the act invalid; so does a key of scheme 1 that is no point of its curve, which is no key: a verifier checks it where a rotation declares one (rule 8), a genesis or a signature showing it by itself. The column "used by" is a rule: the signing key is of scheme 1 and the chain key of scheme 2, and a verifier checks it at every chain act (rules 1 and 8). Scheme 3 is named and not given (the frame, §8).
- **Hashes.** Every hash this part defines is tagged, but one: plain SHA-256 is used in Identity only in the Merkle tree of a home's log (type 9).
- **The forms this part's formats use**, in CDDL:
  - `scheme = 1 / 2 / 3 / hash`: the form is kept as the bytes have it; of its values, 1 is the signing key's founding scheme and 2 the chain key's; 3 is named and not given (the frame, §8), and a hash, the fingerprint of a specification, names no scheme of an identity's key, so a signature, a signing key or a chain key commitment whose scheme is 3 or a hash is invalid (the frame, §3; rules 1 and 8); any other value is invalid.
  - `signing-key = [ scheme, key: bstr ]`. This is the form of a key in the human form `mkey` (the frame, Appendix A).
  - `chain-key-commit = [ scheme, commit: hash ]`.
  - `home = [ operator: hash / null, hint: tstr ]`: the operator's identity, `null` for the identity itself; the address hint.
  - `home-rule = [ 0, index: uint ] / [ 1, threshold: uint ]`: form 0 names one home, authoritative, by its index in the home list, counted from 0; form 1 names how many distinct operators' homes must hold a rotation.
  - `audit = [ threshold: uint, auditors: [+ hash] ]`.
  - `declaration = [ spec: hash, kind: uint, value: any / null ]`: `null` removes the kind. Within one chain act, each pair of specification and kind appears once; a chain act whose list carries a pair twice is outside the format, not an Identity act.
  - `other-side = [ protocol: tstr, identifier: bstr ]`: an account on a protocol, named as that protocol names it. A MOR identity is written with the protocol `mor`, three small letters exactly, and the identity's 32 bytes as the identifier; a `mor` identifier of another length names no MOR identity, and no client follows it.
  - `kept-tip = [ act: hash, position: uint, summary: hash ]`: the summary is the running summary including the act at that position, the one the next act of the sequence would carry.
  - `route = [ scope: hash / null, hints: [+ tstr], ? kind: 0 / 1 ]`: the scope a specification's fingerprint, or `null` for everything else; kind 0, the outbox route, is the default and is written as absent, never as 0; kind 1 is the inbox route.
- **The outside and the inside of Identity's acts.** A genesis carries no `signer`, no `binding`, no `prev` and no `objects`; its signer is the identity it begins. A rotation carries `signer` and no `binding`; it carries no `prev` in the inside, naming the chain act before it in its own payload; `objects` on a rotation, if present, is not read. An inside position or running summary on a chain act is not read, nor are its `refs`, its hint or an outside `to`. Every other act of Identity is an everyday act and carries `signer`, `binding` and `prev`. An act of these types whose outside or inside departs from this is invalid.
- **What an Identity act names in `objects`.** A name withdrawal names the name act it withdraws, in an entry `[ signer, name act ]`. A link confirmation and a link termination name the link claim they answer, in an entry `[ claim's signer, claim ]`; a verifier reads any entry whose second item is the claim. A cosignature names the log summary it signs, in an entry `[ home's operator, log summary ]`. For these four kinds one such entry is enough, and the act may carry more, each naming an act; two Identity acts naming one act so are a fork of that chain as Envelopes reads it, which Identity reads as normal and on which nothing of Identity turns. An objection, an absence statement and an escape endorsement name exactly one entry, `[ identity, homeless rotation ]`: the identity whose homeless rotation is in question, and that rotation; more entries, or none, puts the act outside its format.
- **Which key signs which type.** The genesis is signed by the signing key it declares; a rotation by the chain key the chain act before it committed; a home receipt, a log summary and an objection by the operator's signing key, in the operator's own sequence; a cosignature and an absence statement by the auditor's signing key, in the auditor's own sequence; routes, names, links and name withdrawals by the identity's signing key, in its sequence; an escape endorsement by the owner's current signing key, its `binding` naming the chain act just before the homeless rotation it endorses.
- **Types not written.** Types 11, 15 and 16 are not written, and never reused.

### Type 0, Genesis

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | signing key | `signing-key`: the first signing key | yes |
| 1 | chain key | `chain-key-commit`: the commitment of the chain key that signs the first rotation | yes |
| 2 | homes | `[+ home]`: at least one home | yes |
| 3 | home rule | `? home-rule`: only with several homes (rule 2) | no |
| 4 | declarations | `? [+ declaration]` | no |
| 5 | audit | `? audit` | no |

No other field is written.

### Type 1, Rotation

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | prev | a hash: the chain act before this one | yes |
| 1 | position | `uint`, from 1: this act's position in the identity chain | yes |
| 2 | signing key | `signing-key`: the new signing key | yes |
| 3 | chain key | `chain-key-commit`: the commitment of the chain key that signs the next rotation | yes |
| 4 | kept | `[* kept-tip]`: the sequences kept, one tip each | yes |
| 5 | disowned | `? [+ hash]`: the acts disowned | no |
| 6 | homes | `? [+ home]`: the new home list, replacing the one in effect | no |
| 7 | home rule | `? home-rule / null`: a new rule, or `null` to remove the declared rule | no |
| 8 | declarations | `? [+ declaration]` | no |
| 9 | | not written, and never reused | no |
| 10 | audit | `? audit / null`: a new audit, or `null` to remove it | no |
| 11 | homeless | `? true`: the rotation is a homeless rotation (rule 41) | no |
| 12 | closure | `? true`: the operator's homes close (rule 46) | no |
| 13 | reason | `[ kind: uint, ? note: tstr ]`: the owner's statement of why the rotation keeps what it keeps; kind 0 nothing pruned, 1 key stolen, 2 key lost and used, 3 device lost or seized, 4 client at fault, 5 duress, 6 error, 7 withdrawn; the note at most 140 bytes; a kind not listed, a note longer, or kind 0 with a disowned act at field 5, puts the rotation outside its format | yes |

A field that is absent leaves what the chain had in effect; fields 7 and 10 written as `null` remove it. Fields 11 and 12 are written only as `true`, and are absent otherwise. The end is a declaration at field 8 (rule 14, The end): `[ IDENTITY, 0, true / other-side ]`, `IDENTITY` being this part's own fingerprint; `true` is an end with no pointer, an `other-side` is the transfer; any other value is invalid.

### Type 2, Home receipt

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | identity | a hash: the identity whose chain act is held | yes |
| 1 | act | a hash: the chain act | yes |
| 2 | position | `uint`: the chain act's position in the identity chain, 0 for the genesis | yes |
| 3 | log position | `uint`: the receipt's position in the home's log | yes |

The log position is a counter the home keeps, 0 for its first receipt and one more for each receipt it signs, for any identity; it is the receipt's index in the home's Merkle tree (type 9). The log is the home's, and a home is its operator: an operator running several relays keeps one log across them, and rule 35 counts its receipts across them as one home's.

### Type 3, Routes

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | version | `uint`: 1 for the identity's first routes act, then the previous version plus one | yes |
| 1 | previous | `? hash`: the routes act this one replaces; absent only at version 1 | no |
| 2 | routes | `[* route]` | yes |

Version 0, version 1 with field 1 written, or a later version without it, is invalid. An identity MAY declare no inbox route.

### Type 4, Name

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | name | `tstr`: the text claimed | yes |
| 1 | naming | a hash: the cMIP that answers task 2 for this claim | yes |

Field 1 is the socket of task 2.

### Type 5, Name withdrawal

The payload is an empty map. The name withdrawn is named in `objects`.

### Type 6, Link claim

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | other side | `other-side`: the account the identity claims a link to | yes |
| 1 | proof | `? bstr`: a proof, for task 3, that the other side is the claimant's | no |

### Type 7, Link confirmation

The payload is an empty map. The claim confirmed is named in `objects`.

### Type 8, Link termination

The payload is an empty map. The claim whose link ends is named in `objects`. A termination is signed by the MOR side of the link; an account on another protocol ends a link by that protocol's own means.

### Type 9, Log summary

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | size | `uint`: the number of receipts in the home's log | yes |
| 1 | root | a hash: the Merkle tree hash over the log | yes |
| 2 | | not written, and never reused | no |

A home's summaries are ordered by the operator's sequence (the frame, §3, Sequences); whether one extends another is shown by a consistency proof alone.

The root is the Merkle tree hash of RFC 9162, section 2.1, with plain SHA-256, over the act ids of the home's receipts in log order: a leaf is SHA-256 of the byte 0x00 followed by the act id, a node is SHA-256 of the byte 0x01 followed by its left child and its right child, and the root over no receipts is SHA-256 of nothing. A receipt's log position is its index in the tree.

**The proofs a verifier is handed.** Proofs are not acts; a home serves them on request beside its summary, and anyone may carry them. A verifier checks a proof only where it holds both acts the proof names.

- `inclusion-proof = [ summary: hash, receipt: hash, index: uint, path: [* hash] ]`: the summary a log summary's act id, the receipt a home receipt by the same operator, the index equal to the receipt's field 3 and lower than the summary's size, the path the audit path of RFC 9162, section 2.1.3.1. A verifier checks it by section 2.1.3.2 against the summary's size and root; an index that is not the receipt's field 3 proves nothing.
- `consistency-proof = [ old: hash, new: hash, path: [* hash] ]`: two log summaries of one operator and the consistency path of RFC 9162, section 2.1.4.1; a verifier checks it by section 2.1.4.2. An old size of 0, or larger than the new, proves nothing.

A proof that fails proves nothing, and makes no act invalid.

### Type 10, Cosignature

The payload is an empty map. The log summary cosigned is named in `objects`.

### Type 12, Objection

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | identity | a hash: the identity whose homeless rotation the home objects to | yes |

### Type 13, Absence statement

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | operator | a hash: the operator whose home did not answer | yes |
| 1 | | not written, and never reused | no |

What an auditor saw of the home is shown by its cosignatures alone.

### Type 14, Escape endorsement

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | abandoned | `? [+ hash]`: earlier rotations at the same position that the owner abandons | no |

## 4. The validity rules

### The genesis

Rule 1. Genesis. A verifier MUST check a genesis so: its outside carries no `signer` and no `binding`, and its inside no `prev` and no `objects`; the scheme and key in its signature are the signing key its field 0 declares, whose scheme is 1, and the signature is valid under it; the chain key commitment at its field 1 names scheme 2; it declares at least one home; a home rule it declares fits its homes (rule 2); an audit it declares is satisfiable (rule 37). A genesis that fails any of these is invalid. The identity is the genesis act's id, and the genesis is the identity's chain act at position 0. Where a rule of the core asks for the signer of a genesis, it is the identity the genesis begins.

Rule 2. Several homes: the home rule, and its default. A verifier counts an identity's homes by distinct operators: every entry whose operator is `null`, and every entry naming the identity itself, count together as one operator, the identity; every other entry counts under the identity it names, once however many entries name it. With several homes a genesis or a rotation MAY declare a home rule; a declared rule is valid only where the home list names at least two distinct operators; under form 0 the index MUST be below the number of entries; under form 1 the threshold MUST be at most the number of distinct operators and more than half of it. A verifier MUST check a declared rule against the home list in effect with it, at the genesis and at every rotation (rules 1 and 8). Where no rule is declared, the default of rule 32 applies; the default is always one of the two declared forms, never a third. Under either form, at most one of two competing rotations can ever count (rule 30). The home list and the rule in effect are those the latest counting chain act sets. *Stated cost*: distinct operators are distinct identities, and the core cannot tell whether one party stands behind several; the choice of homes is part of the owner's own security, as rule 3 says of a single home.

Rule 3. A single home's security is the owner's. Where an identity's homes are of one operator, or one home is authoritative, that home's receipt alone makes a rotation count (rule 9), and a verifier checks it against no other home. *Client conformance:* a client SHOULD tell an owner who relies on a single home, or on an authoritative home, plainly, that the home's key security is part of their own. No verifier can check it.

Rule 4. Self-hosting is a trust model. A self-hosted identity is trusted on its own signatures: its rotation counts with no home receipt, and first held wins (rule 13) does not apply to it; a verifier holding one rotation at a position counts it. A self-hosted home signs no home receipts: the rotation the identity itself serves stands in for one, and the identity re-homes by a rotation that counts on its own signatures. A homeless rotation at a self-hosted identity counts only with an escape endorsement (rule 48), and only once the new homes' receipts meet the new rule: its old home, the identity itself, is never gone. Two rotations served at one position of a self-hosted identity are a fork nothing resolves: no rotation counts there, and the owner leaves it only by the escape with both keys (rule 12, second exception).

### The checks on every act

Rule 5. The verifier runs the checks. A verifier MUST run this part's checks, in this order: the checks on every act (the frame, §3, Opening; rules 6 and 7); the genesis checks (rule 1); the rotation checks (rule 8); the everyday checks (rules 7 and 16 to 18); the home receipt checks (rules 21, 22, 24 and 37); conflicting home receipts (rules 35 and 36); log summaries and audits (rules 37 to 39); the homeless procedure (rules 41 to 45 and 48 to 50); the objection and absence statement checks (rules 44 and 45); resolving an operator (rule 23); which rotation counts (rules 9 and 10); which value counts (rule 57; rules 53, 54 and 14). Where a check does not say what its failure means, the act is invalid. A check the verifier cannot run for want of an act it does not hold makes the act unchecked. In particular, a verifier MUST check the signature against the key it names, and, for an everyday act, that the `binding` names a counting chain act that bound that key (rule 7). A verifier MUST itself compute from signed acts which chain act is the tip, which key signs and whether a rotation counts, and MUST NOT take a home's or any relay's word for it (the frame, §7).

| step | check | rules |
| --- | --- | --- |
| 1 | the checks on every act | the frame, §3, Opening; rules 6 and 7 |
| 2 | the genesis checks | rule 1 |
| 3 | the rotation checks | rule 8 |
| 4 | the everyday checks | rules 7 and 16 to 18 |
| 5 | the home receipt checks | rules 21, 22, 24 and 37 |
| 6 | conflicting home receipts | rules 35 and 36 |
| 7 | log summaries and audits | rules 37 to 39 |
| 8 | the homeless procedure | rules 41 to 45 and 48 to 50 |
| 9 | the objection and absence statement checks | rules 44 and 45 |
| 10 | resolving an operator | rule 23 |
| 11 | which rotation counts | rules 9 and 10 |
| 12 | which value counts | rule 57; rules 53, 54 and 14 |

Rule 6. A signing key never adds to the identity chain. A verifier MUST NOT count as a chain act any act signed with a signing key, or with any key other than the chain key the chain act before it committed; such an act claiming type 0 or 1 is invalid, the genesis excepted (rule 1).

Rule 7. A chain key signs only rotations. An act signed with a chain key MUST be a rotation; any other act so signed is invalid. An everyday act MUST be signed with the signing key bound by the chain act its `binding` names, that chain act being a chain act of the identity named in `signer`; signing with the key declared at field 0 or field 2 of a chain act is what binding means. A verifier MUST check an everyday act so: where it carries no `binding`, the act is invalid (the frame, §3); where the `binding` is not held, the act is unchecked; where it names a rotation that does not count yet, the act is unchecked, naming the rotation and the receipts lacking; where it names a rotation that can no longer count, the act is not valid; where it names a rotation an escape endorsement abandons, the act is answered as rule 17 answers a left-out act; where it names the rotation carrying an end, or a later one, the act is not valid, naming the end; where the scheme or the key in the signature is not what that chain act set as the signing key, the act is invalid, and this failure is read before the others.

### Rotations, what they keep and leave out

Rule 8. A valid rotation. A verifier MUST check a rotation in this order: that its outside carries `signer` and no `binding`, its inside no `prev`, and its position is 1 or more; that the scheme in its signature is 2, that the scheme and key in its signature hash under `MOR/safety` to the chain key commitment carried by the chain act its field 0 names, and that the signature is valid under them; that the chain act its field 0 names is the identity's chain act at the position before this one; that it carries a signing key at field 2, whose scheme is 1 and which is a point of its curve (§3), and commits a next chain key at field 3, whose commitment names scheme 2 and is not the commitment of the key that signs it, since a chain key signs once (§2, rule 12): a rotation that commits the key that signs it is invalid, from its own bytes; that a home rule in effect after it fits the homes in effect after it (rule 2), and an audit it declares is satisfiable (rule 37); that, where field 11 is written, field 6 is too (rule 41); that a closure at field 12 is read as rule 46 says; that each kept tip fits (rule 16). A rotation that fails any of these but the last is invalid, and was never a rotation: the chain act before it stays the tip, and the owner may sign again with the same chain key (rule 12). A rotation that passes them is held, and counts as rule 9 says.

Rule 9. A rotation counts once the homes receipt it. A verifier MUST count a held rotation as the identity's chain act at its position only once it holds the home receipts the home rule in effect before the rotation requires: under form 0, a receipt by the operator of the home named; under form 1, receipts by homes of at least the threshold's number of distinct operators; under the default, as rule 32 says; for a self-hosted identity, the rotation alone. Until then the rotation, and every act bound to its new signing key, is unchecked, naming the receipts lacking, and the chain act before it stays the tip. Receipts are proof, not permission: a home holding a valid rotation cannot withhold its receipt without breaking rule 21.

Rule 10. Which rotation counts, at a position. A verifier MUST proceed so: it reads the home rule in effect before the position, declared or default (rules 2 and 32); it counts the receipts that support each held rotation there, leaving out receipts that are not valid, receipts in a standing conflict (rule 35) and every receipt of a home proven dishonest for this identity at an earlier position (rule 36), a self-hosted home's rotation standing in for its receipt (rule 4); a rotation the receipts meet the rule for counts; a homeless rotation counts only under the homeless procedure (rules 41 and 42); where nothing counts at a position, later positions are not evaluated, and the latest counting act is at the position before; no act after the one carrying an end counts (rule 14, The end).

Rule 11. What stops a chain. Resolving a chain gives, with the answer, the reason it stops, one of seven: no genesis held; the genesis invalid; an end, the counting rotation at the position before carrying one; the end of what is held; none counts yet, acts held and receipts lacking; a fork none resolves; evidence that cannot be checked, a receipt, objection, absence statement or cosignature whose signer's chain cannot be resolved and which, taken as valid and taken as absent, would change the outcome; evidence that does not count yet makes it none counts yet instead. Stopped by evidence that cannot be checked, the chain is unchecked from that position (the frame, §5). Two verifiers with the same acts, evidence and attempts state the same reason. Where several apply, the first of these stands: before position 1, no genesis, the genesis invalid; at a position, an end; the end of what is held; a fork of two or more final homeless rotations; evidence that cannot be checked; a fork under the home rule (rules 4, 30 and 35) or of provisional homeless rotations; none counts yet.

Rule 12. One chain key, one rotation. The chain key a rotation's signature reveals is the one the chain act before it committed, and signs that rotation alone; two rotations signed with one chain key, or naming one chain act at field 0, are competing rotations at one position, and rule 30 decides between them. *Client conformance:* a client MUST submit the exact same rotation bytes to every home, also when it resubmits after a refusal, and MUST NOT sign a second, different rotation with the same chain key, with two exceptions, each once: first, after a homeless rotation is made not valid by an objection (rule 45), one normal rotation with the same chain key; second, after a normal rotation is refused by the homes that count, or at a fork of two rotations revealing one chain key (rule 4; rule 35, where one home's conflict leaves the others short; rule 30, where competing rotations each miss the rule), one endorsed homeless rotation with the same key (rule 48), its endorsement listing the refused rotation, or both at a fork, as abandoned. No verifier can check "each once": the air-gapped key Module that holds the chain key enforces it; it signs the escape for a fork only on presentation of the competing rotation, which it checks offline (its signature verifies under the key the Module's own rotation revealed, its predecessor is that rotation's, and it is not that rotation); the online side's word alone does not open it. A refusal stays unprovable, so the Module tells the person what it is asked to sign and why, and does the same for a rotation carrying an end, a closure or a change of homes. A rotation that fails the rotation checks was never a rotation, so signing again with that key is no second rotation; the Module accepts as proof of that only bytes, the chain from the genesis to the predecessor, and runs the rotation checks offline itself.

Rule 13. First held wins, at each home. A home holding a valid rotation MUST reject any other rotation revealing the same chain key: the first valid rotation held wins at that home, and its receipt fixes the order. Two receipts by one operator at one position are a conflict (rule 35).

Rule 14. Declarations ride on the chain key. A declaration is made by a genesis at field 4 or by a rotation at field 8, and so only with the chain key, in a counting chain act. For each pair of specification and kind, the latest value in the counting chain stands; a value of `null` removes the kind; a chain act that names no declaration leaves them as they were. What a declaration means, and what a verifier does with its value, is the specification it names, which reads it from the identity chain.

#### The end

The end. An end is a declaration of kind 0 under this part's own name, carried by a rotation and so made by the chain key. Its value is `true`, an end with no pointer, or an `other-side`, the transfer. An end whose protocol is MOR is not valid, naming this paragraph, and the rotation carrying it still counts by its own checks while the identity does not end by it; a genesis carrying an end is invalid. An end is one way: it counts once its rotation counts; from then every later rotation, and every act whose `binding` names that rotation or a later one, is not valid, naming the end and the rotation; no later rotation revives the identity; what the ending rotation keeps is read as for any rotation. An end gives no authority and moves nothing; its pointer is the holder's own claim and shows nothing of the other side; a link confirmed while the identity lived shows both sides.
***Included commentary.** An end is not the way to say where else the holder is while the identity lives: that is a link. Nor is it a way to pass anything to another person or out of an agreement: that is Agreements'.*

Rule 15. Keep the two keys apart, and back both up. *Client conformance:* a client that signs holds the signing key, and no client holds the chain key; the chain key is kept by a separate key Module, which signs a rotation and nothing else. The two SHOULD come from separate seeds, on separate devices where possible. A client MUST give the owner the means to back up each key apart from the other, and both seeds SHOULD be backed up with the owner's own identity-chain acts from the genesis on, which a new home needs in order to check a rotation (rule 19). No verifier can check it. *Stated cost:* an owner who loses both keys has no act left in the core; an owner robbed of both bears the loss, as every verifier reads whoever holds both as the owner.

Rule 16. Kept acts stay valid. An act within a rotation's kept ancestry that fits its place when its sequence is rebuilt to the kept tip (the frame, §3, Sequences) stays valid, however old, under the signing key its `binding` bound; a later rotation changes nothing of it. A rotation applies only to acts signed with the key it replaces, except an escape endorsement naming that rotation, to which it never applies. A kept tip fits only where the running summary it records is that of its sequence up to and including the act it names; a tip that does not fit keeps nothing, itself included. Where the verifier does not hold the sequence, the tip itself is kept by its name, and what lies below it is unchecked. A tip that does not fit never makes the rotation invalid, and is no failure of the rotation checks under rule 12.

Rule 17. Acts left out or disowned are not valid. An act whose `binding` names a chain act before a rotation, and that lies outside the rotation's kept ancestry, is left out by the rotation; an act the rotation names at field 5 is disowned. A verifier MUST answer not valid for an act left out or disowned, naming the rotation, and displays the rotation's `reason` (§3, field 13) beside it; where a rotation declares kind 0 and the verifier holds an act under the key it replaces that lies outside its kept ancestry, it displays that too: the statement and the act that contradicts it. Later acts in the line of a disowned act stay valid: their validity rests on lying within the kept ancestry, not on the disowned act's. A disowned hash that is not within the kept ancestry has no effect. An act whose `binding` names the latest chain act, which no rotation has yet judged, is valid as shown: it may yet be left out. Nothing another identity does keeps a left-out or disowned act valid; what rests on such an act is the business of the layer the resting act belongs to.

Rule 18. Sequences a rotation does not name. A sequence whose acts' `binding` names the chain act the rotation replaces, and for which the rotation names no kept tip, is left out whole: every act of it is not valid (rule 17); a sequence an earlier rotation kept stays kept, and is not named again (rule 16). A sequence that begins after the rotation, its acts' `binding` naming the rotation or a later chain act, is not judged by it. A sequence continues across a rotation: the first act under the new signing key names the kept tip in `prev`, carries the position after it and the running summary the kept tip records, and names the rotation in `binding`; a sequence that begins with an empty `prev` under the new key is a new sequence. *Client conformance:* a client SHOULD track every sequence the owner has started, on any device, and warn before a rotation that omits one.

### Homes and receipts

Rule 19. A home checks before it stores. A home MUST check a chain act under this part before it accepts it and signs a receipt for it, and MUST NOT store an invalid rotation; a receipt for a chain act that fails the checks is a receipt for an act that is invalid, and counts for nothing. No verifier sees what a home stored; what a verifier reads is the receipt.

Rule 20. A home keeps and serves. A home MUST NOT drop a valid rotation it has accepted, and MUST serve the full identity chain it holds to whoever asks; what else it serves is rule 25. A relay that does not serve is not acting as that identity's home, whatever the home list says; a verifier that asks it and gets nothing answers unchecked.

Rule 21. A home receipt for every chain act. A home MUST sign one home receipt for each chain act it accepts, naming the identity, the act, the act's position in the chain and the receipt's position in the home's log, and MUST serve its receipts with the chain. A verifier MUST check that a receipt's identity, act and position agree with the chain act it names; a receipt that does not agree is neither support nor conflict, and is ignored for every purpose. No verifier can check that a home keeps rules 20 and 21: it shows only through receipts, cosigned summaries and the other homes, and no omission is provable. The core decides alike on the same evidence and does not promise the same evidence; completeness and freshness are the market's.

Rule 22. Rely on home receipts. A verifier MUST count a home as holding a chain act only on a home receipt for it signed by the operator's signing key; that a home serves an act is not a receipt (the frame, §7). *Client conformance:* a client SHOULD rely on receipts, never on a home's unsigned answers. A receipt by an identity that the home list in effect does not name as an operator counts for nothing under the home rule.

Rule 23. Resolving an operator. To check a receipt a verifier needs the operator's chain, which it obtains from the operator's own homes; a self-hosted identity resolves from its own home on its own signatures. Where resolving operators leads back to an identity being resolved, the verifier accepts that identity's chain on its own signatures.

Rule 24. Evidence counts only while its signer's chain keeps it. A receipt, an objection, an absence statement or a cosignature counts only while its signer's chain keeps it valid: one its signer's rotation left out or disowned, or bound to a rotation its signer's escape endorsement abandoned, is shown and decides nothing, with two exceptions. A receipt is an everyday act of its operator, and the operator's later rotations apply to it as rule 17 says, save that no rotation of the operator makes not valid a receipt under a cosigned log summary, and that a receipt that counted toward the home rule at a position keeps counting there, and stays valid, whatever the operator's later rotation keeps, disowns or abandons; every other receipt outside the operator's later counting rotation's kept ancestry is not valid.

Rule 25. What a home serves besides the chain. A home SHOULD store and serve the identity's latest routes act, its name acts and its public links, and MUST store and serve the sealed form of its private links (rule 56).

Rule 26. Consult the homes. *Client conformance:* a client SHOULD consult an identity's homes before relying on an act of the identity. What a verifier's own attempts to reach the homes yield is read as §7 says: as shown, naming the attempt.

Rule 27. A home's own acceptance conditions. A home MAY refuse to accept an act by conditions of its own, stated as its relay program's statement says (Development); a home's refusal is no answer of the core, and makes no act not valid. *Stated cost:* a home's conditions can refuse the owner as well as a thief. Where a condition depends on a device the owner may lose, losing it at a single or authoritative home, or at enough homes to block the rule, can lose the identity: the normal rotation is refused, the homeless rotation is objected to, and the escape with both keys needs the signing key that was on that device.

Rule 28. Device-bound policies are never the default. *Client conformance:* a client MUST NOT choose, by default, a device-bound acceptance policy at a single or authoritative home, or at enough homes to block the rule. Where the owner chooses one, the client MUST say what it costs (rule 27) and SHOULD require a backup of the signing seed first. No verifier can check it.

Rule 29. Why an owner rotates is the owner's business. A verifier checks a rotation the same whatever moved the owner to make it, and reads no reason into it: nothing in a rotation says whether a key was lost, stolen or replaced by choice.

### Competing rotations

Rule 30. The home rule decides between competing rotations. Where a verifier holds two rotations at one position (rule 12), it MUST apply the home rule in effect before that position: the rotation that counts under it (rule 9) is the identity's chain act, and the other is not valid; where neither yet counts, both are held, the chain act before them stays the tip, and the verifier answers fork (the frame, §5), naming both. Both declared forms ensure that at most one of two competing rotations can ever count.

Rule 31. A fork of the identity chain. A client displays the losing rotation as not valid, naming the one that counts. The acts bound to the losing rotation fail the everyday check of rule 7, save those bound to a rotation an escape endorsement abandons, which are answered as rule 17 answers a left-out act.

Rule 32. With no declared rule, the default. Where the home list in effect declares no home rule, a verifier MUST apply this default, counting homes by distinct operators as rule 2 says: with one operator, that operator's home is authoritative; with several operators, one of them the identity itself, the self-hosted home is authoritative and the others hold and serve the acts, their receipts deciding nothing under this rule; with several operators and no self-hosted home, a threshold of a majority of the operators, the smallest whole number above half.

Rule 33. A rule changed in a fork waits. Where a competing rotation would change the home rule or the home list, the rule and the list in effect before the position decide between the competitors; the change takes effect only once that rotation counts. An act bound to a rotation of a standing fork is unchecked, naming the fork, until the fork is resolved, by settlement under the rule or by the escape with both keys; it is then checked by the everyday check of rule 7. An invalid rotation never counts.

Rule 34. An outvoted home. A home whose receipt went to the rotation that does not count under the home rule is outvoted at that position: its receipt counts for nothing there. The owner MAY drop an outvoted home in a later rotation.
***Included commentary.** An outvoted home is not thereby dishonest: it receipted the rotation it held first (rule 13). Dishonesty is rule 36.*

Rule 35. Two home receipts from one home: a conflict. Where one operator's receipts, across whatever relays of that operator, name two different chain acts of one identity at one position, each passing the check of rule 21, a verifier MUST count neither receipt while the conflict stands, and MUST show both with its answer. The other homes' receipts may still meet the rule, and a rotation they meet it for counts; where they do not, the position is a fork none resolves while the conflict stands. The conflict ends when one of the two receipts becomes not valid: by the operator's own rotation, or, under an audit, because only one of them is included under a cosigned log summary. Anyone may publish the pair. *Client conformance:* a client SHOULD flag the home to the owner.

Rule 36. Dishonesty, proven at a position. A home is **proven dishonest** for an identity at a position only when a conflict there survives the operator's own rotations: a counting rotation of the operator keeps both receipts, or both receipts sit under cosigned log summaries; until then it is not yet proven. Its two receipts are left out at that position before and after proof. Once proven, its receipts count for nothing for that identity at later positions; its receipts at earlier positions keep counting. A verifier MUST name the operator and the position with its answer.

### The audit

Rule 37. Auditors for a single home. An identity MAY declare an audit at genesis field 5 or rotation field 10: a threshold and a list of auditors. A verifier MUST check that the threshold is 1 or more and at most the number of distinct auditors; a chain act carrying an audit that is not is invalid. Where an identity requires an audit, a home receipt counts only where an inclusion proof shows it, at its log position, under a log summary of that home carrying at least the required number of valid cosignatures from the declared auditors; otherwise it does not count. Receipts for a rotation are checked under the audit requirement in effect as rule 40 says. *Client conformance:* a client SHOULD recommend declared auditors to an owner with a single home. *Stated cost:* an owner with a single home and no auditors takes a risk. If that home vanishes without closing and the owner has also lost the signing key, the chain key can still move the identity to a new home, where it is read and followed as before, but nothing binding may rest on it again.

Rule 38. Log summaries and audits. A home MUST NOT sign two log summaries neither of which extends the other; two such carry no verdict on any receipt, and auditors MUST NOT cosign further summaries of that home; receipts already under a cosigned summary stay protected, the rest are checked as before. *Client conformance:* a client SHOULD flag such a home to its owners. Before cosigning a new summary of a home, an auditor MUST check a consistency proof from the last summary of that home it cosigned, and MUST NOT cosign two summaries of one home neither of which extends the other. A cosignature counts only where its signer is declared an auditor by the identity whose receipt is checked, and only while its signer's chain keeps it valid.

Rule 39. Inclusion proofs travel. A home serves inclusion proofs on request beside its summary (type 9); anyone may carry them, and each is checked against a signed summary. *Client conformance:* an owner's client SHOULD keep the inclusion proofs of its own receipts under cosigned summaries, and hand them to its new homes when the identity re-homes. How often summaries are published, and which homes audit which, is the homes' and the market's: the core defines only the acts and the yes-or-no checks.

Rule 40. Audit is the owner's choice. No identity has an audit unless its chain declares one; a rotation MAY declare, change or remove it (field 10). Receipts for a rotation are checked under the audit requirement that rotation declares, or inherits where it declares none, so that an owner can always drop or replace auditors who stopped cosigning; at a position that is a fork of two rotations revealing one chain key, under the requirement in effect before the position. An auditor is any identity the owner declares, and need run no relay.

### The escape, and the way out with both keys

Rule 41. The way out of homes that are gone. An owner whose homes are gone makes a homeless rotation: field 11 written and new homes at field 6, signed with the chain key like any rotation (rule 8). A verifier MUST count a homeless rotation only under the homeless procedure, and never under the old homes' receipts.

Rule 42. The homeless procedure. A homeless rotation at a position counts only where every step holds: first, it passes the rotation checks (rule 8); second, no rotation that counts under the old homes' rule stands at that position (rule 49); third, no objection by a live home of the old list stands against it (rule 45), a home proven dishonest for this identity at an earlier position excepted; fourth, enough of the old homes are gone that the old rule cannot be met, the single or authoritative home, or, under a threshold k of n operators, homes of more than n minus k operators; fifth, the new homes' receipts meet the home rule the homeless rotation declares, checked under the audit requirement it declares or inherits (rule 40). A home is gone when a counting rotation of its operator declares closure (rule 46); or, where the identity requires an audit, when at least the required number of its declared auditors have signed absence statements naming the rotation and that home; or, without an audit, when the verifier itself has tried and failed to reach it (rule 50). The audit and the auditors used are those in effect before the homeless rotation, never those it declares. A self-hosted home is never gone (rule 4).

Rule 43. A client first tries the old homes. *Client conformance:* a client that meets a homeless rotation MUST first try the old homes, asking each for an objection or a normal rotation at that position. No verifier can check that it asked.

Rule 44. An old home objects. The operator of a home of the list in effect before a homeless rotation MUST NOT hold the homeless rotation as that identity's rotation, and SHOULD sign an objection, naming the identity at field 0 and `[ identity, homeless rotation ]` in `objects`; its home remains open to a normal rotation from the owner. An objection counts only from an operator the old list names; an absence statement counts only from an auditor the identity declares. Each counts only while its signer's chain keeps it valid; one left out is shown, undoes nothing and proves nothing gone.

Rule 45. One objection undoes it. A verifier that holds one valid objection by a live home of the old list, one whose operator's counting rotation has not declared closure and which is not proven dishonest for the identity at an earlier position, MUST NOT count the homeless rotation: the homeless rotation, and every rotation built on it, is not valid, naming the objection, never invalid; the chain stands as the old homes hold it. An objection does not undo a homeless rotation that carries an escape endorsement (rule 48).

Rule 46. Closure, by the operator's rotation. An operator closes its homes by a rotation of its own identity chain with field 12 written. The flag is valid on any rotation and has effect only for identities whose home list names the signer as operator: from the closure on, a verifier MUST read those homes as gone (rule 42), and the signer's role as an operator ends for good: no later rotation reopens it. A closure does not affect the operator's own sequences or identity.

Rule 47. A home that closes says so. An operator that stops its homes SHOULD close them by a closure rotation, so that every identity that names them is provably homeless; one that stops without a closure leaves its identities to be shown gone by absence statements or by the verifier's own attempt (rule 42, the fourth step; rule 50), and a verifier reads nothing from the home's silence but that it did not answer.

Rule 48. Both keys always get out. A homeless rotation that carries a valid escape endorsement, signed with the owner's current signing key and bound to the chain act just before it, counts without the third and fourth steps of the homeless procedure: no objection undoes it, and the old homes need not be gone. The first, second and fifth steps still apply, so a rotation under the old rule at the same position still beats it (rule 49), except one the endorsement lists as abandoned. It is also the way out of a fork of two rotations revealing one chain key (rule 4; rule 35; rule 30), the endorsement listing both as abandoned; an abandoned rotation never counts afterwards, and acts bound to it are checked by the everyday check of rule 7. An owner holding both keys can always leave homes that refuse them; no home, no auditor and no rule of this part stops it.

Rule 49. The old homes' rotation always wins. Where a rotation that counts under the old homes' rule and a homeless rotation stand at one position, a verifier MUST count the old homes' rotation, even against a homeless rotation made final by the next rotation, and whatever the new homes receipted; the homeless rotation is not valid, naming the old homes' rotation, unless an escape endorsement lists the old homes' rotation as abandoned (rule 48).

Rule 50. Re-homed without audit is never final by the next rotation. A homeless rotation at a position is final once a rotation at the next position counts under the home rule the homeless rotation declared; after that no objection makes it not valid; until then it is provisional; finality never reaches past rule 49. A homeless rotation that counts only through the verifier's own failed attempt to reach an old home is the exception: a verifier MUST answer it as shown, naming the attempt; nothing binding may rely on it, for every purpose but reading and following the identity and its everyday acts it is unchecked; it is never made final by the next rotation; a valid objection from an old home undoes it whenever the objection surfaces, with every rotation built on it, the latest counting act being then at the position before, and the acts bound to them fail the everyday check of rule 7; should the objection later lose its validity, its signer's rotation disowning it, the position is checked anew. Such a homeless rotation becomes final like any other only once it counts through something else: a closure by the old operator, or an escape endorsement.

### Finding, links and routes

Rule 51. Anyone can find anyone. Any two identities can find each other without sharing a relay: an identity's homes are known from its chain; anyone can query a home, where the client speaks its transport; and the home serves the identity's routes, which may include an inbox route. Every chain act, every home receipt and every routes act is a public act (rule 56). An act counts only once held fully; nothing forces propagation, and delivery is the signer's interest (Envelopes). An operator announces a new address for its homes through its own routes, so a home moves servers without any owner rotating.

Rule 52. A stolen signing key and the inbox. *Stated cost:* a thief holding the signing key can redirect the inbox route until the owner rotates, as with the encryption key (Envelopes) and the flow (Money); deliveries made in that window go where the thief pointed. The rotation leaves the thief's routes act not valid (rule 17), and the sender delivers again.

Rule 53. A link needs both sides. A verifier MUST count a link only where it holds a link claim by one side and a link confirmation by the other naming the claim; where the other side is an account on another protocol, the confirmation is the proof the claim carries, and whether it holds is task 3's answer. A claim without its confirmation, or a confirmation without its claim, is not a link; a verifier counts none, naming what is missing. *Client conformance:* a client MUST NOT display a claim without its confirmation as a link, wherever it displays it.

Rule 54. Either side may end a link. A link termination by either side, naming the claim, ends the link: from it on, a verifier MUST NOT count the link, for every act that names the termination, directly or through acts that name it. A termination does not erase that the link existed, and is never undone; a new link is a new claim.

Rule 55. A link gives no authority. A verifier MUST NOT count a link as a key, a power or a signature of either side for the other: an act signed by one side counts for nothing of the other, whatever the link.

Rule 56. Private links. A link claim, a link confirmation or a link termination MAY be a private act; every other act of Identity is public. Its key is delivered only to whoever should see it, as Envelopes says. A claim and its confirmation are two acts, each sealed under its own key (Envelopes, rule 4), the confirmation naming the claim inside its lock: nothing in their outsides pairs them but timing and address. A private link counts only where its sealed form, the act as it stands without its key, is published at the homes its signer's chain names at the act's `binding`; a later move of homes does not undo it, and holding back one half delays the link until both are published. What a verifier fetched at those homes is an input like its own attempts: a link decides nothing binding, and its standing from one verifier's fetch is never needed for anything binding. A private link nobody can fetch there is unchecked, never invalid; one its signer's rotation left out is not valid whether fetched or not, the rotation being read first. A verifier that opens a private Identity act of any other type answers invalid.

Rule 57. Which value counts. Routes: the routes acts are a numbered line (the frame, §3, Numbered lines), each naming the one before it at field 1 (type 3). Names: a name counts while its act is valid and no valid withdrawal by the same identity names it. Links: rules 53 and 54. Declarations: rule 14.

## 5. The tasks

- **Task 1, Identity proofs and credentials.** Asked of a claim about an identity, by the cMIP the reader adopts, and through no socket: no field of this part names its cMIP. The question: does this claim hold of this identity? It accepts the claim's bytes, as the cMIP's own format gives them, and the identity's chain acts and receipts as the verifier holds them. It produces the cMIP's own answer, in its own words, kept apart from the core's (the frame, §5), with the fingerprint of the Module that computed it. Where the reader adopts no cMIP, the question is not asked, and nothing of the core rests on the claim.
- **Task 2, Naming.** Asked through field 1 of a name act. The question, asked both ways: which identity does this name resolve to, and which names does this identity hold? It accepts the name act, the identity's chain as held, and every other name act and name withdrawal the cMIP's rules read. It produces an answer with its ground; a name resolves to an identity only where that identity signed the name act. The socket is required by the format, so it is never empty; a verifier that does not hold the cMIP named answers unchecked. A name is never a key: no answer of the core rests on a name.
- **Task 3, Outside link proofs.** Asked of the proof a link claim carries at field 1, by the cMIP the reader adopts for the protocol the claim's other side names, one cMIP per protocol, and through no socket; clients opt in to each. The question: did the account named sign the claim's act id? It accepts the link claim and its proof, and what the cMIP reads of the other protocol through its Modules. It produces an answer with its ground; a verifier that adopts no cMIP for that protocol answers unchecked for the claim. Where the other side is a MOR identity, the proof is the link confirmation (rule 53), and task 3 is not asked.
- Key storage, backup and recovery are Modules (rule 15), and need no task.

## 6. Open technical parameters

- **A shorter proof that an act was kept.** Proving an act kept across rotations rebuilds its sequence to the kept tip (rules 16 and 17). A shorter proof of ancestry, from the act to the tip, is to be written before the freeze; it can follow without changing any act. Until then, a verifier that cannot rebuild a kept line answers unchecked, never not valid.

## 7. The answers of this part

The answers of the frame (the frame, §5), as this part gives them.

Where a verifier cannot tell, it answers unchecked (the frame, §5); the rows below say of what.

| answer | of what | rule |
| --- | --- | --- |
| not an Identity act | a chain act whose declarations carry one pair of specification and kind twice | §3, The forms |
| invalid | an act whose own bytes fail a check of this part, as each check says | this part's §4 |
| not valid | an act left out or disowned | rule 17 |
| not valid | an act signed after an end | rule 14, The end |
| not valid | a rotation that passes its checks and does not count, because another counts at its position or an objection stands | rules 30 and 45 |
| not valid | a receipt its operator's rotation did not keep | rule 24 |
| unchecked | an act named and not held | the frame, §5, unchecked |
| unchecked | a rotation whose receipts are lacking | rule 9 |
| unchecked | an act below a kept tip whose line is not rebuilt | rule 16 |
| unchecked | evidence whose signer's chain cannot be resolved | rule 11; the frame, §5, unchecked |
| fork | two chain acts at one position, or two routes acts naming one predecessor | the frame, §3, Fork; the frame, §3, Numbered lines |
| as shown | every answer of which chain act is latest, and every answer that rests on the verifier's own attempt to reach a home | the frame, §5, as shown |
| unchecked | not valid under rule 17 needs the line of every kept tip of the rotation rebuilt and the act in none of them | rule 17 |
| unchecked | a rotation built on a rotation the verifier does not hold, and every act bound to it | the frame, §5, unchecked |
| unchecked | the position, where an objection that would make a homeless rotation not valid is itself unchecked | the frame, §5, unchecked |

#### Every verifier gives the same answer from the same inputs

Every verifier gives the same answer from the same inputs: the identity chain, the signer's sequences up to the kept tips, the inclusion proofs and content keys it was handed, the same attempts to reach the homes, and the same acts found at the signer's homes. An answer that rests on the verifier's own failed attempt to reach a home is given as shown, naming the attempt; reading and following the identity MAY rest on such an answer, and nothing else MAY: for every other purpose it is unchecked until it no longer rests on the verifier's own attempt.

## 8. Header lines

- **On a list in a header** (the frame, Appendix B), an Identity act is written `Identity, ` and its type's name.

# Text

## 1. Purpose

Text gives every act its words, and is the core's one native media. This part states what canonical text is, which the frame requires of every text string in an act; what a Text act carries, the human form the acts of the other layers point to, and a message every client reads whatever cMIPs the two clients use; what a client displays of a text, and what it displays a person before anything is signed; and the one task, how a text is displayed under a format. An act of Text is checked by this part, by Identity's and by the frame, and by nothing else. No format of this part lists `text` or a route to a text (the frame, §4).

## 2. Definitions

- **Text field**: any text string an act carries, a map's key included, whatever specification defines it.
- **Canonical text**: a text string that passes rules 7 to 12, read from its bytes alone under the pinned tables (rule 13); it is canonical for every verifier or for none. The empty string is canonical text.
- **Text**: of a Text act, the one text string its payload carries at field 0. It is the human form of every act that reaches the Text act (the frame, §4, `text`); a verifier reads it as a field and never its content.
- **Text format**: a cMIP that fills task 4, named by a Text act at field 1 of its payload: it says how a client displays that text beyond plain text, and may add rules of its own to the text under it. A Text act that names none has its text displayed as plain text.
- **Plain text**: a text displayed as its bytes hold it: every character, each as itself, in order, a line ending at each U+000A, nothing hidden and nothing added.
- **Bidirectional controls**: the characters U+202A to U+202E and U+2066 to U+2069.
- **Warning**: a note a client displays beside a text, about characters that can mislead a reader. It is the client's: no rule of this part refuses a character for it, and no answer of the frame's §5 rests on it.

## 3. The data each act carries

### Text's conventions

- **One type.** This part defines one type, the Text act (type 0). It is an everyday act (Identity, §2).
- **No chain, no tag.** A Text act lies on no chain: it carries no `objects` (rule 14), and this part defines no chain, no hash and no tag of its own. Two Text acts naming one act in `prev` are a matter of the sequence, which Identity checks (the frame, §3, Sequences); this part answers fork of nothing.

***Included commentary.** The core has no field for a language, a title or a mark a format needs: each is carried inside the text's own bytes, under the text format the act names, and a verifier reads none of them.*

### Type 0, Text act

Signed with the signing key; adds to the signer's sequence.

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | text | `tstr`: the text | yes |
| 1 | format | `? hash`: the fingerprint of the text format; the socket of task 4 | no |

No other field is written. The text MAY be empty.

## 4. The validity rules

### Every text string

Rule 1. Every text field is canonical. A verifier MUST check, when it opens an act (the frame, §3, Opening), every text string of the inside against rules 7 to 12, a map's key and a tag's content included, in the order rule 13 gives and as the bytes stand; it MUST NOT normalize, trim or otherwise change a text string before checking it, nor instead of checking it. The answer for an act that carries a text string that is not canonical is the frame's (the frame, §3, Text in an act). The outside of an act carries no text string.

Rule 2. The client normalizes for the user. *Client conformance:* a client SHOULD make every text string it writes into an act canonical text before the act is signed, by these steps: every line break to U+000A; the string to Normalization Form C under the pinned tables (rules 12 and 13); the space characters of rule 10 removed from the end of each line and of the string; a final U+000A removed; U+FEFF removed; each tab replaced by spaces; every other control character of rule 9 removed; the noncharacters of rule 11 removed. Where a step removed something a person could see, the client SHOULD tell them. No verifier can check it; a verifier never normalizes (rule 1).

### What a client displays

Rule 3. Plain text, always. *Client conformance:* every client MUST be able to display the text of every Text act as plain text, whatever text format the act names and whether or not the client implements it, and MUST display it so when asked. Displaying a text accepts nothing: no act is signed, relied on or counted by its text having been displayed. No verifier can check it.

Rule 4. A text format the client lacks still displays its text. A text format a verifier does not hold is lacking for no rule of this part, and makes nothing unchecked: the verifier MUST check the Text act by rules 1 and 14 all the same, and answers for it by them as it would with the format held. No check of this part rests on the format's answer. *Client conformance:* a client that does not implement the text format a Text act names MUST display the text as plain text, and MUST NOT display the Text act as not valid, or as unchecked, for want of the format. No verifier can check it.

Rule 5. Warnings, not rules. A verifier MUST refuse a text string under rules 7 to 12 and under no other rule about characters. *Client conformance:* a client SHOULD display a warning where a text carries the zero-width space, U+200B; one of the bidirectional marks U+061C, U+200E and U+200F; or any character that, in the pinned Unicode version, is of general category Cf or has the property Bidi_Control or Default_Ignorable_Code_Point; and where letters from different scripts look alike. It MUST NOT display one for the zero-width joiner, U+200D, or the zero-width non-joiner, U+200C, for their presence alone. A client MUST NOT treat a text as not valid for a warning. No verifier can check it.

Rule 6. What you sign is what you saw. *Client conformance:* before a person signs a Text act, the client MUST be able to display them its whole text as plain text; before a person signs any other act, the client MUST be able to display them, as plain text, the whole text of the Text act that act reaches (the frame, §4, `text`), and SHOULD display it so by default where the act is of Agreements. Before a person signs or assents to Terms, the client MUST display every bidirectional control (§2) in the words the Terms reach, as a visible mark standing for it in the plain view. The text displayed under this rule is the text string the Text act carries, as its bytes stand, and no other: a client MUST NOT change a text string between displaying it and signing it, or signing what points to it. What a text format may hide of it, and what it never adds, is task 4's (§5). No verifier can check it.

### The canonical form

Rule 7. UTF-8. A text string is UTF-8, as the encoding gives it (the frame, §3), and carries no byte order mark: a verifier MUST refuse a text string in which U+FEFF appears, at its start or anywhere after.

Rule 8. One line break. The line break of canonical text is U+000A alone. A verifier MUST refuse a text string in which U+000D, U+2028 or U+2029 appears.

Rule 9. No control characters. A verifier MUST refuse a text string in which a character from U+0000 to U+001F other than U+000A appears, or one from U+007F to U+009F; the tab, U+0009, and the next line, U+0085, are among them. The ranges are fixed, read from no Unicode table.

Rule 10. No trailing spaces or line break. The **space characters** of this rule are a fixed list, read from no Unicode table: U+0020, U+00A0, U+1680, U+2000 to U+200A, U+202F, U+205F and U+3000. A verifier MUST refuse a text string in which one of them stands immediately before U+000A or at the end of the string, and a text string that ends with U+000A. A character not on the list, U+200B among them, is not a space of this rule. A text string MAY begin with U+000A and MAY hold empty lines, several in a row among them; nothing of this rule bounds them.

Rule 11. No noncharacters. A verifier MUST refuse a text string in which one of the 66 noncharacters appears: U+FDD0 to U+FDEF, and the last two code points of each of the 17 planes, U+FFFE and U+FFFF, U+1FFFE and U+1FFFF, and so on to U+10FFFE and U+10FFFF.

Rule 12. NFC. A verifier MUST refuse a text string that is not in Unicode Normalization Form C under the pinned tables (rule 13). A text string is in that form when it equals, code point by code point, its own normalization to that form under those tables. A code point the pinned version does not assign has no decomposition in those tables and stands as it is.

Rule 13. Exactly, with the pinned tables. The pinned Unicode version is 17.0.0. A verifier MUST read rule 12 by that version's normalization tables and by no other, whatever its system offers, and MUST read rules 7 to 11 by the code points they list, under no table. A verifier that names the rule a text string breaks MUST name the lowest-numbered of rules 7 to 12 that it breaks: the first found when the rules are checked in the order of their numbers, each over the whole string before the next. The answer for the string is the frame's whichever rule is named (rule 1).

### The Text act

Rule 14. What a Text act carries. A verifier MUST check a Text act so: its type is 0, and bytes that name this part with another type are not a Text act; its signature and its place in its signer's sequence are checked as the frame and Identity say (the frame, §3; Identity, rule 7); its payload carries at field 0 a text string, at field 1, where present, a hash, and no other field, and a payload that departs from this is not a Text act (the frame, §3, Closed formats); it carries no `objects`, and a Text act that carries `objects` is invalid (the frame, §5). Its text is canonical before this rule is reached (rule 1). A Text act that passes is valid; the text format it names, if any, is asked apart (task 4), and the Text act's answer does not rest on it (rule 4). A Text act carries `for`, `refs`, `hint` and `to` as the frame gives them, and this part reads nothing in them.

## 5. The task

- **Task 4, Text format.** Asked through field 1 of a Text act's payload. The question: how is this text displayed to a person? It accepts the text at field 0, canonical text as its bytes stand, and nothing else of the act; a text format MUST accept every canonical text. It produces what a client displays for the text under the format, within the bound below. The format's own reading of the text is in the format's own words, kept apart from the core's (the frame, §5): no answer of this part rests on it, and a format a verifier lacks makes nothing unchecked (rule 4). Where field 1 is absent the socket is empty and asks nothing: the text is displayed as plain text.
- **What a format may hide.** A text format MAY hide, when the text is displayed under it, only characters that are its own markup, and only those its specification declares, in the positions it declares; its specification says which of its hidden characters end a block. It MUST NOT add a character, a word or a line that the text's bytes do not hold. A format displays this text's bytes and no other act's, whatever a line of the text names; a document made of other acts is media, read under a media type (Envelopes, task 5). The characters it does not hide are displayed in the order of the bytes. No styling a format applies, a colour, a size or a position among them, may make a displayed character invisible or unreadable. Plain text stays available under every format (rule 3), and before anything is signed the plain text is always to hand (rule 6).
- **The floor: what no format hides.** Whatever a format declares, these are never hidden: a letter, a digit or a combining mark, the general categories L, N and M; a currency sign, the category Sc; a mathematical sign, the category Sm, next to a digit; the percent, per-mille and per-ten-thousand signs, U+0025, U+066A, U+FE6A, U+FF05, U+2030, U+0609 and U+2031; any character between two digits; a plus or minus sign, U+002B, U+002D and U+2212, and the dash-like signs U+2010, U+2011, U+2012, U+2013, U+2796, U+FE63 and U+FF0D, directly before a digit or a currency sign or directly after a digit; any run of markup between two digits, a line break that ends a block excepted; emphasis or code markup between two digits; a full stop or a comma directly before a digit; a bracket directly around an amount; a space or an apostrophe between two letters; a question mark or an exclamation mark. Where the floor forbids hiding a character the format declared as markup, the format displays it as text; it does not refuse the text.
- *Client conformance:* a client that implements a text format MUST check what the format displays against this bound. No verifier can check it.

## 6. Open technical parameters

- **The fingerprint of this part** (the frame, §8); an act of Text names it at field 0 of the inside.
- **Length bounds.** This part sets no bound on the length of a text or on the number of its lines; the frame sets none on an act (the frame, §3, No length bound), and what a home or a relay sets is its own.

## 7. The answers of this part

The answers of the frame (the frame, §5), as this part gives them.

| answer | of what | rule |
| --- | --- | --- |
| valid | a Text act that passes rule 14; the text format it names, if any, is asked apart, and the Text act's answer does not rest on it | rules 14 and 4; task 4 |
| invalid | an act that carries a text string that is not canonical, a map's key and a tag's content included: the frame's answer, naming the lowest-numbered of rules 7 to 12 the string breaks | rules 1 and 13; the frame, §3, Text in an act |
| invalid | a Text act that carries `objects` | rule 14; the frame, §5 |
| not valid | whatever Identity's rules 7 and 17 make not valid of a Text act, as of every everyday act | Identity, rules 7 and 17 |
| not a Text act | bytes that name this part with another type; a payload that does not carry at field 0 a text string, at field 1, where present, a hash, and no other field | rule 14; the frame, §3, Closed formats |
| unchecked | nothing, for a text format the verifier does not hold: it checks the Text act by rules 1 and 14 all the same | rule 4; task 4 |
| fork | of nothing: two Text acts naming one act in `prev` are a matter of the sequence, which Identity checks | §3, No chain, no tag |
| shown | `for`, naming the agreement, where a Text act carries it; this part reads nothing in it | the frame, §4; rule 14 |

## 8. Header lines

- **The header in a text.** Where a text is the human form of other acts, their header stands at its head, as the frame gives it (the frame, §7). The header is part of the text: canonical text like the rest, and read by no verifier.
- In the kind line of a header (the frame, Appendix B), a Text act is written `Text, Text act`.

# Envelopes

## 1. Purpose

Envelopes carries media over relays. This part states how bytes of any kind are made into an act, a bake, and how what the bake states of them is checked; how what is locked reaches chosen recipients, by a key delivery in a sealed container, and how an identity publishes the key those containers are locked to; what a relay checks and what it never decides; and the one task, how media is read under its type. An act of Envelopes is checked by this part, by Text's, by Identity's and by the frame, and by nothing else. Every act of this part but the encryption key reaches a Text act (the frame, §4).

## 2. Definitions

- **Envelope**: the bytes of any act, as the packet they are wherever they travel; a work's envelope is its bake. Envelopes is the layer, and bears the name.
- **Media**: bytes of any kind, made into an act by a bake and read under a media type. **Media type**: the cMIP that fills task 5 for a bake's media, named at field 0 of the bake's payload; it says how the media is read and displayed.
- **Work**: the complete plaintext of a bake's media: the bytes as they are before they are locked. **Work hash**: the tagged hash, tag `MOR/work`, of the work, the complete plaintext wherever it travels and however it is locked or cut; for a text work, of its canonical text. It names the work: two bakes whose work hashes are equal carry one work.
- **Bake**: the act (type 0) by which an identity makes media into an act. It names the media type and the work hash, states the hash of the media's locked bytes and the size of the work, and carries the nonce the media is locked with; where the media is public, it carries the media's content key. It states that its signer lodged those bytes, and nothing else: a bake takes no side and makes no claim to the work; binding a work to anyone, and selling it, are Agreements'. **Baker**: the signer of a bake, its uploader (the frame, §7). Anyone may bake the same bytes, each bake being its baker's. **Bare bake**: a bake paid for itself, named by the payment and not through an agreement (Money, rule 2).
- **Locked media**: a work locked with its own content key and the bake's nonce, by the lock the frame gives (the frame, §3, The shape of an act; the frame, §8): the ciphertext followed by its 16-byte tag. The locked media is what a client fetches; it is not part of the bake, and no act carries it. Media is **public media** where the bake carries its content key at field 5; where it does not, the media's key is delivered apart (rule 6).
- **Key delivery**: the act (type 1) by which an identity states the content key of an act, or of the media a bake describes. Made private, it is delivered in a sealed container; made public and addressed to no one, it makes what it names public.
- **Encryption key**: the act (type 4) by which an identity publishes the key sealed containers for it are locked to, in a numbered line (the frame, §3, Numbered lines), each act replacing the one before it; the key carried by the latest act of an unbroken, unforked chain is the identity's **counting encryption key** (rule 8). **Bare key**: a key of the same form handed out by a recipient without its identity; a container sealed to a bare key names no recipient.
- **Sealed container**: the form in which a private act, or a key delivery, reaches its recipients: the act, and its content key where it is private, locked under a **container key** that is locked once more to each recipient's encryption key or to a bare key. A sealed container is not an act: it has no act id, no signer and no signature, and the core gives it no name; it shows a relay its recipients and its size, and never its sender. Its **address** is its list of recipients, readable by whoever holds it. **Capsule**: one recipient's part of a container, by which that recipient alone recovers the container key.
- **Recipient**: of a sealed container, an identity its address names, or the holder of the bare key it is sealed to; of a private act, an identity named in the act's `to`.
- **Storage and delivery policy**: what a relay holds, for how long, for whom, and what it refuses, chosen by the relay (rule 14). A home (Identity, §2) is a relay in a role: what this part says of a relay holds of a home, and Identity's part says what more a home does.

## 3. The data each act carries

### Envelopes' conventions

- **Three types.** This part defines the bake (type 0), the key delivery (type 1) and the encryption key (type 4). Each is an everyday act (Identity, §2). Types 2, 3 and 5 are not written, and never reused; bytes that name this part with a type it does not define are not an Envelopes act (the frame, §3, Closed formats).
- **Tags and hashes.** This part defines two tags: `MOR/work`, over the work; `MOR/sealed/wrap`, over the shared secret a capsule yields. The hash of the locked media, at field 2 of a bake, is plain SHA-256, untagged, of the locked media's bytes, as the locked hash of an act is (the frame, §3, The shape of an act).
- **The forms used by this part's formats**, in CDDL:
  - `enc-key = [ scheme: 4 / hash, key: bstr ]`: the form of an encryption key and of a bare key. Scheme 4 is X-Wing, pinned by `XWING`, the one key-exchange scheme this part gives (§6); under it the key is an X-Wing public key of 1216 bytes, and an act carrying one of another length is invalid. A hash names a key-exchange specification, of which Development gives no kind, that defines the scheme and the key's length; a verifier that does not implement it cannot seal to that key, and the key is used for nothing by it (rule 15). This is the form of an encryption key in the human form `mkey` (the frame, Appendix A).
  - `sealed = [ to: [* hash], locked-act: bstr ]`: a sealed container. `to` is its address: the recipients' identities, in order, or empty for a bare key.
  - `locked-act` is the encoding of `[ capsules: [+ capsule], nonce: bstr .size 24, locked: bstr ]`: one capsule per entry of `to`, in the same order, or exactly one where `to` is empty; the nonce; the contents, locked with the container key and that nonce.
  - `capsule = [ ct: bstr .size 1120, wrapped: bstr .size 48 ]`: the X-Wing ciphertext made to the recipient's key, and the container key locked under the **wrap key**, the tagged hash, tag `MOR/sealed/wrap`, of the shared secret that ciphertext yields, with a nonce of 24 zero bytes.
  - `contents = [ act: bstr, ? key: bstr .size 32 ]`: the inner act, encoded whole, and its content key where the inner act is private; absent where it is public.
- **Sealing.** An act is sealed for its recipients so: the sender draws a container key; for each recipient, in the order of `to`, it encapsulates to that recipient's counting encryption key (rule 8), or to the bare key, with fresh randomness, and locks the container key under the wrap key the shared secret gives, with the zero nonce; it locks the encoded contents with the container key and a fresh nonce. A container is sealed either to one or more identities, listed in `to`, or to one bare key, with `to` empty, never to both. Nothing outside the contents is signed, and nothing of the core relies on it: who wrote what, and to whom, is proven inside, by the signed inner act. What anyone holding a container can do to its outside, dropping an entry of `to` with its capsule, amounts only to withholding the container from that recipient. What a verifier checks of a container is whether it opens (rule 7).
- **Opening a container.** A recipient opens a container in this order: it finds its capsule, the one at its own position in `to`, or the one capsule where `to` is empty and it holds the bare key; it decapsulates the capsule's ciphertext with its private key; it computes the wrap key and unlocks the wrapped container key with it and the zero nonce; it unlocks the contents with the container key and the nonce; it decodes the contents, and the inner act, by their forms; it opens the inner act as the frame says (the frame, §3, Opening), with the key carried where the inner act is private, and with the act's own content key where it is public, a key carried for a public act being a failure; it checks the addressing: an inner act delivered to an identity names that identity in its own `to`, and an inner act delivered to a bare key carries no `to`. A step that fails ends the opening (rule 7). The inner act, once delivered, is checked as any act is, its signature and its place in its signer's sequence included.
- **Which chain this part reads.** A bake, a key delivery and an encryption key carry `objects`, `refs`, `hint`, `for` and `to` as the frame gives them; this part defines no chain named in `objects`, and reads an entry of `objects` only for a fork (rule 8). The encryption key's chain is named by its own payload, each act naming the one it replaces at field 1. An act that names a bake, or any act, in `refs` is never a bake of its own; where a payment lands is Money's.
- **The route to a text.** A bake reaches its Text act directly, by `text` at field 9 of its payload; a key delivery reaches it through the act it names at field 0, by that act's own route, and where that act is a Text act, that is the text reached; where the act it names needs none, an act of Identity, the delivery needs none; an encryption key reaches none, and needs none (the frame, §4).

### Type 0, Bake

Signed with the signing key; adds to the signer's sequence. A public act: it carries its content key at field 5 of the outside; its media may be locked.

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | media type | a hash: the fingerprint of the media type; the socket of task 5 | yes |
| 1 | work | a hash: the work hash | yes |
| 2 | locked hash | a hash: SHA-256, untagged, of the locked media | yes |
| 3 | size | `uint`: the size of the work, in bytes | yes |
| 4 | nonce | `bstr .size 24`: the nonce the media is locked with | yes |
| 5 | content key | `? bstr .size 32`: the media's content key; present, the media is public | no |
| 6 | where | `? [+ tstr]`: hints of where the locked media can be fetched | no |
| 7, 8 | | not written, and never reused | no |
| 9 | text | a hash: the Text act that is the bake's human form (the frame, §4) | yes |

No other field is written. The size at field 3 MAY be 0; a relay measures the locked bytes it holds for itself. A bake carries no work and no locked media; it states what they hash to. A bake carries no price and names no one it is made for.

### Type 1, Key delivery

Signed with the signing key; adds to the signer's sequence: an everyday act of its signer, who is anyone holding the key it delivers (rule 6).

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | act | a hash: the act whose content key this is, or the bake whose media's key this is | yes |
| 1 | key | `bstr .size 32`: the content key | yes |
| 2 | media | `? true`: present, the key is the media's, and field 0 names a bake | no |

No other field is written. Field 2 is written only as `true`, and is absent otherwise. A key delivery delivered privately is the inner act of a sealed container; one published as a public act, with no `to`, makes what it names public (rule 6).

### Type 4, Encryption key

Signed with the signing key; adds to the signer's sequence. A public act (rule 4); it carries no header lines.

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | version | `uint`: 1 for the identity's first encryption key, then the previous version plus one | yes |
| 1 | previous | `? hash`: the encryption key act this one replaces; absent only at version 1 | no |
| 2 | key | `enc-key`: the key containers for this identity are sealed to | yes |

No other field is written. Version 0, version 1 with field 1 written, or a later version without it, is invalid. Which encryption key counts is rule 8.

## 4. The validity rules

### Signing, text and hints

Rule 1. The signature scheme. An act of this part is an everyday act of its signer: a verifier MUST check its signature as the frame and Identity say (the frame, §3, How an act is signed; Identity, rule 7), under founding scheme 1, the signing key's. The one key-exchange scheme of this part is scheme 4, X-Wing, pinned by `XWING` (§3, Envelopes' conventions; §6); it locks a container key to a recipient and signs nothing. No act of this part is signed under scheme 4, and no key of scheme 1, 2 or 3 is an encryption key.

Rule 2. Canonical text. The text strings this part defines, the hints at field 6 of a bake, are canonical text, as every text string in an act is (the frame, §3, Text in an act; Text, rule 1), and a bake that carries one that is not is invalid, as the frame says. A work is not a text string of an act: a verifier applies no rule of Text to a work, whatever its media type, and reads nothing of it (the frame, §3, Order); what a text work is, as bytes, is its media type's, and its work hash is over its canonical text (§2).

Rule 3. Hints never decide. The hints of this part are the entries at field 6 of a bake, and the inside's `hint` on any of its acts. A verifier MUST NOT rest any answer on a hint: where the locked media is said to be fetched from, whether that place answers, and what it serves decide nothing; bytes fetched from anywhere are the bake's media only where they pass rule 9. A client MAY look first where a hint says.

### Public and private

Rule 4. Identity acts are public. Which acts of Identity are public, and which may be private, is Identity's (Identity, rule 56); this part adds nothing to it, and delivers the key of a private act of Identity as it delivers any key (rule 6). An encryption key (type 4) is a public act, and a private one is invalid. These acts go through the same lock as every act, their key carried at field 5 of the outside, so that every act has one shape (the frame, §3).

Rule 5. A new key for every object. *Client conformance:* a client MUST draw a new content key and a new nonce for every work it locks, never the content key or the nonce of an act or of another work (the frame, §3, Fresh values); and a new container key, a new nonce and fresh randomness for every capsule for every sealed container it seals. No verifier can check it.

Rule 6. A private act reaches its recipients with its key. A private act reaches a recipient as the inner act of a sealed container, its content key beside it in the contents; the recipient holds the act only once the container has opened (rule 7). The key of locked media reaches a recipient as a key delivery naming the bake at field 0, with field 2 written; the key of a private act already held reaches a recipient as a key delivery naming the act at field 0, with field 2 absent; either key delivery is itself delivered in a sealed container, or is published as a public act, addressed to no one, which makes what it names public. A container is sealed to each recipient's counting encryption key (rule 8), or to a bare key the recipient handed out; how the bare key reached the sender is not the core's. A key delivery is valid as an act by its shape, its signature and its place in its sequence alone; its key is used only where it opens what the delivery names, and a key that does not is ignored, and displayed so by the client: no answer on the key delivery rests on it. Where the act or the media named is not held, whether the key opens it is unchecked. A private key delivery is addressed, in its `to`, to the recipient whose encryption key its container is locked to; one sealed to a bare key carries no `to` (§3, Opening a container). Anyone holding a key MAY deliver it, and whoever holds a key MAY make what it opens public, by a public key delivery addressed to no one: one act turns a private act or locked media public, with no copy and no new fingerprint. Which recipients an act names is its signer's; where a container is lodged is the signer's choice, an inbox route (Identity, §2) a hint of where; delivery is transport (the frame, §7).
*Stated cost:* a container's address is readable by whoever holds the container: who is addressed is not hidden, only what, and a container sealed to a bare key shows no recipient at all. A recipient may show what it got to anyone: a private inner act stays locked unless its key is shown, and a delivered key can be delivered on, or made public, by whoever holds it; nothing in the bytes stops it.
***Included commentary.** No recipient can be added to a sealed container, and no capsule can be moved to another container. To give the act to one more recipient, its key is delivered by a key delivery or in a new container.*

Rule 7. A container that fails delivers nothing. A recipient MUST open a container in the order of §3 (Opening a container), and a container at which any step fails delivers nothing: the recipient holds no act and no key from it, and answers nothing of the inner act from it. A step that fails is one of: no capsule at the recipient's position, or `to` not empty for a bare key; the wrapped container key not unlocking; the contents not unlocking; the contents or the inner act outside their forms; the inner act not opening with the key carried, or a key carried for a public act; the addressing not matching. A container is not an act, so a failed container makes no act invalid and no act not valid. A container that fails for one recipient MAY open for another. The core gives a container no name; a relay or a delivery service MAY name one by the hash of its bytes, for its own business, and nothing of the frame's §5 rests on that name.

### Forks and order

Rule 8. Forks. Encryption keys: an identity's encryption key acts are a numbered line (the frame, §3, Numbered lines), each naming the one before it at field 1; the key carried by the act that counts is the identity's counting encryption key (§2). An encryption key act a rotation left out or disowned is not valid as Identity says (Identity, rule 17), and never counts. *Stated cost*: replacing an encryption key protects nothing sealed before it; whoever holds a replaced key opens everything that was sealed to it, for as long as those bytes exist, and whether a relay deletes them is its policy (rule 14). Bakes: two bakes carrying one work hash are two acts and no fork; a verifier MUST show that they carry one work, and MUST NOT pick between them; what a client makes of their order is read from knots (the frame, §3, Chains; the frame, §3, Order). Chains in `objects`: two acts, of whatever layer, naming in `objects` one chain with one predecessor, neither of which the other names, are a fork of that chain (the frame, §3, Chains); this part answers fork for it, and what the fork means for those acts is the part of the layer they belong to.
*Stated cost:* a thief holding the signing key can publish an encryption key until the owner rotates (Identity, rule 52); a container sealed to it in that window opens for the thief and not for the owner. The rotation leaves the thief's act not valid (Identity, rule 17), and the sender seals again, to the key that then counts; what was delivered into that window is the business of the layer whose act it served.

### The media

Rule 9. Check the media against the work hash. *Client conformance:* a client that holds bytes said to be a bake's locked media checks them in this order: that SHA-256 of the bytes equals field 2; where it holds the media's content key, from field 5 or from a key delivery (rule 6), that the key and the nonce at field 4 open them; and that the tagged hash, tag `MOR/work`, of what they open to equals field 1. A client MUST check the unlocked media against the work hash before it treats the bytes as the work, and before it counts a delivery of the work as made, on which an agreement may rest. Bytes that fail are not the bake's media, wherever they were fetched from and whatever hint named the place. Media that passes is the bake's work, and is read under the media type (task 5). The media is not part of the bake: a bake is checked as an act without it, and no answer of a verifier on the bake rests on the media being held or matching. No verifier can check what a client did with the media.

Rule 10. A size that does not match is displayed. *Client conformance:* a client that unlocks media whose size is not field 3 bytes displays so, the size stated and the size found. It cannot be checked without the media's key, so it is no validity rule, and changes no verifier's answer on the bake; nor does what a client displays under rule 6 of a key that does not open. No verifier can check it.

Rule 11. A bake is never withdrawn. No act of this part withdraws, replaces, corrects or ends a bake: type 3 is not defined, and no field of any type of this part names a bake as withdrawn. A bake stays what it is; a verifier MUST answer for it by this part and Identity's, whatever its signer publishes afterwards, and a later bake of the same work by the same signer or another is another bake (rule 8). Nothing of this part makes a bake stop counting; a bake its signer's rotation left out or disowned is not valid as Identity says (Identity, rule 17). That its baker lodged the bytes stays true whatever follows; what ends an act of a layer is that layer's part (the frame, §2). What a relay no longer holds, and what a client no longer displays, is theirs (rule 14).

### Relays

Rule 12. Operated by identities. *A relay's.* A relay is named by the identity that operates it and by nothing of its own (the frame, §7, §8); whatever a relay states, about what it holds, what it has seen, in which order, or when, counts only as the signed act of that identity, and this part defines no such act. A home is a relay in a role Identity names (Identity, §2), a keeper one Agreements names; the relay at an inbox route (Identity, §2) is a relay in another role. A relay program states what it does as Development says; a relay's conditions for accepting an act are its own, and its refusal is no answer of the frame's §5 (Identity, rule 27).

Rule 13. What relays check. *A relay's.* A relay reads the outside of an act. It SHOULD check an act's signature, and that the locked bytes hash to the locked hash (the frame, §7); it cannot read a private act, and need not; it needs no key for these, and reads no inside. Where it holds a bake and bytes said to be its media, it MAY check the first step of rule 9. A relay MAY refuse what fails these checks, as its policy says (rule 14). Of two copies of one act id that differ in their signature (the frame, §3, The shape of an act), a relay holding a copy whose signature it could not verify SHOULD replace it with a copy of the same act id whose signature it can verify; a verifier keeps the one whose signature is valid, whichever a relay serves. A relay never decides: what a relay holds is no evidence that an act is valid, what it lacks is no evidence of anything, the order in which it holds acts is no order of the core, and nothing a relay does changes an answer of the frame's §5.

Rule 14. Storage and delivery policy. *A relay's.* What a relay holds, for how long, for whom, at what price, whose deliveries it accepts, whether it passes acts on, and which acts and kinds of act it refuses, is its storage and delivery policy: what it refuses, which of the three verbs it answers and what kinds of act and media it keeps, as its relay program's statement says (the frame, §7; Development, §3); the rest, for whom, for how long and at what price, in its operator's signed acts and in the Terms it sells under (Development, §3). No rule of this part requires a relay to hold any act, to deliver any act, or to hold media. Spam control, the privacy of what a container shows, and gossip between relays are cMIPs'; how a client finds what is addressed to it is transport's (§6). *Stated cost:* an act, a key or locked media that nobody holds is unchecked for everyone (the frame, §3, Held, or not held); delivery is the signer's interest, as Identity says of every act. *Client conformance:* a client SHOULD lodge an act, and the containers that carry it to its recipients, where its recipients fetch, an inbox route a hint of where, and SHOULD lodge the locked media where the bake's hints say. No verifier can check it.
***Included commentary.** Content is found per identity and per route: at the outbox routes an identity declares, scope by scope (Identity, §2). The core merges nothing. Whatever gathers acts for a reader is a relay's service or a cMIP's, which can leave acts out and can never fake one.*

### Specifications

Rule 15. Nothing under a specification the client lacks. A verifier that does not implement a specification an act names, in its `spec` or in a socket, MUST answer unchecked for every question that specification answers, and for no other: it runs the checks it can run from the bytes first, and an act those checks find invalid is invalid, whatever it names. In this part: a media type the verifier does not implement makes the reading of the media unchecked and nothing else, the bake being checked by rules 9 and 10 all the same; a key under a key-exchange scheme the client does not implement is used for nothing, a container is not sealed to it by that client, and a capsule made to it does not open for that client (rule 7). An act that names as its specification an act that is no specification is unchecked to every verifier, naming that act. A later format is a new specification with a new name, as Development says; an act under it is unchecked to a client that has not adopted it, never invalid. A client that meets an act of a layer it does not implement does as the frame says (the frame, §2, Client conformance).

Rule 16. Adopted by opt-in. A media type counts for a client only where the client has adopted it: a client reads media under the media types it implements, and under no other (rule 15). The media types a client adopts, and the key-exchange schemes published as specifications it adopts, are its own choice, and how a specification is adopted is Development's (Development, rules 10 and 11); this part requires of a client no media type and no key-exchange scheme but scheme 4: what it requires is its three types, scheme 4 and the lock. A relay program MAY refuse sealed containers or locked media, as it may refuse whole kinds of act, and says so in its statement (the frame, §7).

## 5. The task

- **Task 5, Media interpretation.** Asked through field 0 of a bake. The question: how is this media read and displayed to a person? It accepts the work, the bytes the locked media opens to once they pass rule 9, or a manifest of parts, and the bake's fields, and nothing else: no media type reads another bake, another act or anything outside the work. It produces what a client displays for the media under the media type, in that cMIP's own words, kept apart from the core's (the frame, §5): no answer of this part rests on it. Segmentation, the fingerprints of chunks, streaming and live media are the media type's: the bake's fields then describe the whole, or a manifest of parts; a live stream has no work hash until it ends, and access to it is sold under an agreement, never by a bake. A media type MAY name the Modules it leans on, the code that plays a kind of media among them (the frame, §6). The socket is required by the format, so it is never empty; a verifier that does not implement the media type answers unchecked for the reading of the media and for nothing else (rule 15). A media type counts only for a client that has adopted it (rule 16), and is given no media that has not passed rule 9.

## 6. Open technical parameters

- **The fingerprint of this part** (the frame, §8); an act of Envelopes names it at field 0 of the inside.
- **The key-exchange scheme.** Scheme 4 is X-Wing, the hybrid of ML-KEM-768 (FIPS 203) and X25519, as draft-connolly-cfrg-xwing-kem gives it at revision 11; `XWING`, the SHA-256 of that revision as released, is written in at the freeze. No other sealing scheme is specified. The lengths of its public key, 1216 bytes, of its ciphertext, 1120 bytes, and of its shared secret, 32 bytes, are that revision's. Scheme 4 is named in the number space Identity's schemes use, after scheme 3 (the frame, §8).
- **The lock for media** is the one lock of the core, XChaCha20-Poly1305, as for an act's inside and a container's contents (the frame, §8).
- **The conformance vectors of this part** pin the lock, the sealed container and what its recipient opens, the opening of an act and the first check that fails, the running summary over 0 to 11 acts, `S(0)` to `S(11)`, and a three-act sequence (the frame, §3, Sequences).
- **The field of `text` on a bake** is 9 in this part, as the bake's data names it; the core library on main has no such field, and refuses a bake that carries it.
- **Holding from the baker.** The baker is the bake's signer; a bake makes no claim to the work, and this part confers no right over one. Whether an agreement about a work holds from its baker is read by Agreements; this part defines no act for it.
- **How a client finds what is addressed to it**, and how a home or a relay is queried, is transport's, and is not specified: an inbox route is a hint, a relay's way of handing a container to its recipient is its program's, and the core names no container. The core fixes only what a client checks of what it finds: an act, a container and a key delivery, in their forms.
- **Bounds.** This part sets no bound on the size of a work, on the length of locked media, or on the number of recipients of a container; the frame sets none on an act (the frame, §3, No length bound), and what a home or a relay sets is its own.

## 7. The answers of this part

The answers of the frame (the frame, §5), as this part gives them.

| answer | of what | rule |
| --- | --- | --- |
| invalid | an act whose own bytes fail a check of this part, as each check says | this part's §4 |
| invalid | a hint that is not canonical | rule 2 |
| invalid | a private encryption key | rule 4 |
| invalid | an encryption key whose version departs from its format's rule | type 4 |
| invalid | an X-Wing key of a length other than 1216 bytes | §3 |
| invalid | where a check of this part shows invalid, that is the answer whatever else the verifier cannot read | rule 15 |
| not valid | an act whose route reaches no Text act | the frame, §4 |
| not valid | an encryption key act a rotation left out or disowned | rule 8 |
| not valid | whatever Identity's rules 7 and 17 make not valid | Identity, rules 7 and 17 |
| unchecked | a private act not opened | the frame, §3, Public and private |
| unchecked | the act or the media a key delivery names, not held, for whether its key opens it | rule 6 |
| unchecked | the reading of media under a media type the verifier lacks | rule 15 |
| unchecked | an act naming as its specification an act that is no specification | rule 15 |
| unchecked | the inner act of a container that failed, which is not held through it | rule 7 |
| fork | two encryption key acts naming one predecessor, or two of version 1 | rule 8 |
| fork | two acts naming one predecessor of one chain in `objects` | rule 8 |
| shown | an act carrying `for`, naming the agreement | the frame, §4 |
| as shown | every answer of which encryption key counts, and every answer of whether anything came after an act of this part | the frame, §5, as shown |

## 8. Header lines

- **In the kind line of a header** (the frame, Appendix B), an act of this part is written `Envelopes, ` and its type's name: `Bake`, `Key delivery` or `Encryption key`. This part lists no stand-on field for the chain line.

The lines this part adds to the template (the frame, Appendix B), after the common lines, in this order:

| line | name | translates | kind | carried | form |
| --- | --- | --- | --- | --- | --- |
| V1 | `media` | a bake's field 0, the media type | pointer | always, on a bake | `mspec` |
| V2 | `work` | a bake's field 1, the work hash | pointer | always, on a bake | `mwork` |
| V3 | `size once unlocked` | a bake's field 3 | value | always, on a bake | a number of bytes |
| V4 | `locked or public` | the presence of a bake's field 5 | value | always, on a bake | `locked` where field 5 is absent, `public` where it is present |
| V5 | `opens` | a key delivery's field 0, with field 2 | pointer | always, on a key delivery | the `mact` of the act named; where field 2 is present, `the media of` and the bake's `mact` |

An encryption key carries no line of its own: where one is listed in a header, it is written by its kind line. No line translates a bake's locked hash, its nonce, its content key or its hints, nor a key delivery's key.

# Money

## 1. Purpose

Money gives the acts by which an identity or an agreement is paid: where a payee is to be paid, what it asks for, what came on a rail, and what closes the ask. No act of this part moves value: a rail does, outside MOR, and this part records what the rail's Module proves and ties it to the act of Agreements the ask serves. This part holds no state between settled and not settled, and passes nothing to anyone new: what is paid to someone stays theirs, and what moves from one to another moves through agreements. This part states who is paid and through which pointer; which of a payee's receiving entries change with which key; what an invoice, a receipt and an invoice end carry and who signs each; how a rail's proof is checked, by the rail Module a receipt names; when an invoice is settled; and the three tasks. An act of Money is checked by this part, by Envelopes', Text's, Identity's and Agreements' and by the frame, and by nothing else: of Identity, this part reads the declarations (Identity, §2 and rule 14), which key signs what (rule 7), what a stolen signing key reaches (rule 52) and what a rotation keeps, leaves out or disowns (rules 16 and 17); of the frame, the shape of an act, its sequences and knots, `for`, the answers, the sockets and the header (the frame, §3 to §7, and Appendix B); of Envelopes, the bare bake (Envelopes, §2) and the sealing of a private act (rule 6); of Text, the act every act reaches; of Agreements, which of an agreement's pointers count in its name and how a fork of them is resolved (rule 4), and the act an invoice serves and whether anything is owed under it (rule 8; task 18); of Development, a rail Module's specification, its fields 5, 11 and 13. Of what rests on an agreement, this part answers shown. Every act of this part reaches a Text act (the frame, §4).

## 2. Definitions

- **Payee**: whoever is to be paid: an identity, or an agreement (rule 4). Of an invoice, its `payee`; of a payment, the identity, or the agreement by its root, whose pointer or vault `paid` names. An act of this part names its payee by the identity, or by the agreement's root (the frame, §4, `for`).
- **Payer**: of a payment, the identity, or the agreement by its root, that the invoice it answers names in `payer`. A payment that answers an invoice naming none, or that answers no invoice, has no payer in MOR (rules 11 and 12).
- **Rail**: a network outside MOR on which value moves. **Rail Module**: the Module (the frame, §6) that speaks for one rail: its specification names, in its field 5, the payment cMIP it works under, and states the rail's kind (field 11) and what its proof binds (field 13), as Development gives those fields; the payment cMIP reads them from the specification, never from the Module's code. The **purpose** of a payment is the invoice it answers; a proof that binds the purpose binds the invoice answered. A rail is a **request rail**, a pull rail, where the payer pays what an invoice asks, or a **push rail** where the payer pays unasked; a request rail Module whose field 13 lacks the payee or the purpose is no specification. A rail's **proof** is what a rail Module reads to state that a payment happened; its form is the rail Module's.
- **Payment cMIP**: the cMIP that fills task 6 for a rail Module, named by that Module's specification (rule 6).
- **The rail's four words**: a rail Module's answer on a proof, one of valid, invalid, pending or unknown, in the Module's own words, given with the Module's fingerprint and the trusted party it rests on; they are not the frame's answers; rule 9 says how each is read.
- **Payment**: a transaction on a rail, as a rail Module proves it. A receipt states it in MOR; nothing else of this part does.
- **Unit**: what an amount counts in, named by the act id of its specification, the act of Development that publishes it; its smallest part is the one that specification gives. Two amounts are in one unit only where they name the same act id. **Amount**: a value, counted in a unit's smallest parts, and the unit.
- **Entry**: one place a payee can be paid: in a payee pointer, a rail with what is needed to pay to the payee on it; in a vault, a unit, a rail Module and a source.
- **Payee pointer**: the act (§3) by which a payee states its entries that change with the signing key, in a numbered line (the frame, §3, Numbered lines), each act replacing the one before it. The **flow** is the entries the counting payee pointer holds (rule 1).
- **Vault**: an identity's entries declared in its identity chain (Identity, §2, Declaration), so changed only with the chain key, by a rotation. The flow and the vault are the **two pots** (rule 2).
- **Routing declaration**: a declaration of an identity's chain naming the cMIP that fills task 16, with its parameters. **Custody declaration**: one naming the cMIP that fills task 17, with its parameters.
- **Invoice**: the act by which a payee asks for a payment of an amount. It may name the payer it is addressed to and the act of Agreements that makes it due; by itself it binds nobody (rule 8).
- **Receipt**: the act by which an identity states, with a rail's proof, that a payment happened: on which rail, how much, to which entry, and which invoice it answers, if any.
- **Invoice end**: the act by which the payee **closes** an invoice, naming the receipt that settled it or closing it with no transaction (rule 14). **Closed**, of an invoice, is a fact about the acts held, that a valid invoice end closes it; it is no third answer beside settled and not settled.
- **Refund route**: a rail, named in a receipt the payer brings in, where money owed back on that payment is to be paid (rule 16).
- **Trusted party**: a party outside MOR whose signed confirmation a rail Module's rule rests on, where the rail gives no proof anyone can check (rule 10).
- Settled and not settled are the frame's answers of an invoice (the frame, §5); rule 15 says when each is given.

## 3. The data each act carries

### Money's conventions

- **Four types.** This part defines the payee pointer (type 0), the receipt (type 2), the invoice (type 6) and the invoice end (type 7). Types 1, 3, 4 and 5 are not written, and never reused. Each is an everyday act (Identity, §2). The payee pointer is a public act; the other three are private by default. Bytes that name this part with a type it does not define, or that fall outside the format of the type they name, are not a Money act (the frame, §3, Closed formats).
- **Three declarations.** The vault, the routing declaration and the custody declaration are not acts of this part: each is a declaration (Identity, §3, `declaration`) carried by a genesis or a rotation, under this part's fingerprint `MONEY` and the kind the table gives, so each is made and changed by the chain key alone (Identity, rule 14). A declaration carries no `for` (Identity, §3). Kind 1 is not written, and never reused.

| kind | name | value |
| --- | --- | --- |
| 0 | vault | `entries`: one or more entries, several of one unit allowed |
| 1 | | not written, and never reused |
| 2 | routing declaration | `routing`: the cMIP that fills task 16, by fingerprint, and the parameters only that cMIP reads |
| 3 | custody declaration | `custody`: the cMIP that fills task 17, by fingerprint, and the parameters only that cMIP reads |

```cddl
entries = [+ vault-entry]
routing = [ cmip: hash, params: any ]   ; exactly two items; params: null for a cMIP that takes none
custody = [ cmip: hash, params: any ]   ; as routing
```

  A declaration's value is one of these forms itself, with no map around it. `null` in its place removes the kind (Identity, §3 and rule 14). A declaration of this part whose value is outside its form is read as none: from that chain act on, the payee has no vault, no routing declaration or no custody declaration, as the kind says, until a later chain act declares one; the chain act that carries it is Identity's to judge, and this part faults nothing in it. A routing or custody declaration naming a held specification that is no cMIP of its task is read as none; where the specification is not held, the entry, or the receipt, is unchecked. *Client conformance:* a client displays such a declaration to the owner.
- **Outside a declaration's form.** The vault (kind 0): a value that is not a list, a list of no entry, a list with an entry twice, or an entry that is not exactly a hash, a hash and a byte string. The routing declaration (kind 2): a value that is not exactly two items, or whose first is not a hash; what the parameters hold is never outside the form, since only the cMIP reads them. The custody declaration (kind 3): the same. A kind this part does not define, kind 1 among them, whatever its value, `null` included. Each is read as none, under its kind, and never faults the chain act that carries it.
- **No tag.** This part defines no hash and no tag of its own.
- **The forms of this part's fields**, in CDDL:
  - `amount = [ unit: hash, value: uint ]`: the unit's act id, and the value in the unit's smallest parts. Wherever a format of the core carries an amount, Terms among them (Agreements), it is this form, and a header writes it as M4 says.
  - `rail = [ module: hash, address: bstr ]`: a rail Module, by fingerprint, and the rail's own data that only that rail Module reads: what a payer needs in order to pay to the payee on that rail. A list of `rails` with an entry twice is outside the format: not a Money act; of a vault's entries, Outside a declaration's form, above.
  - `vault-entry = [ unit: hash, module: hash, source: bstr ]`: a unit, by act id; a rail Module, by fingerprint; and a source, what the rail Module needs to obtain a fresh receiving address for each payment, a descriptor or an extended key, the key of a node that issues one, or a fixed address for a rail with neither; the bytes of the source are in the rail Module's own form, and only that rail Module reads them. *Stated cost*: a source published in a chain act is readable by all, and what it reveals of the payee's receipts on that rail is the rail Module's to state.
  - `paid`: the entry a payment landed in, in one of three cases, told apart by its first item alone: 0, a payee pointer act and the rail in it, by its position in `rails`; 1, a chain act carrying a vault declaration and the entry in it, by its position in `entries`; 2, for a payment to a refund route, the receipt refunded (rule 16). A position counts from 0.

```cddl
paid = [ 0, pointer: hash, rail: uint ]      ; the payee pointer act; the position of the rail in its rails
     / [ 1, chain-act: hash, entry: uint ]   ; the genesis or the rotation; the position of the entry in its vault
     / [ 2, receipt: hash ]                  ; the receipt refunded
```

- **The chain this part reads.** An act of this part carries `objects`, `refs`, `hint`, `for` and `to` as the frame gives them; this part defines no chain named in `objects`. The payee pointer's chain is named by its own payload, each act naming the one it replaces in `previous`, and a fork of it is read there (rule 1). An invoice, a receipt and an invoice end name one another by the fields below, and those namings are knots (the frame, §3). A payee pointer made for an agreement carries in `for` the root its `payee` names (rule 4). An act of this part that carries `for` is read as the agreement's and never as its signer's own (the frame, §4): a rule of this part that asks who signed is met by the signer only where the act carries no `for`, and by `for` where it names the agreement the rule means.
- **The route to a text** (the frame, §4). A payee pointer reaches its Text act by `text`. An invoice reaches it by `text` where it carries one, and otherwise through the act its `serves` names, by that act's own route (Agreements). A receipt reaches it by `text` where it carries one, and otherwise through the invoice its `answers` names. An invoice end reaches it through the invoice its `closes` names. A declaration reaches none. An act whose fields reach no Text act is not valid; one whose route runs through an act the verifier does not hold, or holds and cannot open (the frame, §3, Held, or not held), is unchecked, as the frame says. A `text` that names a held act that is no Text act makes the act not valid, whatever `serves` or `answers` would reach; the route asks only that the act named be a Text act in Text's format, its own standing being Text's and Identity's answers, displayed beside; a Text act the route reaches that is not held is unchecked.
- **Fields that name an act.** A field of this part that names a held act of another kind than its cell says (`previous`, `serves`, `answers`, `closes`, `settled by`, `paid`, a `unit`) makes the act not valid; where the act named is not held, what rests on it is unchecked. The rules below say it of each field where more is checked.

### Type 0, Payee pointer

Signed with the signing key; adds to the signer's sequence. A public act, and a private one is invalid (the frame, §3, Public and private).

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | payee | a hash: the identity this pointer is for, its signer; or, made for an agreement (rule 4), that agreement's root | yes |
| 1 | version | `uint`: 1 for the payee's first payee pointer, then the previous version plus one | yes |
| 2 | previous | a hash: the payee pointer this one replaces; absent only at version 1 | from version 2 |
| 3 | rails | `[+ rail]`: the entries, in order of preference | yes |
| 4 | text | a hash: the Text act this pointer links to (the frame, §4) | yes |

No other field is written. Version 0, version 1 with `previous` written, or a later version without it, is invalid. Which payee pointer counts is rule 1.

A payload with a key not listed, without field 0, 1, 3 or 4, with a value of another kind or length, with no rail in field 3, or with an entry twice in field 3, is not a Money act.

### Type 2, Receipt

Signed with the signing key; adds to the signer's sequence. Private by default.

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | rail module | a hash: the rail Module that carried the payment | yes |
| 1 | proof | `bstr`: the rail's proof, in the form the payment cMIP and that rail Module define | yes |
| 2, 3 | | not written, and never reused | no |
| 4 | amount | an `amount`: how much was received, its unit by act id, its value the one the rail Module's answer states (rule 9) | yes |
| 5 to 9 | | not written, and never reused | no |
| 10 | paid | a `paid`: the entry paid, or the receipt refunded (rule 16) | yes |
| 11 | answers | a hash: the invoice this payment answers | no |
| 12 | text | a hash: the Text act this receipt links to (the frame, §4); a receipt reaches a Text act by `text` or by `answers` (The route to a text, above) | no |
| 13 | refund route | a `rail`: where money owed back on this payment is to be paid; counted only in a receipt the payer brings in (rule 16) | no |

No other field is written. A receipt that carries neither `answers` nor `text` reaches no Text act and is not valid (the frame, §4).

A payload with a key not listed, without field 0, 1, 4 or 10, with a value of another kind or length, or with a field 10 that is none of the three cases of `paid`, is not a Money act.

### Type 6, Invoice

Signed with the signing key; adds to the signer's sequence. Private by default.

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | payee | a hash: the identity to be paid, whose pointer and vault the payment lands in; or, made for an agreement (rule 4), that agreement's root | yes |
| 1 | amount | an `amount` | yes |
| 2 | payer | a hash: the payer it is addressed to, an identity, or an agreement by its root (rule 4) | no |
| 3 | serves | a hash: the act of Agreements that makes this invoice due | no |
| 4 | text | a hash: the Text act this invoice links to (the frame, §4); an invoice reaches a Text act by `text` or by `serves` (The route to a text, above) | no |

No other field is written. An invoice that carries neither `serves` nor `text` reaches no Text act and is not valid (the frame, §4).

A payload with a key not listed, without field 0 or 1, or with a value of another kind or length, is not a Money act.

### Type 7, Invoice end

Signed with the signing key; adds to the signer's sequence. Private by default.

The payload is a map with these fields:

| field | name | value | required |
| --- | --- | --- | --- |
| 0 | closes | a hash: the invoice it closes | yes |
| 1 | settled by | a hash: the receipt that settled it; absent, a close without a transaction | no |

No other field is written.

A payload with a key not listed, without field 0, or with a value of another kind or length, is not a Money act.

## 4. The validity rules

A verifier MUST run this part's checks in this order: the format (§2 and §3); the signer and `for` (rules 4, 7, 11 and 14); the route to a text (§3); the acts `paid`, `answers` and `closes` name (rules 5, 13 and 14); the rail Module and its answer (rules 6, 9 and 10); rule 5's three conditions; the sides (rules 11 and 12); the close (rules 14, 15 and 16). A check that fails decides, whatever a later check leaves unchecked (the frame, §5).

### Who is paid

Rule 1. The pointer that counts. A payee pointer is signed by its payee: a verifier MUST check that `payee` is its signer, or, where the pointer carries `for`, the root `for` names (rule 4); a payee pointer whose signer is neither its payee nor acting for a payee agreement is invalid, and is no act of the payee's line. A payee's line is the pointers it signed that carry no `for`; a pointer that carries `for` is of the agreement's line alone (rule 4), whatever its `payee`, and is no act of any identity's line. A payee's pointers form one numbered line, each naming the one before it in `previous` (the frame, §3, Numbered lines). The line is read from pointers that count: an invalid or not valid pointer is no act of it, and where a pointer is unchecked the line is unchecked from it (the frame, §5). A pointer whose `previous` names a held act that is no payee pointer, or another payee's, or whose version is not the one before plus one, is not valid and is no act of the line; where that act is not held, the line is unchecked from it. The pointer that counts is the latest act of that line while it is unbroken and unforked; its `rails` are the flow. Where the line forks, the last act before the fork is the pointer that counts until the fork is resolved (the frame, §3, Numbered lines). A pointer a rotation left out or disowned never counts (Identity, rule 17); a receipt to it is read by rule 5. A client displays a fork of the line to the payee; the payee's rotation resolves it, as the frame says. Which pointer counts is answered as shown.

Rule 2. The two pots change with different keys. The flow is written with the signing key: a payee pointer act. The vault, the routing declaration and the custody declaration are written with the chain key alone, in a genesis or a counting rotation (Identity, rules 7 and 14). A verifier MUST read the vault from the vault declaration in effect in the payee's counting identity chain (Identity, rule 14), and the flow from the counting payee pointer (rule 1); an identity that declared no vault has one pot, the flow. A payment made to an agreement goes as that agreement's Terms and the cMIPs they name say (rule 4); a payment to an identity whose invoice serves an agreement is routed by that identity's own declaration, task 16 reading the invoice and what it serves. A bare bake (Envelopes, §2) has no pointer of its own: money sent for it lands where its baker's payments land, by the baker's pointer, vault and routing; money that lands on the baker's entries by routing and answers no invoice serving an agreement is the baker's, unsplit; a bake decides nothing of money.
*Stated cost:* a thief holding the signing key can publish a payee pointer and point the flow elsewhere until the owner rotates (Identity, rule 52): a payment made to its entries in that window went where the thief pointed. A payment to a pointer the owner later disowned is a dispute for people to settle: this part states the facts (rule 5) and decides nothing. The vault is beyond the reach of the signing key.
***Included commentary.** The vault, and a routing declaration written with the chain key, are the protocol's answer to a compromised signing key: a payee whose flow can be pointed elsewhere keeps what matters in the vault, and names by the chain key where payments go. Whoever bakes media, someone else's work included, receives what is sent for its bake; a claim of another's on that work shows only through Agreements.*

Rule 3. Which pot: the receiver's to say. Where a payment is to land, among the payee's entries, is the payee's to say: its routing declaration names the cMIP that answers task 16 and its parameters, which that cMIP alone reads. A verifier MUST take the routing answer as task 16 gives it (§5), one entry of the payee's pointer or vault, or that there is none, from the bytes the payer sees; where there is none, a receipt to any entry fails (c) (rule 5); where the payee's chain holds no routing declaration, the socket is empty and the answer is the flow, by default: any entry of the counting payee pointer's `rails`, their order being the payee's preference for the payer's client and no condition on the receipt. A receipt to another entry is read by rule 5. A verifier that does not hold the cMIP the routing declaration names answers unchecked for the entry (§5). *Client conformance:* a payer's client MUST work out the entry before it pays, on a request rail and a push rail alike, from the payee's pointer, vault and routing declaration as the chain stands, and MUST pay there and nowhere else; a client that cannot run the routing cMIP the payee declared MUST say so before paying, and a client that is given no entry pays nowhere, and says so. No verifier can check where a client meant to pay; it reads the receipt. For an agreement, rule 4.

Rule 4. For an agreement. A payee pointer, an invoice, a receipt and an invoice end MAY be made for an agreement: the act carries `for` naming the agreement, and nothing more of it, and is signed by whoever acts for the agreement; a payee pointer or an invoice so made names in `payee` that agreement's root, and one that carries `for` and whose `payee` is not the root `for` names is invalid. Whether the act counts in the agreement's name is Agreements' answer, through the power its Terms give (the frame, §4; task 20); this part answers from its own facts, who signed, the amount, the entry paid and whether a receipt meets an amount, and answers shown for the rest, naming the agreement: settled or closed in an agreement's name is never this part's alone. An agreement holds a payee pointer only through acts made for it; the three declarations are an identity's (§2), and what stands in their place for an agreement is its Terms'. Where a payment to an agreement lands is set by the rules that agreement designs, through its Terms and the cMIPs they name: this part specifies no single way; where the Terms name no way, the flow, as rule 3 gives it for an identity, from the agreement's counting pointer. Who writes an agreement's first payee pointer, and which of its pointers count in its name, is the power's answer (Agreements, 5.5.1); a fork among pointers that so count is the agreement's to resolve, by a resolve made for it (Agreements, 5.7.2 and 5.7.4): the pointer the resolve continues counts from the resolve on, the other tips are set aside, and with no resolve no pointer counts from the fork (rule 1). The line stays a line of pointers: the next pointer names in `previous` the last pointer of the continued branch, never the resolve, which is the proof of which branch continued. A payment made to a tip that no resolve has continued, or that a resolve set aside, went to a pointer that does not count, and its receipt is read as one to a pointer the owner disowned (rule 5): two facts stated, shown, the agreement's to settle. An anchoring orders nothing for this part (rule 5): two pointers that name one `previous` are a fork here though both are anchored, until a resolve, which may rest on the record the Terms name where that record orders them (Agreements, 5.9.5). This part shows such pointers and leaves to Agreements' answer which counts.

Rule 5. The payee accepts its rails. A payee is paid only on a rail it declared. A receipt counts only where all three hold: (a) its `rail module` is the rail Module of the entry its `paid` names, the entry the rail Module's answer states as paid (rule 9) is that entry, and, where `paid` names a vault entry, the receipt's unit is the entry's; (b) the pointer or vault `paid` names is the payee's own, a payee pointer whose `payee` names the payee or a vault declaration in the payee's chain, and counted by rules 1 and 2 at a point of the chain the verifier holds; where the payee is an agreement, this part reads that the pointer names the agreement and is made for it, and answers shown on whether it is the agreement's own (rule 4); (c) the entry is one rule 3 gave while the pointer or vault `paid` names counted, under the routing declaration then in effect, and, where the payee is an agreement, (c) is shown as (b) is. A verifier MUST answer not valid of a receipt that fails any of the three (the frame, §5); it counts for nothing. A payer whose rail the payee did not declare cannot pay on it. This part orders no payment against an act of the chain: a later payee pointer, a rotation or a resolve of the line (rule 4) carries no time, an anchoring orders nothing for this part (the frame, §3, Order), and the rail Module's answer places the payment on the rail's record alone (rule 9). A pointer that a later version replaced and no act disowned or left out meets (b). Where the order of the payment against a rotation, a disowning or a resolve would decide, it is shown only where that act can itself be placed on the same rail's record, and is otherwise not shown, the order named as the reason; the receipt then states two facts, as below. Which receipt counts after a change of the chain key, for a vault, is task 17's answer, through the custody declaration (§5), asked of a receipt to a vault entry that change replaced and of nothing else; where the chain holds none, the socket asks nothing, and the receipt is read as the two-facts case below, shown, the replaced entry standing as the disowned pointer does; a verifier that does not hold the cMIP the custody declaration names answers unchecked for the receipt. Where `paid` names a payee pointer act, or a vault entry, that a rotation left out or disowned (Identity, rule 17), or a tip a resolve set aside (rule 4), the receipt states two facts, the payment the rail Module proves, with its place on the rail's record where the rail gives one (rule 9), and the standing of the pointer or the entry as Identity, or rule 4, gives it, and this part states both and no more: it neither counts the receipt toward anything nor answers not valid for the disowning; the invoice it answers stays not settled without the payee's invoice end (rule 15), and what rests on it under an agreement is Agreements'. Where `paid` names an act the verifier does not hold, the receipt is unchecked. A receipt whose `paid` names a held act that is not of the kind its case says, a chain act that carries no vault declaration, or a position its list does not have, is not valid. An invoice is settled only by an invoice end, the payee's to sign (rules 14 and 15); whether what the invoice serves is met, not met or disputed is Agreements', and this part shows it.

### The payment

Rule 6. The payment cMIP is the rail Module's. Task 6's socket is a receipt's `rail module`: a verifier MUST ask it through the rail Module that field names, under the payment cMIP that rail Module's specification names in its field 5 (the frame, §6; Development). Nothing else names it: no other field of an act of this part, and no field of the Terms an invoice serves. A verifier that does not implement the rail Module, or the payment cMIP it names, MUST answer unchecked for the receipt's proof and for everything that rests on it.

Rule 7. Who signs an invoice. An invoice is signed by its payee: a verifier MUST check that the invoice's `payee` is its signer; an invoice whose `for` names the root its `payee` names is not invalid for its signer, this part showing it and Agreements deciding whether it counts (rule 4); an invoice whose signer is neither the payee nor acting for a payee agreement is invalid. Nobody signs an invoice in a person's name (the frame, §4, `for`).

Rule 8. An invoice binds nobody. A verifier MUST NOT read an invoice as owed by anyone, addressed or not: an invoice may name no payer and roam, or name one in `payer`. What makes an invoice due is the act of Agreements its `serves` names, and whether anything is owed under it is Agreements' answer (task 18), or sits in a person's mind and in no act; this part answers shown of `serves`, naming the act, and unchecked where that act is not held. An invoice without `serves` serves nothing this part reads. `payer` names the payer the invoice is addressed to (rules 11 and 12), and nothing else of this part rests on it. *Client conformance:* beside an invoice addressed to its user, a client MUST display whether it serves an act the user signed, and which (M3); an invoice serving nothing the user signed is displayed so.

Rule 9. Checked by the rail Module's rule. A verifier MUST check a receipt's `proof` by the rule of the rail Module its `rail module` names, as that Module's specification gives it under its payment cMIP (rule 6); anyone holding the proof can run the same rule. The answer is the rail's four words (§2), given with the Module's fingerprint and the trusted party it rests on (rule 10), and a verifier MUST keep them apart from the frame's answers (the frame, §5): where the Module answers valid, the proof holds; where it answers invalid, the proof does not hold and the receipt counts for nothing, not valid, shown with the Module's word; where it answers pending or unknown, the receipt is unchecked, the Module's word named. The Module's answer states whether the proof paid the entry it was handed, the amount moved and its unit, one identifier of the payment on the rail, the payment's place on the rail's record, in the rail's own terms, or that the rail gives none, and the trusted party (task 6). Receipts whose proofs one rail Module places on one record are in the sequence of those places: a proof of sequence among payments on that rail, and of nothing else; this part gives no other order among receipts and none across rails, and what a cMIP or an agreement makes of the sequence is theirs. A receipt whose `amount` is not the amount the Module's answer states, in value or in unit, is not valid, since a receipt is a record of what the proof shows; a Module whose proof shows no amount or no entry is no rail Module. A receipt whose `rail module` names a held specification that is no rail Module is not valid; one that names a held act that is no specification is answered as Development says (Development, §7). A verifier MUST NOT report that value moved except on a receipt whose proof holds, and then only as the Module's answer states (the frame, §5). *Client conformance:* a client MUST NOT treat a receipt as valid unless its proof's answer is valid.

Rule 10. A trusted party, named. Where a rail gives no proof anyone can check, a card rail or a bank rail among them, the rail Module's rule MAY rest on the signed confirmation of a trusted party its specification names; the answer MUST name that party, and a verifier MUST carry the name with every answer that rests on the proof. What such a receipt proves is what that party states, and no more.

Rule 11. Who brings a receipt in. A receipt is signed by whoever brings the proof in, the payee or the payer, a side that is an agreement making it for the agreement (rule 4); a specification never signs one. A receipt is the payee's where its signer is the payee of the invoice it answers, or it is made for the payee agreement; it is the payer's where its signer is the identity that invoice names in `payer`, or, where `payer` names an agreement, where it is made for that agreement (rule 4), Agreements deciding whether it counts in its name. One payment, one count: the rail Module says which payment a proof is; two proofs of one payment are one payment, counted once; receipts are records of it, not shares in it, and the two sides' receipts stand on equal footing. Where a verifier holds two receipts of one payment that disagree, it MUST proceed so: on each of the payee and the purpose that the rail Module's field 13 says the proof binds, the proof decides, and a receipt that states otherwise is not valid; on the purpose where the proof does not bind it, the payer's receipt decides, and the payee's contrary receipt is not valid and is shown beside it; where no receipt is the payer's, the invoice naming no `payer`, the purpose is not shown, and no refund route counts (rule 16); where two receipts of the payer's name different purposes, the same; each receipt is read against the invoice it names, and where two receipts of one payment name different invoices, the purpose is not shown and neither refund route counts; on the payee where the proof does not bind it, the entry the Module's answer states as paid decides; on the amount, the receipt whose `amount` is the Module's stands, and one that states another is not valid (rule 9). Where the payer holds a valid proof and the payee brought in no receipt, the payer's receipt alone shows that the money arrived. A payee's receipt alone shows that money reached the payee's entry by the rail's proof, and not who paid; on a rail whose proof the payee can produce alone, the rail Module states it as a cost, and what such a receipt counts for under an agreement is Agreements'. A receipt signed by neither the payee nor the payer is shown, a record anyone may publish: it settles no invoice (rule 15) and carries no refund route (rule 16); what it counts for under an agreement is Agreements'.
*Stated cost:* a payment on a rail whose proof binds no purpose, answering an invoice addressed to no one, shows that money arrived and not what it was for: the core decides nothing of it.

Rule 12. What a receipt carries of the payer. A receipt carries the proof and nothing more of the payer; a rail's proof names no MOR identity. A verifier MUST read the payer of a payment from the `payer` of the invoice its receipt answers (§2), and from nothing in the receipt or the proof; which receipt is the payer's is told by its signer, or by its `for` where the payer is an agreement (rule 11). Any further link between a payment and the payer's identity is the payer's own act; the payee adds none. Where a rail's proof cannot be checked without data that identifies the payer, that is a stated cost in the rail Module's specification, and the signer MAY make the receipt a private act, sealed to its recipients (Envelopes, rule 6). Where the invoice names no `payer`, or the receipt answers none, the payment has no payer in MOR, and no rule of this part that reads the payer applies (rules 11 and 16).
*Stated cost:* anyone holding a push rail's public proof can bring it in as a receipt; where no invoice names a payer, it names nobody.

Rule 13. A payment names what it answers. A receipt answers an invoice only where its `answers` names it, and through that invoice the act it serves and, where that act is made within Terms, those Terms (Agreements): a verifier MUST NOT count a receipt toward an invoice it does not name, and MUST NOT read a receipt as answering an invoice from its amount, its payee or its order. A receipt answers one invoice at most; one payment for several invoices is a cMIP's, within task 18, and this part keeps only the receipt naming its invoice. A receipt whose `answers` names a held act that is no invoice is not valid; one whose invoice is not held is unchecked for everything that rests on the invoice. A receipt without `answers` states a payment and answers nothing; it is shown so. The tie between this part and Agreements is two knots and no cMIP's answer: the receipt names the invoice in `answers`, and the invoice names the act of Agreements in `serves`.

### The close

Rule 14. Who closes an invoice. An invoice end is signed by the signer of the invoice it closes: a verifier MUST check that the invoice end's signer is that signer; an invoice end made for the invoice's agreement by another signer is shown, Agreements deciding whether it counts (rule 4); an invoice end by anyone else is not valid, since the invoice it reads is another act, and closes nothing. An invoice end whose `closes` names a held act that is no invoice is not valid; one whose invoice is not held is unchecked. An invoice end closes one invoice, whole; whether its signer may close it with no transaction is a condition of the agreement the invoice serves, and this part checks only who signed. An invoice end closes its invoice whatever receipt it names: where that receipt does not settle the invoice (rule 15), the invoice is closed and not settled. Two invoice ends closing one invoice are a fork, shown. No receipt closes an invoice, and no act of another layer does.

Rule 15. Settled or not settled. A verifier MUST answer settled of an invoice that counts, as shown, where it holds an invoice end that closes it (rule 14) and names in `settled by` a receipt that is valid under rules 5, 9 and 11, answers that invoice (rule 13), paid the invoice's payee (§2), and moved, in the invoice's unit, at least the invoice's amount; an invoice that is invalid or not valid is settled by nothing and closed by nothing. Otherwise it MUST answer not settled, as shown, naming what is lacking: no invoice end held, an invoice end that names no receipt, or a receipt that fails a condition. A receipt never settles an invoice alone. An amount in one unit meets no amount in another. Where the invoice end names a receipt the verifier does not hold, or one whose proof is unchecked (rules 6 and 9), settled is unchecked, the receipt or its proof named as lacking (the frame, §5); not settled is answered only where the verifier holds the acts and a condition fails. This part adds nothing up: an invoice paid in parts is several invoices, each settled by its own invoice end, and what a receipt moved beyond the invoice's amount answers nothing. Where two invoice ends close one invoice (rule 14), the invoice's answer is shown, the fork named, and a verifier gives this rule's answer for each end beside it; no invoice end wins. For an invoice made for an agreement, settled or not settled is computed from this part's facts, a receipt whose condition (b) is shown (rule 5) being taken as meeting (b) for this computation, and whether it counts in the agreement's name is shown, naming the agreement, beside the result (rule 4). No act carries settled or not settled: every verifier computes it from the invoice, the receipt and the invoice end it holds, and answers alike.

Rule 16. The refund route. A receipt the payer brings in (rule 11) MAY name a refund route. A verifier MUST count a refund route only in the payer's receipt: one in any other receipt is shown and counts for nothing, and where the payment has no payer in MOR (rule 12) none counts. Whether money is owed back is never this part's answer: it is Agreements', through the act the invoice serves. A payment to a refund route is read by rule 5 as if the payer had named the route as its own entry, the payer standing, for the refund, as payee of the refund: condition (a) is checked with the route's Module as the refund receipt's `rail module` and the route's address as the entry the Module is handed; (b) is met by the route standing in the payer's receipt; and (c) does not apply, the routing answer of rule 3 not bounding it; whether anything bounds a refund is the payer's routing cMIP's (task 16) or, where the payer is an agreement, its Terms'. Such a receipt names the receipt refunded in `paid`, the third case of `paid` (§3): where the receipt named is held and carries no refund route that counts, the refund receipt is not valid; where it is not held, unchecked (rule 5). It MAY answer an invoice whose `serves` names the act of Agreements that makes the refund due.

### The client

Rule 17. Client conformance. *Client conformance:* the payee's client SHOULD warn before its user signs an invoice in a unit that no rail of the user's payee pointer, as each rail Module's specification states what it carries, and no entry of the user's vault carries; a payer's client that finds nowhere to pay under rules 3 and 5 SHOULD send the payee an ordinary message to its inbox route (Identity), a Text act and no act of this part, saying what it would pay, in which unit, and why it cannot. No verifier can check either.

## 5. The tasks

- **Task 6, Payment.** Asked through a receipt's `rail module`, its socket, which names the rail Module whose field 5 names the payment cMIP it works under (rule 6). The question: how is a payment on a rail carried and proven? It accepts the invoice answered, if any; the receipt's `amount`, the claim the Module answers to; and the entry paid, as `paid` names it, resolved to its bytes before the Module is asked (a rail's address, a vault entry's source, or, for a refund, the route the receipt refunded carries, rule 16); and, for a refund, whether anything bounds the route (rule 16) is task 16's. It produces how rail Modules plug in, one per rail; how a payment on a rail carries what its receipt will say, who is paid, how much and for which invoice, the payment commitment among them (§6); how a receipt carries a rail's proof; and how a verifier checks the proof by the named rail Module's rule, in the rail's four words, with the Module's fingerprint and the trusted party it rests on (rules 9 and 10), read into the frame's answers by rule 9. The Module's answer states five things the core reads: whether the proof paid the entry it was handed, yes or no, the verifier comparing nothing else; the amount moved and its unit; one identifier of the payment on the rail, so that two receipts of one payment are told apart (rule 11); the payment's place on the rail's record, in the rail's own terms, a height or a time, or that the rail gives none, and a Module MUST state the place where its rail gives one, since it is the proof of sequence among payments on that rail (rule 9); and the trusted party, where there is one (rule 10). A verifier that lacks the rail Module or its payment cMIP answers unchecked (rule 6). Each rail Module defines how a fresh receiving address, or the rail's fresh request, is obtained from a vault entry's source; the evidence that a Module carried a payment is a receipt naming it in `rail module`, signed by a party and never by a specification (the frame, §6; rule 11).
- **Task 16, Routing.** Asked through the routing declaration of the payee's identity chain. The question: which entry does this payment land in? It accepts the declaration's parameters and the bytes the payer sees: the amount and unit the payer intends, the rail, and, where there is one, the invoice and what it serves; nothing a payer cannot see; and, for a refund, the route and the receipt refunded, to say whether anything bounds the route (rule 16). It produces one entry of the payee's pointer or vault, or that there is none, or, for a refund, whether anything bounds the route. Where the chain holds no routing declaration, the socket is empty and the answer is the flow, by default (rule 3). A verifier that does not hold the cMIP named answers unchecked for the entry.
- **Task 17, Custody.** Asked through the custody declaration of the payee's identity chain. The question: which receipt counts after a change of the chain key, for a vault? It accepts the declaration's parameters; a receipt; the payee's chain as the acts held show it, before the change and after; and the payment's place on the rail's record, as the rail Module states it (rule 9), which a cMIP of this task MAY read as its ground, the acts of the chain ordering nothing for it (rule 5). It produces which receipt counts after a change of the chain key, for a vault (rule 5). Where the chain holds no custody declaration, the socket asks nothing (rule 5). A verifier that does not hold the cMIP named answers unchecked for the receipt.

## 6. Open technical parameters

- **The fingerprint of this part**: `MONEY` (the frame, §8); an act of Money names it at field 0 of the inside, and a declaration of this part names it as its specification.
- **The numbers of the types, of their fields and of the declarations' kinds, and the forms of the vault entry and of `paid`**: as §3 gives them.
- **The payment commitment**: whether a payment on a rail carries one hash over the payee, the amount, the invoice answered and the entry paid, and how: the payment cMIP's and its rail Modules', as is how a payment on a rail carries what its receipt will say (task 6).
- **Rail proof formats and vault-source formats**: each rail Module's.
- **The unit's name**: the act id of the unit's specification, the act of Development that publishes it (§2; M4). What a unit's text says is Development's.
- **Where the chain holds no custody declaration**, what a verifier answers of a receipt to a vault entry the chain has since replaced: this part states both facts and decides nothing (rule 5).
- **No bound.** This part sets no bound on an amount's value beyond `uint`, on the number of a pointer's rails or a vault's entries, or on the length of a proof; the frame sets none on an act (the frame, §3, No length bound), and what a rail Module or a relay sets is its own.

## 7. The answers of this part

The answers of the frame (the frame, §5), as this part gives them. A declaration of this part is no act and is given no word of the list; one outside its form is read as none (§3).

| answer | of what | rule |
| --- | --- | --- |
| invalid | an act whose own bytes fail a check of this part, as each check says | this part's §4 |
| invalid | a payee pointer or an invoice whose signer is neither the payee nor acting for a payee agreement | rules 1 and 7 |
| invalid | a payee pointer or an invoice that carries `for` and whose `payee` is not the root `for` names | rule 4 |
| invalid | a payee pointer whose version departs from its format's rule | type 0 |
| not valid | a payee pointer whose `previous` names a held act that is no payee pointer, or another payee's, or whose version is not the one before plus one | rule 1 |
| invalid | a private payee pointer | type 0 |
| not valid | an act whose route reaches no Text act; an act whose `text` names a held act that is no Text act; an act whose field names a held act of another kind than its cell says | the frame, §4; §3 |
| not valid | a receipt whose `rail module` is not the rail Module of the entry its `paid` names, or whose entry is not the one the Module's answer states, or whose unit is not the vault entry's; a receipt to an entry that is not the payee's own, or counted at no point of the chain the verifier holds, or is not one rule 3 gave while it counted | rule 5 |
| not valid | a receipt whose `rail module` names a held specification that is no rail Module, or whose proof the rail Module answers invalid | rule 9 |
| not valid | a receipt that states what the proof, or the payer's receipt, denies, an amount the Module's answer does not state among it | rules 9 and 11 |
| not valid | a receipt or an invoice end naming as an invoice a held act that is none; a receipt whose `paid` names a held act not of its case's kind, a chain act with no vault, or a position its list does not have | rules 5, 13 and 14 |
| not valid | a refund receipt whose `paid` names a held receipt that carries no refund route that counts | rule 16 |
| not valid | an invoice end by anyone but the invoice's signer, or one acting for its agreement | rule 14 |
| not valid | whatever Identity's rules 7 and 17 make not valid, a payee pointer act a rotation left out or disowned among them | rule 1 |
| unchecked | a private act not opened | the frame, §3, Public and private |
| unchecked | the rail Module or the payment cMIP not implemented | rule 6 |
| unchecked | the routing or the custody cMIP not held | rules 3 and 5 |
| unchecked | the Module's pending or unknown | rule 9 |
| unchecked | the invoice, the pointer act or the chain act an act of this part names, not held | rules 5, 13 and 14 |
| unchecked | the act of Agreements an invoice serves, not held | rule 8 |
| unchecked | a route through an act held and not opened; the Text act a route reaches, not held | §3 |
| unchecked | settled, where the invoice end names a receipt not held or one whose proof is unchecked | rule 15 |
| unchecked | whatever rests on any of these | the frame, §5, unchecked |
| not shown | the order of a payment against a rotation, a disowning or a resolve, where the rail's record does not give it | rule 5 |
| not shown | a payment's purpose where no receipt is the payer's, or the payer's receipts disagree | rule 11 |
| shown | `for` and `serves`, naming the agreement or the act | the frame, §4; rules 4 and 8 |
| shown | the entry a payment lands in, by the routing declaration or the flow by default, or that there is none | rules 3 and 17; task 16 |
| shown | an invoice end, or an invoice, made for an agreement by another signer | rules 7 and 14 |
| shown | a receipt to a pointer that was left out or disowned, to a tip a resolve set aside or no resolve continued, or to a vault entry a change of the chain key replaced where the chain holds no custody declaration | rules 4 and 5 |
| shown | the payee's contrary receipt beside the payer's; a receipt signed by neither side, which settles no invoice and carries no refund route | rule 11 |
| shown | a receipt answering no invoice | rule 13 |
| shown | a refund route that counts for nothing | rule 16 |
| shown | whether an act made for an agreement counts in its name | rules 4 and 15 |
| fork | two payee pointer acts naming one `previous`, or two of version 1 | rule 1 |
| fork | two invoice ends closing one invoice | rule 14 |
| settled and not settled | of an invoice, as rule 15 says; not settled only where the acts are held and a condition fails | rule 15 |
| as shown | every answer of which payee pointer counts, and every answer of settled and not settled | the frame, §5, as shown |

## 8. Header lines

- **The kind line** (the frame, Appendix B): an act of this part is written `Money, ` and its type's name: `Payee pointer`, `Invoice`, `Receipt` or `Invoice end`.
- **The chain line.** The fields of this part written in the common line `chain` (the frame, Appendix B), each as the field's name, a space and the `mact`: `serves` on an invoice; `answers` on a receipt; `closes` and `settled by` on an invoice end. A payee pointer's `previous` is its signer's own line and is not written there; `paid` has its own line (M1).
- **Matched lines** (the frame, Appendix B). The lines of this part are compared as the frame says, with these exceptions: a receipt with no block of its own is compared with the nearest block on its route, its M1 by the identity or agreement it shows, the part after `, through` shown and not compared; the comparison M1 adds, M3, and M4 on a receipt are shown and not compared, and are never written in a text's header.

The lines this part adds to the template (the frame, Appendix B), after the common lines, in this order:

| line | name | translates | kind | carried | form |
| --- | --- | --- | --- | --- | --- |
| M1 | `receiver` | the field that names who is paid: a payee pointer's `payee`; an invoice's `payee`; a receipt's `paid`; an invoice end names none | pointer | wherever present | for `payee`, the identity's `mid`, or, where it names an agreement, `agreement` and its root, `mact`; for a receipt's `paid`, the `payee` of the payee pointer it names, or the identity whose vault declaration it names, written as for `payee`, then `, through` the act `paid` names, `mact`, and `rail` or `entry` and its position in it; where `paid` names a receipt (rule 16), the payer of that receipt, `mid`, then `, through` that receipt's `mact` |
| M2 | `refund route` | a receipt's `refund route` | statement, with a pointer | wherever present | `exists, through` the rail Module's `mspec`; never that a refund will be made; the entry of rule 3 does not bound it, any bound is the routing cMIP's (rule 16), and never a line |
| M3 | `your signature` | an invoice's `serves`, with the signer and the `for` of the act it names, against the reader's own acts, its assents and their `terms` among them (Agreements, §3) | value | on an invoice a client displays to its reader; never written in a text's header, which is written before any reader is known; displayed, not compared | one of: `serves an act you signed`, where the act `serves` names is signed by the reader and carries no `for`, Terms the reader published being an act the reader signed; `serves Terms you assented to`, where it names Terms the reader did not sign and the reader signed an assent, carrying no `for`, that names those Terms (Agreements); `serves an act made for` and `agreement` and its root, `mact`, where the act `serves` names carries `for`, whoever signed it, such an act being made in no one's name and showing a claim; `serves nothing you signed`, where none of these holds, or the invoice carries no `serves` |
| M4 | `amount` | an invoice's `amount`; a receipt's `amount` | value | wherever present | the value in the unit's smallest parts, a space, then the unit's `mact`, its specification; on a receipt, or on an invoice that has no block of its own, displayed, not compared |

**The comparison.** *Client conformance:* on an invoice whose `serves` names Terms, or an act made within Terms, read through to those Terms as the `text` line's route reads it, a client that displays the invoice writes after M1's value, from the bytes, `; ` and one of: `a signer the Terms name`, where `payee` names a party those Terms name as a signer; `the agreement's own pointer`, where `payee` names those Terms' own act id, the agreement's root (rule 4); or `neither`. It is displayed, not compared, and is never written in a text's header. No verifier reads it.

The words of M3 say what the bytes say, and never that the reader agreed to the invoice: `serves` is the invoice's signer's to write. Beside M3's third form a client displays the served act's two answers, this part's and Agreements' (the frame, §5). Whether a refund route counts (rule 16) and whether a receipt settles its invoice (rule 15) are this part's answers, which a client MAY display beside M2 and M4 and never writes in a header. Beyond the frame's list, the payer, or a gift, takes no line: an invoice's `payer` takes none (the frame, Appendix B), and no line translates a receipt's `rail module` or `proof`, a payee pointer's `rails`, or a vault entry.

# Agreements

**Agreements is not to be used bare.** What an agreement does is always a cMIP's answer. This part defines no rule of any agreement: it gives two acts, the sockets in them, what a verifier computes from their bytes under the cMIPs they name, and the few guarantees beneath those cMIPs that none of them may break. An agreement whose Terms name no cMIP in a socket runs on that socket's default, where this part gives one, and on nothing else.

## 1. Purpose

Agreements gives the acts by which identities, and agreements as parties, bind themselves: Terms, which state who is bound, what words bind them and under which cMIPs, and Statements, which are made within Terms. This part states what each act carries; which cMIP answers each question, through which socket; in whose name an act counts; when Terms are complete; when an agreement is dissolved and when an obligation is met, as the cMIPs its Terms name answer; which acts are disputed, which are a fork, and what resolves one; what a keeper and an anchoring change in a verifier's answer; and the eight tasks. An act of this part is checked by this part, by Money's, Envelopes', Text's and Identity's and by the frame, and by nothing else: of Identity, this part reads which key signs (rule 7), what a rotation keeps, leaves out or disowns (rules 16, 17 and 18), and the sequence every act lies in; of Text, the act the words are, and what a client displays before a signature (rule 6); of Envelopes, the bake Terms may name (Envelopes, §2), the identity of a relay (rule 12) and the sealing of a private act (rule 6); of Money, the form of an amount (Money, §3), the receipt and the invoice end (rules 13 and 15); of the frame, the shape of an act, its sequences, knots, the anchoring and the fork, `for`, the answers, the sockets and the header (the frame, §3 to §7, and Appendix B); of Development, a cMIP's declaration of the tasks it fills and of what it needs. Of what a cMIP answers, this part states only that the answer is given with its ground and plugged in where this part says. Every act of this part reaches a Text act (the frame, §4).

## 2. Definitions

- **Agreement**: what Terms, once complete, and the Statements made within them establish between their parties, under the cMIPs the Terms name. It is named by its root, the act id of its Terms act (the frame, §4, `for`). An agreement has one Terms act: nothing of it is replaced; what its parties change, they change by a new agreement (rule 5.4.1).
- **Terms**: the act (type 0) that begins an agreement: it names the parties, the authors, the words and the cMIPs, and carries the sockets of this part.
- **Statement**: the act (type 1) made within Terms: an assent, a contest, a resolve, or a Statement of a kind a cMIP defines.
- **Party**: whoever the Terms bind, named in `parties` in one of three ways: a signer, an identity named by its identity hash; a **role**, a party unknown when the Terms are made, filled later through its **spot**, the socket of task 22 that says who fills it; or an agreement, by its root.
- **Known party**: a party named in `parties` as a signer or as an agreement, the signer of the Terms among them (rule 5.3.2). **Unknown party**: whoever fills a spot; a **filling** is the act, counting under the spot's cMIP, by which a signer or an agreement fills it, on a **filling's proof**, the acts the filling rests on, an act of its holder's own among them; its **holder** is that signer or agreement. The two are two classes of participant, under two sets of rules (rule 5.11.3); nothing turns one into the other but a new agreement.
- **Author**: a known party that wrote the Terms: the signer of the Terms act, where they carry no `for`, and each party `authors` names (rule 5.2.1).
- **Assent**: a Statement of kind `assent`, by which its signer agrees to the Terms it names; the act that publishes the Terms is its signer's assent (rule 5.2.1).
- **Completion**: the state of Terms every assent of which, as the completion socket's cMIP requires (task 19), is held; nothing counts under Terms before it (rule 5.3.1).
- **Power**: an entry of `powers`: a sort and a socket (task 20), by which the Terms say which acts of that sort count in the agreement's name, and who may make them. **Delegate**: whoever makes an act for an agreement, under a power; **delegating** is what the known parties do by writing a power. A **mandate** is an agreement as a party made so that a delegate acts for it; the core defines nothing of it beyond the power.
- **Ending condition**: the socket of task 21, by which the Terms say what dissolves the agreement; dissolved and not dissolved are the frame's answers of an agreement (the frame, §5), given as rule 5.4 says.
- **Obligation**: what the body's cMIP (task 18) reads in the words as owed under the Terms, to a party or to a filling; met and not met are the frame's answers of an obligation (the frame, §5), given as that cMIP answers and rule 5.4.3 reads.
- **Closing pointer**: an entry of `closing_pointer` in Terms, naming the root of an earlier agreement these Terms say is no longer valid, and that it once existed; the only naming of this part that attempts to dissolve another agreement (rule 5.4.4).
- **Keeper**: a relay (the frame, §7) in the role these Terms give it: the relay the agreement's acts are fetched from, named in `keeper` by the identity of its operator. The **keepers' socket** (task 24) says at how many of the keepers named an act must be. An act is **at the keepers** where it is at as many of them as the socket requires (rule 5.9.3); the condition is read only under Terms that name keepers and no record, since where Terms name a record the record governs and the keepers condition nothing (rule 5.9.5).
- **Record**: what the Terms name in `anchoring`: the record outside MOR that acts of the agreement are anchored to (the frame, §3, Anchoring; task 11). Terms that name a record are **unanchored** until they are themselves anchored to it (rule 5.9.5).
- **Line**: one signer's acts within one agreement, each naming the one before it in `previous` (rule 5.6.1). **Tip**: one of the acts of a fork (the frame, §3): of a line, each act that names the same `previous`, their **shared act**; of a dissolution, each act that would dissolve the agreement where no order is shown between them, or each is shown after the other (rule 5.7.2). **Branch**: a tip and what is **built on** it: of a line, the acts after the shared act that rest on the tip; of a dissolution, the tip and the act that carries it, the assents to Terms that carry a closing pointer among them. A tip is **set aside** where a resolve names another as continuing (rule 5.7.4). An **attempt** to dissolve is an act put to the ending condition (rule 5.4.2(a)).
- **Resolve**: a Statement of kind `resolve`, by which a fork of the agreement is resolved: by the signer of a forked line, or under a power of sort `resolves` (rule 5.7.4).
- **Contest**: a Statement of kind `contest`, or of a kind whose cMIP declares it a contest: a party's signed word against the agreement, shown and changing no answer of this part (rule 5.13.1).
- **Reliance**: a party's naming of an act in a field of an act of its own, `relies_on` among them, `closing_pointer` never (rule 5.8.2); an act so named is one the party's act **rests on** (rule 5.7.6).
- **Settlement**: a receipt (Money) a Statement names in `settlement`: the knot that ties an act of this part to a payment (rule 5.10.1).
- Disputed is the frame's answer (the frame, §5); rule 5.7.7 says of which acts. As anchored, per anchoring and relied on, set aside are the frame's qualifiers; rules 5.9.5 and 5.7.6 say when each is given.

## 3. The data each act carries

### Agreements' conventions

- **Two types.** This part defines Terms, type 0, and the Statement, type 1; no other type, and no number is reused. Each is an everyday act (Identity, §2); each is public or private as its signer chooses (the frame, §3). Bytes that name this part with a type it does not define, or that fall outside the format of the type they name, are not an Agreements act (the frame, §3, Closed formats).
- **No tag of its own.** This part defines no hash and no tag of its own.
- **How the acts of an agreement are tied.** An act of this part MUST NOT carry `objects`: one that does is not an Agreements act. It carries `refs`, `hint`, `for` and `to` as the frame gives them; this part defines no chain. The acts of an agreement are tied by the fields below: a Statement names its Terms in `terms` and its signer's previous act within the agreement in `previous`; Terms name an earlier agreement in `closing_pointer`; any act names what it relied on in `relies_on`; and those namings are knots (the frame, §3). `for` is the frame's common field, at the inside's field 11, in Terms and Statements too (the frame, §4 and §8), and is not in the payload.
- **This part's route to a text** (the frame, §4). Terms reach their Text act by `body`: the Text act that carries the words. A Statement reaches it through the Terms its `terms` names. Terms whose `body` names a held act that is no Text act, and a Statement whose `terms` names a held act that is no Terms act, reach none and are not valid, as the frame says (the frame, §4; rules 5.1.2 and 5.1.4); where the act named is not held, the route is unchecked, as the frame says.

### Kinds of value

Each field holds one kind of value; a field holding another kind is not an Agreements act (the frame, §3, Closed formats), save where this section says that the fault is not one of form: a cMIP, the words or an entry of `relies_on` that is no fingerprint, and a role with no spot socket, are within the bytes and are read by rules 5.1.1, 5.1.3 and 5.11.1.

- **A fingerprint** is `hash`: an act, a Terms act, a Statement, a Text act or a receipt among them, by its act id; the root of an agreement by the act id of its Terms act; the words by the act id of the Text act that carries them; a cMIP or another specification, as Development names every specification; a signer by its identity hash; a unit by the act id of its specification (Money, §2). A verifier cannot tell two kinds of fingerprint apart by their bytes: the field says which it is.
- **An identifier**, of a keeper or of a record, is `hash`. A keeper's identifier is the relay's: its operator's identity (Envelopes, rule 12; the frame, §8), the 32 bytes being the operator's identity hash. *Stated cost:* the identifier cannot tell two relays of one operator apart, so Terms cannot name two relays of one operator as two keepers (Lists, below). A record's identifier is 32 bytes, at field 9: it names the record by its Module and that Module's parameters; how the 32 bytes name them is the anchoring task's (task 11; §6).
- In the bytes of this part, **a socket** is a cMIP and its parameters; a cMIP that takes no parameters is given `null`; an empty socket is the field left out, and the default this part gives the field then applies. The cMIP is named by fingerprint (rule 5.1.1); the bytes admit any value there, so that a socket naming no fingerprint is an Agreements act, and invalid.

```cddl
socket = [ cmip: any, params: any ]   ; exactly two items; cmip: a fingerprint (rule 5.1.1)
```

- **The body** is the words, named by the act id of the Text act that carries them, and the socket of the cMIP that reads them (task 18):

```cddl
body = [ words: any, socket ]   ; words: the Text act's act id, a fingerprint (rule 5.1.1)
```

- **A party** is named in one of three ways, told apart by its first item. **A role** is a closed map holding its spot socket (task 22), optional in the bytes because its lack is invalid, not a fault of form (rule 5.11.1):

```cddl
party = [0, signer: hash]   ; a signer, by identity hash
      / [1, role]           ; a role
      / [2, root: hash]     ; an agreement, by its root

role = {
  ? 2 => socket,    ; spot socket (task 22)
}
; keys 0 and 1 are not written, and never reused
```

- **Authors** are positions in `parties`, counted from 0. **The three words** are `assent`, `contest` and `resolve`, numbered 0, 2 and 3; 1 is not written, and never reused; as a power's sort, 3 reads `resolves`. **A power** is its sort and its rule, the sort told apart by its CBOR major type alone: an unsigned integer is one of the three words; a byte string is the act id of a cMIP that defines a kind (task 23); an array is the pair. **A kind** is one of the three words or a socket whose cMIP is a hash in the bytes. **`previous`** is written as `prev` is (the frame, §3).

```cddl
authors = [+ uint]   ; sorted, each once

power = [ sort: 0 / 2 / 3 / hash / layer-type, rule: socket ]
; 0 assent, 2 contest, 3 resolves; hash: the cMIP of a kind a cMIP defines;
; layer-type: an act type of another layer
; sorts 1 and 4 are not written, and never reused

layer-type = [ spec: hash, type: uint ]   ; exactly two items: that layer's specification; the act type, numbered within it

kind = 0 / 2 / 3 / [ cmip: hash, params: any ]   ; assent, contest, resolve, or a socket (task 23) whose cMIP the bytes require as a hash; kind 1 is not written, and never reused

previous = [] / [hash]   ; [] for none: the signer's first act in this agreement
```

- **The pair**: `spec` is that layer's specification, 32 bytes, and `type` the act type as the act format writes it (the frame, §3, inside field 1). A pair whose `spec` is this part's own name is not an Agreements act: a power over Terms or Statements names one of the four words or a kind's cMIP, never the pair. A held act of another layer is matched against the pair by its own `spec` and `type`, compared byte for byte (rule 5.1.6).
- **An amount** is Money's `amount` (Money, §3).
- **Lists.** A list field holds one or more entries: an empty list is not an Agreements act, save `previous`, which writes none as `[]`. `authors`, `relies_on`, `powers`, `resolves`, `keeper` and `closing_pointer` are sets: their entries in the bytewise lexicographic order of their deterministic encodings, each once; an entry out of order, or twice, is not an Agreements act. `parties` keeps the writer's order, because positions in it are named; the same party twice in it, by the same bytes, is not an Agreements act. One root in both `closing_pointer` and `relies_on` of the same Terms is not an Agreements act.
- Every text string anywhere in an act, a socket's parameters and a Statement's `content` included, is canonical text (the frame, §3, Text in an act).

### Type 0, Terms

Signed with the signing key; adds to the signer's sequence. Its payload is this map, closed (the frame, §3); the fields not listed, 0, 1, 10 and 14 to 18, are not written and never reused, and an act carrying one is not an Agreements act:

```cddl
terms = {
  2 => [+ party],          ; parties
  ? 3 => authors,          ; authors: present where the Terms carry no `for`, absent where they do (rule 5.2.1)
  4 => body,               ; body
  ? 5 => [+ any],          ; relies_on: fingerprints (rule 5.1.3)
  ? 6 => socket,           ; completion (task 19)
  ? 7 => [+ power],        ; powers (task 20)
  ? 8 => [+ hash],         ; keeper
  ? 9 => hash,             ; anchoring: the record's identifier
  ? 11 => hash,            ; bake
  ? 12 => hash,            ; bake_at
  ? 13 => socket,          ; condition (task 21)
  19 => previous,          ; previous: [] on Terms
  ? 20 => socket,          ; the keepers' socket (task 24), only beside key 8
  ? 21 => [+ hash],        ; closing_pointer
  ? 22 => amount,          ; amount (Money, §3)
}
```

| field | required | value | read by |
| --- | --- | --- | --- |
| `parties` | yes | `[+ party]`: each party once; a spot that several fill is one role, filled more than once (rule 5.11.2) | 5.12, 5.3, 5.4, 5.5, 5.11, 5.13; A1 |
| `authors` | where the Terms carry no `for`; not written where they do | `authors`: the parties that wrote the Terms, by position, each a party named as a signer (rule 5.2.1) | 5.2, 5.11 |
| `body` | yes | `body`: the Text act that carries the words, and the socket of the cMIP that reads them (task 18). The act id names an act, not a cMIP, and is no socket | 5.1, 5.8; the text line |
| `relies_on` | where anything else is used | fingerprints of every other piece the Terms use, and of every act they relied on; the words and the body's cMIP, which `body` names, are not among them. An entry that is no fingerprint is not read (rule 5.1.3) | 5.1, 5.7, 5.8; the chain line |
| `closing_pointer` | no | `[+ hash]`: the root of each earlier agreement these Terms say is no longer valid, and that it once existed (rule 5.4.4) | 5.4, 5.8; the chain line |
| `completion` | no | `socket` (task 19): the cMIP that says which assents complete the Terms, and, for Terms carrying `for`, whether they are that agreement's (rule 5.12.1). Empty means, for Terms that carry no `for`, the default of rule 5.3.1 | 5.12, 5.3, 5.11 |
| `powers` | no | `[+ power]` (task 20). A power whose sort is a kind's cMIP is for every Statement whose kind names that cMIP, whatever parameters the kind carries; one whose sort is a pair is for every act of that type made for this agreement. Of two or more powers of one sort, an act counts where the cMIP of any one of them answers valid (rule 5.12.2). A power may name, in its parameters, whether its holder may end it, and how it ends (rule 5.5.3) | 5.5, 5.7, 5.13 |
| `keeper` | no | `[+ hash]`: one keeper or several, each by its identifier; not a socket | 5.3, 5.4, 5.9; A7 |
| the keepers' socket (field 20) | no | `socket`: the cMIP that says at how many of the keepers an act must be (task 24); empty means every keeper named (rule 5.9.3); written only beside `keeper` (field 8) | 5.9; A7 |
| `anchoring` | no | the record this agreement's acts are anchored to, by its identifier: the socket of task 11, at field 9 | 5.4, 5.9; A4 |
| `bake` | no | a hash: the bake these Terms are for (Envelopes, type 0) | a client; 5.8; A5 |
| `bake_at` | exactly where `bake` is present | a hash: the earlier Terms about that bake these Terms relied on (rule 5.8.4). Terms that name the bake itself name it in both fields. What follows from the act it names is Envelopes' | 5.8; the chain line |
| `condition` | no | `socket` (task 21): the ending condition. Empty means the default, the signature of every known party (rule 5.4.2(e)) | 5.4, 5.5, 5.11, 5.7; A3 |
| `amount` | no | an `amount`: the price (rule 5.10.2) | 5.10; A6 |
| `previous` | yes | `previous`: `[]`, a Terms act being its signer's first act within the agreement it begins (rule 5.6.1) | 5.6 |
| `for` | no | the frame's common field, at the inside's field 11: the root of the agreement in whose name these Terms are made, an agreement authoring them (rule 5.12.1) | 5.12; A2 |

No other field is written. Terms whose `previous` is not `[]` are invalid (rule 5.6.1). A `bake_at` without `bake`, a field 20 without field 8, and a `keeper` holding no keeper are not an Agreements act.

### Type 1, Statement

Signed with the signing key; adds to the signer's sequence. Its payload is this map, closed; the fields not listed, 0, 4, 5 and 7, are not written and never reused, and an act carrying one is not an Agreements act:

```cddl
statement = {
  1 => hash,               ; terms
  2 => kind,               ; kind
  ? 3 => any,              ; content: never for kind 0 or 3; optional for kind 2; as the kind says for a socket
  6 => previous,           ; previous
  ? 8 => [+ any],          ; relies_on: fingerprints (rule 5.1.3)
  ? 9 => hash,             ; settlement
  ? 10 => [+ hash],        ; resolves: only for kind 3
  ? 11 => hash,            ; continues: only for kind 3
  ? 12 => uint,            ; role: only for kind 0
}
```

| field | required | value | read by |
| --- | --- | --- | --- |
| `terms` | yes | a hash: the Terms act it is made within | every subsection; the text line; the chain line |
| `kind` | yes | `kind`: `assent`, `contest`, `resolve`, or a socket (task 23) | 5.3, 5.4, 5.5, 5.7, 5.13 |
| `content` | as the kind requires | what is stated, by fingerprint or inline as the kind says; left out for an assent and a resolve, and optional, any value, for a contest | task 23 |
| `role` | in an assent that fills a spot | `uint`: the position, among the parties of the Terms its `terms` names, of the role whose spot it fills (rule 5.11.2); only in an assent | 5.11; A8 |
| `previous` | yes | `previous`: the signer's previous act within this agreement, or `[]` for none (rule 5.6.1) | 5.6, 5.7 |
| `relies_on` | where anything else was relied on | fingerprints of every act, of this agreement or another, that this act relied on and names in no other field; an entry another field also names is read once, as one naming; an entry that is no fingerprint is not read (rule 5.1.3) | 5.7, 5.8; the chain line |
| `settlement` | no | a hash: the receipt this act is tied to (Money) | 5.10; the chain line |
| `resolves` | in a Statement of kind `resolve`, and in no other | `[+ hash]`: the tips of the fork it resolves, each by act id (rule 5.7.4) | 5.7; the chain line |
| `continues` | in a Statement of kind `resolve`, and in no other | a hash: the one entry of `resolves` that continues; one that is not among them is not an Agreements act | 5.7; the chain line |
| `for` | no | the frame's common field, at the inside's field 11: the root of the agreement in whose name this act is made; it names the agreement whose Terms give the power (rule 5.5.1), never a signer (the frame, §4) | 5.12, 5.5, 5.9, 5.7, 5.13; A2 |

No other field is written. A Statement of kind `resolve` carries `terms`, `kind`, `previous`, `resolves` and `continues`, and MAY carry `for`, `relies_on` and `settlement`; one carrying `resolves` or `continues` with another kind, `content` with kind 0 or 3, or `role` with a kind other than 0, is not an Agreements act.

### Not an Agreements act, invalid, or not read

- **Not an Agreements act**: bytes outside the formats above, as Closed formats and this section's Kinds of value say: a type this part does not define; a missing or unknown field number, a retired field number among them; `objects`; a value of another kind, a kind's cMIP that is no hash among them; an empty list other than `previous`; a set out of order or with an entry twice; a party twice in `parties`; `content` on an assent or a resolve; `role` off an assent; `resolves` or `continues` off a resolve; a `continues` not among `resolves`; a pair naming this part; one root in both `closing_pointer` and `relies_on`; `bake_at` without `bake`, the keepers' socket without `keeper`, a `keeper` holding none.
- **Invalid, of this part**: a cMIP in a socket of Terms, or the words, named by anything but a fingerprint (rule 5.1.1); a pair whose `spec` names a held act that is no specification, the powers taken in the order of `powers` (rule 5.1.6); a role with no spot socket (rule 5.11.1); Terms carrying no `for` whose signer is not among the parties they name as signers, or that carry no `authors`, a position in `authors` that names no party, or one not named as a signer, and Terms carrying `for` and `authors` (rule 5.2.1); Terms whose `previous` is not `[]`, and a Statement whose `previous` names a held act that is not its signer's, or not within the same agreement (rule 5.6.1); Terms that do not supply what a cMIP they name declares it needs, or whose socket carries parameters its cMIP does not take, and a Statement whose `kind` socket carries parameters the kind's cMIP does not take (rule 5.9.4), a condition on a record the Terms do not name among them (rule 5.9.6); a `role` that names no position of the Terms' `parties`, or one that is no role (rule 5.11.2); and whatever the frame makes invalid of any act (the frame, §3 and §5). One fault, one rule: a verifier names, with invalid, the first rule above whose check the act fails, in this order, and need look no further. An act whose route reaches no Text act is not valid, as the frame says (the frame, §4).

| step | check | rule |
| --- | --- | --- |
| 1 | a cMIP in a socket of Terms, or the words, named by anything but a fingerprint | rule 5.1.1 |
| 2 | a pair whose `spec` names a held act that is no specification, the powers taken in the order of `powers` | rule 5.1.6 |
| 3 | a role with no spot socket | rule 5.11.1 |
| 4 | Terms carrying no `for` whose signer is not among the parties they name as signers, or that carry no `authors`; a position in `authors` that names no party, or one not named as a signer; Terms carrying `for` and `authors` | rule 5.2.1 |
| 5 | Terms whose `previous` is not `[]`, and a Statement whose `previous` names a held act that is not its signer's, or not within the same agreement | rule 5.6.1 |
| 6 | Terms that do not supply what a cMIP they name declares it needs, or whose socket carries parameters its cMIP does not take; a Statement whose `kind` socket carries parameters the kind's cMIP does not take; a condition on a record the Terms do not name | rule 5.9.4; rule 5.9.6 |
| 7 | a `role` that names no position of the Terms' `parties`, or one that is no role | rule 5.11.2 |
| 8 | whatever the frame makes invalid of any act | the frame, §3 and §5 |

- **Not read**: the words, and anything in them; a socket's parameters, which only the cMIP named reads; a Statement's `content`, which only the kind's cMIP reads; an entry of `relies_on` that is no fingerprint, which the verifier names as unread (rule 5.1.3); a hint. No answer of this part rests on them (the frame, §3, Order; rule 5.1.5).

## 4. The validity rules

Every guarantee below is numbered 5.x.y, under thirteen subsections. Every answer a verifier gives under this part is given under the cMIPs the agreement's Terms name, and names them; where a socket is empty, it says "by default" and names the default this part gives (the frame, §5).

### 5.1 The words, and what the Terms use

5.1.1. Named by fingerprint. The words, every piece in `relies_on`, and every cMIP named anywhere in a Terms act, a role's spot socket among them, MUST be named by fingerprint (Kinds of value). Terms whose `body` names the words, or a socket of which names its cMIP, by anything but a fingerprint are invalid, naming this rule; an entry of `relies_on` that is no fingerprint is read by rule 5.1.3. A kind's socket, in a Statement, names its cMIP as a hash by the bytes, or the Statement is not an Agreements act (Kinds of value).

5.1.2. The words are a Text act. The words of Terms MUST be a Text act, and the Terms MUST name it in `body`; it exists before the Terms that name it (the frame, §4). Terms whose `body` names a held act that is no Text act reach no text and are not valid (the frame, §4): they do not read the words. A Text act invalid under Text's own rules is no Text act here. A verifier MUST read the words through the cMIP of the body's socket (task 18) and in no other way: this part reads no word. The body's cMIP answers, for people, what the words say, and, for this part, the part about obligations: which obligations the Terms hold, "none" being an answer, and for each whether it is met or not met, with its ground; a verifier MUST take that answer and plug it in where rule 5.4.3 says, and one that does not implement the body's cMIP answers unchecked for every obligation, and for the dissolution that rests on them.

5.1.3. What the Terms use, and nothing else. `relies_on` names every other piece the Terms use, and every act they relied on: another agreement's Terms, an act of another layer, a specification published as an act. Anything referred to in another way, in the words or in a socket's parameters, is not part of those Terms, and a verifier MUST NOT read it as part of them. Each naming is a knot and the authors' reliance (rules 5.7.6 and 5.8.2). An entry that is no fingerprint is not read, is no knot, and does not make the Terms invalid; a verifier MUST name each entry it did not read. Where an entry names an act the verifier does not hold, every answer that rests on that act is unchecked, and the Terms are not thereby not valid.

5.1.4. Every act finds its text. Terms reach their Text act by `body`; a Statement reaches it through the Terms its `terms` names (§3, the route). A Statement whose `terms` names a held act that is no Terms act, or whose Terms reach no Text act, reaches none and is not valid (the frame, §4); where an act on the route is not held, the route is unchecked. An assent rests on the Terms its `terms` names (rule 5.7.6) and agrees to the words those Terms' `body` names (rule 5.8.2); a Statement of any kind does likewise. *Client conformance:* what a client displays before an assent is signed is Text's (Text, rule 6).

5.1.5. Words not held. Where the words are not held, every answer that rests on them is unchecked, with a note of what is lacking: the Text act, by its act id. Words that their signer's rotation later left out or disowned (Identity, rule 17) are read by rule 5.7.7 where another party's act rests on them, and are otherwise unchecked for this part, Identity's answer standing. The words change no answer of this part by themselves: what they say of a party, a power, a keeper, a record or an ending counts for this part only where a field of the Terms says it; a condition the words state and no socket names is the body's cMIP's to read. *Client conformance:* a client MUST NOT read a party, a power, a keeper, a record, an ending condition or a price from the words where the field is absent, and MUST display the field absent; whether the words and the fields say the same thing is for tools built above this part, and the header's matching (the frame, Appendix B).

5.1.6. The pair. The pair's `spec` names that layer's specification as Development names every specification (Kinds of value). Where the verifier holds the act the `spec` names and it is no specification, the Terms are invalid, naming the pair; where it does not hold it, the Terms are unchecked as to that power. A power whose sort is a pair is for every held act of another layer whose `spec` and `type` equal the pair's, byte for byte, and that carries `for` naming this agreement (rule 5.5.1); a verifier MUST match by those two fields and by nothing else.

### 5.2 Authors

5.2.1. No Terms are nobody's. The signer of a Terms act is the first author of it, whether or not `authors` lists its position; the act that publishes the Terms is its signer's assent to them, and the signer signs no second assent. Terms carrying no `for` whose signer is not one of the parties they name as signers are invalid. `authors` names each other author by its position in `parties`, each a party named as a signer; Terms whose `authors` names a position that is no party, or a party not named as a signer, are invalid. Each other author assents later, in an act of its own. `authors` MUST name only such parties. Where Terms carry `for`, their author is the agreement they are made for (rule 5.12.1), they carry no `authors`, and Terms that carry both are invalid; whether their signer must be one of their parties, and whose author the signer is, are their completion's cMIP's answer, not this rule's.

### 5.3 The completion, and what an assent counts for

5.3.1. Nothing counts before the completion. Terms are complete where the completion's cMIP answers valid (task 19): every assent it requires is held, and counts in the name it requires. Where the socket is empty and the Terms carry no `for`, the default is an assent in the name of every party named as a signer: the publishing act for the signer of the Terms, and one Statement of kind `assent` naming the Terms for each other signer; a party named as an agreement is not counted by the default, and Terms that carry `for` are not reached by it (rule 5.12.1). Where an assent is lacking, the Terms are not shown complete, naming the assents lacking, and never not valid. Until Terms are complete, a verifier MUST answer not shown, with the same reason, for every question under them but the completion itself: no obligation is met, no spot is filled, no act counts in the agreement's name, and whether the agreement is dissolved is not shown.

5.3.2. What an assent counts for. An assent counts for the Terms it names only while they are complete and not dissolved: before the completion it is one of the assents counted toward it, and after the dissolution it counts for nothing new (rule 5.4.4), as does any act in its signer's own name within the agreement, which is shown, with that reason. An assent carrying no `for` counts in its signer's name; one carrying `for` counts in that agreement's name where rule 5.5.1 says so. The known parties of Terms are the parties `parties` names as signers or as agreements, the signer of the Terms among them, and no one else: an assent that fills a spot does not, by itself, make its signer a known party, whatever the words say, and is read as rule 5.11 says; an identity that signed as a party is a known party, bound as the known parties are, whatever the words call it, and is counted once as such where it also fills a spot. An assent is never taken back by its signer: whether it still counts toward a completion not yet reached is the completion cMIP's (task 19); once Terms are complete, a party leaves them only as their ending condition, or a spot's cMIP for a filling, allows.

### 5.4 The ending condition, and the closing pointer

5.4.1. Nothing is replaced. Terms are never replaced: an agreement has one Terms act, and a verifier MUST NOT read any act as changing the Terms, as a later form of them, or as making one agreement go on as another. What the parties change, they change by a new agreement, whose Terms MAY name the old one in `closing_pointer` (rule 5.4.4). An agreement is dissolved or not dissolved: it has no state between, and no act carries either; a verifier computes it from the acts held under rules 5.4.2 to 5.4.5 and answers with its ground.

5.4.2. The ending condition. The condition's cMIP (task 21) answers valid or not valid of the acts put to it as the acts that would dissolve the agreement, with its ground. (a) What it is given, the attempts: the Statements within the agreement whose kind's cMIP declares that they would dissolve it (task 23), read together, and the Terms of another agreement whose `closing_pointer` names this agreement's root, with the assents to those Terms (rule 5.4.4), each closing pointer one attempt, read alone; each with the signatures counted on it. What is left out: an act not at the keepers (rule 5.9.2), an act of a forked line whose fork is not resolved (rules 5.6.2 and 5.7.1), and an act not anchored where the Terms name a record (rule 5.9.5); the verifier says which it left out, and why; an attempt none of whose acts remain is not put. These rules name no Statement kind that would dissolve an agreement: which kinds do is the kinds' cMIPs' and the condition's. (b) Not written, and never reused. (c) Not valid: the acts given do not meet the condition; a verifier MUST answer not valid, with the cMIP's ground, and MUST name the condition's cMIP; the agreement is not dissolved, as shown, or as anchored where the Terms name a record (rule 5.4.3). (d) Valid: the condition is met, and nothing more is asked of the ending's signatures; which acts meet it, and whose signatures they need, is part of that one answer, the cMIP's and not the verifier's; a cMIP MAY answer valid on what it reads from the record the Terms name, as anchored, with no act of a party (rule 5.9.5). (e) Where the socket is empty, the default: the condition is met where every known party has signed, among the acts of one attempt of (a), an act of its own: a Statement that would dissolve this agreement, or its assent to Terms whose `closing_pointer` names it (rule 5.4.4); each party by its own key or, for a party that is an agreement, by an act counting in its name (rules 5.12.2 and 5.5.1); a verifier answers valid, naming the default, "by default"; where one is lacking, the condition is not shown met, never not valid. (f) Not written, and never reused. (g) Where the cMIP is not implemented, the answer is unchecked. A verifier MUST take the cMIP's valid as the ending condition met and plug it into rule 5.4.3; the ending condition met is not yet dissolved.
*Stated cost:* under the default, one known party gone for good, its signing key lost with no rotation to come, means the agreement can never be dissolved. The core has no act for it; Terms that want another way out name a condition.

5.4.3. No dissolving with an obligation not met. A verifier MUST answer dissolved only where the ending condition is met (rule 5.4.2) and no obligation under the Terms, obligations to and from fillings among them (rule 5.11.5), is not met or disputed as the body's cMIP answers (task 18). Where the ending condition is met and an obligation is not met, the agreement is not dissolved, the obligation named as the ground. Where the ending condition is met and an obligation is disputed (rule 5.7.7), whether the agreement is dissolved is disputed, as shown: the verifier states the ending condition met, with its signatures, and the obligation disputed, with both names, and no more. Where the body's cMIP gives no part about obligations, the dissolution is not shown, naming the cMIP; where an obligation's answer is unchecked, the dissolution is unchecked; where it is not shown, the dissolution is not shown, with the same reason. **Where a dissolution stands**: at the acts of the attempt that meets the ending condition, all of them, and the ground the body's cMIP gives for the last obligation met where that ground is an act; an act is after the dissolution where it is shown after each of them (rule 5.5.3), and otherwise not shown as after, read as rule 5.5.3 says. Where the condition is met from the record alone, with no act of a party, the dissolution stands at the point of the record the condition's cMIP names; where a fork of the dissolution is resolved, at the resolve, from the resolve on (rule 5.7.4). Every answer of absence under this rule, not dissolved among them, is given as shown, naming the acts it rests on and, where the Terms name keepers and no record, how many and which (rule 5.9.3), or as anchored where the Terms name a record (rule 5.9.5). A party owed an obligation stops the dissolving until that obligation is met; a filling whose obligations are met is owed nothing, and is no party to the dissolving.

5.4.4. The closing pointer. Terms whose `closing_pointer` names a root say of that agreement two things and no more: that it is no longer valid, and that it once existed. Their signers, for the named agreement's ending, are the parties the new Terms name as signers or as agreements, never a filling. The pointer counts once the new Terms are complete (rule 5.3.1): a verifier MUST then put those Terms, with the assents to them, to the named agreement's ending condition (rule 5.4.2(a)), and MUST answer the named agreement dissolved where that condition is met by them and rule 5.4.3 allows it, wherever the new Terms are kept: the keepers the named agreement's Terms name are not asked for the new Terms (rule 5.9.2), and a keeper that no longer relays does not stop it: the named agreement's Terms are read from any copy whose act id is the root the pointer names, the bytes being the proof (the frame, §3, Act id), and its other acts as rules 5.9.2 and 5.9.5 say. Otherwise the pointer is shown, and the named agreement stays not dissolved as shown. Once an agreement is dissolved, no act within it counts for anything new, a contest excepted (rule 5.13.1): its spots take no filling (task 22), and an act made for it counts in its name only where made before the dissolution (rule 5.5.3). What the new Terms carry forward of the old agreement, they carry by their own words and fields; the pointer carries nothing, and no act of this part names a root as continued (rule 5.4.1).

5.4.5. Which dissolution is first. Where the Terms name a record, an act that would dissolve the agreement counts only once anchored to it (rule 5.9.5), and two such acts are ordered by the record: the one anchored first dissolves, and the other, shown, counts for nothing; they are no fork. Two anchored at the same point of the record are the record's to order, through its Module; where it cannot, the anchoring task's (task 11). Where the Terms name no record, two such attempts are ordered by knots alone (rule 5.8.3): one, B, is shown after the other, A, where B meets the ending condition only when signatures shown after A's acts are counted, and does not meet it without them; then A dissolves, and B counts for nothing. Where each is so shown after the other, or neither is, they are a fork (rule 5.7.2), and the agreement is not dissolved. Where the order rests on an act the verifier does not hold, it is unchecked (rule 5.8.3).
***Included commentary.*** *Of an identity's end (Identity, §2, End): a party's end dissolves nothing and releases no one. What it is owed stays owed, and what it owes stays not met until met; an agreement with a party gone for good ends only as its condition allows, which is the stated cost under rule 5.4.2.*

### 5.5 In whose name an act counts

5.5.1. Two names, and one answer. An act counts in a signer's name if, and only if, one of these holds. (a) An act carrying no `for`, Terms or Statement, counts in its signer's name, as what it is. (b) An act carrying `for`, of this part or of another layer, counts in the agreement's name where that agreement's Terms are complete and not dissolved (rule 5.4), and a power of those Terms, of the act's sort, answers valid (rule 5.12.2), who may act under a power being that power's cMIP's answer (task 20): a verifier MUST answer valid, naming the cMIP, or not valid, with the reason, and of an act of another layer MUST leave that layer's own answer beside it, marked as that layer's (the frame, §5). Where the Terms give no power of that sort, an act of this part counts only as one of the acts by which the agreement signs by every one of its signers (rule 5.12.2), the agreement not shown to have signed until every one is held, and an act of another layer is not valid, as rule 5.12.2 says. An act carrying `for` counts in the agreement's name and never in its signer's own (rule 5.5.2). (c) An act that would dissolve an agreement of which its signer is a known party, Terms carrying a closing pointer and the assents to them among them (rule 5.4.2(a)), counts in the signer's name as that party's act toward that agreement's ending, and as nothing else, with no power asked. Of two acts of another layer, of one type, made for one agreement, which counts in its name is the power's cMIP's answer; where both count, both are shown, and no rule of this part chooses.

5.5.2. In whose name, and no later delegation. An act carrying no `for` is made in its signer's name only, and MUST NOT later be counted as made for anyone (the frame, §4); an act carrying `for` counts in the agreement's name only as rule 5.5.1 says, and so toward the parties whose assents those Terms carry, as the Terms bind them; never in its signer's own name. A power carried by Terms is given by their known parties and binds the agreement: what a delegate does under it is the agreement's, and the agreement bears it toward its parties, as its Terms bind them (rule 5.12.2). A party cannot later delegate to another within an agreement they are in: no act within the agreement makes one party's act count as another's; a party that wants a delegate is, from the start, a mandate, an agreement as a party (§2; the frame, §4, its stated cost). An assent that fills an unknown party spot gives no power: no power carried by Terms is read as given by a filling's holder, and an act carrying `for` counts toward a filling only as the filling's own Terms bind it (rule 5.11.4). No one acts in a person's name.

5.5.3. A power, against the agreement's end and its own. An act made through the power of a dissolved agreement counts in the agreement's name where it was made before the dissolution; a verifier MUST answer from the order (rule 5.8.3): where the act is shown before the act at which the dissolution stands (rule 5.4.3), it counts, as shown; where it is shown after, it is not valid, with that reason; where nothing shows their order, it is not shown. Where the Terms name a record, the act counts only once anchored to it, and is ordered against the dissolution by the record, as anchored; an act not anchored to it is not shown, as anchored (rule 5.9.5). A power ends as its own cMIP answers, from what the power's parameters say and the acts held (task 20); an act made under a power its cMIP answers ended is not valid, with that reason. Nothing else ends a power: no act of this part withdraws one, and a new agreement carries none over.

### 5.6 A signer's own line

5.6.1. One line per signer, within one agreement. Every act of this part MUST name in `previous` the signer's previous act within the same agreement, or `[]` where this is its first; a line starts afresh in each agreement, whatever that signer made within an agreement its `closing_pointer` names. A Terms act is its signer's first act within the agreement it begins, and carries `[]`; Terms carrying anything else are invalid. A Statement whose `previous` names a held act that is not its signer's, or that is not within the same agreement, is invalid. A verifier that holds a signer's line within an agreement from its first act MUST check that each act names the one before it. Where `previous` names an act the verifier does not hold, the act counts, and the verifier shows that signer's line as unchecked before it; every answer that rests on the order of that signer's acts within the agreement is unchecked.

5.6.2. A fork of the line. Two acts of one signer within one agreement naming the same `previous` are a fork of the signer's line (the frame, §3, Fork): a verifier MUST answer fork for both and for what rests on either, as rule 5.7 says, and MUST NOT choose between them. Where the two acts are assents, neither counts toward the ending condition (rule 5.4.2(a)), nor toward the completion (rule 5.3.1), until that signer's line is resolved, by a resolve in it (rule 5.7.4). An act not at the keepers makes no fork (rule 5.9.2), and an unreachable keeper leaves the question unchecked. Neither a fork of a signer's own line nor a change of the signer's keys releases it from Terms that are complete: a rotation continues the signer's sequences (Identity, rule 18), and what it leaves out or disowns is read by rule 5.7.7.

### 5.7 Forks

5.7.1. A fork is a fork. Where two acts are a fork (rule 5.7.2), neither takes effect until the fork is resolved (rule 5.7.4): a verifier MUST answer fork, naming the tips, for each of them and for every act that rests on either, and the state before them stays, as shown: the Terms not complete, the agreement not dissolved, the line at its last shared act. A verifier MUST NOT choose between the tips by their signers, their keepers, the order in which it fetched them, the position of either in its signer's sequence, or anything but a knot or the record the Terms name (rule 5.8.3).

5.7.2. Which forks. This part knows three kinds of fork. The first is of a signer's own line within an agreement: only one act may follow each act of a line, and two acts of one signer that name the same `previous` are a fork (rule 5.6.2); two acts of one signer within one agreement that each carry `[]` are a fork with no shared act, the Terms act being its signer's one first act. The second is of the dissolution: two acts that would each dissolve the agreement, between which no order is shown, or each of which is shown after the other (rule 5.4.5). The third is of a line of acts of another layer made for the agreement, a payee pointer line among them (Money, rule 4): two such acts that count in the agreement's name (rule 5.5.1) and name the same `previous`, or are two first acts of a numbered line (the frame, §3), are a fork of that line; one that does not count is no tip. Three or more such acts are one fork. An act not at the keepers is no tip (rule 5.9.2); an act not anchored where the Terms name a record is no tip, and two anchored acts the record orders are no fork (rule 5.9.5). Two fillings of one spot are the spot's cMIP's to admit or refuse (rule 5.11.2); an act made for the agreement with no order shown against the dissolution is not shown (rule 5.5.3).

5.7.3. Both tips stop. A verifier MUST show both tips of a fork, and what is built on each, as the fork's. A fork of a signer's line made after the acts that meet the agreement's ending condition does not reach back: it is made after where the tip that competes with that signer's counted act is shown after acts enough for the ending condition; then what those acts decided stands, and the fork is of what came after. Where the fork is not so shown after them, the agreement is not shown as dissolved (rule 5.4.2(a)). A fork of the dissolution leaves the agreement not dissolved (rule 5.4.5).

5.7.4. The resolve. A fork is resolved by a Statement of kind `resolve` within the agreement: it MUST name every tip in `resolves`, MAY name more acts than the tips, and names the one that continues in `continues`. A fork of a signer's line is resolved by such an act of that line, signed by that signer, whose `previous` names the shared act, or by a resolve made for the agreement through a power of sort `resolves` (rule 5.7.5); two tips that each carry `[]` are resolved by a resolve naming both and carrying `[]`. A fork of the dissolution is resolved only through such a power; with no such power, the fork stands, until the agreement is dissolved by attempts that are no fork, or a new agreement made (rule 5.4.4). A fork of a line of another layer made for the agreement is resolved only through such a power; with none, the fork stands, and what that means for the line is its layer's (Money, rule 4). A verifier MUST count a resolve where it is such an act of the signer's, or where the power's cMIP answers valid of it, and answers shown for it, naming this rule; a resolve that is neither is not shown as a resolve, with the reason it fails. Once a fork is resolved, the act `continues` names takes effect from the resolve on, and the other tips are set aside: each changes nothing, and is shown so. After a line's fork is resolved, the signer's next act MAY name as `previous` the resolve or the last act of the continued branch; two acts of the signer that name the one and the other are a fork. Two resolves of one fork that name different acts in `continues`, with no order shown between them, are themselves a fork of the line they stand in, resolved the same way.

5.7.5. A power to resolve. Terms MAY give a power of sort `resolves`; it is for Statements of kind `resolve`, and for no Statement of another kind. Its cMIP answers who may sign a resolve and which of the tips it names is accepted as continuing (task 20); a verifier MUST take that answer and plug it into rule 5.7.4, answering valid, naming the cMIP and the signer, and MUST report the resolve with the power it was made under. A resolve made through a power stands in its signer's own line within the agreement, and counts in the name of the signer whose line forked, as rule 5.5.1(b) says; the ending condition is not asked of it. A power cannot resolve a fork of the assent it rests on: where the Terms that give the power are themselves in a forked line, only that line's signer can resolve it. The power's cMIP never answers about the Terms themselves, and no default fills an empty `powers`: no entry, no power.

5.7.6. What others relied on stands. An act signed by someone who signed none of the acts of a branch whose tip is set aside (§2, Branch), that rests on an act of that branch, stands: it has the effect these rules gave it, or would have given it had that tip stood alone, that is, as if no rival tip had been held, and is shown with the qualifier relied on, set aside (the frame, §5), naming the party and its act; it is not disputed, and nothing of this part settles what follows from the reliance. An act rests on another where it names it by act id in one of its fields (the frame, §3, Knot): `terms`, `for`, `relies_on`, `previous`, `settlement`, `resolves`, `continues`, `bake_at`, or a filling's proof as the spot's cMIP names it, `closing_pointer` never (rule 5.8.2); and an act made within, or for, an agreement whose Terms are of a tip rests on that tip. A party's act rests on nothing it names only in `content` or in the words. A party relies on an act only by an act of its own that rests on it; no other act, and no act of another identity, counts as that party's reliance.

5.7.7. A disputed act. An act made within an agreement, or a payee pointer (Money) to which a receipt named in a Statement's `settlement` (rule 5.10.1), or a receipt's `paid`, was paid, that the rotation of its own signer left out or disowned (Identity, rule 17), and on which another party's act rests (rule 5.7.6), is disputed, as shown: a verifier MUST answer disputed for it and for everything that rests on it, naming both, who disowned, with the rotation, and who relied, with the act, and never one of them as the one at fault (the frame, §5). Identity's answer, not valid, stands beside it, as Identity's. Where no other party's act rests on it, it is not valid, as Identity says, and nothing of this part is disputed by it. An obligation whose payment landed on a pointer its payee disowned is disputed: neither met nor not met. A dispute locks nothing silently: where it stands against the dissolution, rule 5.4.3 names it. How a dispute is settled is the cMIPs' the Terms name; the core settles nothing of it (the frame, §5).

5.7.8. A resolve that resolves nothing. A resolve whose `resolves` names acts that are no fork is an act like any other in its signer's line, answered not shown as a resolve, with the reason "nothing to resolve"; one that fails otherwise is not shown, with the reason it fails (rule 5.7.4); either may itself be a tip. A third act after the shared act of a forked line is a tip of the same fork, not a resolve of it.

5.7.9. A client's duty. *Client conformance:* a client MUST NOT display a tip as resolved, nor an act of a fork as taking effect, where the verifier answers fork; it MUST display the fork, with both tips, and a resolve only where the verifier counts it (rule 5.7.4).

### 5.8 Knots: what an act names, and "shown after"

5.8.1. The fields that knot. Every act id in a field of an act of this part is a knot (the frame, §3): `terms`, `previous`, `relies_on`, `closing_pointer`, `settlement`, `resolves`, `continues`, `bake`, `bake_at`, the words in `body`, `for`, the frame's `prev` and `refs`, and any other. An act that another act of this part is to rest on is named in a field, never in `content` or in the words alone (rule 5.7.6). An act of this part that names an act of another layer, or of another agreement, knots to it the same way; a verifier MUST read every such knot, whatever layer either act belongs to. An agreement's dissolution does not change what these rules read an act made within it before the dissolution as having done.

5.8.2. An act names what it relied on. Naming an act in `relies_on` is the signer's reliance on it: a verifier reads the act named as one the signer depends on (rule 5.7.6), and as relied on, not as no longer valid; `closing_pointer` alone says that. An assent agrees to what the Terms' own bytes hold, the words `body` names among them, and not to what `relies_on` names. A verifier MUST NOT read an act as having relied on an act it does not name. An entry of `relies_on` that another field also names is read once. The acts a filling's proof rests on are read as the filling's holder's reliance. A payment is tied to an agreement by knots alone: the receipt names the invoice in `answers`, the invoice names the act of this part in `serves`, and that act names its Terms (Money, rule 13); so tied, a payment counts toward an obligation once a Statement made within the Terms names its receipt in `settlement` (task 18).

5.8.3. Act B after act A. This part has one reading of "shown after", the frame's (the frame, §3, Order): B is shown after A where the verifier holds a path of knots from B back to A. A verifier answers from knots, and from the record where the Terms name one, these questions and no other: whether an act made for the agreement is shown after the act at which the dissolution stands (rule 5.5.3); which of two acts that would dissolve the agreement is first (rule 5.4.5); whether a fork of a line is after the acts that meet the ending condition (rule 5.7.3); where a payment stands among the agreement's acts (rule 5.10.1); and the order of a signer's own line (rule 5.6.1). An anchoring does not place one act after another: the record orders the acts anchored to it (rule 5.4.5), and knots do the rest. Where neither knots nor the record show an order, the answer is not shown, or fork where rule 5.7.2 says so; a verifier MUST NOT order two acts by a keeper's word, by the position of either in its signer's sequence, or by any record the Terms do not name. Where whether two acts are a fork, or which came first, rests on an act the verifier does not hold, the answer is unchecked (the frame, §3, Held, or not held), and so is everything that rests on it: a missing act never makes a fork, and never resolves one.

5.8.4. Order from naming. Where one act names another, by any field that knots (rule 5.8.1), a verifier MAY give that order as shown, with no keeper and no qualifier: it is what the bytes show. After the ending: an act within the agreement is after the ending where the acts it is shown after are, by themselves, enough for the ending condition to answer valid; it is not shown as after where the acts held, less those shown after it, are not enough; otherwise no order is shown between it and the ending (rule 5.8.3). Terms that name a bake name in `bake_at` the earlier Terms about that bake they relied on: a knot. A verifier MUST answer whether the Terms hold from the baker, as shown: shown where the bake's signer is a known party of the Terms, or where `bake_at` names earlier Terms that hold from the baker, followed back Terms by Terms to ones the baker is a party to; otherwise not shown, naming where the trace stops. It is a trace and no right: Terms that do not hold from the baker are not thereby not valid, a bake makes no claim to the work (Envelopes, §6), and this part confers none. Whoever bakes the same bytes is the baker of their own bake, and this part never picks between bakes.

### 5.9 The keeper, and anchoring

5.9.1. A keeper is a relay. Terms MAY name keepers. The keeper is a relay in the role these Terms give it: the relay the agreement's acts are fetched from, named in `keeper` by its operator's identity (Envelopes, rule 12). The core asks of a keeper what it asks of any relay, that an act may be lodged there, relayed and fetched (the frame, §7), and reads nothing a keeper states that is not signed: a keeper gives no order and vouches for nothing. A keeper keeps no ordered record in this part, and gives no position to an act: order is read from knots and from the record the Terms name, and from nothing a keeper says. A relay that keeps a signed, ordered record of an agreement's acts offers a service above this part, named by a cMIP.
*Stated cost:* an agreement that names keepers and no record, whose keepers can no longer be reached, is one whose answers are unchecked for good: nothing of this part reads an act of it from anywhere else, its Terms for a closing pointer excepted (rule 5.4.4).

5.9.2. An act exists where the Terms say. Where Terms name keepers and no record, an act within the agreement, the Terms included, and an act of another layer made for the agreement, counts for the agreement only where it is at the keepers (rule 5.9.3), as the verifier fetched it: a copy the verifier holds from anywhere else only is evidence a reader may show; it counts for nothing under the Terms, makes no fork, and stops nothing. A verifier that could not reach a keeper the socket requires answers unchecked for every act it would have fetched from it, naming the keeper, and shows beside that answer the copies it holds, as evidence. Where Terms name a record, the keepers they name condition nothing: an act counts as rule 5.9.5 says, and the keepers are where the agreement's acts are lodged and looked for, as any relay is (the frame, §7). The Terms of another agreement that carry a closing pointer are read by rule 5.4.4, at their own keepers, and the Terms of the agreement that pointer names are read, for that rule's purpose, from any copy whose act id is their root (rule 5.4.4).

5.9.3. How many keepers. The keepers' socket (task 24) answers whether an act is at enough of the keepers named, a count or a set, never an order; a verifier MUST take that answer for each act it fetches. Where the socket is empty, the default is every keeper named. An act that is at none of the keepers named is not shown at the keepers; an act that is at some of several but not at enough is not valid at the keepers, and the verifier names the keepers that do not hold it. A keeper's answer is needed for an act where, without it, the act is not at enough of the keepers; for an answer of absence, dissolved among them, where the keepers reached are fewer than the count the socket gives, so that a keeper not reached could alone hold an act that counts: then the answer is unchecked, naming that keeper. Where the keepers reached meet the count, the absence is answered as shown, naming the keepers reached and the ones not. Every answer under Terms that name keepers and no record names how many keepers it rests on, and which: three keepers that show no act that would dissolve the agreement give an answer of not dissolved as shown that rests on three, and one keeper an answer that rests on one; neither proves that nothing came after.
*Stated cost:* Terms that name one single keeper and no record become, the day that keeper stops relaying, an agreement none of whose acts can be shown, for good; where anything was owed under them, fillings' obligations among it, it can no longer be shown met, and they can never be dissolved; where nothing was owed, they are left by new Terms every known party assents to (rule 5.4.4). *Client conformance:* a client MUST warn, before Terms are signed that name keepers and no record, that the keepers are the gate for every act that counts, that a keeper that stops cannot be replaced, and that a second keeper costs nothing.

5.9.4. What a cMIP needs. A cMIP a socket of the Terms names declares what it needs, as every cMIP does (Development, §3, field 14): a keeper, a record, a part of the words; the need may depend on the socket's parameters. Where the Terms do not supply it, naming no keeper or no record where the cMIP needs one, the Terms are invalid, naming the need and the cMIP; where the cMIP a Statement's `kind` names needs what the Terms do not supply, the kind's answer is not shown, naming the need (task 23). Where the verifier does not hold the cMIP's declaration, the question is unchecked. Terms whose socket carries parameters the cMIP named does not take are invalid, as that cMIP answers from the Terms' bytes and its own specification (the frame, §6), and so is a Statement whose `kind` socket carries parameters the kind's cMIP does not take; where the verifier does not implement it, unchecked. A cMIP the Terms plug in MUST NOT lean on a record the Terms do not name: a verifier MUST set aside an answer given against another record and answer unchecked for the question, naming the cMIP (rule 5.9.6).

5.9.5. Anchoring. Where Terms name a record, a verifier MUST count an act under them only once that act is anchored to it, as the anchoring task answers (task 11). Anchored to a record, in this part, means that the anchoring task answers that the act is in that record, at a point of it; an act that names an anchoring (the frame, §3) is not anchored to the record until the task so answers of it. Until the Terms themselves are anchored, they are unanchored: a verifier MUST count nothing under them and answer not shown, as anchored, with the reason "not yet anchored", an obligation under them among it. An act made under unanchored Terms counts from the later of its own anchoring and theirs. A filling is read under the anchoring of its own Terms, those its proof names (rule 5.11.5). Where the anchoring task gives no answer, or two that contradict each other, the question is unchecked. An act is anchored as the task answers from the record as the verifier now holds it: where that record no longer carries the act, the act is unanchored from then, and every answer that rested on its anchoring is read again; at what depth of its record a Module answers anchored is the Module's, and its stated cost. A reader that anchors acts to a record of its own gives what it reads there only as that reader's, named so, and never as the agreement's. Every reader of the agreement uses the record the Terms name, and no other: an answer that rests on the record is given as anchored, in place of as shown (the frame, §5). Where an answer rests on acts under two agreements whose Terms name different records, or on an act anchored to a record the Terms it is read under do not name, it would differ under another record: a verifier MUST give it per anchoring, each record named (the frame, §5), and MUST NOT order one record's point against another's. Where Terms name both keepers and a record, the record governs: an anchored act counts from any copy whose act id the record commits to, the bytes being the proof (the frame, §3, Act id), and the keepers condition nothing (rule 5.9.2). A Statement that carries an act's anchoring is read by the anchoring task (task 11) and is not an act this rule counts. Any act can be anchored (the frame, §3); only an act under Terms that name a record is read by this rule.
*Stated cost:* under Terms that name a record, nothing counts before it is anchored; the parties choose that wait.

5.9.6. No stated record, no condition on one. Where the Terms name no record, nothing of this part is anchored, and no condition that would read a record can be met: a condition that leans on a record the Terms do not name, or on another record than the one they name, is refused, not answered: where the bytes show it, in the cMIP's declaration or the socket's parameters, the Terms are invalid (rule 5.9.4); where only the answer shows it, the answer is set aside and the question unchecked (rule 5.9.4). Terms anchored late are unanchored, not refused: a record named and not yet reached leaves every answer not shown, never not valid (rule 5.9.5).

### 5.10 The settlement, and the price

5.10.1. The settlement is a knot. A Statement MAY name in `settlement` the receipt it is tied to (Money, §2), and nothing more: whether that receipt settles an invoice is Money's answer (Money, rule 15), and whether what it paid meets an obligation is the body's cMIP's (task 18), from Money's answers. This part computes nothing of money and moves none. A Statement whose `settlement` names a held act that is no receipt is not valid; where the receipt is not held, every answer that rests on it is unchecked. A payment takes its place in the order of the agreement's acts through the Statement that names its receipt, and through nothing the receipt itself carries: as anchored where the Terms name a record, and otherwise ordered against the agreement's other acts by knots (rule 5.8.3); a payment the agreement makes is placed the same way. `settlement` names no invoice and no invoice end: the invoice a receipt answers, and the invoice end that closes it, are read through the receipt, by Money's own knots (Money, rules 13 and 14).

5.10.2. The price is a statement of the Terms. Terms MAY carry `amount`: the price, in Money's form, one per Terms; it is held once, in the Terms, and a verifier compares it with nothing. For how it is settled, the price points to Money's sockets (Money, §5). Any other act that carries an amount, an invoice serving the Terms or an assent to them among them, counts in the agreement's name only where the cMIP that act is checked under answers it equal; an invoice asks what it asks (Money, rule 8). Whether what was paid meets the price is the body's cMIP's (task 18), which MAY answer met from a valid receipt that meets the amount, with no invoice end, and states that cost where it waits for the invoice end. Anything of money beyond the price, shares, parts and what follows a payment, is in the words and the cMIPs, and no field of this part holds it.

### 5.11 Spots, and the unknown party

5.11.1. A role has a spot. A role is a party whose identity is unknown when the Terms are made; a role MUST name its spot socket (task 22), which says who fills it, by which proof, and whether it still takes new identities, and names its cMIP by fingerprint (rule 5.1.1); its parameters are read by that cMIP alone. A role whose map holds no spot socket is invalid: the Terms count for nothing. A verifier that does not implement the spot's cMIP answers unchecked for every filling of it.

5.11.2. A filling. A spot is filled where the spot's cMIP names a signer, or an agreement by its root, as filling it, on the strength of a proof: the acts the filling rests on, an act of its holder's own among them, the cMIP naming which (task 22). An assent that fills a spot names the role's position in `role`; a `role` that names no position of the Terms' `parties`, or a position that is no role, is invalid. A filling is read from the Terms its proof names (rule 5.11.5). A verifier MUST take the cMIP's answer: whether the spot holds one filling or many, whether it admits an agreement, and whether it still takes new identities; an act the cMIP answers not valid as a filling is not valid, with its ground; a dissolved agreement's spots take none (rule 5.4.4). A filling with no order shown against the acts that would dissolve the agreement is read as a filling, as shown.

5.11.3. Two classes. The known parties write the Terms, sign them, give powers and are bound by what they signed, their ending condition among it. Each signer or agreement that fills a spot is a party in it from then on, the unknown party, and filling it counts in no other party's name: the holder is no known party (rule 5.3.2), is bound by the Terms its proof names, as the spot's cMIP sets them up in its parameters, and leaves only as the spot's cMIP allows. The two are two classes, under these rules and under rules 5.11.4 and 5.11.5, and nothing turns one into the other but a new agreement.

5.11.4. Nothing that follows reaches a filling. No act within the agreement, no power the Terms carry, no act carrying `for`, no new agreement, no closing pointer, no dissolving act and no fork reaches a filling's standing, its spot or what it earned: such an act changes nothing of the filling, and is shown so beside it; a filling gives no power (rule 5.5.2); and what a filling earned changes only by an act of its holder's own. The holder has no say in the dissolution, and the dissolution takes nothing from it (rule 5.4.3): a verifier MUST NOT read any ending condition's answer as reaching a filling. Where a keeper the filling's Terms name cannot be reached, the filling is unchecked, the copies held shown as evidence (rule 5.9.2).

5.11.5. What a filling has. A filling has exactly what the Terms its proof names give it, as the spot's cMIP sets them up: what the Terms owe the filling, and what the filling owes, are obligations (task 18), met or not met as the body's cMIP answers, as anchored to the record its Terms name, or not shown where those Terms are unanchored (rule 5.9.5). A filling whose proof names Terms other than those it is made within is not valid. Nothing changes what a filling has except an assent its holder signs in their own name to Terms of a new agreement; a verifier MUST name, with each filling, the Terms its proof names, and each such later act. While an obligation to a filling is not met, the agreement is not dissolved (rule 5.4.3); once there has been at least one obligation to or from a filling and every one of them is met, the filling's tie to the agreement is at an end: it counts for nothing new, and its holder's standing to contest ends with it (rule 5.13.1). A spot opens new obligations with each filling it takes, until the spot's cMIP answers that it takes no more. Where no copy of an act of the proof is held, the filling is unchecked; no client duty is written for keeping a filling's proof.

### 5.12 An agreement as a party

5.12.1. An agreement is a party wherever a party can be. An agreement is named as a party by its root. Terms MAY name it in `parties`; it fills a spot where the spot's cMIP admits an agreement (task 22); and it authors Terms, by Terms that carry `for` naming it. An agreement signs nothing: every act of an agreement is an act made for it, and a verifier MUST read its assent, its filling, its contest and its Terms as acts carrying `for`, counting as rule 5.5 says. Terms that carry `for` are made in that agreement's name, their author being that agreement; whether they are that agreement's Terms is answered by the cMIP in their own `completion` socket (task 19), which reads what the authoring agreement's Terms give; where that socket is empty, nothing answers, and the Terms are not shown as that agreement's. A verifier reads an act made for an agreement one level: it answers from the Terms the root names, and from no other act (the frame, §4); where a party of those Terms is itself an agreement, the verifier MUST NOT read that agreement's Terms in turn, nor the Terms of any agreement the act's signer may act through. What a cMIP itself reads among the acts held, other agreements' Terms among them, is its own.

5.12.2. How an agreement signs. An agreement x signs through a power: an act carrying `for` naming x counts in x's name where a power of x's own Terms, of the act's sort, answers valid (rule 5.5.1). A verifier MUST read the Terms whose act id the root is, find among their `powers` those whose sort is the act's kind or type, and take the answer of their cMIPs (task 20): valid, naming the cMIP, where any one of them answers valid; not valid, naming the cMIP or cMIPs, where none does. Where x's Terms give no power of that sort, x signs an act of this part by every one of its signers: one act by each party x's Terms name as a signer, each carrying `for` naming x. A party x names as an agreement is not one of them, and neither are that agreement's signers: these rules MUST NOT be read as making x's signing need the signature of anyone inside an agreement x names. One signing: the acts of x's signers are one signing where their payloads hold the same bytes at fields 1, 2, 3, 9, 10, 11 and 12 and their `for` is the same, and not otherwise. Until every one is held, x is not shown as having signed, and an act of another layer made for x, with no power for its type, is not valid, naming the Terms, with the reason "these Terms give no power for an act of this type". A verifier that does not hold the Terms the root names answers unchecked; one that holds them and does not implement the power's cMIP answers unchecked, naming it (the frame, §5). What an act so made binds is the agreement: a party of the agreement is bound by it as the agreement's Terms bind that party, and the delegate who signed it is bound by nothing of this part for it. Only agreements are acted for (the frame, §4).

#### An agreement has no vault, no routing declaration and no rotation

An agreement has no vault, no routing declaration and no rotation (Identity, Money): it holds no key. Where money owed to an agreement lands is what its Terms and their cMIPs say, through the acts made for it; the core specifies no single way, and Money reads an agreement as payee through those acts (Money, rule 4).

### 5.13 The contest

5.13.1. Standing, and nothing more. A Statement of kind `contest`, or of a kind whose cMIP declares it a contest (task 23), is made within any agreement, whether the agreement is dissolved or not, and is shown. It counts as an act of the agreement only from one with standing in it: a known party, by its own key or by an act counting in its name where the party is an agreement (rule 5.5.1); or a filling's holder whose filling counts and none of whose own obligations under it the body's cMIP answers not met (task 18); a holder whose tie to the agreement is at an end has no standing (rule 5.11.5); where the verifier does not implement the spot's or the body's cMIP, the standing is unchecked. For a contest from anyone else, a verifier answers not shown for it as an act of the agreement, naming this rule; the contest is shown. A contest that counts is shown, with its signer; it changes no answer of this part, locks nothing, and dissolves nothing. Its effect, whom it reaches and how it is settled are the kind's cMIP's, or a power's of sort `contest`, as the Terms name them.

## 5. The tasks

Each task below is asked through the socket its row names, in Terms or in a Statement; task 11 through `anchoring`, which names the record and not a cMIP (the frame, §6). Each cMIP answers in the frame's words with its ground (the frame, §6), and the same output for the same inputs, for anyone; a verifier that does not implement the cMIP named answers unchecked for the task's question. A cMIP declares what it needs (Development; rule 5.9.4), and may fill several of these sockets, asked each apart.

| task | asked through | its one question | accepts | produces |
| --- | --- | --- | --- | --- |
| 11, Anchoring | Terms, `anchoring`: the record, by its identifier, which names the Module that reads it and that Module's parameters; the anchoring cMIP is the one the Module works under (the frame, §6) | Is this act anchored to the record the Terms name, and at which point of it? | an act, by its act id; the record the Terms name, through its Module; what the cMIP holds as the act's anchoring (§6) | whether the act is anchored to the record, and the point of the record at which it is, as anchored; the order of two anchored acts by that record, and of two at one point where the record's Module cannot order them (rule 5.4.5). How an act is anchored, and how a verifier holds the proof, is this cMIP's (§6) |
| 18, Body | Terms, `body`: the socket beside the words | What do these words say? | the Text act `body` names (rule 5.1.2); for its parts about fillings, task 22's answers, and the answers of this part's other tasks on the acts its parts rest on, as the verifier holds them; it may ask, from the acts held, whether another agreement's ending condition is met, or whether it is dissolved (rule 5.4.3); Money's answers on the receipts Statements made within these Terms name in `settlement`, and on the invoices those receipts answer and the invoice ends that close them, read through the receipt (rule 5.10.1); the record the Terms name, through task 11, and the point of it the verifier has read | a reading for people, which MAY be the words themselves where the cMIP reads its parameters alone, and the parts for machines that other cMIPs and these rules read: in every case the part about obligations, which a body's cMIP MUST give, "none" being an answer, and, for each obligation, met or not met, with its ground, as anchored where the Terms name a record, or not shown where the Terms are unanchored (rule 5.9.5); where Money settles an obligation by an invoice end, the ground is the Statement naming the receipt, as anchored where the Terms name a record, and otherwise that Statement ordered by knots (rules 5.10.1 and 5.8.3), or else unchecked; met MAY be answered from a valid receipt that meets the amount, with no invoice end, and a cMIP that waits for the invoice end states that cost; the payer is the identity, or the agreement by its root, that the invoice names in `payer` (Money, §2 and rule 12), and where Money answers the purpose not shown, met is not shown from that receipt; one payment answering several invoices is this task's (Money, rule 13); and, as a socket's cMIP may of any act that names it (the frame, §5, valid), not valid of the Terms that name it, with its ground. A cMIP that reads parts names them in its own parameters; the core gives no form (§6) |
| 19, Completion | Terms, `completion` | Are the assents that complete these Terms present? | the Terms that name it, and the Statements within them; it may ask whether an assent in a given name counts (rules 5.12.2 and 5.3.2) | yes or no, and which assents it requires (rule 5.3.1); for Terms carrying `for`, whether they are that agreement's, whether their signer must be one of their parties, and whose author the signer is (rules 5.12.1 and 5.2.1). Empty: for Terms that carry no `for`, the default of rule 5.3.1; for Terms carrying `for`, nothing, and the Terms are not shown as that agreement's |
| 20, Power | Terms, each entry of `powers` | Does this act, of the sort this power names, count in the agreement's name: was it made by those who may? | the Terms that give the power; the act asked about, a Statement of that kind or an act of that type made for the agreement, and the acts its fields name; for sort `resolves`, the fork's tips; the power's parameters, which say whether and how the power ends (rule 5.5.3); it may read the acts held, other agreements' Terms among them, and may ask whether an assent in a given name counts | yes or no, and whether the power has ended. For sort `resolves`: who may sign the resolve, and which tip continues (rule 5.7.5). It never answers about the Terms themselves. No entry: no power |
| 21, Ending condition | Terms, `condition` | Do these acts meet the ending condition? | the Terms that name it, and the acts that would dissolve the agreement, with the signatures counted on them (rule 5.4.2(a)); the record the Terms name, through task 11; it may ask whether another agreement's ending condition is met, or whether it is dissolved | valid or not valid, with its ground: an act, or what it read from the record, as anchored; which acts meet it and whose signatures they need is part of that one answer (rule 5.4.2(d)). Empty: the default, every known party (rule 5.4.2(e)) |
| 22, Spot | Terms, the socket of each role in `parties` | Who fills this spot, by which proof, and on whose word; and does it still take new identities? | the role, by its socket's parameters, as the Terms its proof names state it (rule 5.11.2); the assents whose `role` names it, and the other acts of a would-be holder; the answers of the ending condition and of the completion | each filling: the signer, or the agreement by its root, that fills it, its proof (the acts it rests on, an act of its holder's own among them), and the Terms that proof names (rule 5.11.5); or none; whether the spot holds one filling or many; whether it admits an agreement; whether it still takes new identities, and why; a dissolved agreement's spots take none (rule 5.4.4) |
| 23, Kind | Statement, `kind`, where it is a socket | What does a Statement of this kind state, and which cMIPs read it? | the kind's cMIP, by fingerprint, the Statement's `content`, and the acts its fields name | the meaning of `content`, and how cMIPs may read it; among them, whether a Statement of this kind would dissolve the agreement it is made within (rule 5.4.2(a)), and whether it is a contest (rule 5.13.1). Acts it relies on are named in a field (rule 5.8.1), never in `content` alone. Where the Terms the Statement is made within do not supply what the cMIP needs, the answer is not shown, naming the need (rule 5.9.4) |
| 24, Keepers | Terms, the keepers' socket beside `keeper`; asked only under Terms that name keepers and no record (rule 5.9.2) | Is this act at enough of the keepers named? | what the keepers named hold, for the act asked about, as the verifier fetched it | yes or no: whether the act is at enough of them, a count or a set, never an order (rule 5.9.3). Empty: every keeper named |

## 6. Open technical parameters

- **The fingerprint of this part**: `AGREEMENTS` (the frame, §8); an act of this part names it at field 0 of the inside.
- **The fields of this part** are those the two maps of §3 write; `anchoring` is field 9, and `for` is the inside's field 11 (the frame, §8). The retired field numbers are named there and never reused.
- **How Terms name their record** (`anchoring`; rule 5.9.5): how the 32 bytes of field 9 name a record's Module and that Module's parameters: the anchoring task's (task 11).
- **The anchoring cMIP's proof**: how an act is anchored, and how a verifier holds the proof (rules 5.9.5 and 5.5.3): the anchoring cMIP's (task 11; the frame, §8). The core defines no act for it: the Statement kind that carries it is the anchoring cMIP's to define (task 23), the proof standing beside the act as the frame's §3 says.
- **How a cMIP declares what it needs** (rule 5.9.4): field 14 of its specification (Development); **how a cMIP names a part** of the words (task 18): in its own parameters; the core gives no form.
- **The pair's `spec`** (Kinds of value; rule 5.1.6): a fingerprint, a chapter's name or a specification's act id, as Development names specifications. The vectors' stand-ins for it are spec hashes, labelled so, until the one re-signing. *Stated cost:* until then, rule 5.1.6 finds no held act in real use, and every pair is unchecked as to it.
- **No bound of this part.** This part sets no bound on the number of parties, powers, keepers or entries of a list, or on the length of a socket's parameters or of `content`; the frame sets none on an act (the frame, §3, No length bound), and what a keeper sets is its own.

## 7. The answers of this part

The answers of the frame (the frame, §5), as this part gives them.

| answer | of what | rule |
| --- | --- | --- |
| invalid | as the list of §3 says, in its order | §3 |
| invalid | a cMIP or the words not named by fingerprint | rule 5.1.1 |
| invalid | a pair naming a held act that is no specification | rule 5.1.6 |
| invalid | a role with no spot socket | rule 5.11.1 |
| invalid | a signer or an author that is no signer-party | rule 5.2.1 |
| invalid | `previous` wrong on Terms or on a Statement | rule 5.6.1 |
| invalid | Terms that do not supply what a cMIP they name needs, or whose socket carries parameters its cMIP does not take; a Statement whose `kind` socket carries parameters the kind's cMIP does not take; Terms whose condition leans on another record by its bytes | rules 5.9.4 and 5.9.6 |
| invalid | a `role` naming no role | rule 5.11.2 |
| not valid | an act whose route reaches no Text act through a held act of the wrong kind | the frame, §4; rules 5.1.2 and 5.1.4 |
| not valid | an act carrying `for` for which the agreement's Terms give no power of its sort, or whose power's cMIP answers not valid | rules 5.12.2 and 5.5.1 |
| not valid | an act made for an agreement shown after its dissolution, or under a power its cMIP answers ended | rule 5.5.3 |
| not valid | an act at some but not enough of the keepers | rule 5.9.3 |
| not valid | a Statement whose `settlement` names a held act that is no receipt | rule 5.10.1 |
| not valid | a filling whose proof names other Terms | rule 5.11.5 |
| not valid | an act the spot's cMIP answers not valid as a filling | rule 5.11.2 |
| not valid | an act left out or disowned on which no other party's act rests | rule 5.7.7; Identity, rule 17 |
| unchecked | a private act not opened | the frame, §3, Public and private |
| unchecked | the Terms a root names, not held | rule 5.12.2 |
| unchecked | a cMIP a socket names, not implemented, or its declaration not held | rules 5.12.2, 5.1.2, 5.4.2(g), 5.9.4, 5.11.1, 5.13.1 and the frame, §5 |
| unchecked | the words, a `previous`, an entry of `relies_on`, a receipt, an act of a filling's proof, or any act an answer rests on, not held | rules 5.1.3, 5.1.5, 5.1.6, 5.6.1, 5.10.1, 5.11.5 and 5.8.3 |
| unchecked | a keeper that could not be reached | rules 5.9.2 and 5.11.4 |
| unchecked | an obligation whose answer is unchecked, and the dissolution with it | rule 5.4.3 |
| unchecked | the anchoring task's silence or two answers that contradict | rule 5.9.5 |
| unchecked | a cMIP's answer given against a record the Terms do not name | rule 5.9.4 |
| not shown | an agreement not yet shown to have signed | rule 5.12.2 |
| not shown | Terms carrying `for` whose completion socket is empty | rule 5.12.1 |
| not shown | Terms not complete, naming the assents lacking | rule 5.3.1 |
| not shown | the ending condition where a signature is lacking under the default | rule 5.4.2(e) |
| not shown | the dissolution where the body's cMIP gives no part about obligations | rule 5.4.3 |
| not shown | an act made for the agreement with no order shown against the dissolution | rule 5.5.3 |
| not shown | unanchored Terms, and everything under them | rule 5.9.5 |
| not shown | an act at none of the keepers | rule 5.9.3 |
| not shown | a kind's answer where the Terms do not supply what its cMIP needs | rule 5.9.4 |
| not shown | a resolve with nothing to resolve, or that fails otherwise, and one that no one may make | rules 5.7.4 and 5.7.8 |
| not shown | a line fork not shown after the ending, as to the dissolution | rule 5.7.3 |
| not shown | a contest without standing, as an act of the agreement | rule 5.13.1 |
| not shown | the order of two acts that no knot and no record gives | rule 5.8.3 |
| not shown | Terms that do not hold from the baker, naming where the trace stops | rule 5.8.4 |
| shown | `for`, naming the agreement | the frame, §4 |
| shown | an act of another layer made for the agreement, beside that layer's answer | rule 5.5.1 |
| shown | a closing pointer that does not dissolve | rule 5.4.4 |
| shown | an act in its signer's own name within a dissolved agreement, which counts for nothing new | rule 5.3.2 |
| shown | a copy held from elsewhere than the keepers, as evidence | rule 5.9.2 |
| shown | a filling as shown | rule 5.11.2 |
| shown | an act that would reach a filling and does not | rule 5.11.4 |
| shown | the tips of a fork and what is built on them | rule 5.7.3 |
| shown | a tip set aside, and a resolve that counts | rule 5.7.4 |
| shown | a contest, with or without standing | rule 5.13.1 |
| shown | an order from naming, with no qualifier | rule 5.8.4 |
| shown | whether Terms hold from the baker | rule 5.8.4 |
| fork | as rule 5.7.2 says | rule 5.7.2 |
| disputed | as rule 5.7.7 says, and the dissolution where rule 5.4.3 says | rules 5.7.7 and 5.4.3 |
| dissolved and not dissolved | as rule 5.4 says | rule 5.4 |
| met and not met | as the body's cMIP answers, read by rules 5.4.3 and 5.11.5 | rules 5.4.3 and 5.11.5 |
| as shown | every answer of absence, naming the keepers it rests on | rules 5.4.3 and 5.9.3 |
| as anchored | every answer that rests on the record the Terms name, "not yet anchored" among them | rule 5.9.5 |
| per anchoring | as rule 5.9.5 says | rule 5.9.5 |
| relied on, set aside | as rule 5.7.6 says | rule 5.7.6 |

## 8. Header lines

- **The kind line of this part** (the frame, Appendix B): an act of this part is written `Agreements, ` and its type's name, `Terms` or `Statement`; a Statement adds `, ` and its kind, in the format's own word: `assent`, `contest`, `resolve`, or the `mspec` of the kind's cMIP and the kind's name, or `kind` and its number where the cMIP gives no name.
- **This part's chain line.** The fields of this part written in the common line `chain` (the frame, Appendix B), each as the field's name, a space and the `mact`, entries separated by `; `: `closing_pointer` and `relies_on` on Terms, `bake_at` where present; `terms`, `relies_on`, `settlement`, `resolves` and `continues` on a Statement. The line tells `closing_pointer`, which says "no longer valid", apart from every other field, which says "relied on" (the frame, Appendix B). `previous` is the signer's own line within the agreement and is not written there; `body` is the text line's route; `bake` has its own line (A5).
- **Matching this part's lines** (the frame, Appendix B). The lines of this part are compared as the frame says, with one addition: an A8 of an assent is compared with the entry of the A1 of its Terms at the position it names, and matches only where that entry is a `spot`. The verifier's answers a client displays beside the lines (A2, A3, A4) are never written in a header.

The lines this part adds to the template (the frame, Appendix B), after the common lines, in this order:

| line | name | translates | kind | carried | form |
| --- | --- | --- | --- | --- | --- |
| A1 | `parties` | Terms, `parties` | statement: the list, in its order, with pointers inside | always on Terms | for each party, `party` and its position, a comma, a space, then one of: `signer` and its `mid`; `spot`, a space, `under`, a space and the `mspec` of the cMIP of its spot, what the spot asks being that cMIP's parameters (task 22), displayed through the cMIP's own lines (Development); or `agreement` and its root, `mact` |
| A2 | `for` | the frame's common field, at the inside's field 11, of every act of the four layers that carries it: the common line `for` (the frame, Appendix B), in this form | pointer: the agreement in whose name the act claims to count | wherever `for` is present | `agreement` and its root, `mact`: the agreement the act is made for. It states the claim only, never a person and never `you` of its signer, in whose own name the act is not made. Its power is read from that agreement's own Terms, which the root names (rule 5.12.2): no second fingerprint. Beside it the client displays the verifier's answer, never written in a header: of an act of this part, valid, naming the cMIP of the power's socket (task 20), or not valid (rule 5.5.1); of an act of another layer, that layer's answer, shown, naming the agreement, and this part's answer, valid naming the cMIP, or not valid, and, where the Terms give no power for an act of that type, not valid naming those Terms, with the reason "these Terms give no power for an act of this type" (rules 5.12.2 and 5.5.1): two answers, each marked as its layer's, never one |
| A3 | `ending` | Terms, `condition` | statement, with a pointer: the cMIP | always on Terms | `conditions exist under` and the cMIP's `mspec`; or `empty`, written only where the socket holds no cMIP. Never what the conditions are. A client MAY label `empty` with the default, marked "by default", beside the line; a default a cMIP gives itself is never so labelled. Dissolved, not dissolved or disputed, with its ground (for disputed, both names, as rule 5.7.7 says), where a dissolution stands (rule 5.4.3), and met or not met of each obligation (task 18), are the verifier's answers (rule 5.4), which a client MAY display beside the line in those words and never writes in a header |
| A4 | `anchoring` | Terms, `anchoring` | pointer: the record the Terms name (task 11) | always on Terms | the record, by its identifier, in the form the anchoring task fixes (§6); `none` where `anchoring` is absent. That an act under the Terms, an act that would dissolve the agreement among them, counts only once anchored to it (rules 5.4.5 and 5.9.5) is an answer of the verifier, never a line |
| A5 | `bake` | Terms, `bake` | pointer: the bake the Terms are for | wherever present | `mact` |
| A6 | `amount` | Terms, `amount` (rule 5.10.2), one per Terms; Money's invoice and receipt, `amount` (Money, M4) | statement: on Terms, the price; on Money's acts, the amount | wherever present | Money's amount: its value in the unit's smallest part, a space, then the unit's `mact`. On a receipt the line is displayed, not compared (Money, M4) |
| A7 | `keepers` | Terms, `keeper`, and the keepers' socket beside it (task 24) | pointers: each keeper, and the cMIP | always on Terms | each keeper's identifier, `mid`, separated by `; `; then `; at how many: under` and the cMIP's `mspec`, or `; at how many: empty`; `none` alone where `keeper` is absent, the keepers' socket being then absent too. The number is in the cMIP's parameters, displayed through the cMIP's own lines (Development) |
| A8 | `role` | Statement, `role` | value | wherever present | `party` and the position of the role whose spot the assent fills, among the parties of the Terms its `terms` names, counted from 1 (the frame, Appendix B) |

Each cMIP a socket of this part names is written as the frame says (the frame, Appendix B), by its fingerprint with the tasks it fills. Beyond the frame's list, no line translates `authors`, `completion`, `powers`, `relies_on`, `closing_pointer`, `bake_at`, `previous`, a Statement's `content`, `settlement`, `resolves` or `continues`: the chain line carries the pointers among them, and the rest is in the bytes for whoever wants it.

# Development

## 1. Purpose

Development gives the act by which a specification is published, and the names by which every specification is known: a published one by its act, this document by its root, and each of its chapters by a name computed from its text. This part states what a specification act carries, by kind; how a verifier finds the specification an act names and reads it; what a cMIP declares, and how a verifier holds it to its declaration; what adoption is, and what a verifier answers before it; how a specification publishes a rule as a program, and the machine that program names; the recipe for the root and the seven names, and what a successor changes. It hands no task (§5). An act of Development is checked by this part's rules, Envelopes', Text's and Identity's, and the frame's (the frame, §2); no rule here needs an act of Money or of Agreements. This part reads Identity for what a rotation keeps and leaves out (Identity, rules 16 and 17) and for the declarations (Identity, rule 14); Text for the act every specification's words are (field 9); Envelopes for the work hash by which a rule's bytes are named (rule 18) and for what a client does under a specification it lacks (Envelopes, rule 15); Money for the form of an amount (Money, §2); and Agreements for the words of a power's sort, which a header line writes (§8): a reading, and no verdict. Development gives no verdict on another layer's act, and every layer reads it (the frame, §2). Every act of this part reaches a Text act (the frame, §4). A specification act MAY carry `for` (the frame, §4): this part reads nothing in it, and answers shown, naming the agreement.

## 2. Definitions

- **Specification act**: the act of this part (type 0) by which an identity publishes a specification; it MAY carry `for`, which this part reads for nothing (§1). It names the specification's kind and the Text act that carries its words, and declares, in the fields of §3, what a verifier reads of the specification without reading its words. A specification published on MOR is its specification act, named by that act's act id (rule 1).
- **Kind of a specification**: what a specification is, named by field 0 of its specification act: a cMIP, a Module, a unit, a signature scheme, a relay program or a client. This document and a test suite are kinds too, and are never an act: each is named by a fingerprint computed from its text (rule 21). Which fields each kind carries is the table of §3.
- **Creator**: of a specification, the signer of its specification act (rule 3). A specification signs nothing, and no field of it names its creator. This document has no creator (rule 21).
- **Adoption**: a client's taking of a specification, by its user's opt-in, so that it reads acts under it (rules 10 and 11). A client **adopts** a specification by implementing what the specification's words and fields define; adoption is of a published specification, and of nothing else. No verifier checks it.
- **Verification rule**: a rule of a specification published as a program: bytes a machine runs over what the machine's specification says a rule is given, whose output is the rule's answer in that specification's own words (rule 18); a rail Module's check of a rail's proof is one (Money, rule 9).
- **Machine**: a Module (the frame, §6) that defines how the bytes of a verification rule are run and what they are given; a verification rule names its machine by fingerprint (rule 18). The core fixes no machine.
- **Relay question**: one of the questions this part names (§3, The statement of a relay program), which a client puts to a relay in the transport the relay program defines, and which a relay program states whether it answers.
- **Successor**: a protocol that takes this one's place by another document, with another root (rule 22). What a successor keeps of MOR is the successor's to say.

## 3. The data each act carries

### Development's conventions

- **A single type.** This part defines one type, the specification act (type 0). It is an everyday act (Identity, §2). No other type is defined, and no number is reused; bytes that name this part with another type are not a Development act (the frame, §3, Closed formats).
- **One tag.** This part defines one tag, `MOR/spec`, over the content rule 21 hashes. The bytes of a verification rule are named by their work hash (Envelopes, §2).
- **Numbers never reused.** Fields 1, 7, 8, 10 and 12 of the specification act are not written, and never reused: a specification act carrying one is outside its format. Kinds 3, 6 and 8 are not written, and never reused.
- **No chain of its own.** A specification act carries `refs`, `hint`, `for` and `to` as the frame gives them, and carries no `objects` (the frame, §3, Absent fields): this part defines no chain, and a specification act belongs to none. Two specification acts naming one `prev` are a matter of their signer's sequence, which Identity checks (Identity, §3 and §4). Fields 4 and 5 name specifications; where the one named is an act, the naming is a knot (the frame, §3).
- **Development's route to a text** (the frame, §4): a specification act reaches its Text act by field 9, directly. A specification act whose field 9 names a held act that is no Text act reaches none and is not valid, as the frame says; where the act named is not held, the route is unchecked. The Text act carries the specification's words, with the header of the specification act (§8). What the words say is what the specification says: a client that adopts the specification implements them (rule 11), and no verifier reads them in checking an act (the frame, §3, Order); what the fields declare, a verifier reads from the act. A private specification act is read, and can be adopted, only by those who hold its key (the frame, §3, Public and private).
- **Development's forms**, in CDDL:
  - `type-def = [ type: uint, name: tstr, payload-schema: tstr ]`: an act type a specification defines, its number within the specification, its name, and its payload's format: a CDDL rule for the payload, under Identity's conventions (Identity, §3), naming the shared forms of the formats by the names they carry there. Its name is what the kind line writes for the type (the frame, Appendix B). Read for discovery only (rule 2).
  - `kind-def = [ kind: uint, name: tstr ]`: a declaration kind a specification defines (§5), its number within the specification and its name, which is what a client displays for a declaration of that kind. Read for discovery only.
  - `rule-ref = [ bytes-hash: hash, machine: hash ]`: a verification rule: its bytes, by their work hash, and the machine they run on, by its fingerprint (rule 18).

### Type 0, Specification act

Signed with the signing key; adds to the signer's sequence. Its payload is this map, closed (the frame, §3), fields 0 and 9 required:

```cddl
specification = {
  0 => uint,               ; kind: 0 a cMIP, a media type among them, 1 a Module, 2 a unit, 5 a signature scheme,
                           ; 9 a relay program, 10 a client; 4, this document, and 7, a test suite, are
                           ; never an act (rule 21); 3, 6 and 8 are not given, and never reused
  ? 2 => [+ uint],         ; tasks: each task this cMIP fills, by its number in the frame's table (the frame, §6);
                           ; ascending, without repeats
  ? 3 => [+ type-def],     ; the act types it defines, for discovery (below)
  ? 4 => [+ hash],         ; dependencies: the specifications it relies on or implements, by fingerprint, for discovery
  ? 5 => hash,             ; implements: for a Module, the cMIP it implements, by act id, or this document or a chapter of it, by its fingerprint
  ? 6 => [+ rule-ref],     ; its verification rules (rule 18)
  9 => hash,               ; text: the act id of the Text act that carries the specification's words (the frame, §4)
  ? 11 => uint,            ; a rail Module's kind: 0 a request rail, 1 a push rail (Money, §2)
  ? 13 => [* uint],        ; what a rail Module's proof binds: ascending, without repeats, from 0 the payee,
                           ; 1 the purpose, 2 the previous hop; empty, none; holding 0 and 1 where field 11 is 0
  ? 14 => [+ uint],        ; needs: the fields, by key, that an act naming this cMIP in a socket must carry for it
                           ; (Agreements, 5.9.4); ascending, without repeats
  ? 15 => [+ kind-def],    ; the declaration kinds it defines (Identity, rule 14), for discovery (below)
  ? 16 => [+ uint]         ; layers: for a client, the layers whose acts it implements; for a relay program, the layers whose rules it checks beyond an act's outside,
                           ; numbered as the frame counts them (the frame, §2); ascending, without repeats
}                          ; fields 1, 7, 8, 10 and 12 are not written (below): a specification carrying one is outside its format

type-def = [ type: uint, name: tstr, payload-schema: tstr ]   ; the schema in CDDL, under Identity's conventions
kind-def = [ kind: uint, name: tstr ]
rule-ref = [ bytes-hash: hash, machine: hash ]   ; the rule's binary, by its work hash; the machine it runs on,
                           ; by its fingerprint (rule 18)
```

| field | required | value | read by |
| --- | --- | --- | --- |
| 0, kind | yes | `uint`: the kind of the specification, one of 0, 1, 2, 5, 9 and 10; a specification act carrying any other value is outside its format: 4 and 7 name kinds that are never an act, and 3, 6 and 8 are not given | every rule; the kind line |
| 2, tasks | no; present on a cMIP that fills a task | `[+ uint]`: the tasks it fills, each by its number in the frame's table (the frame, §6), ascending, without repeats; absent, the cMIP fills no task (rule 8) | 6, 8; D3 |
| 3, types | no | `[+ type-def]`: the act types it defines, for discovery; what a type's format is, a verifier reads from the words (rule 2) | 2, 16 |
| 4, dependencies | no | `[+ hash]`: the specifications it relies on or implements, by fingerprint, for discovery; each entry is its creator's own claim (rule 15) | 15 |
| 5, implements | on a Module | `hash`: the cMIP the Module implements, by its specification act's act id, or this document or a chapter of it, by its fingerprint (rule 9) | 9; Money, rule 6; the chain line |
| 6, rules | no | `[+ rule-ref]`: its verification rules, each naming its bytes and its machine (rule 18) | 18, 19, 20 |
| 9, text | yes | `hash`: the Text act that carries the specification's words (the frame, §4) | the route to a text |
| 11, rail kind | on a Module whose field 5 names a payment cMIP (Kinds, below) | `uint`: 0, a request rail; 1, a push rail (Money, §2); any other value is outside the format | Money, §2 |
| 13, binds | with field 11 | `[* uint]`: what the rail's proof binds: 0 the payee, 1 the purpose, 2 the previous hop; ascending, without repeats, no other value; empty, none. Where field 11 is 0, it holds 0 and 1, or the act is outside the format (Money, §2). Where it holds part of the set, Money reads it entry by entry (Money, rule 11); a proof that binds the purpose binds the invoice the payment answers (Money, §2) | Money, §2 and rule 11 |
| 14, needs | no | `[+ uint]`: the fields that an act naming this cMIP in a socket must carry for it, in every case, by their numbers in the format of the act that carries the socket, and, for a socket of Agreements, of the Terms, whose bytes supply what every cMIP of an agreement needs, a kind's included (Agreements, 5.9.4), ascending, without repeats, so that Terms that lack one are invalid as Agreements says. A need that depends on the socket's parameters is not in field 14; whether the act supplies it is read where the socket is (Agreements, 5.9.4). A cMIP whose socket is a declaration (Money, tasks 16 and 17) does not carry field 14: a declaration has no numbered fields, and what such a cMIP needs is in its parameters, in its own form; absent where the cMIP needs nothing | Agreements, 5.9.4 |
| 15, declaration kinds | no | `[+ kind-def]`: the declaration kinds it defines, for discovery (§5); what a kind means, a verifier reads from the words (Identity, rule 14) | §5 |
| 16, layers | no; on a relay program or a client only | `[+ uint]`: for a client, the layers whose acts it implements; for a relay program, the layers whose rules it checks beyond an act's outside, Envelopes' being every relay's; numbered as the frame counts them (the frame, §2), ascending, without repeats | the statement of a relay program |

No other field is written. A list of field 2, 13, 14 or 16 out of order, or with an entry twice, is outside the format: not a Development act; fields 3, 4, 6 and 15 have no order given. A field a kind does not carry (the table below) is a value written where the format says the field is absent, and the act is not a Development act (the frame, §3, Absent fields); a field absent where its kind carries it is a missing field, and the act is not a Development act (the frame, §3, Closed formats), save fields 11 and 13, whose absence is read by the act field 5 names (Kinds, below). Where field 11 is present, field 13 is too, and the reverse; one without the other is not a Development act. Field 2 cannot be required by the bytes: whether a cMIP fills a task is its creator's declaration, and a cMIP with no field 2 is a cMIP all the same, and fills no task (rule 8).

### Kinds

| kind | name | an act | carries, besides fields 0 and 9 |
| --- | --- | --- | --- |
| 0 | cMIP | yes | field 2 where it fills a task; MAY carry 3, 4, 6, 14, 15 |
| 1 | Module | yes | field 5; where field 5 names a payment cMIP (Money, §2), 11 and 13; MAY carry 3, 4, 6, 15 |
| 2 | unit | yes | MAY carry 4 |
| 3 | not given | no | a media type is a cMIP, kind 0, whose field 2 declares task 5 (Envelopes, §2); the number is never reused |
| 4 | this document | no | its fingerprint, the root, and each chapter's name, computed from their text (rule 21) |
| 5 | signature scheme | yes | MAY carry 4, 6 |
| 6 | not given | no | never reused |
| 7 | test suite | no | its fingerprint, computed from its text as this document's is, with 7 at field 0 (rule 21) |
| 8 | not given | no | never reused |
| 9 | relay program | yes | MAY carry 4, 16 |
| 10 | client | yes | MAY carry 4, 16 |

A payment cMIP is a cMIP whose field 2 names task 6 (Money, §2). Whether a Module's field 5 names one is read from the act field 5 names. Where the verifier holds that act and it is a payment cMIP, a Module that lacks fields 11 and 13 is invalid, since no act the verifier does not hold could make it a rail Module (the frame, §5); where the verifier does not hold that act, whether the Module is a rail Module is unchecked, and so is every answer that rests on it (rule 9). The payment cMIP reads fields 11 and 13 from the Module's specification act, on a verifier's behalf, never from the Module's code (rule 5).

A unit (kind 2) is a specification whose words MUST say: what one smallest, indivisible part of the unit is, which every amount naming the unit counts (Money, §2); how many smallest parts make the unit as people write it, and the symbol or code a client displays, for display only; and what makes it distinct from every other unit. A verifier reads nothing of a unit but its name, the act id of its specification act (rule 1): two amounts are in one unit only where they name the same specification, and no rule of the core converts between units.

A signature scheme (kind 5) is a specification of a scheme for a signature inside a payload, as a cMIP or an agreement defines one (the frame, §3, A signature inside a payload; the frame, §8), named by its act id. It names no scheme of an identity's key: the signing key and the chain key are of the founding schemes Identity gives, and a `scheme` that is a hash in an act's signature or a chain key commitment is invalid (Identity, §3). Its words MUST state: its public key's encoding and length; its signature's encoding and length; how a signature is verified over what the cMIP or the agreement that names the scheme says is signed, with any context string it uses; and test vectors, keys, messages and signatures, valid and invalid. It MAY carry field 6. A verifier that has not adopted the scheme answers unchecked for what a signature under it shows, never valid or invalid, whatever the lengths (rule 10); one that has adopted it verifies as the words say. No kind of this part gives a key-exchange scheme (Envelopes, §3; §6).

A media type is a cMIP (kind 0) whose field 2 declares task 5: the cMIP a bake names in its field 0 (Envelopes, §3), the socket of task 5 (Envelopes, §5); the code that plays its bytes is a Module under it. What its words must say, and what that Module accepts and produces, is that task's.

### The statement of a relay program

A relay program (kind 9) is published as a specification, as a cMIP is: its specification act and the Text act it names are its statement. Its words say what the program does, in the core's names and no other: for which of the three verbs it answers, lodge, relay and fetch (the frame, §7); what it keeps, acts, sealed containers or media, public acts or private too, and of which layers (field 16); the roles it can play, a relay, a home, an inbox or a keeper (the frame, §7; Identity, §2; Agreements, §2); where an act that names in `refs` an act it holds is delivered; the grounds on which it refuses a lodge on its own account, and the kinds of act, sealed containers and locked media among them, that it refuses (Envelopes, rules 14 and 16); and the limits the program fixes. The core decides none of these and depends on none of them (the frame, §7): it gives the names. A question or a kind its statement does not name, the program is not stated to answer or to refuse, and no verifier reads more into it. The relay questions, by name, each of which a statement says whether the program answers:

- `lodge`: lodge this act, with the sealed containers and the locked media that go with it.
- `fetch`: give me the act with this fingerprint.
- `fetch naming`: give me the public acts that name this fingerprint in a field.
- `keep`: what do you keep: which kinds of act, on which layers (field 16), which of these questions it answers, and what it refuses.
- `end of list`: where a program answers a question with a list, its statement says whether the list ends in one of two words, `more follow`, or `that is all I hold that matches`, the second given as shown (the frame, §5).

A relay program is not the relay. Its statement says nothing of a running relay: not its address, not its operator, not its price, not how long it keeps, not whom it serves; what a running relay keeps, for whom, at what price and for how long is its operator's, in the operator's signed acts and in the Terms it sells under (Identity, §2; Envelopes, rules 12 and 14; Agreements). A relay's claim to run a program is its operator's signed word, in no act of this part (the frame, §7). Transport is not specified: the questions travel in the transport the program defines, which the core does not (the frame, §7).

A client (kind 10) is published as a specification of its own kind: its words name it and state what it implements, the layers (field 16) and the specifications (field 4); a new build is a new specification. Nothing is added to any other act for it: no act carries a mark of the client that made it, and this part reads none. An act MAY name the client that made it among its references (the frame, §4, `refs`), which say "look at this" and decide nothing.
***Included commentary.** Publishing a client proves nothing of any act: it cannot show which client made an act, and it cannot make a maker publish. It gives a client a name, by fingerprint, that a person can read before trusting their keys to it, and that a community can point at; a community that wants an act to say which client made it builds that above the core, in the references, and the core vouches for none of it.*

## 4. The validity rules

### Named, typed and signed

Rule 1. Named by its act. A specification published on MOR is named by the act id of its specification act, and by nothing else: not by the hash of its words, not by a word in them, not by where it is found; names cannot collide, and there is no registry (rule 15). This document is named by its root, and each chapter by the name rule 21 computes from its text. A verifier that reads a field naming a specification, the inside's `spec`, a socket, field 4 or 5 of a specification act, a Statement's kind, a pair's `spec` (Agreements, §3) or any other, MUST read the specification from the specification act it holds under that act id, or from the chapter's text it ships whose name it is, and from no other copy, list or place; where it holds neither, the specification is not held, and every question the specification answers is unchecked (the frame, §3, Held, or not held). Two specification acts whose words are one text are two specifications, each with its name: a verifier MUST NOT read one for the other. An act that names as its specification an act that is no specification is unchecked, naming that act (Envelopes, rule 15).

Rule 2. Types by specification. A type is numbered within its specification, from 0; one number under two specifications is two types. A verifier MUST read an act's `type` under the specification its `spec` names, by the format that specification's words give for it, and under no other; an act whose type its specification does not define, or whose payload is not in the form the specification's words give it, is not an act of that layer, or of that cMIP, wherever the specification is implemented (Envelopes, rule 15), said as the frame says (the frame, §5, not an act of that layer). Field 3 lists the types a specification defines, for discovery: a verifier reads no format from it, and an act is never not an act of a specification for want of an entry there.

Rule 3. The creator's signature. A specification is its creator's by the signature of its specification act, and by nothing inside it: no field names a creator, those who wrote it or a name, and field 1 is not written. A verifier MUST read who published a specification from the act's signature, and from nothing in its fields or its words; `for` is shown, naming the agreement, and read for nothing (§1). Anyone MAY publish a specification; the core asks no standing of a creator. A specification whose act its creator's rotation left out or disowned is not valid as its creator's (Identity, rule 17), and is shown so; it keeps its name, and a client that adopted it chose to (rule 11).

### Never updated

Rule 4. Never updated. No act of this part withdraws, replaces, amends or ends a specification, and no field of a specification names one it replaces: a change to a specification is a new specification act, with a new name, under which nothing published before is read (the frame, §1). A verifier MUST read an act under the specification its `spec` names, as that specification stands, whatever its creator published later; a later specification that names an earlier one in field 4 relies on it and replaces nothing; an act under the earlier one is unchecked to a client that has not adopted it and never invalid for its age (Envelopes, rule 15). What a rotation leaves out or disowns is rule 3's.

Rule 5. Data formats outlive Modules. Every act made under a cMIP or a Module is in the core's shape (the frame, §3), and what is agreed under one is in the core's words (Agreements, §3): what rests on a fading specification is taken to another by new acts, never by changing the old (the frame, §1; rule 12). A format is defined in a specification's words, never in a Module's code, a machine's included: a verifier MUST read what an act carries by its specification's words, and MUST read what a Module's specification declares, a rail Module's fields 5, 11 and 13 among them, from that specification act and never from the Module's code (Money, §2). A verifier that has not adopted a Module a specification leans on reads the act all the same: what the Module computes is unchecked (rule 10), and the act is not thereby unreadable, not valid or invalid.

### Tasks

Rule 6. One numbering. Every task has one number, in the frame's table (the frame, §6, The one numbering), and a number is never reused: a cMIP declares each task it fills by that number, in field 2, and a verifier MUST read each entry as the task of that number. A successor protocol may add tasks with new numbers; this document's never change (rule 22). An entry naming a number the table does not give is a value outside the format: the bytes are not a Development act (§3).

Rule 7. What a task asks. Each task's question, what it accepts and what it produces, is stated in its layer's part (the frame, §6), and a cMIP changes none of it. A cMIP that fills a task MUST accept everything the task requires and produce only what it allows; what it produces is taken by the layer whose socket it is, in that part's words. A verifier MUST put to a cMIP the question that part states, with what it says the task accepts, and MUST take as the task's answer only what it says the task produces, given in the frame's words with its ground (the frame, §6). What a cMIP's words say it answers changes nothing of what the core puts to it, and a cMIP's answer to a question the core did not put is no answer of the core.

Rule 8. Only the tasks it declares. A cMIP declares the tasks it fills in field 2 of its specification act, and nowhere else: a verifier MUST read them from there, never from the words, from the header's D3 or from the sockets that name the cMIP; a cMIP whose field 2 is absent fills no task. A cMIP named in a socket of a task it does not declare fills that socket with nothing, and a verifier MUST ignore any answer it gives for it (the frame, §6): where the verifier holds the cMIP, the act that so names it is invalid, naming the cMIP and the task, since no act the verifier does not hold could make the cMIP declare it (the frame, §5); where it does not hold the cMIP, unchecked. A held specification that is no cMIP, named in a socket that expects one, fills it with nothing likewise: the act is invalid, naming the specification and the task; one not held is unchecked (rule 10). A socket names at most one cMIP (the frame, §6). A specification named at the inside's `spec` of an act of its own type declares no task by it (rule 16).

### Modules

Rule 9. Modules within cMIPs. A Module is reached through the cMIP it works under, or through a layer's part, and is read through it; a socket names a Module only to reach the cMIP it works under, as a receipt's `rail module` does (Money, rule 6). Several Modules MAY work at once under one cMIP, several rail Modules under the payment cMIP, one per rail (Money, §2), each naming that cMIP in field 5; a Module that works under this document with no cMIP, a key Module among them (Identity, rule 15), names this document, or a chapter of it, in field 5. A verifier MUST read which cMIP a Module works under from field 5 and from nothing else (Money, rule 6), and MUST read a Module's answer only under that cMIP's rules, in the Module's own words, kept apart from the frame's (the frame, §5); where the act field 5 names is not held, what rests on the Module is unchecked (rule 10). A Module is a specification: it signs nothing, holds nothing and is paid nothing by itself; the identities acting under it do (the frame, §6).

### Adoption

Rule 10. Unchecked until adopted. A verifier that has not adopted a specification an act names, as its `spec`, in a socket, as a Module, as the scheme of a signature inside a payload or as a machine, answers unchecked for every question that specification answers, and for no other, naming the specification, and running first the checks the frame and the parts make from the bytes without it: where a rule the verifier can apply shows the act invalid, a text field that is not canonical among them (Text, rule 1), that is the answer (the frame, §5; Envelopes, rule 15). A client never signs, pays or accepts under a specification it has not adopted (the frame, §2). Holding a specification act is not adopting it: a verifier MUST NOT read an act under a specification it holds and has not adopted otherwise than as unchecked, and MUST NOT answer not valid or invalid for want of adoption. An act whose `spec` names an act that is no specification is unchecked to every verifier, naming that act: no client has adopted it, and none can (rule 1). A client that implements a text whose published specification is no specification has not adopted that specification, since adoption is of a published specification; an act naming it is unchecked to that client as to every other.

Rule 11. Adoption by opt-in. A client MAY fetch a specification by its fingerprint, display its words to its user, and adopt it on the user's choice. Adoption is the client's own act: no act, no cMIP, no Module, no relay and no other party adopts a specification for a client, no act of this part asks it to, and no verifier checks it. The core requires of every client what the frame says (the frame, §2): Identity, Text and Envelopes, and every layer it acts on, whole; and what each part says it requires (Envelopes, rule 16). Bytes that are no specification cannot be adopted, so an act naming them is unchecked to every verifier (rule 10).

Rule 12. Moving off a cMIP. What rests on a cMIP moves to another by new acts, and by nothing else: an agreement, by a new agreement whose closing pointer meets the old one's ending condition (Agreements, 5.4); never by changing the old (the frame, §1); no act of this part moves anything. A verifier MUST read each act under the cMIPs its own sockets name, whatever cMIPs the same signer named before or after it; an act made under a cMIP stays under it. A verifier that drops a specification it had adopted answers for the acts under it, from then on, as one that has not adopted it (rule 10).

### The client

Rule 13. Signing what it computes. *Client conformance:* before a person signs anything that runs through a rule of a specification, a condition or a division of a payment among them, the client MUST display what the rule computes on a concrete example, with the specification's creator and enough of its fingerprint to tell it apart, beside the text they sign; the signer approves the numbers the code produces, not the description (Text, rule 6). Where the client has not adopted the specification, it MUST say so and MUST NOT sign under it (the frame, §2). No verifier can check it.

### Evidence and discovery

Rule 14. Usage is evidenced by a party, never by the Module. A verifier MUST count as evidence that a specification was used only an act signed by a party, an identity or one made for an agreement, that names the specification in a field: a socket, a receipt's `rail module` (Money), a Terms' `relies_on` (Agreements), an act's `spec`. No specification signs, and its specification act evidences its publishing and nothing more; a verifier MUST NOT read a cMIP's or a Module's own output, a relay's word, or anything not signed by a party, as evidence that the specification was used (the frame, §6).

Rule 15. No core registry. Discovery happens through use: a specification is met in the acts that name it (rule 14). Indexes, catalogues and repositories of specifications are clients and services, built above the core and competing like everything else above it; the core keeps none. A verifier MUST rest no answer on a list, index or registry of specifications, however signed: a specification counts for a verifier only as the specification act it holds, found by its name (rule 1), and what a list says of a specification, that it exists, is current, is trusted or is adopted by others, decides nothing. Where a specification leads: field 5 names what a Module implements, and a verifier reads it (rule 9); field 4 names what a specification relies on, and a verifier reads it for nothing of validity, each entry being its creator's own claim; each act so named is a specification act with a creator of its own (rule 3).
***Included commentary.** A specification's act id leads, by its creator's signature, to an identity or an agreement and to their payee pointers (Money); the specifications it names in fields 4 and 5 lead on in the same way. What is paid along that map, to a cMIP's or a Module's creator, is the business of the Terms that name it: the core gives the addressing and no mechanics.*

Rule 16. New act types need no task. A cMIP or a Module MAY define act types of its own, listed in field 3 for discovery: an act of such a type names that specification at the inside's `spec` and the type at `type` (the frame, §3); it fills no socket and asks no task. A verifier that has adopted the specification reads such an act by its formats and rules and answers in the frame's words (the frame, §5); one that has not answers unchecked for it (rule 10). The frame's checks on every act apply to it; it reaches its Text act (the frame, §4) through the specification its `spec` names, which is a Text act (§3), unless that specification's format gives the type a `text` of its own; what else is checked of it is that specification's.

### Rules a specification publishes

Rule 17. Add, never subtract. A cMIP MAY add rules and MUST NOT relax the core's: what no cMIP may break (the frame, §6) and each part's own guarantees hold whatever a specification says. An act the core's rules make invalid or not valid is so whatever a cMIP answers of it, and a verifier MUST NOT count it as valid under the cMIP.

Rule 18. A rule names its machine. A specification MAY publish any of its rules as a verification rule: an entry of field 6 names the rule's bytes, by their work hash, and the machine they run on, by its fingerprint; the bytes are a work, found through a bake that carries that work hash and checked against it (Envelopes, rule 9). A verifier that has adopted the machine and holds the bytes MUST run them on it, over what the machine's specification says a rule is given, and MUST take the output as the rule's answer, in the specification's own words, given as the ground of an answer in the frame's words (the frame, §5). A verifier that has not adopted the machine, or does not hold the bytes, answers unchecked for what the rule computes, naming the machine or the bytes it lacks, and for nothing else (rule 10). A machine is named as any Module is (rule 9), and no machine is written in the core. The length of the bytes, their step budget and what else running them needs are the machine's: no verifier of the core reads them.

Rule 19. The rule decides; the text explains. Every verifier that runs a verification rule on its machine reaches the same output, so the published rule decides what the specification checks, and the words are to match it. Where the words say otherwise, the verification rule decides: a verifier MUST take the rule's output, and never a reading of the words, which no verifier reads (the frame, §3, Order), as the ground of its answer.

Rule 20. A mismatch is a bug. A disagreement between a verification rule and the words of its specification is a defect to mend and no fault of any act: a verifier changes no answer for it (rule 19), and makes no act not valid or invalid by it. The mending is a new specification with its own name (rule 4), which people adopt by choice (rule 11); the faulty specification stays on record, its creator's.

### The names of this document

Rule 21. One root, seven names. Below every specification there is one root: the frozen text of this document, named by its one fingerprint. The fingerprint of a text under this rule is the tagged hash, tag `MOR/spec`, of the deterministic CBOR encoding of the map `{ 0 => 4, 9 => text }`: the kind, 4, at field 0, and the text, a text string, at field 9 (the frame, §3, Encoding); the text is canonical text (Text, rules 7 to 13), the heading and every mark included, and nothing else. The frozen text is kept as a file of canonical text, save that the file may end with exactly one line break, which is not part of the text: the text is the file's content as UTF-8 with that one final line break removed, if present, and a file whose text so read is not canonical text is refused. Each of the seven chapters, the frame and the six parts, has a name computed from its own text by the same recipe, and an act's `spec` names its chapter. A chapter's text is a cut of the document's text, no byte changed: the frame's begins at the first byte of the document's text; each part's at the first byte of its heading line, `# ` and its layer's name (`# Identity`, `# Text`, `# Envelopes`, `# Money`, `# Agreements`, `# Development`), the one line of the document so written. Each chapter but the last ends at the last byte before the line break that ends its last line, which is out, as is the empty line after it: the two line breaks before the next chapter's heading line are in no chapter. This part's ends at the last byte of the document's text. So each chapter's text is canonical text on its own. The seven names are the frame's, Identity's (`IDENTITY`), Text's, Envelopes', Money's (`MONEY`), Agreements' (`AGREEMENTS`) and this part's. A verifier MUST compute the root and the seven names from the text it ships, or from its canonical bytes, so that two clients can differ only about a text, which anyone can read; it reads an act's `spec` that is one of the seven as naming that chapter (the frame, §3 and §8), and a `spec` that is none of them, and the act id of no specification act it holds, as naming a specification it does not hold (rule 10). Every act a client accepts names this document, a chapter of it, or a specification whose words rest on it. This document has no creator, and none of the seven has one, nor a test suite; a specification's field 4 or 5 MAY name the root or a chapter. A test suite is named the same way, with 7 at field 0. Anyone MAY publish the text as a Text act, so that it can be fetched as every text is; that act names nothing, since the fingerprint names the document. The same recipe over any other text yields that text's fingerprint and not this document's: a text presenting another fingerprint is a different protocol (rule 22). The values are fixed at the freeze (§6).
***Included commentary.** A build and a list of fingerprints signed by the same hand check nothing against each other; a text anyone can read and hash is a root nobody has to take on trust.*

Rule 22. A successor changes the prefix. Every tag this document uses begins with `MOR/` (the frame, §3), and every hash a verifier of this document computes is under one of them. A protocol that succeeds MOR and reuses its formats MUST use a different tag prefix in every tagged hash, so that no act of one protocol is valid in the other: a successor is another document with another root and seven names of its own, and its specifications have new names. Nothing crosses as it is, and nothing is reinterpreted: an identity leaves for a successor by its end, the transfer (Identity, rule 14); an agreement by its dissolution here, under its own ending condition, and new Terms there (Agreements, 5.4); what is owed is settled here or stays owed here (Money). A verifier of this document MUST read an act whose `spec` names no chapter of this document and no specification act it holds as naming a specification it does not hold (rule 10), a successor's acts among them, and never as an act of a chapter of this document.

## 5. No task handed

- **No task.** Development hands no task to a cMIP: no field of a specification act is a socket, no cMIP answers a question of this part, and this part has no row in the frame's table (the frame, §6). What a verifier does with a specification, it does by this part's rules and from the bytes.
- **What a cMIP declares.** A cMIP declares, in its specification act and nowhere else: the tasks it fills (field 2; rule 8); the act types it defines (field 3; rule 16); the specifications it relies on (field 4; rule 15); its verification rules (field 6; rule 18); what it needs of an act that names it in a socket, in every case (field 14; Agreements, 5.9.4); and the declaration kinds it defines (field 15). A Module declares what it implements (field 5; rule 9) and, where that is a payment cMIP, its rail's kind and what its proof binds (fields 11 and 13; Money, §2). A relay program and a client declare their layers (field 16; §3). A unit and a signature scheme declare nothing beyond their kind and their words, and MAY name what they rely on (field 4).
- **A declaration's kind.** A declaration of an identity's chain names a specification and a kind within it (Identity, §3, `declaration`); what the declaration means, and what a verifier does with its value, is that specification's, read from its words (Identity, rule 14). A verifier that has not adopted the specification answers unchecked for the declaration, and for nothing else of the chain act that carries it (rule 10). Each part defines its own kinds under its own name: Identity's end, kind 0 under `IDENTITY` (Identity, rule 14); Money's three under `MONEY` (Money, §3). A cMIP defines a declaration kind in its words, numbered within the cMIP, and lists it in field 15 for discovery: a verifier reads the kind's meaning from the words and reads field 15 for nothing of validity.

## 6. Open technical parameters

- **The seven names, and the root.** Each is computed by rule 21's recipe over its text, cut as rule 21 says; the values wait for the frozen text, and are written here at the freeze. The frame's, Text's, Envelopes' and this part's names have no constant written in their parts.
- **The numbers of fields 14, 15 and 16, and of kinds 9 and 10**: as §3 gives them.
- **The form in which a specification gives the translation of its parameters** (D5): not given; a tool writes `no translation given`.
- **How a cMIP names a part of the words** (Agreements, task 18): in its own parameters; the core gives no form.
- **What a cMIP needs that depends on its parameters** (field 14): not in field 14; whether the act supplies it is read where the socket is (Agreements, 5.9.4).
- **The word of the chain line's entry**: `implements`, as Appendix B's chain line writes it.
- **How a specification's words state, for people, what its fields declare**: its header (the frame, §7) and its words; no further form is given.
- **The names of the relay questions, and the two words that end a list** (§3): as written, open.
- **A key-exchange specification for sealing** (Envelopes, §3): no kind of this part gives one; where one is looked at is the MOR2 case study.
- **No bounds on a specification.** This part sets no bound on the length of a specification's words, on the number of entries of any of its lists, or on the size of a verification rule's bytes; the frame sets none on an act (the frame, §3, No length bound), and what a machine or a relay sets is its own.

## 7. The answers of this part

The answers of the frame (the frame, §5), as this part gives them.

| answer | of what | rule |
| --- | --- | --- |
| valid | a specification act in this part's format that passes the rules this part applies to it, Envelopes', Text's and Identity's | the frame, §2 |
| invalid | a Module that lacks fields 11 and 13 whose field 5 names a held act that is a payment cMIP | §3, Kinds |
| invalid | an act naming in a socket a held cMIP that does not declare the socket's task | rule 8 |
| invalid | a text field that is not canonical | Text, rule 1 |
| invalid | whatever the frame's, Envelopes', Text's and Identity's rules make invalid of any act | the frame, §3 and §5 |
| not a Development act | bytes that name this part with a type it does not define | this part's §3 |
| not a Development act | a field not written, or one the kind does not carry, or one absent where the kind carries it | this part's §3 |
| not a Development act | `objects` | this part's §3 |
| not a Development act | a kind the format does not give, or one that is never an act (4, 7) | this part's §3 |
| not a Development act | a list out of order or with an entry twice | this part's §3 |
| not a Development act | field 11 other than 0 or 1 | this part's §3 |
| not a Development act | field 13 with a value outside 0 to 2, or lacking 0 or 1 where field 11 is 0 | this part's §3 |
| not a Development act | field 11 without 13, or 13 without 11 | this part's §3 |
| not a Development act | field 2 or field 16 with a number the frame does not give | this part's §3; rule 6 |
| not valid | a specification act whose field 9 names a held act that is no Text act | the frame, §4 |
| not valid | a specification act its creator's rotation left out or disowned, as its creator's | rule 3; Identity, rule 17 |
| unchecked | a private specification act not opened | the frame, §3 |
| unchecked | a specification named and not held, and every question it answers | rule 1 |
| unchecked | every question a specification not adopted answers | rule 10 |
| unchecked | the act a Module's field 5 names, not held, for whether the Module is a rail Module and for the cMIP it works under | rule 9 |
| unchecked | a verification rule whose bytes are not held or whose machine is not adopted, for what it computes | rule 18 |
| unchecked | a socket naming a cMIP not held, or an act naming a specification that is none | rules 8 and 10 |
| shown | `for`, naming the agreement | §1 |
| fork | none of this part's; a specification act carries no `objects` and belongs to no chain this part defines | §3 |

Of what this part gives no answer: the output of a verification rule, which is the ground of an answer in the frame's words and never one of them (the frame, §5; rule 18): for a rail Module's rule, the Module's words about the proof (Money, rule 9); for a cMIP in a socket, the words the part whose socket it is takes from it (the frame, §6). An act that is not a Development act, or that is invalid, is no specification: a verifier that holds it reads nothing from it, adopts nothing by it, and answers unchecked for every act that names it as its specification, Module, unit, scheme or machine, naming it (rules 1 and 10; Envelopes, rule 15).

## 8. Header lines

- **Development's kind line** (the frame, Appendix B): an act of this part is written `Development, Specification`, then `, ` and the name of its kind as the table of kinds gives it.
- **Development's chain line.** A specification stands on the specification its field 5 names, and on nothing else: field 5 is the one entry of this part in the common line `chain` (the frame, Appendix B), written `implements`, a space and the fingerprint in its human form (the frame, Appendix A; the word, §6). Field 4 names what a specification relies on, for discovery, and is no entry.

The lines this part adds to the template (the frame, Appendix B), after the common lines, in this order. D2 and D4 are not written, and never reused.

| line | name | translates | kind | carried | form |
| --- | --- | --- | --- | --- | --- |
| D1 | `cmip` | the field of an act that names a cMIP as the answer to a task, as its layer's part lists its sockets (the frame, §6); and the inside's `spec` of an act whose type a specification defines (rule 16) | pointer: the cMIP, or that specification, by its fingerprint, which is its MOR name | for each cMIP or specification named | `mspec`, then `in` and the field's name; for an entry of a list, its position (`in parties, party 3`; `in powers, entry 1`), and for an entry of `powers` then `, sort` and its sort, as Agreements' part names it (Agreements, §3); on a specification act, one group for itself, its D1 written `this act` |
| D3 | `tasks` | the cMIP's specification act, field 2 | value | for each cMIP named | each task it declares, by its layer's name and the task's name in the frame's table (`Agreements, Ending condition`; `Money, Routing`), entries separated by `; `: every task it declares, not only the one it is named for; `none` where field 2 is absent |
| D5 | `parameters` | the parameters the socket holds beside the cMIP | value | wherever the socket holds parameters | `as` the cMIP's `mspec` `reads them:`, then the translation of those bytes that the cMIP's own specification gives; where it gives none, `no translation given`; never a translation of the header's own, and never a fingerprint of the parameters. The form in which a specification gives the translation is not given (§6) |

D1, D3 and D5 are written in the block of the act that names the cMIP, one group per cMIP named, in the order the fields are listed in that act's part. A media type in a bake's field 0, a rail Module, and the Module an anchoring names are each displayed by their own layer's lines, where that part gives one (Envelopes, V1; Agreements, A4), with no D group. No line translates a specification's kind beyond the kind line, its dependencies, its rules, its needs, its declaration kinds or its layers: each is in the bytes for whoever wants it, and the chain line carries the pointers among them.
