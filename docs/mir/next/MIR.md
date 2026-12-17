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

- **Bold.** A term in bold is defined where it first appears, and is defined once.
- **Deterministic CBOR.** An act, and every structure the core hashes or signs, is one CBOR data item in the core deterministic encoding of RFC 8949, section 4.2.1, with no bytes after it. In such an item every integer, length and tag argument is in its shortest form; no string, array or map has indefinite length; the keys of every map are in bytewise lexicographic order of their encodings, and no key appears twice; every floating-point value is in the shortest of the half, single and double forms that preserves it, a NaN's payload included; every text string is valid UTF-8; a simple value is written in one byte where it can be (0 to 23, `false`, `true`, `null` and `undefined`), and a two-byte simple value below 32 is not well formed; no data item is nested more than 128 levels below the outermost one, a level being counted at each array item, each map key and each map value, and the content of each tag. A verifier MUST answer not an act (§5) for bytes that are not such an item.
- **Tags and simple values** are allowed by the encoding and are carried: a tag's content is decoded and checked as the item it holds, and its meaning is never read. Whether a field may hold a tag, a floating-point value or a simple value is its format's; no format of the core allows a tag, a floating-point value, or a simple value other than `true`, `false` and `null`, except where the format says `any`.
- **Formats** are written in CDDL (RFC 8610). The kinds a format uses: `uint`, an unsigned integer of major type 0, from 0 to 2^64 − 1, which a negative integer never is; `bstr`, a byte string, `bstr .size n` one of exactly n bytes; `tstr`, a text string, canonical text (Text), an address or a hint included; `hash`, a byte string of 32 bytes; `true`, the value true alone; `any`, a value of any kind. An array is written `[ a, b ]` with its items in order, `[+ x]` for one or more items, `[* x]` for none or more, and `? x` marks an optional item or field.
- **Absent fields.** An optional field that is absent is not written, and is never written as `null` unless its format says `/ null`. A value written where the format says the field is absent puts the bytes outside the format.
- **Keys.** Every map the shape of an act defines has small unsigned integers as keys, numbered below. A map that carries a key the shape does not list, that lacks a key the shape requires, or whose value is of the wrong kind or length, is outside the shape: the bytes are not an act. A key that is not an unsigned integer puts the bytes outside the shape; a key that appears twice is refused by the encoding.
- **Hashes in an act.** Every hash an act carries is a byte string of 32 bytes. A tagged hash, under a tag written as its UTF-8 bytes, is SHA-256 of the tag's SHA-256, twice, followed by the bytes hashed: SHA-256(SHA-256(tag) ‖ SHA-256(tag) ‖ x). A tag is a fixed string, never a reference to a layer or to anything else. Plain SHA-256, untagged, is used only where a text says so. The shape of an act uses four tags: `MOR/act`, `MOR/inside`, `MOR/mmr-leaf` and `MOR/mmr-node`. Each layer's part gives the tags of the hashes it defines.
- **Text in an act.** Every text string in an act, a map's key included, MUST be canonical text, as Text defines it. An act that carries one that is not is not an act.
- **A signature inside a payload** signs what its format says it signs, and nothing of the frame's.
- **No length bound.** The core sets no bound on the length of an act. A home or a relay MAY set its own.

### Written for people

*Client conformance.* The core names everything by hash; a person reads a hash in one of these forms, and a verifier reads none of them.

- **The human form of a hash** is bech32m (BIP-350): a label, the separator `1`, the data in bech32's alphabet of 32 characters, and a checksum of six characters, in lowercase. A reader MUST accept the same string written all in capitals, and MUST refuse one in mixed case.
- **The labels**: `mid`, an identity, the hash of its genesis act; `mact`, an act id; `mkey`, a key: Identity's `[ scheme, key ]`, or Envelopes' encryption key, in deterministic CBOR; `mspec`, the fingerprint of a specification; `mwork`, the hash of a work's complete plaintext (Envelopes). A label names what kind of thing follows and nothing more; the same bytes under another label are another thing.
- A reader MUST refuse, and say why, a string whose checksum fails; one in mixed case; one whose label neither this section nor a specification the reader implements defines; one whose data is of the wrong length or shape for its label; and one of another kind than the kind asked for, naming both the kind asked and the kind given.
- **No form for a secret.** No secret, a private key or a content key among them, has a human form; a reader that is shown one in a human form has been shown something no client writes.
- **Where it lives.** An identity's human form MAY be followed by `?r=` and a hint of where its acts can be fetched, percent-encoded (RFC 3986), each further hint after `&r=`. The hints stand outside the checksum and are checked by nothing; a reader MAY look there first, and what it gets back counts only as the signed acts it is, and not because of where it was found.
- A bare string of 64 hexadecimal characters, `0` to `9` and `a` to `f`, is accepted wherever a 32-byte hash is read, and is read as the kind asked for.
- A cMIP MAY define a label of its own for the hashes it introduces, never one of the five above, and says so in its specification.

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

The **content key** locks one inside, or one media object (Envelopes); it is drawn new for every act, and for every object, as Envelopes says. The locked bytes are the encoded inside, locked with the content key and the nonce by XChaCha20-Poly1305 with no associated data: the ciphertext followed by its 16-byte tag.

The inside is a map with these keys, 0, 1, 4 and 10 required:

| key | name | value |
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

The signature is an array of three items: `[ scheme, key, sig ]`. The scheme is an unsigned integer, 1, 2 or 3, naming a founding scheme, or a hash, the fingerprint of a specification that defines a scheme; the key and the signature are byte strings. The founding schemes, and the length of the key and of the signature under each, are Identity's.

- The act id is the tagged hash, tag `MOR/act`, of the encoded outside. A verifier MUST compute it from the outside as held, and MUST name the act by it and by nothing else. A verifier that holds two copies of one act id that differ in their signature MUST keep the one whose signature is valid; what a relay does with the other is Envelopes'.
- **Opening.** A verifier MUST check an act in this order: that the outside is in its shape; that SHA-256 of the locked bytes equals the locked hash; then, where it holds the key, that the key opens the locked bytes with the nonce; that the tagged hash, tag `MOR/inside`, of what they open to equals the inside commitment; and that what they open to is deterministic CBOR in the shape of the inside, with canonical text in every text string. Bytes outside the shape of the outside or of the inside, or nested too deep, are not an act. An act whose locked bytes do not hash to its locked hash, or whose key does not open them, or whose inside does not hash to its commitment, is invalid (§5). A verifier that does not implement the act's signature scheme answers unchecked only where no other rule that applies to the act fails.
- The payload is read by the act's format (§3, Format). A key the format does not list, a required key missing, or a value of the wrong kind in the payload answers not an act of that layer, as Closed formats says; the shape itself is not in question.
- **Fresh values.** *Client conformance:* a client MUST draw a new content key, a new nonce and a new salt for every act it signs. No verifier can check it.

### Sequences

- **Sequence**: the line of one signer's acts outside its identity chain, in the order the signer made them, each naming in `prev` the act before it. Which acts begin a sequence, and how a sequence meets the signer's identity chain, is Identity's.
- Every act outside the signer's identity chain MUST carry `prev`, `position` and `summary`. An act that lacks `prev`, or whose `prev` has more than one entry, is invalid, act by act. `position` and `summary` are not checked act by act: their absence reads as not fitting the sequence, and their values are checked when the sequence is rebuilt from its first act to a tip an act of the signer's identity chain keeps (Identity). An act that does not fit its place cannot be proven kept. To a verifier that cannot rebuild the sequence, they are unchecked. Proving that a private act lies on a sequence needs its key.
- A verifier that holds a sequence from its first act MUST check each act as the next of it: `prev` names the act before it, and is empty on the first; `position` is the position of the act before it plus one, and 1 on the first; `summary` is the running summary over every act before it, and the empty summary on the first. An act that does not fit its place in its sequence cannot be proven kept, and is not shown as kept.
- **Running summary**: the root of a Merkle mountain range over the act ids of a sequence, in order. A leaf is the tagged hash, tag `MOR/mmr-leaf`, of an act id. A node is the tagged hash, tag `MOR/mmr-node`, of its left child followed by its right child. The range is a list of perfect binary trees, its peaks, highest on the left, as the binary digits of the number of acts: a leaf is added as a peak of height 0, and while the two rightmost peaks are of one height they are merged into a node, which takes their place. The root bags the peaks from right to left: the rightmost peak is the start, and each peak to its left is hashed with the result so far as a node, the peak on the left. The root of one peak is that peak. The **empty summary**, the root over no acts, is 32 zero bytes. What an act of the identity chain records of a sequence's tip is Identity's. Test vectors for the summary over 0 to 11 acts, a three-act sequence among them, are given with Envelopes' conformance vectors (§9).

### Chains

- **Chain**: a line of acts that begins at one act, its **root**, and is named by the root's act id. Every later act of the chain names, in one entry of `objects`, the chain and its **predecessor**: the act of that chain it follows. An act MAY belong to several chains, one entry each. A chain MAY branch and merge: an act that merges branches names, in several entries, the same chain with a predecessor of each branch. Which acts open a chain and which join one is each layer's part.
- A chain's order records when acts were added to it, never when the things they refer to were created. Inside a chain, "before" is read by reference to a specific act. Across chains, order is read from knots.
- A verifier holding two acts of one chain that name the same predecessor, neither of which the other names, MUST answer fork (§3, Fork; §5). What a fork means for a layer's acts, and what resolves it, is that layer's part.

### Order

- Any act id in a field of an act the verifier holds is a knot, whatever layer either act belongs to. A verifier reads fields, never the content of a text or a work.
- **Shown after**: act B is shown after act A when the verifier holds a path of acts from B back to A, each naming the one before it by act id. The path proves after, never before, and never that something did not happen. Where an act on the path is not held, the order is unchecked (§5). Two acts joined by no path, directly or through others, show no order between them.
- Order against a record outside MOR is read through an anchoring (§3, Anchoring). Any act can be anchored. Only Agreements reads an anchoring, through its socket (§6, task 11); no other layer's answer rests on one.
- *Stated cost:* no answer of the core says that nothing came after an act, or that an act does not exist. Every answer of absence is given as far as the acts held show (§5, as shown).

### Public and private

- A public act (§3, Public and private) carries its content key at key 5 of the outside; any holder of the act opens it with that key. A public act whose content key does not open its inside is invalid. A private act carries none; how its key reaches its recipients is Envelopes'. A verifier that holds a private act and not its key holds the act in part: it decides nothing, MUST NOT treat the act as valid for anything that depends on its inside, and answers unchecked for it.
- The outside of every act, public or private, is readable by whoever holds the act. Anyone MAY check that the locked bytes hash to the locked hash; it needs no key.
- `to` names the recipients the signer chose. No verifier's answer rests on it; delivery is transport, which the core does not define (§7).

## 4. The common fields

A **common field** is a field of an act that the frame defines and that every layer reads the same way. There are five: `prev` (inside key 2), `objects` (key 3), `refs` (key 8), `for` (key 11), and `text`, a field of the payload whose key each format gives. Every one of them that names an act names it by its act id.

- **`prev`** is read as Sequences says (§3).
- **`objects`** is read as Chains says (§3).
- **`refs`** names acts or web resources this act refers to. A **reference** says "look at this" and no more: it is no entry of a chain, and no layer's part reads more into it. It has one of three forms: an act id; an array `[ act id, signer ]`, the signer being the identity that signed the act named, a hint of where to look; or an array `[ address, hash ]`, the address a text string naming a web resource, the hash optional. The two array forms are told apart by their first item, a byte string or a text string. A reference of the first two forms is a knot for order (§3) and nothing else. An act fetched by following a reference MUST have the act id the reference names, or it is not the act referred to. Where the reference names a signer and the act fetched was signed by another identity, the reference is wrong and the act stands: neither act is made invalid by it. The signer of an act that begins an identity is as Identity says. Nothing in a web resource is checked by a verifier; a reader MAY compare what it fetches at the address with the hash given.
  *Client conformance:* a client that writes a reference to a public act MUST hold that act and MUST name its signer; for a private act, naming the signer is the writer's choice; a reference to a web resource names no signer.
- **`for`** names the **root of an agreement**: the act id of the Terms act that begins it, as Agreements' part defines it. Any act but an act of Identity MAY carry it; an act of Identity MUST NOT. An act that carries `for` is made in that agreement's name. Whether it counts there is Agreements' answer, valid or not valid (§5), by the power that agreement's own Terms give and by no other act. The layer the act belongs to answers only shown (§5), naming the agreement. An act that carries no `for` is made in its signer's name only, and MUST NOT later be counted as made for anyone. Only agreements are acted for: where the act `for` names is held and is not one that begins an agreement, the act is not valid; a person's acts are signed by that person's own keys, whatever any Terms say.
  *Stated cost:* a party cannot later hand their voice to another within an agreement they are in. A party that wants an agent is, from the start, a mandate: an agreement as a party, built by its cMIP.
- **`text`** names, by act id, the **Text act** that carries the act's human form: an act of Text, type 0, whose payload carries one canonical text, which any client can show, with its header (§7). Every act of Envelopes, Money, Agreements and Development MUST reach such a Text act: directly, by `text` in its own format, or indirectly, through the acts it names. The route is each layer's: an act of Money by its own `text`, or through the act it serves, answers or closes; Terms by `body`; a Statement through the Terms it names; an act of Envelopes by the field its format gives; an act of Development by its field 9. The Text act comes first; the acts that need it are made after it and point to it. An act of those four layers whose fields reach no Text act is not valid; one whose route to it runs through an act the verifier does not hold is unchecked. Acts of Identity and of Text carry no `text` and need none; nor does the act that delivers an encryption key (Envelopes, type 4).

## 5. The answers

A **verifier's answer** is one word of this list, given with its ground: the rule it is given under, and the acts it rests on. The list is closed: a verifier MUST give one of these words and no other, and no layer's part adds a word of its own; each layer's part says of which of its things each word is said. A verifier answers questions; it decides no dispute.

- **valid**: the core can verify it. The act is held fully, and passes every check the core makes from bytes: the shape, the signature, its place in its sequence, what it names, the rules of its layer and of the layers below it, and the rules of the cMIP each of its sockets names, with the core's guarantees (§6) beneath them: one check, not two. In Agreements, valid is always given under the cMIPs the agreement names, and the answer names them.
- **not valid**: the act is held fully and fails a check the core makes. Not valid is not invalid.
- **invalid**: the act's own bytes show that it cannot count as what it claims to be: its locked bytes, key or commitment do not agree (§3, Opening), its `prev` is missing or has more than one entry (§3, Sequences), or a layer's part says so of one of its checks. An invalid act counts for nothing; it stays readable, and a verifier shows it, with the answer. An act is never invalid where an act the verifier does not hold could change the answer.
- **not an act**: the bytes are outside the shape of an act (§3). It is said with no layer's name.
- not an act of that layer: the bytes have the shape of an act and fall outside the format of the type they claim (§3, Closed formats). It is said with the layer's name, "not a Money act", or with the cMIP's where a cMIP's type was named; one wording, so that a client shows one thing.
- **unchecked**: the verifier lacks something it would need to answer: an act it does not hold or holds in part, a scheme, a cMIP or a Module it does not implement, a key it was not given, a relay a rule names that it could not reach. Unchecked is never a yes and never a no. An answer that depends on an unchecked answer is unchecked. A verifier that lacks a cMIP an act names MUST answer unchecked for every question that cMIP answers; it has no other way to the result.
- **not shown**: the verifier lacks nothing, the acts it holds do not establish what is asked, and no act held names it: no order between two acts, nothing to resolve, an act not yet anchored. A verifier MUST state, with not shown, what is not shown and why, and, where an act it does not hold might show it, that too.
- **shown**: the acts the verifier holds establish it under the rules. Of a thing that rests on a higher layer, shown says that the act names it, and no more; the verdict is left to the layer that holds the rule (§2, The direction; §4, `for`).
- fork: two held acts of one chain name the same predecessor (§3, Fork).
- **disputed**: an answer of Agreements only. An act its signer's rotation left out, or its signer disowned, on which another party's act rests, is disputed, and what rests on it is disputed with it; so is a dissolution where an obligation it would end is disputed; Agreements' part says which acts. A disputed answer MUST name both: who disowned, with the rotation, and who relied, with the act. It never names one as the one at fault. The core settles nothing of a dispute: it stays disputed until it is settled within the rules and the agreement of those involved; a contest may follow.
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
- Where two layers answer of one act, each answers in its own right, and a client shows each answer marked as its layer's.
- An answer about the world, a payment made, a record read, MUST report who stated it: the act, the Module or the cMIP it rests on.
- A verifier MUST NOT report that value moved except on a receipt, as Money says.
- A verifier that stops before it has followed every act an answer rests on answers unchecked, and says how far it followed. It MUST NOT answer not shown or invalid because it stopped.
- An act a verifier does not hold decides nothing (§3, Held, or not held). Where the acts held cannot compute an answer, the verifier says so, by unchecked, not shown or disputed, and leaves it to people.

## 6. Sockets

- **Task**: one question the core hands to a cMIP, with what it accepts and what it produces, each stated in its layer's part. Most tasks are asked through a socket; the table says which are asked another way. **Socket**: a field of an act's format that names the cMIP answering a task. Every field of an act that names a cMIP as the answer is a socket, and nothing else is: a field that names a relay, a Module or an act is not. The same question asked in two fields is two tasks.
- A cMIP (§1) is a specification (§3) that fills one or more tasks. Anyone MAY write one. It is named by its fingerprint, which is its MOR name. **Module**: a specification a cMIP or a layer's part leans on and names by fingerprint: a signature scheme, a rail, a machine a rule runs on, the reading of a record outside MOR, the code that plays a kind of media. A socket MUST name at most one cMIP, with the parameters that cMIP takes; a cMIP MAY name several Modules, and MAY fill several sockets, asked each apart. Many cMIPs MAY compete for one task; the signer of the act chooses, by naming one.
- A Module signs nothing, holds nothing and is paid nothing; evidence that a Module was used is signed by a party, as Development says.
- **Answers with their ground.** A cMIP checks an act and gives its answer in the words of §5, with its ground. The verifier takes that answer for the task and plugs it in where the layer's part says; it never computes the task's output itself; it names the cMIP with its answer. The core says of a cMIP only that it gives its answer with its ground.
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
| 8, 9, 10 | | not given, and never reused |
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

Most tasks are asked through a socket of an act of their layer; each layer's part names the field. Three are asked another way: task 1 is asked of a claim, by the cMIP the reader adopts; task 3 is asked of the proof a link claim carries, by the cMIP the reader adopts for the protocol the claim names; task 6 is asked through the rail Module a receipt names, whose field 5 names the payment cMIP (Money). Task 11 is asked through the one socket named `anchoring`, in Agreements' Terms, which names the record; the anchoring cMIP is the one the Module that reads that record works under. An act that names an anchoring is **anchored**; how an act is anchored, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11).

## 7. The header, and the three verbs

- **Header**: lines at the head of a Text act that is the human form of one or more acts, each line the human translation of one field of one of those acts, written from the bytes. The header is the client's: no verifier reads it, and no answer of §5 rests on it. Acts of Envelopes, Money, Agreements and Development carry header lines; acts of Identity and of Text carry none, and where one is listed in a header it is written by its layer and type, in the kind line's form. A tool reads an act's layer from the inside's `spec`, for every act.
- **Template**: the one list of lines a header may carry: the common lines below, then the lines each layer's part adds. A header uses only the lines the acts it serves need. A field earns a line only where a person needs to know it in order to decide; what no byte holds is never a line: a name for a thing, what the words mean, whether something is the latest, and every answer of §5, which a client shows beside the header, marked as the verifier's, and never in it.
- A line is a **statement**, whose value is read from a field and written in the core's own names, or a **pointer**, whose value is a hash, written in a human form (§3, Written for people). An amount is written in Money's terms. A line marked *always* is carried by every act that has a header, with the value its row gives where the field is absent; one marked *wherever present*, by every act that carries its field. What stands in backquotes is written as it stands; "and" between two parts of a value is one space. A position that the bytes count from 0 MUST be shown counted from 1.
- The Text act comes first (§4, `text`), and contains the lines of every act it is the human form of, whether an act names it directly or reaches it through the acts it names. The software prepares every act beneath what the person asks, then the text with their header, and publishes the text first. The header names no act that comes after it: it states the lines that act will carry. An act made before its text is named in the header by act id, as a value in a block's line; an act made after it points to it.
- *Client conformance:* a client MUST write every line from the fields of the act, never from a person's hand. A client that shows an act with its text MUST check that each line the act's fields state is found in the header of the Text act the act reaches, as those fields state it. What a client does where they do not match is the client's decision; the core sets no rule for it. A good client refuses the act, labels it "not matching" and makes it non-actionable. No verifier can check this: a compromised client writes the text, the header and the act alike, and nothing shows.
- **The common lines**, in this order: `act`, the act's own id, a pointer in the form `mact`, always, which in a text is the line that opens the act's block, `act` and its number, and is not itself compared; `signer`, the identity that signed, from the outside's field 0, a pointer in the form `mid`, always; `kind`, the layer and the type of the act, in the core's own names, read from the inside's `spec` and `type`, separated by `, `, with the kind the layer's part adds, a statement, always; a type a cMIP defines is written as that cMIP's `mspec` and the type's name, or `type` and its number where the cMIP gives no name; `text`, the route by which the act reaches its Text act (§4), a pointer, always: the text's `mact`, then `, directly, by` and the field, or `through` the acts on the route and `, by` the field; `this text` where the act is the text's own, whose id is computed over the header; `act` and a number for the act of another block; `none` where the act's type has no route yet; `chain`, what the act stands on, each field its layer's part lists as a stand-on field, written as the field's name, a space and the `mact`, entries separated by `; `, a pointer, wherever present, a pointer that says "no longer valid" told apart from one that says "relied on", and never `prev`, `refs` or any field a layer's part uses in their place; `for`, the agreement the act is made for, where it carries `for`, in Agreements' form. Each cMIP an act names is written by its fingerprint, with the tasks it fills. The lines of each layer's acts are in that layer's part.
- **No line** for: `to`; a title or a name; a referral; an act or a field of Identity; the nonce, the salt, the hashes and the content key; a stand-on field as a line of its own outside the chain line; a cMIP's author, text or name, beyond its fingerprint; a verifier's answer; what the words mean; any word of human speech. What is not a common line is each layer's part.
- **The least form.** *Client conformance:* the first lines of the text are the header: the line `MOR header`, the blocks, the line `MOR header end` and one empty line; then the words. One block per act prepared with the text, each opened by `act` and its number, counted from 1 in the order the acts are published; the number stands for an act that has no act id yet, and a value of another block is written as `act` and that block's number. Each line is a name, a colon, a space and a value; several values on one line are separated by `; `; a value not yet known when the text is written is `to come`. The lines of a block are in the template's order: the common lines, then the layer's. The header is canonical text: no tab, no line ending in a space.
- **Matching.** *Client conformance:* a client compares an act with its own block: the block whose kind is the act's, whose signer is the act's or `to come`, then whose `for` is the act's, and which the act's route reaches. An act that has no block, one made after the text, is compared with the nearest block on its route, and its common lines are shown and not compared, each marked "shown, not compared". A pointer is compared by the fingerprint it shows, whatever is written beside it; `this text` with the text's own act id; `act` and a number with the act of that block. A line that no rule compares is marked "shown: not a line to compare", whatever the header holds. Each line compared is one of: matching; not matching; not in the header, which a line still held as `to come` is.

***Included commentary.** No verifier reads the header. A client that wants a line checked reads the field the line translates, and the verifier's answer on it.*

**The three verbs.** A **relay program** is a piece of code; a **relay** is a server running one, operated by an identity, whose identifier the relay's is (§9). A home and a keeper are relays in roles that Identity and Agreements name. Three verbs name what happens to an act between people, one per actor: an uploader **lodges** an act at a relay; the relay **relays** it, taking it in and passing it on, reading nothing of its inside and vouching for nothing; a client **fetches** it from a relay.

- The core defines no transport. It defines how transport is specified: the form in which a relay program states what it does, on which layer, and which questions of clients it answers, and the names of those questions, in Development's part. What relays build in that form is theirs.
- No rule of the core requires a relay to answer any question or to accept any act. A relay program MAY refuse whole kinds of act, and states so in its statement. A relay MAY do more than lodge, relay and fetch, as a service; the core does not depend on it.
- Nothing a relay says is trusted unless it is signed: a relay's word about what it holds, what it has seen or when, counts only as the signed act of the identity that operates it.
- An act is the same act wherever it is fetched from: its act id names it, never a place (§3). What a layer makes of where an act was fetched from is that layer's part.
- A relay reads the outside of an act. It MAY check the locked hash (§3, Public and private); it needs no key.
- The first hop to an identity's acts is not the core's: an identity is shared with a pointer to where its acts are found, in a form a cMIP gives. MOR names no place where everything is found.

## 9. Open technical parameters

- **The fingerprints of this document.** The fingerprint over the whole document is the root. Each of its seven chapters, the frame among them, has a fingerprint computed from the chapter's own text by the recipe Development's part gives; an act names its chapter at key 0 of the inside. Development's part states to the byte where each chapter begins and ends. The values are fixed at the freeze.
- **The founding signature schemes** are numbered 1, 2 and 3, and the numbers do not change. No post-quantum signing scheme is specified in this version; a scheme published as a specification is named in the signature by its fingerprint, and an act under a scheme a verifier does not implement is unchecked (§3, How an act is signed).
- **The lock** is one scheme, XChaCha20-Poly1305, and the shape of an act has no field that names another.
- **How an act is anchored**, and how a verifier holds the proof, is the anchoring cMIP's (Agreements, task 11).
- **The key of `text`** in each layer's formats is that layer's part's; Money's is the encoding's. `for` is one field, key 11, in Terms and Statements too.
- **The identifier of a relay** is the identity that operates it, and none of its own.
- **The nesting depth** of an act is at most 128 levels below the outermost item (§3, Encoding and conventions).
- **Test vectors** of the running summary over 0 to 11 acts are given with Envelopes' conformance vectors.
